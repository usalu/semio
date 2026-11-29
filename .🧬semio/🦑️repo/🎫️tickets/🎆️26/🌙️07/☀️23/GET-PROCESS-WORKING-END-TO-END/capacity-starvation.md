# Capacity governor: starvation of larger requests behind interactive streams

## Root cause

`evaluateHostCapacityV1` (`host-capacity/📏️decision/🟦️.ts`) already has head-of-line, strict barrier (`blocked`/`reserved`) and a bounded soft backfill window. Three clauses of `wait.interactiveAhead` (shipped `true`) nevertheless exempted every genuinely interactive request from all of it, for ever:

1. head rule: `head.request.priority==="batch"||promoted.has(head)` exempted interactive newcomers even from a head that had already aged into the interactive class;
2. `ahead`: an interactive request passed a barrier whenever `!barrier.interactive`, and an aged (promoted) head never counts as interactive;
3. so aging a batch request (300 s) never helped against a stream of interactive requests (headless browser runs); a stream that saturates the room starves a 3072 MB or 7000 MB head for hours. Reproduced with the shipped policy (7000 MB batch head, 2600 MB interactive stream every 10 s, 300 s runs): head never admitted, 36 stream requests admitted ahead of it.

Second factor: every waiting `repo` client evaluates the gate in its own process, so clients started before the earlier fix (`capacity-gate-starvation.md`, 00:51) still run old code.

## Design (EASY backfill, bounded interactive advantage)

- Interactive before batch is kept while the head is young: an interactive request passes a batch head for at most `wait.agingMilliseconds` (300 s).
- From then on the head is promoted and heads the line: a barrier created by an aged request carries `aged`, which disables `ahead`; the head rule no longer exempts interactive newcomers, so a later request is admitted only if it fits beside the memory the head needs (`cost + headNeed <= free`) or inside the barrier's `extra` during the soft window (`hostBackfillBoundMillisecondsV1`). Backfilling therefore never delays the head. Wait of the head is bounded by aging + the end of the grants that ran when it aged.
- Rejected alternative: strict "nothing after head once waited N" for all - lower throughput (kills the existing, tested backfill window).

## Changed files

- `🌡️host-capacity/📏️decision/🟦️.ts`: `barrier.aged`, head-rule exemption only for an unaged batch head, docstring of `evaluateHostCapacityV1`.
- `🌡️host-capacity/🧬️schema/🔣️.json`: `interactiveAhead` description.
- `🦑️repo/.../🏗️build/⚙️operations/🔣️catalog.json` and `🧪️tests/🧫️fixtures/📖️help/🔣️.json`: help text en+de for the queue order. Wait line `queue-order` unchanged (still accurate: smaller requests that fit beside the head run first).
- New test `🌡️host-capacity/🧪️tests/🚦️starvation/🌊️interactive-stream/` (`🟦️.ts`, `🐍️.py` independent oracle, `🧫️fixtures/🔣️.json`): aged batch head admitted at the oracle's second under a saturating interactive stream; without aging it starves; interactive passes a young head and is held (`queue-order`) behind an aged one.
- `🧪️tests/🚑️priority/🟦️.ts`: the head of the contract waits 120 s (young) instead of 3600 s, since "interactive passes a head for ever" is the defect.

## Test evidence

`repo test-file`: interactive-stream 2/2, starvation 7/7, backfill 5/5, priority 10/10, idle-reservation 7/7, gate 34/34, lend 7/7, overcommit 4/4, shipped-policy 1/1. Full host-capacity sweep (`capacity-starvation-run.sh`, 53 test files besides the gate): 52 pass, 1 fail: `🪤️foreign-row` "a change of the grant definition raises the format identity". Not caused by this change: it fingerprints the Grant/Handover/Phase/GrantFormat schema definitions, which another agent is editing concurrently (new `waitingBudget` field and message texts in the same schema file); my only schema edit is the `interactiveAhead` description.

## Deployment

The gate runs in each `repo` client process plus the resident warden; the change takes effect only for processes started after it. Waiting clients started earlier keep admitting by the old rule until they finish or are restarted; resident services (`repo` host/warden) need a restart (not done here).
