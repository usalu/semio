# Result H210: landing train v6 (started 05:05, 11/29)

Tools: SP/H210/land1.sh <logdir> <id> <stage>... (lane H210), SP/H195/gate.py. Logs W/🗑️generated/H210/ (train.log).
Prep 05:05: all 8 pending stage.json valid (titles <= 200 chars), classify: 0 stale except H203/s4 (2 stale = s3 output by design). Gate baseline 05:05: ok 10 (3 ready + 7 working 5/5), no failed (below the 11 floor: waiting). W/read-closure-intersection.md not yet written.

| stage | time | rollback id | gate result | ready/working before -> after |
|-------|------|-------------|-------------|-------------------------------|

| H209/stage + H202/stage-image-need (batch b1) | 05:30 | H209-20261129T043011-fae7bc ; stage-image-need-20261129T043011-8ea8da | typecheck passed 55.7 s (workers/local mix); tests: first cumulative run (with rustup) red, rerun H209 alone passed 44 s, H209+image-need passed; all ran locally in overlay (no-idle-machine) | 10/7 (before, ok 10) -> ok 11 (6 ready/6 working), failed none |
| H214/s1 (single) | 05:47 | s1-20261129T044710-f252b0 | typecheck+tests passed (log land-h214.txt) | ok 10 (6/6) -> see train.log |
| batch b2: H192/stage-2, H144/stage-1 (7 files), H144/stage-2 (15), H148/stage-1 (2) | 05:58 | stage-H192-2-20261129T045821-8412df; stage-1-20261129T045821-ef377b (H144-1); stage-2-20261129T045821-17595f (H144-2); stage-1-20261129T045821-57ff0d (H148-1) | all gates passed (log land-b2.txt), 4 of 4 | ok 11 (6/6) -> ok 11 (7/6) |
| batch b3: H179/stage-A, H177/stage-1 (12), H177/stage-2 (4) | 06:02 | stage-H179-20261129T050230-defe8e; stage-1-20261129T050230-2688a7; stage-2-20261129T050230-b5c164 | all gates passed, 3 of 3 | ok 11 -> ok 10 (7 ready/4 working) |
| H184/stage-A (single --rebase) | 06:13 | stage-A-20261129T051335-855deb | typecheck + tests passed (284 s), 26 files | ok 10 -> ok 12 (7/6) |
| H203/stage-H175 (single, after H223 repair) | 07:10 | stage-retention-handover-20261129T061018-76282a | all gates passed, 38 files | ok 11 (8/4) -> ok 10 (8/4) |

## Unlanded, exact reds

- **SP/H206/stage-rustup RED 05:30** (batch b1, log W/🗑️generated/H210/land-b1.txt, left out: cumulative tests red, ran locally 249 s, no worker verified it: "Worker Mac.fritz.box-21490 left"): overlay gaps, all ENOENT on files outside the land overlay (`/Users/ueli/.l/3f08/H209/...`): `build/🧰️tool-setup/🧪️tests/🟦️.ts` 2 fail: 'the table > lists every tool once, every group member exists and every row names a real provisioner and pin file' (pin file for `micromamba` not in overlay, line 69) and 'pin resolution > the real pin files give the independent implementation's pins ...' (ENOENT `🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python/🧱️native/🔣️.json`, line 125); `🔩️native/🥾️bootstrap/🧪️tests/🧰️toolchain/🟦️.ts` 2 fail: 'container graphics has a Vulkan loader and software ICD' (ENOENT `.devcontainer/Dockerfile`, line 502) and 'container dependency projections stay on the Source filesystem' (ENOENT `.devcontainer/devcontainer.json`, line 513). Owner H206: test inputs outside the overlay (declare needs / read via the live root).


- **SP/H205/stage RED 05:37** (single, log W/🗑️generated/H210/land-h205.txt; typecheck passed 155 s g1-m15, suite-law passed, tests FAILED 213.8 s on g1-m15,g1-m03,g1-m07): `build/🗂️suites/🧪️tests/🟦️.ts` 1 fail 'every test file of the build library belongs to exactly one suite, agreeing with the independent Python oracle'. Expected: stage is "strictly after SP/H203/s2" (s2 is HOLD UNTIL SEAL); retry after s2 lands.
- **SP/H203/s3 not run 05:38**: 'The overlay of lane H203 is in use by another run' = H195's leftover batch bZ (pid 96814) still in tests since 05:01. Waiting.
- bZ (H195 leftover batch) had no END line at 06:13; H205/s3/s4/rustup/image-refusal+H216/HOLD list pending. image-refusal+H216 not batched: see coordination 05:50.

## Handover (H210, 06:15)
Tools: SP/H210/land1.sh <logdir> <id> <stage>...; logs W/🗑️generated/H210/. Waiting on: (1) H195's leftover batch bZ (pid 96814, gating since 05:01, holds the H203 overlay; read `END bZ` in W/🗑️generated/H195/train.log); then s4 single --rebase after s3, H205 after s2, H175/s2 held until READ PAST FRACTION / SEAL DONE / READ DIED (new read) / FREEZE LIFTED; (2) coordinator answer on image-refusal + H216 (not batched, see coordination 05:50); (3) owner repairs of H206/stage-rustup (overlay ENOENT) and H205/stage. Note: a grep for the keywords matches old prose lines; only lines STARTING with them count (the 05:40 `READ DIED` line concerns the old read).
- **SP/H203/stage-H175 REFUSED 06:28**: rebase conflict (same lines) in `build/🩺️doctor/🧪️tests/🔎️probes/🟦️.ts` (H192/stage-2 repaired the same probe tests; live changed). Log land-h175.txt. Owner H203.
- **SP/H203/s2 RED 06:54** (log land-s2.txt): typecheck passed 99 s and suite-law 78 s on g1-m07; tests FAILED 1128 s on this machine (no fleet worker): `build/🏃️execution/🧪️tests/🕸️graph-owners/🟦️.ts` failed without a named test (~1000 s hang then fail) and `build/🏃️execution/🧪️tests/🧾️inventory/🟦️.ts` ENOENT `<overlay>/🌎️hub/📇️catalog/🔣️.json`. Same two as H194/s2 earlier. Fleet after: ok 8 (8 ready/4 working).
- **SP/H203/s3 RED 07:00** (log land-s3.txt): typecheck FAILED (g1-m07): `build/🌐️remote-execution/👷️worker/🟦️.ts(421,111)` TS2322 ('replica-behind' not in RemoteExecutionRefusalV1); tests FAILED 39.7 s: `remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🌐️scheduler/🟦️.ts:36:123` 'the real scheduler places a test file only on a worker that offers checkout tests, ...'.
- s4 (after s3) and H205 (after s2) not attempted: prerequisites red. H223 repairs s3, s2, H175 (poll W/result-H223.md).
- **H218 trio batch b4 RED 07:15** (log land-b4.txt): tests FAILED 61.8 s (local): `build/⌨️command/🧪️tests/🟦️.ts` 5 fail, 'invalid build.closure.command-entry-authentication-required {}'; not among H218's known reds; the tool then crashed with EBUSY on rm of the overlay `/Users/ueli/.l/3f08/H218` (`🚉️land/🧭️flow/🟦️.ts:103`). Nothing applied.

## Handover 07:20 (H210)
Landed since 06:14: H203/stage-H175 07:10. Red: s2 (06:54), s3 (07:00), H218 trio (07:15). s4 and H205 not attempted (prerequisites red). Note 07:15: content store http://192.168.178.70:6094 unreachable, gates fall back to this machine. EBUSY leftover overlay /Users/ueli/.l/3f08/H218 (rm failed; not mine to force). Next: poll top of result-H223 (s2/s3 repairs; s2c parked), result-H218 (command tests red), H212/H219/H220/H222 READY lines (land SP/H222/stage-image as ONE stage); run `SP/H210/land1.sh <logdir> <id> <stage>...`, log dir W/🗑️generated/H210. Use grep patterns with the lane time prefix (old END lines of the same id exist).
