# Queue order and not-yet-resident charge: measurement (lane MEM)

Script: `T/mem-drafts/liv-queue-order-measure.ts` (`bun` on it; shipped build policy, pure `evaluateHostCapacityV1`, 16 GB host, 3 grants of 4096 MB, head 8192 MB, candidate 1024 MB).

## What already exists in the live decision (not new)
1. EASY backfill with a head reservation guarantee: `wait.backfill` (horizon rule `🪂️horizon`: the head's predicted start from the learned remaining time of running grants; a candidate passes only if its learned duration with margin ends before that start and the admitted-ahead memory stays within `maximumBasisPoints` of the drained room). Vectors and a Python oracle: `🧪️tests/🪁️backfill-horizon` (its fixture is a 4000 MB build heading the line with 768 MB test files behind it, the same stall).
2. Predicted ramp charge: `memory.rampMilliseconds` 60 s with `rampLookaheadMilliseconds` 30 s (a ramping grant is charged the memory it is predicted to hold in 30 s, then its measured resident memory; a settled grant is charged what it holds).

## Measured (decision verdicts)
| case | head waited | result |
| --- | --- | --- |
| candidate fits, head young (under `bypassMilliseconds` 30 s) | 20 s | admit (fits), with or without learned durations |
| head waited 200 s, grants and candidate have learned durations (600 s / 6 s) | 200 s | admit, reason backfilled |
| head waited 200 s, candidate has no learned duration | 200 s | wait, queue-order |
| head waited 200 s, running grants have no learned duration | 200 s | wait, queue-order |
| candidate 3000 MB beside a head that then has 32 MB extra | 200 s | wait (correct: it would delay the head) |
| three ramping grants (10 s old, 0..500 MB resident) on 12000 MB available | any | spare -3276 MB: nothing passes (the lookahead charge is 8193 of 12288 MB) |

## Finding
LIV's 291 s one-file typecheck is the row "no learned duration": once the head has waited `bypassMilliseconds`, a candidate whose operation class has no measured duration, or behind running grants that carry none, never passes (`unknown-duration`, `unknown-head`). Both rules named by the coordinator exist; the missing piece is the cold-start case (new class, fresh host, sealed run), which is exactly where a first one-file typecheck lands. The ramp charge is a bounded 30 s lookahead already; the 291 s was not a not-yet-resident charge past the 60 s window (settled grants are charged what they hold).

## Proposed change (draft, not applied; the decision, horizon, schema and Rust files are closure files under the freeze)
Schema-first: add optional `assumedDurationMilliseconds` to the horizon `Policy` (and `unknownHeadMilliseconds` for a running grant without a learned duration, taken as age + that value). `hostBackfillV1`: a candidate without a learned duration uses the assumed one, a grant without one ends after the assumed remainder; every other rule (bound, overlap, head-fits) is unchanged, so the head keeps its reservation up to the assumed durations and the `bound` share caps the memory that can pass. Files: `🪂️horizon/🧬️schema/🔣️.json`, `🪂️horizon/🟦️.ts`, `🪂️horizon/🦀️.rs`, `🧪️tests/🪁️backfill-horizon/{🐍️.py,🟦️.ts,🦀️.rs,🧫️fixtures/🔣️.json}`, shipped policy `🔣️policy.json` (+ one vector for the cold-start row above), applied after LANDED with a decision-crate cargo run. Not written yet: waiting for the coordinator to confirm that an assumed duration (a bounded delay of the head instead of an exact guarantee) is wanted for the cold start.
