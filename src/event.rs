//! **An event the controller wrote**, decoded.
//!
//! Reach for it after the event ring says an entry is ready, to learn what the controller reported.

use super::*;
use memory_address_kinds::VirtualDeviceAddress;

/// **One event, decoded.** The fields a caller uses, by event type: every event TRB type the
/// specification defines has a variant of its own (xHCI 1.2 section 6.4.2), and reserved and
/// vendor-defined types decode as [`Other`](Self::Other). Bits the specification reserves are
/// never read.
///
/// Name: ratified 2026-12-17 (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Event {
    /// A transfer finished (or failed), and the TRB that asked for the event was a transfer TRB:
    /// a Transfer Event whose Event Data bit is clear (xHCI 1.2 section 6.4.2.1).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[non_exhaustive]
    Transfer {
        /// The device address (the address the controller sees) of the TRB it was about, or 0 when
        /// the controller has no TRB to name (see [`CompletionCode::RING_UNDERRUN`]).
        ///
        /// Name: ratified 2026-12-17 (UTC).
        transfer_request_block: VirtualDeviceAddress,
        /// Bytes *not* transferred: zero for a full buffer, positive for a short packet. With
        /// [`CompletionCode::STOPPED_SHORT_PACKET`] it counts the bytes transferred instead, as
        /// [`EventData`](Self::EventData)'s `transferred_length_bytes` does.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        residual_bytes: u32,
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
        /// The device slot, or `None` when the field reads 0, the reserved slot id.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        slot: Option<SlotId>,
        /// The endpoint's device context index (1 for endpoint 0), or `None` when the field reads
        /// 0, which names no endpoint.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        endpoint: Option<DeviceContextIndex>,
    },
    /// A transfer reached an Event Data TRB: a Transfer Event whose Event Data bit (bit 2 of
    /// dword 3) is set (xHCI 1.2 section 6.4.2.1). Its pointer field holds the value the caller
    /// put in that Event Data TRB, not a TRB address, and its length field counts the bytes
    /// transferred, not those left over.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Event Data")]
    #[doc(alias = "ED")]
    #[non_exhaustive]
    EventData {
        /// The Event Data TRB's 64-bit Event Data field, as the caller wrote it.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        data: u64,
        /// Bytes transferred since the previous Event Data TRB of the same transfer descriptor,
        /// or since its start: the controller's Event Data Transfer Length Accumulator.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        #[doc(alias = "EDTLA")]
        #[doc(alias = "Event Data Transfer Length Accumulator")]
        transferred_length_bytes: u32,
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
        /// The device slot, or `None` when the field reads 0, the reserved slot id.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        slot: Option<SlotId>,
        /// The endpoint's device context index (1 for endpoint 0), or `None` when the field reads
        /// 0, which names no endpoint.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        endpoint: Option<DeviceContextIndex>,
    },
    /// A command finished (xHCI 1.2 section 6.4.2.2).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Command Completion Event")]
    #[non_exhaustive]
    Command {
        /// The device address of the command TRB. Its low four bits are reserved, so they read
        /// as 0 whatever the controller wrote there.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        transfer_request_block: VirtualDeviceAddress,
        /// The 24-bit Command Completion Parameter, which a command defines for itself: no
        /// command the crate builds defines one, and for those it reads 0.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        #[doc(alias = "Command Completion Parameter")]
        parameter: u32,
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
        /// The slot it concerns: for Enable Slot, the slot the controller chose. `None` when the
        /// field reads 0: a command that names no slot, or an Enable Slot the controller refused.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        slot: Option<SlotId>,
        /// The virtual function that generated the event (xHCI 1.2 chapter 8), or 0 when virtual
        /// functions are not enabled.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        #[doc(alias = "VF ID")]
        virtual_function: u8,
    },
    /// A port's status changed: the caller reads `PORTSC` to learn how (xHCI 1.2 section 6.4.2.3).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Port Status Change Event")]
    #[non_exhaustive]
    PortStatus {
        /// The port, or `None` when the field reads 0, the reserved port number.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        port: Option<PortNumber>,
        /// The completion code: [`CompletionCode::SUCCESS`] from a controller that follows the
        /// specification.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
    },
    /// The slot should evaluate the bandwidth its periodic endpoints need (xHCI 1.2 section
    /// 6.4.2.4). The controller posts one for each candidate device after the caller issues a
    /// Negotiate Bandwidth command (section 4.6.13), so that bandwidth nobody uses is given back.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Bandwidth Request Event")]
    #[non_exhaustive]
    BandwidthRequest {
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
        /// The device slot, or `None` when the field reads 0, the reserved slot id.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        slot: Option<SlotId>,
    },
    /// A virtual function wrote a doorbell that the controller emulates, reported to the software
    /// that manages the virtual functions (xHCI 1.2 section 6.4.2.5).
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Doorbell Event")]
    #[non_exhaustive]
    Doorbell {
        /// The five-bit reason: the value written to the doorbell's DB Target field.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        #[doc(alias = "DB Reason")]
        reason: u8,
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
        /// The slot whose doorbell rang, or `None` when the field reads 0: the host controller's
        /// own doorbell, which serves the command ring.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        slot: Option<SlotId>,
        /// The virtual function that rang it.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        #[doc(alias = "VF ID")]
        virtual_function: u8,
    },
    /// The controller reports a condition of its own (xHCI 1.2 section 6.4.2.6), named by the
    /// code: [`CompletionCode::EVENT_RING_FULL_ERROR`] when the event ring filled and events were
    /// lost.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Host Controller Event")]
    #[non_exhaustive]
    HostController {
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
    },
    /// A USB 3 device sent a Device Notification transaction packet, and the controller passes it
    /// on (xHCI 1.2 section 6.4.2.7). The controller sends these only for the notification types
    /// the caller enabled in `DNCTRL`.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "Device Notification Event")]
    #[non_exhaustive]
    DeviceNotification {
        /// The four-bit Notification Type of the packet, such as 1 for Function Wake (USB 3.2
        /// section 8.5.6).
        ///
        /// Name: ratified 2026-12-17 (UTC).
        notification_type: u8,
        /// The packet's bytes 5 to 11, the data that follows the type: byte 5 is the low byte of
        /// this value, and the top byte is 0.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        #[doc(alias = "Device Notification Data")]
        data: u64,
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
        /// The slot of the device that sent it, or `None` when the field reads 0, the reserved
        /// slot id.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        slot: Option<SlotId>,
    },
    /// The microframe index register (`MFINDEX`) wrapped from 3FFFh to 0 (xHCI 1.2 section
    /// 6.4.2.8), so a caller that counts time in microframes adds one lap of 2048 milliseconds.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[doc(alias = "MFINDEX Wrap Event")]
    #[non_exhaustive]
    MicroframeIndexWrap {
        /// The completion code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        code: CompletionCode,
    },
    /// Any other type code: a type the specification reserves, a vendor-defined type, or a type
    /// that names no event at all.
    ///
    /// Name: ratified 2026-12-17 (UTC).
    #[non_exhaustive]
    Other {
        /// Its type code.
        ///
        /// Name: ratified 2026-12-17 (UTC).
        kind: u8,
    },
}

/// An event's pointer halves share no bit (dword 0 below, dword 1 shifted above bit 32), which
/// the compiler checks here; the mutation exclusion for [`Event::decode`] names this constant.
/// The constant-assertion lint is off on purpose: the assertion is constant by construction, and
/// the compiler checking it is its job.
#[allow(clippy::assertions_on_constants, clippy::eq_op)]
// This module is private, so nothing in the crate's code reads the constant; the mutation-testing
// exclusion for `Event::decode` refers to it by name, which is why it stays despite the dead-code
// allowance. Removing it leaves that exclusion without its justification.
#[allow(dead_code)]
pub(crate) const EVENT_POINTER_HALVES_DO_NOT_OVERLAP: () =
    assert!((((u32::MAX as u64) << 32) & u32::MAX as u64) == 0);

/// The Transfer Event's Event Data bit, in dword 3 (xHCI 1.2 section 6.4.2.1).
const EVENT_DATA_MASK: u32 = 1 << 2;

impl Event {
    /// Decode an event TRB. Total: every input is some variant.
    ///
    /// ```
    /// use extensible_host_controller_interface::{
    ///     CompletionCode, Event, SlotId, TransferRequestBlock,
    /// };
    /// use memory_address_kinds::VirtualDeviceAddress;
    ///
    /// // A Command Completion Event (type 33): the command at 0x1000 succeeded, for slot 1.
    /// let written = TransferRequestBlock::from_double_words([0x1000, 0, 1 << 24, 1 << 24 | 33 << 10 | 1]);
    /// match Event::decode(written) {
    ///     Event::Command { transfer_request_block, code, slot, .. } => {
    ///         assert_eq!(transfer_request_block, VirtualDeviceAddress::new(0x1000));
    ///         assert_eq!(code, CompletionCode::SUCCESS);
    ///         assert_eq!(slot, SlotId::new(1));
    ///     }
    ///     other => panic!("not a command completion: {other:?}"),
    /// }
    /// ```
    ///
    /// Name: ratified 2026-12-17 (UTC).
    pub const fn decode(transfer_request_block: TransferRequestBlock) -> Event {
        let words = transfer_request_block.0;
        let pointer = words[0] as u64 | (words[1] as u64) << 32;
        let length = words[2] & 0x00ff_ffff;
        let code = CompletionCode::new((words[2] >> 24) as u8);
        let slot = SlotId::new((words[3] >> 24) as u8);
        let virtual_function = (words[3] >> 16) as u8;
        match transfer_request_block.kind() {
            transfer_request_block_type::TRANSFER_EVENT => {
                let endpoint = DeviceContextIndex::new(((words[3] >> 16) & 0x1f) as u8);
                if words[3] & EVENT_DATA_MASK == 0 {
                    Event::Transfer {
                        transfer_request_block: VirtualDeviceAddress::new(pointer),
                        residual_bytes: length,
                        code,
                        slot,
                        endpoint,
                    }
                } else {
                    Event::EventData {
                        data: pointer,
                        transferred_length_bytes: length,
                        code,
                        slot,
                        endpoint,
                    }
                }
            }
            transfer_request_block_type::COMMAND_COMPLETION => Event::Command {
                transfer_request_block: VirtualDeviceAddress::new(pointer & !0xf),
                parameter: length,
                code,
                slot,
                virtual_function,
            },
            transfer_request_block_type::PORT_STATUS_CHANGE => Event::PortStatus {
                port: PortNumber::new((words[0] >> 24) as u8),
                code,
            },
            transfer_request_block_type::BANDWIDTH_REQUEST => {
                Event::BandwidthRequest { code, slot }
            }
            transfer_request_block_type::DOORBELL => Event::Doorbell {
                reason: (words[0] & 0x1f) as u8,
                code,
                slot,
                virtual_function,
            },
            transfer_request_block_type::HOST_CONTROLLER_EVENT => Event::HostController { code },
            transfer_request_block_type::DEVICE_NOTIFICATION => Event::DeviceNotification {
                notification_type: ((words[0] >> 4) & 0xf) as u8,
                data: pointer >> 8,
                code,
                slot,
            },
            transfer_request_block_type::MICROFRAME_INDEX_WRAP => {
                Event::MicroframeIndexWrap { code }
            }
            kind => Event::Other { kind },
        }
    }
}
