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
//!
//! // QEMU's qemu-xhci: 0x40 bytes of capability registers, 64 slots, 16 interrupters and 8
//! // ports, runtime at 0x1000, doorbells at 0x2000.
//! let capabilities = Capabilities::decode(0x0100_0040, 0x0800_1040, 0, 0x0000_7000, 0x2000, 0x1000);
//! let port_1 = PortNumber::new(1).unwrap();
//! assert_eq!(capabilities.port_status_and_control(port_1), Some(0x440));
//! assert_eq!(capabilities.doorbell(0), Some(0x2000));
//!
//! // A four-entry command ring: three usable slots, then a link TRB back to the first.
//! let mut ring = ProducerRing::new(0x1000, 4);
//! let placement = ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
//! assert_eq!((placement.index, placement.link), (0, None));
//! // Write placement.transfer_request_block at this address, then ring doorbell 0.
//! assert_eq!(ring.entry_physical_address(placement.index), 0x1000);
//! // When the Command Completion Event names that TRB, report it.
//! ring.complete(0x1000).unwrap();
//! ```
//!
//! `examples/fake_controller.rs` in the repository runs whole control transfers against a
//! simulated controller, and `examples/boot_keyboard_layout.rs` lays out one driver's DMA region.
//! The crate itself fixes no layout.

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

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;

pub mod context;
pub mod extended_capabilities;
pub mod port;
pub mod registers;

pub use registers::Capabilities;

/// **How long to wait for [`registers::STATUS_HALTED`]** after clearing [`registers::COMMAND_RUN`]. The controller halts
/// within 16 ms (xHCI 1.2 section 5.4.1, Table 5-20); this crate allows twice that. OpenBSD's
/// `xhci_reset` allows 100 ms (`sys/dev/usb/xhci.c` 1.136).
pub const HALT_TIMEOUT_MILLISECONDS: u64 = 32;
/// **How long to wait for [`registers::COMMAND_RESET`] and then [`registers::STATUS_NOT_READY`] to clear** after a
/// reset. The specification sets no bound; ten seconds is this crate's own choice. OpenBSD's
/// `xhci_reset` allows 100 ms for both (`sys/dev/usb/xhci.c` 1.136).
pub const CONTROLLER_RESET_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// **How long to wait for a Command Completion Event** after ringing doorbell 0. Five seconds, the
/// limit USB 3.2 section 9.2.6.1 puts on a request; OpenBSD's `XHCI_CMD_TIMEOUT` allows 500 ms
/// (`sys/dev/usb/xhcivar.h` 1.17).
pub const COMMAND_COMPLETION_TIMEOUT_MILLISECONDS: u64 = 5000;

/// **The class code of every xHCI controller on Peripheral Component Interconnect (PCI)**: base
/// class 0Ch (serial bus), subclass 03h (Universal Serial Bus), programming interface 30h (this
/// specification's register interface), as the 24 bits of the Class Code register.
///
/// A controller's vendor and device identifiers say who built it, and there are hundreds; the
/// class code is the one identity xHCI 1.2 section 5.2.1 requires of all of them, so it is how a
/// bus walk finds the controllers this crate drives.
pub const CLASS_CODE: u32 = 0x0c_03_30;

/// Transfer Request Block (TRB) type codes (xHCI 1.2 Table 6-91). Reach for them when comparing
/// [`TransferRequestBlock::kind`] or an [`Event::Other`] type against a named code.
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
