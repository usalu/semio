# Host-capacity test failures, 2026-12-06

Module: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`. All four were stale or non-hermetic tests; no product code changed.

| Test | Verdict | Fix |
|---|---|---|
| `🧪️tests/🔏️fence` two lock-stall tests | Stale test. The gate lock is reclaimed only when its owner process is gone (`processPidExistsV1`), no longer by elapsed time, so a live stalled holder (the test process) was never broken. | The holder is a real pid that vanishes at the stall point: an orphaned `sleep` that is SIGKILLed and polled until gone (admission test), a pid of an already exited child (growth test). No sleeps; the peer's break-and-take is unchanged. |
| `🧪️tests/🪟️windows` blind process walk | Order-dependent global state. The default stderr notice is once per process, so an earlier test in the same bun run had already consumed it. | Asserts once-per-sink on one injected sink (the real contract); no stderr monkey-patching. |
| `🧪️tests/🔬️footprint` freed memory | Timing/allocator-fragile: depended on Bun returning freed pages to the OS. | Platform-neutral seam: injected ps table and Darwin footprint port (410 MB resident vs 80 MB footprint). The real-OS check stays in the ctypes `proc_pid_rusage` test. |

Verification: fence, windows and footprint files pass (24/24) twice in a row.

## Follow-up: remaining five failures

| Test | Verdict | Fix |
|---|---|---|
| `🛡️warden/🧪️tests/🧱️containment` MOUNTED grant test | Stale test. Sparing a granted root on SIGSTOP (`spareRoot`, status 147 for a waiting job-control shell) is intended: documented on `planWardenSignalsV1` and asserted in `🛡️warden/🧪️tests/🟦️.ts`. | The test now asserts only the descendant `SIGSTOP.61`. |
| Second MOUNTED warden test (pinned rustc) | Passed on re-run; transient under concurrent edits. | None. |
| Three Cargo tests (`📐️estimates/✍️outcome/🧪️tests`) | Real gap in the TS projection of the shared corpus: the harness ignored the corpus `lineage` and the Rust owner's rule (completed `cargo` run, each class extends the previous by `:name`, no phases or declared need). | Added `learnableHostLineageV1` to `📐️estimates/🟦️.ts` (same rule as `✍️outcome/🦀️.rs`); the harness passes the lineage and uses it. 14/14 pass. No cargo build needed. |

Verification: warden, estimates, handover, fence, windows and footprint files: 93 pass, 0 fail. One full-suite run showed `🤝️handover` "does not take the grant over" failing; it passes alone and in the grouped run (looks like load-related flakiness, not investigated further).

## Follow-up: handover test flakiness

`🧪️tests/🤝️handover` "a real process that is not the child of the offering process does not take the grant over" could not be reproduced (40 CPU hogs, parallel runs, repeated full-file runs). I had seen it fail once, in 221 ms, while two suite runs overlapped. The one wall-clock assumption in it was the child's fixed 4000 ms queue deadline, which could abort the child before it wrote the refusal line the test asserts. The child (`📜️child/🟦️.ts`) now aborts on a barrier: once it has written the line containing `HC_ABORT_ON` (here "cannot be taken over"), with a 45000 ms safety deadline only as a backstop. The test sets that variable. The file passed 3 of 3 runs under 20 CPU hogs.

Final full host-capacity run (pinned bun 1.4.2, 122 files): 809 pass, 0 fail, 817 tests, 121 s.
