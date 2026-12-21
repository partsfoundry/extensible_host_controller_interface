/// Normal: a data buffer on a bulk or interrupt ring.
///
/// Name: ratified 2026-12-17 (UTC).
pub const NORMAL: u8 = 1;
/// Setup Stage of a control transfer.
///
/// Name: ratified 2026-12-17 (UTC).
pub const SETUP: u8 = 2;
/// Data Stage of a control transfer.
///
/// Name: ratified 2026-12-17 (UTC).
pub const DATA: u8 = 3;
/// Status Stage of a control transfer.
///
/// Name: ratified 2026-12-17 (UTC).
pub const STATUS: u8 = 4;
/// Link: the producer ring's way back to its start.
///
/// Name: ratified 2026-12-17 (UTC).
pub const LINK: u8 = 6;
/// Enable Slot command.
///
/// Name: ratified 2026-12-17 (UTC).
pub const ENABLE_SLOT: u8 = 9;
/// Disable Slot command.
///
/// Name: ratified 2026-12-17 (UTC).
pub const DISABLE_SLOT: u8 = 10;
/// Address Device command.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "Address Device")]
pub const DEVICE_ADDRESSING_COMMAND: u8 = 11;
/// Configure Endpoint command.
///
/// Name: ratified 2026-12-17 (UTC).
pub const CONFIGURE_ENDPOINT: u8 = 12;
/// Evaluate Context command.
///
/// Name: ratified 2026-12-17 (UTC).
pub const EVALUATE_CONTEXT: u8 = 13;
/// Reset Endpoint command: take an endpoint out of the Halted state a stall left it in.
///
/// Name: ratified 2026-12-17 (UTC).
pub const RESET_ENDPOINT: u8 = 14;
/// Set TR Dequeue Pointer command: move an endpoint's ring past what a stall abandoned.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "Set TR Dequeue Pointer")]
pub const SET_TRANSFER_RING_DEQUEUE_POINTER: u8 = 16;
/// Transfer Event.
///
/// Name: ratified 2026-12-17 (UTC).
pub const TRANSFER_EVENT: u8 = 32;
/// Command Completion Event.
///
/// Name: ratified 2026-12-17 (UTC).
pub const COMMAND_COMPLETION: u8 = 33;
/// Port Status Change Event.
///
/// Name: ratified 2026-12-17 (UTC).
pub const PORT_STATUS_CHANGE: u8 = 34;
/// Bandwidth Request Event: a periodic endpoint asks for the bandwidth it was refused.
///
/// Name: ratified 2026-12-17 (UTC).
pub const BANDWIDTH_REQUEST: u8 = 35;
/// Doorbell Event: a virtual function rang a doorbell.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "Doorbell Event")]
pub const DOORBELL: u8 = 36;
/// Host Controller Event: the controller reports a condition of its own, such as Event Ring Full.
///
/// Name: ratified 2026-12-17 (UTC).
pub const HOST_CONTROLLER_EVENT: u8 = 37;
/// Device Notification Event: a USB 3 device sent a Device Notification transaction packet.
///
/// Name: ratified 2026-12-17 (UTC).
pub const DEVICE_NOTIFICATION: u8 = 38;
/// Microframe Index Wrap Event: the microframe index register (`MFINDEX`) wrapped to 0.
///
/// Name: ratified 2026-12-17 (UTC).
#[doc(alias = "MFINDEX Wrap")]
pub const MICROFRAME_INDEX_WRAP: u8 = 39;
