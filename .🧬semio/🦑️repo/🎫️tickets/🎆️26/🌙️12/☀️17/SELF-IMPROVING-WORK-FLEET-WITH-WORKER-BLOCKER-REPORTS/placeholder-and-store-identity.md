# Placeholder loss (g1-server-876) and Store input identity (g1-server-895)

## g1-server-876: "Original underlying placeholder directory required" (27x, m10 and others)
- Raised by `observeNativeDirectoryStateV1` (`native-build/💾️storage/📁️directory/🟦️.ts`): the anchor of a directory partition records the device, inode and mode of the empty original placeholder (`m`); the partition is `inactive` when `m` is that directory and `attached` when `v` is. If neither is, the placeholder was replaced after the anchor was written (directories removed and recreated, restored or copied), so no association is recoverable.
- Stack of the worker (`fixed/🟦️.ts:1353` `fixedPersistentState` to geometry `attached`) matches a snapshot older than the tree: the file has 352 lines for that function now. The current tree already has the sound invariant: `nativeDirectoryPlaceholderLostV1` feeds `placeholder: "lost"` into `decideNativeFixedPartitionV1`, which answers `rebirth`, and `fixedPersistentState` reports `unpublished` so the strict opener retains the old generation aside and births a new one zero-touch (g1-m11-1; tests `recovered-placeholder`, `🩺️self-heal`).
- Remaining gap fixed here: `fixedPersistentState` skipped the verdict for existing-only opens (`openExistingNativeFixedPlatformV1`), so that path still ended in the raw geometry exception. The verdict now runs for every open; an existing-only open of a lost partition reports `unpublished` and refuses with "Existing active directory partition required" (an actionable, expected refusal) instead of the opaque internal error.
- Test: `native-build/💾️storage/🧱️fixed/🧪️tests/🔒️existing/recovered-placeholder.test.ts` gained the existing-only case (verdict consulted once, `unpublished`).
- Evidence logs of m10 no longer hold the text (rotated); the fleet reaches the fix with the next sealed promotion.

## g1-server-895: "Immutable Store input named identity changed" (m03)
- Raised in the descriptor group verification of `bootstrap/📦️dependencies/💾️storage/🟦️.ts` (worker line 2758; the file has 1340 lines now). Root cause (comparison included mode bits and change time, both altered by sealing a generation read-only) is fixed in `javascriptDependencyAnchorKeptV1` (device, inode, type, mode may only shrink, link count, size, mtime; ctime ignored). Tests: `🧪️tests/🚰️deferred-flush/stage-flush.test.ts`, `🪜️ancestry`, `📏️work`. The refusal names path, expected and actual stamp.
- Input files require link count 1 (`Exact durable Store input extent required`), so hard-link dedupe cannot change the stamp. No source change; the lock/publish/ownership code stays untouched.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/🔒️existing/recovered-placeholder.test.ts`
