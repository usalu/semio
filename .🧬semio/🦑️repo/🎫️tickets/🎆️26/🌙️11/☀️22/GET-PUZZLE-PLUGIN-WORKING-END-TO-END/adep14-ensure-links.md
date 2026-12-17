# Dependencies ensure and owner `node_modules` links

## Cause
- `repo dependencies ensure` only verified the parser bootstrap scope (`ensureBuildEnvironmentV1`) and, for other scopes, trusted the sync receipt (`ensureBuildScopesV1`). Neither looked at the owner links.
- Before ensure, `repairDependencyLinksV1` unbinds dangling or unresolved links (by design, `unbindUnresolvedDependencyLinksV1`, `repairDanglingDependencyLinksV1`). Its comment assumes "the next synchronization relinks", but ensure never synchronised the hub scope while its receipt matched. A link whose generation was partly reclaimed was removed and never restored. No replica or ignore rule was involved.

## Fix
- `relinkDependencyOwnerLinksV1` (dependencies/♻️collection) reads the consumer record of the checkout (scope, generation, links), the `bindings.json` of that generation, and for every binding decides with the pure `decideDependencyOwnerLinkV1`: correct or foreign (real directory or file) keep, missing or wrong link relinks atomically (symlink plus rename) when the partition is ready (exists, no dangling entries), else the scope must install.
- `repo dependencies ensure` (build/⌨️command/📦️dependencies) calls `relinkDependencyOwnersV1` after the dangling repair, runs a scoped sync only for scopes with an absent or stale partition, then the existing bootstrap ensure. `ensureBuildScopesV1` (graph path) does the same and no longer returns early when an owner needs install.
- Texts en/de: `dependency-store.owner-links-relinked`, `dependency-store.owner-links-install-required` in caching/📖️texts.
- Tests: collection/🧪️tests/🔗️relink.ts with fixture 🔗️relink.json and Python oracle 🔗️relink.py (valid, missing, wrong, absent partition, stale partition, real directory).
