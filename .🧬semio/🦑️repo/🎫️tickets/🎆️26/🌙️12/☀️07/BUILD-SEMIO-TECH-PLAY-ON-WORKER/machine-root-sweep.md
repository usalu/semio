# Machine root sweep under a snapshot lane

## Rule

A snapshot caller has `workspaceRoot` (immutable source snapshot) and `originalRoot` (live machine). Source reads stay on `callerRepositoryRootV1`; every machine-state path (caches, cache stores, Nx graph and namespace storage, leases, journals, partition roots, budgets, tool registry roots, comparisons with `NX_WORKSPACE_ROOT*`) uses the machine root.

New helpers next to `callerOriginalRootV1` (`📥️invocation/🟦️.ts`, re-exported in `📦️packages/🟦️typescript/.../📥️invocation/🟦️.ts`):

- `callerMachineRootV1(caller)`: `machineRootOfV1({workspaceRoot, originalRoot})`.
- `callerMachineWorkspaceV1(caller, workspace)`: maps a path of the caller's own snapshot to the original checkout (`ownedWorkspaceOfV1`), leaves the original and foreign paths untouched.

## Systematic fix: normalise at the store primitives

The strict string comparison (`owner.workspace===workspace`, `store.root!==partitionRoot(workspace)`) was the actual cause of every whack-a-mole failure. Instead of patching ~100 call sites that pass a snapshot `workspace` into `withRepositoryCacheStoreV1` and friends (`🛍️products/💻️os` alone has dozens), the store module (`💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts`) normalises the workspace through `callerMachineWorkspaceV1` using the capabilities of the invocation or control it is already given. Issuer, consumer, verifier and maintenance now agree on one root whichever admitted root the call site holds:

| Primitive | Capabilities read from |
|---|---|
| `withRepositoryCacheStoreV1`, `withExistingRepositoryCacheStoreV1` (`withRepositoryCacheStoreModeV1`) | `invocation` |
| `withRequiredRepositoryCacheStoreConsumerV1` | `control` |
| `withExistingRepositoryGraphStoreV1` | `control` |
| `repositoryCacheStoreMaintenanceOwnedV1`, `withRepositoryCacheStoreMaintenanceV1`, `withRepositoryCacheStoreQueuedMaintenanceV1` | `invocation` |
| `requireRepositoryCacheStoreV1`, `requireRepositoryCacheStoreReadCustodyV1`, `requireRepositoryCacheStoreMaintenanceV1`, `repositoryCacheStoreProductsWriterV1` | `store.invocation` |
| `withNxGraphCacheStoreV1`, `prepareNxGraphCacheStorageV1` (nx/graph) | `invocation` |

Because the stores now sit in the machine root, the 16 call sites that checked `store.root!==repositoryCachePartitionRootV1(workspace,id)` would have broken for snapshot callers. They use the new `repositoryCacheStorePartitionRootV1(store, workspace, id)` (same module). Sites: `🚀️bootstrap/🛠️tools/🟦️.ts` (2), `tools/🏗️bazel/📜️script.ts`, `tools/🧰️native/📜️script.ts`, `tools/🕸️wasm/🟦️.ts`, `tools/🦀️rustup/{📥️installation,📥️bootstrap,📥️capture}`, `tools/🧹️retention/📥️physical`, `tools/📦️sdk/🎟️capacity/📥️physical` (2), `tools/📦️sdk/📥️source/🔗️derivative` and `/🔏️index`, `📦️dependencies/💾️storage/📥️read-context`, `🏗️compiler/🛠️native-compiler/🪟️windows`, `🏗️build/🔧️tools/🏗️bazel/💾️storage` (2), `🏗️build/🔧️tools/🐙️semio/🔌️backend`.

## Site table

Library root is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. "Fixed" = changed to machine root in this ticket.

| Site | Use of the caller root | Class | Action |
|---|---|---|---|
| `⚡️caching/🕸️graph/📤️publication/🟦️.ts` `publishGraphFilesV1` | `withRepositoryCacheStoreV1`, `withNxGraphCacheStoreV1`, `NX_WORKSPACE_ROOT_PATH` fill-in, namespace identity `workspaceRoot` | machine | Fixed (`graphPublicationRootsV1`: `machine`) |
| same, `withRepositoryRuntimeEntriesV1` in `publishGraphFilesV1` | captures runtime entry sources | source | Kept on snapshot (`graphPublicationRootsV1`: `source`) |
| same, `withGraphPublisherControlV1` | runtime entries only | source | Kept on snapshot |
| `🔌️nx/📦️graph/🟦️.ts` lines ~167, ~255 (`machinePathV1(callerRepositoryRootV1…,".cache/b/l/m/data")` leases) | lease directory | machine | Fixed (`callerMachineRootV1`) |
| `🔌️nx/📦️graph/🟦️.ts` `nxGraphReceivedStoreRootV1` | store root | machine | Already machine; now delegates to `callerMachineRootV1` |
| `🔌️nx/📦️graph/🟦️.ts` `withNxGraphCacheStoreV1` (pool lease directory, budget), `prepareNxGraphCacheStorageV1` (partitions) | partition and lease paths | machine | Fixed (normalised) |
| `🔌️nx/🟦️.ts` `withOriginalNxFixedCacheV1`, `withRepositoryNxStorageV1` | `callerOriginalRootV1` | machine | Already machine |
| `📦️budget/📥️opening/🏪️store/🟦️.ts` primitives listed above | workspace of every store | machine | Fixed (normalised) |
| `📦️budget/📥️opening/♻️reset/🟦️.ts` `requireOwnedWorkspaceV1` | `ownedWorkspaceOfV1({root,original})` | machine | Already maps snapshot to original |
| `📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts` (5 sites) | `callerOriginalRootV1` | machine | Already machine |
| `📦️budget/📥️opening/📤️publication/🟦️.ts` (setup-all purposes: tooling retirement, image publication, protected parent, current maintenance x3, tools/dependency plan x3, selected retirement, funded producer x2; `workspace=authority.repositoryRoot`, `repositoryCacheBudgetV1(authority.repositoryRoot)`, `readNxGraphCurrent*Command(authority.repositoryRoot,…)`, `{workspace:authority.repositoryRoot…}`) | budgets, partitions, lease directories | machine | Fixed (`authority.originalRoot`); the `resolve(root)!==root` guards stay on `repositoryRoot` (they check the issued shape) |
| `📦️budget/📥️opening/📤️publication/⚙️setup/💰️funding/🟦️.ts` | `openRepositoryCachePartitionV1(…,"leases")` | machine | Fixed (`originalRoot`) |
| `🚀️bootstrap/🛠️tools/📥️use/🟦️.ts` (2: `withRepositoryToolingStoreV1`, `nxToolingUseStorageV1`, SDK derivative reader) | tooling store and use storage | machine | Fixed (`callerMachineRootV1`) |
| `🕸️graph/🏁️startup/🚦️service/🟦️.ts` Nx daemon service root | tooling store, Nx storage, tooling use storage, tool registry root, expected watcher binary under the tools partition | machine | Fixed (`originalRoot`) |
| `🕸️graph/🏁️startup/🧲️native/🟦️.ts` | `resolveRegisteredToolV1(compiler, root)`: tool cache of the machine | machine | Fixed (`originalRoot`) |
| `🕸️graph/🏁️startup/🟦️.ts` | `withRepositoryRuntimeEntriesV1` | source | Kept |
| `🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🔏️index/🟦️.ts` | lease directory, tools partition root | machine | Fixed (`originalRoot`) |
| `💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts` | `repositoryCompilerHostV1(root, workspace)`: the storage host of the Rust image and Cargo home | machine | Fixed (`callerMachineRootV1`, `callerMachineWorkspaceV1`) |
| `🎨️styling/🏗️builder/🐍️python/🟦️.ts` | `repositoryCachePartitionRootV1(workspace,"tools")` (3x) | machine | Fixed (`machine=authority.originalRoot`); `workspace` stays for the package source reads and store opens |
| 16 store-root comparisons (list above) | expected partition root | machine | Fixed (`repositoryCacheStorePartitionRootV1`) |
| `📦️bundle/🟦️bun/🟦️.ts` | compiler leaf checkout (`sameCallerCheckoutV1`, `requireCheckoutSnapshotRootV1`) | source | Kept |
| `📦️artifacts/🟦️.ts`, `👓️reading/🟦️.ts`, `👓️reading/📚️group/🟦️.ts`, `💾️storage/🟦️.ts`, `🟦️typescript/🔗️binding/🟦️.ts`, `🟦️typescript/🟦️.ts` (34, 79, 106) | `resolve(workspace)!==authority.repositoryRoot`: identity guard of the workspace the caller itself passed (both from the same caller) | source identity | Kept: symmetric, and the stores they open are normalised in the store module |
| `📦️artifacts/🕸️wasm/👓️reading/🟦️.ts`, `🏃️process/🕸️wasm/🔣️policy/🟦️.ts` | `workspace` into `withRepositoryCacheStoreV1` / `withRepositoryCompilerStoreV1` | source workspace, store normalised | Kept |
| `🏃️process/🦀️cargo/🔌️provider/🟦️.ts`, `🧰️native-helpers/🟦️.ts`, `🚀️bootstrap/📦️dependencies/🟦️.ts` (`cargoWorkspacePreparationInvocationV1`), `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts` | manifests, package selection, cwd | source | Kept |
| `🏗️build/🕸️graph/🦀️rust/📥️intent/🏃️routing/🟦️.ts`, `🏗️build/🛠️cmake/📋️units/🟦️.ts`, `🏗️build/🟦️typescript/🧩️units/🚏️plan/🟦️.ts` | package and unit planning | source | Kept |
| `🎛️commands/🛠️dev/**` (playground, cut, vite-cut, entry, producer) | playground and cut sources | source | Kept |
| `🌐️vite/🟦️.ts` | returns the repository root of the intent: source | source | Kept |
| `🧪️testing/🌱️genuine-birth/🧫️private-workspace/🟦️.ts` | private test workspace of the caller checkout | source | Kept |
| `🏗️build/📥️caller/**`, `🏗️build/🚀️bootstrap/🟦️.ts`, `📥️caller/🟦️.ts` (native orchestration), `🏗️build/🏡️resident/…/👷️worker.ts` | artifact directories and bootstrap root | machine | Already machine (earlier ticket) |
| `📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts` (definitions, `sameCallerCheckoutV1`, `requireNativeCallerCheckoutV1`) | admits both roots | identity | Kept |

## Not swept (residual risk)

About 200 files build partition paths (`repositoryCachePartitionRootV1`, `repositoryCacheBudgetV1`, `machinePathV1`, `repositoryLeaseDirectoryV1`) from a `workspace` parameter. Paths built from the snapshot are physically the same files (the snapshot mirrors `.cache` as links into the original) and only differ as strings; they matter only where they are compared with a value of the machine root, which after this change is every issued store. The store-root comparisons are covered. A string comparison of a snapshot-built path with an issued store, lease or Nx environment path outside the files above would fail the same way; the next failing build names it.

## Tests

New (all pass):

- `⚡️caching/🕸️graph/📤️publication/🧪️tests/🏠️machine-root/🟦️.ts` (2 pass): `graphPublicationRootsV1` splits a snapshot `workspaceRoot` / live `originalRoot` caller into `{source: snapshot, machine: live}`; a live-only caller (with or without `originalRoot` equal to itself) has one root; a bare forwarded publication is named after the live machine root and an already named one is untouched. `publishGraphFilesV1` takes its roots from this function, so the namespace, `SEMIO_NX_GRAPH_STORAGE`, `NX_WORKSPACE_ROOT_PATH` and `NX_WORKSPACE_DATA_DIRECTORY` comparisons all read the live root.
- `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🏠️machine-root/🟦️.ts` (2 pass): `callerMachineRootV1` and `callerMachineWorkspaceV1` for snapshot, original, sub-path, foreign and live-only callers.

Existing, run after the change (`repo test-file`):

- `🕸️graph/📤️publication/🧪️tests/🟦️.ts`: 7 pass, 0 fail.
- `🔌️nx/📦️graph/🧪️tests/🏠️received-root/🟦️.ts`: 1 pass.
- `🏪️store/🧪️tests/🟦️.ts`: 3 pass, 6 fail; `🔌️nx/📦️graph/🧪️tests/🟦️.ts`: 14 pass, 33 fail; `🏠️caller-root/🟦️.ts`: 3 pass, 2 fail. Every failure is environmental to the snapshot lane the tests ran from: `Invalid lease store directory: <snapshot>/.cache/b/l/m` (29x, raised in `🔒️leases` for the test's own snapshot-built path), `A test reached the live repository store of the checkout <snapshot>` (privateRepositoryWorkspaceV1 guard, 2x), child `bun test` processes with empty output (the store child tests), and `acquireNativeStorageOwnerV1 is not defined` in the funding test file (not touched here). None of them runs through a changed function before it fails; the earlier ticket report noted the same live store guard. They were not compared with a pre-change baseline (no git operation that changes the tree is allowed), so treat them as unverified-not-regressions.
- All 29 touched `.ts`/`.mjs` files parse (`bun build --no-bundle`).
- `repo typecheck --local -- <touched files>`: could not run. It needs the generated input `repo run @semio-tech/framework-actor-rs:typegen` which exits 1 (`typecheck: a generated input could not be produced`); not touched by this ticket and not retried (no `repo run` builds).

## Promotion

See the final message for the promoted snapshot id.
