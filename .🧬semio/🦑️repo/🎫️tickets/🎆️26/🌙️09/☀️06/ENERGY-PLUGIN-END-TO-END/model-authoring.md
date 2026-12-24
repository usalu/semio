# Model authoring through the tree and inspector

State: code written, **not compiled and not tested** (build pause). No claim below is verified by a build.

## Built

1. One id allocator over all entity collections (`catalogue::next_entity_id`), one over the five schedule collections (`next_schedule_id`). `create-zone`, `create-surface` and every catalogue create use it. The collection-local `next_entity_id` helpers are removed.
2. Entity catalogue (`✏️editor/🕹️interaction/🗂️catalogue`): one family table (`🔣️.json`, schema beside it) plus the mutation leaf schemas drive listing, target ids, forms, reference pickers, list members, create, delete and field edits for 42 collections, the ground temperatures and the airflow network. New commands `create-entity`, `delete-entity`, `set-entity-field`, `insert-library-item`.
   - Tree: every collection is a pickable row; schedules are `s<id>`, room air models `r<zone>`, adjacencies `a<a>-<b>`, output variables `o<index>`.
   - Inspector: hand-written forms kept where they existed, generic schema form for the rest; add, delete, adjacency and library verbs.
   - Delete refusals list what still refers to the entry, in both languages.
   - New mutations `create-glazing-material`, `delete-glazing-material`, `create-gas-material`, `delete-gas-material` (binary tags 309-312), with registrations, Python oracle functions and test sources (`🐍️add-glazing-gas-mutations.py`).
   - `create-construction` and `add-construction-layer` now accept glazing panes and gas gaps; before, no glazing construction could be authored. This needed `GlazingMaterials`/`GasMaterials` reference collections and multi-collection membership references in the native mutation code.
3. Library (`🗂️catalogue/📚️library/🔣️.json`): 31 entries, each with its source.
   - EnergyPlus 25.2.0 `datasets/ASHRAE_2005_HOF_Materials.idf` (10 opaque materials; absorptances are EnergyPlus defaults).
   - `datasets/WindowGlassMaterials.idf`, `WindowGasMaterials.idf` (4 panes, air and argon 13 mm; the two double glazing assemblies arrange dataset layers).
   - ANSI/ASHRAE 140 constructions with the values of the repository's BESTEST catalogue.
   - `testfiles/RefBldgSmallOfficeNew2004_Chicago.idf` (schedules, office people/lighting/equipment/infiltration, thermostat and ideal loads). People sensible/latent 0.6/0.4 are editor starting values, noted in the entry.
   - The upstream values were read through a page-summarising web fetch, not from a downloaded file.
   - Catalogue starting values of newly created entries are not standard values.
4. Live problems (`🗂️catalogue/🔎️problems`): references, schema bounds and the structural rules of `Model::validate`, in English and German; a problem row selects its entity. Coverage notes and findings come from the engine's `coverage::DECLARATION` / `coverage_findings`.
5. Messages: inspector, reducer and bridge faults carry English and German. Selection: tree rows set `selected`, which the React tree publishes as `aria-selected`; the `●` glyph is gone, hover keeps `○`. The wgpu renderer was not examined.

## Needs a build, in this order

1. `repo run @semio-tech/dsl-derive-rs:generate` (mutation authority and schema document index for the 4 new leaves).
2. `SEMIO_ENERGY_WRITE_FIXTURES=1` run of the window-layer mutation tests (the 8 new fixture quintets do not exist yet; the feature table, oracle catalogue and Rust scenarios already reference them).
3. `cargo check --all-targets` of: mutations (window-layer, construction, native, native-derive), editor interaction, commands, inspector, panels, editor.
4. Tests of: interaction, panels, editor, the mutation fixture tests, `mutate-energy-model-1` (Python second implementation).

## Not verified / known gaps

- Nothing compiled or run. Browser not opened.
- Construction fixtures or oracles that assumed glazing layers are refused may need updating.
- Counts hard-coded in tests (number of mutations, catalogue kinds) may need updating.
- Problems are recomputed on every render of the unselected inspector; large models were not measured.

## Files changed

Base `A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. Other agents edit the same checkout, so `git status` also shows their files.

- New: `A/✏️editor/🕹️interaction/🗂️catalogue/` (`🦀️.rs`, `🔣️.json`, `🧬️schema/`, `🔎️problems/`, `📚️library/`, `🧪️tests/`), `A/✏️editor/📌️panels/🔍️inspection/🗂️entities/🦀️.rs`.
- Editor: `🕹️interaction/🦀️.rs` and its `Cargo.toml`, `📌️panels/🗿️artifact/` (+ tests), `📌️panels/🔍️inspection/🦀️.rs` (+ tests), `🔍️inspector/🦀️.rs`, `🎮️commands/🦀️.rs`, `🧮️reduce-and-helpers/🦀️.rs`, `📚️examples-and-manifest/🦀️.rs`, `🟦️.ts`, structure window `🟦️.ts`, `🧪️tests/🔬️unit/🔍️inspector-and-verb-laws/🦀️.rs`.
- Mutations: `🥂️window-layer` (4 new leaves, `🦀️.rs`, `Cargo.toml`, `🟦️.ts`), `🏗️construction` (diffs, inverses, two schemas, `🦀️.rs`), `🧳️native/🔗️reference`, `🧳️native/📋️membership`, `✨️derive` (membership, schedule, create rules, schema), aggregate `🦀️.rs`, `🔣️.json`, `🛰️.proto`, `🔗️.graphql`, `🟦️.ts`, mutation test registries.
- Registrations: `🚪️io` grammar and protocol files, `🔮️oracles/🔣️.json`, `🧪️tests/🏛️mutate-energy-model-1` (feature, kinds, two Python oracles, Rust scenarios).
- Snapshot: removed the unused collection-local `next_entity_id` and its tests (`📸️snapshot` native, reference, composition test).
- Ticket: `model-authoring.md`, `🐍️add-glazing-gas-mutations.py`.

## Tests

No build or test was run. Checks run: `rustfmt` parse of changed Rust files (no syntax errors in these files), JSON parse of the changed schemas and catalogues, Python `ast.parse` of the two changed oracle modules.
