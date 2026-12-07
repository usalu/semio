# Authorizer bundle read from the live tree restarts a whole `repo run`

Design only. Nothing under `🧰️framework` was edited, built or run. The patch `authorizer-snapshot-restart.patch` (same folder) is the ready-to-apply form of section 3; `patch -p1 --dry-run` from the repo root applies it cleanly to the current tree, its tests were not run.

All paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` (short: `LIB`) unless they start with `🧰️framework`.

## 1. What the log says

Log: `🗑️generated/a-MqAP5w/build-browser-plugin.log.err`.

| Log line | Event |
| --- | --- |
| 22 k to 24 k | Run 1: Nx finished 17 tasks, then `plugin:prototype` failed. A completed Cargo unit "consumed bytes that differ from admission" (`history-and-host-event-actions/🦀️.rs`), then "Descriptor emitter sources changed during selection" (`ceilings-and-diagnostics/🦀️.rs`). Exit 75, "Restarting with the current implementation (1 of 6)". |
| 30260 | Run 2, before any Nx task starts, inside tooling provisioning: `🏗️build/🔬️test-file/📖️texts/🔣️.json` "bytes changed", "Retrying the snapshot, attempt 2 of 4, in 2000 ms", detail "Authorizer sources changed while the authorizer bundle was built, it is not published". |
| 36037 | The same again after the build profile spent its attempts: "Waiting 1000 ms, then restarting with a fresh snapshot (2 of 6)". |
| 36153 | `Failed: ... 1 stale of 1 planned tasks ...: exit status 75`, "Restarting with the current implementation (2 of 6)". |

So the restart in the report is the second one and it is caused by the authorizer bundle, not by the Nx build. The first restart (run 1) is the same class of defect in the Cargo and descriptor-emitter reads (section 5). The 83 minutes were spent in run 1 and are what the restarts keep paying for.

The file `🏗️build/🔬️test-file/📖️texts/🔣️.json` is a data companion inside the compiler closure of the Nx authorizer (the log shows it among the `nx-authorizers:` resources at lines 2600, 6040 and 26151). It is unrelated to the PDF work, which is the point.

## 2. Root cause

### (a) Where the bundle is built and from which source

1. `repo run` is a `digest`-mode command: `LIB/🏗️build/📸️snapshot/🔣️.json` has `"run":"digest"`, and `snapshotDueV1` (`LIB/🏗️build/📸️snapshot/🟦️.ts:80-90`) returns it. In digest mode the command stays in the live checkout, but the process receives the cut: `Object.assign(environment,bound)` in `snapshotRunV1` (`🟦️.ts` about line 816) sets `SEMIO_SOURCE_SNAPSHOT`, `SEMIO_SOURCE_SNAPSHOT_RECEIPT` and the live root. `snapshotPlanRootsV1` (`LIB/🏗️build/📸️snapshot/📌️read/🟦️.ts:16-23`) turns that into `{root: live, snapshot: {digest, root: <held cut folder>}}`. The doc comment of `SnapshotModeV1` (`🟦️.ts:34`) promises "edits of the live tree never restart it", but only the graph read honours it.
2. The Nx executor (`LIB/⚡️caching/🚀️bootstrap/📜️script.ts:407` and `:443`) calls `prepareNxToolingStorageV1(this.root, ...)` and `provisionNxTools(this.root, ...)`. `this.root` is the live workspace and the function never sees the cut.
3. `LIB/⚡️caching/🚀️bootstrap/🛠️tools/🟦️.ts`:
   - `:159` `captureNxToolingInputsV1(workspace)` reads recipe `package.json`, `bun.lock` and the patches from the live tree, then `:173` calls `captureNxAuthorizerPairV1(root, ...)`.
   - `:151-158` `captureNxAuthorizerPairV1` walks the runtime closure and the compiler closure (`captureNxAuthorizerSourcesV1(root, ...)`, `🔏️authorizers/🟦️.ts:200`) over the live tree, and records the digests in two manifests that are hashed into the bundle key (`📦️sdk/🪪️identity/🟦️.ts:14`).
   - `:259` `ensureNxAuthorizerBundleV1` compiles the bundle, then at `:278` calls `nxAuthorizerSourcesMovedV1(root, ...)` (`🔏️authorizers/🟦️.ts:332`), which re-walks the live tree and compares the digest. Any difference throws `concurrentEditV1("bytes", moved, "Authorizer sources changed while the ... bundle was built, it is not published", "build")`. The catch at `:282` and `authorizerBundleFailureV1` (`:248-257`) do the same re-walk and also read live bytes for the evidence text.

So the bundle is built from the live tree, never from the pinned cut. The "check" is a comparison of the live tree against the live tree a few seconds earlier.

### (b) Why an unrelated peer edit invalidates a finished build

- The compiler closure of the authorizer is large (hundreds of files, including `test-file` texts). Any peer edit inside it between capture and publication fails the check. The tree is replicated and edited by many agents, so the window is hit regularly.
- The error is a `ConcurrentEditErrorV1` of profile `build`. `ready()` at `:213` retries it with `retryOnConcurrentEditV1("build", ...)`, re-capturing from the live tree on every attempt after the first. The profile is 4 attempts with back-off 2, 8 and 30 s (`🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json`, profile `build`; logic in `🔁️churn/🟦️.ts:125-160`). The same file kept changing, the attempts were spent, and the exhausted error escaped with rank `build`.
- An escaped concurrent edit is read as a declared restart. `runWithStaleReexecV1` (`LIB/🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs`) classifies it as `origin:"edit"`, prints the "Waiting ..., then restarting with a fresh snapshot (N of 6)" line (`editFailure.backoffMs` 250, 1000, 4000, 12000, 30000, 30000) and re-launches the outermost command with exit 75. It cannot tell a path that belongs to the remaining work from one that does not: the churn error only carries a path and a reason.
- The existing law "the authorizer key binds the original physical root" (`🛠️tools/🧪️tests/🔖️bundle-isolation/🟦️.ts`, `physicalSourceRoot` in `:155`) must stay true: reading from the cut must not change the key.

### (c) What a restart redoes

From the log (run 2, lines 24001 to 36153) and `📓️build-guide.md:93`:

1. A new process of the whole `repo run` front door: Cargo manifest check, import check of the command implementation (3682 files), the project graph plan (`graph.host.plan`, which waits for the shared graph host and can take hours: the log reports 8513 s cumulative), the plan verification, capacity admission (the run grant is handed over, no new queue).
2. Tooling provisioning again: SDK derivative recheck, authorizer capture and compile.
3. The Nx run. Tasks already finished come back from the Nx cache. The one stale top task (`plugin`) and anything whose result was not stored (a `plugin:prototype` that failed on drift is not stored) is executed again. This is where the 83 minutes are paid twice.

Restart budget: 6 (`maximumReexecutions`), reset only when a process ran more than 600 s before yielding.

## 3. Proposed change (patch `authorizer-snapshot-restart.patch`)

Principle: a command reads every input from its cut. Drift of the live tree after the cut is reported (the snapshot run already prints the digest and `changed` verdict at the end and keeps a live watch), never raised as an error. Provisioning keeps the stores, leases and bundle identity on the original workspace and takes only the bytes from the cut.

### `LIB/⚡️caching/🚀️bootstrap/🛠️tools/🟦️.ts`

- New export that resolves the cut once:

```ts
export async function nxToolingSourceRootV1(workspace:string,environment:Readonly<Record<string,string|undefined>>):Promise<string>{
  const cut=await snapshotPlanRootsV1(environment,workspace);return cut.snapshot===undefined?workspace:cut.snapshot.root;
}
```

  When there is no consistent cut (snapshot off, capture failed, inconsistent digest cut) the command already runs live and the workspace is the source.
- `captureNxAuthorizerPairV1(root, sourceRoot, packageManager, signal)`: both `captureNxAuthorizerSourcesV1` calls read `sourceRoot`; `physicalSourceRoot:root` stays the original workspace, so the key is unchanged.
- `captureNxToolingInputsV1(workspace, sourceRoot, signal)`: `recipe`, the patch `realpathSync`/`relative` check and the pair read `source = realpathSync(sourceRoot)`; `root` (stores, leases, identity) stays `realpathSync(workspace)`. Returns `source` too.
- `planNxToolingStorageV1(workspace, sourceRoot, ...)`, `prepareNxToolingStorageV1(workspace, sourceRoot, ...)`, `provisionNxTools(workspace, store, control, sourceRoot)`, `provisionNxToolsWithCompilerV1` and `provisionNxToolsOwnedV1` thread `sourceRoot` explicitly (no default).
- `ready()` (`:213`) drops `retryOnConcurrentEditV1("build", ...)` and the live re-capture: `await ensureNxAuthorizerBundleV1(root, source, store, publisher, control, bun, digest, authorizer, compiler, authorizerFiles)`. A held cut does not move, so there is nothing to retry. The now unused `retryOnConcurrentEditV1` import is removed.
- `ensureNxAuthorizerBundleV1(root, source, ...)`: the pre-publication check at `:278` becomes `nxAuthorizerSourcesMovedV1(source, sources, signal)`. It can only fire when the held cut itself was refreshed under the run, which is a real internal error and still blocks publication. `authorizerBundleFailureV1(root, source, ...)` re-walks and reads evidence from `source`; message paths stay relative to `root` (the compile uses the original root as virtual root).
- Import `snapshotPlanRootsV1` from `../../../🏗️build/📸️snapshot/📌️read/🟦️.ts`.

### `LIB/⚡️caching/🚀️bootstrap/📜️script.ts`

```ts
const sourceRoot=await nxBootstrapServices().nxToolingSourceRootV1(this.root,process.env);
await nxBootstrapServices().prepareNxToolingStorageV1(this.root,sourceRoot,this.invocation,phaseControl);
...
const provisioned=await api.provisionNxTools(this.root,store,phaseControl,await api.nxToolingSourceRootV1(this.root,process.env));
```

(`:407`, `:443`). The need-scope law (`prepareNxToolingStorageV1` appears once, before `prepareNxGraphCacheStorageV1`) still holds.

### `LIB/🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts:22` and `LIB/🧪️testing/🌱️genuine-birth/🟦️.ts:107`

`cacheProbe` resolves `nxToolingSourceRootV1(root, process.env)`; the fixture passes the original root twice (no cut exists there).

### Tests touched

- `🛠️tools/🧪️tests/🧱️bundle-settled/🟦️.ts`: the last test asserted the live re-capture loop; it now asserts a single build from `source`, no `retryOnConcurrentEditV1`, and `nxAuthorizerSourcesMovedV1(source, ...)`. The failure-routing assertion gets the new `source` argument.
- `🛠️tools/🧪️tests/🔖️bundle-isolation/🟦️.ts`: `keys(root, source = root)`.

## 4. New tests

Folder `🛠️tools/🧪️tests/📌️pinned-cut/`:

- `🔣️.json`: language-agnostic rows, each with `before` edits (applied to the live tree before the cut), `after` edits (applied after the cut), `keyStable` and `liveMovedPath`. Law in the file: the bundle key computed from the cut after the `after` edits equals the key of the live tree at the cut; the moved verdict against the cut is `null`; the moved verdict against the live tree names the first edited closure path (or `null` when the edit is outside the closure). Rows: runtime closure edit, compiler closure edit, edit outside the closure, repeated edits, edit before the cut.
- `🟦️.ts`: builds a live workspace and a physical copy as the cut, edits the live tree, captures with `captureNxToolingInputsV1(live, cut)`, asserts the law and compares the installation and bundle key with the existing Python oracle (`📦️sdk/🪪️identity/🧪️tests/🧮️keys/🐍️oracle/🐍️.py`, standard library hashlib), which is the independent second implementation required by CLAUDE.md.

Still to add (not in the patch, needs the running harness): an end-to-end test on `repo run` with a digest cut that edits a closure file between cut and `ensureNxAuthorizerBundleV1` and asserts zero retry lines and zero exit 75, plus a 5-line static law in the need-scope folder: no function in `🛠️tools/` that is reachable from `provisionNxTools` calls `captureNx*` with a `workspace`/`root` argument, only with `sourceRoot`.

## 5. Same class, not in the patch

The invariant "completed work is never discarded because of a path that is not an input of the remaining work" is violated in the same way by:

- Cargo units in digest mode: `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:1423` raises `concurrentEditV1("bytes", ..., "build")` after a unit compiled from live bytes that differ from the admitted cut, then `cancel()`s the build. This is the restart of run 1. The unit that finished is thrown away.
- The prototype descriptor emitter: `🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts:226` already takes a `sourceRoot` parameter (the model for this change) but the caller of the `plugin:prototype` target passes the live workspace.
- The restart classifier itself (`🔄️reexec/🟨️.mjs`): it restarts for every escaped `concurrentEdit` of rank `build`. A cleaner end state is that edit errors carry the input set the failed step declared, and the front door restarts only when the path belongs to it; every other path becomes a notice. This is a larger change and needs the plan witness (`📓️build-guide.md:52`) as the input registry; recommended as a follow-up ticket after the three reads above are on the cut.

## 6. Risks

- The cut must hold every file of both closures. The authorizer capture uses `installed:false`, so only workspace sources (including `.json` companions) are read, which the snapshot roots copy. If a closure file is outside the declared roots the capture fails with ENOENT from the cut; the failure is deterministic and names the file, instead of a flaky restart.
- A digest cut can be refreshed in place by the same command for a repeated graph read (`snapshotRefresherSetV1`, `📌️read/🟦️.ts:63-72`). A refresh while provisioning is running would trip the pre-publication check. Provisioning and refresh are sequential in the front door; keep it that way, and let the check stay as the guard.
- Bundle key: it binds the original physical root and the captured bytes, not the cut path. Tests assert this, otherwise every run would compile a new bundle and retention would churn (4 kept).
- Behaviour: a bundle is built from the cut and therefore can lag a peer edit of the authorizer library by one run. This is intended (the command is pinned to its cut) and is how the graph read already behaves.
- API change: three exported functions gain a required `sourceRoot`. Callers outside the four patched files are `🧪️tests/📦️dependencies/🟦️.ts` (already stale, calls `provisionNxTools(root, signal)`) and the AST-extracting tests in `🏡️resident/🧪️tests/🏗️provision` and `🧹️retention/📥️physical/🧪️tests`, which extract the function bodies and must be re-run.
- Not run: no build, no test, no typecheck was executed (a long build is running). The patch applies cleanly in dry-run only.
- The repo MCP server was not connected, so no ticket was opened or closed from this session.
