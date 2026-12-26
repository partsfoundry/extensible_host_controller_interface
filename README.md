# extensible_host_controller_interface

[![check](https://github.com/partsfoundry/extensible_host_controller_interface/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/extensible_host_controller_interface/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/extensible_host_controller_interface/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/extensible_host_controller_interface/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/extensible_host_controller_interface#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](https://github.com/partsfoundry/extensible_host_controller_interface/blob/main/Cargo.toml)

Everything a Universal Serial Bus (USB) host controller (xHCI) driver computes, with nothing it
touches. That covers register offsets and field decode, Transfer Request Block (TRB) construction
and decode, the producer and event ring cycle discipline, slot and endpoint contexts, port status
and the port debounce. The caller performs every volatile access and owns the direct memory access
(DMA) memory. This crate supplies the arithmetic, so it runs in `no_std`, tests on the host and
suits a model checker. It does not touch hardware, allocate, or drive a controller on its own.

## EXAMPLES

The crate is not on crates.io. Depend on it by git, pinned to the commit of this repository's `main`
whose README you are reading, and never to a branch. The example also imports
`memory_address_kinds::VirtualDeviceAddress`, the type of every address the controller uses. That
crate is not on crates.io and this crate does not re-export it, so add it at the release tag this
crate's `Cargo.toml` pins:

```toml
[dependencies]
extensible_host_controller_interface = { git = "https://github.com/partsfoundry/extensible_host_controller_interface", rev = "<full commit hash>" }
memory_address_kinds = { git = "https://github.com/partsfoundry/memory_address_kinds", tag = "v0.1.0-pre.1" }
```

Two tags of `memory_address_kinds`, or a tag and a `rev` of the same commit, give two
`VirtualDeviceAddress` types, and the example does not compile.

```rust
use extensible_host_controller_interface::{
    Capabilities, PortNumber, ProducerRing, TransferRequestBlock,
};
use memory_address_kinds::VirtualDeviceAddress;

// QEMU's qemu-xhci: 0x40 bytes of capability registers, 64 slots, 16 interrupters and 8 ports
// (4 USB 2 and 4 USB 3, the defaults), runtime at 0x1000, doorbells at 0x2000. Port 1's status
// register and the command ring's doorbell:
let caps = Capabilities::decode(0x0100_0040, 0x0800_1040, 0, 0x0000_7000, 0x2000, 0x1000);
let port_1 = PortNumber::new(1).unwrap();
assert_eq!(caps.port_status_and_control(port_1), Some(0x440));
assert_eq!(caps.doorbell(0), Some(0x2000));

// A four-entry command ring: three usable slots, then a link TRB back to the first.
let mut ring = ProducerRing::new(VirtualDeviceAddress::new(0x1000), 4);
let a = ring.try_enqueue(TransferRequestBlock::enable_slot()).unwrap();
assert_eq!((a.index, a.transfer_request_block.is_cycle(), a.link), (0, true, None));
// When the Command Completion Event names that TRB, report it, which frees its entry.
ring.complete(VirtualDeviceAddress::new(0x1000)).unwrap();
```

The caller writes each placed TRB (and the link, when `link` is `Some`) to entry `index` through
its own mapping of the ring, then rings the doorbell.
`ring.entry_direct_memory_access_bus_address(index)` is where the controller sees that entry, not
an address for the caller to write through.

`examples/fake_controller.rs` runs a whole control transfer against a controller simulated in
memory: the driver places it with `try_enqueue`, and the fake consumes the transfer ring and
writes a Transfer Event. The driver then decodes the event and reports it with `complete`. Run it
with `cargo run --example fake_controller`.

The crate fixes no layout for the DMA memory: the caller places each ring, context and buffer.
`examples/boot_keyboard_layout.rs` shows one layout, a page for each structure of a single-slot
boot-keyboard driver. Run it with `cargo run --example boot_keyboard_layout`.

## What is proven

Eighteen [Kani](https://github.com/model-checking/kani) harnesses, in `src/verification.rs`:

- `a_producer_ring_stays_in_bounds`: from every reachable state, a producer ring never places a TRB
  on its link slot or past its end, and places the link exactly on the last slot.
- `the_event_ring_stays_in_bounds_and_flips_only_at_the_wrap`: from every reachable state, consuming
  an event leaves the dequeue index inside the segment, flips the cycle bit exactly when the index
  wraps to zero, and keeps the `ERDP` address inside the segment. The proof assumes the segment does not
  run past the end of the 64-bit address space.
- `the_capability_walk_ends_and_stays_inside_the_limit`: for any start, limit and id, and any dword
  the controller returns at each read, `find_extended` makes at most 64 reads. Each read is at a nonzero
  offset whose whole dword is inside `limit` and past the previous read. The result is only an offset
  it read whose id matched. A refusal outside the limit names an offset whose dword does not end
  inside it, and a refusal for its hops comes after exactly 64 reads.
- `a_device_context_index_is_one_to_thirty_one_and_distinct`: for every endpoint address, the device
  context index is from 1 to 31, endpoint 0 is index 1 in both directions, two different endpoints
  never share an index. The offsets of every index lie inside a 32- or 64-byte-per-context
  device or input context.
- `a_slot_context_keeps_each_field_in_its_own_bits`: for every input, a slot context reads back
  each field from exactly the bits the specification gives it, and the reserved dwords stay zero.
- `a_route_string_grows_by_one_tier_per_hub`: for every route and port, a route below a hub
  accepts exactly the ports from 1 below fewer than five hubs. It keeps every tier of the route
  above it and puts the port in the next tier, written as 15 past 15.
- `a_hub_slot_context_keeps_each_field_in_its_own_bits`: for every slot context with a route, hub
  fields and a transaction translator, each field reads back from its own bits. The Multiple
  Transaction Translators (MTT) bit and the think time are set only as the specification allows, and
  the reserved bits and dwords stay zero.
- `a_device_behind_a_hub_talks_through_the_nearest_high_speed_hub`: for every hub and child, the
  child keeps the hub's root port, extends its route, and talks through the translator xHCI 1.2
  sections 4.3.7 and 4.5.2 name; only a hub has children, and only on ports it has.
- `an_endpoint_context_keeps_each_field_in_its_own_bits`: for every input, an endpoint context
  reads back each field from exactly the bits the specification gives it. Every endpoint type reads
  back as its own code, the dequeue pointer reassembles from its two dwords, and the reserved bits
  and dwords stay zero.
- `a_port_write_never_acknowledges_what_nobody_asked_to`: for any port status register value,
  `write_value` writes the preserved bits plus exactly the bits asked for, so writing nothing writes
  no change bit, no Port Enabled bit and no reset. The speed id is the four bits it comes from.
- `the_interrupt_interval_is_the_exponent_the_specification_asks_for`: for any speed and
  `bInterval`, a full- or low-speed interval is the largest exponent within the device's period,
  between 3 and 10, and any other is the device's exponent less one. The default control packet exists for
  speeds 1 to 5 and no others.
- `every_event_decodes_from_the_bits_the_specification_gives`: for any four dwords, an event
  decodes to the variant its type names, each field from exactly its own bits, and neither the
  cycle bit nor any bit the specification reserves in that type changes what it says.
- `every_command_trb_puts_its_slot_endpoint_and_pointer_in_their_fields`: for every input, each
  command and data TRB holds its slot, endpoint and pointer where the specification puts them,
  and nothing outside its fields.
- `a_transfer_length_is_at_most_64_kibibytes_and_fits_one_block`: a transfer length is 0 to
  65,536 and fills the 17-bit TRB Transfer Length field and nothing past it, and a buffer fits one
  TRB exactly when its first and last byte lie in the same 64 KiB block.
- `the_capability_registers_decode_each_field_from_its_own_bits`: for any six capability
  registers, each decoded field comes from exactly its own bits at its own width.
- `the_port_debounce_answers_by_its_timeout`: over four samples at times that do not run
  backwards, the debounce never keeps reading at or past its timeout, and says settled exactly
  when nothing changed for the stable interval.
- `a_producer_and_a_consumer_agree_across_the_wrap`: a modeled controller follows the cycle bits
  and the link of a ring of 3 to 5 entries, through any ten steps within the ring's capacity. It
  sees a TRB exactly when one is outstanding, in the order the producer placed them.
- `complete_tells_a_stale_direct_memory_access_bus_address_from_a_foreign_one`: from every
  reachable state of every ring size, `ProducerRing::complete` refuses an address as foreign
  exactly when it is no TRB entry of
  the ring, and as stale exactly when it is an entry with no outstanding TRB. A refusal changes
  nothing, and an accepted report leaves outstanding only the TRBs after the one it names.

Install Kani and run them as "Building and testing" below describes.

## What the caller does

The crate computes; the caller performs every access, in this order. On x86_64 a compiler fence
is enough for each barrier below. On aarch64 and riscv64, which order memory weakly, each one is
a barrier instruction (Linux spells them `wmb()` and `rmb()`).

To produce a TRB on a command or transfer ring:

1. Report each completion event's TRB pointer to `ring.complete`. The ring counts the TRBs
   outstanding (placed, with no completion event yet) from those reports, and
   `ring.try_enqueue` refuses once `ring.capacity()` of them are. `complete` refuses with
   `CompleteError::Stale` an event for a TRB already reported, and with `CompleteError::Foreign`
   an address that is no TRB of the ring.
2. Call `ring.try_enqueue`, then write dwords 0 to 2 of the placed TRB to entry `index` with
   volatile writes, through the caller's own mapping of the ring.
3. Issue a write barrier, then write dword 3, which holds the cycle bit. Until that bit matches,
   the controller treats the TRB as not yet produced (xHCI 1.2 section 4.9.2).
4. When `link` is `Some`, write the link TRB at its index the same way.
5. Issue a write barrier, then write the doorbell register.

To consume an event:

1. Read dword 3 of the entry at `event_ring.index()` with a volatile read. The controller writes
   that dword last (xHCI 1.2 section 4.11.3).
2. When `event_ring.is_ready` says no, stop. Otherwise issue a read barrier, then read dwords 0 to
   2, and decode the four with `Event::decode`.
3. Call `event_ring.advance()`, and after the events of this pass, write
   `event_ring.dequeue_pointer().get() | registers::EVENT_RING_DEQUEUE_POINTER_BUSY` to the
   interrupter's `ERDP` register (xHCI 1.2 section 4.9.4). The busy bit clears Event Handler Busy,
   and without it the interrupter raises no further interrupt (section 4.17.2).

## Building and testing

```sh
cargo build
cargo test
rustup target add x86_64-unknown-none aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none   # also aarch64-unknown-none-softfloat, riscv64imac-unknown-none-elf
```

Run `rustup target add` once, before the first bare-metal build. Without it, that build stops with
`can't find crate for core`. The tests run on the host in about a second.

### Running the proofs

The proofs need Kani, which `rustup` does not install. Install it once, with network access,
since the setup step downloads a model checker:

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
```

CI uses version 0.68.0, and another version may verify differently.

Then `cargo kani`, from the crate's directory, runs all eighteen harnesses. On an x86_64 Linux
desktop that takes about 4 minutes and peaks near 0.8 gigabytes of memory.
`the_capability_walk_ends_and_stays_inside_the_limit` takes about half of that time. CI
runs plain `cargo kani`, with no extra flags. To run one harness, give its full path and `--exact`:

```sh
cargo kani --harness verification::a_producer_ring_stays_in_bounds --exact
```

A passing run prints several lines that look alarming. All of them are expected:

- `warning: use of an unstable feature`, about `#![feature(register_tool)]`, which Kani sets.
- `warning: Found the following unsupported constructs: caller_location (1), foreign function (1)`,
  followed by "Verification will fail if one or more of these constructs is reachable". A run that
  ends in `VERIFICATION:- SUCCESSFUL` never reached them.
- Hundreds of `aborting path on assume(false)` lines. They mark paths that a harness's assumptions
  rule out.
- A check described as unreachable code. It reports code that cannot run, and it is no failure.
- Source paths under `/home/runner/.rustup`, a directory that does not exist on your machine. They
  come from the toolchain Kani ships.

Trust the last line of the run: `Complete - 18 successfully verified harnesses, 0 failures, 18 total.`

### Running one falsification patch

```sh
patch -p1 --no-backup-if-mismatch < falsifications/verification.a_producer_ring_stays_in_bounds.patch
cargo kani --harness verification::a_producer_ring_stays_in_bounds --exact   # ends VERIFICATION:- FAILED
git checkout -- src
```

The harness name is the part of the patch's file name after `verification.`. The run ends with
`Complete - 0 successfully verified harnesses, 1 failures, 1 total.`, and the failed check names
the assertion that the patch breaks. `git checkout -- src` reverts the patch.

## BUGS

- A `SuperSpeed` device behind a `SuperSpeed` hub of a higher rank takes the hub's slot and port
  in the translator fields (xHCI 1.2 Table 6-6). A Gen 1 x1 device behind a Gen 1 x2 hub is one
  such case. `SlotContext::behind_hub` gives it none.
- Speeds are the default ids, the associated constants of `PortSpeed`. A controller whose Supported Protocol capability
  has a speed id count other than 0 defines its own, and the crate does not decode its Protocol
  Speed ID dwords.
- No streams, isochronous or bulk transfers: the crate builds the TRBs a boot keyboard needs and
  nothing more.
- `ProducerRing::try_enqueue` refuses at `ProducerRing::capacity` only while the caller reports
  every completion through `ProducerRing::complete`. A caller that stops reporting sees the ring
  fill and refuse, not overwrite: the ring cannot see the controller's dequeue pointer.
- The TRB builders do not check the 64 KiB rule: a data buffer must not cross a 64 KiB boundary
  (xHCI 1.2 section 6.4.1). `fits_one_transfer_request_block` says whether one does, and the
  caller chains several TRBs for a buffer that crosses one.
- One run of this repository's code on a controller in silicon has a bench record: 2026-12-02 (UTC),
  on an Intel 200-series chipset controller. The image's source, as the bench session reported it,
  pins commit
  [`a10790e`](https://github.com/partsfoundry/extensible_host_controller_interface/commit/a10790e1557aa761b889663f68c8a3541d0c5402)
  (0.1.0-pre.4), and the run is evidence for that commit only. It ran scratchpad buffers, event and
  command ring wraps, an endpoint 0 stall and its recovery, and a device at speed id 4 on a USB 3
  root port. The run's USB 3 Supported Protocol capability defined ids 1, 2 and 3, the first three
  rows of xHCI 1.2's Table 7-12 (an example for SuperSpeed Inter-Chip). One attached drive still
  reported id 4, which that capability does not define; `port::speed_of` returns it as reported.
  The host tests and proofs model the controller QEMU presents (`qemu-xhci`), and one port test
  replays the timing a real controller showed after reset. No bench record shows these on
  silicon:
  - the port debounce against devices that bounce (the run's devices did not);
  - the legacy support handoff on firmware that holds the basic input/output system (BIOS)
    semaphore;
  - a device at speed id 5, and the pairing of USB 3 ports with their USB 2 twins in general (one
    pair was inferred);
  - a controller with 64-byte contexts;
  - an event ring busy bit seen set before its dequeue pointer write cleared it;
  - a device behind a high-speed hub through its transaction translator, with one translator and
    with several, and a think time other than 8 bit times;
  - a USB 3 hub, a USB 2 hub of more than 15 ports, and a route through five hubs.

The reference is the xHCI 1.2 specification, chapters 4 to 7.

## Minimum Rust version

1.85. To check it, install that toolchain and its bare-metal target, then test and build with it:

```sh
rustup toolchain install 1.85 --profile minimal --target x86_64-unknown-none
cargo +1.85 test
cargo +1.85 build --lib --target x86_64-unknown-none
```

## License

Licensed under either of the MIT license ([LICENSE-MIT](LICENSE-MIT)) or the Apache License,
Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), at your option.
