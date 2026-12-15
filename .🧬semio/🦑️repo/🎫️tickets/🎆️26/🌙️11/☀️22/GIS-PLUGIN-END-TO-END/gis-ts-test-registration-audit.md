# 🧭️ GIS TypeScript Test Registration Audit

Read-only audit. No source was edited and no git or repo command that changes state was run. The conclusions come from reading the code. `repo test-file --affected` was not re-run, because it writes the affected-imports index cache.

## Summary

The five GIS tests are missing from `repo test-file --affected` for two independent reasons:

1. The affected selector never reads the GIS plugin tree. `affected.scanRoots` covers only the build library and the process framework, so the import graph has no entry for any file under `✏️s/`. Three of the five tests live in a regular `🧪️tests` folder and are dropped at this step. The "unmapped" message is the consequence.
2. Two of the five files are placed inside a `🧫️fixtures` folder. The selector treats fixtures as data, so they are never tests, whatever their name.

Separately, the GIS package's `test` target runs a hard-coded list of five files in `📜️script.ts`, and none of the five audited tests is in that list. So they do not run through `repo run @semio-tech/gis-js:test` either.

No suite table is missing. Other plugins declare tests the same way (a script with an explicit list), so the fix is a declaration change, not a new suite table.

## 1. How the "no suite table covers it" message is produced

The message text is at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/📖️texts/🔣️.json:233-235` (key `affected.row.unmapped`). It is rendered by `renderAffectedRowV1` in `🔬️test-file/🎯️affected/🟦️.ts`, for mode `"unmapped"`.

The selector is `selectAffectedTestsV1` in `🔬️test-file/🎯️affected/🟦️.ts:175-219`, per changed file:

- `🎯️affected/🟦️.ts:~179-184`: a file is a test directly if it matches `directTestPatterns` (`.rs`, `.go`, `.feature`, `oracle` Python) or is a feature case. The GIS `.ts` files match neither, so this branch is skipped.
- `🎯️affected/🟦️.ts:~191-197`: a folder is a member; not applicable to these files.
- `🎯️affected/🟦️.ts:~200-204`: `exact(file)` only applies to Vitest owners; not applicable.
- `🎯️affected/🟦️.ts:211`: `if(graph.tests.has(file)||...)`. This is the check that fails for the five files. `graph.tests` is built only from files that the graph walk read.
- `🎯️affected/🟦️.ts:212-213`: the closure is empty, no declared beside-test exists, so `affectedSuitesV1` is called. It returns `{suites:[],tests:[]}` and the row becomes `unmapped` (line 213 fallback chain).

`affectedSuitesV1` (`🎯️affected/🟦️.ts:130`) starts with `ownerOf(file, rules)` (`🎯️affected/🟦️.ts:118`): `rules.tables.find(row=>file.startsWith(row.root+"/"))`. The `tables` list in the policy (`🔬️test-file/🔣️.json:74-111`) contains only four roots: `build`, `caching`, `process`, `os-dev`. No GIS root exists, so `ownerOf` returns undefined and the suite list is empty. The message says "no suite table covers it" for this reason.

## 2. Why the graph never contains the GIS tests (root cause 1)

`affectedGraphV1` (`🎯️affected/🟦️.ts:62`) walks only `rules.scanRoots`:

- `🔬️test-file/🔣️.json:246`: `"scanRoots": ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", "🧰️framework/🔨️modules/🏃️process"]`

`✏️s/` is not in this list. The `discovery.roots` list at `🔬️test-file/🔣️.json:~66` does include `"✏️s"`, but that list drives discovery, not the affected import graph. The affected walk never indexes `✏️s/🔌️plugins/🌍️gis/...`, so `graph.tests` and `graph.candidates` never contain these files.

`underTests` (`🎯️affected/🟦️.ts:56`) and the test rule are otherwise satisfied by the three non-fixture files: they sit below `🧪️tests`, they import `bun:test` (the `bun-test` runner imports in `🔣️.json`), and they are `.ts`.

## 3. Why two of the five are not tests at all (root cause 2)

- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🧫️fixtures/cold-replay-owner.test.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🧫️fixtures/map-test-routing.test.ts`

Both import `bun:test` but sit under `🧫️fixtures` (`fixtureDirectory`, `🔬️test-file/🔣️.json:250`). `underTests` (`🎯️affected/🟦️.ts:56-59`) excludes any path containing a fixture segment, and the `🧪️tests/` folder check fails for the same reason. Even with the scanRoots fix below, these two stay unmapped. They need to move to a `🧪️tests` folder that is not a fixture folder, next to the existing `cold-replay-owner.json` and `map-test-routing.json` data files (those JSON files can stay under `🧫️fixtures`).

## 4. The GIS declarations

`✏️s/🔌️plugins/🌍️gis/📦️packages/🟦️typescript/📋️project.json:5-10`: the `test` target is `repo:script` running `repo ./📜️script.ts test`. It has no `vitest` or suite declaration and no `🗂️suites` table.

`✏️s/🔌️plugins/🌍️gis/📦️packages/🟦️typescript/📜️script.ts:11`: the `TestScript.run` passes exactly five files to `bun test`:

- `✏️s/🔌️plugins/🌍️gis/🧪️tests/🧪️mutation-inputs/🟦️.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts`

None of the five audited files is in this list, so they are not run by the package target either.

Other plugins follow the same pattern (for example `🏗️fem`, `🖍️draw`, `📖️playbook`, `📏️layout`, `🧩️puzzle`, all with a script-level list or a `runVitest` config). So the GIS plugin is consistent with the repo convention; it is only missing the entries.

## 5. Recommended declaration changes

### A. Make the affected graph see the plugin tree

File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json`, line 246.

Replace:

```json
"scanRoots": ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", "🧰️framework/🔨️modules/🏃️process"],
```

with:

```json
"scanRoots": ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", "🧰️framework/🔨️modules/🏃️process", "✏️s"],
```

This is the minimal change that matches `discovery.roots`, which already lists `✏️s`. It makes the whole plugin tree part of the reverse import graph. The index is cached in `affected-imports.json`, so the first run is the expensive one. If the cost is unacceptable, the narrower alternative is `"✏️s/🔌️plugins/🌍️gis"`, which fixes only GIS. The broad form is preferred for a "maximum control" declaration across all plugins.

### B. Register the three tests under `🧪️tests` in the GIS script

File: `✏️s/🔌️plugins/🌍️gis/📦️packages/🟦️typescript/📜️script.ts`, line 11, add these three entries to the array (the list is passed through `resolve(this.repoRoot, path)`):

- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/🧪️tests/🪞️preview/🟦️.test.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧬️history-edits/🟦️.test.ts`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🏔️elevation/🟦️.test.ts`

### C. Move the two misplaced tests out of `🧫️fixtures`

Move these two files from `🗿️artifacts/🗺️gismap/🧪️tests/🧫️fixtures/` to `🗿️artifacts/🗺️gismap/🧪️tests/` (or a named subfolder of `🧪️tests` that is not `🧫️fixtures`), fix their relative reads of the sibling `.json` fixtures, and add them to the script list from B:

- `cold-replay-owner.test.ts`
- `map-test-routing.test.ts`

`map-test-routing.test.ts` imports `testRustSelectionV1` through a long relative path to `🧰️framework/.../🦀️test-rust/🟦️.ts`. That path must be recomputed after the move.

The `🧫️fixtures` folder stays for the JSON data (`cold-replay-owner.json`, `map-test-routing.json`).

### D. No suite table

Do not add a `🗂️suites/🔣️.json` for GIS. A suite table would also require a new entry in `tables` (`🔬️test-file/🔣️.json:74-111`) and a process-side table. Plugins in this repo declare their tests in `📜️script.ts`, and the affected selector does not need a suite table for a leaf or direct test.

## 6. Verification after the change

After the edits:

- `repo test-file --affected` on the five files should report mode `leaf`, `test` or `member`, not `unmapped`. The two moved files should report `test`.
- `repo run @semio-tech/gis-js:test` should include all five files.
- The ordering of the scanRoots change matters: the affected index is rebuilt once and cached, so run the `--affected` check once after the policy edit.

## 7. Notes

- Aspects of the code not verified by running: the exact runtime behaviour of `exactTestFileVitestOwnerV1` and `readTestFileVitestOwnersV1`. Both only apply to Vitest files, and the five audited files are `bun:test`, so they do not affect the conclusion.
- The ticket path is 150 bytes, which is within the 256-character limit in `CLAUDE.md`.

## Applied 2026-12-14

- Moved `🗺️gismap/🧪️tests/🧫️fixtures/cold-replay-owner.test.ts` → `🧪️tests/👁️cold-replay-owner/🟦️.test.ts` and `map-test-routing.test.ts` → `🧪️tests/🧭️map-test-routing/🟦️.test.ts`; fixture JSON stays in `🧫️fixtures` (paths `../🧫️fixtures/…`).
- `📦️packages/🟦️typescript/📜️script.ts`: the five tests are added to the `@semio-tech/gis-js:test` list (10 files).
- `🔬️test-file/🔣️.json` `affected.scanRoots` gains `✏️s` (matches `discovery.roots`).
- Verified: `bun test` over the 10 listed files → 17 pass, 0 fail, 109 expects. `repo test-file` run `20261214T002727347Z-93954-raaj6e` now selects the GIS files ("a test file, it selects itself") → 3/3 passed. `repo run @semio-tech/gis-js:test` failed with exit 1 after 652 s, still reading the project graph slice under host memory pressure, before any test ran.
