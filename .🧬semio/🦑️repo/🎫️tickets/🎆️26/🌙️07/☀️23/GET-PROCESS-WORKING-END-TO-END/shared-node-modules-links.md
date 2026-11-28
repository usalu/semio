# Shared node_modules store: crossing workspace links

## Root cause
The repo dependency tooling is not at fault. The dependency store `.cache/b/d/m/j/<generation>/node_modules` is bound to one root by design (absolute workspace links, see `shared-worktree/README.md`, relocation section), and the tooling already refuses a store outside the root (`Current exact dependency generation root required`).

The writer was the H151 slice driver of ticket `FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION` (`🧰️scripts/H151/drv/🟨️.ts`). It cloned the checkout to `~/.l/hpilot` and ran `cp -cR <root>/node_modules <clone>/node_modules`. Because `<root>/node_modules` is a symlink to the store, the copy was a symlink to the same store. Its `relink()` then walked that symlink (`readdirSync` follows it) and rewrote the 134 absolute `@semio-tech/*` links inside the shared store from semio to hpilot. Result: semio resolved `@semio-tech/*` into hpilot (the `escapes workspace` error and silent foreign imports).

## Fix
- New helper `🧰️scripts/clone-node-modules/🟦️.ts` (`cloneNodeModulesV1`, `repointWorkspaceLinksV1`): dereferences the store (`realpath`), copies it (copy on write) into the clone so third-party packages are copied, not shared-mutated, repoints absolute workspace links only inside the clone, and throws `repoint.node-modules.symlink` when asked to rewrite a symlinked `node_modules`.
- H151 driver now uses the helper (inline cp/relink removed).
- Repair (`🔧️repair.ts`): store links 134 repointed hpilot -> semio; hpilot got its own real `node_modules` copy with 134 links into hpilot.

## Test
`🧰️scripts/clone-node-modules/🧪️tests/🟦️.ts` + fixture `🧫️fixtures/🔣️two-roots.json`: two roots, one store; clone gets own links, source and store links unchanged, symlinked rewrite refused. `repo test-file`: 1 pass, 0 fail.

## Verification
- `readlink node_modules/@semio-tech/ui` -> `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui`; 0 links mention hpilot.
- `readlink ~/.l/hpilot/node_modules/@semio-tech/ui` -> hpilot path; hpilot `node_modules` is a real directory.
- `repo run @semio-tech/process-js:test`: see RESULT below.

## RESULT of `repo run @semio-tech/process-js:test`
Not a pass: my `timeout 1500` killed it (exit 124, SIGTERM) while it was still reading the project graph (about 990 s, attempt 3 of the graph slice; it spent the first minutes queued for machine capacity). It never reached the test itself. The log has 0 occurrences of `escapes workspace` or `BUILD_OWNER_FAILED`, so the escape error did not recur, but a full green run is not proven. Re-run without the timeout to get the final result.
