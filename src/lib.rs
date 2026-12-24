#![no_std]
#![forbid(unsafe_code)]
//! **The extensible host controller interface (xHCI), as pure logic**: everything a USB host
//! controller driver computes, with nothing it touches. The caller maps the register file and the
//! direct memory access (DMA) memory and performs every access to them; this is the arithmetic
//! between.
//!
//! [`registers`] and [`Capabilities`] name the registers; a Transfer Request Block (TRB, [`TransferRequestBlock`]), [`Event`], [`ProducerRing`] and
//! [`EventRing`] are the ring discipline (xHCI 1.2, chapters 4 and 6); [`context`] holds slot and
//! endpoint contexts; [`extended_capabilities`] holds the extended capability ids; [`port`] is the
//! port status register.
//!
//! # EXAMPLES
//!
//! Decode the capability registers, then place a TRB on a command ring:
//!
//! ```
//! use extensible_host_controller_interface::{
//!     Capabilities, PortNumber, ProducerRing, TransferRequestBlock,
//! };
//! use memory_address_kinds::VirtualDeviceAddress;
//!
//! // QEMU's qemu-xhci: 0x40 bytes of capability registers, 64 slots, 16 interrupters and 8
//! // ports, runtime at 0x1000, doorbells at 0x2000.
//! let capabilities = Capabilities::decode(0x0100_0040, 0x0800_1040, 0, 0x0000_7000, 0x2000, 0x1000);
//! let port_1 = PortNumber::new(1).unwrap();
//! assert_eq!(capabilities.port_status_and_control(port_1), Some(0x440));
//! assert_eq!(capabilities.doorbell(0), Some(0x2000));
//!
//! // A four-entry command ring: three usable slots, then a link TRB back to the first.
//! let mut ring = ProducerRing::new(VirtualDeviceAddress::new(0x1000), 4);
//! let placement = ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
//! assert_eq!((placement.index, placement.link), (0, None));
//! // Write the TRB to entry 0 through your own mapping, then ring doorbell 0.
//! assert_eq!(ring.entry_direct_memory_access_bus_address(placement.index), VirtualDeviceAddress::new(0x1000));
//! // When the Command Completion Event names that TRB, report it.
//! ring.complete(VirtualDeviceAddress::new(0x1000)).unwrap();
//! ```
//!
//! `examples/fake_controller.rs` in the repository runs whole control transfers against a
//! simulated controller, and `examples/boot_keyboard_layout.rs` lays out one driver's DMA region.
//! The crate itself fixes no layout.

//!
//! An address the controller uses (a ring, a TRB, a buffer, a context) is a
//! [`VirtualDeviceAddress`](memory_address_kinds::VirtualDeviceAddress): the address as the controller
//! sees it. An input-output memory management unit (IOMMU) or a host bridge may translate it to a
//! physical address; where neither does, the two are equal. A value that also carries a cycle bit,
//! such as [`ProducerRing::dequeue_pointer`], is a `u64`.

//! # BUGS
//!
//! - No streams, isochronous or bulk: the TRBs a keyboard needs and nothing more.
//! - Speeds are the default ids, the associated constants of [`PortSpeed`]: a controller whose
//!   [`extended_capabilities::SupportedProtocol::speed_id_count`] is not 0 defines its own, and
//!   nothing here decodes its Protocol Speed ID dwords.
//! - A `SuperSpeed` device behind a `SuperSpeed` hub of a higher rank takes no translator from
//!   [`context::SlotContext::behind_hub`], though xHCI 1.2 Table 6-6 fills those fields for it.
//! - [`ProducerRing::try_enqueue`] refuses at [`ProducerRing::capacity`] only while the caller
//!   reports every completion through [`ProducerRing::complete`]; the ring cannot see the
//!   controller's dequeue pointer.
//! - The TRB builders do not check the 64 KiB rule (xHCI 1.2 section 6.4.1);
//!   [`fits_one_transfer_request_block`] says whether a buffer crosses a boundary.
//!
//! Name: ratified 2026-12-17 (UTC).

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;

/// **Slot and endpoint contexts** (xHCI 1.2 section 6.2): what the caller tells the controller about a
/// device and its endpoints.
///
/// A *device context* is an array of contexts the controller owns once a device is addressed: the
/// slot context, then one endpoint context per device context index (DCI), where endpoint 0 is DCI 1,
/// endpoint `n` `OUT` is `2n` and `IN` is `2n + 1`. An *input context* is what the caller hands a
/// command: an input control context saying which contexts to add or drop, then a slot context
/// and endpoint contexts in the same order, one index along. A context is 32 or 64 bytes depending
/// on the controller (`HCCPARAMS1.CSZ`); only the first 32 carry fields.
///
/// Reach for it when building the input context for Address Device or Configure Endpoint, and
/// when finding a device's endpoint in its device context.
///
/// Name: ratified 2026-12-17 (UTC).
pub mod context;

/// **Extended capability ids** (xHCI 1.2 section 7): the ids in the list that starts at
/// [`Capabilities::extended`](crate::Capabilities::extended), for
/// [`find_extended`](crate::registers::find_extended) to look for, and
/// [`SupportedProtocol`](crate::extended_capabilities::SupportedProtocol), the decoder a driver
/// reaches for to learn which root hub ports are USB 2 and which USB 3.
///
/// Reach for it during bring-up, to find the firmware handoff and to sort the root hub ports by
/// protocol before resetting any of them.
///
/// Name: ratified 2026-12-17 (UTC).
pub mod extended_capabilities;

/// **The port status and control register** (`PORTSC`, xHCI 1.2 section 5.4.8), and the trap in it.
///
/// Half its bits are write-one-to-clear, and one of those is Port Enabled: writing back what was
/// read, with a single bit added, **disables the port** and acknowledges every pending change
/// nobody has looked at yet. So a write is always [`write_value`](crate::port::write_value): the
/// bits that are safe to write back, plus the one the caller means.
///
/// Reach for it whenever reading or writing a port status register: on a Port Status Change
/// Event, to reset a port, and to debounce a connection.
///
/// Name: ratified 2026-12-17 (UTC).
pub mod port;

/// **Register offsets and the capability registers' facts** (xHCI 1.2 section 5).
///
/// The register file has four parts, each found from the one before: the **capability** registers
/// at offset 0 (read-only facts about this controller), the **operational** registers at
/// `CAPLENGTH` (run, reset, ring bases, then one register set per port at 0x400), the **runtime**
/// registers at `RTSOFF` (one set per interrupter, from 0x20), and the **doorbell array** at
/// `DBOFF` (one 32-bit doorbell per device slot, slot 0 being the command ring's).
///
/// Reach for it first: every register access the caller makes takes its offset from here, from
/// halting and resetting the controller to ringing a doorbell.
///
/// Name: ratified 2026-12-17 (UTC).
pub mod registers;

pub use registers::Capabilities;

/// **How long to wait for [`registers::STATUS_HALTED`]** after clearing [`registers::COMMAND_RUN`]. The controller halts
/// within 16 ms (xHCI 1.2 section 5.4.1, Table 5-20); this crate allows twice that. OpenBSD's
/// `xhci_reset` allows 100 ms (`sys/dev/usb/xhci.c` 1.136).
///
/// Name: ratified 2026-12-17 (UTC).
pub const HALT_TIMEOUT_MILLISECONDS: u64 = 32;
/// **How long to wait for [`registers::COMMAND_RESET`] and then [`registers::STATUS_NOT_READY`] to clear** after a
/// reset. The specification sets no bound; ten seconds is this crate's own choice. OpenBSD's
/// `xhci_reset` allows 100 ms for both (`sys/dev/usb/xhci.c` 1.136).
///
/// Name: ratified 2026-12-17 (UTC).
pub const CONTROLLER_RESET_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// **How long to wait for a Command Completion Event** after ringing doorbell 0. Five seconds, the
/// limit USB 3.2 section 9.2.6.1 puts on a request; OpenBSD's `XHCI_CMD_TIMEOUT` allows 500 ms
/// (`sys/dev/usb/xhcivar.h` 1.17).
///
/// Name: ratified 2026-12-17 (UTC).
pub const COMMAND_COMPLETION_TIMEOUT_MILLISECONDS: u64 = 5000;

/// **The class code of every xHCI controller on Peripheral Component Interconnect (PCI)**: base
/// class 0Ch (serial bus), subclass 03h (Universal Serial Bus), programming interface 30h (this
/// specification's register interface), as the 24 bits of the Class Code register.
///
/// A controller's vendor and device identifiers say who built it, and there are hundreds; the
/// class code is the one identity xHCI 1.2 section 5.2.1 requires of all of them, so it is how a
/// bus walk finds the controllers this crate drives.
///
/// Name: ratified 2026-12-17 (UTC).
pub const CLASS_CODE: u32 = 0x0c_03_30;

/// Transfer Request Block (TRB) type codes (xHCI 1.2 Table 6-91). Reach for them when comparing
/// [`TransferRequestBlock::kind`] or an [`Event::Other`] type against a named code.
///
/// Name: ratified 2026-12-17 (UTC).
pub mod transfer_request_block_type;

#[cfg(test)]
mod tests;

mod completion;
mod event;
mod identity;
mod ring;
mod transfer_request_block;

pub use completion::CompletionCode;
pub use context::interrupt_interval;
pub use event::Event;
pub use identity::{DeviceContextIndex, PortNumber, PortSpeed, SlotId};
pub use ring::{
    CompleteError, EventRing, NewRingError, ProducerRing, TransferRequestBlockPlacement,
};
pub use transfer_request_block::{
    Direction, TransferByteCount, TransferRequestBlock, TransferType,
    fits_one_transfer_request_block,
};

#[cfg(kani)]
mod verification;
