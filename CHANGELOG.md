# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- `ProducerRing::entry_direct_memory_access_bus_address`, `ProducerRing::dequeue_pointer` and
  `EventRing::dequeue_pointer` panic in every build when the address would pass the end of the
  address space. A release build used to wrap the address.

## 0.1.0-pre.10

- **Breaking:** the names that call the address a device sees a physical one take the term of the
  2026-12-24 18:03 UTC name ruling at
  [issue #80](https://github.com/partsfoundry/extensible_host_controller_interface/issues/80).
  `ProducerRing::entry_physical_address` is now `entry_direct_memory_access_bus_address`. The
  parameter names are `base_direct_memory_access_bus_address` for `new` and `try_new` on
  `ProducerRing` and `EventRing`, `transfer_request_block_direct_memory_access_bus_address` for
  `ProducerRing::complete`, `target_direct_memory_access_bus_address` for
  `TransferRequestBlock::link`, `input_context_direct_memory_access_bus_address` for
  `address_device`, `configure_endpoint` and `evaluate_context`, and
  `buffer_direct_memory_access_bus_address` for `data`, `normal` and
  `fits_one_transfer_request_block`.
  `registers::DEVICE_CONTEXT_BASE_PHYSICAL_ADDRESS_ARRAY_POINTER_REGISTER` is now
  `registers::DEVICE_CONTEXT_BASE_ADDRESS_ARRAY_POINTER_REGISTER`, and
  `registers::EVENT_RING_SEGMENT_TABLE_BASE_PHYSICAL_ADDRESS_REGISTER` is now
  `registers::EVENT_RING_SEGMENT_TABLE_BASE_ADDRESS_REGISTER`. No value changes.
- **Breaking:** `memory_address_kinds` is pinned by its release tag `v0.1.0-pre.1` in place of a
  commit. A caller that pins it by `rev` must name the same `tag`, because Cargo reads the two as
  different sources and the `VirtualDeviceAddress` types do not match.

## 0.1.0-pre.9

Every name below that is new is provisional until the first release, except the public names the 2026-12-17 (UTC) name ruling ratifies.

- The 2026-12-17 (UTC) name ruling ratifies every public name in the census, and each now carries
  a ratified `Name:` block. `context::RouteString::tiers` is now `tier_count`,
  `context::Hub::ports` is `port_count`, `context::SlotContext::entries` is `context_entries`,
  and `registers::COMMAND_INTERRUPTS` is `COMMAND_INTERRUPT_ENABLE`. The public parameters take
  the ruled unit and address words: `base_physical_address`, `maximum_packet_size_bytes`,
  `dequeue_pointer`, `buffer_physical_address`, `target_physical_address`,
  `input_context_physical_address`, `length_bytes`, `first_offset`, `limit_offset` and
  `context_entries`. `dequeue_pointer` stays as the specification's register term, and no value
  changes.
- **Breaking:** every address the controller uses is a `VirtualDeviceAddress` of
  `memory_address_kinds`, a new dependency, in place of a `u64`. That covers the ring bases, the
  entry and event ring dequeue addresses, and the address `ProducerRing::complete` takes. It also
  covers the buffer, context and link addresses of the Transfer Request Block (TRB) constructors,
  and the `transfer_request_block` field of `Event::Transfer` and `Event::Command`. A processor
  address or a physical one no longer compiles there. Wrap an address with
  `VirtualDeviceAddress::new` and read it with `get`. `ProducerRing::dequeue_pointer` and the
  functions that take its value keep `u64`, because the value also carries the cycle bit. No value
  changes.

## 0.1.0-pre.8

Every name below that is new is provisional until the first release.

- Every count of bytes puts a quantity word before `_bytes`. `Capabilities::context_bytes` is now `context_size_bytes`, as are the `context_bytes` parameters of `context::input_offset` and `context::device_offset`. `Event::EventData`'s `transferred_bytes` is now `transferred_length_bytes`, and the endpoint context's `average_transfer_request_block_bytes` parameter is now `average_transfer_request_block_length_bytes`. The size of a context is a fixed dimension of the controller, and the transferred count is the extent of one transfer. No value changes.

## 0.1.0-pre.7

Every name below that is new is provisional until the first release.

- The port's preserved bits and the waits cite the specification and OpenBSD, or say they are this
  crate's own choice. No value changes.
- `CLASS_CODE`, the class code every controller this crate drives reports on Peripheral Component
  Interconnect (PCI). It moved here from `pci_configuration_space`, which no longer names the
  classes of particular controllers.
- A slot context can describe a device behind a hub (xHCI 1.2 sections 4.3.7, 4.5.2 and 6.2.2, and
  Universal Serial Bus (USB) 3.2 section 8.9).
  `context::RouteString` is the route through at most five hubs, with `ROOT`, `MAXIMUM_TIERS`,
  `new`, `get`, `tiers` and `downstream`; a USB 2 hub's port past 15 takes 15 in the route
  (xHCI 1.2 Table 6-4).
  `context::Hub` carries a hub's port count, multiple transaction translators and think time
  (`context::TransactionTranslatorThinkTime`, with `from_bit_times` and `bit_times`), and
  `context::TransactionTranslator` the high-speed hub slot and port a low-speed or full-speed
  device talks through. `context::SlotContext` holds them all with the speed, root port and
  entries; `on_root_port` builds a root port's device, `behind_hub` works out a child's route and
  translator from its hub's context, and `double_words` gives the eight words. `context::slot`
  stays as it was.
- Three proofs cover the route string, the hub fields' bits and the translator rule.

## 0.1.0-pre.6

Every name below that is new is provisional until the first release.

- `Event` decodes every event type the xHCI 1.2 specification defines (section 6.4.2). The new
  variants are `BandwidthRequest` (completion code and slot), `Doorbell` (`reason`, completion
  code, slot and `virtual_function`), `DeviceNotification` (`notification_type`, `data`,
  completion code and slot) and `MicroframeIndexWrap` (completion code). `Other` holds only the
  reserved and vendor-defined types and the type codes that name no event.
- A Transfer Event whose Event Data bit is set decodes as the new `Event::EventData`, whose `data`
  is the caller's Event Data value and whose `transferred_bytes` counts the bytes transferred.
  Before, it decoded as `Transfer`, with that value where a transfer request block (TRB) address
  belongs; `Transfer` now always carries a TRB address.
- `Event::Command` carries the Command Completion Parameter (`parameter`) and the virtual function
  (`virtual_function`), and its TRB address drops the four low bits the specification reserves.
  `Event::PortStatus` carries its completion code.
- `transfer_request_block_type` names the event types 35, 36, 38 and 39: `BANDWIDTH_REQUEST`,
  `DOORBELL`, `DEVICE_NOTIFICATION` and `MICROFRAME_INDEX_WRAP`.
- The event proof covers every event type, and holds that no bit the specification reserves in a
  type changes what the event says.
- A TRB's transfer length is `TransferByteCount`, which holds 0 to 65,536 bytes and refuses more,
  with `new` and `get`. One TRB may carry 65,536 bytes (xHCI 1.2 section 6.4.1.1), which a `u16`
  could not hold. `TransferRequestBlock::data`, `TransferRequestBlock::normal` and
  `fits_one_transfer_request_block` take it in place of a `u16`, and the builders stay infallible.
- `TransferRequestBlock::from_dwords` and `TransferRequestBlock::dwords` are now
  `from_double_words` and `double_words`, ratified 2026-11-30.
- `Event::EventData` field `transferred` and `Event::Transfer` field `residual` are now
  `transferred_bytes` and `residual_bytes`, and `TransferLength` is now `TransferByteCount`.
  The maintainer ratified the other event names as built on 2026-11-30.
- A refusal is a `Result` whose error says why, in one shape for every error: `#[non_exhaustive]`,
  `Display` in lower case, `core::error::Error`, and `Clone`, `Copy`, `PartialEq`, `Eq` and
  `Hash`.
- Breaking: `ProducerRing::complete` returns `Result<(), CompleteError>` in place of a `bool`.
  `CompleteError::Stale` is an entry of the ring with no outstanding TRB (reported already,
  overwritten, or not placed yet), and `CompleteError::Foreign` is no TRB entry of the ring.
- Breaking: `registers::find_extended` returns `Result<Option<u64>, FindExtendedError>`. `Ok(None)`
  is an absent id or no list; `FindExtendedError` has `kind()`, `OutsideLimit` or `TooManyHops`
  in `FindExtendedErrorKind`, and `offset()`, where the walk would have read next. A broken
  controller no longer reads as an absent capability.
- `ProducerRing::try_new` and `EventRing::try_new` refuse a size out of range with
  `NewRingError::EntriesOutOfRange`, which names the size and the range; `new` still panics on
  one, as its `# Panics` section says.
- `CompleteError`, `NewRingError`, `FindExtendedError`, `FindExtendedErrorKind` and `try_new` were
  ratified as built on 2026-11-30.
- A new proof, `complete_tells_a_stale_physical_address_from_a_foreign_one`, and the capability walk's proof
  covers its refusals.

## 0.1.0-pre.5

Every name below that is new is provisional until the first release.

- The dwords of a Transfer Request Block (TRB) are private: `from_dwords`, `dwords` and
  `interrupt_on_completion` read and build them, and `to_le_bytes` and `from_le_bytes` give the
  form memory holds.
- `ProducerRing::enqueue`, which never refused, is no longer public; `try_enqueue` is the way in.
- The data direction is `Direction` (`In`, `Out`), not a `bool`.
- Slots, device context indices, ports and speeds are `SlotId`, `DeviceContextIndex`,
  `PortNumber` and `PortSpeed`, each refusing its reserved values, so the compiler tells them
  apart. The `port::speed` constants are `PortSpeed`'s associated constants.
- `doorbell` answers `None` past the last slot, as every other register offset does.
- `Event` and its variants, `TransferRequestBlockPlacement`, `DebounceVerdict`, `Capabilities`
  and `SupportedProtocol` are `#[non_exhaustive]`; the two register structures read through
  methods named after their old fields.
- A completion code is `CompletionCode`, with the specification's codes as associated constants
  and `name` as a method; the `completion` module is gone.
- `Capabilities` reads 64-bit addressing (`has_64_bit_addressing`) and the event ring segment
  bound (`maximum_event_ring_segments`).
- The Host Controller Event decodes as `Event::HostController`, with its code, not as `Other`.
- The boot-keyboard direct memory access (DMA) layout and `PAGE_BYTES` leave the crate for
  `examples/boot_keyboard_layout.rs`: the crate fixes no layout.
- Every public type derives `Hash`; the placement, `try_enqueue`, `complete` and the builders are
  `#[must_use]`.
- The documentation speaks of the caller, not of one driver and a kernel, the main entry points
  carry examples, the TRB builders say they carry at most 65,535 bytes, and the manifest names
  its documentation.

## 0.1.0-pre.4

- The crate's code does not change. The README names the checks that have not run on a controller in
  silicon, and the stranger-test record is current.

## 0.1.0-pre.3

- No `Unreleased` section existed, so these lines come from the commits since 0.1.0-pre.2.
- The `endpoint` builder masks the endpoint type to its three bits again, and its falsification
  patch drops the mask. Every code fits the field today, so no value changes.
- Each module says when a driver reaches for it, and the two ring proofs cover only the sizes
  the constructors accept.
- The README gives the Kani install command on one line a reader can paste.

## 0.1.0-pre.2

- Breaking: the nine compile-time overlap checks (the `*_DO_NOT_OVERLAP` constants of `context`,
  `event`, `port`, `registers` and `transfer_request_block`) are crate-private, so they leave the
  public surface. They only ever asserted at compile time that bit fields share no bit.
- The crate forbids `unsafe` code. The crate names every code it hands back, refuses the ring
  sizes a controller refuses, and lets a producer ring refuse at capacity (`try_enqueue`).
- The endpoint type is an enum and the minor revision reads from a value that is not 0. Two
  tri-state fields are enums, and the port offset has a bound.
- The crate names interrupters, Supported Protocol capabilities and the driver's waits, with bit
  mnemonics as aliases, and examples show a whole transfer.
- Event decoding, the builders, capability decode, the debounce and the ring wrap have proofs.

## 0.1.0-pre.1

- First version.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
