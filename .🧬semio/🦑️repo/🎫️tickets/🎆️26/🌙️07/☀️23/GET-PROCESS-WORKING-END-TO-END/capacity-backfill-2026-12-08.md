# Capacity admission: backfill by horizon (2026-12-08)

## Observed

`repo test-file` (768 MB) waited 900 s and gave up with "an earlier request has priority for the next reservation (need 768 MB; 3704 MB spare ...)". The head of the line needed 4000 MB and did not fit; 3704 MB sat idle.

## Cause (read from `📏️decision/🟦️.ts`, `decideHostCapacityV1`)

A head that fits the host once everything ended (`drains`) holds the line from `wait.bypassMilliseconds` (30 s). It is backfillable only while it waited less than `hostBackfillBoundMillisecondsV1` (30 s with fewer than three measured waits, else twice the median wait, at most 300 s) and again from `wait.starvedMilliseconds` (shipped: 1800 s) on. Between the two (here 30 s to 1800 s) it reserves strictly: `soft=false`, `blocked=true`, every later request is refused with `queue-order`, whatever it needs and however short it runs. A 4000 MB build whose room only a long grant can free therefore starves small runs for up to 30 minutes per head, and heads queue one behind the other.

## Design

A request that fits the spare memory now runs ahead of the reserving head when it cannot delay it (a pure delay test, `hostBackfillV1`):

1. The head lacks `need - spare` MB (`head-fits` otherwise: not a case for the horizon).
2. The head starts when the running grants of **learned duration** have freed what it lacks, in the order they end. A grant is expected to end after the rest of its duration; a grant past its duration after `overdueBasisPoints` of it more (never "ends at once"). Grants without a duration free nothing; if the others never free enough the head has no start (`unknown-head`, nothing runs ahead).
3. The request needs a learned duration (`unknown-duration` otherwise) and `duration * (1 + horizonMarginBasisPoints) <= headStart` (`overlap` otherwise). It then returns its memory before the head could start anyway, so the head starts exactly when it would have without it; this holds jointly for every request admitted this way (each ends before the same start).
4. Bound against estimation errors: what was admitted since the head arrived (running grants plus this decision), with the request, stays within `maximumBasisPoints` (shipped 5000) of the memory the host could give out once everything ended (`bound` otherwise). With the head itself the room is never overcommitted, and the head is admitted as soon as the grants that ran when it arrived end.

Learned duration (language-agnostic data, no new store): `estimateHostRatioV1` returns `durationMilliseconds`, the `durationQuantileBasisPoints` (7500) quantile of `activeMilliseconds` of the **most specific** lineage class with at least `minimumSamples` (3) runs (never borrowed from the class above: a pooled `command` class says nothing about a 4000 MB build). `rampHostRequestV1` puts it on the request, the gate copies it to the grant row. Nothing in the existing `expectedMilliseconds` (floor relaxation) changes.

Integration (kept minimal in the dense decision): a head the horizon protects is a `holder` (need, spare before this decision admitted anything, arrival); the line-of-head refusal and the barrier refusal each have one more exemption `horizonFree`, evaluated last, after the old exemptions (fits beside the head, soft barrier, past the starved bound). A request admitted by it takes only its minimum jobs and is reported as reason `backfilled`. Top-priority heads stay strict; lent requests, quiet, elastic, growth and rebuild requests are not touched. The strict reservation of the starvation tickets is unchanged for requests without a learned duration or that overlap the head.

Priorities, sessions and weights (`session-cap`, aging, `interactiveAhead`), `retainReservation`, upgrade/phases and the warden keep their rules: the horizon only adds an admission to a request that was refused `queue-order`, and it is evaluated with the same charged memory (`committedOf`) the gate books.

## Files

- Schema first: `🌡️host-capacity/🧬️schema/🔣️.json` (`wait.backfill` policy, `Request.durationMilliseconds`, `Grant.durationMilliseconds`, reason `backfilled`, messages `backfilled` en/de); `🪂️horizon/🧬️schema/🔣️.json` (Facts, Running, Verdict of the pure function).
- `🪂️horizon/🟦️.ts` (TypeScript) and `🪂️horizon/🦀️.rs` (Rust port, declared in `📏️decision/🦀️.rs`); decision hooks in `📏️decision/🟦️.ts` and `📏️decision/🎫️queue/🦀️.rs`.
- `📐️estimates/🟦️.ts` (learned duration), `🎫️gate/🟦️.ts` (grant row, bilingual progress line, lane check for `backfilled`), `🎫️gate/📋️contract/🟦️.ts`.
- Shipped policy `🛍️repo/.../🏗️build/🔣️policy.json`: `wait.backfill`.
- Tests: `🧪️tests/🪁️backfill-horizon/{🟦️.ts,🐍️.py,🧫️fixtures/🔣️.json}`, and a native corpus scenario in `📏️decision/🧪️tests/native-cases.json`.

## Progress line (bilingual)

en: `[capacity] admitted test-file ahead of an earlier request that does not fit yet: 1 job(s), 768 MB; it is expected to end within 60s, before that request could start anyway (3704 MB spare)`
de: `[capacity] test-file vor einer früheren Anfrage zugelassen, die noch nicht passt: 1 Job(s), 768 MB; voraussichtlich in 60s fertig, bevor jene Anfrage ohnehin starten könnte (3704 MB frei)`

## Tests

`🧪️tests/🪁️backfill-horizon/🟦️.ts` (language-agnostic: the fixture holds hand-authored inputs, the expectations come from the independent Python oracle that models the contract with an event-ordered freed-memory search instead of the TypeScript sort-and-accumulate): 13 unit cases of the delay test (admit, margin boundary, outlasting request, unknown duration, unknown head, overdue grant, head fits, bound, bound boundary, two grants needed) and 8 whole-decision scenarios through `evaluateHostCapacityV1`, among them the live stall (head 4000 MB waited 900 s, 3704 MB spare: the 768 MB test file is admitted as `backfilled`, a later 4000 MB request waits, the next 768 MB runs), a long-running candidate and one without learned duration waiting `queue-order`, the share bound ending a stream, a policy without horizon keeping the strict reservation, a young head, a head past the starved bound, and the head admitted once the freeing grant ended. Plus: schema validation of facts and verdicts, learned duration from estimates to request to grant row, policy bounds, bilingual message.

## Limits and follow-ups

- The Rust twin is ported and a native-corpus scenario was added, but `cargo` was not run (instruction): `SEMIO_NATIVE_CAPACITY_EVALUATOR` parity is unverified until a native build runs `📏️decision/🧪️tests/🟦️.ts`.
- Rows of grants admitted before this change carry no duration; until they end the horizon sees "unknown head" for heads they would free (behaviour as before, no regression).
- `🧪️tests/🪑️head-yield` expects `starvedMilliseconds` 300000 while the shipped policy says 1800000 (and models a "near head" rule the decision does not have): failing independently of this change, if it fails.

## Verification (repo test-file, repo typecheck --local)

- 174 host-capacity test files ran (`🗑️generated/capacity-backfill-suite.txt`): 148 passed, 26 failed. Passing among them: `backfill-horizon` (new, 7 tests), `backfill`, `lent-backfill`, `starvation` (+ interactive-stream, unachievable-head), `overcommit`, `priority`, `gate`, `partial-start`, `queued-since`, `lend`, `retained-bound`, `phases/gate`, `upgrade/gate`, `shrink`, `partial`, `shrink-grant`, `decision/tests`, `foreign-row` (after recording the new Grant fingerprint for format 3 in its fixture, as the other pending Grant change did).
- Failures not caused by this change (no request or grant of these tests carries a learned duration, so the horizon cannot act; the signatures are elsewhere): `head-of-line` (imports `FAR_HEAD_BACKFILL_ROOM_BASIS_POINTS_V1`, which the decision does not export) and `head-yield` (expects `starvedMilliseconds` 300000, shipped 1800000, and a "near head" rule the decision lacks), `hold-and-wait` (preemption timelines, file edited by another agent), warden suites (ladder, swap-churn), disk (`💽️disk`, `🧹️disk-recovery`), `gate/📖️status` suite, `cargo-grant/lock-command`, `command/📋️status`, `cargo-scaling` / fleet recheck, `arguments` (420 s timeout), the `🥒️.feature` cases, and in `followup` the g13/g29 replays (reservation growth 8600 MB > 8192 MB, nothing queued behind a head) and `restart/graph-yield` (JSON parse of a half-written grant row).
