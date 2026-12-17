# Puzzle TS Targets Refused By The Graph Admission Budget (Dec 10)

## Symptom

`repo run @semio-tech/puzzle-js:test` and `repo run @semio-tech/puzzle-js:publication-authority-audit` were refused with exit 75: the target reaches 1271 projects, the default budget is 1000, the heaviest admitter is `@semio-tech/puzzle-plugin` (1184 owners). Tests themselves pass.

## Findings

Edge kinds of the refusal: `selection 1, file 1266, dependency 3, task 1`. Almost every admitted owner is admitted by a `file` edge (an owner holds a file the project's input closure reaches); `@semio-tech/puzzle-plugin` is the single owner that admitted 1184 of them because it is observed in full (its own inputs and Rust closure), not only as a file owner. Both targets share one project observation, so both refuse identically.

Narrowing experiments (each run reads the graph through `repo run`, refusal numbers from the run logs):

| Change | Reach |
| --- | --- |
| Baseline | 1271 (selection 1, file 1266, dependency 3, task 1) |
| Move the catalog-bound `renderer-boot-variants` test out of `puzzle-js` | 1269 (no `s-dev-composition` admitter any more) |
| Drop the three `{workspaceRoot}` entries of `namedInputs.default` | 1269 (unchanged) |
| Drop the `diff-parsers` include of the vitest config | 1269 (unchanged) |
| Drop the six unused workspace `dependencies` of `package.json` | 1266 (dependency edges gone: selection 1, file 1264, task 1) |

Reading: the `@semio-tech/puzzle-plugin` admission is not caused by `dependsOn`/`^build` (the project declares none), by the named inputs, by the vitest include list, or by declared package dependencies. It comes from the script input closure of `repo ./📜️script.ts` (a generated-output import yields the one `task` edge) and could not be isolated further from the declarations; a sibling target `@semio-tech/s-puzzle-composition-tests:verify-browser-contribution` reaches 1273 with the same `puzzle-plugin` and one task edge. A plain TypeScript script target of another plugin (`raster-js`) admits about 577 owners, so about 580 owners are the normal floor of a `repo:script` target and the Puzzle plugin and its Rust closure add the rest.

## Fix

1. `@semio-tech/puzzle-js` no longer carries a dependency it does not use.
   - `📦️packages/🟦️typescript/package.json`: removed `@semio-tech/s-dev-catalog-ts` (only used by the moved test) and removed the whole workspace `dependencies` block (`framework`, `framework-renderer-react`, `framework-3d-js`, `ui-react`, `ui-styling`, `infinite-world-r3f`): no file of the project imports any of them.
2. The catalog-bound test moved to its owner. `renderer-boot-variants` reads the generated catalogs of `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` and the hub component descriptor; it belongs to the Puzzle composition tests, not to the artifact package tests.
   - New `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🚀️renderer-boot-variants/🟦️.ts` and `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🧫️fixtures/🚀️renderer-boot-variants/🔣️.json`; the old two files were deleted.
   - `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🎚️config/🟦️.ts`: include no longer lists it.
   - `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🎚️config/🟦️.ts`: include now lists it, so the `specific-catalog` run (which already depends on `generate`) runs it. Verified separately with a vitest config rooted at the moved test: 1 test passed.
3. Measured budget rows, because the remaining closure is the plugin's real build graph and could not be cut by narrowing: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` got
   - `{"project": "@semio-tech/puzzle-js", "target": "test", "owners": 1450, "observedAtRefusal": 1266}`
   - `{"project": "@semio-tech/puzzle-js", "target": "publication-authority-audit", "owners": 1450, "observedAtRefusal": 1266}`
   Same ceiling and same shape as the other observed rows (1450 for 1109 to 1304 observed). The default of 1000 is untouched.

## Results

- Admission: with the rows, `repo run @semio-tech/puzzle-js:test` admits 1266 owners, finishes planning (`tasks: 1 stale`) and reaches the execution phase. The budget refusal is gone.
- Tests: direct vitest on the package config after the move: 14 files, 57 tests passed (was 15 files, 58 tests; the moved test is the 1 test, and passes in the catalog config).
- Execution of `repo run` is blocked by a failure outside Puzzle: `Internal error: Bundle failed: Duplicate key "sliceWorkers" in object literal; Duplicate key "alone" in object literal; No matching export in ".../🌐️remote-cache/🧠️memory/🟦️.ts" for import "remoteCacheRecycleDueV1"`. `🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts` (Dec 8 20:29) imports `remoteCacheRecycleDueV1` and `REMOTE_CACHE_MEMORY_POLICY_V1.recycleAfterSeconds`, and uses the `recycle` text, but `🌐️remote-cache/🧠️memory/🟦️.ts` (Dec 8 10:48) and its schema have none of them: half of another session's remote-cache recycle change is missing. It fails the same way for both targets, so neither could be shown passing through `repo run`. Not touched here (shared build code of another lane). Once that export, the schema texts and the duplicate keys are repaired, rerun both targets; no Puzzle change is expected.

## Touched files

- `✏️s/🔌️plugins/🧩️puzzle/📦️packages/🟦️typescript/package.json` (edited)
- `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🎚️config/🟦️.ts` (edited)
- `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🚀️renderer-boot-variants/🟦️.ts` (removed)
- `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🧫️fixtures/🚀️renderer-boot-variants/🔣️.json` (removed)
- `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🚀️renderer-boot-variants/🟦️.ts` (created)
- `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🧫️fixtures/🚀️renderer-boot-variants/🔣️.json` (created)
- `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🎚️config/🟦️.ts` (edited)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` (edited)

Logs: `🗑️generated/tsg-run-test.log`, `tsg-run-audit.log`.
