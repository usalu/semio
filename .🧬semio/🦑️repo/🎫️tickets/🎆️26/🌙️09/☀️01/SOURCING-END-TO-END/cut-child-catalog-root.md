# Cut child catalog root

## Symptom
`dev playground sourcing react prototype --source-cut` built all units, then the overlay child refused with `select-one-declared-playground-catalog-publication-throu` from `ensurePlaygroundCatalogV1 <- withPreparedPlaygroundCutChildV1`, and the parent reported `prepared-playground-child-failed`.

## Cause (code-proven)
- The child's `Script.repoRoot` is `invocationWorkspaceRootV1(capabilities, implementationRoot, env)` (`🧭️routing/🟦️.ts`). The capabilities name the original checkout. The implementation root is the overlay.
- That law returns the capability root, the original checkout, when `SEMIO_WORKSPACE_ROOT` names the caller's root or its original. Otherwise it returns the overlay.
- The parent spawned the child with `scriptInvocationEnvironment(invocation, process.env)`. It therefore inherited the launcher's `SEMIO_WORKSPACE_ROOT` (the installed root, the original checkout). The launcher 1.1.0 seed exports it. The 1.0.0 launcher run (cutn-4) did not.
- So in the child `resolve(this.repoRoot) === resolve(workspace)`. `🛠️dev/🟦️.ts` took the parent branch (`withPreparedPlaygroundCutChildV1`) instead of the received-cut branch. Its workspace was the original checkout, while `SEMIO_PLUGIN_CATALOG` pointed into the overlay. `join(workspace, outputRoot) !== resolve(SEMIO_PLUGIN_CATALOG)` left zero matches and the selection refused.
- The provider list was not empty. The compared paths differed.

## Fix
- `📸️cut/🟦️.ts`: new `playgroundChildEnvironmentV1(environment, root)` sets `SEMIO_WORKSPACE_ROOT` and `REPO_ROOT` to the child's own checkout. It is applied to both child spawns (`withOwnedPlaygroundOverlayChildV1` uses the overlay root, `withOwnedPlaygroundCutChildV1` uses the cut root). The launcher's installed root can no longer decide the child's branch or workspace.
- `🎮️playground/🟦️.ts`: the selection refusal now carries the selected root, the candidate roots, the provider count and the workspace. The pure `matchingCatalogRootIndexesV1` holds the matching law.
- `📖️texts/🔣️.json`: the en/de text of the refusal names those four values.

## Tests
- `📸️cut/🧪️tests/child-environment.{json,test.ts}` reproduces the bug (inherited installed root yields the original checkout) and the fix (overlay), checked against a SQLite oracle.
- `🎮️playground/🧪️tests/catalog-root.{json,test.ts}` checks selection cases against a SQLite `json_each` oracle, and the refusal placeholders in en and de.

All run with `repo test-file` (3 pass).

## Typecheck, December 8, 2026 (15:50)

`repo typecheck --local` on the two fix files and two playground tests took 2,576 s, all of it graph preparation (see [typecheck-graph-slice-latency.md](typecheck-graph-slice-latency.md)). It reported 5 errors, none of them in code from this fix:
- `🎮️playground/🟦️.ts:379-380`: `ensureRunSourceWgpuRendererV1` (a peer edit from 14:00) calls `withHeldRunSourceCutV1`, which exists neither in `📸️cut/🟦️.ts` nor in git HEAD. Only the wgpu renderer path (`serveWgpuPlayground`, `renderer === "wgpu"`) reaches it. Sourcing runs on React, so it is unaffected. This is a peer's refactor in progress.
- `🎮️playground/📸️prepared/🧪️tests/🟦️.test.ts:17` (twice): its mock `process.env` object type lacks `SEMIO_PLUGIN_CATALOG`. It predates this fix (07:14).
