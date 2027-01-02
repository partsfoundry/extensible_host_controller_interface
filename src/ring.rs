//! **The rings**: the producer rings the caller fills and the event ring it drains.
//!
//! Reach for them to know where the next TRB goes, when to write a link, and which event is next.

use super::*;
use memory_address_kinds::VirtualDeviceAddress;

/// **A ring the caller produces into**: the command ring and every transfer ring. Its last entry is
/// always a link TRB back to the first.
///
/// # Examples
///
/// Four entries are three usable slots and a link TRB, and [`capacity`](ProducerRing::capacity)
/// is two. The third TRB of a lap also places the link, and the cycle flips for the next lap. A
/// full ring refuses until the caller reports a completion event through
/// [`complete`](ProducerRing::complete), which tells a stale address from a foreign one.
///
/// ```
/// use extensible_host_controller_interface::{CompleteError, ProducerRing, TransferRequestBlock};
/// use memory_address_kinds::VirtualDeviceAddress;
///
/// let mut ring = ProducerRing::new(VirtualDeviceAddress::new(0x1000), 4);
/// assert_eq!(ring.capacity(), 2);
/// let a = ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
/// assert_eq!((a.index, a.transfer_request_block.is_cycle(), a.link), (0, true, None));
/// ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
/// assert_eq!(ring.try_enqueue(TransferRequestBlock::enable_slot()), None); // two outstanding
///
/// assert_eq!(ring.complete(VirtualDeviceAddress::new(0x1000)), Ok(())); // the event for the first TRB frees its entry
/// assert_eq!(ring.complete(VirtualDeviceAddress::new(0x1000)), Err(CompleteError::Stale)); // reported once already
/// assert_eq!(ring.complete(VirtualDeviceAddress::new(0x8000)), Err(CompleteError::Foreign)); // not an entry of this ring
/// let c = ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
/// assert_eq!(c.index, 2);
/// let (at, link) = c.link.unwrap(); // the third TRB fills the lap, so the link is written too
/// assert_eq!(at, 3);
/// assert!(link.is_cycle()); // stamped with the lap it ends, so the controller follows it
///
/// ring.complete(VirtualDeviceAddress::new(0x1010)).unwrap();
/// let d = ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
/// assert_eq!((d.index, d.transfer_request_block.is_cycle()), (0, false)); // second lap, cycle flipped
/// assert_eq!(ring.entry_direct_memory_access_bus_address(d.index), VirtualDeviceAddress::new(0x1000));
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProducerRing {
    pub(crate) base: VirtualDeviceAddress,
    pub(crate) entries: u16,
    pub(crate) enqueue: u16,
    pub(crate) cycle: bool,
    /// The index of the oldest TRB the caller has not reported through
    /// [`complete`](ProducerRing::complete): where the controller's dequeue pointer is, as far as
    /// the completion events have said.
    pub(crate) completed: u16,
}

/// **What [`ProducerRing::try_enqueue`] says to write**: the TRB at `index`, stamped with this lap's
/// cycle, and when the ring has just filled its lap, the link TRB at the last index too.
///
/// The caller writes `transfer_request_block` and then `link`, each with the cycle dword last: until
/// a TRB's cycle bit matches, the controller treats it as not yet produced, so the dword that
/// carries it goes in after the rest. [`ProducerRing::try_enqueue`] states the order and the
/// barriers.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[must_use = "the TRB, and on the last entry of a lap the link, must be written to the ring"]
pub struct TransferRequestBlockPlacement {
    /// Where the TRB goes.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub index: u16,
    /// The TRB, cycle stamped.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub transfer_request_block: TransferRequestBlock,
    /// The link TRB and where it goes, when this enqueue filled the lap.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub link: Option<(u16, TransferRequestBlock)>,
}

impl ProducerRing {
    /// **The fewest entries a producer ring may have**: the link, one entry that stays empty
    /// (xHCI 1.2 section 4.9.2.2) and one TRB, so that [`capacity`](Self::capacity) is at least 1.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const MINIMUM_SEGMENT_ENTRIES: u16 = 3;

    /// **The most entries a producer ring may have**: a transfer or command ring segment is at most
    /// 64 KiB (xHCI 1.2 Table 6-1), which is 4096 TRBs of 16 bytes.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const MAXIMUM_SEGMENT_ENTRIES: u16 = 4096;

    /// A ring of `entries` TRBs (the last of them the link) at device address
    /// `base_direct_memory_access_bus_address` (the address the controller sees), in the state a
    /// zeroed ring starts in: producer cycle 1, so the zeros read as not produced. On a controller
    /// without [`has_64_bit_addressing`](crate::Capabilities::has_64_bit_addressing),
    /// `base_direct_memory_access_bus_address` and every address the ring carries must lie below 4
    /// GiB.
    ///
    /// # Panics
    /// When `entries` is outside [`MINIMUM_SEGMENT_ENTRIES`](Self::MINIMUM_SEGMENT_ENTRIES) to
    /// [`MAXIMUM_SEGMENT_ENTRIES`](Self::MAXIMUM_SEGMENT_ENTRIES). A size that is a constant
    /// belongs here, where the check runs at compile time in a `const`; a size from configuration
    /// goes to [`try_new`](Self::try_new), which refuses instead.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn new(
        base_direct_memory_access_bus_address: VirtualDeviceAddress,
        entries: u16,
    ) -> ProducerRing {
        match Self::try_new(base_direct_memory_access_bus_address, entries) {
            Ok(ring) => ring,
            Err(_) => panic!("a producer ring holds 3 to 4096 entries"),
        }
    }

    /// **A ring of `entries` TRBs at device address `base_direct_memory_access_bus_address`, or a
    /// refusal** when `entries` is outside
    /// [`MINIMUM_SEGMENT_ENTRIES`](Self::MINIMUM_SEGMENT_ENTRIES) to
    /// [`MAXIMUM_SEGMENT_ENTRIES`](Self::MAXIMUM_SEGMENT_ENTRIES). The ring is the one
    /// [`new`](Self::new) makes.
    ///
    /// # Errors
    /// [`NewRingError::EntriesOutOfRange`] when `entries` is outside that range.
    ///
    /// ```
    /// use extensible_host_controller_interface::{NewRingError, ProducerRing};
    /// use memory_address_kinds::VirtualDeviceAddress;
    ///
    /// assert_eq!(ProducerRing::try_new(VirtualDeviceAddress::new(0x1000), 4).unwrap().capacity(), 2);
    /// let refused = ProducerRing::try_new(VirtualDeviceAddress::new(0x1000), 2).unwrap_err();
    /// assert!(matches!(refused, NewRingError::EntriesOutOfRange { entries: 2, .. }));
    /// ```
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn try_new(
        base_direct_memory_access_bus_address: VirtualDeviceAddress,
        entries: u16,
    ) -> Result<ProducerRing, NewRingError> {
        if entries < Self::MINIMUM_SEGMENT_ENTRIES || entries > Self::MAXIMUM_SEGMENT_ENTRIES {
            return Err(NewRingError::EntriesOutOfRange {
                entries,
                minimum: Self::MINIMUM_SEGMENT_ENTRIES,
                maximum: Self::MAXIMUM_SEGMENT_ENTRIES,
            });
        }
        Ok(ProducerRing {
            base: base_direct_memory_access_bus_address,
            entries,
            enqueue: 0,
            cycle: true,
            completed: 0,
        })
    }

    /// **The most TRBs the caller may have outstanding**: placed, and not yet consumed by the
    /// controller. One entry is the link, and one more stays empty, because the ring is full when
    /// advancing the Enqueue Pointer would make it equal to the Dequeue Pointer (xHCI 1.2 section
    /// 4.9.2.2). Placing more overwrites a TRB the controller has not reached.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn capacity(&self) -> u16 {
        self.entries - 2
    }

    /// The device address of entry `index`.
    ///
    /// # Panics
    /// When the address of entry `index` lies past the end of the address space.
    ///
    /// Name: ratified 2026-12-24 (UTC).
    #[doc(alias = "bus address")]
    #[doc(alias = "dma_addr_t")]
    pub const fn entry_direct_memory_access_bus_address(&self, index: u16) -> VirtualDeviceAddress {
        match self.base.checked_add(index as u64 * 16) {
            Some(address) => address,
            None => panic!("a producer ring entry address stays in the address space"),
        }
    }

    /// The device address and cycle of the next TRB to be written: what a Transfer Ring (TR)
    /// Dequeue Pointer or `CRCR` is set to (the cycle in bit 0, as both registers take it). It is a
    /// `u64` because it carries that cycle bit.
    ///
    /// # Panics
    /// When the address of the next entry lies past the end of the address space.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn dequeue_pointer(&self) -> u64 {
        self.entry_direct_memory_access_bus_address(self.enqueue)
            .get()
            | self.cycle as u64
    }

    /// **How many TRBs are outstanding**: placed, and not yet reported through
    /// [`complete`](Self::complete).
    pub(crate) const fn outstanding(&self) -> u16 {
        let usable = self.entries - 1;
        (self.enqueue + usable - self.completed) % usable
    }

    /// **Place one TRB if the ring has room**, and the link if this fills the lap, or `None` when
    /// [`capacity`](Self::capacity) TRBs are already outstanding. The ring knows only what
    /// [`complete`](Self::complete) has told it, so the caller reports every completion event for
    /// the ring there.
    ///
    /// The caller then writes the placement to memory in this order (xHCI 1.2 section 4.9.2:
    /// the controller takes a TRB as produced once its cycle bit matches). First dwords 0 to 2 of
    /// the TRB, to entry `index` through the caller's own mapping of the ring, then a write
    /// barrier, then dword 3, which holds the cycle bit. The link, when there is one, goes the
    /// same way after it. Last comes a write barrier that orders all of that memory before the
    /// doorbell register write. On a weakly ordered machine (aarch64, riscv64) both barriers are
    /// instructions, not only compiler fences; Linux spells them `wmb()`.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[must_use]
    pub fn try_enqueue(
        &mut self,
        transfer_request_block: TransferRequestBlock,
    ) -> Option<TransferRequestBlockPlacement> {
        if self.outstanding() == self.capacity() {
            return None;
        }
        Some(self.enqueue(transfer_request_block))
    }

    /// **Report a completion event** for the TRB at
    /// `transfer_request_block_direct_memory_access_bus_address` (the event's TRB pointer): the
    /// controller has consumed it and every TRB before it, so their entries are free for
    /// [`try_enqueue`](Self::try_enqueue).
    ///
    /// # Errors
    /// The ring changes nothing on either refusal.
    ///
    /// - [`CompleteError::Foreign`] when the address is no TRB entry of this ring: below or past
    ///   it, off a 16-byte boundary, or its link entry, which holds no TRB the caller placed.
    /// - [`CompleteError::Stale`] when the address is an entry of this ring that holds no
    ///   outstanding TRB: its TRB was reported already or overwritten, or none is placed there yet.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub fn complete(
        &mut self,
        transfer_request_block_direct_memory_access_bus_address: VirtualDeviceAddress,
    ) -> Result<(), CompleteError> {
        let usable = self.entries - 1;
        if transfer_request_block_direct_memory_access_bus_address < self.base {
            return Err(CompleteError::Foreign);
        }
        // `memory_address_kinds` v0.1.0-pre.1 has no address-difference method, so the byte
        // offset from the base is the difference of the two bare words; the comparison above
        // keeps it non-negative.
        let offset =
            transfer_request_block_direct_memory_access_bus_address.get() - self.base.get();
        if offset % 16 != 0 || offset / 16 >= u64::from(usable) {
            return Err(CompleteError::Foreign);
        }
        let index = (offset / 16) as u16;
        if (index + usable - self.completed) % usable >= self.outstanding() {
            return Err(CompleteError::Stale);
        }
        self.completed = (index + 1) % usable;
        Ok(())
    }

    /// **Place one TRB**, and the link if this fills the lap, however many are outstanding:
    /// [`try_enqueue`](Self::try_enqueue) checks the count first. Crate-private, so that no
    /// caller can overwrite a TRB the controller has not reached.
    pub(crate) fn enqueue(
        &mut self,
        transfer_request_block: TransferRequestBlock,
    ) -> TransferRequestBlockPlacement {
        let index = self.enqueue;
        let placed = transfer_request_block.with_cycle(self.cycle);
        self.enqueue += 1;
        let mut link = None;
        if self.enqueue == self.entries - 1 {
            link = Some((
                self.enqueue,
                TransferRequestBlock::link(self.base).with_cycle(self.cycle),
            ));
            self.enqueue = 0;
            self.cycle = !self.cycle;
        }
        TransferRequestBlockPlacement {
            index,
            transfer_request_block: placed,
            link,
        }
    }
}

/// **The event ring, from the consumer's side**: one segment of `entries` TRBs at a base device
/// address.
///
/// ```
/// use extensible_host_controller_interface::{EventRing, TransferRequestBlock};
/// use memory_address_kinds::VirtualDeviceAddress;
///
/// let mut events = EventRing::new(VirtualDeviceAddress::new(0x3000), 16);
/// // A zeroed entry has cycle 0, so it is not yet an event.
/// assert!(!events.is_ready(&TransferRequestBlock::from_double_words([0; 4])));
/// // The controller writes a Port Status Change Event (type 34) for port 1 with cycle 1.
/// let written = TransferRequestBlock::from_double_words([1 << 24, 0, 1 << 24, 34 << 10 | 1]);
/// assert!(events.is_ready(&written));
/// // Handle it, then advance and write the dequeue pointer to ERDP.
/// events.advance();
/// assert_eq!(events.dequeue_pointer(), VirtualDeviceAddress::new(0x3010));
/// // The one segment table entry the ERSTBA register points at.
/// assert_eq!(events.segment_table_entry(), [0x3000, 0, 16, 0]);
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventRing {
    pub(crate) base: VirtualDeviceAddress,
    pub(crate) entries: u16,
    pub(crate) dequeue: u16,
    pub(crate) cycle: bool,
}

impl EventRing {
    /// **The fewest entries an event ring segment may have** (xHCI 1.2 section 6.5, Table 6-95,
    /// the Ring Segment Size field).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const MINIMUM_SEGMENT_ENTRIES: u16 = 16;

    /// **The most entries an event ring segment may have** (xHCI 1.2 section 6.5, Table 6-95).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const MAXIMUM_SEGMENT_ENTRIES: u16 = 4096;

    /// A zeroed ring: consumer cycle 1, so the zeros read as not yet written. On a controller
    /// without [`has_64_bit_addressing`](crate::Capabilities::has_64_bit_addressing),
    /// `base_direct_memory_access_bus_address` must lie below 4 GiB. The ring is one segment, which
    /// every controller takes, since
    /// [`maximum_event_ring_segments`](crate::Capabilities::maximum_event_ring_segments) is at
    /// least 1.
    ///
    /// # Panics
    /// When `entries` is outside [`MINIMUM_SEGMENT_ENTRIES`](Self::MINIMUM_SEGMENT_ENTRIES) to
    /// [`MAXIMUM_SEGMENT_ENTRIES`](Self::MAXIMUM_SEGMENT_ENTRIES), which a controller refuses. A
    /// size that is a constant belongs here, where the check runs at compile time in a `const`; a
    /// size from configuration goes to [`try_new`](Self::try_new), which refuses instead.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn new(
        base_direct_memory_access_bus_address: VirtualDeviceAddress,
        entries: u16,
    ) -> EventRing {
        match Self::try_new(base_direct_memory_access_bus_address, entries) {
            Ok(ring) => ring,
            Err(_) => panic!("an event ring segment holds 16 to 4096 entries"),
        }
    }

    /// **A ring of one segment of `entries` TRBs at device address
    /// `base_direct_memory_access_bus_address`, or a refusal** when `entries` is outside
    /// [`MINIMUM_SEGMENT_ENTRIES`](Self::MINIMUM_SEGMENT_ENTRIES) to
    /// [`MAXIMUM_SEGMENT_ENTRIES`](Self::MAXIMUM_SEGMENT_ENTRIES). The ring is the one
    /// [`new`](Self::new) makes.
    ///
    /// # Errors
    /// [`NewRingError::EntriesOutOfRange`] when `entries` is outside that range.
    ///
    /// ```
    /// use extensible_host_controller_interface::{EventRing, NewRingError};
    /// use memory_address_kinds::VirtualDeviceAddress;
    ///
    /// assert_eq!(EventRing::try_new(VirtualDeviceAddress::new(0x3000), 16).unwrap().dequeue_pointer(), VirtualDeviceAddress::new(0x3000));
    /// let refused = EventRing::try_new(VirtualDeviceAddress::new(0x3000), 8).unwrap_err();
    /// assert_eq!(refused.to_string(), "8 entries is outside the ring's range of 16 to 4096");
    /// ```
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn try_new(
        base_direct_memory_access_bus_address: VirtualDeviceAddress,
        entries: u16,
    ) -> Result<EventRing, NewRingError> {
        if entries < Self::MINIMUM_SEGMENT_ENTRIES || entries > Self::MAXIMUM_SEGMENT_ENTRIES {
            return Err(NewRingError::EntriesOutOfRange {
                entries,
                minimum: Self::MINIMUM_SEGMENT_ENTRIES,
                maximum: Self::MAXIMUM_SEGMENT_ENTRIES,
            });
        }
        Ok(EventRing {
            base: base_direct_memory_access_bus_address,
            entries,
            dequeue: 0,
            cycle: true,
        })
    }

    /// The entry the next event will be at.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn index(&self) -> u16 {
        self.dequeue
    }

    /// Whether `transfer_request_block`, read at [`index`](Self::index), is an event the controller
    /// has written this lap.
    ///
    /// The controller writes an event's dword 3, which holds the cycle bit, after the other three
    /// (xHCI 1.2 section 4.11.3, the implementation note on Event TRB updating). So the caller
    /// reads dword 3 first and asks this; only when it is ready does a read barrier follow, and
    /// then dwords 0 to 2. Reading all four and then asking can pair a fresh cycle bit with stale
    /// data on a weakly ordered machine (aarch64, riscv64), where the barrier is an instruction;
    /// Linux spells it `rmb()`. After the event is handled, [`advance`](Self::advance) and the
    /// `ERDP` write follow (xHCI 1.2 section 4.9.4).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn is_ready(&self, transfer_request_block: &TransferRequestBlock) -> bool {
        transfer_request_block.is_cycle() == self.cycle
    }

    /// Consume the entry at [`index`](Self::index).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub fn advance(&mut self) {
        self.dequeue += 1;
        if self.dequeue == self.entries {
            self.dequeue = 0;
            self.cycle = !self.cycle;
        }
    }

    /// The device address to write to `ERDP`: where the next event will be. Write it with
    /// [`EVENT_RING_DEQUEUE_POINTER_BUSY`](crate::registers::EVENT_RING_DEQUEUE_POINTER_BUSY) set,
    /// `dequeue_pointer().get() | EVENT_RING_DEQUEUE_POINTER_BUSY`: the bit is write-one-to-clear,
    /// and a write without it leaves Event Handler Busy set, so the interrupter raises no further
    /// interrupt (xHCI 1.2 section 5.5.2.3.3 and section 4.17.2).
    ///
    /// # Panics
    /// When the next entry's address lies past the end of the address space.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn dequeue_pointer(&self) -> VirtualDeviceAddress {
        match self.base.checked_add(self.dequeue as u64 * 16) {
            Some(address) => address,
            None => panic!("an event ring entry address stays in the address space"),
        }
    }

    /// The one event ring segment table entry describing this ring.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn segment_table_entry(&self) -> [u32; 4] {
        let base = self.base.get();
        [base as u32, (base >> 32) as u32, self.entries as u32, 0]
    }
}

/// **Why [`ProducerRing::complete`] refused an address.** Either way the ring changed nothing.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CompleteError {
    /// The address is an entry of the ring that holds no outstanding TRB: its TRB was reported
    /// already, or overwritten since, or none is placed there yet. A completion event the caller
    /// has seen before, or one the controller wrote twice, lands here.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    Stale,
    /// The address is no TRB entry of the ring: below or past it, off a 16-byte boundary, or the
    /// link entry. An event meant for another ring, or a TRB pointer the controller garbled,
    /// lands here.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    Foreign,
}

impl core::fmt::Display for CompleteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            CompleteError::Stale => "the address holds no outstanding transfer request block",
            CompleteError::Foreign => "the address is not a transfer request block of this ring",
        })
    }
}

impl core::error::Error for CompleteError {}

/// **Why [`ProducerRing::try_new`] or [`EventRing::try_new`] refused to make a ring.**
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NewRingError {
    /// `entries` is outside `minimum` to `maximum`, the sizes the ring's constructor takes:
    /// [`ProducerRing::MINIMUM_SEGMENT_ENTRIES`] to [`ProducerRing::MAXIMUM_SEGMENT_ENTRIES`], or
    /// [`EventRing::MINIMUM_SEGMENT_ENTRIES`] to [`EventRing::MAXIMUM_SEGMENT_ENTRIES`].
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[non_exhaustive]
    EntriesOutOfRange {
        /// The size asked for.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        entries: u16,
        /// The fewest entries the ring takes.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        minimum: u16,
        /// The most entries the ring takes.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        maximum: u16,
    },
}

impl core::fmt::Display for NewRingError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            NewRingError::EntriesOutOfRange {
                entries,
                minimum,
                maximum,
            } => write!(
                f,
                "{entries} entries is outside the ring's range of {minimum} to {maximum}"
            ),
        }
    }
}

impl core::error::Error for NewRingError {}
