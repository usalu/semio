# Result H121: restage H96 and H90 on the current live tree

Stages (scratch, nothing applied, no git writes):
- H96: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H121/stage-H96`
- H90: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H121/stage-H90`
Check logs: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H121/chk96b.txt`, `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H121/chk90.txt`.

## (A) H96: suite build-feedback-loop
- The suite row (`build/🗂️suites/🔣️.json`) and the project target `test-build-feedback-loop` (+ list entry) in `caching/📋️project.json` were already present in the H107 restage; `--rebase` merged cleanly on the current live tree.
- The gate printed "tests: passed" while the suite-law test file had a REAL failure: "every test file of the build library belongs to exactly one suite, agreeing with the independent Python oracle" (unrouted: `🩺️watchdog/🧪️tests/🟦️.ts`, `🩺️watchdog/🧪️tests/⚖️cancel-first/🟦️.ts`). Cause: H115 landed the new `🩺️watchdog` tree without a suite (H115 skipped suite-law). Live is red on this test too.
- Fix (schema-first, in the H96 stage): new suite `build-watchdog` (tree `🩺️watchdog`, python tool, 3 platforms) in the suites table, target `test-build-watchdog` and its list entry in `caching/📋️project.json` (copy of the feedback-loop target shape).
- Final `repo land check --rebase`: all gates passed (typecheck 7.6 s, suite-law 22 s, tests 105 s). Test output read: 0 "(fail)" lines; every bun summary "0 fail" (route-table test 12 pass / 0 fail, verdict 6/0, reuse 8/0, etc.).
- VERDICT: green. Landing it also repairs the live oracle failure.

## (B) H90: line-tables-only debuginfo + memory preflight
- Stage was stale on 5 of 7 bases. Re-derived on live:
  - `profile/🧪️tests/🟦️.ts`: live had replaced the norm test (now loops five norm components). H90's only edit was typing; re-applied on live as `expect<unknown>(...)` on the 3 `target` vs JSON-settings comparisons. Root cause of the 3x TS2769: widening `CargoProfileSettingsV1.debug` to `0|1|"line-tables-only"` makes the typed target not assignable to the schema-literal settings, so the comparison is made against `unknown`.
  - `launcher/🟦️.ts`: the staged copy was an old snapshot (would revert live work: relief, requireShardsWritable, retireJobserver, retry-after-out-of-space). Rebuilt from live plus exactly H90's two lines (import and the `reportMemoryPreflightForCargoV1` call after `spaceReport`).
  - profile schema rebased; the machine-state files were no-ops after H107 landed them and are dropped from the stage.
- `repo land check --rebase`: typecheck passed (551 s, 0 TS errors), debug-lines and dangling-imports passed, suite-law skipped (none touched), tests "passed" (1219 s) with these REAL failures read in the output:
  1. unit-cache test "cache hits are reported to the build broker..." timed out at 240 s twice (local load ~130); passes on live: `repo test-file` on remote g1-m01 29 pass / 0 fail in 59 s. Not touched by H90.
  2. launcher tests "isolated Cargo stores are removed..." and one unnamed: "Exact Original workspace required" (overlay root is not the caller's repository root; the known workspace-bound overlay false red). Proof it is not H90: the same file with the LIVE launcher copied into the H90 overlay fails the same way (8 pass / 4 fail raw), and on the real live tree `repo test-file` passes 11/0 (g1-m06).
  3. The new preflight (2 files, 11 and 12 tests), line-tables, profile tests: 0 fail.
- VERDICT: typecheck green, new/changed tests green, gate exit 0; the remaining in-overlay test noise is load/overlay-bound and green on live. Land it in a quiet slot; re-run the unit-cache test file on live after landing.

## Note for the train
Both stages touch no common file. H96 landing also fixes the live unrouted-watchdog failure.
