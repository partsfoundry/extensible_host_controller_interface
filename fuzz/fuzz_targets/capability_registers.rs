//! Fuzz the capability registers and the extended capability walk with any register file a
//! controller might present.
//!
//! The first 24 bytes are the six capability dwords (`CAPLENGTH`, `HCSPARAMS1`, `HCSPARAMS2`,
//! `HCCPARAMS1`, `DBOFF`, `RTSOFF`), little-endian, and the next three are an extended capability
//! id and a start offset of the target's own. The rest is the register file the walk reads, one
//! dword at a byte offset, with its length as the limit. The target holds every decoded field to
//! the bits it comes from, every offset `Capabilities` computes to its stride, and the walk to the
//! file: it reads only whole dwords inside the limit, at most 64 of them, and returns only an
//! offset whose id matched; a refusal names an offset outside the limit or follows 64 reads.

#![no_main]

use extensible_host_controller_interface::registers::{
    EVENT_RING_DEQUEUE_POINTER_REGISTER, FindExtendedErrorKind, INTERRUPTER_MANAGEMENT_REGISTER,
    find_extended,
};
use extensible_host_controller_interface::{Capabilities, PortNumber};
use libfuzzer_sys::fuzz_target;

fn double_word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// Walk the extended capability list in `file` from `first`, and hold the walk to the file.
fn walk(file: &[u8], first: u64, id: u8) {
    let limit = file.len() as u64;
    let mut reads = 0u32;
    let mut last = None;
    let mut read = |at: u64| {
        reads += 1;
        assert!(reads <= 64, "the walk is bounded at 64 reads");
        assert_ne!(at, 0, "offset 0 ends the list and is never read");
        let end = at
            .checked_add(4)
            .expect("a read offset leaves room for its dword");
        assert!(end <= limit, "every read is a whole dword inside the limit");
        if let Some(previous) = last {
            assert!(at > previous, "the walk only moves forward");
        }
        last = Some(at);
        let start = at as usize;
        double_word(&file[start..start + 4])
    };
    match find_extended(first, limit, id, &mut read) {
        Ok(Some(found)) => {
            let start = found as usize;
            assert_eq!(double_word(&file[start..start + 4]) as u8, id);
        }
        Ok(None) => {}
        Err(refused) => match refused.kind() {
            FindExtendedErrorKind::OutsideLimit => assert!(
                refused
                    .offset()
                    .checked_add(4)
                    .is_none_or(|end| end > limit),
                "a walk refused as outside the limit names an offset outside it"
            ),
            FindExtendedErrorKind::TooManyHops => {
                assert_eq!(reads, 64, "a walk refused for its hops read 64 entries")
            }
            _ => unreachable!("find_extended has no other refusal"),
        },
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((registers, rest)) = data.split_first_chunk::<24>() else {
        return;
    };
    let Some((walk_head, file)) = rest.split_first_chunk::<3>() else {
        return;
    };
    let words: [u32; 6] = core::array::from_fn(|i| double_word(&registers[i * 4..i * 4 + 4]));
    let [
        capability_length,
        structural_parameters_1,
        structural_parameters_2,
        capability_parameters_1,
        doorbell_offset,
        runtime_offset,
    ] = words;
    let capabilities = Capabilities::decode(
        capability_length,
        structural_parameters_1,
        structural_parameters_2,
        capability_parameters_1,
        doorbell_offset,
        runtime_offset,
    );
    assert_eq!(
        capabilities,
        Capabilities::decode(
            capability_length,
            structural_parameters_1,
            structural_parameters_2,
            capability_parameters_1,
            doorbell_offset,
            runtime_offset,
        )
    );

    assert!(capabilities.operational() <= 0xff, "CAPLENGTH is one byte");
    assert_eq!(capabilities.version(), (capability_length >> 16) as u16);
    assert_eq!(capabilities.maximum_slots(), structural_parameters_1 as u8);
    assert!(
        capabilities.maximum_interrupters() < 1 << 11,
        "MaxIntrs is 11 bits"
    );
    assert_eq!(
        capabilities.maximum_ports(),
        (structural_parameters_1 >> 24) as u8
    );
    assert!(
        capabilities.scratchpads() < 1 << 10,
        "the scratchpad count is 10 bits"
    );
    assert!(matches!(capabilities.context_size_bytes(), 32 | 64));
    assert_eq!(
        capabilities.extended() % 4,
        0,
        "the extended pointer counts dwords"
    );
    assert!(capabilities.extended() < 1 << 18);
    assert_eq!(capabilities.doorbells() % 4, 0, "DBOFF is dword aligned");
    assert_eq!(capabilities.runtime() % 32, 0, "RTSOFF is 32-byte aligned");
    assert_eq!(
        capabilities.has_64_bit_addressing(),
        capability_parameters_1 & 1 != 0
    );
    let segments = capabilities.maximum_event_ring_segments();
    assert!(segments.is_power_of_two() && segments <= 1 << 15);
    assert_eq!(
        segments.trailing_zeros(),
        (structural_parameters_2 >> 4) & 0xf
    );

    // Every port's register follows the last at the 16-byte stride, from the operational base.
    let mut previous = None;
    for port in 1..=capabilities.maximum_ports() {
        let offset = capabilities
            .port_status_and_control(PortNumber::new(port).expect("ports count from 1"))
            .expect("every port up to the maximum has a register");
        assert!(offset >= capabilities.operational());
        if let Some(before) = previous {
            assert_eq!(offset, before + 0x10);
        }
        previous = Some(offset);
    }
    // A port past the maximum has no register; port 0 is not a port number at all.
    assert_eq!(PortNumber::new(0), None);
    if let Some(past) = capabilities
        .maximum_ports()
        .checked_add(1)
        .and_then(PortNumber::new)
    {
        assert_eq!(capabilities.port_status_and_control(past), None);
    }
    // Doorbell 0 and every slot's have a register at the stride; one past the last slot has none.
    for target in 0..=capabilities.maximum_slots() {
        assert_eq!(
            capabilities.doorbell(target),
            Some(capabilities.doorbells() + 4 * u64::from(target))
        );
    }
    if let Some(past) = capabilities.maximum_slots().checked_add(1) {
        assert_eq!(capabilities.doorbell(past), None);
    }
    assert_eq!(
        capabilities.interrupter(EVENT_RING_DEQUEUE_POINTER_REGISTER)
            - capabilities.interrupter(INTERRUPTER_MANAGEMENT_REGISTER),
        EVENT_RING_DEQUEUE_POINTER_REGISTER - INTERRUPTER_MANAGEMENT_REGISTER
    );
    assert!(capabilities.interrupter(INTERRUPTER_MANAGEMENT_REGISTER) >= capabilities.runtime());

    let id = walk_head[0];
    let first = u64::from(u16::from_le_bytes([walk_head[1], walk_head[2]]));
    walk(file, capabilities.extended(), id);
    walk(file, first, id);
});
