# Blockers g1-m15-690 and g1-m15-689 (`repo land check`)

Nothing landed. Neither blocker is mended on live (31.12.). The four run records the blockers name are not on this machine.

## g1-m15-690: stuck at "Checking 9 staged bases", SIGINT and SIGTERM without effect

Cause
- Read: after that line, the next one comes only from later steps. The import check of `🩺️live-gaps` (`landImportGapsV1`) builds two import indexes with the synchronous `affectedGraphV1` and then asks `existsSync` for every import key without a pause. While this runs, no signal handler, no "still running" line and not the 150 s deadline can act. A stepped form (`affectedGraphStepsV1` with `drainYieldingV1`) exists and was not used.
- Measured (hub, load 70): one warm index of the live tree is 33 065 steps, 18 738 files, 11 506 import keys, 5.5 s in one synchronous piece. The whole import check, with copies of both warm indexes, did not end within 60 s.
- Inferred: this is what g1-m15 saw. A cold index reads all sources and takes far longer. The state U is a process waiting in the kernel for the disk, which no code can cancel. The base check itself (9 files) is not the slow part.
- Not examined: whether the tool check and the manifest check beside it also block; how long the `existsSync` loop takes alone; speeding the check up.

Stage `the-live-gap-check-can-be-stopped-stage` (3 files, stage-reach clean)
- sum `1f74dd11dd78acbe5e8d799a83e3e3cf67de60ae48f0e4e3e6cae373ae7bf6ad`
- The indexes are built in steps with a turn for the event loop (test seam `every`), the candidate loop pauses too.
- New case `stop` in `🧪️tests/🩺️live-gaps/🔣️.json`: a cancellation set on a timer ends the check. On the live code the timer cannot fire (by reading; not run).

## g1-m15-689: `land check` answers "No staged changeset" for a patch stage

Cause
- Read: only `repo stage test|typecheck|cargo` read `patch-stage.json`. `repo land check` reads `stage.json` alone.
- Measured: a tiny invented patch stage through `runLandCliV1 check` gives exit 2, "No staged changeset in ...".

Stage `a-patch-stage-is-checked-by-land-check-stage` (5 files, stage-reach clean)
- sum `16fc15a65bfcedc4ccab622a729d304d7ce6d9e6af8bb82e830a3f4d568c24c3`
- `land check` judges the verified patch changeset with the usual gates and verifies preimages and pinned inputs again afterwards. `apply` and the bare form refuse by name; a patch stage is never applied. New catalogue `🩹️patch/📖️texts/🔣️.json` (English, German), outside the embedded texts.
- Cases `check` in `🩹️patch/🧪️tests/🔣️.json`, with the `diff` library as the independent oracle of the postimage.
- Landing: stage-reach reports 3 load steps (texts, patch module, command). Land them apart in that order for slow machines.
- Not covered: `land batch` still does not take a patch stage.

## Tests

Queued with `light-keeper.py` (1024 MB), not awaited, no result known:
- `.../🚉️land/🧪️tests/🩺️live-gaps/🟦️.ts`, `.../🩺️live-gaps/🪞️sealed/🟦️.ts`
- `.../🚉️land/🎭️stage-run/🩹️patch/🧪️tests/🟦️.test.ts`, `.../🚉️land/🧪️tests/🟦️.ts`

Not run: any test, any type check, a red run on the unmended code.
Reproduction script: `land-check-blockers-repro.ts` (arguments: repo root, `patch` or `graph`).
