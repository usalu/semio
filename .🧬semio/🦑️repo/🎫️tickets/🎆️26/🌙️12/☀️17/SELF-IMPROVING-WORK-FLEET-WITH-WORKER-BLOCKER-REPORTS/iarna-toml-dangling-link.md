# @iarna/toml dangling node_modules link on g1-m10, g1-m13, g1-m20

## Root cause
- `node_modules` is gitignored, so the replica never copies it: each machine owns its links, which point into its own dependency-store generations (`.cache/b/d/m/j/<id>/...`). When a worker could not finish its dependencies stage, retention removed the generation (`99ba16f5...`) and the link dangled.
- Every command, `dependencies ensure` included, then fails on its first import (`@iarna/toml` in `inputs/digest/read`). The repair needed the thing it repairs.
- The in-process heal (`healDanglingDependencyStoreV1`, format-stamps) was in the tree, but the workers run an older sealed or installed repo generation. Their message is the pre-heal text, and the live tree cannot be promoted because the same link dangles (`Cannot find package '@semio-tech/framework-filesystem'`). Code that needs the repo's own modules cannot repair this.

## Fix (before any import, from the replicated tree)
- `heal_dangling_dependency_links` in the native bootstrap shell (peer, 11:48) runs at the start of `repo_bootstrap`. It removes only `node_modules` links whose target is a missing `.cache/b/d/m/j/*/node_modules` path, and only if the root or repo product link dangles.
- Added today: PowerShell parity `Remove-DanglingDependencyLinks` in the Windows bootstrap script (same rule, junction/symlink delete only, bilingual message, called first in the RepoBootstrap region). It could not run here (no pwsh), so it has a source-level test.
- Test: `native/bootstrap/tests/dangling-links` (shared vector file, Python model, shell run on a scratch tree). New case checks the PowerShell twin's rule, order and message. The `repo test-file` run was starved by host capacity (SIGTERM while waiting); a rerun was started and may still be queued.

## Verification on the workers (ready logs in the fleet store)
- g1-m10 (10:50Z) and g1-m20 (10:53Z): "Removed 327 dangling node_modules links ..." and no more `DanglingDependencyStoreErrorV1` or `@iarna/toml` failure. g1-m13 got past native and was in the dependencies restore.
- Remaining failures are different and transient: `SEMIO_INSTALLED_DRIFT` ("Installed package changed since capture: @semio-tech/framework/actor/page / typescript, absent -> installed"). The links are republished while the sealed snapshot is captured, and the snapshot is withdrawn and retried. Not part of this blocker; watch it in the next cycles.

## Blockers
- g1-m20-7 resolved. g1-m10-127, g1-m10-129 and g1-m20-6 triaged as duplicates of g1-m20-7.
