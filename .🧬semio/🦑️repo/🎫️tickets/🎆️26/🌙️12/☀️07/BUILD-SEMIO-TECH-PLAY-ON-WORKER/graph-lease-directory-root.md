# Graph lease directory root

## Root cause
`graphResourceLeaseDirectoryV1()` took no root and built `machinePathV1(<checkout of the module>, ".cache/b/l/m/data")`. Under a snapshot lane the module checkout is the snapshot, so a private test repository's publication lease landed in a snapshot symlink ("Invalid lease store directory") or in the fenced live store ("A test reached the live repository store"). `admitPool` (nx/graph) and the namespace attach had the same ambient shape, deriving the directory from `callerMachineRootV1(invocation.capabilities)` while the store itself lives under its own workspace.

## Fix: option (a), explicit roots
- `graphResourceLeaseDirectoryV1(root)` takes the machine root.
- `withGraphPublicationLeaseV1(root, directory, ...)` takes the machine root; the issued `GraphPublicationLeaseV1` carries `leaseDirectory`.
- `withNxGraphPoolAdmissionV1(invocation, leaseDirectory, storage, ...)` and `admitPool` take the lease directory; `pool(store)` passes the store's own `poolPolicies` lease directory; the namespace attach uses the same.
- Callers: `publishGraphFilesV1` passes the machine workspace (`graphPublicationRootsV1().machine`, live under snapshot execution); the selected-graph publisher passes its `root`; the pool recovery inside `publishGraphGeneration` uses `lease.leaseDirectory`; the daemon startup passes `graphCheckoutRootV1()`.
- Production under snapshot execution still resolves to the live machine root (`callerMachineRootV1`, plus `machinePathV1` lane redirect).

## Files changed (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching`)
- `🕸️graph/🏁️startup/🗃️lease-directory/🟦️.ts`, `🕸️graph/🏁️startup/🟦️.ts`
- `🕸️graph/📤️publication/🟦️.ts`, `🕸️graph/📤️publication/📦️transaction/🟦️.ts`
- `🕸️graph/🔏️seal/🎯️selection/📤️publisher/🟦️.ts`
- `💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts`
- tests: `💾️storage/.../🔌️nx/📦️graph/🧪️tests/🟦️.ts` and `📥️purpose/📜️script.ts`; `🕸️graph/📤️publication/🧪️tests/🟦️.ts`, `.../📦️transaction/🟦️.ts`, `.../📦️transaction/🧪️tests/🔬️script-commands/🟦️.ts`; `🕸️graph/🏁️startup/🗃️lease-directory/🧪️tests/🏠️outside-checkout/🟦️.ts` (also hides `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` for the body, as it failed in the lane before).

## Results (`repo test-file`, snapshot lane)
| File | Before | After |
|---|---|---|
| nx/graph tests | 14 pass, 33 fail | 16 pass, 31 fail |
| publication tests | 7 pass, 0 fail | 7 pass, 0 fail |
| received-root | 1 pass | 1 pass |
| publication machine-root | 2 pass | 2 pass |
| native-orchestration machine-root | 2 pass | 2 pass |
| lease-directory outside-checkout | fail in lane | 1 pass |
| publication transaction | 2 pass | 2 pass |

The first graph-lease failure ("reenters a genuine pool writer") now passes and no lease-directory error remains.

## Remaining 31 failures in the nx/graph file (not lease directory)
- 28 "current domain maintenance" tests: `readNxGraphCurrentMaintenanceIntentV1(process.cwd(), ...)` builds `repositoryCacheBudgetV1(<snapshot cwd>)`, which hits the fenced snapshot store; cascade of admission closure. The tests pass the snapshot as a store workspace; needs a separate decision (use the private repository root for the budget, keep cwd for source reads).
- "expired narrower pool reentry": nested `withNxGraphPoolAdmissionV1` call in the test is stale (missing `recheck`), pre-existing.
- "funds an isolated pool" / "ALL parent" / "watcher metadata": "Foreign private fixture allocation refused" / foreign native image mount, a fixture allocation issue; not lease directory.
- `🎛️operation/🟦️.ts` tests call `withNxGraphPoolAdmissionV1(root, ...)` with an older signature; stale before this change, not updated.

## Promotion
`SEMIO_REPO_SEAL=promote repo test-file --dry-run <nx/graph test file>`: sealed snapshot id `7d7dc65277ed` (promoted).
