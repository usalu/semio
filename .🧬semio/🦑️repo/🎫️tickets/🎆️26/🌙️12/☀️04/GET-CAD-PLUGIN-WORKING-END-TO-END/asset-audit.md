# 📐 CAD Plugin Asset Audit (read-only)

Scope: `/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad`. No source files were edited and no mutating git command was run.
Scripts live in this ticket folder (`🐍️audit-*.py`). Raw outputs live in `🗑️generated/` (`json-parse.txt`, `standards.txt`, `tests.txt`, `i18n.txt`, `refs.txt`).

## 1. JSON parse validity

- 605 JSON files were parsed with `python3 -I` (603 outside `node_modules`).
- Failures: 0.
- Output: `🗑️generated/json-parse.txt`.

## 2. Standards content (`🗿️artifacts/📐️cad/🏅️standards/🔖️1/`)

Counts (all under `🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/` unless noted):

| Kind | Files | Unique ids |
|---|---|---|
| modelDefinition | 9 | 9 |
| typology | 38 | 38 |
| action | 99 | 99 |
| interaction | 60 | 60 |
| transformation | 10 | 7 |
| attribute | 10 | 6 |

Other standards schemas present: `cad.document` 104 (mostly test fixtures), `spatial.stat` 3, `spatial.property` 2, `spatial.modelspace` 2.

Discriminator checks:
- Interaction effects without `mutation`: 0. Action steps without `operation`: 0. No legacy `type`/`op` keys on effects or steps.
- Mutation kinds used: `assign` 394, `action` 117, `interaction.call` 25, `clear` 7, `kernel.query` 2.

Dangling references:
- `🕹️interactions/🚀️extrudeCrv.json` references `command.assignExtrusionDistance` (2x) and `command.assignDirectionFromPoint` (1x). No JSON action defines these ids. They are implemented in engine code instead: `✏️editor/⚙️engine/🕹️interaction/🦀️.rs` lines 325 and 333, and `✏️editor/⚙️engine/🎬️actions/🏃️action-execution/🟦️.ts` lines 108 and 122. This is resolved at runtime, but it is inconsistent with the other `command.*` references, which are JSON-defined.
- All other references resolve: 117 `action`, 25 `interaction.call`, 2 `kernel.query` (the query resolves in Rust), 75 typology→action and 38 typology→interaction lists.

Typologies without a constructing action or interaction: 0. Every typology lists at least one.

Actions not listed by any typology: 37. Examples: `building.wall.*` (4), `building.mushroomcolumn.*` (4), `feature.extrudeWireToSolid`, `feature.offsetFaces`, `measure.faceArea`, `measure.solidVolume`, `selection.*` (11), `command.*` (5), `transform.*` (6), `entity.createAnchor`. Several are engine commands used through `interaction.call` or `action`, so this is a candidate list, not proof of dead code. The `building.wall.*` and `building.mushroomcolumn.*` actions are the most likely orphans.

Interactions not listed by any typology: 22 (`curve.construct`, `edit.*` (7), `measure.*` (2), `solid.boolean*` (3), `surface.construct`, `feature.extrudeWire`, `feature.offsetSurface`, `transform.*` (6), `entity.createAnchor`). `surface.construct` is still invoked 12 times through `interaction.call`.

Duplicate ids and collisions:
- `spatial.attribute` 10 files / 6 ids. `spatial.shape.gvalue`, `spatial.shape.material`, `spatial.shape.opening`, `spatial.shape.uvalue` are each defined in two model definitions (`🏢️aec.building` and `🏛️aec.building.structure`). This collides if both are loaded into one registry.
- `spatial.transformation` id `from_aec.building.structure` is used by 4 files (`🌉️`, `🧊️`, `📏️`, `🗺️` aec.building folders). Their ids are not unique.
- Interaction/action id collisions (same id used as both `spatial.interaction` and `spatial.action`): `curve.line`, `curve.polyline`, `entity.createAnchor`, `transform.copy`, `transform.mirror`, `transform.move`, `transform.rotate`, `transform.scale1d`, `transform.scale3d`.
- `cad-fixture` is reused by many `cad.document` test fixtures. That is expected for fixtures.

Naming confusion: modelDefinition folder names do not match their ids. For example, folder `🌉️aec.building` holds `aec.building.structure.classic`, folder `🧊️aec.building` holds `aec.building.structure.fem.solid`, and folder `🏢️aec.building` holds `aec.building`.

## 3. Path length (limit 240 chars flagged, CLAUDE.md limit 256)

- Entries scanned under the plugin: 2,485.
- Longest path: 224 characters (Python str), 238 UTF-16 units (Windows path limit semantics), 304 UTF-8 bytes.
- Entries over 240 characters: 0. Entries over 256: 0.
- Relative to the repo root, the deepest entry is 210 UTF-16 units. The 256 limit would be reached only if the repo root prefix is longer than about 45 UTF-16 units. Headroom is narrow for Windows checkouts with deep roots.

## 4. Tests

Rust (`#[test]` / `#[tokio::test]`):
- 52 `Cargo.toml` files declare `[package]`. None of them contains a test.
- 167 test functions exist in total: 165 under the workspace root `🗿️artifacts/📐️cad/Cargo.toml` (26 files), and 2 under `🧩️extensions/🏢️aec-building`.
- 36 Rust files contain `cfg(test)`.
- The three workspace manifests in `🧩️extensions/` and `🗿️artifacts/📐️cad/` are `[workspace]` only, so the tests sit at workspace level, not in the feature crates.

TypeScript/JavaScript:
- No files named `*.test.ts` or `*.spec.ts` exist. Tests are `🟦️.ts` files inside `🧪️tests` folders.
- 17 files import a test runner: `vitest` (9) and `bun:test` (8). 45 files match a runner import or a top-level `it`/`test`/`describe` call.
- 71 TS/JS files sit under `🧪` or a path containing `test`.

Language-agnostic test cases:
- 281 JSON files sit in `🧪️tests` or `🧫️fixtures` folders.
- 5 Python oracle/tool files exist, e.g. `🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🧮️expression-operators/🐍️oracle.py`.

Feature folders with no test subtree (depth ≤ 2 under the standards subset and `🧩️extensions`): 100 folders. Highlights:
- `🏅️standards/.../🔮️oracles` (top-level, one file, no tests).
- Under `🚪️io`: `📥️import` (+`🧩️deserializers`), `📤️export` (+`🧵️serializers`), `📦️packages`, `💾️binary/🔺️diff`, `💾️binary/💡️inferences`, `🗺️geometry-import` (+`🧾️play-model`, `🌍️world-scene`), `🛡️import-admission`, `📝️text/🔺️diff`.
- Under `🧬️schema`: `📸️snapshot`, `📎️references/🚦️frontiers`, `🧬️mutations/{🗂️slots,📄️documents,🖼️references,🕸️nodes,📦️packages}`, `🔺️diff/📦️packages`, `💡️inferences/{🖥️scene-compute,🔄️derive-transformation,🔍️construct-query,📦️packages}`.
- Under `👁️viewer`: `🎚️config`, `👥️presence`, `📦️packages`.
- Under `✏️editor`: `📂️picked-import-job`, `🗣️terminology`, `📖️stories`, `🪟️editor-and-interaction-scope`, `⌨️command-from-action`, `🗂️catalog` (+ 9 children), `📣️fault-notices`, `⏳️operation-progress`, `🧵️retained-command-tools` (+ 4 children), `🗄️artifact-store-preparation`, `🔧️config-store-preparation`, `🧭️app-manifest`, and all 12 `🎮️commands/*` subfolders.
- Caveat: `✏️editor` and `🧩️extensions/*` have a `🧪️tests` folder at their own level. Coverage for the listed subfolders may come from those sibling test folders, so the list shows folders without local tests, not proven gaps.

Full detail: `🗑️generated/tests.txt`.

## 5. i18n (English and German)

- Localized `{native|reuse: {en, de}}` objects: 1,873. All have both `en` and `de`. Missing German: 0. Missing English: 0.
- Plain-string user-facing fields outside the localized structure (`label`/`title`/`description`/`text`): 550 across 14 groups.
  - `📚️examples/⚙️machine/🔣️.json`: 254 `label` values (e.g. `machines[0].label` = `"CreateAnchor"`). English only, no German. This is the largest UI gap.
  - Standards test fixtures: 222 `label` values, 17 `text` values. These are data inside `🧪️tests` and are probably acceptable.
  - Standards schema titles/descriptions: 38 `title` and 9 `description` values, for example `🚪️io/📝️text/📸️snapshot/🔣️.json` `title` = `"CadSnapshotText"`. English only.
  - Extensions: `🧬️schema/📤️building-structure-summary.json` title/description and `🧬️schema/🔣️.json` description. English only. Also 4 `package.json` descriptions, which are npm metadata.
- TypeScript/Rust UI strings were not audited (out of scope for "assets").

Full detail: `🗑️generated/i18n.txt`.

## 6. Reference paths in `dev` / `variants` / `hub`

Roots:
- `✏️s/🧑‍💻dev/📐️cad`: 127 references checked, 6 broken.
- `✏️s/🧑‍💻dev/🎭️variants/📐️cad`: 6 references checked, 0 broken.
- `🌎️hub/🧩️compositions/📐️cad`: 28 references checked, 0 broken.

The check covered TS/JS relative imports and `fs` reads, Rust `include_str!`/`mod`, Cargo `path =`, and JSON `./`/`../` strings. Package-name imports (non-relative) were not resolved.

Broken references in `✏️s/🧑‍💻dev/📐️cad` (all are wrong relative depth, and the targets exist):
1. `🧪️tests/🔮️spatial-kernel/🧱️brepjs/🧪️tests/🧪️semio-tech-cad-js-brepjs/〰️curve-commands/🟦️.ts` reads `../../../../../🔌️plugins/📐️cad/.../🎮️play/🔣️.json`. From this depth it needs 7 `../`, not 5.
2. `🧪️tests/🔮️spatial-kernel/📐️geometry/🧪️tests/🧪️semio-tech-cad-js-core-vec/🔁️model-space-and-transformations/🟦️.ts` has the same error and targets the same `🎮️play/🔣️.json`.
3. `🧪️tests/🔮️spatial-kernel/🧠️semio/🧪️tests/🧪️semio-tech-cad-js-spatial-kernel-semio/🟦️.ts` reads `../../../../../🔌️plugins/📐️cad/⚙️engine/🏗️construction/🧪️tests/🧫️fixtures/🧱️linear-prism/🔣️.json`. Wrong depth.
4. The same file reads `../../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🟦️.ts`. Wrong depth.
5. `🧪️tests/🧫️fixtures/🧭️vitest-routing/🔣️.json` has `config` = `../../🧪️tests/🎚️config/🟦️.ts`. Should be `../../🎚️config/🟦️.ts`.
6. `📦️packages/🟦️typescript/tsconfig.json` has `tsBuildInfoFile` = `../../../../../node_modules/.cache/tsconfig.cad.tsbuildinfo`. This is a generated cache, so low severity.

Full detail: `🗑️generated/refs.txt`.

## Top problems (summary)

1. Six broken relative paths in `✏️s/🧑‍💻dev/📐️cad` (wrong `../` depth in test fixtures; targets exist).
2. Three `command.*` references in `extrudeCrv.json` have no JSON definition (resolved only in Rust/TS engine code).
3. Duplicate ids: 4 `spatial.attribute` ids defined in two model definitions; 4 transformation files share `from_aec.building.structure`.
4. Nine ids are used as both `spatial.interaction` and `spatial.action` (`curve.line`, `curve.polyline`, `entity.createAnchor`, six `transform.*`).
5. Rust: zero `#[test]` in all 52 `[package]` crates; all 167 Rust tests sit at workspace level.
6. No `*.test.ts`/`*.spec.ts` files; TS tests are `🟦️.ts` files in `🧪️tests` (17 import vitest or bun:test).
7. 100 feature folders (depth ≤ 2) have no local test subtree, including `🔮️oracles`, most of `io/`, `schema/🧬️mutations/*`, and `editor/🎮️commands/*`.
8. i18n gap: 254 English-only labels in `📚️examples/⚙️machine/🔣️.json`; schema titles and descriptions in `io/📝️text/📸️snapshot` are English only. The 1,873 existing en/de objects are complete.
9. 37 actions and 22 interactions are not listed by any typology (candidate orphans, e.g. `building.wall.*`, `building.mushroomcolumn.*`, `measure.*`).
10. Paths are within limits (max 238 UTF-16 units inside the plugin, 0 over 240/256), but the Windows headroom is about 45 characters of repo-root prefix.
