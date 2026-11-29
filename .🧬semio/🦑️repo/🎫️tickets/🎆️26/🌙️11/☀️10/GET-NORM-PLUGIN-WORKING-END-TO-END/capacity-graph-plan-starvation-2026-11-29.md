# Graph-plan capacity starvation (g1-m08, 2026-11-29)

## Findings
- The 7,536 MB graph-plan booking is measured, not a constant: slice-pool books p95 of the last 16 slice peaks x 1.15 (`learnedHostSlicePeakV1`). Two of the 16 samples were loads cut off at the 6,553 MB ceiling (recorded as the ceiling), which pinned p95 at 6,553 (x 1.15 = 7,536). Complete generations peaked 1.1 to 5.5 GB.
- The charge stayed at the full reservation because the elastic margin used 3 sigma of the grant's whole history (1,183 MB, the ramp from nothing to the peak) = 3,549 MB, so peak 4,939 + 3,549 exceeded the reservation. Unrealized memory was 7,536 - 3,560 = 3,976 MB; with 6,060 MB available and the 2,048 MB floor the headroom was 36 MB (foreign 3,000 MB) or -2,950 MB (warden foreign 9,682 MB, budget binding).
- Duplicate session row: not the same session. Same agent id in two worktree keys (`a3fba9d52db0` = /Users/ueli/Documents/semio, `df77b3d87cd9` = the nested workspace `✏️s`, which carries its own `.🧬semio` marker; nearest-marker lookup forked the session). The `budget` percentage is display only (admission uses the session address for the session cap and fair-share order), so the 0 % row did not itself block admission; but it was computed per worktree store from `live` state only, so a session with 10 waiters whose `.seen` was older than 10 minutes, and the default session holding the graph plan, showed 0 %.

## Changes
- Booking: slice samples at the ceiling are left out of the p95 while at least `minimumSamples` complete ones remain (live history: p95 5,329 -> booking 6,128 instead of 7,536).
- Charge: `elastic.planPeakKeepBasisPoints` (8000): a graph plan is charged max(observed, 80 % of peak) + max(256, 15 % slack), no deviation term.
- Sessions: worktree = outermost ancestor with both `.🧬semio` and `.git`, else nearest `.git`, else nearest marker. Capacity budget is divided between agents (live sessions of every worktree plus every session holding or awaiting capacity; max weight per agent), each agent's share split between its rows by weight.

## Admission numbers (replay of the live gate, `capacity-starvation-replay.ts`)
| | unrealized | headroom foreign 3,000 | headroom foreign 9,682 | 2,600 MB command |
|---|---|---|---|---|
| before | 3,976 MB | 36 MB | -2,950 MB | wait |
| after | 930 MB | 3,082 MB | 96 MB | admit at foreign 3,000, wait at 9,682 |

With warden foreign 9,682 MB the budget (14,336 - 9,682 = 4,654 MB) cannot carry a 3.5 GB plan plus a 2.6 GB command whatever the charge; that is the foreign-memory estimate (summed RSS), not changed here.
Live sessions after the change: one agent rows 16.7 % / 16.7 % (split of its share), default 33.3 %.

## Not done
- The service was not restarted: its graph worker was mid-generation at 6.8 GB with 13 builds queued; the new booking applies on its next start (`repo service host stop` then `start`).
- Unrelated failures seen: `tomllib` missing in the local python (cargo-grant oracles), grant-format fingerprint (concurrent edit), farm/capacity-run/history cancel tests.
