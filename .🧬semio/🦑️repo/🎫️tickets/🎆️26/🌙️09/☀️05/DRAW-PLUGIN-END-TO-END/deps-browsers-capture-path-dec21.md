# deps-browsers capture-path failure (2026-12-21)

## Root cause
`repo run workspace:deps-browsers` captures the source closure of the playground command in the authorizer (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`, `drain`). In non-installed mode a bare import is external only if listed in `nxAuthorizerExternalModulesV1` or `nxAuthorizerInstalledPackagesV1` (typescript, vite). Anything else must resolve to a workspace member; `ajv` located in the dependency store (`.cache/b/d/m/j/<hash>/node_modules/ajv`) fails `nxAuthorizerWorkspaceCandidateV1` -> `path()` ("Concrete captured workspace path required", `node_modules` forbidden).

`ajv` entered the closure only through a dead import: `🗿️taxonomy-validation/🟦️.ts` imported `registrySchemaValidator` from `✅️catalog-verification/🎯️native-selection` (a dev oracle using `await import("ajv")`) and never used it.

## Fix
- Removed the unused import from taxonomy-validation (runtime closure no longer reaches ajv; ajv stays dev/oracle only, so no external allowlist widening).
- Test: `📇️registry/🧪️tests/closure-dependency-free.test.ts` walks the static import closure of taxonomy-validation and asserts no `ajv` importer.

## Chromium
Present at `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright` (1248 + headless shell, per coordinator).

## Rerun (run 20261221T200601976Z-26134-34z6v1)
The capture-path error is gone (closure capture passed). The run now stops on a different, environmental refusal: `The host cannot spare the "rust" cache image (at least 8192 MiB above the host floor; 22714 MiB free)`. Needs `repo cache gc` (shared cache, not run here because others work concurrently) before the 7 tasks can finish. The new test was not run to completion: `test_file` timed out (exit 75) under host memory contention.
