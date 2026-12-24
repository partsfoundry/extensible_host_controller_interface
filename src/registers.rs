use crate::PortNumber;

/// **Capability Registers Length** (`CAPLENGTH`, xHCI specification), the capability register
/// whose low byte is how many bytes the capability registers take, so where the operational
/// registers start; the dword read here carries `HCIVERSION` in its high half.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "CAPLENGTH")]
pub const CAPABILITY_REGISTERS_LENGTH_BYTES_REGISTER: u64 = 0x00;
/// **Structural Parameters 1** (`HCSPARAMS1`, xHCI specification), a capability register: slots,
/// interrupters, ports.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "HCSPARAMS1")]
pub const STRUCTURAL_PARAMETERS_1_REGISTER: u64 = 0x04;
/// **Structural Parameters 2** (`HCSPARAMS2`, xHCI specification), a capability register: the
/// scratchpad count, among others.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "HCSPARAMS2")]
pub const STRUCTURAL_PARAMETERS_2_REGISTER: u64 = 0x08;
/// **Capability Parameters 1** (`HCCPARAMS1`, xHCI specification), a capability register: the
/// context size and the extended capabilities pointer, among others.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "HCCPARAMS1")]
pub const CAPABILITY_PARAMETERS_1_REGISTER: u64 = 0x10;
/// **Doorbell Offset** (`DBOFF`, xHCI specification), a capability register: the doorbell array's
/// offset.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "DBOFF")]
pub const DOORBELL_OFFSET_REGISTER: u64 = 0x14;
/// **Runtime Register Space Offset** (`RTSOFF`, xHCI specification), a capability register: the
/// runtime registers' offset.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "RTSOFF")]
pub const RUNTIME_REGISTER_SPACE_OFFSET_REGISTER: u64 = 0x18;

/// **USB Command** (`USBCMD`, xHCI specification), an operational register, from
/// [`CAPABILITY_REGISTERS_LENGTH_BYTES_REGISTER`]'s offset: run, reset, interrupts.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBCMD")]
pub const USB_COMMAND_REGISTER: u64 = 0x00;
/// **USB Status** (`USBSTS`, xHCI specification), an operational register.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS")]
pub const USB_STATUS_REGISTER: u64 = 0x04;
/// **Page Size** (`PAGESIZE`, xHCI specification), an operational register: a bitmap of the page
/// size orders the controller supports; bit n set is a page size of 2^(n + 12) bytes, so bit 0 is
/// 4 KiB.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "PAGESIZE")]
pub const SUPPORTED_PAGE_SIZE_ORDER_REGISTER: u64 = 0x08;
/// **Command Ring Control** (`CRCR`, xHCI specification), an operational register: the command
/// ring's base and cycle.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "CRCR")]
pub const COMMAND_RING_CONTROL_REGISTER: u64 = 0x18;
/// **Device Context Base Address Array Pointer** (`DCBAAP`, xHCI specification), an operational
/// register: the device address, the address the controller sees, of the array that holds each
/// device context's device address.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "DCBAAP")]
pub const DEVICE_CONTEXT_BASE_PHYSICAL_ADDRESS_ARRAY_POINTER_REGISTER: u64 = 0x30;
/// **Configure** (`CONFIG`, xHCI specification), an operational register whose low byte is how
/// many slots are enabled.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "CONFIG")]
pub const CONFIGURATION_REGISTER: u64 = 0x38;
/// Port 1's **Port Status and Control** register (`PORTSC`, xHCI specification); port `n`'s is
/// `0x10 * (n - 1)` further.
#[doc(alias = "PORTSC")]
pub(crate) const FIRST_PORT_STATUS_AND_CONTROL_REGISTER: u64 = 0x400;

/// `USBCMD` Run/Stop.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBCMD.RS")]
pub const COMMAND_RUN: u32 = 1 << 0;
/// `USBCMD` Host Controller Reset.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBCMD.HCRST")]
pub const COMMAND_RESET: u32 = 1 << 1;
/// `USBCMD` Interrupter Enable.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBCMD.INTE")]
pub const COMMAND_INTERRUPT_ENABLE: u32 = 1 << 2;

/// `USBSTS` `HCHalted`.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS.HCH")]
pub const STATUS_HALTED: u32 = 1 << 0;
/// `USBSTS` Host System Error.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS.HSE")]
pub const STATUS_HOST_SYSTEM_ERROR: u32 = 1 << 2;
/// `USBSTS` Event Interrupt, write one to clear.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS.EINT")]
pub const STATUS_EVENT_INTERRUPT: u32 = 1 << 3;
/// `USBSTS` Port Change Detect, write one to clear.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS.PCD")]
pub const STATUS_PORT_CHANGE: u32 = 1 << 4;
/// `USBSTS` Controller Not Ready.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS.CNR")]
pub const STATUS_NOT_READY: u32 = 1 << 11;
/// `USBSTS` Host Controller Error.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBSTS.HCE")]
pub const STATUS_CONTROLLER_ERROR: u32 = 1 << 12;

/// Interrupter 0's register set, from [`RUNTIME_REGISTER_SPACE_OFFSET_REGISTER`]'s offset; its
/// first register is [`INTERRUPTER_MANAGEMENT_REGISTER`].
pub(crate) const INTERRUPTER_0_REGISTER: u64 = 0x20;
/// **Interrupter Management** (`IMAN`, xHCI specification), an interrupter register: pending and
/// enable.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "IMAN")]
pub const INTERRUPTER_MANAGEMENT_REGISTER: u64 = 0x00;
/// **Interrupter Moderation** (`IMOD`, xHCI specification), an interrupter register: the
/// moderation interval.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "IMOD")]
pub const INTERRUPTER_MODERATION_REGISTER: u64 = 0x04;
/// **Event Ring Segment Table Size** (`ERSTSZ`, xHCI specification), an interrupter register: how
/// many entries the event ring segment table holds.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "ERSTSZ")]
pub const EVENT_RING_SEGMENT_TABLE_SIZE_ENTRIES_REGISTER: u64 = 0x08;
/// **Event Ring Segment Table Base Address** (`ERSTBA`, xHCI specification), an interrupter
/// register: the segment table's device address.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "ERSTBA")]
pub const EVENT_RING_SEGMENT_TABLE_BASE_PHYSICAL_ADDRESS_REGISTER: u64 = 0x10;
/// **Event Ring Dequeue Pointer** (`ERDP`, xHCI specification), an interrupter register: the
/// device address of the next event the caller will read.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "ERDP")]
pub const EVENT_RING_DEQUEUE_POINTER_REGISTER: u64 = 0x18;

/// **Interrupt Pending** (`IMAN.IP`, xHCI specification), the bit of
/// [`INTERRUPTER_MANAGEMENT_REGISTER`] that says an interrupt is waiting; write one to clear.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "IMAN.IP")]
pub const INTERRUPTER_MANAGEMENT_PENDING: u32 = 1 << 0;
/// **Interrupt Enable** (`IMAN.IE`, xHCI specification), the bit of
/// [`INTERRUPTER_MANAGEMENT_REGISTER`] that lets this interrupter interrupt.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "IMAN.IE")]
pub const INTERRUPTER_MANAGEMENT_ENABLE: u32 = 1 << 1;
/// **Event Handler Busy** (`ERDP.EHB`, xHCI specification), the bit of
/// [`EVENT_RING_DEQUEUE_POINTER_REGISTER`] the controller sets when it raises an interrupt; write
/// one to clear.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "ERDP.EHB")]
pub const EVENT_RING_DEQUEUE_POINTER_BUSY: u64 = 1 << 3;

/// `USBLEGSUP` Host Controller (HC) Basic Input/Output System (BIOS) Owned Semaphore.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBLEGSUP.HC BIOS Owned Semaphore")]
pub const LEGACY_BIOS_OWNED: u32 = 1 << 16;
/// `USBLEGSUP` HC OS Owned Semaphore.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBLEGSUP.HC OS Owned Semaphore")]
pub const LEGACY_OPERATING_SYSTEM_OWNED: u32 = 1 << 24;
/// `USBLEGCTLSTS`, the dword after `USBLEGSUP`: the system management interrupt (SMI) enables (bits 0, 4, 13, 14, 15) to clear,
/// and the write-one-to-clear SMI events (29, 30, 31), so firmware stops being told about USB.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USBLEGCTLSTS")]
pub const LEGACY_SYSTEM_MANAGEMENT_INTERRUPT_ENABLES: u32 = 1 | 1 << 4 | 0b111 << 13;

/// The three SMI-enable bits share no bit (0, 4 and 13:15), which the compiler checks here; the
/// mutation exclusions for this file's constants name this constant. The constant-assertion lint
/// is off on purpose: the assertion is constant by construction, and the compiler checking it is
/// its job.
#[allow(clippy::assertions_on_constants, clippy::eq_op, dead_code)]
pub(crate) const LEGACY_ENABLE_BITS_DO_NOT_OVERLAP: () =
    assert!(1 + (1 << 4) + (0b111 << 13) == LEGACY_SYSTEM_MANAGEMENT_INTERRUPT_ENABLES);

/// The scratchpad count's two fields share no bit (the high field shifted to 5:9, the low field
/// at 0:4), which the compiler checks here; the mutation exclusion for
/// [`Capabilities::decode`] names this constant. The constant-assertion lint is off on purpose:
/// the assertion is constant by construction, and the compiler checking it is its job.
#[allow(clippy::assertions_on_constants, clippy::eq_op, dead_code)]
pub(crate) const SCRATCHPAD_FIELDS_DO_NOT_OVERLAP: () = assert!(((0x1fu32 << 5) & 0x1f) == 0);

/// The write-one-to-clear event bits of `USBLEGCTLSTS`.
///
/// Name: ratified 2026-12-17 (UTC).
pub const LEGACY_SYSTEM_MANAGEMENT_INTERRUPT_EVENTS: u32 = 0b111 << 29;

/// **The facts the capability registers state**, decoded. The fields are private and read
/// through methods of the same names, so that a later release can decode another field without
/// breaking a caller.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Capabilities {
    operational: u64,
    version: u16,
    maximum_slots: u8,
    maximum_interrupters: u16,
    maximum_ports: u8,
    scratchpads: u16,
    context_size_bytes: u64,
    extended: u64,
    doorbells: u64,
    runtime: u64,
    addressing_64_bit: bool,
    event_ring_segment_table_maximum_exponent: u8,
}

impl Capabilities {
    /// Decode the six capability registers, read as dwords at [`CAPABILITY_REGISTERS_LENGTH_BYTES_REGISTER`],
    /// [`STRUCTURAL_PARAMETERS_1_REGISTER`], [`STRUCTURAL_PARAMETERS_2_REGISTER`],
    /// [`CAPABILITY_PARAMETERS_1_REGISTER`], [`DOORBELL_OFFSET_REGISTER`] and
    /// [`RUNTIME_REGISTER_SPACE_OFFSET_REGISTER`]. Total, because every one of them
    /// is the hardware's word, and a value the caller cannot use is the caller's to refuse.
    ///
    /// ```
    /// use extensible_host_controller_interface::Capabilities;
    ///
    /// // QEMU's qemu-xhci, read at offsets 0x00, 0x04, 0x08, 0x10, 0x14 and 0x18.
    /// let capabilities = Capabilities::decode(0x0100_0040, 0x0800_1040, 0, 0x0008_7000, 0x2000, 0x1000);
    /// assert_eq!(capabilities.operational(), 0x40);
    /// assert_eq!(capabilities.version(), 0x0100);
    /// assert_eq!(capabilities.maximum_slots(), 64);
    /// assert_eq!(capabilities.maximum_ports(), 8);
    /// assert_eq!(capabilities.context_size_bytes(), 32);
    /// assert_eq!(capabilities.extended(), 0x20);
    /// assert!(!capabilities.has_64_bit_addressing());
    /// ```
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn decode(
        capability_registers_length: u32,
        structural_parameters_1: u32,
        structural_parameters_2: u32,
        capability_parameters_1: u32,
        doorbell_offset: u32,
        runtime_register_space_offset: u32,
    ) -> Capabilities {
        Capabilities {
            operational: (capability_registers_length & 0xff) as u64,
            version: (capability_registers_length >> 16) as u16,
            maximum_slots: structural_parameters_1 as u8,
            maximum_interrupters: ((structural_parameters_1 >> 8) & 0x7ff) as u16,
            maximum_ports: (structural_parameters_1 >> 24) as u8,
            scratchpads: (((structural_parameters_2 >> 21) & 0x1f) << 5
                | (structural_parameters_2 >> 27)) as u16,
            context_size_bytes: if capability_parameters_1 & (1 << 2) != 0 {
                64
            } else {
                32
            },
            extended: ((capability_parameters_1 >> 16) as u64) * 4,
            doorbells: (doorbell_offset & !0x3) as u64,
            runtime: (runtime_register_space_offset & !0x1f) as u64,
            addressing_64_bit: capability_parameters_1 & 1 != 0,
            event_ring_segment_table_maximum_exponent: ((structural_parameters_2 >> 4) & 0xf) as u8,
        }
    }

    /// `CAPLENGTH`: where the operational registers start.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn operational(&self) -> u64 {
        self.operational
    }

    /// `HCIVERSION`, in binary-coded decimal (0x0100 for 1.0).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn version(&self) -> u16 {
        self.version
    }

    /// How many device slots the controller has.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn maximum_slots(&self) -> u8 {
        self.maximum_slots
    }

    /// How many interrupters.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn maximum_interrupters(&self) -> u16 {
        self.maximum_interrupters
    }

    /// How many root hub ports.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn maximum_ports(&self) -> u8 {
        self.maximum_ports
    }

    /// How many scratchpad pages the controller wants for itself.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn scratchpads(&self) -> u16 {
        self.scratchpads
    }

    /// How many bytes one context is: 32, or 64 when `HCCPARAMS1.CSZ` is set.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn context_size_bytes(&self) -> u64 {
        self.context_size_bytes
    }

    /// Where the extended capabilities list starts, in bytes, or 0 for none.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn extended(&self) -> u64 {
        self.extended
    }

    /// Where the doorbell array starts.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn doorbells(&self) -> u64 {
        self.doorbells
    }

    /// Where the runtime registers start.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn runtime(&self) -> u64 {
        self.runtime
    }

    /// **Whether the controller reaches memory above 4 GiB** (`HCCPARAMS1.AC64`, bit 0, xHCI 1.2
    /// section 5.3.6). When it does not, every ring, context and buffer address the caller gives
    /// it must lie below 4 GiB, since the controller drops the high dword.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "AC64")]
    #[doc(alias = "64-bit Addressing Capability")]
    pub const fn has_64_bit_addressing(&self) -> bool {
        self.addressing_64_bit
    }

    /// **The most segments an event ring segment table may hold** (`HCSPARAMS2.ERST Max`, bits 4
    /// to 7, xHCI 1.2 section 5.3.4): 2 to the power the field gives, so 1 to 32,768.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "ERST Max")]
    pub const fn maximum_event_ring_segments(&self) -> u16 {
        1 << self.event_ring_segment_table_maximum_exponent
    }

    /// Port `port_number`'s **Port Status and Control** register (`PORTSC`, xHCI 1.2 section
    /// 5.4.8), as an offset into the register file. `None` for a port past
    /// [`maximum_ports`](Self::maximum_ports): no such register exists.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "PORTSC")]
    pub const fn port_status_and_control(&self, port_number: PortNumber) -> Option<u64> {
        if port_number.get() > self.maximum_ports {
            return None;
        }
        Some(
            self.operational
                + FIRST_PORT_STATUS_AND_CONTROL_REGISTER
                + 0x10 * (port_number.get() as u64 - 1),
        )
    }

    /// Interrupter 0's register at `register_offset` ([`INTERRUPTER_MANAGEMENT_REGISTER`],
    /// [`EVENT_RING_DEQUEUE_POINTER_REGISTER`], ...), as an offset into the file.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn interrupter(&self, register_offset: u64) -> u64 {
        self.runtime + INTERRUPTER_0_REGISTER + register_offset
    }

    /// Interrupter `interrupter`'s register at `register_offset`, as an offset into the file. The
    /// register sets sit 32 bytes apart from interrupter 0's (xHCI 1.2 section 5.5.2), so `None`
    /// for an interrupter at or past [`maximum_interrupters`](Self::maximum_interrupters): no such
    /// register set exists.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn interrupter_register(
        &self,
        interrupter: u16,
        register_offset: u64,
    ) -> Option<u64> {
        if interrupter >= self.maximum_interrupters {
            return None;
        }
        Some(self.runtime + INTERRUPTER_0_REGISTER + 32 * interrupter as u64 + register_offset)
    }

    /// Doorbell `target`'s register, as an offset into the file: 0 is the host controller's own,
    /// rung for the command ring, and 1 to [`maximum_slots`](Self::maximum_slots) are the device
    /// slots' (xHCI 1.2 section 5.6). The array holds `maximum_slots + 1` doorbells, so `None`
    /// past the last: no such register exists.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn doorbell(&self, target: u8) -> Option<u64> {
        if target > self.maximum_slots {
            return None;
        }
        Some(self.doorbells + 4 * target as u64)
    }
}

/// **Find an extended capability** with id `id`, walking the list from `first_offset` (the byte
/// offset [`Capabilities::extended`] gives) through a `read` of dwords at byte offsets. `Ok(None)`
/// when the list has no such entry or there is no list (`first_offset` is 0).
///
/// Bounded at 64 hops and by `limit_offset`: the list is a linked list in a device's register
/// file, so a broken controller must end the walk, not hang the caller walking it.
///
/// # Errors
/// Each refusal means a broken controller or a `limit_offset` short of the register file, never an
/// absent capability. [`FindExtendedError::offset`] is where the walk would have read next.
///
/// - [`FindExtendedErrorKind::OutsideLimit`] when the next entry's dword does not end at or before
///   `limit_offset`.
/// - [`FindExtendedErrorKind::TooManyHops`] when 64 entries were read and the list goes on.
///
/// ```
/// use extensible_host_controller_interface::{extended_capabilities, registers};
/// use registers::FindExtendedErrorKind;
///
/// // A legacy support capability (id 1) at 0x20 whose next is 4 dwords on, then a Supported
/// // Protocol capability (id 2) at 0x30 that ends the list.
/// let mut read = |offset: u64| match offset {
///     0x20 => 0x0000_0401,
///     0x30 => 0x0200_0002,
///     _ => 0,
/// };
/// let id = extended_capabilities::SUPPORTED_PROTOCOL_EXTENDED_CAPABILITY_ID;
/// assert_eq!(registers::find_extended(0x20, 0x1000, id, &mut read), Ok(Some(0x30)));
/// assert_eq!(registers::find_extended(0x20, 0x1000, 0xc0, &mut read), Ok(None));
/// // A register window that ends before the second entry's dword does.
/// let refused = registers::find_extended(0x20, 0x30, id, &mut read).unwrap_err();
/// assert_eq!((refused.kind(), refused.offset()), (FindExtendedErrorKind::OutsideLimit, 0x30));
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
pub fn find_extended(
    first_offset: u64,
    limit_offset: u64,
    id: u8,
    read: &mut dyn FnMut(u64) -> u32,
) -> Result<Option<u64>, FindExtendedError> {
    if first_offset == 0 {
        return Ok(None);
    }
    let outside = |at: u64| FindExtendedError {
        kind: FindExtendedErrorKind::OutsideLimit,
        offset: at,
    };
    let inside = |at: u64| at.checked_add(4).is_some_and(|end| end <= limit_offset);
    let mut at = first_offset;
    for _ in 0..64 {
        if !inside(at) {
            return Err(outside(at));
        }
        let head = read(at);
        if head as u8 == id {
            return Ok(Some(at));
        }
        let next = u64::from((head >> 8) & 0xff) * 4;
        if next == 0 {
            return Ok(None);
        }
        // An entry this close to the end of the address space points past it, so the walk would
        // read at u64::MAX, which `inside` refuses.
        at = at.saturating_add(next);
    }
    if !inside(at) {
        return Err(outside(at));
    }
    Err(FindExtendedError {
        kind: FindExtendedErrorKind::TooManyHops,
        offset: at,
    })
}

/// **Why [`find_extended`] stopped without an answer**: what went wrong, from
/// [`kind`](Self::kind), and where, from [`offset`](Self::offset).
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct FindExtendedError {
    kind: FindExtendedErrorKind,
    offset: u64,
}

impl FindExtendedError {
    /// What went wrong.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn kind(&self) -> FindExtendedErrorKind {
        self.kind
    }

    /// The byte offset the walk would have read next: `first_offset`, or the offset an entry's
    /// next pointer gave. [`u64::MAX`] stands for an offset past the end of the address space.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn offset(&self) -> u64 {
        self.offset
    }
}

/// **What went wrong in a [`FindExtendedError`].**
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FindExtendedErrorKind {
    /// The next entry's dword does not end at or before `limit_offset`.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    OutsideLimit,
    /// The walk read 64 entries and the list went on, as a list that loops does.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    TooManyHops,
}

impl core::fmt::Display for FindExtendedError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let what = match self.kind {
            FindExtendedErrorKind::OutsideLimit => "the extended capability list leaves the limit",
            FindExtendedErrorKind::TooManyHops => {
                "the extended capability list goes on past 64 entries"
            }
        };
        write!(f, "{what} at offset {:#x}", self.offset)
    }
}

impl core::error::Error for FindExtendedError {}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::ToString;

    fn port(n: u8) -> PortNumber {
        PortNumber::new(n).unwrap()
    }

    #[test]
    fn qemus_capability_registers_decode() {
        let capabilities =
            Capabilities::decode(0x0100_0040, 0x0800_0840, 0, 0x0008_7000, 0x2000, 0x1000);
        assert_eq!(capabilities.operational(), 0x40);
        assert_eq!(capabilities.version(), 0x0100);
        assert_eq!(capabilities.maximum_slots(), 64);
        assert_eq!(capabilities.maximum_interrupters(), 8);
        assert_eq!(capabilities.maximum_ports(), 8);
        assert_eq!(capabilities.scratchpads(), 0);
        assert_eq!(capabilities.context_size_bytes(), 32);
        assert_eq!(
            (capabilities.doorbells(), capabilities.runtime()),
            (0x2000, 0x1000)
        );
        assert_eq!(capabilities.extended(), 0x20); // the dword count in HCCPARAMS1's high half, times four
        assert!(!capabilities.has_64_bit_addressing());
        assert_eq!(capabilities.maximum_event_ring_segments(), 1);
        assert_eq!(capabilities.port_status_and_control(port(1)), Some(0x440));
        assert_eq!(capabilities.port_status_and_control(port(8)), Some(0x4b0));
        assert_eq!(PortNumber::new(0), None);
        assert_eq!(capabilities.port_status_and_control(port(9)), None);
        assert_eq!(
            capabilities.interrupter(EVENT_RING_DEQUEUE_POINTER_REGISTER),
            0x1038
        );
        // Interrupter 7's set is the last of eight, 7 * 32 bytes past interrupter 0's.
        assert_eq!(
            capabilities.interrupter_register(0, EVENT_RING_DEQUEUE_POINTER_REGISTER),
            Some(0x1038)
        );
        assert_eq!(
            capabilities.interrupter_register(7, EVENT_RING_DEQUEUE_POINTER_REGISTER),
            Some(0x1118)
        );
        assert_eq!(
            capabilities.interrupter_register(8, INTERRUPTER_MANAGEMENT_REGISTER),
            None
        );
        // Doorbell 0 is the command ring's, so the stride is read at 0 as well as at 1, and the
        // 64 slots' doorbells end at 64.
        assert_eq!(capabilities.doorbell(0), Some(0x2000));
        assert_eq!(capabilities.doorbell(1), Some(0x2004));
        assert_eq!(capabilities.doorbell(2), Some(0x2008));
        assert_eq!(capabilities.doorbell(64), Some(0x2100));
        assert_eq!(capabilities.doorbell(65), None);
    }

    /// The scratchpad count is split across two fields, high bits first in the register but low
    /// bits first in meaning: getting the order wrong gives a controller 32 times too few pages.
    #[test]
    fn the_scratchpad_count_joins_its_two_fields() {
        let high = 0b00001 << 21; // one 32
        let low = 0b00011 << 27; // plus three
        let capabilities = Capabilities::decode(0x40, 0, high | low, 1 << 2, 0, 0);
        assert_eq!(capabilities.scratchpads(), 35);
        assert_eq!(capabilities.context_size_bytes(), 64);
    }

    /// `AC64` is bit 0 of `HCCPARAMS1`, beside the context size at bit 2, and `ERST Max` is the
    /// exponent in `HCSPARAMS2` bits 4 to 7, below the scratchpad fields: a controller that reaches
    /// all of memory and takes 2 to the 15 segments reads as both, and neither field reads the
    /// other's bits.
    #[test]
    fn the_addressing_bit_and_the_segment_bound_read_their_own_bits() {
        let capabilities = Capabilities::decode(0x40, 0, 0xf << 4, 1, 0, 0);
        assert!(capabilities.has_64_bit_addressing());
        assert_eq!(capabilities.maximum_event_ring_segments(), 32_768);
        assert_eq!(capabilities.context_size_bytes(), 32);
        assert_eq!(capabilities.scratchpads(), 0);
        let capabilities = Capabilities::decode(0x40, 0, 3 << 4 | !0xf0, !1, 0, 0);
        assert!(!capabilities.has_64_bit_addressing());
        assert_eq!(capabilities.maximum_event_ring_segments(), 8);
    }

    /// The `USBCMD`, `USBSTS`, `IMAN`, `ERDP` and legacy support bits, pinned against xHCI 1.2
    /// sections 5.4.1, 5.4.2, 5.5.2 and 7.1, so a shift written the wrong way round fails here.
    #[test]
    fn the_register_bits_are_where_the_specification_puts_them() {
        assert_eq!(
            [COMMAND_RUN, COMMAND_RESET, COMMAND_INTERRUPT_ENABLE],
            [1, 2, 4]
        );
        assert_eq!(
            [
                STATUS_HALTED,
                STATUS_HOST_SYSTEM_ERROR,
                STATUS_EVENT_INTERRUPT,
                STATUS_PORT_CHANGE
            ],
            [1, 4, 8, 0x10]
        );
        assert_eq!([STATUS_NOT_READY, STATUS_CONTROLLER_ERROR], [0x800, 0x1000]);
        assert_eq!(
            [
                INTERRUPTER_MANAGEMENT_PENDING,
                INTERRUPTER_MANAGEMENT_ENABLE
            ],
            [1, 2]
        );
        assert_eq!(EVENT_RING_DEQUEUE_POINTER_BUSY, 8);
        assert_eq!(
            [LEGACY_BIOS_OWNED, LEGACY_OPERATING_SYSTEM_OWNED],
            [0x1_0000, 0x100_0000]
        );
        assert_eq!(LEGACY_SYSTEM_MANAGEMENT_INTERRUPT_ENABLES, 0xe011);
        assert_eq!(LEGACY_SYSTEM_MANAGEMENT_INTERRUPT_EVENTS, 0xe000_0000);
    }

    /// The next pointer counts dwords, and an entry whose last byte is the limit's is still read.
    #[test]
    fn the_next_pointer_is_in_double_words_and_the_limit_is_inclusive() {
        let mut read = |at: u64| match at {
            0x100 => 2 | 1 << 8,
            0x104 => 1,
            _ => 0,
        };
        assert_eq!(find_extended(0x100, 0x1000, 1, &mut read), Ok(Some(0x104)));
        assert_eq!(find_extended(0x100, 0x108, 1, &mut read), Ok(Some(0x104)));
    }

    #[test]
    fn the_extended_list_is_walked_and_bounded() {
        // Two entries: id 2 (supported protocol) at 0x100 pointing 0x10 on, id 1 at 0x110.
        let mut read = |at: u64| match at {
            0x100 => 2 | 4 << 8,
            0x110 => 1,
            _ => 0,
        };
        assert_eq!(find_extended(0x100, 0x1000, 1, &mut read), Ok(Some(0x110)));
        // An absent id at the list's end, and no list at all.
        assert_eq!(find_extended(0x100, 0x1000, 10, &mut read), Ok(None));
        assert_eq!(find_extended(0, 0x1000, 1, &mut read), Ok(None));
    }

    /// **A walk that leaves the limit is refused where it would read**: the second entry, the
    /// first one, and a next pointer that runs past the end of the address space.
    #[test]
    fn a_walk_out_of_the_limit_is_refused_with_its_offset() {
        let mut read = |at: u64| match at {
            0x100 => 2 | 4 << 8,
            0x110 => 1,
            _ => 2 | 4 << 8,
        };
        let refused = find_extended(0x100, 0x110, 1, &mut read).unwrap_err();
        assert_eq!(
            (refused.kind(), refused.offset()),
            (FindExtendedErrorKind::OutsideLimit, 0x110)
        );
        assert_eq!(
            refused.to_string(),
            "the extended capability list leaves the limit at offset 0x110"
        );
        let refused = find_extended(0x2000, 0x1000, 1, &mut read).unwrap_err();
        assert_eq!(
            (refused.kind(), refused.offset()),
            (FindExtendedErrorKind::OutsideLimit, 0x2000)
        );
        let last = u64::MAX - 7;
        let refused = find_extended(last, u64::MAX, 1, &mut read).unwrap_err();
        assert_eq!(
            (refused.kind(), refused.offset()),
            (FindExtendedErrorKind::OutsideLimit, u64::MAX)
        );
    }

    /// **A list that loops is refused after 64 entries**, at the offset of the 65th.
    #[test]
    fn a_looping_list_is_refused_after_64_hops() {
        // A self-loop is impossible (a next of 0 ends the list), so the loop here never ends: each
        // entry points one dword on, and none has the id.
        let mut reads = 0;
        let mut looping = |_: u64| {
            reads += 1;
            2 | 1 << 8
        };
        let refused = find_extended(0x100, u64::MAX, 1, &mut looping).unwrap_err();
        assert_eq!(
            (refused.kind(), refused.offset()),
            (FindExtendedErrorKind::TooManyHops, 0x100 + 64 * 4)
        );
        assert_eq!(reads, 64);
        assert_eq!(
            refused.to_string(),
            "the extended capability list goes on past 64 entries at offset 0x200"
        );
    }
}
