# Scheduler admission for Process source planning

Recorded 2026-12-04 06:11 CET.

The source capture led the queue while the same chat held both ordinary compiler slots. A regression fixture reproduced the delay, starting collection at 100 after the first compile finished instead of at 10 when the plan arrived. Both scheduler implementations now allow one extra plan per owner beyond the ordinary slot limit. Ordinary job slots, the global concurrency limit, shared lanes, the host reservation, and memory headroom checks still apply.

The TypeScript and independent Python simulations agree across the 14 checked-in and 80 seeded scenarios. The new fixtures cover one concurrent extra plan, a second plan remaining queued, a third compile remaining queued, and a plan deferred because it would exceed the host memory budget. The focused Rust test compiled the production selector, event store, snapshot projection, and Warden receipt code in a small pinned offline harness and passed both new cases.

The live scheduler admitted `full-d1204-wasi-fault-v6` with both existing native compiler owners still running. Host admission granted 1,024 MB under the existing memory floor, and the source owner began copying its managed source lane. The build remains pending until it seals and verifies that snapshot.

The full TypeScript scheduler suite passed all 34 tests after the targeted run.

The browser candidate sealed source `sha256:4d9d841ab1e4585e82638298ca8aa2556b1d0eb555254d0972648f70d1d62675` with 178,194 files. Independent byte comparisons verified the held Process JSON and SEMIO descriptor pair and the relocated Mesh model fields against the repaired live files. The held source reservation shrank to 512 MB, and the temporary source-admission priority was cleared. The locked Process WASI graph passed with 1,043 reachable units.
