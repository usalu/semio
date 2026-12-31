# 🧾 Runs to repay

Rule of the main session, 31 December 2026, 02:28. A light run that is green in every case and says "OFFICIAL no" only because live moved under the copy counts when:

1. every case is green and "live moved" is the only reason;
2. every moved file belongs to a stage the main session landed, with its own papers;
3. the stage under test changes none of the moved files;
4. for a promoted tool, would-promote was captured after that landing;
5. the test files that load a moved file run once more on live after the landing, in groups, within two hours; a red there and the main session rolls back the later of the two stages;
6. the stage's own new rule does not call the moved file directly; if it does, the run is repeated before the landing.

The landing order says: "live moved under the copy by <stage>, rule of 31 December, repaid later". Each hand-over names the runs on a turn that load the stage's files.

| Stage under test | Moved by | Files | Test files to repeat on live | Landed | Repaid |
|---|---|---|---|---|---|
| a-held 7c3d0b99… and a-worker-keeps 64e7d4ce… together, run 02:32 to 02:38, 117 of 117 | a-new-lane-clears-what-it-needs cb97f7b5…, about 02:33 | `🏊️pool/🧩️image/🟦️.ts` | `ready/degraded/tests`: held-digest, loop, `🟦️.test.ts`, `🟦️.ts`; `ready/tests/🟦️.ts`, `yield-limit` | open | open |
| bundle-3 165c8026…, run 04:39 to 04:50, 26 of 26 | second-step-b-repair, 04:42:01 | `🛰️sidecar/🚦️ready/🟦️.ts` | `ready/plan-funding/tests/🟦️.ts`; `ready/plan-producer/tests`: `🟦️.ts`, `🔌️wiring/🟦️.ts` | open | open |

Void: the run of 02:16 to 02:24 (110 of 110) for the same stages. Its copy held the memory guard's text of roles-say, which was put back.

## After landings

| Landing | Live since | Test on live | Result |
|---|---|---|---|
| 1 `an-upload-opens-its-file-when-it-is-read` 29bf4c92… | 05:49:36 | worker test, `landed-1-upload-live`, ended about 05:56 | green, 25 of 25, both unsteady cases among them; "no" only because `📚️library/🔣️taxonomy.json` changed on live meanwhile |
| 2 bundle 2 f1494b10… | 06:06:39 | 7 files, queued 06:08 as `landed-2-bundle-live` | open |
