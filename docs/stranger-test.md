# The stranger cadence

The release's whole claim is that a stranger, given this repository and nothing else, can build
the crate and run its proofs from the README alone. A real agent runs that check on a
cadence, and the weekly `stranger cadence` job fails when the
last run is past 28 days.

What a run is:

1. Clone the repository fresh.
2. Follow the README and nothing else: build, test, and run the proofs.
3. Note every place the README lied, omitted, or assumed. Those are findings against the README,
   not against the stranger.
4. Record the date on the line below.

Last run: 2026-12-15

Result of that run: a fresh clone, following the README alone, built the crate, passed 68 unit and
26 documentation tests, built the library for all three bare-metal targets, passed the tests and
the x86_64 bare-metal build at Rust 1.85, the stated minimum, and ran both examples. `cargo kani`
verified all 18 harnesses in 4m22s, and one falsification patch made its harness fail as the
README says. It found one false claim: the line that says to trust a run printing "15 successfully
verified harnesses", where the run printed 18. Its limit, as before: Kani was already installed, so
the install steps went untested. The full record is in
[the run appendix](stranger-test-run-2026-12-15.md). The previous run is
[issue #18](https://github.com/partsfoundry/extensible_host_controller_interface/issues/18), and
the one before it, the first that ran every proof, is in
[its appendix](stranger-test-run-2026-11-11.md).
