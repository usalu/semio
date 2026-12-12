# Resource Leases Retired Count Regression (2026-12-08)

## Verdict
Both the test and the code were wrong, in two separate places. Neither came from compiler-store receipt v2, lane shard images or disk reservations.

1. `testResourceLeases` line 47 (stale test). Commit 5db034ffe534 (2026-11-20) made `releaseQueueClaimV1` in `🔒️leases/🟦️.ts` unlink a queued claim file on release ("a claim never outlives its acquisition"). The test still assumed a released claim stays on disk for the sweep, so `retired` was 0. The fix keeps a copy of the held claim file and restores it after release, which models a claim whose unlink failed or whose owner crashed. The sweep then must retire it (examined 1, retired 1, only the admission database left).
2. Next failure, line 186 (code regression). Commit 3d62b2ef22c5 (2026-11-18) made `awaitQueuedTurn` drop every ticket whose pid is gone from the turn decision, even when its claim lock was still held. That broke the documented law "the claim lock is the proof, a pid is only a hint". Fix: a ticket leaves `live` only when it was reaped, meaning its claim lock was acquired. The `ticketPidGoneV1` docstring now says so. Dead-pid tickets are still reaped first.

## Files
- 🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/🔒️resource-leases/🟦️.ts

## Verification
- `testResourceLeases` was run through a driver (lease-driver.ts) under the real envelope. Before the fix it failed at line 47, then at line 186. After the fix it passed with DRIVER-OK, including admission, concurrency, retirement and the queue suites it calls.
- `repo test` on the cargo-build-lease test file and `repo typecheck --local` were started in the background. Their results are not recorded here. A direct run of `proveCargoBuildLeasesV1` without the process envelope variable fails before reaching the lease suite.
