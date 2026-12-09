# Credited Test Budget

## Problem
Isolated native-build tests (`retry`, `closure`) failed with "Original native build deadline exhausted" at about 110 s (216 s under load) although cargo made steady progress.

## Measurement
A temporary diagnostic in the stub printed, on failure, the body's elapsed time and the admission wait credited by the child's ledger (`admissionWaitedMillisecondsV1`):
`elapsedMs=105468 waitedMs=104886`. 104.9 of 105.5 s was credited admission wait; compile work was about 0.6 s.

## Cause
The in-process deadline is credited by the process wait ledger, but two other clocks were fixed wall clocks that cannot see the credit: bun's `--timeout` (the stretched `bodyMilliseconds`) and the parent's deadline on the child process (credited only by the parent's own ledger).

## Design
- `withCreditedBodyBudgetV1(budget, body, tick)` in `🧪️testing/📥️invocation/🪟️isolation/🟦️.ts` runs the body under a budget that stands still while `beginAdmissionWaitV1` is open in the process; only working time is charged; over-budget work still fails.
- In the isolated child the body runs under it; bun's `--timeout` is only an outer clamp.
- The parent hands the child the original's remaining time (scope `body`) as an outer clamp; scope `file` is unchanged.
- The load stretch is removed from isolated body budgets: the measurement shows queueing dominated. Law plans (`buildTestLawBudgetV1`) keep theirs.
- Physical cleanup requires a finite reserve (product rule), so the stub control keeps `?? 120000`.

## Tests
`🪟️isolation/🧪️tests/💳️credited-budget/🟦️.ts`: queue longer than the budget then work under it passes; work over budget fails, also after queueing; a zero budget is refused.

## Also in this ticket slice
- Job-slot `capacityPause` credits pure capacity queueing of a held target scope (test in `🧵️job-slots/🧪️tests/🔒️attempt`).

## Wait relay up the parent chain (typed, schema-first)
- Budgets along the whole parent chain must see the credited waits of their descendants. A child writes a typed `admission-wait` record of the existing `[script] {json}` progress protocol to its stderr on its first open and last close admission wait: `{"owner":"semio:admission","command":"admission-wait","stage":"running","admissionWait":"open"|"close"}`. The record is declared in `routing/🏃️process/🧬️schema/📈️progress.json` (`const.admissionWait`, `definitions.AdmissionWaitRecord`) and `ScriptProgress.admissionWait`.
- Only a child whose parent sets `SEMIO_ADMISSION_WAIT_RELAY=1` writes it (`runOwnedCommand`, `captureOwnedCommandResultV1`). The parent's `createAdmissionWaitRelayV1` opens one wait in its own ledger per open record and closes it on the close record or the child's exit, so a child that dies mid-wait releases the credit; each ledger forwards its own edges in turn, so a grandchild's wait reaches the file budget.
- The records are stripped from captured stderr and from the forwarded stderr (`stripAdmissionWaitRecordsV1`, `createAdmissionWaitFilterV1`); other `[script]` rows stay as before (the parent never stripped them).
- Tests: `🐕️watchdog/🧪️tests/🔁️relay/🟦️.ts` (typed record by schema, strip and filter, split chunks, child waits 3X then works under X, over-budget work fails, die mid-wait, grandchild).
