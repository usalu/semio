# Native caller store resolves against the snapshot root

## Root cause
`NativeScript.run` (native-orchestration `🟦️.ts`, owner-command path) called `repositoryCargoPreparationStorageV1(this.repoRoot)`. `repoRoot` is the caller workspace, which for a command born in a frozen snapshot is the snapshot (`~/.l/3f08/s/repo-N`). Stores, receipts and leases belong to `originalRoot`, so the store path was derived for the snapshot checkout and the test-store fence refused it ("A test reached the live repository store of the checkout .../s/repo-2"). The test also built the capabilities with no `originalRoot` and ran `NativeScript` straight from the snapshot cwd.

## Changes
- `⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts` line 72: `repositoryCargoPreparationStorageV1(this.originalRoot, original.codeRoot)` (store under the original, executable from the issued code root, matching `withRepositoryCargoPreparationV1`).
- `⚡️caching/📦️artifacts/🦀️rust/🟦️.ts` (`BuildScript`/`CheckScript`... preparation at line 56) and `🏗️build/📜️script.ts` line 49: `repositoryCargoPreparationStorageV1(this.originalRoot, this.implementationRoot)`.
- `💻️client/🔌️mcp/📥️installation/🟦️.ts` line 61: `repositoryLeaseDirectoryV1(this.originalRoot)`.
- Test `nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts`: owner-handoff capabilities now carry `originalRoot`, a fresh OS temp directory removed in `finally`. The artifact directory sits inside the fenced live `.cache`, and `privateRepositoryWorkspaceV1()` failed at retirement with `root-capability-refused ... outside` in the `bootstrap-processes` suite, so a temp dir is the working fixture.

## Uncertain (not changed; still pass `this.repoRoot`/`this.root` into store resolution)
- native-orchestration `🟦️.ts` line 37: `withRepositoryCompilerLaneV1/StoreV1(this.repoRoot, ...)` and `withRepositoryCargoInputsV1({workspace:this.repoRoot})`: store root and workspace share one argument, needs a split API.
- `🎛️commands/🧪️test/🟦️.ts:54` `repositoryCargoPreparationStorageV1(this.root)`.
- `🧹️pruning/🏪️budget/📜️script.ts:27,30` and `🧹️pruning/📋️orchestration/🟦️.ts:45,49`: `machinePathV1(this.repoRoot, ".cache/b/l/m/data")`.
- `🧼️workspace-cleanup/🎮️command/🟦️.ts:121`, `🖥️server/🎛️coordinator/🏗️builder/🛤️task-routes/🟦️.ts:31,43`: store opened on `this.repoRoot`.
- `withRepositoryCargoPreparationV1(workspace, ...)` uses `workspace` for both store and the caller-phase check.
- Other callers of `repositoryCargoPreparationStorageV1(process.cwd()|root)` in `⚡️caching/🚦️ci/🟦️.ts`, `🚀️bootstrap/🛠️tools/🧰️native/🔌️port/🟦️.ts`.

## Verification
`repo test-file` on the native-caller test: 17 pass, 1 fail. The store-fence failure is gone. The remaining failure is `original Nx launch issues authority ...` with `ReferenceError: closeLingeringNxPipesV1 is not defined` (another agent's in-flight edit, untouched). Tests next to the rust, build, mcp installation edits were not run (capacity queue ~5 min per file).

## Resolution
Rule applied: stores, receipts, leases and cache partitions resolve against `this.originalRoot`; code against `this.implementationRoot`; workspace reads (manifests, cwd, sources) stay on `this.repoRoot`. `sameCallerCheckoutV1` accepts both the snapshot root and the original, so passing `originalRoot` as the `workspace` of store APIs keeps the caller-phase checks valid.

Decisions (paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/`, under `📚️library/` unless noted):
- `⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts` `CargoRelayScript`: `withRepositoryCompilerLaneV1/StoreV1` take `this.originalRoot`; `withRepositoryCargoInputsV1`, `repositoryCargoNetworkV1` and the build policy keep `this.repoRoot` (they receive the store through `store.storage`, so the one conflated argument was split).
- `🎛️commands/🧪️test/🟦️.ts:54`: `repositoryCargoPreparationStorageV1(this.originalRoot,this.implementationRoot)`; the preparation workspace stays `this.root`.
- `⚡️caching/🧹️pruning/🏪️budget/📜️script.ts` and `📋️orchestration/🟦️.ts`: every use is store maintenance, so all `this.repoRoot` became `this.originalRoot` (including `machinePathV1(...,".cache/b/l/m/data")`).
- `🧼️workspace-cleanup/🎮️command/🟦️.ts:120-121`: presence census, writer store and retirement share one `workspace` frame, all moved to `this.originalRoot`.
- `🖥️server/🎛️coordinator/🏗️builder/🛤️task-routes/🟦️.ts` (module `🖥️server`, not library): `withRepositoryCacheStoreV1`, `withNextStorageV1` and the `withRepositoryArtifactV1` workspace use `this.originalRoot`; `BuildScript` and the rebuild-tests runner keep `this.repoRoot`.
- `⚡️caching/🚦️ci/🟦️.ts`: both `process.cwd()` callers now `repositoryCargoPreparationStorageV1(this.originalRoot,this.implementationRoot)`.
- `🚀️bootstrap/🛠️tools/🧰️native/🔌️port/🟦️.ts`: unchanged; it takes `workspace` from its callers (which also derive tool partitions from it), so the decision belongs at the caller.
- `withRepositoryCargoPreparationV1(workspace,...)`: unchanged; callers pass the root accepted by `sameCallerCheckoutV1`.
- Not touched: `withRepositoryCompilerStoreV1` derives its storage host from the issued `repositoryRoot` and `workspace`; callers that pass `originalRoot` get the original host.

Tests: `closeLingeringNxPipesV1` was imported in `🚀️bootstrap/📜️script.ts` by now; the native-caller test harness builds `launch` through `new Function` and lacked the binding and a `once` on the fake child: both added. Stale mocks updated: `🧼️workspace-cleanup` test (originalRoot, workspaceCallerV1), pruning budget test (`originalRoot` getter), test-body harness (`sameCallerCheckoutV1`, `originalRoot`, `implementationRoot`).

Results (repo test-file): native-caller 18/18 pass; pruning budget pass; workspace-cleanup command pass; native-orchestration `📐️grant` pass; `💻️client/🔌️mcp/📥️installation` pass. Still failing, unrelated to this change: native-orchestration `📬️test-body` (9 failing, harness drift: missing `createRenewableIssuedResourceControlV1`, `readNativeCallerAuthorityV1`, `requireIssuedResourceControlInvocationV1`, `synchronize` router registration, ...); `🏗️build/🧪️tests` "workspace build entry loads without the audit monolith" (bundle pulls `⚖️laws/🔬️interactivity-audit/🗂️files` via the new `issueRepositoryScriptProviders` import in `🏗️build/📜️script.ts`). `🚦️ci` baseline-command test has no runner rule (not runnable).

## Follow-up
Build entry (`🏗️build/🧪️tests/🟦️.ts`, "loads without the audit monolith"): not `issueRepositoryScriptProvidersV1`. The bundle reached `⚖️laws/🔬️interactivity-audit/🗂️files` through `🏗️build/📜️script.ts` -> (dynamic) `⚡️caching/📦️artifacts/🏗️native-build` -> `🏃️process/🦀️cargo/🚪️launcher` -> (dynamic) `🏗️build/📸️snapshot` -> (dynamic) `🔬️test-file` -> `🧪️test/🗂️taxonomy` -> `📦️packages/🟦️typescript/📇️inventory` -> `🔍️discovery/📖️source-access/🦀️rust-evidence` -> audit files (esbuild bundles dynamic imports too). Cut at the only edge that was a layering inversion: the generic Rust evidence reader imported four audit file constants. Their literals now live in `rust-evidence` (`POLICY_RUST_SHELL_SOURCE_FILE`, `POLICY_RUST_UI_RECONCILE_FILE`, `..._CURSOR_FILE`, `..._PRIMITIVES_FILE`) and the audit `🗂️files` module aliases them (`INTERACTIVITY_AUDIT_*_FILE = POLICY_RUST_*`), so discovery no longer depends on the audit and there is no cycle. Result: 5/5 pass.

Native-orchestration `📬️test-body` harness: the drift was larger than missing bindings.
- Added `moduleBindingsV1` (derives bindings from the real module's value imports) for the NativeScript and relay evaluations; the adapter, fresh-consumer and Nx evaluations use the existing `loadProductFunctionsV1` (transitive helpers + real imports; a moved name fails at load). Only issuance-gated ports and physical ports are stubbed, as in the sibling `⏱️observation` tests.
- Nx inference: `projectWithDefaults` is now an async component (`🧱️project-assembly`); evaluated through `loadProductFunctionsV1` + `wire(registry)`. Fixture `level-sibling` declared `bun ...`, which the product now refuses (`repo` only): fixture command changed to `repo`; expected command compares the quoted token form.
- Consume harness: `runRepositoryCargoTests(packages,cwd,invocation,...)`, ports `cargoPackageSelectionsNearV1`, `runRepositoryCargoTestsV1`.
- Adapters: `spawn` is `startToolV1`; preparation storage is the private-repository store (`privateRepositoryWorkspaceV1("store")`) not `SEMIO_CARGO_PREPARATION_STORAGE`; fresh budget is `fixed()` ceiling plus `deadline`; fresh evidence root must sit in a generated dir (`🗑️generated`); router test expects `BoundedSynchronizeScript`.

Verification (repo test-file): `🏗️build/🧪️tests` 5/5 pass. `📬️test-body` 8/9 pass (typed owner transport, Nx inference, 3 Cargo adapters, fresh Hub consumers, owner schema, router). Open: "current Cargo relay physical authority retains cancellation through publication". After porting it to the new operation shape (issued control, native storage reservation port, `startToolV1`, private lease store, progress sink `cargoProvenanceConsoleSinkV1`), both published rows pass; the `physical-read-cancelled` row still ends with an unhandled "Current observation cancelled" rejection from `physicalFileObservationV1` that bun attributes to the test (plus an "(unnamed)" failure). The awaited rejection itself is the expected `OriginalAdmissionClosed`; the leaked second rejection looks like a floating promise in the provenance read path after SIGINT, i.e. a product lifecycle question rather than harness drift. Direct `bun test` cannot run this test (needs the runner's parent invocation).
