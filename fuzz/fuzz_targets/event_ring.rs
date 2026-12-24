//! Fuzz the event ring as a controller fills it: every TRB it writes, decoded the way a driver
//! drains them.
//!
//! The first byte is the segment's entry count less 16, so 16 to 271 entries: the sizes a driver
//! gives one segment, kept small so that a run wraps the ring often (the crate's model checker
//! harness covers every count). Each 16 bytes after
//! that is one TRB the controller writes, little-endian, into the next entry of the segment in
//! turn. After each write the consumer drains every entry whose cycle bit marks it as written this
//! lap, decoding each with `Event::decode`. The target holds the dequeue index inside the segment,
//! the `ERDP` address to the index, and every decoded field to the bits the specification gives it.

#![no_main]

use extensible_host_controller_interface::{
    DeviceContextIndex, Event, EventRing, PortNumber, SlotId, TransferRequestBlock,
};
use libfuzzer_sys::fuzz_target;
use memory_address_kinds::VirtualDeviceAddress;

/// Where the segment sits: a page-aligned address with room for any entry count above it.
const SEGMENT_BASE: VirtualDeviceAddress = VirtualDeviceAddress::new(0x1_0000_0000);

/// The event type codes `Event::decode` gives a variant of its own (xHCI 1.2 Table 6-91), written
/// here from the table rather than taken from the crate, so the target checks the crate's codes too.
const TRANSFER_EVENT: u8 = 32;
const COMMAND_COMPLETION: u8 = 33;
const PORT_STATUS_CHANGE: u8 = 34;
const BANDWIDTH_REQUEST: u8 = 35;
const DOORBELL: u8 = 36;
const HOST_CONTROLLER_EVENT: u8 = 37;
const DEVICE_NOTIFICATION: u8 = 38;
const MICROFRAME_INDEX_WRAP: u8 = 39;

/// Hold one of the three events that answer a TRB on a transfer or command ring to its dwords.
fn check_transfer_ring_event(words: [u32; 4], event: Event) {
    let pointer = u64::from(words[0]) | u64::from(words[1]) << 32;
    let kind = ((words[3] >> 10) & 0x3f) as u8;
    let code_byte = (words[2] >> 24) as u8;
    let slot_byte = (words[3] >> 24) as u8;
    let event_data_bit = words[3] & 1 << 2 != 0;
    let length = words[2] & 0x00ff_ffff;
    let endpoint_bits = ((words[3] >> 16) & 0x1f) as u8;
    match event {
        Event::Transfer {
            transfer_request_block: address,
            residual_bytes,
            code,
            slot,
            endpoint,
            ..
        } => {
            assert_eq!(kind, TRANSFER_EVENT);
            assert!(
                !event_data_bit,
                "a Transfer Event with Event Data is EventData"
            );
            assert_eq!(address.get(), pointer);
            assert_eq!(residual_bytes, length);
            assert_eq!(code.get(), code_byte);
            assert_eq!(slot.map_or(0, SlotId::get), slot_byte);
            assert_eq!(
                endpoint.map_or(0, DeviceContextIndex::get),
                endpoint_bits,
                "the endpoint identifier is five bits"
            );
        }
        Event::EventData {
            data,
            transferred_length_bytes,
            code,
            slot,
            endpoint,
            ..
        } => {
            assert_eq!(kind, TRANSFER_EVENT);
            assert!(event_data_bit);
            assert_eq!(data, pointer);
            assert_eq!(transferred_length_bytes, length);
            assert_eq!(code.get(), code_byte);
            assert_eq!(slot.map_or(0, SlotId::get), slot_byte);
            assert_eq!(endpoint.map_or(0, DeviceContextIndex::get), endpoint_bits);
        }
        Event::Command {
            transfer_request_block: address,
            parameter,
            code,
            slot,
            virtual_function,
            ..
        } => {
            assert_eq!(kind, COMMAND_COMPLETION);
            assert_eq!(address.get(), pointer & !0xf, "bits 0 to 3 are reserved");
            assert_eq!(parameter, length);
            assert_eq!(code.get(), code_byte);
            assert_eq!(slot.map_or(0, SlotId::get), slot_byte);
            assert_eq!(virtual_function, (words[3] >> 16) as u8);
        }
        _ => unreachable!("only the three transfer ring events come here"),
    }
}

/// Hold one decoded event to the TRB it came from.
fn check_event(transfer_request_block: TransferRequestBlock) {
    let words = transfer_request_block.double_words();
    let event = Event::decode(transfer_request_block);
    assert_eq!(event, Event::decode(transfer_request_block));
    let pointer = u64::from(words[0]) | u64::from(words[1]) << 32;
    let kind = transfer_request_block.kind();
    assert!(kind < 64, "the type code is six bits");
    let code_byte = (words[2] >> 24) as u8;
    let slot_byte = (words[3] >> 24) as u8;
    match event {
        Event::Transfer { .. } | Event::EventData { .. } | Event::Command { .. } => {
            check_transfer_ring_event(words, event);
        }
        Event::PortStatus { port, code, .. } => {
            assert_eq!(kind, PORT_STATUS_CHANGE);
            assert_eq!(port.map_or(0, PortNumber::get), (words[0] >> 24) as u8);
            assert_eq!(code.get(), code_byte);
        }
        Event::BandwidthRequest { code, slot, .. } => {
            assert_eq!(kind, BANDWIDTH_REQUEST);
            assert_eq!(code.get(), code_byte);
            assert_eq!(slot.map_or(0, SlotId::get), slot_byte);
        }
        Event::Doorbell {
            reason,
            code,
            slot,
            virtual_function,
            ..
        } => {
            assert_eq!(kind, DOORBELL);
            assert_eq!(reason, (words[0] & 0x1f) as u8, "the reason is five bits");
            assert_eq!(code.get(), code_byte);
            assert_eq!(slot.map_or(0, SlotId::get), slot_byte);
            assert_eq!(virtual_function, (words[3] >> 16) as u8);
        }
        Event::HostController { code, .. } => {
            assert_eq!(kind, HOST_CONTROLLER_EVENT);
            assert_eq!(code.get(), code_byte);
        }
        Event::DeviceNotification {
            notification_type,
            data,
            code,
            slot,
            ..
        } => {
            assert_eq!(kind, DEVICE_NOTIFICATION);
            assert_eq!(notification_type, ((words[0] >> 4) & 0xf) as u8);
            assert_eq!(data, pointer >> 8, "the data is bits 8 to 63");
            assert_eq!(code.get(), code_byte);
            assert_eq!(slot.map_or(0, SlotId::get), slot_byte);
        }
        Event::MicroframeIndexWrap { code, .. } => {
            assert_eq!(kind, MICROFRAME_INDEX_WRAP);
            assert_eq!(code.get(), code_byte);
        }
        Event::Other { kind: other, .. } => {
            assert_eq!(other, kind);
            assert!(!(TRANSFER_EVENT..=MICROFRAME_INDEX_WRAP).contains(&other));
        }
        // `Event` is non-exhaustive: a variant added later fails here until the target holds it.
        unknown => panic!("an event this target does not hold: {unknown:?}"),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&head, writes)) = data.split_first() else {
        return;
    };
    let entries = u16::from(head) + EventRing::MINIMUM_SEGMENT_ENTRIES;
    let mut ring = EventRing::new(SEGMENT_BASE, entries);
    let table_entry = ring.segment_table_entry();
    assert_eq!(
        u64::from(table_entry[0]) | u64::from(table_entry[1]) << 32,
        SEGMENT_BASE.get()
    );
    assert_eq!(table_entry[2], u32::from(entries));

    // The segment as memory: zeroed, so nothing reads as written until the controller writes it.
    let mut segment = vec![TransferRequestBlock::from_double_words([0; 4]); usize::from(entries)];
    let mut write_index = 0usize;
    for chunk in writes.as_chunks::<16>().0 {
        segment[write_index] = TransferRequestBlock::from_le_bytes(*chunk);
        write_index = (write_index + 1) % segment.len();

        // A segment holds `entries` events, so a drain that consumes more than a lap has followed
        // a stale cycle bit back round the ring.
        let mut consumed = 0usize;
        loop {
            let index = ring.index();
            assert!(
                index < entries,
                "the dequeue index stays inside the segment"
            );
            assert_eq!(
                ring.dequeue_pointer().get(),
                SEGMENT_BASE.get() + u64::from(index) * 16
            );
            let current = segment[usize::from(index)];
            if !ring.is_ready(&current) {
                break;
            }
            check_event(current);
            ring.advance();
            consumed += 1;
            assert!(
                consumed <= segment.len(),
                "one drain consumes at most one lap"
            );
        }
    }
});
