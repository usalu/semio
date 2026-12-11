# Guest Compile Cancellation And Retry

Two workspace regressions were added to owned-guest-laws: cancellation at GuestCompiling leaves the real fixture staged and a later genesis succeeds; a second caller awaiting an already-held OnceCell reaches its own deadline, after which a fresh caller can initialize the released cell. Pinned rustfmt parsed the test file in 20261210T220756676Z-51261-mdki0f; the full workspace tests were not run.

The isolated pinned-Rust harness extracts the current verify_once, GuestVerificationProgress and its Drop, plus the exact compile propagation statement. Six neutral cases cover transient cancellation, stall and deadline versus permanent catalog and other refusals and success. It also polls an actual verification future to pending, drops it, and observes Verifying revert to Staged. All passed in 20261210T220821237Z-51697-9dfvnz; a separate SQLite oracle matched the six classification rows in 20261210T220726064Z-50691-oekf0p.

The isolated test models the compile boundary and OnceCell cache decision. It does not execute the real catalog, guest runtime or concurrent waiter; the authored workspace tests must still run in the full workspace. Generated Rust and binary were removed.
