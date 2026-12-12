# Result NSC (12/11 20:5x): sibling-child law and blockers feature

## Done
- Root cause of `Native storage child must be the sibling o-<hash> of its parent directory`: `withRepositoryCacheGraphFixtureV1` (`📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts`) still built its child below the parent root (`<root>/tmp/gf-<hex>`), which the sibling law (`native-build/💾️storage/📍️sibling`) refuses. It now uses `nativeStorageSiblingDirectoryV1(nativeStorageSiblingParentDirectoryV1(parent.root), randomBytes(20).toString("hex"))`, like the diagnostic fixture 4 lines above. The peer edits in `🍎️image/{🧩️shard,🪜️growth}` and the budget were checked: no HEAD hunks removed (growth dropped a stale extra `headroomPercent` arg, shard added swap-reserve), nothing to restore.
- Blockers feature (`🥒️.feature`): the real failure was `pressureArithmetic` (hidden because the scenario error count was 4): the evaluation no longer has `admissionAvailableMegabytes`; the waiting line shows physical available plus separate `charged`/`lane` terms. Test updated to that shape.
- Real gate bug found and fixed in both mirrors: the `waitingBudget` figure ignored lane and pressure charge (`available - floor - held - headroom`, so it double counted the charge). Now `available - lane - charge - floor - held - headroom` in `🎫️gate/🟦️.ts` and `🎫️gate/🚪️selection/notice.rs` (Rust written, not compiled).
- `minimumWait()` (LAW fold) imports the shared `../⏳️minimum-wait/minimum-wait.json` (tracked, byte-identical); removed the untracked duplicate `🧾️blockers/🧫️fixtures/minimum-wait.json`.

## Verified-by
- `repo test-file ...🧾️blockers/🥒️.feature`: executed=4 passed=4.
- closures suite: 25 fail -> 4 fail, 23 pass (sibling error gone).
- test-layout: sibling error gone, 84 pass / 2 fail.

## Not done
- closures 4 fails, unrelated to the sibling law: fixture schema check (`reachability ... SQLite oracle`, `toBe(true)`), `bounded owned stdin` message mismatch ("Explicit terminal closure frame required"), isolated `busy-reader`/`busy-writer` not ending with the declared primary rejection.
- test-layout 2 fails now: `Graph fixture workspace identity required` (`graphDatasetWorkspaceV1`, reached via `cargoLockInput` -> `repositoryBuildGraphWriterDirectoryV1` on the private repo). Needs a fixture workspace identity in the test's graph writer path.
- Rust `notice.rs` budget change not cargo-checked; peer is also editing that file (fixture path move).
