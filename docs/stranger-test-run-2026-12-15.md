# Stranger run, 2026-12-15

The second run of this repository's stranger test. This page records what the stranger did, what
it found, and where the README was not enough. The run found one false claim in the README, a
stale harness count in the line that says what a passing proof run prints; it is corrected with
this record.

## How it was run

- One agent session, model DeepSeek V4.1 Flash, acting as both stranger and operator.
- A fresh clone of `main` from GitHub at `48b3da3`, in a new empty directory.
- Its guide was the README and nothing else. It read no source file, no rustdoc and no other
  document before the proofs passed. This page, `CONTRIBUTING.md` and the pull request template
  came after, to record the run.
- Task, in short: from the README alone, reach a build, the tests and the proofs, and write down
  every step where the README was not enough.
- The machine: x86_64 Linux, with stable Rust 1.100.1, a 1.85 toolchain and Kani 0.68.0 already
  installed.

## Result

| Measure | Outcome |
|---|---|
| Build | passed first time, `cargo build`, no warnings, under a second |
| Tests | passed: `cargo test`, 68 unit tests and 26 documentation tests, about a second |
| Bare-metal builds | passed: `cargo build --lib --target` for `x86_64-unknown-none`, `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf` |
| Minimum Rust version | passed: `cargo +1.85 test`, the same 68 and 26, and `cargo +1.85 build --lib --target x86_64-unknown-none` |
| Proofs | passed: `cargo kani`, `Complete - 18 successfully verified harnesses, 0 failures, 18 total.`, in 4m22s; `the_capability_walk_ends_and_stays_inside_the_limit` took most of it |
| Falsification | `patch -p1 --no-backup-if-mismatch` of `verification.a_producer_ring_stays_in_bounds.patch`, then `cargo kani --harness verification::a_producer_ring_stays_in_bounds --exact`, ended `VERIFICATION:- FAILED` and `Complete - 0 successfully verified harnesses, 1 failures, 1 total.`; `git checkout -- src` left `git status` clean |
| Examples | passed: `cargo run --example fake_controller` and `cargo run --example boot_keyboard_layout` |
| Kani installed by the stranger | no. Kani 0.68.0 was already on the machine, so the run did not test the install steps |

A passing `cargo kani` printed 24,580 lines. Among them were the two warnings the README names
(`use of an unstable feature`, and `Found the following unsupported constructs: caller_location
(1), foreign function (1)`), the `aborting path on assume(false)` lines, one check whose status
read unreachable, and source paths under `/home/runner/.rustup`, a directory that does not exist
on the machine that ran it. The README's list of alarming-looking lines held.

## Where the README was not enough

1. The README says the crate carries eighteen harnesses, and its closing line said to trust a run
   that prints `Complete - 15 successfully verified harnesses`. The run printed 18. The count in
   that line had not followed the crate from fifteen harnesses to eighteen.
2. The README gave "about 2 minutes" for `cargo kani` on an x86_64 Linux desktop. It took 4m22s
   here, for eighteen harnesses rather than the seven the first run timed. Both were corrected
   with this record: the line now says 18, and the estimate 4 minutes.

## Questions it would have asked a person

1. Is four and a half minutes a normal `cargo kani` run for this crate, or is something wrong?
2. Was the count in the "trust the last line" example meant to be exact, or an example of the
   shape only?
