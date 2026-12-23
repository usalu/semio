# Why the waiting Cargo check is not admitted (23 Dec, about 02:15)

## Verdict
The refusals that can be shown with numbers are correct: the machine has no room above the floor. One real logic error was found and fixed, but it is not what keeps the build waiting.

## Numbers at refusal (status, atMs 1797988493793)
available 6861 - floor 3276 - compressed/swap charge 1228 - reserved but not resident 2448 = headroom -91 MB. Need 605 MB, short 696 MB (verdict `memory`).
Earlier the same night: headroom -1580 (02:08), -953 (01:28), -2570 (01:26:11, 3129 MB available, swapping).
A what-if run of the TypeScript decision on the live roster admits the 605 MB request from headroom about 610 MB.

## How the native waiter behaves
- One sample and decision about every second (`wait.pollMilliseconds` 1000). No backoff, no streak, no stable window: one good sample admits.
- It needs the ledger writer lock to decide (`selection/🦀️.rs`, `LedgerTransaction::try_acquire`). If the lock is held, the sample is dropped and it retries a second later. The lock was held in 6 % of 3129 reads over 20 s, mostly by the TypeScript waiter pid 20070 and pid 72499.
- Same spare formula as the status header. `status` has no swap baseline, so it cannot see the swap-out rate gate.
- The 1536 MB interactive-service request arrived after ours and ours is marked top. The live decision shows nothing admitted ahead of us.

## Status showing 765/750 MB spare at 01:26:20 and 01:26:26
Not reproducible. The waiter's log holds no numbers between 176 s (01:26:11) and 236 s: the notice cadence (`notice.rs`, `Cadence::tick`) prints one short line a minute while reason and blockers are unchanged. So the repeated "Waiting for capacity ledger." lines do not mean that the ledger is the only refusal: the capacity verdicts in between are silent. What the waiter measured at those two instants is unknown.

## Fixed: top-marked waiter taken for a vanished one
The queue row on disk says `priority: batch`; `top-marks.json` names the request, so every locked roster read returns it as `top`. The gate compared rows for equality, concluded on every poll that its row was gone, re-enqueued, and pushed an unmarked twin of itself into the roster it evaluated.
- `🎫️gate/🚪️selection/🦀️.rs`: `same_waiter` accepts the row under the top projection, never for `lent`.
- Cases `🧪️tests/marked-waiter.json` (already in the tree, referenced by nothing; one `lent` case added). An earlier fix for exactly this appears to have been lost in a replica merge.
- TypeScript oracle `🧪️tests/marked-waiter.test.ts`: 8 pass. The Rust test in `🧪️tests/🦀️.rs` was NOT compiled or run (no Cargo allowed).
- In the TypeScript decision the twin does not change our verdict (same threshold with and without it). It takes effect with the next installed repo binary; the running waiter is unaffected.

## Open, not fixed
1. A degraded request loses its place and age. `⌨️command/🏃️run/🦀️.rs` rebuilds the pending waiter after `Error::Unreachable`, so `arrived_at` becomes now (log: `waiting 0s` after each `runs with ... MB instead of`). The TypeScript gate keeps `arrivedAtMs`. It happened twice here (1664 -> 947 -> 606 MB), last at 01:23:17; not since. Fix: carry the first arrival into the next `Pending`, which changes `Ports` or `Error::Unreachable` and needs a compile.
2. Resident interactive services reserve exactly 1024 MB, which counts as light-lane use (`lane_grant`: reservation <= `maximumRequestMegabytes` 1024). Eleven of them fill the 1024 MB lane for good, so the 605 MB request never gets the lane. This follows the written rule; whether residents should count is a policy decision.
3. Blocker g1-m22-124 (status says admit, commit answers "ledger") is not explained by this work.

## What the waiting build needs
About 700 MB more headroom in one sample: more available memory, or fewer unrealised reservations (11 resident services of 1024 MB using about 300 MB each), or less compressed memory. Outside our ledger the largest users are the fleet worker service (about 4.6 GB) and Claude (about 2.8 GB); closing any of these is the user's decision. Do not restart the waiter: it would lose its age.

## 02:14 to 02:22: what let the build start
- Ending this session's own idle `semio` MCP server (pid 89546: 1,024 MB reserved, 579 MB used) raised the spare memory from about -90 MB to 700 to 1,350 MB in most samples.
- The `top` mark was cleared at 02:17. The build was admitted at 02:22, after 5 more minutes in which the shared decision often said `admit, fits, 605`.
- So one good sample did NOT admit it, against the finding above. While the decision said `admit`, the waiter reported "capacity ledger". Ruled out: attached process trees (no grant has any), a rewritten queue row (same inode). Not found: which step refused. The installed binary (22 Dec, 06:16) may also differ from the source read here.

## 05:29: a second, invisible limit (lane budget)
- After the memory decision says `admit`, `pick` asks `lane` (`🎫️gate/🚪️selection/policy.rs`, `🛤️lanes`): budget (total 16,384 - floor 3,276 = 13,108 MB) minus ALL reservations, also of idle services. `repo capacity status` does not show it.
- Measured: 9 MCP servers x 1,024 + fleet status app 1,024 + graph service 1,536 = 11,776 MB reserved, 1,332 MB left; our build asks 1,342 MB. 10 MB short, so it could never start, whatever memory was free.
- The graph service was started by our own `assets:build` (its log says so), was idle and was stopped with `repo service host stop`. Room is now 2,868 MB.
- For the repo tool: charge resident services what they use after a while (`idle_report` exists), show the lane verdict in `status`, and print it as the waiting reason.

## 06:31: suspicion, not proven: observing the queue disturbs it
- Every window in which the decision said `admit` and the build did not start was one that was being polled with `repo capacity status` every 1 to 5 seconds. plugin5 (03:30) and round6 (02:22:20, last poll 02:21:59) started while nothing was polled.
- The waiter takes the ledger lock with one non-blocking attempt per turn (`LedgerTransaction::try_acquire`) and reports `Wait::Ledger` when it is busy.
- Rule from now on: read only the build log, do not call `repo capacity status` while a build of ours waits.
