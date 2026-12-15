# Guarded dynamic imports are optional (2026-12-14)

Rule (one function): `optionalModuleSpecifiersV1` / `scanModuleSpecifierSitesV1` in `library/🏗️build/🧮️task-model/🔎️module-references/🟦️.ts`. A literal `import("x")` directly followed by `.catch(callback)` is optional unless the callback rethrows (a `throw` outside a nested `.catch(...)`). A specifier that is also imported unguarded or statically stays required. A literal import inside the callback is a site of its own and is checked (so the fallback in `🥾️entry/🟨️.mjs` line 10 is checked, its inner rethrowing `.catch` is not a guard).

Consumers (all reuse the rule):
- engine closure walk / import gate: `classifyModuleReferencesV1` rows carry `optional: true` (schema + memo schema, memo version 2); `nxBuildEngineClosureOfV1.admit` skips a missing optional relative target (library `🟨️.mjs`).
- capture site scanner: `closureLiteralSitesV1` marks guarded dynamic sites `lenient` (authorizers `🧭️sites/🟦️.ts`).
- sealed snapshot cut: `unresolvedImportsOfSourceV1` skips optional specifiers (`🏗️build/📸️snapshot/🧱️module-cut/🟦️.ts`).

Tests: module-references (TypeScript AST oracle in `🧪️tests/🔭️oracle`), import-gate fixtures (guarded missing passes, unguarded refused, missing fallback refused), module-cut, sites. Pre-existing unrelated failures remain (gate exit code 75 vs 1, engine-digest cache-gc launch file, authorizer tests needing a script invocation).
