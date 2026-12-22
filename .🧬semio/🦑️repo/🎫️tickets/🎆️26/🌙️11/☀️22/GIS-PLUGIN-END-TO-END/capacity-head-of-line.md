# Capacity admission: a far head of the line starves smaller requests (blocker g1-m07-558)

## Root cause

The admission evaluator (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs`, mirrored in `📏️decision/🟦️.ts`) closes the line behind a head that does not fit. Two bounds existed:

- a head whose need exceeds what the host could give out even after every grant of ours ended (`drain`) is "unreachable" and stops holding the line after `wait.agingMilliseconds` (300 s); the TS gate also persists `unreachableSinceMs` so it yields after 60 s, the Rust gate does not (waiter rows are immutable there);
- a head that is far from starting (room below 75 % of its need) stops reserving strictly after `farHeadMilliseconds` (300 s), but only lets a request run ahead if it fits beside the head after everything running has ended (`drain - head - grants admitted since`).

The live case is the second one: head = `repo cargo` at ~6071 MB, `drain` just above it, so `drain - head` is a few hundred MB. No later request (2048 MB stage, 768 MB test-file) fits "beside" it, while the grants that make up `drain` (long-lived services) never end. The head idled the host for 1255 s and everyone behind it was told "an earlier request has priority". The "wait limit of 120 s" (`wait.deadlineInteractiveMilliseconds` / `deadlineBatchMilliseconds`) only drove the notice text ("past the wait limit"), it never changed a decision.

The reservation is not unsatisfiable by the host total (total minus floor is about 13 GB); it is only satisfiable if long-lived grants end, which they do not. Downsizing at admission already exists (`reshaped`, the "runs with N MB instead of M MB" message, refusal after `unreachableMilliseconds`) and applies only when the least need exceeds `reachableMegabytes`, which is not the case here.

## Change

A head that is past its wait limit and far from starting no longer shuts the line: a request that fits the room now runs ahead of it, bounded so the head is not starved: at most `wait.maximumBypasses` (6) non-quiet grants admitted since the head arrived plus the admissions of the same evaluation. A near head keeps the next free room as before; a head below its wait limit is served strictly as before; `top` priority heads are unchanged.

Files:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs`: extra conjunct in the `queue-order` refusal of the line (Rust, not compiled or run here: cargo was off limits).
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`: same conjunct via `hostWaitDeadlineMillisecondsV1`.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪑️head-yield/🐍️.py`: the independent Python oracle models the rule.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪑️head-yield/🧫️fixtures/🔣️.json`: three new cases (live stall, bound of 6 of eight requests, 299 s still strict); the 7900 MB far-head case now expects requests to run ahead.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪑️head-yield/🟦️.ts`: new test asserting the cases against the oracle and the bound.

## Tests

`repo test-file` of `🪑️head-yield/🟦️.ts`: 5 pass (oracle equality for all 11 cases plus the new bound test). `🚧️head-of-line/🟦️.ts`: 11 pass. `🚧️unreachable-head/🟦️.ts` timed out in the managed python tool check under host load, not run to completion. Rust tests that share the head-yield or head-of-line vectors were not run (no cargo); they must be run next, the Rust conjunct is a line-for-line mirror and should be compiled first.

## Not done, next steps

1. Rust gate parity for `unreachableSinceMs`: `Pending` does not persist it, so `yields` never fires natively; a stateless fallback (unreachable head waited at least `unreachableYieldMilliseconds`) would do without mutating rows.
2. Coordinator evidence: services (`unadmitted-run` 1024 MB reserved, 73 MB observed for 32000 s; `graph-service` 1536 MB vs 294 MB) keep charging "reserved but not yet resident" (about 2.8 to 3.9 GB). The charge code (`📏️decision/💳️charge/🦀️.rs`) already decays retained grants (`settled`, `serving_in`, `idle`), so a grant bypasses it; `repo capacity status --charges` answered `native-unavailable`, so the per-grant charge could not be read. Next: read the live ledger rows of those two grants (`footprintUnknown`, `mandatoryMegabytes`, `retainReservation`, `rebuildScopeMode` suspect), add the failing row as a charge fixture, then fix the matching branch of `charged`/`unrealized` (`unrealized` uses `reservation()`, which for ramping or retained grants is the full `kept`/`charged` value).
3. Ahead-of-head admissions are only counted per evaluation plus ledger; a stricter alternation (head regains strict priority after N completions) is possible if starvation shows up.
