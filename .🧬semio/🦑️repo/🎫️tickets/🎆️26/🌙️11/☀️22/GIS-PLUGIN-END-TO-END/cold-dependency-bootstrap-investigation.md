# Cold Dependency Bootstrap Investigation

The dependency-heal repair owner installs lock-selected packages in a private control cache and returns its directory. Its Bun resolver is registered only in the current process. The previous scoped `NODE_PATH` experiment showed that the owned nested seed can use that cache, but it does not establish an integrated bootstrap route.

A repository-wide search outside tickets for `healDependencyTreeV1` and `registerDependencyHealResolverV1` found only their definitions, declarations, and tests. No production caller is present in the current source. Consequently, forwarding a directory at a child spawn alone cannot provide zero-touch bootstrap: the real front door must invoke the owner and carry the verified result into the appropriate child. The repair owner can also return `peer` without a directory, which the integration must account for. The actual command and provision ownership must be traced and exercised before making that change.

No production changes or competing installer runs were made in this investigation.

## Production Route

The launcher registry names `🏗️build/🚪️door/📜️script.ts` as its build entry. After machine-state and snapshot setup, the script imports the sealed store and trampoline and calls `startImplementationV1`. The point immediately before those imports is a candidate pre-seal hook, subject to proving that the earlier machine-state imports require no missing packages. The trampoline passes its environment to `runSealedDoorV1` at `🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts:155`; the launch owner spreads that environment into the sealed child at `🚦️trampoline/🚀️launch/🟦️.ts:21`.

The root provision owner constructs the same registered entry with `repo dependencies ensure` and launches it through `runOwnedCommand`. Its `provisionEnvironmentV1` removes only the script invocation envelope, so an appropriately scoped environment is forwarded. This identifies the route, but does not validate Bun ESM resolution through `NODE_PATH` on every supported platform or prove that carrying it to all descendants is the desired scope.

There is an additional first-install gap: `inspectDependencyTreeV1` returns `cold` if the root `node_modules` entry is absent, before reading the lock, so `healDependencyTreeV1` does not install key packages in that case. Its repair's `peer` result has no directory when another process has fixed the tree. A complete change needs to address these outcomes and validate real child behavior without replacing dependency installation ownership.
