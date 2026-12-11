# The storage gate counted reused outputs twice (2026-12-08)

`SG` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/`, `CP` = `…/🧩️component-pass/`.

## What failed

Second native build in lane `pb67c26` (16 GiB APFS image, 15.2 GiB used: 12 GiB `wasm32-wasip2`, 3.2 GiB `prototype`, 64 MiB free) was refused at once by `admitPassStorageV1`: `prototype-00-lean needs 20208 MiB (18160 MiB predicted, unmeasured units estimated by kind + 2048 MiB reserve), 64 MiB remain`.

## Findings

1. Hypothesis 1 holds, in three layers.
   - **Double count.** `componentBatchesV1` predicted the whole footprint of the unit closure (18160 MiB) although the lane already held those outputs, and the gate compares that prediction with the free bytes that are already net of the same outputs. A rebuild of a built tree could never be admitted in its own lane; the build had to fit its whole footprint into what the build itself had left.
   - **Reserve.** Even a prediction of 0 would have been refused: the gate wanted `prediction + 2048 MiB` free, and the runtime watchdog (`storageCheck` in `runAdmittedPass`) kills a pass whose lane has less than the reserve free, whether it writes or not. 64 MiB free can never satisfy 2048 MiB.
   - **No memory of footprints.** Units replayed from the unit cache (3000 of the 4074 units) never wrote a unit-history row (`recordCompletedUnit` skips `unit.cache`; `units-darwin-arm64.jsonl` holds 1084 rows), so they were "estimated by kind" although `measureOutputs` had measured them. The growth ledger needs two rows and only ever raises a prediction. A previous attempt to credit raw bytes on disk (`creditPresentBytesV1`, `measurePresentDepsBytesV1`) was dead code and was rightly kept out of the driver (`unverified old output never reduces a batch prediction`); it is removed.
2. Hypothesis 2: image growth is refused by design, and "no image grow is available here" is a different statement.
   - The message key `none` means the driver got no `growStorage` port. Nobody wires one (O26 open item 2): the build holds its own lease on the image, so it cannot detach it.
   - Growth only happens through the outer owner (`retryComponentBuildStorageV1`): `lane.recoverStorage` when the shortfall names the lane device, else `recoverRepositoryRustPassStorageV1`. `laneStorageShortfallDeviceV1` attributes the lane only for a serial pass that has not started; this build had 1 local plus 23 fleet slots and four passes, so no lane was named. The backing recovery runs `storageGrowDecisionV1`, whose `growHostReserveBytes` is 72 GiB (CAS7, `Policy`): the data volume has 24 GiB free (88 % used), so growth by any amount answers `host-reserve`. That is the documented policy (the host must keep its hard reserve after holding the whole larger envelope) and it is right for a shared host; it is also why a 16 GiB lane cannot grow here. I did not change the policy: with the fix below the rebuild does not need to grow.

## The fix (schema first, laws language-agnostic, oracle in Python)

- `SG` schema `Policy`: `footprintFile`, `footprintMaximumBytes`, `footprintRowsPerKey`, `reuseFloorBytes` (32 MiB).
- **Verified reuse.** Every successful pass records each announced unit (`compiler-artifact`, fresh or compiled) and each build-script run into `<cacheRoot>/storage-footprints.jsonl`: identity, signature, the announced files, the bytes of the files and their sidecars (`passStorageFootprintsV1`, `recordStorageFootprintsV1`). The signature (`unitSignaturesV1`) is the SHA-256 of lane key (history profile, target), identity and the sorted signatures of all dependencies, so a changed feature, profile, target or dependency never matches an earlier row. At planning time `storageReuseV1` marks a unit `present` only when a row with the current signature exists and every file still exists under the lane roots (`generation.build`, `generation.target`; a path prefix by directory). Present units write nothing: they add to `creditBytes`, not to `bytes`. Absent units use the newest measured row before the kind estimate, so the prediction learns from measured footprints (cache replays included), not only from compiled units.
- **Reserve only for writers.** `storageFloorBytesV1`: a prediction above 0 keeps the whole reserve free; a pass that writes nothing keeps `min(reserve, 32 MiB)`. The gate and the runtime watchdog (`passFloorBytes`: it returns to the whole reserve as soon as the pass compiled a byte) use it. A stale unit that starts to compile in a full lane is stopped by the watchdog with the existing `NativeBuildReserveShortfallV1` path, not by ENOSPC.
- **Growth learning cannot undo the credit.** `learnedRemainingBytesV1` adds only the excess of the p90 over the computed whole footprint, and never when the pass writes nothing.
- The planner logs the existing bilingual `credit` line (`{credit} MiB of its predicted {predicted} MiB are already on disk; {remaining} MiB remain`).

## Tests

`SG🧪️tests/🟦️.ts`, 35/35 (`repo test-file`): floor cases (fixture `floorCases`, schema `FloorCase`), signatures (SHA-256 against Python `hashlib`, 20000-deep chain), reuse cases (fixture `reuseCases`, schema `ReuseCase`: current row, stale signature, missing file, outside the lane, directory prefix), learned remaining grid against the Python model, ledger (newest rows, torn lines, size compaction), pass footprints with sidecars and build-script runs, and the end-to-end case on the batches fixture: the rebuild is admitted with 64 MiB free, the same pass without credit and the pass with one unit missing are refused.

## Does a plain relaunch pass now?

Not for lane `pb67c26` as it stands: the first build ran the old driver, so no footprint row exists for its 4074 units and nothing can be verified as present. The gate still sees the whole 18160 MiB against 64 MiB free (and growth stays refused by the 72 GiB host reserve). The same applies to any lane filled before this change. From the next build that fits (fresh lane, or this lane after `repo cache gc` has freed it), every pass records its footprints, and every rebuild or retry in that lane is then admitted with the lane full. I did not delete or reclaim anything in the lane (read-only inspection only).
