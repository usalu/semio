# Dangling dependency store: root cause and self-heal

## Root cause
- `repo doctor --fix --only=storage` does nothing for this fault: the doctor's declared repairs are only `leases-registry`, `agent-sessions` and `caches-dead-publications` (`🩺️doctor/🔎️probes/🦀️.rs`); the storage rules are `warn`/`wait` only (`storage.published-backing-missing` has fix kind `wait`). The hint in `danglingstore` was wrong, so no person or tool could follow it.
- The member link `🦑️repo/node_modules -> .cache/b/d/m/j/<id>/w/<n>/node_modules` names a generation of the dependency store that is not on this machine (the id on g1-m10 is 99ba16..., the local store holds other ids; plausible origin: a link replicated or left from another machine/store state). The Rust launcher classifies it as `Detached` and lets dependency commands through (`allow_detached`), so TS starts.
- The only existing repair, `repairDependencyLinksV1` (`⌨️command/📦️dependencies`, uses `repairDanglingDependencyLinksV1`), runs inside `dependencies ensure` after the command context is built; the command fails earlier on the lazy `@iarna/toml` resolution (`📥️inputs/🧮️digest/📥️read`), so the repair that would unbind the link never ran. Native/worker-status/dependencies stages all die at the same point, hence the fleet never self-healed.

## Fix (at the detection point)
- `healDanglingDependencyStoreV1` in `🧷️format-stamps/🟨️.mjs`: removes exactly the detected link when it is a symlink whose target lies below a store generation directory (`j/<id>/...`, schema `danglingStore.heal`), the target stays missing for `settleMilliseconds`, and the link still reads the same. Removal is claim-by-rename (atomic), re-verified aside, then unlinked; a link a peer published meanwhile is restored no-clobber or wins. Never touches a store, image or target. Any other dangling link (not a store generation) is left untouched and the old fail-fast error remains.
- `runWithStaleReexecV1` (`🔄️reexec/🟨️.mjs`): on a healed link, announces it (EN+DE) and restarts through the existing bounded restart path. `exitIfStaleImplementationV1` (nested commands): heals and exits with the restart code, so the outermost restarts.
- Schema texts: `danglingheal` added, `danglingstore` no longer points to the nonexistent doctor repair.
- Caveat: the restart runs the script directly, not through the Rust launcher; resolution of `@iarna/toml` then relies on the next `node_modules` up the tree (root managed link) or the next `dependencies ensure`/launcher start, which re-publishes the member link. If the restarts do not converge, the existing bounded restart ends the command and the next readiness retry (a fresh `repo` launch) proceeds without the dangling link.

## Tests
`🧷️format-stamps/🧪️tests/🩹️heal/{🔣️.json,🐍️.py,🟦️.ts}` (JSON vectors, Python oracle, races) and the existing `🏚️dangling-store`: 13 pass. In `🧪️tests/🟦️.ts` one unrelated test fails (`native.publication` stamp lacks a declaring producer; another agent's change).
