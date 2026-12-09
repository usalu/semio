# Machine root sweep: triage of the three failing test files

Library root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching`. All runs with `repo test-file` from the snapshot lane.

## Result

| File | Before | After |
|---|---|---|
| `💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts` | 3 pass, 6 fail | 4 pass, 5 fail |
| `💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts` | 14 pass, 33 fail | unchanged (14 / 33) |
| `📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts` | 3 pass, 2 fail | 5 pass, 0 fail |

No failure was caused by the sweep. Only test files were changed, so no promotion was run.

## Root cause of the lane failures (pre-existing, not the sweep)

`machinePathV1` in `🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts` (unchanged by the sweep, present at HEAD) redirects every path below `.cache/b/l` and `.cache/b/c` of ANY root to `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` while that variable is set (the lane). Two consequences:

1. A test with a private temporary root reaches the live lease partition, which the preload `🚧️fence` refuses: `A test reached the live repository store`.
2. `privateRepositoryWorkspaceV1` deletes that variable to stay isolated. Code that then builds a lease path from the module's own checkout (the snapshot) gets `<snapshot>/.cache/b/l/m`, a symbolic link in the link farm: `Invalid lease store directory`.

## caller-root (2 fail to 0): fixed, test only

Tests 3 and 4 use plain `tmpdir()` roots and `observeInactivePublicationV1`. In the lane their `leases` partition resolved to the fenced live store (consequence 1). Added `withoutLaneV1` (hides `liveRootEnvironment` for the body and restores it) and wrapped both tests. The sweep's `callerMachineWorkspaceV1` is not involved (the caller there declares no snapshot).

## store test (3/6 to 4/5)

- Fixed, pre-existing, test only: `cache directory reservation recovery ...` died with `acquireNativeStorageOwnerV1 is not defined`. The test extracts the actual `repositoryCacheStoreReservationV1` and injects stub ports. The implementation moved to `acquireNativeStorageOwnerV1` (owner acquisition returns a committed reservation and recovers by `expectedAllocation`, no separate observe/recover step) but the ports still had the old `acquireNativeStorageV1`, and lacked `syncNativeDirectoryMetadataV1`. The stub now models the owner call: committed phase, recovery when an allocation is already held (expected: 1 acquisition, 2 recoveries).
- Not fixed, pre-existing, unrelated to workspaces: `cache consumer failing child` (and the 4 tests that depend on its output, plus the `(unnamed)` summary). The child's second block expects a `deadline` error from `withRequestedIssuedResourceControlV1(store.control, 20, ...)` but receives `OriginalAdmissionClosed: Original process admission closed - first failure: secondary detached store failure`. That is the admission rule of `🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts` (`row.failures.length>0` closes parents; unchanged by the sweep; the file was rewritten by commits of Dec 4 to 7). It needs a decision by the owner of routing admission (either the test must use a fresh store after the detached failure, or the closure rule changed). No path or workspace is involved.

## nx/graph test (14/33 unchanged)

One root failure plus cascade: the first test that takes the graph publication lease (`Nx native graph backing reenters a genuine pool writer ...`) fails; the shared process admission then stays closed, and 28 later tests fail in 0.1 ms with the same first-failure text (29 times `Invalid lease store directory`, 3 more are fixture checks of the same cascade). The path comes from `graphResourceLeaseDirectoryV1()` (`🕸️graph/🏁️startup/🗃️lease-directory/🟦️.ts`: `machinePathV1(<checkout of the module>, ".cache/b/l/m/data")`, no workspace input), called by `withGraphPublicationLeaseV1`. A separate `withNxGraphPoolAdmissionV1` lease (`admitPool`) is machine rooted since the sweep (probe: caller machine root is the live checkout, so it would hit the fence instead of the symlink). Both pre-sweep and post-sweep fail; the sweep only changes which message appears. The test expects the pool lease at `join(repository.root, ".cache/b/l/m/data")` (private repository) while its invocation is the checkout's own, which `privateRepositoryParentsV1` documents for the `store` profile. A clean fix needs a design choice not made here: either lease directories are derived from the store's workspace (needs `withGraphPublicationLeaseV1` / `admitPool` to take the root), or `privateRepositoryWorkspaceV1` declares `SEMIO_MACHINE_STATE_DIRECTORY=<private>/.cache` instead of deleting the live-root variable (affects every private-repository test). Left unchanged to avoid a cross-cutting edit while others work in the same files.

## Files changed

- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts` (one line: port names and recovery stub)
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts` (`withoutLaneV1`)
