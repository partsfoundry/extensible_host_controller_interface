//! The crate's host tests, kept out of `lib.rs` so the crate root stays an index of its modules.

extern crate std;
use super::*;
use crate::transfer_request_block::*;
use memory_address_kinds::VirtualDeviceAddress;

/// The address `value`, as the controller sees it.
const fn virtual_device_address(value: u64) -> VirtualDeviceAddress {
    VirtualDeviceAddress::new(value)
}

/// Slot `n`, for a test that knows `n` is not 0.
fn slot_id(n: u8) -> SlotId {
    SlotId::new(n).unwrap()
}

/// A transfer length of `bytes`, for a test that knows `bytes` is at most 65,536.
fn length(bytes: u32) -> TransferByteCount {
    TransferByteCount::new(bytes).unwrap()
}

/// Device context index `n`, for a test that knows `n` is 1 to 31.
fn index(n: u8) -> DeviceContextIndex {
    DeviceContextIndex::new(n).unwrap()
}

#[test]
fn events_decode_by_type() {
    // A command completion for Enable Slot, success, slot 1.
    let t = TransferRequestBlock([0x1000, 0, 1 << 24, 33 << 10 | 1 << 24 | 1]);
    assert_eq!(
        Event::decode(t),
        Event::Command {
            transfer_request_block: virtual_device_address(0x1000),
            parameter: 0,
            code: CompletionCode::SUCCESS,
            slot: Some(slot_id(1)),
            virtual_function: 0
        }
    );
    // A transfer event on endpoint 3 (EP1 IN), short by 2.
    let t = TransferRequestBlock([0x7000, 0, 13 << 24 | 2, 32 << 10 | 3 << 16 | 1 << 24 | 1]);
    assert_eq!(
        Event::decode(t),
        Event::Transfer {
            transfer_request_block: virtual_device_address(0x7000),
            residual_bytes: 2,
            code: CompletionCode::SHORT_PACKET,
            slot: Some(slot_id(1)),
            endpoint: Some(index(3))
        }
    );
    let t = TransferRequestBlock([5 << 24, 0, 1 << 24, 34 << 10 | 1]);
    assert_eq!(
        Event::decode(t),
        Event::PortStatus {
            port: PortNumber::new(5),
            code: CompletionCode::SUCCESS
        }
    );
    // A TRB above 4 GiB keeps its high half.
    let t = TransferRequestBlock([0x1000, 0x2, 1 << 24, 33 << 10 | 1 << 24 | 1]);
    assert!(matches!(
        Event::decode(t),
        Event::Command {
            transfer_request_block,
            ..
        } if transfer_request_block == virtual_device_address(0x2_0000_1000)
    ));
}

/// Decode `words`, then decode them again with every bit of `reserved` set, and require the same
/// event: an event decoder reads no bit the specification reserves.
fn decode_ignoring(words: [u32; 4], reserved: [u32; 4]) -> Event {
    let event = Event::decode(TransferRequestBlock(words));
    let set = core::array::from_fn(|i| words[i] | reserved[i]);
    assert_eq!(
        Event::decode(TransferRequestBlock(set)),
        event,
        "{words:x?}"
    );
    event
}

/// **The three events that answer a ring's TRB decode their own fields** (xHCI 1.2 sections
/// 6.4.2.1 and 6.4.2.2): the Event Data bit splits a Transfer Event in two, and setting every bit
/// the type reserves, with the cycle bit, changes nothing.
#[test]
fn transfer_ring_events_decode_their_fields_and_ignore_their_reserved_bits() {
    // Transfer Event (32), Event Data bit clear: the pointer is the TRB's address.
    assert_eq!(
        decode_ignoring(
            [
                0x1234_5670,
                0x9,
                13 << 24 | 0x10,
                5 << 24 | 3 << 16 | 32 << 10
            ],
            [0, 0, 0, 0x00e0_03fb]
        ),
        Event::Transfer {
            transfer_request_block: virtual_device_address(0x9_1234_5670),
            residual_bytes: 0x10,
            code: CompletionCode::SHORT_PACKET,
            slot: Some(slot_id(5)),
            endpoint: Some(index(3))
        }
    );
    // Transfer Event with the Event Data bit set: the pointer is the caller's value, and the
    // length counts the bytes transferred.
    assert_eq!(
        decode_ignoring(
            [
                0xdead_beef,
                0xfeed_f00d,
                1 << 24 | 0x00ab_cdef,
                7 << 24 | 31 << 16 | 32 << 10 | 1 << 2
            ],
            [0, 0, 0, 0x00e0_03fb]
        ),
        Event::EventData {
            data: 0xfeed_f00d_dead_beef,
            transferred_length_bytes: 0x00ab_cdef,
            code: CompletionCode::SUCCESS,
            slot: Some(slot_id(7)),
            endpoint: Some(index(31))
        }
    );
    // Command Completion Event (33): parameter and virtual function, pointer without its low four
    // reserved bits.
    assert_eq!(
        decode_ignoring(
            [
                0x2000,
                0x1,
                1 << 24 | 0x00ff_fffe,
                9 << 24 | 0xa5 << 16 | 33 << 10
            ],
            [0xf, 0, 0, 0x3ff]
        ),
        Event::Command {
            transfer_request_block: virtual_device_address(0x1_0000_2000),
            parameter: 0x00ff_fffe,
            code: CompletionCode::SUCCESS,
            slot: Some(slot_id(9)),
            virtual_function: 0xa5
        }
    );
}

/// **Every other event type the specification defines decodes to its own variant with its own
/// fields** (xHCI 1.2 sections 6.4.2.3 to 6.4.2.8), setting every bit it reserves changes nothing,
/// and every other type code is `Other`.
#[test]
fn other_event_types_decode_their_fields_and_ignore_their_reserved_bits() {
    // Port Status Change Event (34).
    assert_eq!(
        decode_ignoring(
            [4 << 24, 0, 1 << 24, 34 << 10],
            [0x00ff_ffff, u32::MAX, 0x00ff_ffff, 0xffff_03ff]
        ),
        Event::PortStatus {
            port: PortNumber::new(4),
            code: CompletionCode::SUCCESS
        }
    );
    // Bandwidth Request Event (35).
    assert_eq!(
        decode_ignoring(
            [0, 0, 1 << 24, 12 << 24 | 35 << 10],
            [u32::MAX, u32::MAX, 0x00ff_ffff, 0x00ff_03ff]
        ),
        Event::BandwidthRequest {
            code: CompletionCode::SUCCESS,
            slot: Some(slot_id(12))
        }
    );
    // Doorbell Event (36): reason, slot and virtual function; slot 0 is the host controller's own
    // doorbell.
    assert_eq!(
        decode_ignoring(
            [0x1f, 0, 1 << 24, 3 << 16 | 36 << 10],
            [0xffff_ffe0, u32::MAX, 0x00ff_ffff, 0x3ff]
        ),
        Event::Doorbell {
            reason: 0x1f,
            code: CompletionCode::SUCCESS,
            slot: None,
            virtual_function: 3
        }
    );
    // Host Controller Event (37).
    assert_eq!(
        decode_ignoring(
            [0, 0, 21 << 24, 37 << 10],
            [u32::MAX, u32::MAX, 0x00ff_ffff, 0xffff_03ff]
        ),
        Event::HostController {
            code: CompletionCode::EVENT_RING_FULL_ERROR
        }
    );
    // Device Notification Event (38): Function Wake (type 1) from slot 2, the packet's bytes 5 to
    // 11 in the data.
    assert_eq!(
        decode_ignoring(
            [0x0706_0510, 0x0b0a_0908, 1 << 24, 2 << 24 | 38 << 10],
            [0xf, 0, 0x00ff_ffff, 0x00ff_03ff]
        ),
        Event::DeviceNotification {
            notification_type: 1,
            data: 0x000b_0a09_0807_0605,
            code: CompletionCode::SUCCESS,
            slot: Some(slot_id(2))
        }
    );
    // MFINDEX Wrap Event (39).
    assert_eq!(
        decode_ignoring(
            [0, 0, 1 << 24, 39 << 10],
            [u32::MAX, u32::MAX, 0x00ff_ffff, 0xffff_03ff]
        ),
        Event::MicroframeIndexWrap {
            code: CompletionCode::SUCCESS
        }
    );
    // Reserved (40 to 47), vendor-defined (48 to 63) and non-event types decode as `Other`.
    for kind in [1, 31, 40, 47, 48, 63] {
        assert_eq!(
            Event::decode(TransferRequestBlock([
                u32::MAX,
                u32::MAX,
                u32::MAX,
                (kind as u32) << 10
            ])),
            Event::Other { kind }
        );
    }
    // A type code is six bits, so the bits above it never reach it.
    assert_eq!(
        Event::decode(TransferRequestBlock([0, 0, 0, 39 << 10 | 1 << 16])),
        Event::MicroframeIndexWrap {
            code: CompletionCode::INVALID
        }
    );
}

/// The event ring's consumer flips its cycle at the wrap, so last lap's events read as stale.
#[test]
fn the_event_ring_laps() {
    let mut ring = EventRing::new(virtual_device_address(0x2000), 16);
    let fresh = TransferRequestBlock([0, 0, 0, 1]);
    assert!(ring.is_ready(&fresh));
    ring.advance();
    assert_eq!(ring.index(), 1);
    assert_eq!(ring.dequeue_pointer(), virtual_device_address(0x2010));
    for _ in 1..16 {
        assert!(ring.is_ready(&fresh));
        ring.advance();
    }
    assert_eq!(ring.dequeue_pointer(), virtual_device_address(0x2000));
    assert!(!ring.is_ready(&fresh));
    assert_eq!(ring.segment_table_entry(), [0x2000, 0, 16, 0]);
    // A ring above 4 GiB: the table entry's second dword is the base's high half.
    let high = EventRing::new(virtual_device_address(0x3_0000_2000), 4096);
    assert_eq!(high.segment_table_entry(), [0x2000, 3, 4096, 0]);
}

#[test]
fn a_setup_transfer_request_block_carries_the_packet_and_the_transfer_type() {
    let t = TransferRequestBlock::setup(0x0008_0000_0100_0680, TransferType::DeviceToHost);
    assert_eq!(t.0[0], 0x0100_0680);
    assert_eq!(t.0[1], 0x0008_0000);
    assert_eq!(t.0[2], 8);
    assert_eq!(t.kind(), transfer_request_block_type::SETUP);
    assert_eq!((t.0[3] >> 16) & 3, 3);
    assert!(t.0[3] & IMMEDIATE_DATA != 0);
    // The status stage of an IN transfer flows OUT, and of a no-data transfer flows IN.
    assert_eq!(
        (TransferRequestBlock::status(Direction::Out).0[3] >> 16) & 1,
        0
    );
    assert_eq!(
        (TransferRequestBlock::status(Direction::In).0[3] >> 16) & 1,
        1
    );
}

#[test]
fn the_interval_field_follows_the_speed() {
    // Full speed, 10 ms: 80 microframes, so 2^6 = 64 is the largest period not over it.
    assert_eq!(interrupt_interval(PortSpeed::FULL, 10), 6);
    assert_eq!(interrupt_interval(PortSpeed::LOW, 1), 3);
    assert_eq!(interrupt_interval(PortSpeed::FULL, 255), 10);
    assert_eq!(interrupt_interval(PortSpeed::FULL, 0), 3);
    // High speed states an exponent plus one.
    assert_eq!(interrupt_interval(PortSpeed::HIGH, 4), 3);
    assert_eq!(interrupt_interval(PortSpeed::HIGH, 0), 0);
    assert_eq!(interrupt_interval(PortSpeed::SUPER, 200), 15);
}

/// Every full-speed `bInterval` gives an exponent from 3 to 10 whose period does not exceed it
/// and whose double does, so the function needs no clamp.
#[test]
fn every_full_speed_interval_lands_in_the_specification_range() {
    for descriptor_interval in 0..=u8::MAX {
        let field = interrupt_interval(PortSpeed::FULL, descriptor_interval);
        let microframes = u32::from(descriptor_interval.max(1)) * 8;
        assert!((3..=10).contains(&field), "{descriptor_interval}");
        assert!(1u32 << field <= microframes, "{descriptor_interval}");
        assert!(2u32 << field > microframes, "{descriptor_interval}");
    }
}

/// **A simulated controller consuming what the caller produces**: it reads from its dequeue
/// index while the cycle bit matches its own, follows a link TRB and toggles its cycle when the
/// link says so (xHCI 1.2 section 4.9.2), and returns what it ran. Three laps of a four-entry
/// ring, so every wrap and every link is exercised: the controller must run exactly the TRBs
/// produced, in order, and stop where production stops.
#[test]
fn a_simulated_controller_runs_exactly_what_was_produced_across_laps() {
    const ENTRIES: u16 = 4;
    let base = 0x8000;
    let mut memory = [TransferRequestBlock([0; 4]); ENTRIES as usize];
    let mut ring = ProducerRing::new(virtual_device_address(base), ENTRIES);
    let (mut dequeue, mut consumer_cycle_state) = (0u16, true);
    let run = |memory: &[TransferRequestBlock; ENTRIES as usize],
               dequeue: &mut u16,
               consumer_cycle_state: &mut bool| {
        let mut ran = std::vec::Vec::new();
        for _ in 0..16 {
            let t = memory[*dequeue as usize];
            if t.is_cycle() != *consumer_cycle_state {
                break;
            }
            if t.kind() == transfer_request_block_type::LINK {
                let target = u64::from(t.0[0]) | u64::from(t.0[1]) << 32;
                assert_eq!(target, base, "a link leads back to the ring's start");
                if t.0[3] & 1 << 1 != 0 {
                    *consumer_cycle_state = !*consumer_cycle_state;
                }
                *dequeue = 0;
                continue;
            }
            ran.push(t.0[0]);
            *dequeue += 1;
        }
        ran
    };
    let mut next = 1u32;
    // Never more than the ring's capacity between two runs, which is the producer's rule, not
    // the ring's: one of the three usable entries stays empty, so a full ring never looks empty.
    for burst in [2u32, 1, 2, 2, 1, 2, 2] {
        let mut produced = std::vec::Vec::new();
        for _ in 0..burst {
            let p = ring.enqueue(TransferRequestBlock::normal(
                virtual_device_address(u64::from(next)),
                length(8),
            ));
            memory[p.index as usize] = p.transfer_request_block;
            if let Some((at, link)) = p.link {
                memory[at as usize] = link;
            }
            produced.push(next);
            next += 1;
        }
        assert_eq!(
            run(&memory, &mut dequeue, &mut consumer_cycle_state),
            produced
        );
        // Where the controller stopped is where the caller will write next.
        assert_eq!(ring.dequeue_pointer() & !1, base + u64::from(dequeue) * 16);
        assert_eq!(ring.dequeue_pointer() & 1 != 0, consumer_cycle_state);
    }
}

/// **The three shapes of a control transfer**, as a controller reads them: the setup stage's
/// transfer type must agree with the data stage's direction, and the status stage flows the
/// other way (xHCI 1.2 section 4.11.2.2). Only the status stage asks for an event on success,
/// which is what the caller waits for; the data stage asks only on a short packet.
#[test]
fn control_transfers_agree_on_direction_in_all_three_shapes() {
    for (shape, data_in, transfer_type, status_in) in [
        (TransferType::NoDataStage, None, 0, true),
        (TransferType::HostToDevice, Some(false), 2, true),
        (TransferType::DeviceToHost, Some(true), 3, false),
    ] {
        let direction = |inbound: bool| {
            if inbound {
                Direction::In
            } else {
                Direction::Out
            }
        };
        let setup = TransferRequestBlock::setup(0, shape);
        assert_eq!((setup.0[3] >> 16) & 3, transfer_type);
        let status = TransferRequestBlock::status(direction(status_in));
        assert_eq!(status.kind(), transfer_request_block_type::STATUS);
        assert_eq!((status.0[3] >> 16) & 1 != 0, status_in);
        assert!(status.0[3] & INTERRUPT_ON_COMPLETION != 0);
        if let Some(inbound) = data_in {
            let data = TransferRequestBlock::data(
                virtual_device_address(0x1_2345_6000),
                length(18),
                direction(inbound),
            );
            assert_eq!(data.kind(), transfer_request_block_type::DATA);
            assert_eq!((data.0[0], data.0[1], data.0[2]), (0x2345_6000, 1, 18));
            assert_eq!((data.0[3] >> 16) & 1 != 0, inbound);
            assert_eq!(
                (
                    data.0[3] & INTERRUPT_ON_COMPLETION,
                    data.0[3] & INTERRUPT_ON_SHORT_PACKET != 0
                ),
                (0, true)
            );
        }
    }
    let normal = TransferRequestBlock::normal(virtual_device_address(0x4000), length(8));
    assert_eq!(
        (normal.kind(), normal.0[2]),
        (transfer_request_block_type::NORMAL, 8)
    );
    assert!(
        normal.0[3] & INTERRUPT_ON_COMPLETION != 0 && normal.0[3] & INTERRUPT_ON_SHORT_PACKET != 0
    );
}

/// **Every command names its slot where a controller looks for it** (bits 31:24 of the last
/// dword), the pointer commands carry their input context, and the endpoint commands their
/// endpoint (bits 20:16). A simulated command dispatcher decodes each one back.
#[test]
fn every_command_decodes_back_to_its_slot_endpoint_and_pointer() {
    let decode = |t: TransferRequestBlock| {
        (
            t.kind(),
            (t.0[3] >> 24) as u8,
            ((t.0[3] >> 16) & 0x1f) as u8,
            u64::from(t.0[0]) | u64::from(t.0[1]) << 32,
        )
    };
    assert_eq!(
        decode(TransferRequestBlock::enable_slot()),
        (transfer_request_block_type::ENABLE_SLOT, 0, 0, 0)
    );
    assert_eq!(
        decode(TransferRequestBlock::disable_slot(slot_id(7))),
        (transfer_request_block_type::DISABLE_SLOT, 7, 0, 0)
    );
    assert_eq!(
        decode(TransferRequestBlock::address_device(
            virtual_device_address(0x5000),
            slot_id(1)
        )),
        (
            transfer_request_block_type::DEVICE_ADDRESSING_COMMAND,
            1,
            0,
            0x5000
        )
    );
    assert_eq!(
        decode(TransferRequestBlock::configure_endpoint(
            virtual_device_address(0x5000),
            slot_id(2)
        )),
        (
            transfer_request_block_type::CONFIGURE_ENDPOINT,
            2,
            0,
            0x5000
        )
    );
    assert_eq!(
        decode(TransferRequestBlock::evaluate_context(
            virtual_device_address(0x5000),
            slot_id(3)
        )),
        (transfer_request_block_type::EVALUATE_CONTEXT, 3, 0, 0x5000)
    );
    assert_eq!(
        decode(TransferRequestBlock::reset_endpoint(slot_id(1), index(3))),
        (transfer_request_block_type::RESET_ENDPOINT, 1, 3, 0)
    );
    assert_eq!(
        decode(TransferRequestBlock::set_dequeue(
            0x7001,
            slot_id(1),
            index(3)
        )),
        (
            transfer_request_block_type::SET_TRANSFER_RING_DEQUEUE_POINTER,
            1,
            3,
            0x7001
        )
    );
    // A type the specification reserves decodes as itself, never as a known one.
    assert_eq!(
        Event::decode(TransferRequestBlock([0, 0, 0, 40 << 10])),
        Event::Other { kind: 40 }
    );
    // A Host Controller Event keeps its code: Event Ring Full is 21.
    assert_eq!(
        Event::decode(TransferRequestBlock([0, 0, 21 << 24, 37 << 10 | 1])),
        Event::HostController {
            code: CompletionCode::EVENT_RING_FULL_ERROR
        }
    );
    let ring = EventRing::new(virtual_device_address(0x2000), 16);
    assert_eq!(ring.index(), 0);
}

/// **The smallest producer ring, three entries, places a link on each lap.**
#[test]
fn a_producer_ring_of_three_links_places_a_link_each_lap() {
    let mut ring = ProducerRing::new(virtual_device_address(0x9000), 3);
    assert_eq!(ring.enqueue(TransferRequestBlock::enable_slot()).link, None);
    let p = ring.enqueue(TransferRequestBlock::enable_slot());
    assert_eq!(p.index, 1);
    let (at, link) = p.link.unwrap();
    assert_eq!(at, 2);
    assert_eq!(link.kind(), transfer_request_block_type::LINK);
    assert_eq!(link.0[0], 0x9000);
    assert_eq!(ring.dequeue_pointer(), 0x9000); // back at 0, cycle now 0
}

/// **A producer ring holds two fewer TRBs than its entries**: one entry is the link, and one stays
/// empty so that a full ring and an empty one never share an enqueue position (xHCI 1.2 section
/// 4.9.2.2).
#[test]
fn a_producer_ring_holds_two_fewer_than_its_entries() {
    assert_eq!(
        ProducerRing::new(virtual_device_address(0x1000), 3).capacity(),
        1
    );
    assert_eq!(
        ProducerRing::new(virtual_device_address(0x1000), 4).capacity(),
        2
    );
    assert_eq!(
        ProducerRing::new(virtual_device_address(0x1000), 4096).capacity(),
        4094
    );
}

/// **A producer ring of two entries is refused**: its capacity would be zero.
#[test]
#[should_panic(expected = "a producer ring holds 3 to 4096 entries")]
fn a_producer_ring_of_two_is_refused() {
    ProducerRing::new(virtual_device_address(0x1000), 2);
}

/// **A producer ring larger than one 64 KiB segment is refused** (xHCI 1.2 Table 6-1).
#[test]
#[should_panic(expected = "a producer ring holds 3 to 4096 entries")]
fn a_producer_ring_of_4097_is_refused() {
    ProducerRing::new(virtual_device_address(0x1000), 4097);
}

/// **An event ring segment under 16 entries is refused** (xHCI 1.2 Table 6-95).
#[test]
#[should_panic(expected = "an event ring segment holds 16 to 4096 entries")]
fn an_event_ring_of_15_is_refused() {
    EventRing::new(virtual_device_address(0x2000), 15);
}

/// **`try_new` refuses the sizes `new` panics on, naming the size and the range, and makes the
/// ring `new` makes at each end of the range.**
#[test]
fn try_new_refuses_what_new_panics_on() {
    use std::string::ToString;
    for (entries, made) in [(2, false), (3, true), (4096, true), (4097, false)] {
        let ring = ProducerRing::try_new(virtual_device_address(0x1000), entries);
        if made {
            assert_eq!(
                ring,
                Ok(ProducerRing::new(virtual_device_address(0x1000), entries))
            );
        } else {
            assert_eq!(
                ring,
                Err(NewRingError::EntriesOutOfRange {
                    entries,
                    minimum: 3,
                    maximum: 4096
                })
            );
        }
    }
    for (entries, made) in [(15, false), (16, true), (4096, true), (4097, false)] {
        let ring = EventRing::try_new(virtual_device_address(0x2000), entries);
        if made {
            assert_eq!(
                ring,
                Ok(EventRing::new(virtual_device_address(0x2000), entries))
            );
        } else {
            assert_eq!(
                ring,
                Err(NewRingError::EntriesOutOfRange {
                    entries,
                    minimum: 16,
                    maximum: 4096
                })
            );
        }
    }
    assert_eq!(
        ProducerRing::try_new(virtual_device_address(0), 2)
            .unwrap_err()
            .to_string(),
        "2 entries is outside the ring's range of 3 to 4096"
    );
}

/// **A producer ring entry address past the end of the address space panics** rather than
/// wrapping.
#[test]
#[should_panic(expected = "a producer ring entry address stays in the address space")]
fn a_producer_ring_entry_past_the_address_space_panics() {
    let ring = ProducerRing::new(virtual_device_address(u64::MAX), 4);
    let _ = ring.entry_direct_memory_access_bus_address(1);
}

/// **An event ring dequeue address past the end of the address space panics** rather than
/// wrapping.
#[test]
#[should_panic(expected = "an event ring entry address stays in the address space")]
fn an_event_ring_entry_past_the_address_space_panics() {
    let mut ring = EventRing::new(virtual_device_address(u64::MAX), 16);
    ring.advance();
    let _ = ring.dequeue_pointer();
}

/// **An event ring segment over 4096 entries is refused** (xHCI 1.2 Table 6-95).
#[test]
#[should_panic(expected = "an event ring segment holds 16 to 4096 entries")]
fn an_event_ring_of_4097_is_refused() {
    EventRing::new(virtual_device_address(0x2000), 4097);
}

/// **A buffer fits one transfer TRB exactly when it stays inside one 64 KiB block**, ending at the
/// boundary included (xHCI 1.2 section 6.4.1).
#[test]
fn a_buffer_fits_one_transfer_request_block_until_it_crosses_64_kibibytes() {
    assert!(fits_one_transfer_request_block(
        virtual_device_address(0x1_0000),
        length(65_536)
    ));
    assert!(!fits_one_transfer_request_block(
        virtual_device_address(0x1_0001),
        length(65_536)
    ));
    assert!(fits_one_transfer_request_block(
        virtual_device_address(0x1_0001),
        length(65_535)
    ));
    assert!(!fits_one_transfer_request_block(
        virtual_device_address(0x1_0002),
        length(65_535)
    ));
    assert!(fits_one_transfer_request_block(
        virtual_device_address(0x1_fff8),
        length(8)
    ));
    assert!(!fits_one_transfer_request_block(
        virtual_device_address(0x1_fff8),
        length(9)
    ));
    assert!(fits_one_transfer_request_block(
        virtual_device_address(0x1_ffff),
        length(0)
    ));
    assert!(fits_one_transfer_request_block(
        virtual_device_address(u64::MAX),
        length(1)
    ));
    assert!(!fits_one_transfer_request_block(
        virtual_device_address(u64::MAX),
        length(2)
    ));
    assert!(fits_one_transfer_request_block(
        virtual_device_address(0xffff_ffff_ffff_0000),
        length(65_536)
    ));
}

/// **A transfer length is 0 to 65,536** (xHCI 1.2 section 6.4.1.1, Table 6-21): 65,536 is the
/// most one TRB carries, and 65,537 is refused.
#[test]
fn a_transfer_length_refuses_past_64_kibibytes() {
    assert_eq!(
        TransferByteCount::new(0).map(TransferByteCount::get),
        Some(0)
    );
    assert_eq!(
        TransferByteCount::new(65_535).map(TransferByteCount::get),
        Some(65_535)
    );
    assert_eq!(
        TransferByteCount::new(65_536).map(TransferByteCount::get),
        Some(65_536)
    );
    assert_eq!(TransferByteCount::new(65_537), None);
    assert_eq!(TransferByteCount::new(0x1_ffff), None);
    assert_eq!(TransferByteCount::new(u32::MAX), None);
}

/// **A whole 64 KiB TRB at a 64 KiB-aligned buffer works end to end**: it fits one TRB, and both
/// builders put `0x1_0000` in the 17-bit TRB Transfer Length field (bits 16:0 of dword 2), with the
/// Transfer Descriptor (TD) Size and Interrupter Target above it still 0 (xHCI 1.2 sections 6.4.1.1
/// and 6.4.1.2.2).
#[test]
fn a_whole_64_kibibyte_transfer_request_block_fits_and_encodes() {
    let whole = length(65_536);
    let buffer = virtual_device_address(0x3_0000);
    assert!(fits_one_transfer_request_block(buffer, whole));
    for built in [
        TransferRequestBlock::normal(buffer, whole),
        TransferRequestBlock::data(buffer, whole, Direction::In),
    ] {
        assert_eq!(built.double_words()[..3], [0x3_0000, 0, 0x1_0000]);
        assert_eq!(built.double_words()[2] & 0x1_ffff, 0x1_0000);
        assert_eq!(built.double_words()[2] >> 17, 0);
    }
}

/// **Each endpoint type writes its own code** (xHCI 1.2 Table 6-9) in bits 3 to 5, and bit 6,
/// Host Initiate Disable and Max Burst Size read zero.
#[test]
fn each_endpoint_type_writes_its_own_code() {
    use context::EndpointType::*;
    let kinds = [
        IsochronousOut,
        BulkOut,
        InterruptOut,
        Control,
        IsochronousIn,
        BulkIn,
        InterruptIn,
    ];
    for (code, kind) in (1..).zip(kinds) {
        let endpoint = context::endpoint(kind, 8, 0, 0x1000, 8);
        assert_eq!((endpoint[1] >> 3) & 0x7, code);
        assert_eq!((endpoint[1] >> 6) & 0x3ff, 0);
    }
}

/// **No device context index leaves the five-bit Endpoint ID** of Reset Endpoint and Set TR
/// Dequeue Pointer (xHCI 1.2 sections 6.4.3.7 and 6.4.3.9): 32 is refused before a builder sees
/// it, and the largest, 31, fills the field with bits 21 to 23 still zero.
#[test]
fn an_endpoint_index_above_thirty_one_stays_in_its_field() {
    assert_eq!(DeviceContextIndex::new(32), None);
    assert_eq!(DeviceContextIndex::new(0), None);
    for built in [
        TransferRequestBlock::reset_endpoint(slot_id(1), index(31)),
        TransferRequestBlock::set_dequeue(0x1000, slot_id(1), index(31)),
    ] {
        assert_eq!(built.0[3] >> 16 & 0xff, 0x1f);
    }
}

/// **Each number refuses the values the specification reserves**, and gives back the rest.
#[test]
fn each_identity_refuses_its_reserved_values() {
    assert_eq!(SlotId::new(0), None);
    assert_eq!(SlotId::new(255).map(SlotId::get), Some(255));
    assert_eq!(
        DeviceContextIndex::new(1).map(DeviceContextIndex::get),
        Some(1)
    );
    assert_eq!(
        DeviceContextIndex::new(31).map(DeviceContextIndex::get),
        Some(31)
    );
    assert_eq!(PortNumber::new(0), None);
    assert_eq!(PortNumber::new(255).map(PortNumber::get), Some(255));
    assert_eq!(PortSpeed::new(0), None);
    assert_eq!(PortSpeed::new(16), None);
    assert_eq!(PortSpeed::new(15).map(PortSpeed::get), Some(15));
    assert_eq!(
        [
            PortSpeed::FULL,
            PortSpeed::LOW,
            PortSpeed::HIGH,
            PortSpeed::SUPER,
            PortSpeed::SUPER_PLUS
        ]
        .map(PortSpeed::get),
        [1, 2, 3, 4, 5]
    );
}

/// **Every completion code has its specification name** (xHCI 1.2 Table 6-90): the 36 defined
/// codes in order, code 30 and 37 to 191 reserved, and the two vendor ranges by name.
#[test]
fn every_completion_code_has_its_specification_name() {
    let table = [
        "Invalid",
        "Success",
        "Data Buffer Error",
        "Babble Detected Error",
        "USB Transaction Error",
        "TRB Error",
        "Stall Error",
        "Resource Error",
        "Bandwidth Error",
        "No Slots Available Error",
        "Invalid Stream Type Error",
        "Slot Not Enabled Error",
        "Endpoint Not Enabled Error",
        "Short Packet",
        "Ring Underrun",
        "Ring Overrun",
        "VF Event Ring Full Error",
        "Parameter Error",
        "Bandwidth Overrun Error",
        "Context State Error",
        "No Ping Response Error",
        "Event Ring Full Error",
        "Incompatible Device Error",
        "Missed Service Error",
        "Command Ring Stopped",
        "Command Aborted",
        "Stopped",
        "Stopped - Length Invalid",
        "Stopped - Short Packet",
        "Max Exit Latency Too Large Error",
        "Reserved",
        "Isoch Buffer Overrun",
        "Event Lost Error",
        "Undefined Error",
        "Invalid Stream ID Error",
        "Secondary Bandwidth Error",
        "Split Transaction Error",
        "Reserved",
    ];
    for (code, expected) in (0..).zip(table) {
        assert_eq!(CompletionCode::new(code).name(), expected, "code {code}");
    }
    assert_eq!(CompletionCode::STALL.name(), "Stall Error");
    assert_eq!(
        CompletionCode::SPLIT_TRANSACTION_ERROR.name(),
        "Split Transaction Error"
    );
    for code in 37..=191 {
        assert_eq!(CompletionCode::new(code).name(), "Reserved");
    }
    for code in 192..=223 {
        assert_eq!(CompletionCode::new(code).name(), "Vendor Defined Error");
    }
    for code in 224..=255 {
        assert_eq!(CompletionCode::new(code).name(), "Vendor Defined Info");
    }
}

/// **`try_enqueue` refuses exactly at capacity, and `complete` frees what the controller
/// consumed**: a four-entry ring takes two TRBs, refuses a third, and takes one more for each one
/// reported, across the wrap.
#[test]
fn try_enqueue_refuses_at_capacity_until_a_completion_frees_an_entry() {
    let mut ring = ProducerRing::new(virtual_device_address(0x1000), 4);
    let a = ring
        .try_enqueue(TransferRequestBlock::enable_slot())
        .unwrap();
    let b = ring
        .try_enqueue(TransferRequestBlock::enable_slot())
        .unwrap();
    assert_eq!((a.index, b.index), (0, 1));
    assert_eq!(ring.try_enqueue(TransferRequestBlock::enable_slot()), None);
    assert_eq!(
        ring.complete(ring.entry_direct_memory_access_bus_address(a.index)),
        Ok(())
    );
    let c = ring
        .try_enqueue(TransferRequestBlock::enable_slot())
        .unwrap();
    assert_eq!(c.index, 2);
    assert!(c.link.is_some());
    assert_eq!(ring.try_enqueue(TransferRequestBlock::enable_slot()), None);
    // One event for the newest TRB frees both before it.
    assert_eq!(
        ring.complete(ring.entry_direct_memory_access_bus_address(c.index)),
        Ok(())
    );
    let d = ring
        .try_enqueue(TransferRequestBlock::enable_slot())
        .unwrap();
    let e = ring
        .try_enqueue(TransferRequestBlock::enable_slot())
        .unwrap();
    assert_eq!((d.index, e.index), (0, 1));
    assert!(!d.transfer_request_block.is_cycle());
    assert_eq!(ring.try_enqueue(TransferRequestBlock::enable_slot()), None);
}

/// **`complete` refuses an address that is no TRB entry of the ring as foreign**, and changes
/// nothing: one below the ring, one not on a 16-byte boundary, the link entry, and one past the
/// ring.
#[test]
fn complete_refuses_a_foreign_physical_address() {
    let mut ring = ProducerRing::new(virtual_device_address(0x1000), 4);
    for _ in 0..2 {
        assert!(
            ring.try_enqueue(TransferRequestBlock::enable_slot())
                .is_some()
        );
    }
    let before = ring;
    for physical_address in [0xff0, 0x1008, 0x1030, 0x1040, u64::MAX] {
        assert_eq!(
            ring.complete(virtual_device_address(physical_address)),
            Err(CompleteError::Foreign),
            "{physical_address:#x}"
        );
        assert_eq!(ring, before);
    }
}

/// **`complete` refuses an entry of the ring that holds no outstanding TRB as stale**, and
/// changes nothing: an entry with none placed yet, and one already reported.
#[test]
fn complete_refuses_a_stale_physical_address() {
    let mut ring = ProducerRing::new(virtual_device_address(0x1000), 4);
    let a = ring
        .try_enqueue(TransferRequestBlock::enable_slot())
        .unwrap();
    let before = ring;
    assert_eq!(
        ring.complete(virtual_device_address(0x1020)),
        Err(CompleteError::Stale)
    );
    assert_eq!(ring, before);
    assert!(
        ring.try_enqueue(TransferRequestBlock::enable_slot())
            .is_some()
    );
    assert_eq!(
        ring.complete(ring.entry_direct_memory_access_bus_address(a.index)),
        Ok(())
    );
    let before = ring;
    assert_eq!(
        ring.complete(ring.entry_direct_memory_access_bus_address(a.index)),
        Err(CompleteError::Stale)
    );
    assert_eq!(ring, before);
    assert_eq!(ring.complete(virtual_device_address(0x1010)), Ok(()));
    assert_eq!(
        ring.complete(virtual_device_address(0x1010)),
        Err(CompleteError::Stale)
    );
    assert_eq!(
        ring.complete(virtual_device_address(0x1000)),
        Err(CompleteError::Stale)
    );
}

/// **Each refusal of `complete` reads as its cause**, in lower case with no closing period.
#[test]
fn a_complete_refusal_says_its_cause() {
    use std::string::ToString;
    assert_eq!(
        CompleteError::Stale.to_string(),
        "the address holds no outstanding transfer request block"
    );
    assert_eq!(
        CompleteError::Foreign.to_string(),
        "the address is not a transfer request block of this ring"
    );
    let error: &dyn core::error::Error = &CompleteError::Foreign;
    assert!(error.source().is_none());
}

/// **`complete` refuses the link entry once the ring has wrapped, and frees exactly the TRBs up
/// to the one it is given**: in a four-entry ring with the first two TRBs reported and the next
/// two outstanding across the wrap, the link's address is still refused; in an eight-entry ring,
/// reporting the second of three TRBs leaves one outstanding, so five more fit and a sixth does
/// not.
#[test]
fn complete_counts_by_entry_index_across_the_wrap() {
    let mut ring = ProducerRing::new(virtual_device_address(0x1000), 4);
    for _ in 0..2 {
        assert!(
            ring.try_enqueue(TransferRequestBlock::enable_slot())
                .is_some()
        );
    }
    assert_eq!(ring.complete(virtual_device_address(0x1010)), Ok(()));
    assert!(
        ring.try_enqueue(TransferRequestBlock::enable_slot())
            .is_some()
    );
    assert!(
        ring.try_enqueue(TransferRequestBlock::enable_slot())
            .is_some()
    );
    let before = ring;
    assert_eq!(
        ring.complete(virtual_device_address(0x1030)),
        Err(CompleteError::Foreign)
    );
    assert_eq!(ring, before);

    let mut ring = ProducerRing::new(virtual_device_address(0x1000), 8);
    for _ in 0..3 {
        assert!(
            ring.try_enqueue(TransferRequestBlock::enable_slot())
                .is_some()
        );
    }
    assert_eq!(ring.complete(virtual_device_address(0x1010)), Ok(()));
    for _ in 0..5 {
        assert!(
            ring.try_enqueue(TransferRequestBlock::enable_slot())
                .is_some()
        );
    }
    assert_eq!(ring.try_enqueue(TransferRequestBlock::enable_slot()), None);
}

/// A TRB's dwords come back as they went in, and the Interrupt On Completion question reads bit 5
/// of dword 3 alone.
#[test]
fn a_transfer_request_block_round_trips_its_double_words() {
    let words = [0x1234_5678, 0x9abc_def0, 0x0fed_cba9, 0x8765_4321];
    assert_eq!(
        TransferRequestBlock::from_double_words(words).double_words(),
        words
    );
    assert!(TransferRequestBlock::from_double_words([0, 0, 0, 1 << 5]).interrupt_on_completion());
    assert!(
        !TransferRequestBlock::from_double_words([!0, !0, !0, !(1 << 5)]).interrupt_on_completion()
    );
    assert!(TransferRequestBlock::status(Direction::In).interrupt_on_completion());
    assert!(!TransferRequestBlock::setup(0, TransferType::NoDataStage).interrupt_on_completion());
}

/// The byte form puts each dword's least significant byte first, and reads back to the same TRB.
#[test]
fn a_transfer_request_block_has_a_little_endian_byte_form() {
    let t = TransferRequestBlock::from_double_words([
        0x0403_0201,
        0x0807_0605,
        0x0c0b_0a09,
        0x100f_0e0d,
    ]);
    let bytes = t.to_le_bytes();
    assert_eq!(bytes, core::array::from_fn(|i| i as u8 + 1));
    assert_eq!(TransferRequestBlock::from_le_bytes(bytes), t);
}

#[test]
fn the_class_code_is_serial_bus_universal_serial_bus_xhci() {
    // Base class, subclass and programming interface, high byte first.
    assert_eq!(crate::CLASS_CODE.to_be_bytes(), [0x00, 0x0c, 0x03, 0x30]);
}
