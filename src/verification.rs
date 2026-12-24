use super::*;
use crate::context::{
    Hub, RouteString, SlotContext, TransactionTranslator, TransactionTranslatorThinkTime,
};
use crate::registers::find_extended;
use memory_address_kinds::VirtualDeviceAddress;

/// Any value `make` accepts: a byte Kani chooses, kept to the ones `make` does not refuse.
fn any_of<T>(make: fn(u8) -> Option<T>) -> T {
    let made = make(kani::any());
    kani::assume(made.is_some());
    made.unwrap()
}

/// Any length [`TransferByteCount::new`] accepts: a `u32` Kani chooses, kept to 0 to 65,536.
fn any_transfer_length() -> TransferByteCount {
    let made = TransferByteCount::new(kani::any());
    kani::assume(made.is_some());
    made.unwrap()
}

/// Falsification: replayable `falsifications/verification.a_producer_ring_stays_in_bounds.patch`
/// **A producer ring never places a TRB on its link slot or past the end**, and places the link
/// exactly on the last slot, from every reachable state of every ring size
/// [`ProducerRing::new`] accepts.
#[kani::proof]
fn a_producer_ring_stays_in_bounds() {
    let entries: u16 = kani::any();
    let enqueue: u16 = kani::any();
    kani::assume(
        (ProducerRing::MINIMUM_SEGMENT_ENTRIES..=ProducerRing::MAXIMUM_SEGMENT_ENTRIES)
            .contains(&entries)
            && enqueue < entries - 1,
    );
    let mut ring = ProducerRing {
        base: VirtualDeviceAddress::new(kani::any()),
        entries,
        enqueue,
        cycle: kani::any(),
        completed: kani::any(),
    };
    let p = ring.enqueue(TransferRequestBlock(kani::any()));
    assert!(p.index < entries - 1);
    if let Some((at, link)) = p.link {
        assert_eq!(at, entries - 1);
        assert_eq!(link.kind(), transfer_request_block_type::LINK);
    }
    assert!(ring.enqueue < entries - 1);
}

/// Falsification: replayable `falsifications/verification.the_event_ring_stays_in_bounds_and_flips_only_at_the_wrap.patch`
/// **The event ring's dequeue index stays inside the segment, and its cycle flips exactly when the
/// index wraps**, from every reachable state of every segment size [`EventRing::new`] accepts.
/// The device address (the address the controller sees) handed to `ERDP` stays inside the segment
/// too, for a segment that does not run past the end of the address space.
#[kani::proof]
fn the_event_ring_stays_in_bounds_and_flips_only_at_the_wrap() {
    let entries: u16 = kani::any();
    let dequeue: u16 = kani::any();
    kani::assume(
        (EventRing::MINIMUM_SEGMENT_ENTRIES..=EventRing::MAXIMUM_SEGMENT_ENTRIES)
            .contains(&entries)
            && dequeue < entries,
    );
    let base: u64 = kani::any();
    // The segment is a range of device addresses that exists, so its end does not wrap the address
    // space.
    kani::assume(base.checked_add(u64::from(entries) * 16).is_some());
    let cycle: bool = kani::any();
    let mut ring = EventRing {
        base: VirtualDeviceAddress::new(base),
        entries,
        dequeue,
        cycle,
    };
    ring.advance();
    assert!(ring.dequeue < entries);
    assert_eq!(ring.cycle != cycle, dequeue == entries - 1);
    assert_eq!(ring.dequeue == 0, dequeue == entries - 1);
    let event_ring_dequeue_pointer = ring.dequeue_pointer().get();
    assert!(
        event_ring_dequeue_pointer >= base
            && event_ring_dequeue_pointer < base + u64::from(entries) * 16
    );
}

/// Falsification: replayable `falsifications/verification.the_capability_walk_ends_and_stays_inside_the_limit.patch`
/// **The extended-capability walk ends within 64 reads, reads only inside `limit`, moves forward on
/// every hop, and returns only an entry it read whose id matched**, whatever dword the controller
/// returns at each offset. A refusal names its cause truly: one outside the limit names an offset
/// whose dword does not end inside it, and one for its hops comes after exactly 64 reads. The
/// register file is modeled as arbitrary per read, which includes every fixed register file.
#[kani::proof]
#[kani::unwind(66)]
fn the_capability_walk_ends_and_stays_inside_the_limit() {
    let first: u64 = kani::any();
    let limit: u64 = kani::any();
    let id: u8 = kani::any();
    let mut reads = 0u32;
    let mut last: Option<(u64, u32)> = None;
    let found = {
        let mut read = |at: u64| {
            reads += 1;
            assert!(reads <= 64);
            assert!(at != 0 && at.checked_add(4).is_some_and(|end| end <= limit));
            if let Some((before, _)) = last {
                assert!(at > before);
            }
            let head: u32 = kani::any();
            last = Some((at, head));
            head
        };
        find_extended(first, limit, id, &mut read)
    };
    match found {
        Ok(Some(at)) => {
            let (read_at, head) = last.unwrap();
            assert_eq!(at, read_at);
            assert_eq!(head as u8, id);
        }
        Ok(None) => {}
        Err(refused) => match refused.kind() {
            registers::FindExtendedErrorKind::OutsideLimit => {
                assert!(
                    refused
                        .offset()
                        .checked_add(4)
                        .is_none_or(|end| end > limit)
                );
            }
            registers::FindExtendedErrorKind::TooManyHops => {
                assert_eq!(reads, 64);
                assert!(
                    refused
                        .offset()
                        .checked_add(4)
                        .is_some_and(|end| end <= limit)
                );
            }
        },
    }
}

/// Falsification: replayable `falsifications/verification.a_device_context_index_is_one_to_thirty_one_and_distinct.patch`
/// **The device context index of any endpoint address is a real index, and its offsets stay in the
/// context.** Endpoint 0 is index 1 in either direction; every other endpoint number and
/// direction has its own index from 2 to 31; and for either context size the xHCI allows (32 or 64
/// bytes) a device context holds the offset of every index and an input context one more.
#[kani::proof]
fn a_device_context_index_is_one_to_thirty_one_and_distinct() {
    let address: u8 = kani::any();
    let other: u8 = kani::any();
    let index = context::endpoint_index(address);
    assert!((1..=31).contains(&index.get()));
    if address & 0x0f == 0 {
        assert_eq!(index.get(), 1);
    }
    let same_endpoint = address & 0x8f == other & 0x8f;
    if address & 0x0f != 0 && other & 0x0f != 0 && !same_endpoint {
        assert_ne!(index, context::endpoint_index(other));
    }
    let context_size_bytes: u64 = if kani::any() { 32 } else { 64 };
    let index = index.get();
    assert!(
        context::device_offset(index, context_size_bytes) + context_size_bytes
            <= 32 * context_size_bytes
    );
    assert!(
        context::input_offset(index + 1, context_size_bytes) + context_size_bytes
            <= 33 * context_size_bytes
    );
}

/// Falsification: replayable `falsifications/verification.a_slot_context_keeps_each_field_in_its_own_bits.patch`
/// **A slot context holds each field in its own bits, for every input.** What goes in comes back
/// out of exactly the field the specification gives it (xHCI 1.2 section 6.2.2), and no field
/// spills into a neighbor: the speed id and the context count fit their widths by their types,
/// and the reserved bits and dwords stay zero.
#[kani::proof]
fn a_slot_context_keeps_each_field_in_its_own_bits() {
    let speed = any_of(PortSpeed::new);
    let port = any_of(PortNumber::new);
    let entries = any_of(DeviceContextIndex::new);
    let slot = context::slot(speed, port, entries);
    assert_eq!((slot[0] >> 20) & 0xf, speed.get() as u32);
    assert_eq!(slot[0] >> 27, entries.get() as u32);
    assert_eq!(slot[0] & !((0xf << 20) | (0x1f << 27)), 0);
    assert_eq!(slot[1], (port.get() as u32) << 16);
    assert_eq!(slot[2..], [0; 6]);
}

/// Any route string [`RouteString::new`] accepts: a 20-bit value Kani chooses, kept to the ones
/// with no gap.
fn any_route() -> RouteString {
    let made = RouteString::new(kani::any());
    kani::assume(made.is_some());
    made.unwrap()
}

/// Any hub's fields, whatever its port count, translator count and think time.
fn any_hub() -> Hub {
    Hub {
        port_count: kani::any(),
        multiple_transaction_translators: kani::any(),
        think_time: any_of(|code| match code {
            0 => Some(TransactionTranslatorThinkTime::EightBitTimes),
            1 => Some(TransactionTranslatorThinkTime::SixteenBitTimes),
            2 => Some(TransactionTranslatorThinkTime::TwentyFourBitTimes),
            3 => Some(TransactionTranslatorThinkTime::ThirtyTwoBitTimes),
            _ => None,
        }),
    }
}

/// Any slot context: any speed, root port, route, context entries, hub fields or none, translator
/// or none.
fn any_slot_context() -> SlotContext {
    let hub = if kani::any() { Some(any_hub()) } else { None };
    let transaction_translator = if kani::any() {
        Some(TransactionTranslator {
            hub_slot: any_of(SlotId::new),
            port: any_of(core::num::NonZeroU8::new),
            multiple_transaction_translators: kani::any(),
        })
    } else {
        None
    };
    SlotContext {
        speed: any_of(PortSpeed::new),
        root_hub_port: any_of(PortNumber::new),
        route: any_route(),
        context_entries: any_of(DeviceContextIndex::new),
        hub,
        transaction_translator,
    }
}

/// Falsification: replayable `falsifications/verification.a_route_string_grows_by_one_tier_per_hub.patch`
/// **A route string grows by exactly one four-bit tier per hub, and never past five** (USB 3.2
/// section 8.9, xHCI 1.2 Table 6-4). For every route [`RouteString::new`] accepts and every port,
/// `downstream` accepts exactly the ports from 1 below a route of fewer than five tiers; the new
/// route keeps every tier of the old one, puts the port in the next tier, written as 15 past 15,
/// is itself a route `new` accepts, and has one tier more.
#[kani::proof]
fn a_route_string_grows_by_one_tier_per_hub() {
    let route = any_route();
    let port: u8 = kani::any();
    let tiers = route.tier_count();
    assert!(tiers <= RouteString::MAXIMUM_TIERS);
    assert!(route.get() >> 20 == 0);
    match route.downstream(port) {
        Some(below) => {
            assert!(port >= 1 && tiers < RouteString::MAXIMUM_TIERS);
            let shift = 4 * tiers as u32;
            assert_eq!(below.get() & ((1 << shift) - 1), route.get());
            assert_eq!(below.get() >> shift, port.min(15) as u32);
            assert_eq!(below.tier_count(), tiers + 1);
            assert_eq!(RouteString::new(below.get()), Some(below));
        }
        None => assert!(port == 0 || tiers == RouteString::MAXIMUM_TIERS),
    }
}

/// Falsification: replayable `falsifications/verification.a_hub_slot_context_keeps_each_field_in_its_own_bits.patch`
/// **A slot context with a route, hub fields and a translator holds each field in its own bits,
/// for every input** (xHCI 1.2 section 6.2.2). The route, speed, context entries, root port, port
/// count, translator slot and port read back from their fields; Hub is set exactly for a hub; MTT
/// and the think time are set only as the specification allows; and the reserved bits and dwords
/// stay 0.
#[kani::proof]
fn a_hub_slot_context_keeps_each_field_in_its_own_bits() {
    let context = any_slot_context();
    let w = context.double_words();
    let is_high = context.speed == PortSpeed::HIGH;
    assert_eq!(w[0] & 0xf_ffff, context.route.get());
    assert_eq!((w[0] >> 20) & 0xf, context.speed.get() as u32);
    assert_eq!(w[0] >> 27, context.context_entries.get() as u32);
    assert_eq!((w[0] >> 26) & 1, context.hub.is_some() as u32);
    assert_eq!((w[0] >> 24) & 1, 0, "dword 0 bit 24 is reserved");
    assert_eq!((w[1] >> 16) & 0xff, context.root_hub_port.get() as u32);
    assert_eq!(w[1] & 0xffff, 0, "the maximum exit latency stays 0");
    let hub_multiple =
        matches!(context.hub, Some(h) if is_high && h.multiple_transaction_translators);
    let translator_multiple =
        matches!(context.transaction_translator, Some(t) if t.multiple_transaction_translators);
    assert_eq!((w[0] >> 25) & 1 == 1, hub_multiple || translator_multiple);
    match context.hub {
        Some(hub) => {
            assert_eq!(w[1] >> 24, hub.port_count as u32);
            let think = if is_high { hub.think_time as u32 } else { 0 };
            assert_eq!((w[2] >> 16) & 3, think);
        }
        None => assert_eq!((w[1] >> 24, (w[2] >> 16) & 3), (0, 0)),
    }
    match context.transaction_translator {
        Some(t) => {
            assert_eq!(w[2] & 0xff, t.hub_slot.get() as u32);
            assert_eq!((w[2] >> 8) & 0xff, t.port.get() as u32);
        }
        None => assert_eq!(w[2] & 0xffff, 0),
    }
    assert_eq!(
        w[2] >> 18,
        0,
        "the reserved bits and the interrupter target stay 0"
    );
    assert_eq!(w[3..], [0; 5]);
}

/// Falsification: replayable `falsifications/verification.a_device_behind_a_hub_talks_through_the_nearest_high_speed_hub.patch`
/// **A device behind a hub keeps the hub's root port, extends its route, and talks through the
/// translator xHCI 1.2 sections 4.3.7 and 4.5.2 name**, for every hub context and every child. A
/// low-speed or full-speed child of a high-speed hub uses that hub's translator on its own port;
/// one below a slower hub inherits the hub's translator; a child at high speed or faster uses
/// none. Only a hub has children, and only on ports it has. The harness checks one hub at a time:
/// the translator is the nearest high-speed hub's across several hubs when each hub's own context
/// was built by `behind_hub`, by induction from a root port, which has none.
#[kani::proof]
fn a_device_behind_a_hub_talks_through_the_nearest_high_speed_hub() {
    let parent = any_slot_context();
    let hub_slot = any_of(SlotId::new);
    let port: u8 = kani::any();
    let speed = any_of(PortSpeed::new);
    let entries = any_of(DeviceContextIndex::new);
    let Some(child) = parent.behind_hub(hub_slot, port, speed, entries) else {
        assert!(
            parent.hub.is_none_or(|hub| port > hub.port_count)
                || parent.route.downstream(port).is_none()
        );
        return;
    };
    let hub = parent.hub.unwrap();
    assert!(port >= 1 && port <= hub.port_count);
    assert_eq!(Some(child.route), parent.route.downstream(port));
    assert_eq!(child.root_hub_port, parent.root_hub_port);
    assert_eq!(
        (child.speed, child.context_entries, child.hub),
        (speed, entries, None)
    );
    let is_slow = speed == PortSpeed::FULL || speed == PortSpeed::LOW;
    let expected = if !is_slow {
        None
    } else if parent.speed == PortSpeed::HIGH {
        Some(TransactionTranslator {
            hub_slot,
            port: core::num::NonZeroU8::new(port).unwrap(),
            multiple_transaction_translators: hub.multiple_transaction_translators,
        })
    } else {
        parent.transaction_translator
    };
    assert_eq!(child.transaction_translator, expected);
}

/// Falsification: replayable `falsifications/verification.an_endpoint_context_keeps_each_field_in_its_own_bits.patch`
/// **An endpoint context holds each field in its own bits, for every input.** What goes in comes
/// back out of exactly the field the specification gives it (xHCI 1.2 section 6.2.3, Table 6-9
/// for dword 1), and no field spills into a neighbor: the endpoint type is masked to bits 3 to 5,
/// so the reserved bit 6, Host Initiate Disable at bit 7 and Max Burst Size at bits 8 to 15 stay
/// zero; the dequeue pointer is reassembled from its two dwords, and the reserved dwords stay
/// zero.
#[kani::proof]
fn an_endpoint_context_keeps_each_field_in_its_own_bits() {
    let code: u8 = kani::any();
    let kind = match code {
        1 => context::EndpointType::IsochronousOut,
        2 => context::EndpointType::BulkOut,
        3 => context::EndpointType::InterruptOut,
        4 => context::EndpointType::Control,
        5 => context::EndpointType::IsochronousIn,
        6 => context::EndpointType::BulkIn,
        _ => context::EndpointType::InterruptIn,
    };
    let maximum_packet: u16 = kani::any();
    let interval: u8 = kani::any();
    let dequeue: u64 = kani::any();
    let average_trb: u16 = kani::any();
    let endpoint = context::endpoint(kind, maximum_packet, interval, dequeue, average_trb);
    assert_eq!(endpoint[0], (interval as u32) << 16);
    assert_eq!(endpoint[1] & 1, 0);
    assert_eq!((endpoint[1] >> 1) & 0x3, 3);
    assert_eq!((endpoint[1] >> 3) & 0x7, kind as u32);
    assert_eq!((endpoint[1] >> 6) & 0x3ff, 0);
    assert_eq!(endpoint[1] >> 16, maximum_packet as u32);
    assert_eq!(endpoint[2] as u64 | (endpoint[3] as u64) << 32, dequeue);
    assert_eq!(endpoint[4] & 0xffff, average_trb as u32);
    let maximum_service_interval_payload = if kind == context::EndpointType::Control {
        0
    } else {
        maximum_packet as u32
    };
    assert_eq!(endpoint[4] >> 16, maximum_service_interval_payload);
    assert_eq!(endpoint[5..], [0; 3]);
}

/// Falsification: replayable `falsifications/verification.a_port_write_never_acknowledges_what_nobody_asked_to.patch`
/// **A write to the port status register never writes back a change bit or the Port Enabled bit
/// the caller did not ask for, and the speed id is the four bits it comes from.** Whatever the
/// register read, the written value is the preserved bits of it plus exactly the bits asked for,
/// and writing nothing writes no write-one-to-clear bit.
#[kani::proof]
fn a_port_write_never_acknowledges_what_nobody_asked_to() {
    let port_status_and_control: u32 = kani::any();
    let bits: u32 = kani::any();
    let written = port::write_value(port_status_and_control, bits);
    assert_eq!(
        written & !bits,
        port_status_and_control & port::PRESERVE & !bits
    );
    assert_eq!(written & bits, bits);
    let nothing = port::write_value(port_status_and_control, 0);
    assert_eq!(nothing & port::CHANGES, 0);
    assert_eq!(nothing & port::ENABLED, 0);
    assert_eq!(nothing & port::RESET, 0);
    assert_eq!(
        port::speed_of(port_status_and_control).map_or(0, PortSpeed::get) as u32,
        (port_status_and_control >> 10) & 0xf
    );
}

/// Falsification: replayable `falsifications/verification.the_interrupt_interval_is_the_exponent_the_specification_asks_for.patch`
/// **The interrupt interval is the exponent the specification asks for, and the default control
/// packet is known exactly for the five speeds that exist.** For a full- or low-speed device it is
/// the largest exponent whose period (`2^n` microframes) does not exceed the device's
/// millisecond period, between 3 and 10; for the others it is the device's exponent less one,
/// at most 15. `default_control_packet` answers for speeds 1 to 5 and for no other id.
#[kani::proof]
fn the_interrupt_interval_is_the_exponent_the_specification_asks_for() {
    let speed = any_of(PortSpeed::new);
    let b_interval: u8 = kani::any();
    let interval = context::interrupt_interval(speed, b_interval);
    if speed == PortSpeed::FULL || speed == PortSpeed::LOW {
        let microframes = (if b_interval == 0 { 1 } else { b_interval }) as u32 * 8;
        assert!((3..=10).contains(&interval));
        assert!(1u32 << interval <= microframes);
        assert!((1u32 << (interval + 1)) > microframes);
    } else {
        assert!(interval <= 15);
        let wanted = if b_interval == 0 {
            1
        } else {
            b_interval.min(16)
        };
        assert_eq!(interval + 1, wanted);
    }
    assert_eq!(
        port::default_control_packet(speed).is_some(),
        (1..=5).contains(&speed.get())
    );
}

/// **The bits an event type leaves reserved, with the cycle bit**, dword by dword (xHCI 1.2
/// Tables 6-37 to 6-57), written from the tables rather than from the decoder. A type with no
/// variant of its own reserves nothing the harness knows of, so only its cycle bit is listed.
fn reserved_bits(kind: u8) -> [u32; 4] {
    match kind {
        transfer_request_block_type::TRANSFER_EVENT => [0, 0, 0, 0x00e0_03fb],
        transfer_request_block_type::COMMAND_COMPLETION => [0xf, 0, 0, 0x3ff],
        transfer_request_block_type::PORT_STATUS_CHANGE => {
            [0x00ff_ffff, u32::MAX, 0x00ff_ffff, 0xffff_03ff]
        }
        transfer_request_block_type::BANDWIDTH_REQUEST => {
            [u32::MAX, u32::MAX, 0x00ff_ffff, 0x00ff_03ff]
        }
        transfer_request_block_type::DOORBELL => [0xffff_ffe0, u32::MAX, 0x00ff_ffff, 0x3ff],
        transfer_request_block_type::DEVICE_NOTIFICATION => [0xf, 0, 0x00ff_ffff, 0x00ff_03ff],
        transfer_request_block_type::HOST_CONTROLLER_EVENT
        | transfer_request_block_type::MICROFRAME_INDEX_WRAP => {
            [u32::MAX, u32::MAX, 0x00ff_ffff, 0xffff_03ff]
        }
        _ => [0, 0, 0, 1],
    }
}

/// The completion code is the top byte of dword 2 and the slot the top byte of dword 3, in every
/// event type that has both.
fn assert_code_and_slot(words: [u32; 4], code: CompletionCode, slot: Option<SlotId>) {
    assert_eq!(code.get() as u32, words[2] >> 24);
    assert_eq!(slot.map_or(0, SlotId::get) as u32, words[3] >> 24);
}

/// The fields of the three events that answer a TRB on a transfer or command ring: a Transfer
/// Event with its Event Data bit clear or set, and a Command Completion Event. Each field comes
/// from exactly its own bits.
fn assert_transfer_ring_event(words: [u32; 4], event: Event) {
    let pointer = words[0] as u64 | (words[1] as u64) << 32;
    let kind = ((words[3] >> 10) & 0x3f) as u8;
    let event_data_bit = words[3] & 1 << 2 != 0;
    match event {
        Event::Transfer {
            transfer_request_block,
            residual_bytes,
            code,
            slot,
            endpoint,
        } => {
            assert_eq!(kind, transfer_request_block_type::TRANSFER_EVENT);
            assert!(!event_data_bit);
            assert_eq!(transfer_request_block.get(), pointer);
            assert_eq!(residual_bytes, words[2] & 0x00ff_ffff);
            assert_code_and_slot(words, code, slot);
            assert_eq!(
                endpoint.map_or(0, DeviceContextIndex::get) as u32,
                (words[3] >> 16) & 0x1f
            );
        }
        Event::EventData {
            data,
            transferred_length_bytes,
            code,
            slot,
            endpoint,
        } => {
            assert_eq!(kind, transfer_request_block_type::TRANSFER_EVENT);
            assert!(event_data_bit);
            assert_eq!(data, pointer);
            assert_eq!(transferred_length_bytes, words[2] & 0x00ff_ffff);
            assert_code_and_slot(words, code, slot);
            assert_eq!(
                endpoint.map_or(0, DeviceContextIndex::get) as u32,
                (words[3] >> 16) & 0x1f
            );
        }
        Event::Command {
            transfer_request_block,
            parameter,
            code,
            slot,
            virtual_function,
        } => {
            assert_eq!(kind, transfer_request_block_type::COMMAND_COMPLETION);
            assert_eq!(transfer_request_block.get(), pointer & !0xf);
            assert_eq!(parameter, words[2] & 0x00ff_ffff);
            assert_code_and_slot(words, code, slot);
            assert_eq!(virtual_function as u32, (words[3] >> 16) & 0xff);
        }
        _ => unreachable!("the harness passes only the three transfer ring events"),
    }
}

/// Falsification: replayable `falsifications/verification.every_event_decodes_from_the_bits_the_specification_gives.patch`
/// **Every event TRB decodes to the variant its type names, each field from exactly its own
/// bits**, for any four dwords the controller writes (xHCI 1.2 sections 6.4.2.1 to 6.4.2.8). A
/// Transfer Event is [`Event::Transfer`] when its Event Data bit (bit 2 of dword 3) is clear and
/// [`Event::EventData`] when it is set; either way its pointer reassembles from dwords 0 and 1, its
/// length is the low 24 bits of dword 2, its endpoint is the five-bit Endpoint ID and its slot is
/// the top byte of dword 3. A Command Completion Event's pointer drops its four reserved low bits,
/// its parameter is the low 24 bits of dword 2 and its virtual function is bits 16 to 23 of dword
/// 3. Every completion code is the top byte of dword 2. The cycle bit and every bit the
/// specification reserves in that type never change what an event says.
#[kani::proof]
fn every_event_decodes_from_the_bits_the_specification_gives() {
    let words: [u32; 4] = kani::any();
    let event = Event::decode(TransferRequestBlock(words));
    let pointer = words[0] as u64 | (words[1] as u64) << 32;
    let kind = ((words[3] >> 10) & 0x3f) as u8;
    let code_bits = words[2] >> 24;
    match event {
        Event::Transfer { .. } | Event::EventData { .. } | Event::Command { .. } => {
            assert_transfer_ring_event(words, event);
        }
        Event::PortStatus { port, code } => {
            assert_eq!(kind, transfer_request_block_type::PORT_STATUS_CHANGE);
            assert_eq!(port.map_or(0, PortNumber::get) as u32, words[0] >> 24);
            assert_eq!(code.get() as u32, code_bits);
        }
        Event::BandwidthRequest { code, slot } => {
            assert_eq!(kind, transfer_request_block_type::BANDWIDTH_REQUEST);
            assert_code_and_slot(words, code, slot);
        }
        Event::Doorbell {
            reason,
            code,
            slot,
            virtual_function,
        } => {
            assert_eq!(kind, transfer_request_block_type::DOORBELL);
            assert_eq!(reason as u32, words[0] & 0x1f);
            assert_code_and_slot(words, code, slot);
            assert_eq!(virtual_function as u32, (words[3] >> 16) & 0xff);
        }
        Event::HostController { code } => {
            assert_eq!(kind, transfer_request_block_type::HOST_CONTROLLER_EVENT);
            assert_eq!(code.get() as u32, code_bits);
        }
        Event::DeviceNotification {
            notification_type,
            data,
            code,
            slot,
        } => {
            assert_eq!(kind, transfer_request_block_type::DEVICE_NOTIFICATION);
            assert_eq!(notification_type as u32, (words[0] >> 4) & 0xf);
            assert_eq!(data, pointer >> 8);
            assert_code_and_slot(words, code, slot);
        }
        Event::MicroframeIndexWrap { code } => {
            assert_eq!(kind, transfer_request_block_type::MICROFRAME_INDEX_WRAP);
            assert_eq!(code.get() as u32, code_bits);
        }
        Event::Other { kind: other } => {
            assert_eq!(other, kind);
            assert!(
                !(transfer_request_block_type::TRANSFER_EVENT
                    ..=transfer_request_block_type::MICROFRAME_INDEX_WRAP)
                    .contains(&kind)
            );
        }
    }
    let ignored = reserved_bits(kind);
    let flips: [u32; 4] = kani::any();
    let flipped = [
        words[0] ^ (flips[0] & ignored[0]),
        words[1] ^ (flips[1] & ignored[1]),
        words[2] ^ (flips[2] & ignored[2]),
        words[3] ^ (flips[3] & ignored[3]),
    ];
    assert_eq!(Event::decode(TransferRequestBlock(flipped)), event);
}

/// Falsification: replayable `falsifications/verification.every_command_trb_puts_its_slot_endpoint_and_pointer_in_their_fields.patch`
/// **Every command and data TRB the crate builds holds its slot, endpoint and pointer in the
/// fields the specification gives them, and nothing else outside its type**, for every input (xHCI
/// 1.2 sections 6.4.1 and 6.4.3). The slot is bits 24 to 31 of dword 3, the endpoint is the
/// five-bit Endpoint ID at bits 16 to 20, the pointer is dwords 0 and 1, the type reads back, and
/// the cycle bit is clear until the ring stamps it.
#[kani::proof]
fn every_command_trb_puts_its_slot_endpoint_and_pointer_in_their_fields() {
    let pointer: u64 = kani::any();
    let slot = any_of(SlotId::new);
    let index = any_of(DeviceContextIndex::new);
    let len = any_transfer_length();
    let inbound: bool = kani::any();
    let direction = if inbound {
        Direction::In
    } else {
        Direction::Out
    };
    let type_bits = 0x3f << 10;
    let slot_bits = 0xff << 24;
    let endpoint_bits = 0x1f << 16;
    let slot_field = (slot.get() as u32) << 24;
    let endpoint_field = (index.get() as u32) << 16;
    let lo = pointer as u32;
    let hi = (pointer >> 32) as u32;

    let with_pointer = [
        (
            TransferRequestBlock::address_device(VirtualDeviceAddress::new(pointer), slot),
            transfer_request_block_type::DEVICE_ADDRESSING_COMMAND,
        ),
        (
            TransferRequestBlock::configure_endpoint(VirtualDeviceAddress::new(pointer), slot),
            transfer_request_block_type::CONFIGURE_ENDPOINT,
        ),
        (
            TransferRequestBlock::evaluate_context(VirtualDeviceAddress::new(pointer), slot),
            transfer_request_block_type::EVALUATE_CONTEXT,
        ),
    ];
    for (built, kind) in with_pointer {
        assert_eq!(built.kind(), kind);
        assert_eq!(built.0, [lo, hi, 0, (kind as u32) << 10 | slot_field]);
    }

    let set = TransferRequestBlock::set_dequeue(pointer, slot, index);
    assert_eq!(
        set.kind(),
        transfer_request_block_type::SET_TRANSFER_RING_DEQUEUE_POINTER
    );
    assert_eq!(set.0[..3], [lo, hi, 0]);
    assert_eq!(set.0[3] & !(type_bits | slot_bits | endpoint_bits), 0);
    assert_eq!(
        set.0[3] & (slot_bits | endpoint_bits),
        slot_field | endpoint_field
    );

    let reset = TransferRequestBlock::reset_endpoint(slot, index);
    assert_eq!(reset.kind(), transfer_request_block_type::RESET_ENDPOINT);
    assert_eq!(reset.0[..3], [0, 0, 0]);
    assert_eq!(reset.0[3] & !(type_bits | slot_bits | endpoint_bits), 0);
    assert_eq!(
        reset.0[3] & (slot_bits | endpoint_bits),
        slot_field | endpoint_field
    );

    let disable = TransferRequestBlock::disable_slot(slot);
    assert_eq!(disable.kind(), transfer_request_block_type::DISABLE_SLOT);
    assert_eq!(
        disable.0,
        [0, 0, 0, (disable.kind() as u32) << 10 | slot_field]
    );

    for built in [
        TransferRequestBlock::data(VirtualDeviceAddress::new(pointer), len, direction),
        TransferRequestBlock::normal(VirtualDeviceAddress::new(pointer), len),
    ] {
        assert_eq!(built.0[..3], [lo, hi, len.get()]);
        assert!(!built.is_cycle());
    }
    let data = TransferRequestBlock::data(VirtualDeviceAddress::new(pointer), len, direction);
    assert_eq!(data.kind(), transfer_request_block_type::DATA);
    assert_eq!(data.0[3] >> 16 & 1 != 0, inbound);
    assert_eq!(
        TransferRequestBlock::normal(VirtualDeviceAddress::new(pointer), len).kind(),
        transfer_request_block_type::NORMAL
    );
}

/// Falsification: replayable `falsifications/verification.a_transfer_length_is_at_most_64_kibibytes_and_fits_one_block.patch`
/// **A transfer length is 0 to 65,536, it fills the 17-bit TRB Transfer Length field and nothing
/// past it, and a buffer fits one TRB exactly when it crosses no 64 KiB boundary** (xHCI 1.2
/// sections 6.4.1 and 6.4.1.1). [`TransferByteCount::new`] accepts every `u32` up to 65,536 and gives
/// it back, and refuses every one above. The Data Stage and Normal builders put the length in bits
/// 16:0 of dword 2, so the Transfer Descriptor (TD) Size and Interrupter Target fields above it
/// stay 0. The 64 KiB check
/// agrees with the buffer's first and last byte lying in the same 64 KiB block, for every address,
/// the last block of the address space included.
#[kani::proof]
fn a_transfer_length_is_at_most_64_kibibytes_and_fits_one_block() {
    let bytes: u32 = kani::any();
    match TransferByteCount::new(bytes) {
        Some(len) => {
            assert!(bytes <= 0x1_0000);
            assert_eq!(len.get(), bytes);
        }
        None => assert!(bytes > 0x1_0000),
    }

    let len = any_transfer_length();
    let buffer: u64 = kani::any();
    let inbound: bool = kani::any();
    let direction = if inbound {
        Direction::In
    } else {
        Direction::Out
    };
    for built in [
        TransferRequestBlock::data(VirtualDeviceAddress::new(buffer), len, direction),
        TransferRequestBlock::normal(VirtualDeviceAddress::new(buffer), len),
    ] {
        assert_eq!(built.0[2] & 0x1_ffff, len.get());
        assert_eq!(built.0[2] & !0x1_ffff, 0);
    }

    let first = u128::from(buffer);
    let one_block = len.get() == 0 || first >> 16 == (first + u128::from(len.get()) - 1) >> 16;
    assert_eq!(
        fits_one_transfer_request_block(VirtualDeviceAddress::new(buffer), len),
        one_block
    );
}

/// Falsification: replayable `falsifications/verification.the_capability_registers_decode_each_field_from_its_own_bits.patch`
/// **The capability registers decode each field from exactly its own bits, at its own width**,
/// for any six dwords (xHCI 1.2 section 5.3). `CAPLENGTH` is a byte, `MaxSlots` a byte,
/// `MaxIntrs` eleven bits, `MaxPorts` a byte, the scratchpad count ten bits from its two halves,
/// the extended capabilities pointer a dword offset, the doorbell and runtime offsets keep their
/// reserved low bits clear, 64-bit addressing is bit 0 of `HCCPARAMS1`, and the event ring segment
/// bound is 2 to the power of `HCSPARAMS2` bits 4 to 7.
#[kani::proof]
fn the_capability_registers_decode_each_field_from_its_own_bits() {
    let length: u32 = kani::any();
    let structural_1: u32 = kani::any();
    let structural_2: u32 = kani::any();
    let parameters_1: u32 = kani::any();
    let doorbell: u32 = kani::any();
    let runtime: u32 = kani::any();
    let capabilities = Capabilities::decode(
        length,
        structural_1,
        structural_2,
        parameters_1,
        doorbell,
        runtime,
    );
    assert_eq!(capabilities.operational(), (length & 0xff) as u64);
    assert_eq!(capabilities.version() as u32, length >> 16);
    assert_eq!(capabilities.maximum_slots() as u32, structural_1 & 0xff);
    assert_eq!(
        capabilities.maximum_interrupters() as u32,
        (structural_1 >> 8) & 0x7ff
    );
    assert!(capabilities.maximum_interrupters() < 1 << 11);
    assert_eq!(capabilities.maximum_ports() as u32, structural_1 >> 24);
    let high = (structural_2 >> 21) & 0x1f;
    let low = structural_2 >> 27;
    assert_eq!(capabilities.scratchpads() as u32, high << 5 | low);
    assert!(capabilities.scratchpads() < 1 << 10);
    assert_eq!(
        capabilities.context_size_bytes(),
        if parameters_1 & 1 << 2 != 0 { 64 } else { 32 }
    );
    assert_eq!(capabilities.extended(), ((parameters_1 >> 16) as u64) * 4);
    assert_eq!(capabilities.extended() % 4, 0);
    assert_eq!(capabilities.doorbells(), (doorbell as u64) & !0x3);
    assert_eq!(capabilities.doorbells() >> 2, (doorbell >> 2) as u64);
    assert_eq!(capabilities.runtime(), (runtime as u64) & !0x1f);
    assert_eq!(capabilities.runtime() >> 5, (runtime >> 5) as u64);
    assert_eq!(capabilities.has_64_bit_addressing(), parameters_1 & 1 != 0);
    assert_eq!(
        capabilities.maximum_event_ring_segments() as u32,
        1 << ((structural_2 >> 4) & 0xf)
    );
}

/// Falsification: replayable `falsifications/verification.the_port_debounce_answers_by_its_timeout.patch`
/// **The port debounce answers by its timeout, and says settled exactly when nothing changed for
/// the stable interval**, over four samples at any times that do not run backwards and any
/// connections seen. A sample at or past [`port::DEBOUNCE_TIMEOUT_MILLISECONDS`] from the start is
/// never `Pending`, and a `Settled` comes only after [`port::DEBOUNCE_STABLE_MILLISECONDS`] with
/// the same connections.
#[kani::proof]
// Comparing two 32-byte connection sets is a `memcmp` loop of 32 steps, past the four samples.
#[kani::unwind(33)]
fn the_port_debounce_answers_by_its_timeout() {
    let start: u64 = kani::any();
    let first: port::Connections = kani::any();
    let mut debounce = port::PortDebounce::new(start, first);
    let mut now = start;
    let mut last = first;
    let mut changed = start;
    for _ in 0..4 {
        let step: u64 = kani::any();
        kani::assume(step <= 4 * port::DEBOUNCE_TIMEOUT_MILLISECONDS);
        now = now.saturating_add(step);
        let seen: port::Connections = kani::any();
        if seen != last {
            last = seen;
            changed = now;
        }
        let answer = debounce.sample(now, seen);
        let settled = now - changed >= port::DEBOUNCE_STABLE_MILLISECONDS;
        let timed_out = now - start >= port::DEBOUNCE_TIMEOUT_MILLISECONDS;
        assert_eq!(answer == port::DebounceVerdict::Settled, settled);
        if timed_out {
            assert_ne!(answer, port::DebounceVerdict::Pending);
        } else {
            assert_ne!(answer, port::DebounceVerdict::TimedOut);
        }
    }
}

/// Falsification: replayable `falsifications/verification.a_producer_and_a_consumer_agree_across_the_wrap.patch`
/// **A producer ring and a controller that follows the cycle bits agree on every TRB, across the
/// wrap**, for rings of 3 to 5 entries and any interleaving of ten steps that keeps the producer
/// within [`ProducerRing::capacity`]. The modeled controller follows link TRBs and flips its
/// cycle state where they say to (xHCI 1.2 sections 4.9.2 and 6.4.4.1). It sees a TRB exactly when
/// one is outstanding, and it sees the TRBs in the order the producer placed them.
#[kani::proof]
#[kani::unwind(11)]
fn a_producer_and_a_consumer_agree_across_the_wrap() {
    const MOST: usize = 5;
    let entries: u16 = kani::any();
    kani::assume((3..=MOST as u16).contains(&entries));
    let base: u64 = 0x1000;
    let mut memory = [TransferRequestBlock([0; 4]); MOST];
    let mut ring = ProducerRing::new(VirtualDeviceAddress::new(base), entries);
    let (mut dequeue, mut consumer_cycle) = (0usize, true);
    let (mut produced, mut consumed) = (0u32, 0u32);
    for _ in 0..10 {
        let outstanding = produced - consumed;
        if kani::any() && outstanding < u32::from(ring.capacity()) {
            produced += 1;
            let p = ring.enqueue(TransferRequestBlock::normal(
                VirtualDeviceAddress::new(u64::from(produced)),
                TransferByteCount::new(8).unwrap(),
            ));
            memory[p.index as usize] = p.transfer_request_block;
            if let Some((at, link)) = p.link {
                memory[at as usize] = link;
            }
        } else {
            let mut seen = memory[dequeue];
            if seen.is_cycle() == consumer_cycle && seen.kind() == transfer_request_block_type::LINK
            {
                if seen.0[3] & 1 << 1 != 0 {
                    consumer_cycle = !consumer_cycle;
                }
                assert_eq!(u64::from(seen.0[0]) | u64::from(seen.0[1]) << 32, base);
                dequeue = 0;
                seen = memory[dequeue];
            }
            let ready = seen.is_cycle() == consumer_cycle;
            assert_eq!(ready, outstanding > 0);
            if ready {
                consumed += 1;
                assert_eq!(seen.0[0], consumed);
                dequeue += 1;
            }
        }
    }
}

/// Falsification: replayable `falsifications/verification.complete_tells_a_stale_direct_memory_access_bus_address_from_a_foreign_one.patch`
/// **`complete` refuses an address as foreign exactly when it is no TRB entry of the ring, as stale
/// exactly when it is an entry with no outstanding TRB, and changes nothing when it refuses**, from
/// every reachable state of every ring size [`ProducerRing::try_new`] accepts. An accepted report
/// leaves the TRBs after the reported one outstanding and no others.
#[kani::proof]
fn complete_tells_a_stale_direct_memory_access_bus_address_from_a_foreign_one() {
    let entries: u16 = kani::any();
    let enqueue: u16 = kani::any();
    let completed: u16 = kani::any();
    kani::assume(ProducerRing::try_new(VirtualDeviceAddress::new(0), entries).is_ok());
    let usable = entries - 1;
    kani::assume(enqueue < usable && completed < usable);
    let base: u64 = kani::any();
    // The ring is a range of device addresses that exists, so its end does not wrap the address
    // space.
    kani::assume(base.checked_add(u64::from(entries) * 16).is_some());
    let mut ring = ProducerRing {
        base: VirtualDeviceAddress::new(base),
        entries,
        enqueue,
        cycle: kani::any(),
        completed,
    };
    let before = ring;
    let address: u64 = kani::any();
    let entry =
        address >= base && (address - base) % 16 == 0 && (address - base) / 16 < u64::from(usable);
    let index = ((address.wrapping_sub(base)) / 16) as u16;
    let outstanding = entry && (index + usable - completed) % usable < before.outstanding();
    match ring.complete(VirtualDeviceAddress::new(address)) {
        Err(CompleteError::Foreign) => {
            assert!(!entry);
            assert_eq!(ring, before);
        }
        Err(CompleteError::Stale) => {
            assert!(entry && !outstanding);
            assert_eq!(ring, before);
        }
        Ok(()) => {
            assert!(outstanding);
            assert_eq!(ring.completed, (index + 1) % usable);
            assert_eq!(
                ring.outstanding(),
                before.outstanding() - ((index + usable - completed) % usable + 1)
            );
        }
    }
}
