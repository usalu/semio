# Registry import not schema-owned

## Root cause
`registryCatalogInputPaths` (`🔍️discovery/🧲️registry-catalog-projection/🟦️.ts`) walks the implementation closure of `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts`.
Every non-relative specifier must be in `taxonomy.json` `generatorContracts["plugin-registry"].inputDiscovery.workspaceImports`.
`📇️registry/🎮️playground/🔎️discovery/🟦️.ts` (edited 04:47) began importing `examplesForApp` from `@semio-tech/framework-manifest/contributions-and-examples`, which that table does not bind (it has no `framework-manifest` entry at all).

## Decision
Use the relative owned path, not a new binding. The projection closure already reaches other framework modules relatively (e.g. `process/routing` in the same file), and the manifest module's value closure (20 files, via `io/schema`) is purely relative. A binding would widen the schema-owned package surface for a single helper.

## Change
`📇️registry/🎮️playground/🔎️discovery/🟦️.ts` line 1 now imports from `../../../../../../../🔨️modules/🛂️manifest/🗣️contributions-and-examples/🟦️.ts`.
No binding table change, so no fixture update was needed.

## Verification
`repo test-file` on `🧪️tests/🌐️registry-import-language/🟦️.ts`: 16 pass, 0 fail. That suite covers the import grammar and binding checks, not the live closure of the catalog script; re-run `generate:prototype` to confirm end to end.

## Whole-closure walk
`🟨️registry-closure-unbound.mjs` (run with the pinned bun) walks the closure of the catalog script with the repo's `registryStaticImports` and `workspaceImports`: 2275 files, one further unbound specifier, `@semio-tech/repo-lib/inventory/tooling` in `📇️registry/🎮️playground/🧭️session/🟦️.ts`. It is now a relative import of `📦️packages/🟦️typescript/📇️inventory/🟨️.mjs`; a re-run reports zero unbound specifiers.
