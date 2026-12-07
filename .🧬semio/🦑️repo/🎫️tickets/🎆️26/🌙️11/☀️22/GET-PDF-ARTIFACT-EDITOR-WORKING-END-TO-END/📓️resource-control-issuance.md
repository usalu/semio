# "Live Original resource control issuance required" in the resident service

## Mechanism
- The issuance tables (`controls`, `invocations`, the AsyncLocalStorage contexts) were module-level in `routing/📥️invocation/🏃️process/🟦️.ts`, so each loaded copy of the module had its own empty issuance.
- The lease bridge (`🔒️leases/🦥️routing/🟦️.ts`) delegates to the copy registered under `Symbol.for("semio.issuedRouting.v1")`, and each copy overwrote that key at load (last wins). A snapshot copy (`~/.l/3f08/s/repo-N/...`) loaded after the live copy took the key, so live-issued controls were checked against a copy that never issued them.
- How a second copy gets loaded: bare `@semio-tech/*` imports resolve through `node_modules`. Dependency generations are keyed by content (`javascriptDependencyContentKeyV1`), not by root, but their workspace links are absolute paths into the root that last synced (a `--source=snapshot` run wrote `repo-N` targets; the live tree then adopted the same generation). Service log: `host-65fd7624b999.log` (reference d01f3a93).

## Changes
- `routing/📥️invocation/🏃️process/🟦️.ts`: all issuance tables live in one holder under `Symbol.for("semio.issuanceTables.v1")` (`createIssuanceV1`), shared by every copy in the process; the registry key is first-wins (`??=`). The once-per-process `received` flag stays module-local (a shared mutable flag object broke source admission with "Attempted to assign to readonly property", reference 97447995, and was reverted).
- Regression: `routing/📥️invocation/🧪️tests/🪞️module-copies/` (fixture `🔣️.json`, law `🟦️.ts`): a byte copy of the module is loaded next to the original, controls issued by either are accepted by both, and no top-level table outside the holder.

## Not done
- The generation-store root cause (shared content-keyed generation with root-absolute workspace links) is not fixed here: the link rewrite sits in the dependency sync (`bootstrap/📦️dependencies/💾️storage/🟦️.ts`, `javascriptDependencyBindingsV1`/`javascriptDependencyContentKeyV1`, lines ~96-185). A fix must either key generations by root identity or bind workspace links through the neutral consumer root, with a law that a snapshot sync never rewrites links of a generation a live consumer owns.
