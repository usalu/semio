# Result LAW (12/11 20:17): tree-wide law suites

## Done
- Test-file main suite ("a test beside an authored feature routes to its case"): folded `minimum-wait.test.ts` into `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🟦️.ts` as `minimumWait()` (verbatim body, fixture import renamed), registered under the scenario `the-host-itself-holds-it-back`; deleted the `.test.ts`.
- `🔏️path-emoji-statutes` (library tests):
  - "graph manifest discovery uses its semantic filename": the admission source now uses `name.endsWith(manifestSuffix)` (const). The law now matches that shape and reads the suffix from the source constant.
  - "normalization reader accepts the same current reserved-name contracts": it needed a live `.git` and failed in snapshot runs (git 128). It now builds a temp git repo (taxonomy json + README.md), no dependence on the checkout's git.
- `📐️test-layout`: "Nx hashes semantic-owner cases" reached the live store; it now runs on a private repository (`privateRepositoryWorkspaceV1` + `withQuietPrivateRepositoryBuildTestInvocationV1`, fixture workspace = private root).
- Restored `bulkyChildren` in `🧪️test/💾️storage/🧬️schema/🔣️.json` (a peer revert at 16:42 tore it from the TS; the key was back by 19:37 on its own).

## Verified-by
- `build/🔬️test-file/🧪️tests/🟦️.ts`: 56 pass (single-file run).
- `path-emoji-statutes/🟦️.ts`: 37 pass.

## Not done
- `📐️test-layout`: 84 pass, 2 fail (one test plus an "(unnamed)" afterAll). The live-store error is gone. The remaining error `Native storage child must be the sibling o-<hash> of its parent directory` (`withPersistentNativeDisposableChildStorageV1`) fails identically in live mode (`SEMIO_SOURCE_SNAPSHOT_MODE=off`) and in the existing closures test (`⚡️caching/.../🧾️closures/🧪️tests`, 25 fail). So graph-fixture tests on a private repo are broken tree-wide by in-flight peer edits in `native-build/💾️storage/🍎️image/{🧩️shard,🪜️growth}` and `budget/🟦️.ts`. Owner: the storage/native lane. Rerun that file after it settles.
- Blockers feature case (`🥒️.feature`): 4 fail (1 failed, 3 errored); `repo test-file` prints no reason. Not shown to be caused by the fold (before it the case failed the same way on the torn schema), but unproven; the fold itself was never run in isolation.
- TFP pool bug: `repo test-file` with 2+ files fans out and every child dies with `File is outside the checkout: <path>` (exit 2). Running files one at a time works. Needs the TFP lane.
