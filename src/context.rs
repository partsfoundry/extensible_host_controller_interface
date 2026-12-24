use core::num::NonZeroU8;

use crate::{DeviceContextIndex, PortNumber, PortSpeed, SlotId};

/// **The Endpoint Type field of an endpoint context** (xHCI 1.2 Table 6-9), each variant's value
/// its code. Code 0, Not Valid, has no variant: [`endpoint`] builds only a valid context.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[doc(alias = "EP Type")]
pub enum EndpointType {
    /// An isochronous endpoint, host to device.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Isoch Out")]
    IsochronousOut = 1,
    /// A bulk endpoint, host to device.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    BulkOut = 2,
    /// An interrupt endpoint, host to device.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    InterruptOut = 3,
    /// A control endpoint, which is bidirectional.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    Control = 4,
    /// An isochronous endpoint, device to host.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Isoch In")]
    IsochronousIn = 5,
    /// A bulk endpoint, device to host.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    BulkIn = 6,
    /// An interrupt endpoint, device to host.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    InterruptIn = 7,
}

/// **The device context index** of the endpoint with `endpoint_number_and_direction`, the
/// endpoint descriptor's `bEndpointAddress` (direction bit included, bits 4 to 6 reserved and
/// ignored). Endpoint 0 is 1 in either direction.
///
/// Name: ratified 2026-12-17 (UTC).
pub const fn endpoint_index(endpoint_number_and_direction: u8) -> DeviceContextIndex {
    let number = endpoint_number_and_direction & 0x0f;
    // 1 for endpoint 0, and 2 to 31 for endpoints 1 to 15: never outside the type's range, which
    // the proof `a_device_context_index_is_one_to_thirty_one_and_distinct` checks.
    DeviceContextIndex(if number == 0 {
        1
    } else {
        number * 2 + (endpoint_number_and_direction >> 7)
    })
}

/// Byte offset of the input control context's successor `index` in an input context: the slot
/// context is index 1, DCI `n` is index `n + 1`.
///
/// Name: ratified 2026-12-17 (UTC).
pub const fn input_offset(index: u8, context_size_bytes: u64) -> u64 {
    index as u64 * context_size_bytes
}

/// Byte offset of a context in a device (output) context: the slot is 0, and a
/// `device_context_index` of `n` is `n`.
///
/// Name: ratified 2026-12-17 (UTC).
pub const fn device_offset(device_context_index: u8, context_size_bytes: u64) -> u64 {
    device_context_index as u64 * context_size_bytes
}

/// **The input control context**: `add` and `drop` are bitmaps of context indices (bit 0 the slot
/// context, bit `n` DCI `n`).
///
/// ```
/// use extensible_host_controller_interface::context;
///
/// // Address Device adds the slot context and endpoint 0's, DCI 0 and 1.
/// assert_eq!(context::input_control(0b11, 0), [0, 0b11, 0, 0, 0, 0, 0, 0]);
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
#[must_use]
pub const fn input_control(add: u32, drop: u32) -> [u32; 8] {
    [drop, add, 0, 0, 0, 0, 0, 0]
}

/// **A slot context for a device on root port `port`** at `speed`, whose highest context is DCI
/// `context_entries`. Route string 0: the device is on a root port, not behind a hub. The same
/// words as [`SlotContext::on_root_port`] gives; [`SlotContext`] also carries a hub's fields and
/// a route.
///
/// ```
/// use extensible_host_controller_interface::{PortNumber, PortSpeed, context};
///
/// // A full-speed device on root port 3 whose highest context is endpoint 0's.
/// let port = PortNumber::new(3).unwrap();
/// let slot = context::slot(PortSpeed::FULL, port, context::endpoint_index(0));
/// assert_eq!(slot[0], 1 << 20 | 1 << 27);
/// assert_eq!(slot[1], 3 << 16);
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
#[must_use]
pub const fn slot(
    speed: PortSpeed,
    port: PortNumber,
    context_entries: DeviceContextIndex,
) -> [u32; 8] {
    [
        (speed.get() as u32) << 20 | (context_entries.get() as u32) << 27,
        (port.get() as u32) << 16,
        0,
        0,
        0,
        0,
        0,
        0,
    ]
}

/// The slot context's two dword-0 fields share no bit (the speed id at 20:23, the context count
/// at 27:31), which the compiler checks here; the mutation exclusion for [`slot`] names this
/// constant. The constant-assertion lint is off on purpose: the assertion is constant by
/// construction, and the compiler checking it is its job.
#[allow(clippy::assertions_on_constants, clippy::eq_op, dead_code)]
pub(crate) const SLOT_CONTEXT_FIELDS_DO_NOT_OVERLAP: () =
    assert!(((0xfu32 << 20) & (0x1f << 27)) == 0);

/// **A route string** (xHCI 1.2 Table 6-4 and USB 3.2 section 8.9): the path from a root port to a device through its
/// hubs, four bits per hub tier. The lowest four bits are the port on the hub nearest the root
/// port, the next four the port on the hub below that, and so on, for at most
/// [`RouteString::MAXIMUM_TIERS`] hubs. A device on a root port has the route
/// [`RouteString::ROOT`], 0. A port past 15 on a USB 2 hub is written as 15 (xHCI 1.2 Table 6-4,
/// footnote 106), since four bits cannot hold it: the controller reaches such a device through its
/// slot, and only a USB 3 hub, which has at most 15 ports, routes by the string.
///
/// ```
/// use extensible_host_controller_interface::context::RouteString;
///
/// // A keyboard on port 3 of a hub that is itself on port 1 of a hub on a root port.
/// let route = RouteString::ROOT.downstream(1).unwrap().downstream(3).unwrap();
/// assert_eq!((route.get(), route.tier_count()), (0x31, 2));
/// assert_eq!(RouteString::ROOT.downstream(16).unwrap().get(), 15);
/// assert_eq!(RouteString::ROOT.downstream(0), None);
/// // A route with a gap names no device.
/// assert_eq!(RouteString::new(0x301), None);
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Route String")]
pub struct RouteString(u32);

impl RouteString {
    /// The route of a device on a root port: no hub between.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const ROOT: RouteString = RouteString(0);

    /// The most hubs a route passes through: five, since the Universal Serial Bus allows five hubs
    /// between the root port and a device (USB 2.0 section 4.1.1) and the field is 20 bits.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const MAXIMUM_TIERS: u8 = 5;

    /// The route `bits`, or `None` if it is wider than 20 bits or a nonzero tier follows a zero
    /// one, which no device has.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn new(bits: u32) -> Option<RouteString> {
        let route = RouteString(bits);
        if bits >> (4 * route.tier_count() as u32) == 0 {
            Some(route)
        } else {
            None
        }
    }

    /// The route's 20 bits.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn get(self) -> u32 {
        self.0
    }

    /// How many hubs the route passes through, 0 to 5: the count of nonzero tiers from the lowest.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn tier_count(self) -> u8 {
        let bits = self.0;
        if bits & 0xf == 0 {
            0
        } else if bits & 0xf0 == 0 {
            1
        } else if bits & 0xf00 == 0 {
            2
        } else if bits & 0xf000 == 0 {
            3
        } else if bits & 0xf_0000 == 0 {
            4
        } else {
            5
        }
    }

    /// The route of the device on port `port` of the hub at the end of this route, with a port
    /// past 15 written as 15, or `None` if the port is 0 or the route already passes through five
    /// hubs.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn downstream(self, port: u8) -> Option<RouteString> {
        let tiers = self.tier_count();
        if port == 0 || tiers >= RouteString::MAXIMUM_TIERS {
            None
        } else {
            let tier = if port > 15 { 15 } else { port };
            Some(RouteString(self.0 | (tier as u32) << (4 * tiers as u32)))
        }
    }
}

/// **A high-speed hub's transaction translator think time** (the Transaction Translator Think Time
/// (TTT) field, xHCI 1.2 section 6.2.2, from `wHubCharacteristics` bits 5 and 6, USB 2.0 section
/// 11.23.2.1): the most full-speed bit times the translator waits between two full-speed or
/// low-speed transactions. Each variant's value is its field code.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[doc(alias = "TTT")]
#[doc(alias = "TT Think Time")]
pub enum TransactionTranslatorThinkTime {
    /// At most 8 full-speed bit times.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    EightBitTimes = 0,
    /// At most 16 full-speed bit times.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    SixteenBitTimes = 1,
    /// At most 24 full-speed bit times.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    TwentyFourBitTimes = 2,
    /// At most 32 full-speed bit times.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    ThirtyTwoBitTimes = 3,
}

impl TransactionTranslatorThinkTime {
    /// The think time of `bit_times` full-speed bit times, as a hub descriptor states it, or
    /// `None` unless it is 8, 16, 24 or 32.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn from_bit_times(bit_times: u8) -> Option<TransactionTranslatorThinkTime> {
        match bit_times {
            8 => Some(TransactionTranslatorThinkTime::EightBitTimes),
            16 => Some(TransactionTranslatorThinkTime::SixteenBitTimes),
            24 => Some(TransactionTranslatorThinkTime::TwentyFourBitTimes),
            32 => Some(TransactionTranslatorThinkTime::ThirtyTwoBitTimes),
            _ => None,
        }
    }

    /// The think time in full-speed bit times: 8, 16, 24 or 32.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn bit_times(self) -> u8 {
        (self as u8 + 1) * 8
    }
}

/// **What a slot context says about a hub** (xHCI 1.2 section 6.2.2): set once the hub's
/// descriptor is read, so the controller knows the device is a hub.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hub {
    /// The hub's downstream port count, `bNbrPorts` (the Number of Ports field).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Number of Ports")]
    pub port_count: u8,
    /// Whether a high-speed hub has one transaction translator per port and the host selected that
    /// interface (the Multiple Transaction Translators (MTT) field). Ignored for a hub at any other
    /// speed.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "MTT")]
    pub multiple_transaction_translators: bool,
    /// A high-speed hub's think time. Ignored for a hub at any other speed.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub think_time: TransactionTranslatorThinkTime,
}

/// **The transaction translator a low-speed or full-speed device talks through**: the high-speed
/// hub nearest it on its route, and the port on that hub its traffic leaves by (xHCI 1.2 sections
/// 4.3.7 and 4.5.2, Table 6-6, and the Transaction Translator (TT) Hub Slot ID and TT Port Number
/// fields of section 6.2.2).
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TransactionTranslator {
    /// The slot of the high-speed hub.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "TT Hub Slot ID")]
    pub hub_slot: SlotId,
    /// The port on that hub below which the device sits.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "TT Port Number")]
    pub port: NonZeroU8,
    /// Whether that hub has one translator per port (the MTT field of the device's slot context).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "MTT")]
    pub multiple_transaction_translators: bool,
}

/// **A slot context with every field a device behind a hub needs** (xHCI 1.2 section 6.2.2): the
/// route and root port that reach it, whether it is a hub, and the transaction translator a
/// low-speed or full-speed device behind a high-speed hub talks through.
///
/// Build a root port's device with [`SlotContext::on_root_port`], and each device behind a hub with
/// [`SlotContext::behind_hub`] on the hub's own context, which works out the route and the
/// translator. [`SlotContext::double_words`] gives the words for an input context.
///
/// ```
/// use extensible_host_controller_interface::context::{
///     self, EndpointType, Hub, SlotContext, TransactionTranslatorThinkTime,
/// };
/// use extensible_host_controller_interface::{PortNumber, PortSpeed, SlotId};
/// // A high-speed hub with four ports and one translator, on root port 2, in slot 1.
/// let status = context::endpoint_index(0x81);
/// let hub = SlotContext {
///     hub: Some(Hub {
///         port_count: 4,
///         multiple_transaction_translators: false,
///         think_time: TransactionTranslatorThinkTime::EightBitTimes,
///     }),
///     ..SlotContext::on_root_port(PortSpeed::HIGH, PortNumber::new(2).unwrap(), status)
/// };
/// // Configure Endpoint: add the slot context and the status change endpoint.
/// let control = context::input_control(1 | 1 << status.get(), 0);
/// let endpoint = context::endpoint(EndpointType::InterruptIn, 1, 11, 0x9000 | 1, 1);
/// assert_eq!(hub.double_words()[0] >> 26 & 1, 1);
/// // A full-speed keyboard on its port 3: route 3, and the hub's translator.
/// let slot = SlotId::new(1).unwrap();
/// let keyboard = hub
///     .behind_hub(slot, 3, PortSpeed::FULL, context::endpoint_index(0))
///     .unwrap();
/// assert_eq!(keyboard.route.get(), 3);
/// let words = keyboard.double_words();
/// assert_eq!(words[1] >> 16 & 0xff, 2, "the root port the hub is on");
/// assert_eq!(words[2] & 0xffff, 1 | 3 << 8, "the hub's slot and the port below it");
/// # let _ = (control, endpoint);
/// ```
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotContext {
    /// The device's speed id.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub speed: PortSpeed,
    /// The root port the device's route starts from.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Root Hub Port Number")]
    pub root_hub_port: PortNumber,
    /// The route from that root port through hubs to the device.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub route: RouteString,
    /// The highest device context index the slot uses (the Context Entries field).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Context Entries")]
    pub context_entries: DeviceContextIndex,
    /// The device's hub fields, if it is a hub.
    ///
    /// To tell the controller a device is a hub, once its hub descriptor is read, set this field
    /// and hand the slot context to Configure Endpoint with the slot context's add flag set
    /// (`input_control(1, 0)`). xHCI 1.2 section 6.2.2.2 lets that command change the hub fields;
    /// Evaluate Context does not (section 6.2.2.3). The hub's status change endpoint is an ordinary
    /// interrupt `IN` endpoint ([`endpoint`] with [`EndpointType::InterruptIn`]). The same
    /// Configure Endpoint may add it, with its index's add flag set and `context_entries` raised to
    /// reach it.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub hub: Option<Hub>,
    /// The translator a low-speed or full-speed device behind a high-speed hub talks through.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub transaction_translator: Option<TransactionTranslator>,
}

impl SlotContext {
    /// A device on root port `port` at `speed`, whose highest context is `context_entries`: no
    /// route, no hub fields, no translator.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn on_root_port(
        speed: PortSpeed,
        port: PortNumber,
        context_entries: DeviceContextIndex,
    ) -> SlotContext {
        SlotContext {
            speed,
            root_hub_port: port,
            route: RouteString::ROOT,
            context_entries,
            hub: None,
            transaction_translator: None,
        }
    }

    /// **The context of the device at `speed` on port `port` of this hub**, which sits in slot
    /// `hub_slot`, with `context_entries` its highest context. The device keeps the hub's root
    /// port, and its route gains the port as its next tier.
    ///
    /// A low-speed or full-speed device below a high-speed hub talks through that hub's
    /// translator, on this port. Below a full-speed or low-speed hub it talks through the
    /// translator the hub itself uses, if any. A high-speed or faster device uses none.
    ///
    /// `None` if this context is not a hub's, `port` is 0 or past the hub's port count, or the
    /// device has no route: a sixth hub. A port past 15 takes 15 in the route, and its real number
    /// in the translator.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn behind_hub(
        &self,
        hub_slot: SlotId,
        port: u8,
        speed: PortSpeed,
        context_entries: DeviceContextIndex,
    ) -> Option<SlotContext> {
        let Some(hub) = self.hub else {
            return None;
        };
        if port > hub.port_count {
            return None;
        }
        let Some(route) = self.route.downstream(port) else {
            return None;
        };
        let is_slow = speed.get() == PortSpeed::FULL.get() || speed.get() == PortSpeed::LOW.get();
        let transaction_translator = if !is_slow {
            None
        } else if self.speed.get() == PortSpeed::HIGH.get() {
            // `downstream` refused port 0, so this never takes the `None` arm.
            match NonZeroU8::new(port) {
                Some(port) => Some(TransactionTranslator {
                    hub_slot,
                    port,
                    multiple_transaction_translators: hub.multiple_transaction_translators,
                }),
                None => None,
            }
        } else {
            self.transaction_translator
        };
        Some(SlotContext {
            speed,
            root_hub_port: self.root_hub_port,
            route,
            context_entries,
            hub: None,
            transaction_translator,
        })
    }

    /// **The eight words of the slot context**, for an input context. Dword 0 holds the route
    /// (bits 0 to 19), the speed id (20 to 23), MTT (25), Hub (26) and the context entries (27 to
    /// 31); dword 1 the root port (16 to 23) and a hub's port count (24 to 31); dword 2 the
    /// translator's hub slot (0 to 7) and port (8 to 15) and a high-speed hub's think time (16 and
    /// 17). Maximum exit latency, the interrupter target and the words the controller writes are 0.
    ///
    /// MTT is set for a high-speed hub with multiple translators, and for a device whose
    /// translator is one of several in its hub.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[must_use]
    pub const fn double_words(&self) -> [u32; 8] {
        let is_high = self.speed.get() == PortSpeed::HIGH.get();
        let (is_hub, ports, hub_multiple, think_time) = match self.hub {
            Some(hub) => (
                1,
                hub.port_count as u32,
                is_high && hub.multiple_transaction_translators,
                if is_high { hub.think_time as u32 } else { 0 },
            ),
            None => (0, 0, false, 0),
        };
        let (translator, translator_multiple) = match self.transaction_translator {
            Some(t) => (
                t.hub_slot.get() as u32 | (t.port.get() as u32) << 8,
                t.multiple_transaction_translators,
            ),
            None => (0, false),
        };
        let multiple = (hub_multiple || translator_multiple) as u32;
        [
            self.route.get()
                | (self.speed.get() as u32) << 20
                | multiple << 25
                | is_hub << 26
                | (self.context_entries.get() as u32) << 27,
            (self.root_hub_port.get() as u32) << 16 | ports << 24,
            translator | think_time << 16,
            0,
            0,
            0,
            0,
            0,
        ]
    }
}

/// The hub fields of the slot context share no bit with each other or with the fields [`slot`]
/// fills: dword 0's route at 0:19, speed at 20:23, MTT at 25, Hub at 26 and context entries at
/// 27:31; dword 1's root port at 16:23 and port count at 24:31; dword 2's translator slot at
/// 0:7, port at 8:15 and think time at 16:17. The compiler checks it here. The constant-assertion
/// lint is off on purpose: the assertion is constant by construction, and the compiler checking it
/// is its job.
#[allow(clippy::assertions_on_constants, clippy::eq_op, dead_code)]
pub(crate) const HUB_SLOT_CONTEXT_FIELDS_DO_NOT_OVERLAP: () = assert!(
    (0xf_ffffu32 & (0xf << 20)) == 0
        && ((0xf_ffffu32 | 0xf << 20) & (1 << 25)) == 0
        && ((0xf_ffffu32 | 0xf << 20 | 1 << 25) & (1 << 26)) == 0
        && ((0xf_ffffu32 | 0xf << 20 | 3 << 25) & (0x1f << 27)) == 0
        && ((0xffu32 << 16) & (0xff << 24)) == 0
        && (0xffu32 & (0xff << 8)) == 0
        && ((0xffffu32) & (3 << 16)) == 0
);

/// The slot context's USB device number, assigned by Address Device: dword 3's low byte of a slot
/// context the controller wrote.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "USB Device Address")]
pub const fn slot_device_number(context: &[u32; 8]) -> u8 {
    context[3] as u8
}

/// **An endpoint context.** `dequeue_pointer` is the ring's base device address, the address the
/// controller sees, with the consumer cycle in bit 0 (`ProducerRing::dequeue_pointer`). `interval`
/// is already the xHCI exponent (`crate::interrupt_interval`). Three retries on error, which is the
/// specification's suggested value for everything but isochronous.
///
/// `kind` goes in the three bits of the Endpoint Type field (xHCI 1.2 Table 6-9), masked to them,
/// so nothing spills into the reserved bit, Host Initiate Disable or Max Burst Size beside it.
/// Every [`EndpointType`] code fits those bits today; the mask keeps the field its width if a code
/// ever does not.
///
/// ```
/// use extensible_host_controller_interface::context::{self, EndpointType};
///
/// // A boot keyboard's interrupt IN endpoint: 8-byte packets, every 2 to the 3 microframes,
/// // its ring at 0x7000 with consumer cycle 1.
/// let endpoint = context::endpoint(EndpointType::InterruptIn, 8, 3, 0x7000 | 1, 8);
/// assert_eq!(endpoint[0], 3 << 16);
/// assert_eq!(endpoint[1], 3 << 1 | 7 << 3 | 8 << 16);
/// assert_eq!([endpoint[2], endpoint[3]], [0x7001, 0]);
/// ```
///
/// `dequeue_pointer` is a `u64` because bit 0 of it holds the cycle bit.
///
/// Name: ratified 2026-12-17 (UTC).
#[must_use]
pub const fn endpoint(
    kind: EndpointType,
    maximum_packet_size_bytes: u16,
    interval: u8,
    dequeue_pointer: u64,
    average_transfer_request_block_length_bytes: u16,
) -> [u32; 8] {
    // For an interrupt endpoint, the most it moves per service interval: one packet, since a
    // keyboard has no burst. Zero for control.
    let maximum_service_interval_payload = if matches!(kind, EndpointType::Control) {
        0
    } else {
        maximum_packet_size_bytes as u32
    };
    [
        (interval as u32) << 16,
        3 << 1 | (kind as u32 & 0x7) << 3 | (maximum_packet_size_bytes as u32) << 16,
        dequeue_pointer as u32,
        (dequeue_pointer >> 32) as u32,
        average_transfer_request_block_length_bytes as u32 | maximum_service_interval_payload << 16,
        0,
        0,
        0,
    ]
}

/// The endpoint context's fields share no bit: dword 1's error count at 1:2, endpoint type at
/// 3:5 and packet size at 16:31, and dword 4's two `u16` halves, which the compiler checks here;
/// the mutation exclusion for [`endpoint`] names this constant. The constant-assertion lint is
/// off on purpose: the assertion is constant by construction, and the compiler checking it is
/// its job.
#[allow(clippy::assertions_on_constants, clippy::eq_op, dead_code)]
pub(crate) const ENDPOINT_CONTEXT_FIELDS_DO_NOT_OVERLAP: () = assert!(
    ((3u32 << 1) & (0x7 << 3)) == 0
        && ((0x7u32 << 3) & (0xffff << 16)) == 0
        && ((0xffffu32 << 16) & 0xffff) == 0
);

/// Endpoint 0's context with a new packet size, everything else as [`endpoint`] built it for
/// `dequeue_pointer`: what Evaluate Context takes once the device's descriptor has said its
/// size.
///
/// `dequeue_pointer` is a `u64` because bit 0 of it holds the cycle bit.
///
/// Name: ratified 2026-12-17 (UTC).
#[must_use]
pub const fn control_endpoint(maximum_packet_size_bytes: u16, dequeue_pointer: u64) -> [u32; 8] {
    endpoint(
        EndpointType::Control,
        maximum_packet_size_bytes,
        0,
        dequeue_pointer,
        8,
    )
}

/// Whether `speed` is one at which `bMaxPacketSize0` is an exponent.
///
/// Name: ratified 2026-12-17 (UTC).
pub const fn is_superspeed(speed: PortSpeed) -> bool {
    speed.get() == PortSpeed::SUPER.get() || speed.get() == PortSpeed::SUPER_PLUS.get()
}

/// **The `bInterval` of an interrupt endpoint as the xHCI Interval field**, which is an exponent:
/// the period is `2^Interval` microframes of 125 µs (xHCI 1.2 section 6.2.3.6).
/// `descriptor_interval` is the endpoint descriptor's `bInterval`.
///
/// Full- and low-speed devices state the period in 1 ms frames (1 to 255), so the field is the
/// largest exponent whose period does not exceed it. That lands in the specification's 3 (1 ms) to
/// 10 (128 ms) for every `bInterval`, 0 read as 1. High-speed and `SuperSpeed` devices already state an exponent, plus one (1 to 16),
/// so the field is that minus one.
///
/// Name: ratified 2026-12-17 (UTC).
pub const fn interrupt_interval(speed: PortSpeed, descriptor_interval: u8) -> u8 {
    if speed.get() == PortSpeed::FULL.get() || speed.get() == PortSpeed::LOW.get() {
        let microframes = (if descriptor_interval == 0 {
            1
        } else {
            descriptor_interval
        }) as u32
            * 8;
        // 8 to 2040 microframes, so the exponent is 3 to 10 with no clamp.
        (31 - microframes.leading_zeros()) as u8
    } else {
        let clamped_interval = if descriptor_interval == 0 {
            1
        } else if descriptor_interval > 16 {
            16
        } else {
            descriptor_interval
        };
        clamped_interval - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(n: u8) -> DeviceContextIndex {
        DeviceContextIndex::new(n).unwrap()
    }

    #[test]
    fn device_context_indices_interleave_out_and_in() {
        assert_eq!(endpoint_index(0x00), index(1));
        assert_eq!(endpoint_index(0x80), index(1));
        assert_eq!(endpoint_index(0x01), index(2));
        assert_eq!(endpoint_index(0x81), index(3));
        assert_eq!(endpoint_index(0x8f), index(31));
    }

    #[test]
    fn a_slot_context_names_its_port_speed_and_reach() {
        let s = slot(PortSpeed::FULL, PortNumber::new(5).unwrap(), index(3));
        assert_eq!((s[0] >> 20) & 0xf, 1);
        assert_eq!(s[0] >> 27, 3);
        assert_eq!(s[1] >> 16, 5);
    }

    #[test]
    fn an_interrupt_endpoint_context_carries_type_size_interval_and_ring() {
        let e = endpoint(EndpointType::InterruptIn, 8, 6, 0x1234_5000 | 1, 8);
        assert_eq!((e[0] >> 16) & 0xff, 6);
        assert_eq!((e[1] >> 3) & 7, 7);
        assert_eq!((e[1] >> 1) & 3, 3);
        assert_eq!(e[1] >> 16, 8);
        assert_eq!(e[2], 0x1234_5001);
        assert_eq!(e[4], 8 | 8 << 16);
        // A ring above 4 GiB: dword 3 is the dequeue pointer's high half.
        assert_eq!(
            endpoint(EndpointType::InterruptIn, 8, 6, 0x5_0000_1000, 8)[3],
            5
        );
    }

    /// **Drop flags first, add flags second** (xHCI 1.2 section 6.2.5.1): the controller reads
    /// dword 0 as the contexts to drop, so swapping them would ask Configure Endpoint to remove
    /// the endpoint the caller meant to add.
    #[test]
    fn the_input_control_context_puts_drop_before_add() {
        assert_eq!(input_control(0b11, 0b100), [0b100, 0b11, 0, 0, 0, 0, 0, 0]);
    }

    /// Endpoint 0 is a control endpoint with three retries, no service-interval payload, and an
    /// eight-byte average TRB (the setup packet), whatever packet size it is given.
    #[test]
    fn endpoint_zero_is_control_with_no_periodic_payload() {
        for packet in [8u16, 64, 512] {
            let e = control_endpoint(packet, 0x6000 | 1);
            assert_eq!((e[1] >> 3) & 7, EndpointType::Control as u32);
            assert_eq!((e[1] >> 1) & 3, 3);
            assert_eq!(e[1] >> 16, u32::from(packet));
            assert_eq!(e[4], 8, "average TRB 8, max ESIT payload 0");
            assert_eq!(e[0], 0, "no interval");
        }
    }

    /// The device number the controller assigned, read back from the slot context it wrote; and which
    /// speeds state `bMaxPacketSize0` as an exponent.
    #[test]
    fn the_assigned_device_number_and_the_superspeed_test() {
        assert_eq!(slot_device_number(&[0, 0, 0, 0x0800_0005, 0, 0, 0, 0]), 5);
        assert!(is_superspeed(PortSpeed::SUPER) && is_superspeed(PortSpeed::SUPER_PLUS));
        assert!(
            !is_superspeed(PortSpeed::HIGH)
                && !is_superspeed(PortSpeed::FULL)
                && !is_superspeed(PortSpeed::LOW)
        );
    }

    fn high_speed_hub(ports: u8, multiple: bool) -> SlotContext {
        SlotContext {
            hub: Some(Hub {
                port_count: ports,
                multiple_transaction_translators: multiple,
                think_time: TransactionTranslatorThinkTime::SixteenBitTimes,
            }),
            ..SlotContext::on_root_port(PortSpeed::HIGH, PortNumber::new(2).unwrap(), index(3))
        }
    }

    fn slot_id(n: u8) -> SlotId {
        SlotId::new(n).unwrap()
    }

    /// Route strings from USB 3.2 section 8.9: four bits a tier, the tier nearest the root lowest.
    #[test]
    fn a_route_string_adds_one_tier_per_hub() {
        let mut route = RouteString::ROOT;
        for (tier, port) in [1u8, 15, 2, 9, 4].into_iter().enumerate() {
            assert_eq!(route.tier_count() as usize, tier);
            route = route.downstream(port).unwrap();
        }
        assert_eq!(route.get(), 0x4_92f1);
        assert_eq!(route.tier_count(), RouteString::MAXIMUM_TIERS);
        assert_eq!(route.downstream(1), None, "a sixth hub has no route");
        assert_eq!(RouteString::ROOT.downstream(0), None);
        assert_eq!(
            RouteString::ROOT.downstream(16).map(RouteString::get),
            Some(15)
        );
        assert_eq!(
            RouteString::ROOT.downstream(255).map(RouteString::get),
            Some(15)
        );
        assert_eq!(
            RouteString::ROOT.downstream(15).map(RouteString::get),
            Some(0xf)
        );
    }

    #[test]
    fn a_route_string_refuses_a_gap_or_a_twenty_first_bit() {
        assert_eq!(RouteString::new(0).map(RouteString::get), Some(0));
        assert_eq!(
            RouteString::new(0xf_ffff).map(RouteString::tier_count),
            Some(5)
        );
        assert_eq!(RouteString::new(0x10_0000), None);
        assert_eq!(RouteString::new(0x1f_ffff), None);
        assert_eq!(RouteString::new(0x10), None);
        assert_eq!(RouteString::new(0x1_0001), None);
        assert_eq!(RouteString::new(0x21).map(RouteString::tier_count), Some(2));
    }

    #[test]
    fn the_think_time_is_its_bit_times_over_eight_minus_one() {
        for (bit_times, code) in [(8u8, 0u8), (16, 1), (24, 2), (32, 3)] {
            let think = TransactionTranslatorThinkTime::from_bit_times(bit_times).unwrap();
            assert_eq!(think as u8, code);
            assert_eq!(think.bit_times(), bit_times);
        }
        for refused in [0u8, 4, 7, 9, 12, 33, 40, 255] {
            assert_eq!(
                TransactionTranslatorThinkTime::from_bit_times(refused),
                None
            );
        }
    }

    /// A device on a root port gives the words [`slot`] does.
    #[test]
    fn a_root_port_context_is_the_plain_slot_context() {
        for speed in [
            PortSpeed::LOW,
            PortSpeed::FULL,
            PortSpeed::HIGH,
            PortSpeed::SUPER,
        ] {
            let port = PortNumber::new(7).unwrap();
            assert_eq!(
                SlotContext::on_root_port(speed, port, index(5)).double_words(),
                slot(speed, port, index(5))
            );
        }
    }

    /// A high-speed hub sets Hub, its port count, MTT when the host chose multiple translators, and
    /// its think time; dword 2's translator fields stay 0, since a high-speed hub uses none.
    #[test]
    fn a_high_speed_hub_context_carries_its_ports_think_time_and_translators() {
        let w = high_speed_hub(7, true).double_words();
        assert_eq!(w[0], 3 << 20 | 1 << 25 | 1 << 26 | 3 << 27);
        assert_eq!(w[1], 2 << 16 | 7 << 24);
        assert_eq!(w[2], 1 << 16);
        assert_eq!(w[3..], [0; 5]);
        let single = high_speed_hub(4, false).double_words();
        assert_eq!(single[0] >> 25 & 1, 0);
        assert_eq!(single[1] >> 24, 4);
    }

    /// A full-speed hub has no translator to describe: its MTT and think time stay 0 whatever the
    /// caller put there, and only Hub and the port count are set.
    #[test]
    fn a_full_speed_hub_context_has_no_think_time_or_multiple_translators() {
        let hub = SlotContext {
            speed: PortSpeed::FULL,
            ..high_speed_hub(4, true)
        };
        let w = hub.double_words();
        assert_eq!(w[0], 1 << 20 | 1 << 26 | 3 << 27);
        assert_eq!(w[1], 2 << 16 | 4 << 24);
        assert_eq!(w[2], 0);
    }

    /// The translator rule of xHCI 1.2 sections 4.3.7 and 4.5.2 and Table 6-6: a slow device below a high-speed hub uses
    /// that hub's translator on its own port, with the hub's MTT; a fast one uses none.
    #[test]
    fn a_slow_device_below_a_high_speed_hub_uses_its_translator() {
        let hub = high_speed_hub(15, true);
        let keyboard = hub
            .behind_hub(slot_id(9), 15, PortSpeed::LOW, index(1))
            .unwrap();
        assert_eq!(keyboard.route.get(), 0xf);
        assert_eq!(keyboard.root_hub_port, PortNumber::new(2).unwrap());
        assert_eq!(keyboard.hub, None);
        let w = keyboard.double_words();
        assert_eq!(w[0], 0xf | 2 << 20 | 1 << 25 | 1 << 27);
        assert_eq!(w[1], 2 << 16);
        assert_eq!(w[2], 9 | 15 << 8);

        let single = high_speed_hub(4, false)
            .behind_hub(slot_id(9), 4, PortSpeed::FULL, index(1))
            .unwrap()
            .double_words();
        assert_eq!(single[0] >> 25 & 1, 0);
        assert_eq!(single[2], 9 | 4 << 8);

        let disk = hub
            .behind_hub(slot_id(9), 1, PortSpeed::HIGH, index(1))
            .unwrap();
        assert_eq!(disk.transaction_translator, None);
        assert_eq!(disk.double_words()[2], 0);
    }

    /// Below a full-speed hub, a device inherits whatever translator the hub uses: none on a root
    /// port, or the high-speed hub's above it, on the port the full-speed hub hangs from.
    #[test]
    fn a_device_below_a_full_speed_hub_inherits_its_translator() {
        let mut full_hub = SlotContext {
            speed: PortSpeed::FULL,
            ..high_speed_hub(4, false)
        };
        let below_root = full_hub
            .behind_hub(slot_id(3), 2, PortSpeed::FULL, index(1))
            .unwrap();
        assert_eq!(below_root.transaction_translator, None);

        full_hub = high_speed_hub(4, true)
            .behind_hub(slot_id(1), 3, PortSpeed::FULL, index(3))
            .unwrap();
        full_hub.hub = Some(Hub {
            port_count: 4,
            multiple_transaction_translators: false,
            think_time: TransactionTranslatorThinkTime::EightBitTimes,
        });
        let keyboard = full_hub
            .behind_hub(slot_id(5), 4, PortSpeed::LOW, index(1))
            .unwrap();
        assert_eq!(keyboard.route.get(), 0x43);
        assert_eq!(
            keyboard.transaction_translator,
            full_hub.transaction_translator
        );
        assert_eq!(keyboard.double_words()[2], 1 | 3 << 8);
        assert_eq!(keyboard.double_words()[0] >> 25 & 1, 1);
    }

    #[test]
    fn behind_hub_refuses_a_non_hub_a_missing_port_and_a_route_beyond_five_hubs() {
        let hub = high_speed_hub(4, false);
        let device =
            SlotContext::on_root_port(PortSpeed::HIGH, PortNumber::new(1).unwrap(), index(1));
        assert_eq!(
            device.behind_hub(slot_id(1), 1, PortSpeed::FULL, index(1)),
            None
        );
        assert_eq!(
            hub.behind_hub(slot_id(1), 0, PortSpeed::FULL, index(1)),
            None
        );
        assert_eq!(
            hub.behind_hub(slot_id(1), 5, PortSpeed::FULL, index(1)),
            None
        );
        assert!(
            hub.behind_hub(slot_id(1), 4, PortSpeed::FULL, index(1))
                .is_some()
        );
        // A port past 15 takes 15 in the route and keeps its number in the translator (xHCI 1.2
        // Table 6-4, footnote 106).
        let wide = high_speed_hub(20, false);
        let far = wide
            .behind_hub(slot_id(1), 20, PortSpeed::FULL, index(1))
            .unwrap();
        assert_eq!(far.route.get(), 0xf);
        assert_eq!(far.transaction_translator.unwrap().port.get(), 20);
        assert_eq!(far.double_words()[2] >> 8 & 0xff, 20);
        let deep = SlotContext {
            route: RouteString::new(0x1_1111).unwrap(),
            ..hub
        };
        assert_eq!(
            deep.behind_hub(slot_id(1), 1, PortSpeed::FULL, index(1)),
            None
        );
    }

    #[test]
    fn offsets_follow_the_context_size() {
        assert_eq!(input_offset(1, 32), 32);
        assert_eq!(input_offset(2, 64), 128);
        assert_eq!(device_offset(3, 32), 96);
    }
}
