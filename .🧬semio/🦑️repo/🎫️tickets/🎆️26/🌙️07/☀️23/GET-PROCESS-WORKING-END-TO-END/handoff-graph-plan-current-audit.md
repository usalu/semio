# Handoff Graph Plan Capacity Verification

Verified 2026-12-03 18:17 CET through the repository tool runner. The existing handoff and [graph plan pinning record](graph-plan-pinning.md) describe the behavior change that prevents a worker from running indefinitely above its memory grant. The focused current runs passed 31 tests and 297 assertions.

| Exact selection | Verdict | What passed |
| --- | --- | --- |
| Host capacity plan booking, plan decline, elastic curve and parent pin | 18 passed and 222 assertions | Reserved-but-unrealized graph growth stays booked, stale or post-peak bookings decay, regrowth resolves without counting its own charge twice, and a parent funding child capacity stays fully charged. SQLite checks the headroom independently. |
| Resident graph grant growth | 13 passed and 75 assertions | Successful upgrades resume the existing worker, a denied upgrade keeps it stopped while waiting, an over-grant worker is re-admitted with sufficient memory, and an impossible booking returns the typed ceiling refusal. |

Both runs selected explicit test files and exited zero. The test outcomes apply to booking, dispatch and worker lifecycle behavior in those controlled cases. No new physical full-graph peak measurement was taken and the active Process WASI request remained queued at the adjacent sample.
