# Conservative backfilling in the capacity broker and memory-aware slice pool

Goal: a small command must not wait minutes behind large ones (observed: a 512 MB `run` waited 230 s behind 4096 MB `edit-health`/`typecheck` requests, then 86 s for the single graph slice worker). See "Overhead anatomy of one small task" in `performance-campaign-2026-12-06.md`.

## Why it waited

- The strict reservation of a head of the line (from `bypassMilliseconds` 30 s) let nothing run ahead until `farHeadMilliseconds` (300 s) or `starvedMilliseconds`. A 512 MB request with 2626 MB of room could not run beside a 4096 MB head, although the head could not start before a running grant ended anyway.
- The slice pool admitted by count: `sliceConcurrencyV1` divides the memory by the largest learned peak of any scope, so a one-project read counted like a whole-closure read and a 16 GB host ran one.

## Decision rules (schema first)

EASY backfill, enabled by the authored `wait.backfillMarginBasisPoints` (policy 5000; absent: old behaviour).

1. Shadow of the head: every running grant that carries `expectedMilliseconds` (new optional `Grant` field, copied from the request at admission) is expected to release `min(committed, resident + unrealized)` at `max(resumedAtMs, admittedAtMs) + expected * (1 + margin)`. Grants without an estimate or past their end never count as releasing. The shadow is the first end after which room-now plus releases fits the head; `extra` is what is left beside the head there. No shadow (head fits now, or estimates never make it fit): strict reservation as before.
2. A later request that fits the room now runs ahead when (time) its own stretched end is no later than the shadow and the head waited less than `agingMilliseconds`, or (room) its need fits `extra`. Room-path requests are capped to `extra` when choosing jobs.
3. A head of priority `top` (starvation ticket) is never passed. Order and priority classes are untouched: only requests behind the head in the ordered queue are considered. Admissions in the same round consume room and, with an estimate, release it at their stretched end.
4. Starvation freedom: the room path never delays the head. The time path stops at head age 300 s, so a wrong estimate delays a head by at most the aging bound plus the end of the grants that ran when it aged (the previous guarantee).
5. Estimates: `HostEstimateV1.expectedMilliseconds` (decayed quantile of learned `activeMilliseconds` plus margin, only with `minimumSamples` of evidence) is stamped on scaled requests by `rampHostRequestV1`; graph plans already carried it.

Slice pool: `sliceAdmitsV1` admits a read when nothing runs, or when the count is below `sliceWorkerCapV1` (min of memory/4096 and cores/2, 2..8; unknown host 1) and `running holds + own need <= min(host, available + held) - floor`. The own need is the learned peak of the read's scope, not the global largest. The pool option `admits` replaces the count; without it the old count holds. Loads with the same share key already share one worker.

## Changed files

- Schema: `🌡️host-capacity/🧬️schema/🔣️.json` (`wait.backfillMarginBasisPoints`, `Grant.expectedMilliseconds`), `🛍️products/🦑️repo/.../🏗️build/🔣️policy.json` (margin 5000).
- TS decision: `🌡️host-capacity/📏️decision/🟦️.ts` (shadow, verdict, barrier head, jobs cap); Rust twin `📏️decision/🎫️queue/🦀️.rs`; grant stamping `🎫️gate/🟦️.ts` and `🎫️gate/🚪️selection/🦀️.rs`; estimates `📐️estimates/🟦️.ts`.
- Slice pool: `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` (+ `.d.mts`), `🧱️limit/🟨️.mjs` (+ `.d.mts`), wiring in `⌨️command/🌐️host/🟦️.ts`.
- Tests: `🌡️host-capacity/🧪️tests/🪂️easy-backfill/` (JSON vectors, Python oracle, test), `🏡️resident/🧪️tests/🧮️slice-admission/` (same).
- Simulation: `capacity-backfill-simulation.ts` (this folder).

## Measurement (simulation, real `evaluateHostCapacityV1`, 1 s steps)

Host 16 GB, 2626 MB room, running grants of 4096 MB ending at 90 s and 180 s, two queued 4096 MB heads, 17 requests of 512 MB (6 s) every 10 s. Output: `🗑️generated/capacity-backfill-simulation.json`.

| Estimates | Policy | Head starts (s) | Wait of the small requests: mean / median / max (s) |
| --- | --- | --- | --- |
| exact | before | 90, 180 | 80 / 83 / 151 |
| exact | after | 90, 180 | 0 / 0 / 0 |
| 20 % too low | after | 90, 180 | 13 / 0 / 60 |
| 50 % too low | after | 90, 180 | 13 / 0 / 60 |

Head start times are identical before and after in every variant. Slice pool: with a 6000 MB read running, a 300 MB read starts at once (pool test), where the count keeps it queued behind it.

## Tests

- `easy-backfill` (bun, via the managed bun): 4 pass, 1 skipped (native evaluator, needs `SEMIO_NATIVE_CAPACITY_EVALUATOR`); decisions, jobs, shadow and verdict equal the Python oracle; the head is admitted at its shadow after everything ran ahead; without the margin nothing runs ahead.
- `slice-admission`: 5 pass (oracle vectors, cap, equality with the count for equal reads, pool admits small beside large and queues what does not fit).
- Regression: backfill, head-yield, head-of-line, starvation, priority, overcommit, decision native/SQL, estimates, graph-paid, slice-concurrency, slice-priority, grant-floor, cancel, slot-leak, capacity pool: pass.
- `slice-share` (4 failures earlier) was not caused by the admission change: the pool spawned the worker with `cwd` = the request root, which the test never created (`posix_spawn ENOENT`, reproduced in a scratch probe where creating the directory made the same pool run succeed; admission had started the load). The test setup now creates the root. All 18 related files: 134 pass, 0 fail.
- Rust: the queue (`📏️decision/🎫️queue/🦀️.rs`) now emits `trace` on every admit like the TypeScript twin: `rule` (`essential` for an override, `grow`, `lent`/`lent-backfill`, `backfill` while a barrier is passed, `rebuild`, else `room`), `spareMegabytes` (floor of the smaller of the observed and budget room after the admission) and `ahead` (queue index); the `Decision.trace` schema already existed. The native `host-capacity-evaluator` was rebuilt; with `SEMIO_NATIVE_CAPACITY_EVALUATOR` set the decision corpus parity test and the `easy-backfill` native test both pass (8 pass, 0 fail). The cargo log ends with an unrelated `refuseCachingV1` duplicate-declaration error from another agent's script after `Finished`.
- `repo test-file` took 4:48 for one file; iteration used the managed bun directly (the repo seal needs `SEMIO_REPO_SEAL=promote` to see live edits).

## Open

- Real commands only carry estimates for classes with enough learned runs; grants of other classes keep the strict reservation (safe).
- Sharing one resident worker between different slice keys was not changed.
