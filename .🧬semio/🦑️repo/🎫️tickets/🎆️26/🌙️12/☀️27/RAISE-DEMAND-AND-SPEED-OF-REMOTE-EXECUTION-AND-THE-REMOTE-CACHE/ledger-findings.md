# 📒️ Who holds the memory of the workers, 27 December 2026

Read-only from what the machines publish (`grants.json`, `memory.json` of the group store), 08:59 to 09:14, 15 workers, 401 readings; tools `ledger-sample.py`, `ledger-split.py`. A machine publishes only its eight largest bookings; the hub is missing. Sums are means per machine added up.

| Part | GB |
|---|---|
| Room above the policy floor | 43.2 |
| Listed bookings, unused | 24.8 |
| – younger than 2 min | 11.7 |
| – older, never measured | 4.4 |
| – older, measured | 8.7 |
| Bookings outside the eight largest, use unknown | 15.0 |

- Room below 1536 MB: 8 % of the readings without unused bookings, 62 % with the listed ones, 79 % if the unlisted are unused too (upper bound).
- No listed booking has a dead owner.
- Never measured and open through all readings: a `cargo` booking on g1-m10 (46 min at the end) and one on g1-m20 (74 min), 1024 MB each. Cause of the amount: `memory.unobserved` in `🏗️build/🔣️policy.json` charges at least 1024 MB after 5 min, without an end. Why they are never measured is open.
- Peaks: 1206 test files measured on the hub, median 807 MB, p90 1179 MB; a measured file asks for its peak plus 15 %, an unmeasured one for 1536 MB. Which of the refused jobs were unmeasured is not in the logs. 08:00 to 10:00 UTC+1 so far: 269 memory refusals for 170 operations, two of them refused 24 times each.

## What a correction would bring (share of readings in which a job finds room, unlisted bookings counted as used)

| Bookkeeping | job of 1536 MB | job of 928 MB (median peak plus 15 %) |
|---|---|---|
| as today | 38 % | 57 % |
| bookings never measured for 5 min not charged | 47 % | 67 % |
| also services older than 15 min charged at what they hold | 56 % | 76 % |
| no unused booking charged (not a proposal, the ceiling) | 92 % | 98 % |

## Why some bookings are never measured

Not double counting: the measuring is missing, in the native binary.

- `🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs:123` hands the holder of a native run to the ledger with `FootprintSample::Unmeasured`, always. `📜️receipt/🦀️.rs:399` then leaves `observedMegabytes` as it was at admission: `null`. Only the path in `🚪️selection/learning.rs:182` measures the tree.
- Live example on the hub, 09:26: `repo cargo … check` of compile-health, booked 1472 MB, 18 min old, record refreshed 13 s before, `observedMegabytes` null, no `footprintUnknown`. Its tree held about 660 MB (resident, may count shared pages twice).
- Effect: what the tree holds is already missing from the available memory, and the ledger charges 1024 MB on top. A measured run would be charged only its margin: at least 256 MB or 25 % (`retainedKeep…`), here about 250 MB instead of 1024.
- So the row "never measured not charged" (47 %) above is the ceiling of this repair, not its result.

Repair: let the native run measure its tree as `learning.rs` does, with the same deadline. The charge of 1024 MB for what really cannot be measured stays. It needs a new native binary, so only on the main session's word.

Not checked: whether the unmeasured `command` bookings (g1-m07, g1-m10, g1-m20) come from the same path, and why `learning.rs` is not used for `cargo`.

## The older, measured bookings (8.7 GB)

No fault found. They are growth margins the policy grants on purpose:

| Holder | Unused | On 15 workers at a time |
|---|---|---|
| resident services (54, with the graph services 62) | 5.3 GB | about 86 MB each, most often exactly 128 MB |
| `command` | 1.2 GB | 9, three quarters of them hold at least what is booked |
| graph plans | 0.8 GB | 1 to 2 |
| fleet jobs | 0.8 GB | 1 to 2, margin 256 MB |
| runs and others | 0.7 GB | |

Cutting the margins would weaken the guard. The lever is the number of services: 62 of them hold about 20 GB, a large part `mcp stdio os` servers of agent sessions.
