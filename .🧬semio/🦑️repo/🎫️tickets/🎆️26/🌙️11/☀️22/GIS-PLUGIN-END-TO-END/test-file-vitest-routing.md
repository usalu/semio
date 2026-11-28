# test-file routes vitest-owned files to vitest

## Cause
`repo test-file` knew only the three suite tables (build, caching, process); every other file ran plain (`bun test`). Files included by a project's Vitest config (here `plugin-composition/🎚️renderer-contract/🟦️.ts`, DOM environment) therefore ran without a DOM.

## Fix (schema-first)
- Projects declare their Vitest configs in `📋️project.json` as `metadata.semio.vitestConfigs` (`{projectRoot}/<config>`); schema: `🏗️build/🧬️schema/📋️project/🔣️.json`.
- test-file policy `vitest` (`🔬️test-file/🔣️.json`, schema `🧬️schema/🔣️.json`): route id, budget, project file name, declaration key and `projectLocations` (`.`, `📦️packages/🟦️typescript`), the taxonomy places where a project may sit beside a module tree.
- `🔬️test-file/🧪️vitest/🟦️.ts`: from the file upward it reads only the project files at those locations, loads each declared config once (native import under the project's Vitest policy) and matches `test.include`/`includeSource` minus `test.exclude` with the portable glob (`compileGlobV1`), patterns may climb out of `test.root`. No project graph.
- `routeTestFilesV1` gets the owners: a suite table still outranks; a file included by a declared config gets mode `vitest` (`vitestRoot`, `vitestConfig`), anything else keeps its route.
- Runner: `runVitestFileV1` runs the file with `runVitestV1` under the project's own `repositoryVitestPolicyV1`, the config, the project's `:test` envelope and the repository tool caches; stdout goes to stderr so `--json` stays valid and remote offload works (the earlier "result is not JSON" fallback). `runVitestV1` gained an optional `captureStdout`.
- Plan/Row schemas, en/de texts (`plan.extra-vitest`, `vitest.config-missing`, `vitest.config-invalid`, `vitest.project-invalid`) and README (en/de) updated.
- 50 projects with a `runVitest` script now declare their configs (every project whose script runs a config that exists; receipt has no project file, sequence-rust and hub-packages call no config literal).

## Tests (`🔬️test-file/🧪️tests/🟦️.ts`, 26 pass)
- policy and project-schema declaration under Ajv and the in-repo validator, with mutations;
- glob matching equals Python's stdlib `glob` (new oracle mode `glob-selection` in `🐍️oracle/🐍️.py`), including `../..` patterns;
- ownership from a temp tree: nearest declared config, once-per-config loading, refusals `vitest.config-missing|invalid|project-invalid`;
- routing law (vitest route, suite outranks, others unchanged, schema-valid plan, en/de rendering);
- real declaration of plugin-composition through `runTestFileCliV1 --dry-run --json`.

## Proof
```
passed  ✏️s/🧪️tests/🏘️plugin-composition/🗺️gismap-inference-panel/🟦️.tsx (vitest, 4.8 s, ran on g1-m11)
passed  ✏️s/🧪️tests/🏘️plugin-composition/🗺️gismap-mounted-probe/🟦️.ts (vitest, 7.1 s, ran on g1-m10)
passed  ✏️s/🧪️tests/🏘️plugin-composition/🗺️gismap-shell-history-route/🟦️.ts (plain, 0.4 s, 1 pass, 0 fail, ran on g1-m06)
passed  ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/📦️packages/🟦️typescript/🧪️tests/🪶️sqlite/🟦️.ts (plain, 0.4 s, 1 pass, 0 fail, ran on g1-m14)
test-file: 4 passed, 0 failed, 0 SKIPPED (not passed), 0 not run, 14.9 s
```
The inference panel (2 tests) passes under vitest with the DOM; no GIS code change was needed.

## Known limits
- A config outside every ancestor of its test files (gismap's `🧑‍💻dev/🎭️variants/🌍️gis/...` configs) is declared but only matches files below the checked ancestors; files in the dev variants tree still need their own project declaration.
- Vitest rows carry no pass/fail counts (bun summaries only).
- Pre-existing failures unrelated to this change: `vitest-configuration-ownership` (demonstrator projection hash, unresolved configs of dev/fem, dev/space, host) and `locale-law-ownership`.
