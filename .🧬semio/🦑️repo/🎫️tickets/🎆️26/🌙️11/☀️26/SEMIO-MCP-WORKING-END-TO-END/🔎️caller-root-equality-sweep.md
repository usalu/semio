# 🔎️ Caller Root Equality Sweep (snapshot vs original)

## Symptom

`repo run @semio-tech/s-dev-composition:generate:prototype` failed with `Original Cargo network grant belongs to another workspace` at `repositoryCargoNetworkV1` (`🏃️process/🦀️cargo/📥️dependencies/🟦️.ts`): `resolve(authority.repositoryRoot)!==resolve(workspace)`.

## Root cause

Every issued caller records the root of the process that issued it. Inside a command snapshot that root is the snapshot lane (`~/.l/3f08/s/<lane>`); the original checkout is only named by the optional issued `originalRoot` (earlier fix, `🔎️owned-workspace-snapshot-env.md`). Stores, caches and requests carry the original checkout. About 70 call sites compared the caller's root with such a path by strict string equality (`authority.repositoryRoot!==workspace`, `resolve(caps.workspaceRoot)!==resolve(root)`, `callerRepositoryRootV1(c)!==root`, `workerData.root`, `context.repoRoot`), so each one refused the original (or the snapshot) as "another workspace". There was no shared law, so each earlier fix patched one site (`nativeCallerPhaseV1`, `requireOwnedWorkspaceV1`, graph read, provider paths) and the class kept recurring.

## The one law

`🧊️frozen-origin` (`⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/`):

- `🟨️.mjs` (+ `🟨️.d.mts`, so mjs and ts callers share one implementation): `sameCheckoutRootsV1({root,original},path)` is true iff `resolve(path)` equals the caller's repository root (snapshot or live) or the original checkout. Identity, not containment: below-root paths, parents, sibling-with-same-prefix and foreign checkouts are refused. `sameWorkspaceCheckoutV1(caller,path)` is the same law for an already validated record `{workspaceRoot, originalRoot?}` (raw capability shapes, mjs).
- `invocation/🟦️.ts`: `sameCallerCheckoutV1(capabilities,path)` reads root and original from the issued capabilities (`callerRepositoryRootV1`, `callerOriginalRootV1`), never from `process.env`. Re-exported by the public facades `📦️packages/🟦️typescript/📦️artifacts/🟦️.ts` and `…/📋️native-orchestration/📥️invocation/🟦️.ts` (which also now exports `callerOriginalRootV1`).
- Not accepted on purpose: `sourceRoot` (a pinned build source snapshot; sites compare it to the root to detect pinning) and `codeRoot` (for private workspaces it is the defining checkout, not the repository). The overlay worker's code-root check uses `sameCheckoutRootsV1({root: codeRoot, original: callerOriginalRootV1})`.
- Containment with mapping (`ownedWorkspaceOfV1`, reset module) stays as the earlier, complementary law for "below the checkout"; the decision which physical root to use (snapshot for reads, original for stores) stays at each call site (`workspace=authority.repositoryRoot` assignments were reviewed and left; they pick, they do not compare).

## Sites changed (all equality checks caller root vs workspace/root/cwd)

`LIB` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

Authority checks (`authority.repositoryRoot` and `phase.authority.repositoryRoot` vs a path; replaced with `sameCallerCheckoutV1(authority.original, path)`):
LIB `🏃️process/🦀️cargo/📥️dependencies` (the reported site), `🏃️process/🦀️cargo/📦️acquisition/🎟️issuer`, `🏃️process/🦀️cargo/🏃️execution` (`requireRepositoryCargoExecutionV1`), `⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state`, `…/📥️descriptor/🎯️selection`, `⚡️caching/📦️bundle` and `🟦️bun`, `⚡️caching/🌐️vite`, `⚡️caching/🚀️bootstrap/📦️dependencies` (batch control), `…/🛠️tools/📦️sdk/📥️source/📥️acquisition`, `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration`, `⚡️caching/📦️artifacts/🏗️native-build` (2), `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation` (`nativeCallerPhaseV1`, the known sibling), `…/📋️native-orchestration/🟦️.ts` (owner command), `🏗️build/🟦️typescript` and `…/🧩️units/🔌️repository`, `🏗️build/🕸️graph/🦀️rust`, `🏗️build/🛠️cmake/🏃️execution`, `🎛️commands/🛠️dev/🎮️playground/🕸️lazy/🏭️puzzle`, `🧪️testing/🌐️browser/🧰️preparation`, `🧪️testing/🧫️private-repository/🪦️retirement`; `⚡️caching/🕸️graph/🏁️startup/🚦️service` (handoff binding and the daemon worker loan, the latter through the service-capability shape).
OS: `🔌️plugin/🖨️describe/🛠️emitter` (5), `🔌️plugin/🖨️describe/🏭️fresh-component`, `🔌️plugin/🏗️build/🧩️driver-stages` (4), `🔌️plugin/🏗️build/📦️materialization`, `🔌️plugin/🏪️store/📦️packaging`, `🔌️plugin/📦️model`, `…/👓️reading`, `…/⚖️comparison`, `🔌️plugin/🌐️browser-bundle/…/🚀️commands` and `…/🦀️native-transpile`, `🔌️plugin/📇️registry/🎮️playground/🧭️session` and `…/👓️reading`, `🧑‍💻dev/🚚️distribution/🏗️compiler` and `…/📥️capture`, `🧑‍💻dev/♻️activation/📸️prepared`, `♾️infinite/🔤️fonts/📸️prepared`, `🌉️mcp/📡️stdio/📦️component-models`, `🌉️mcp/📡️stdio/🏗️staging`, `📺️renderer/…/⌨️native-entrypoint/📦️modules`; `🛍️products/📓️print/📦️artifacts/🎛️operation`.

Capability-based checks (capabilities or `callerRepositoryRootV1` vs `root`/`workspace`):
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts` (6 entry points, `context.repoRoot`)
- `…/🏪️store/📇️format` (Graph format owner), `⚡️caching/🚀️bootstrap/📥️admission/💾️storage`, `…/📦️dependencies/💾️storage` and `…/📥️read-context` (raw `workspaceRoot` casts)
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx` (watched workspace; the storage root is now `callerOriginalRootV1`)
- `🏗️build/🏡️resident/…/🛡️overlay/👷️worker.ts` (root and code root vs `workerData.root`) and `…/🔍️backend`
- `🏃️process/🦀️cargo/🏃️execution` owner capabilities.

Raw caller records (`sameWorkspaceCheckoutV1`): `🏗️build/📥️caller/🟦️.ts` (2), `…/🛰️service`, `…/🪪️owned`, `…/📤️orchestration/🟨️.mjs`, `🏗️build/🔧️tools/🧶️nx/📨️envelope/🟦️.ts` (2), `🏗️build/🧭️invocation/🟦️.ts`, `⚡️caching/📦️artifacts/📋️native-orchestration/📥️caller` (2), `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟨️.mjs`, `⚡️caching/🕸️graph/🔏️seal/🎯️selection/🔌️sdk`, `🎛️commands/🛠️dev/📸️cut` and `…/🎮️playground/📸️prepared`.

## Reviewed and deliberately unchanged

- `resolve(authority.repositoryRoot)!==authority.repositoryRoot` (11 sites in `📤️publication`): absolute-path self checks, not caller vs workspace.
- `🏗️build/📥️caller/🟦️.ts` `readBuildAuthoringCapabilitiesV1` (`declared.workspaceRoot` vs the issuer's own root): both sides come from the same issuer.
- `🧪️testing/🌱️genuine-birth/🧫️private-workspace`: `codeRoot`/repository roots of a private defining checkout, not a snapshot pair.
- Journal worker envelope `payload.workspaceRoot !== options.root`, Nx graph namespace `workspaceRoot` registry, `sourceRoot` pin detection (`authority.sourceRoot!==repoRoot`, `options.sourceRoot`): different identities.
- Rust: `🔨️modules/📁️filesystem/📝️workspace/🎮️management/🦀️.rs` ("Recovery belongs to another workspace") compares a path with the workspace's own root, no issued caller; no other Rust site compares an issued root. Go and other languages were not part of the sweep.
- `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json` still forbids `originalRoot` (additionalProperties false): tool-less native callers therefore never carry it and the law degrades to equality there. If an Nx plugin caller is ever issued inside a snapshot without `tool`, add the optional property there.

## Tests

Fixture-driven in `📥️invocation/🧊️frozen-origin/🧪️tests/` (`🔣️.json` section `checkout`, independent Python oracle `🐍️.py` over path components, `🟦️.ts`): 12 rows covering live caller (own root, foreign, unrelated snapshot, below, parent), snapshot caller (own snapshot, original, below original, below snapshot, foreign, same-prefix sibling, parent). Two tests: the law over issued capabilities (also with a trailing separator and with no snapshot variables in the process environment) and the real `createNativeBuildCallerCapabilitiesV1` caller issued with a receipt, read through `readNativeCallerAuthorityV1(...).original` (the shape `repositoryCargoNetworkV1` uses).

Run script: `caller-root-equality-tests.sh` (outputs in `🗑️generated/caller-root-test*.txt`, delete when done).

## Results

See the end of this file.

### Test results (`repo test-file`, background, three batches)

| file | result |
|---|---|
| `📥️invocation/🧊️frozen-origin/🧪️tests/🟦️.ts` (new `checkout` rows, native build caller test) | passed, 5 pass, 0 fail |
| `📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts` | passed, 4 pass, 0 fail |
| `🏗️build/📥️caller/🧪️tests/🧷️capabilities/🟦️.ts` | passed, 2 pass |
| `🏗️build/📥️caller/🧪️tests/🚪️door/🟦️.ts` | passed, 3 pass |
| `🏗️build/📥️caller/🧪️tests/📍️operation/🟦️.ts` | passed, 3 pass |
| `🏗️build/🔧️tools/🧶️nx/📨️envelope/🧪️tests/🟦️.ts` | passed, 2 pass |
| `…/🛡️overlay/🧪️tests/🟦️.ts` and `…/🔍️backend/🧪️tests/🟦️.ts` | passed |
| `♻️reset/🧪️tests/🟦️.ts` | passed, 13 pass |
| `🏗️build/🧭️invocation/🧪️tests/🟦️.ts` | passed, 9 pass |
| `🏗️build/📥️caller/🧪️tests/📥️birth/🟦️.ts` | 13 pass, 2 fail: "parser source progress is paced while genuine checkpoint cancellation remains immediate" (parser progress pacing; none of the touched code) |
| `🏃️process/🦀️cargo/📥️dependencies/🧪️tests/✍️writer/🟦️.ts` | fails (`afterWriter`/`leaseBeforeCompile` false): a structure test over `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts`, which carries another agent's uncommitted 82-line edit; my change to the dependencies module is the single comparison in `repositoryCargoNetworkV1` |

Early runs were blocked by other agents' broken edits (`[edit-health]` waits) and by an in-flight `uploadBlobSizeV1` export change in `🦀️cargo/🗃️unit-cache/🛰️fleet`; they were rerun. Not run: the Nx plugin arguments tests (another agent's broken test edit blocked the tree check), and no `repo run` build, so the end-to-end `generate:prototype` was not re-executed.

## Native caller originalRoot

Reproducers: `🗑️generated/gw-component-build28.txt` (`buildNativeTranspileV1`, "Actual native transpile workspace required") and `catalog-generate10.txt` (`repositoryCargoNetworkV1`, "Original Cargo network grant belongs to another workspace"). Both run `sameCallerCheckoutV1(authority.original, workspace)`.

### Root cause (from the code, no probe needed)

Inside a command snapshot `authority.repositoryRoot` is the snapshot lane, `workspace` is the original checkout, and `originalRoot` was lost: the law then reduces to strict equality and refuses. It was dropped at four points of the chain `repo` caller -> Nx child caller -> Nx plugin -> native owner:

1. `📤️arguments/🧬️schema/📥️native-caller.json` (closed, `additionalProperties:false`) had no `originalRoot`; a caller that carried one was refused ("Original Nx native authority refused"), so the issuer could not name it.
2. `createNativeNxCallerCapabilitiesV1` (the issuer of that schema's callers) never read the snapshot receipt.
3. `projectOwnedNxProcessEnvelopeV1` (`🧶️nx/📨️envelope`) rebuilt the Nx child caller from the `repo` caller as `{workspaceRoot, codeRoot, arguments, ...}` and dropped `originalRoot`.
4. `issueNativeOwnerInvocationV1` (Nx plugin) issued the native owner capabilities with `repositoryRoot: context.root` and no original; the owner schema (`📥️invocation/🧬️schema/🔣️.json`, closed) had no `originalRoot` either. This is the owner-command path of the second reproducer.

### Fix

- Schemas: optional `originalRoot` in `📥️native-caller.json` and in the native owner capability schema.
- Issuers: `createNativeNxCallerCapabilitiesV1` names it from the verified receipt of its own environment (`frozenOriginOfV1`, only when the root is inside the snapshot and differs from it), exactly as `createNativeBuildCallerCapabilitiesV1`; `projectOwnedNxProcessEnvelopeV1` carries the `repo` caller's `originalRoot` into the Nx child caller; `issueNativeOwnerInvocationV1` carries the caller's `originalRoot` (else the receipt of its environment) into the owner capabilities.
- `frozenOriginOfV1` moved to `🧊️frozen-origin/🟨️.mjs` (+ `.d.mts`, re-exported by `🟦️.ts`) so the mjs Nx plugin issuer shares the one implementation.
- `readNativeCallerAuthorityV1` now exposes `originalRoot` for both roles (`build-orchestration` and `native-owner-command`); the declared value must be an absolute path (helper `declaredOriginalRootV1`, no recursion through `callerRepositoryRootV1`). `NativeOwnerCapabilities` and `NativeNxCallerCapabilitiesV1` declare the field.

### Other closed schemas reviewed

`🏗️build/🧬️schema/📥️caller.json` and `📥️workspace.json` already allow it and the projections keep it (`projectBuildOrchestrationCapabilitiesV1`, `readBuildAuthoringCapabilitiesV1`, private-workspace spread). The `📥️authoring.json` input is an editor fact that the issuer completes. The Nx daemon `ServiceCapabilities` (`🧬️lifetime`) is issued by the service itself for the birth root that `sameCallerCheckoutV1(original.capabilities, birth.repositoryRoot)` already bound to the original caller, so it is a repository identity, not a snapshot caller; left closed. `🏗️build/📤️arguments/🧬️schema` `workspaceRoot` is an owner command declaration, not a caller.

### Tests

- `🧊️frozen-origin/🧪️tests/🟦️.ts` (new test): fixture rows `originalRootCases` in `📤️arguments/🧪️tests/🧫️fixtures/📥️native-caller.json` (inside a snapshot, live, live beside a foreign receipt; each with expected `originalRoot` and a path -> same map). Each row issues the Nx caller with a real receipt, checks the closed schema with Ajv, reads the authority of the caller and of the native owner capability, and checks `sameCallerCheckoutV1(authority.original, path)` against the fixture and an independent `path.relative` oracle; relative `originalRoot` is refused.
- `🧶️nx/📨️envelope/🧪️tests` (new test, `originalRootCases` in its `🔣️.json`): the Nx child caller keeps `originalRoot`, is closed-schema valid, is accepted in its snapshot and its original, and refused in a foreign checkout or below the original.
- `📤️arguments/🧪️tests/📥️native-caller/🟦️.ts` (new test): the same fixture through the real `executeOwnerArgumentsV1` (plugin issuer), owner schema Ajv admission and the law. Written but not executed (see results).

### Results (`repo test-file`, background)

| file | result |
|---|---|
| `🧊️frozen-origin/🧪️tests/🟦️.ts` | passed, 6 pass (5 existing, 1 new) |
| `🧶️nx/📨️envelope/🧪️tests/🟦️.ts` | passed, 3 pass (new test included) |
| `📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts` | passed, 4 pass |
| `🏗️build/📥️caller/🧪️tests/🧷️capabilities/🟦️.ts` | passed, 2 pass |
| `🏗️build/📥️caller/🛰️service/🧪️tests/🟦️.ts` | passed, 119 pass, 1 skip |
| `📤️arguments/🧪️tests/📥️native-caller/🟦️.ts` | not run: suite `bootstrap-processes` fails before any test (`ENOENT lstat .cache/nx/installation`, the Nx installation of this checkout is missing; unrelated to the change). Needs `repo tools setup` and a rerun. |

No `repo run` build was executed, so the end-to-end `generate:prototype` and `component:prototype` still have to be rerun. Script: `native-caller-original-root-tests.sh`. The envelope fixture was reserialized with standard JSON formatting (same content).

### Native caller originalRoot, second pass (build 28/29, catalog 10/11)

Evidence: `catalog-generate11.txt` (`repositoryCargoNetworkV1`, `framework-os-shell-rs:typegen`), `gw-component-build29.txt` (native-transpile, emitter, `framework-plugin-web:support`), `buildRepositoryWasmWebV1` ("Actual declared WASM producer and consumer required").

Actual values, from the code (no `repo run`; the failing stacks are `repo ... native owner-command ... -- repo <script>`, a native owner command issued by the build door): `authority.repositoryRoot` = snapshot lane `~/.l/3f08/s/repo-N` (the receipts `repo-2/3/4.receipt.json` agree: `liveRoot` = the checkout, `snapshotRoot` = the lane), `workspace` = the original checkout, `originalRoot` = absent. The log of that failure could not name them because the refusal text did not; now it does (below).

#### The shared point

`buildTaskEnvironmentV1` (`🏗️build/📥️caller/🟦️.ts`) is the single issuer of the native owner capability for every inferred native command (the native-transpile build, the emitter, typegen, Cargo tasks all run `native owner-command`). It validated the build caller (which carries `originalRoot` since the first sweep) and then rebuilt the owner capability by hand as `{version, buildMode, repositoryRoot: root, codeRoot, ...}` without it; `readNativeOwnerCapabilities` could not have carried it anyway (closed schema, fixed in pass one). This was the "native owner issued by another issuer" the first fix missed. It now copies `originalRoot` from the verified build caller (omitted when it equals `root`).

Not stripped: `SEMIO_SOURCE_SNAPSHOT*` reach the door (`snapshot/🟦️.ts` binds `SEMIO_SOURCE_SNAPSHOT`, `_LIVE_ROOT`, `_RECEIPT`); the issuers that read a receipt (`createNativeBuildCallerCapabilitiesV1`, `readBuildAuthoringCapabilitiesV1`, `createNativeNxCallerCapabilitiesV1`) run in the door or the Nx bootstrap, which have them.

#### Every other issuer / projection audited

- `readBuildAuthoringCapabilitiesV1` took a closed `📥️authoring.json` input that had no `originalRoot`: a neutral child (`projectOwnedBuildChildEnvironmentV1`) whose parent carries one was refused. The property is now allowed; the issuer still overrides it from its own receipt.
- Plain workspace callers `{workspaceRoot: router.repoRoot}` born in a snapshot (`routing/🚪️entrypoint` `runRepoScriptMain`, `🚨️policy/🧭️entrypoints`, the `🧪️test` script router) now use `workspaceCallerV1(root, process.env)` (new in `🧊️frozen-origin/🟨️.mjs`, receipt-verified, `originalRoot` only inside a snapshot).
- `projectBuildOrchestrationCapabilitiesV1`, `issueSelectedNxCallerEnvelopeV1`, `nativeNxChildEnvironmentV1` and the private-workspace owner spread keep it (checked, tested). Adoption (`{workspaceRoot:root}` of a store root), the hermetic Bazel entry and the Nx daemon `ServiceCapabilities` are repository identities, not snapshot callers; unchanged.
- `buildRepositoryWasmWebV1` (`🏃️process/🕸️wasm/🔣️policy`): the declared producer/consumer directory (`options.rsDir`) is now accepted below the caller's repository root or below its original checkout (`owner` is the same relative path either way); reads and the compiler store stay on `authority.repositoryRoot`. Its refusal names the directory, both roots, en and de.
- `📦️typescript` and `🌐️browser-bundle/🦀️native-transpile` call the one law through the new `requireNativeCallerCheckoutV1`.

#### Permanent bilingual refusal

`requireNativeCallerCheckoutV1(authority, workspace, key)` (`⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts`, exported by both public facades) throws `refuseCachingV1("refused", key, {workspace, repositoryRoot, originalRoot})`. New catalog texts (`⚡️caching/📖️texts/🔣️.json`, en and de): `orchestration.cargo-network-workspace-refused` (used by `repositoryCargoNetworkV1`), `orchestration.native-transpile-workspace-refused`, and the existing `orchestration.caller-repository-root-refused` (`nativeCallerPhaseV1`) now also names all three paths.

#### Tests (all run with `repo test-file`; no `repo run`)

- `🏗️build/📥️caller/🧪️tests/🧊️original-root` (new): a build caller issued in a snapshot (real receipt) -> `issueBuildTaskEnvironmentV1` with a native owner command -> owner capability admitted by Ajv, `originalRoot` present, the law over the issued authority against the fixture and a `path.relative` oracle, refusal text in en and de contains workspace, repository root and original root. Passed (72 expects).
- `🏗️build/📥️caller/🧪️tests/🏭️nx-executor` (new, rows `originalRootCases` of the Nx plugin fixture): repo caller in a snapshot -> `projectOwnedNxProcessEnvelopeV1` -> `nativeNxChildEnvironmentV1` (the Nx process birth) keeps `originalRoot` and stays closed-schema valid. Passed (47 expects). The plugin dispatcher `executeOwnerArgumentsV1` itself needs the Nx environment (`NX_CACHE_DIRECTORY`, `.cache/nx/installation`), so it is exercised only by the test in `📤️arguments/🧪️tests/📥️native-caller` (needs `repo tools setup`, not run here).
- `🏃️process/🧭️routing/🚪️entrypoint/🧪️tests` (snapshot-born script names `originalRoot`; isolates the test from the surrounding invocation variables): 5 pass. `⚡️caching/📖️texts/🧪️tests`: 3 pass. `🧶️nx/📨️envelope/🧪️tests` 3 pass, `🧊️frozen-origin` 6 pass, `🛰️service` 119 pass, `🧷️capabilities` 2 pass.
- `🏃️process/🕸️wasm/🔣️policy/🧪️tests`: the structure test of `buildRepositoryWasmWebV1` passes; two Puzzle-registry fixture tests fail on `graph-generate` publisher data (not touched by this change). The WASM producer path itself has no behavioural test (it needs a real compiler store); the law is the same `relative` containment as before, with the original as second base.

Open: rerun `generate:prototype` and `component:prototype`; run the Nx plugin test after `repo tools setup`. Scripts: `native-caller-original-root-tests-2.sh`, `-3.sh`.

### Reverse case: live caller, task workspace is the pinned implementation lane (build 31)

Evidence: `gw-component-build31.txt`, `@semio-tech/os-plugin-native-transpile-rs:build`: `native-transpile-workspace-refused {"workspace":"~/.l/3f08/s/repo","repositoryRoot":"/Users/ueli/Documents/semio","originalRoot":"/Users/ueli/Documents/semio"}`.

Answer: (b), not (a). The caller is correct: the task runs in the live checkout (the issuer `buildTaskEnvironmentV1` gives `repositoryRoot: root`, `SEMIO_WORKSPACE_ROOT: root`, the live root). The script's `workspace` came from `this.repoRoot`, and `ScriptRouter` derives that from the location of the script file (`findWorkspaceRoot(import.meta.dirname)`). The script is loaded from the pinned implementation lane `s/repo` (the `build:implementation-source` pin), so the router named the lane: a code location was used as the data workspace. The law correctly refused it and was not widened.

Fix at the source (`🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts`): `NativeTranspileBuildScript.run` takes the workspace (stores, destination, mode) from the issued caller (`readNativeCallerAuthorityV1(...).repositoryRoot`) and passes `this.repoRoot` only as `sourceRoot` (where the sources are read, the pinned checkout the code runs from). The manifest path is `sourceRoot` + the directory's path inside its own checkout (`relative(findWorkspaceRoot(import.meta.dirname), import.meta.dirname)`), independent of where the module is loaded from. The other caller of the build, `ensureNativeTranspileV1(workspace, …, sourceRoot)`, already passed both.

Regression test `🧪️tests/🟦️.ts` + `🔣️.json` in that folder (passed, 2 tests, 13 expects): the law in both directions (live caller refuses the pinned lane `/lanes/repo`; snapshot caller accepts its lane and original, refuses another lane; `path.relative` oracle; en/de refusal) and a syntax-tree check that the script class passes `caller.repositoryRoot` as workspace and `this.repoRoot` as `sourceRoot`.

Same pattern elsewhere: a script that checks a caller against `this.repoRoot` while running from the pinned lane fails the same way. `♻️reset/📜️script.ts` (`context.repoRoot`) and the `NativeScript` owner command (`sameCallerCheckoutV1(original, this.repoRoot)`) still use the router's root; the owner command passed in build 31 (it runs from the checkout of its caller), the reset script was not part of this failure and is unchanged. Not run: `repo run`.

### Root fix: the router's workspace is the caller's workspace (catalog 14, `repo:generator-inputs`)

Cause: `ScriptRouter.repoRoot` (hence `Script.repoRoot`, `context.repoRoot`, `router.repoRoot`) is `findWorkspaceRoot(script location)`, so a script run from a pinned implementation lane or a snapshot mistook where its code lives for its workspace. The native-transpile refusal (build 31) and the generator receipt refusal ("receipt directory has another owner": `.🧬semio` is a mirror symlink in a lane) are the same defect.

Change (`🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts`, neutral layer):
- `invocationWorkspaceRootV1(capabilities, implementationRoot, environment)`: the caller's `workspaceRoot` / `repositoryRoot` when it is absolute and the issuer's environment (`SEMIO_WORKSPACE_ROOT`) names the same checkout (the caller's root or its `originalRoot`); the implementation root itself otherwise (no caller root, relative root, unverified). Same identity law as `sameCheckoutRootsV1`, which this layer cannot import; docstring says so.
- `ScriptRouter.run` constructs every command with that workspace as `repoRoot`. `Script` gains two protected getters (no constructor change, so the custom constructors keep working): `implementationRoot` (where the code was loaded from; the only root for reading the implementation's own sources) and `originalRoot` (the issued `originalRoot` of a snapshot caller, else `repoRoot`; where stores, receipts and publications live).
- `ScriptRouter.repoRoot` itself stays the location-derived root (born callers, entrypoints, tests keep it).

Uses switched: native-transpile script reduced to the default (`buildNativeTranspileV1(this.repoRoot, …, this.implementationRoot)`, test updated); generator input receipt publishes to `this.originalRoot` (reads stay on `this.repoRoot`); the reset script and the native owner command now compare the caller with the caller's own workspace, so their checks hold without a per-script change.

Tests: `🧭️routing/🧪️tests/🏠️pinned-lane` (new, 9 rows: live, native-owner and snapshot callers in a pinned lane `/lanes/repo`, environment naming the lane or another checkout, absent or relative root, caller root equal to the implementation; asserts `repoRoot`, `implementationRoot`, `originalRoot` and an independent `path.relative` oracle of the verification law) passed; routing suite 50 pass; native-transpile 2 pass; reset 13 pass; entrypoint 5 pass.

Audit status (honest): `repoRoot` appears at about 6000 sites in about 750 files; I did not edit them one by one. The router change makes every `this.repoRoot` / `context.repoRoot` of a script the caller's workspace, which is the right root for the caller checks and the reads. What remains per script is the choice for writes: a script born by a snapshot caller that writes stores or receipts under `.🧬semio` or `.cache` should use `this.originalRoot` (only the generator receipt script was changed here), and a script that reads its own implementation (bundled assets, its sibling Cargo manifests) should use `this.implementationRoot`. Scripts that construct callers at birth still use `router.repoRoot` (`workspaceCallerV1`), which is the location root.

Not run: `repo run`.
