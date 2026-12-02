# Reset marker EPERM (`.cache/b/l/.reset.json`)

## Observation
- Failure: `Relative filesystem fstatat failed (EPERM)`, `root=.cache/b`, `directory=.cache/b/l`, `entry=.reset.json`, `reads: 2`, raised by `withArtifactPosixRelativeDirectoryV1` (`🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts`), called from `readInactivePublicationDataV1` (`.../📥️opening/♻️reset/🟦️.ts`) during `openRepositoryCachePartitionV1` for the Cargo owner preparation.
- No reset was running: `.cache/b/l` has mtime Nov 13 20:50 (a reset creates and removes entries there), `.reset.json` never existed, `fixed.dmg` only changes because the image is mounted and used. So there was no detach/remount and no stale dirfd; the dirfd is opened per observation and closed in `withSynchronousArtifactDescriptorV1`, never held across a reset.
- The kernel answers ENOENT for that lookup (20 000 `fstatat` per lane dir, all ENOENT, measured afterwards).

## Cause
A lookup of an absent name was judged by a second native call that reads `errno` (two equal readings counted as consensus). Under load (memory-carving, concurrent image I/O) the refusal EPERM was reported twice for a name that does not exist. A refusal of an absent name is no proof; the consumer crashed with an untyped EPERM, with no observed/retryable state and no localized message.

## Fix
1. `settleRelativeAbsenceV1` (descriptor module): a non-ENOENT stat refusal is settled by the live roster of the same descriptor; a roster without the name means absent (`null`), a roster with the name or an unreadable roster leaves the typed refusal standing.
2. `withInactivePublicationRecoveryV1` (recovery waiter): an inspection that fails with a refused relative lookup (EPERM, EACCES, EBUSY carrying `root`) is observed up to 4 times, 250 ms apart, under the same issued control; then it is the typed `stale` refusal `reset.observation-unsettled` (en/de, `📖️texts/🔣️.json`), with the original error as cause. Other failures stay exact and final.

## Files
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts`
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🧪️tests/🪞️absence-witness/{🟦️.ts,🔣️.json}` (new; language-agnostic cases)
- `.../📥️opening/♻️reset/⚡️recovery/🟦️.ts`, `.../⚡️recovery/🧪️tests/{🟦️.ts,🔣️.json}`
- `.../⚡️caching/📖️texts/🔣️.json`

## Tests
- `repo test-file` absence-witness: 2 pass, 0 fail.
- Recovery tests (`repo test-file` on the recovery test file): 6 pass, 0 fail, including the new retry/typed-stale case.
- Not reproduced: the original transient EPERM itself (kernel answers ENOENT now); the fix makes both a spurious and a genuine transient refusal observed and typed.

## Follow-up: `Bounded physical current reset intent required` on every `repo cargo ... check`
- Not caused by the absence-settle or the recovery retry (they act only on failed lookups). Cause: another agent's `workspaceOfFrozenOriginV1` (`♻️reset/🟦️.ts`) lets a frozen snapshot workspace pass the owned-workspace law. The snapshot mirrors `.cache` three levels deep as real folders whose members are symlinks (`landMirrorDirectoriesV1`, `🚉️land/🔣️.json` `mirrors: {.cache: 3}`), so `<snapshot>/.cache/b/<id>/image.json` is a link, not a physical file, and `readInactivePublicationDataV1` refuses it (reproduced with a mirror probe: `kind: "link"`).
- Fix: `cacheWorkspaceV1(root,candidate,environment)` (exported, pure) answers the live original for a frozen snapshot of it, else the candidate below the owned root; `requireOwnedWorkspaceV1` returns it and the observation and the reset use it, so the cache of a snapshot is the cache of its original. Test: the frozen-law test in `♻️reset/🧪️tests/🟦️.ts` now asserts the mapping (passes against the live tree).
- Caveat: `repo test-file` ran on a stale snapshot (journal lag, digest unchanged since 11:12), so that file was verified with the pinned bun on the live tree (`-t "original-workspace law"`: 1 pass).
