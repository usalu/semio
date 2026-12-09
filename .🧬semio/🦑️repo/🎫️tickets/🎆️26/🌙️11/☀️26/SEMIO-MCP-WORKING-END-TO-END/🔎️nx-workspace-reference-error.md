# 🔎️ Nx "workspace is not defined" ReferenceError

## Cause

File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/🟦️.ts`, line 50.

Inside `async function publishGraphGeneration(graph, lease, value)` (starts line 46) the call

```
withNxGraphPoolAdmissionV1(graph.invocation, graphResourceLeaseDirectoryV1(workspace), graph.storage, ...)
```

uses `workspace`, which is not in scope there. The function only receives `graph`, `lease` and `value`. `workspace` exists only in the enclosing `publishGraphFilesV1` (line 33, `const {source, machine: workspace} = graphPublicationRootsV1(...)`), so the reference throws at runtime.

The line was added by the uncommitted working-tree edit (`git diff HEAD`, file mtime 23:06). The committed version passed `graph.storage` directly, with no `graphResourceLeaseDirectoryV1` call and no `workspace` argument.

## Fix

Minimal one-line fix, same statement, in-scope value:

```
graphResourceLeaseDirectoryV1(value.environment.NX_WORKSPACE_ROOT_PATH!)
```

This matches how the same function already reads the root at line 47 (`requireNxGraphNativeDirectoryV1(value.environment.NX_WORKSPACE_ROOT_PATH!, ...)`), and `publishGraphFilesV1` sets `NX_WORKSPACE_ROOT_PATH` to `workspace` when it is missing (line 34).

Stricter alternative: `graphResourceLeaseDirectoryV1` and `withGraphPublicationLeaseV1` at line 36 both take the machine root, so the correct value is the machine root itself. Pass it in: change the signature to `publishGraphGeneration(graph, lease, value, workspace)`, call it with `workspace` at line 36, and keep `graphResourceLeaseDirectoryV1(workspace)` at line 50.

## How it was found

- `tsc --noEmit --checkJs` over the 2,861 non-test `.ts`/`.mjs`/`.js` files under `🧰️framework/🛍️products/🦑️repo` reports exactly one `TS2304: Cannot find name 'workspace'`, at `publication/🟦️.ts(50,252)`.
- The Nx plugin entry `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🟨️.mjs` and the `⚡️caching/🚀️bootstrap/🔌️nx-plugin/` tree have no `workspace` errors. Their import closure is clean, so the earlier suspects are ruled out.
- `publication/🟦️.ts` is reached from the plugin through the `🕸️graph` publication path, which the plugin loads.

## Secondary ReferenceError (not the reported one)

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs`, line 322: `statSync(path)` is used, but the file imports it as `statSync as rawStatSync` (line 20). This throws `statSync is not defined` when that path runs. Fix: use the local wrapper name or import `statSync` too. Worth fixing in the same pass.

## Not run

No `repo run`, no Nx build, no source edits. Only `tsc --noEmit` (type-check, no emit) was run, plus read-only `git diff`/`git show`.
