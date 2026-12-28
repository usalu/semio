# Morning bundle of remote-cache-exec, 28 December (to the main session by 06:30)

## Landing order
1. `rce-membership-check-stage` (12 files): READY, sheet `membership-ready.md`.
2. `rce-m18-check-stage` (25 files; image stage, guard for tests, busy stage, call; `stage.json` b136c842f5d3b9a6): **READY**, hub check ended 28 December 03:07: 6 of 6 files, 61 tests, 0 red; types 0 new (4 old ones in the test of `🪣️stage-sweep`, there before); bases live at 03:08.
3. `scheduler-drain-mark-stage` (16 files, all files together e5b1fd5ad914e553): **lands ALONE before the bundle** (main session, 28 December, because of g1-m14's disk). First type check: 2 new errors in its own test, repaired; second one and 8 test files running at 03:08.
4. `offload-honest-peak-stage` (11 files): own test 28 of 28, profile 6 of 6 in scratch; type check waits; in the second hub check.
5. `cache-gc-unknown-stays-3-stage` (after 2; with `~/.l/raster`; 25 of 25 in scratch; type check together with 2 ended 03:11: 0 new, 5 old in the tests of `🧹️cache-gc` and `🪣️stage-sweep`). `our-stage-folders-still-go-stage` is inside it and must NOT land by itself.

Second hub check: `rce-morning-check-stage` (2, 5, 3 and 4 together, 70 files), list `second-tests.txt` (17 files), without the type check (done stage by stage).

## taken-back.py (02:10; base texts added in a shadow by `with-bases.py`)
| Stage | Questions | Answer |
|---|---|---|
| `rce-membership-check-stage` | 0 | - |
| `rce-m18-check-stage` | 3, all in `🪦️source-cut-products` | intended: the busy line now says "passed over … not known" instead of "kept" (schema and test corpus); in the program the catch with its text search is replaced by the answer `acquired:false` and a contained attempt. The skip of a partition without receipt (landed with `cache-guards-ten-stage`) stays, test 9 of 9 |
| `scheduler-drain-mark-stage` | 2, both `worker` in `🗓️scheduler/🟦️.ts` | intended: `worker.draining` is read through `workerView(worker)` now, so that a mark of the hub counts too; the lines of `refusal-reason-stage` and `5a8-direct-stage` keep all their fields |
| `cache-gc-unknown-stays-3-stage` | 4: runner (2), `🥀️strays` test, ledger texts | intended: the constant `CACHE_NAMED_ONLY_ROOTS_V1` goes because the rule holds for all roots now; the line of `cache-gc-unknown-stays-2-stage` carries hours instead of days and the text agreed with lean-builds; the test looks for the new text |
