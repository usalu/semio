# Localization (en and de) of the cad labels

Paths: `$A` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any`, `$P` = `✏️s/🔌️plugins/📐️cad`, `$K` = `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry`.

## Result in one line

Every shipped cad text that is data (169 asset JSON files) now carries `{native:{en,de}, reuse:{en,de}}`; all readers (Rust and TS) refuse a plain string; hard-coded English in TS/TSX and Rust UI paths is gone or was verified not to be rendered. The language-agnostic law test is red only for the 4 extension descriptors, which need regeneration from fresh wasm (listed below).

## Design (schema first)

- One shape: a text is the complete matrix `{native:{en,de}, reuse:{en,de}}`. Rust uses the existing `LocalizedLabel` (its `FromValue` already refuses a missing cell); TS got the twin `LocalizedLabel` in the new kernel module `$K/🏷️localized-label/🟦️.ts` (+ facade `📦️packages/🟦️typescript/📐️geometry/🏷️localized-label/🟦️.ts`, exported as `@semio-tech/s-spatial-kernel-ts/geometry/localized-label`): `parseLocalizedLabel` (null for a string, a missing or a blank cell), `resolveLocalizedLabel`, `localizedLabel(en,de)`, `dataLabel(text)` (runtime data), `localizedLabelAssetName`.
- No default language: the construct asset ids (`constructBasePlate…`) are identity, derived from the native English wording (`typology_asset_name` in Rust, `localizedLabelAssetName` in TS) and never rendered. A TS shell with no chosen language answers with that name, like `useLabel` answers with the key.
- Schema first: types changed before readers. Rust: `TypologySpec.label/description`, `ModelDefinitionManifest.label/description`, `AttributeDefinitionSpec.label` are `LocalizedLabel`. TS: `ModelDefinitionManifest`, `TypologySpec`, `AttributeDefinitionSpec`, `PropertyDefinitionSpec`, `StatDefinitionSpec` and `StatOutputSpec`, `TransformationSpec`, `ActionSpec`, `InteractionSpec`/`TransitionSpec`/label item `text`, engagement controls, `SpatialInteraction`, `SelectionOperationInteractionDef`, history `Modification.label`, `InteractionMessage.message`.

## Assets (handcrafted German, no script left behind)

169 files under `$A/📚️examples/🖼️assets/🏗️modelDefinitions`: 99 actions, 38 typologies (label + 34 descriptions), 10 attribute definitions, 3 stat definitions (label, description, 15 output labels), 9 model definitions, 10 transformations, 2 property definitions (propertyKinds, propertyDefinitions, transformations were not in the inventory but are labels too). The one-shot rewriting script lived in the scratchpad and is deleted; the typology names match the existing `CadLabels` words (Quader, Platte, Stütze, Träger, Wand, Außenwand, Hülle, Fenster).
Changes of English wording: camel-case ids used as action labels became words (`BoxTripletCommit` → `Box Triplet Commit`, `Scale1d` → `Scale 1D`), `ModelDefinition` (label of the shape definition) → `Shape`/`Form`, the transformation labels `Aec`/`Fem` → `AEC`/`FEM`. No code or test depends on the old texts.

## Readers

Rust: `$A/✏️editor/⚙️engine/🧬️typology/🦀️.rs` (new `typology_asset_name`, `spatial_typology_toggle_label` takes terminology and locale, `typology_object_pascal_from_label` keeps letters of every script), `🧲️picking/🎨️target-style` (`typology_toggle_row_label(id, terminology, locale)`), `🗣️terminology` (the 8 duplicate `typology_*` fields are gone, `typology_label` reads the typology asset; `TYPOLOGY_CATALOG` lost its English `label`), Cargo deps `semio-ui-locale` (typology, picking) and `semio-s-artifact-cad-cad-typology` (kit).
TS kernel: `📥️definition-catalog`, `🎨️typology`, `📊️stats`, `🔄️transformation-spec`, `🎰️interaction-spec`, `🧭️definition-ownership`, `🧷️selection-operations` (labels now come from the action assets instead of the id). TS cad: `🎬️actions` (`action-contract`, `action-execution`, `selection-targets`, `interaction-state`), `🧬️typology`, `🗿️artifact` (`interaction-catalog`, `interaction-model`, `interaction-runtime`), `🎰️stately`, renderer (`🗣️labels`, `🧾️repl-model`, `🎛️repl` and its `view-state`, `command-palette`, `engagement-keys`, `📋️repl-panes`, `🖼️display`).
Real bugs found on the way: the TS label display item (`LabelItem`) silently rendered nothing for the already localized interaction label texts (it only accepted a string); the TS interaction catalog, REPL rows and history typed the interaction label as `string` while the data was a matrix; the framework `normalizeEngagementActionText` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx`) dropped every non-ASCII letter (`Bestätigen` → `BestTigen`), now Unicode aware (ASCII behaviour unchanged, test line added in `🧪️owned-locale-detector-retirement/📚️shell-components-8`).

## Hard-coded English

| where | what | now |
|---|---|---|
| TS `🗣️labels` + `🎛️repl` + `📋️repl-panes` + `🧾️repl-model` | the 4 aria labels, section titles, object/kind/tool/attribute/property/stat counts and their plurals, interaction/state/rev line, step/selected/OK/Error status, severity words, primitive kinds, the two attribute-pane hints, undo/redo "Interaction input" | `cad.repl.*` bundle keys en and de (about 40 new) via `registerUiTranslationBundles`; asset text through `useCadLabelText` |
| TS `selection-targets` gumball groups | 6 labels | `localizedLabel(en,de)` (the export `CAD_GUMBALL_GROUPS` has no consumer) |
| TS `interaction-state` | Height, Distance, Angle, Radius, Value | `localizedLabel(en,de)`; option labels are data |
| TS `interaction-runtime` | 6 diagnostics | `localizedLabel(en,de)`, `commitFailed` carries the thrown text as data |
| Rust window titles `Shape`/`Energy`/`Structure Classic`/`Building`, viewer `Shape` | layout `title` | removed (`None`): the layout title is only read for extra instances (`collect_instance_titles`); the window kind's own `LocalizedLabel` (Form, Energie, …) is what the window shows. A static layout has no locale, so the `pane_*` fields cannot be applied there |
| Rust kit typology labels | `TYPOLOGY_CATALOG.label` | removed; names come from the typology asset |
| Rust `Committed {count} object(s)` | machine key of `engagement_step`, already worded per viewer in `engagement_step_text` (`step_committed`) | unchanged, not UI text |
| Rust command `display_name` (config, window config, transient, presence) | `&'static str` of the framework mutation descriptor | not rendered: history rows show `Mutation::label()` (a `LocalizedLabel`), `display_name` only becomes the stored `MutationMeta.label` (checked in `store` ledger and batch fold). Left as is, framework type |
| Rust faults | 4 user-reachable faults without notice | notices en/de added in `📣️fault-notices` (`cad.apply-transformation-unavailable`, `cad.object.pane-uncomposed`, `cad.action.flag-value-required`, `cad.export.empty-pane`) with params set where the code builds the fault (transform, object, command-from-action). Media-export `ValueError::literal` texts are invariants, not UI |
| extension `cad.computer` payload `label` | 4 plain strings | `LocalizedLabel::native(en,de)` in the four extension `🦀️.rs` (AEC Building/AEC Gebäude, AEC Building Energy/AEC Gebäudeenergie, AEC Building Structure/AEC Gebäudetragwerk, Spatial Shape/Raumform). The payload field is not read by any consumer today |

Not changed on purpose: the JSON-Schema `title`/`description` of `🚪️io/📝️text/*`, `🧬️schema/**` and the mutation `displayName` (CadSnapshotText…): they are schema type names and developer docs, JSON Schema draft-07 requires a string and the generated Rust/TS types are keyed on them; nothing renders them. The machine statechart example (254 labels) is not rendered in the cad UI. Attribute enum option values (`window`, `door`, `exterior`…) are data values shown as stored. The default node label `Node {n}` created by `addNode` is stored text in the document (no locale at command time): open.

## Law tests

- `$A/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🌐️languages/🐍️.py` (standard-library oracle) now walks every asset kind: any `label`, `description`, `prompt`, `text` that is not the complete matrix, or lacks en or de, or is blank, fails; also the exact file count per kind, the 85 percent translated share, and the 4 extension descriptors. Run: `python3 -I 🐍️.py`.
- Rust `every_label_and_description_carries_english_and_german` (typology crate, counts 100 texts), `asset_names_derive_from_the_native_english_wording_in_every_language`, toggle label tests in en and de, `äußere Wand` pascal case.
- TS `every shipped label and description carries English and German and rejects a plain string` (core-interactions registries, 250+ texts) and `words the status row and the transitions in the viewer's language` (renderer); stat test updated to the matrix.
- Fixture `$K/🧪️tests/🧫️fixtures/🔌️contributions/🔣️.json` labels are matrices now (layering law).

## What ran

| check | result |
|---|---|
| `python3 -I 🐍️.py` | 235 files, 873 texts, 815 translated, 8 defects: all 8 are the 4 extension descriptors (`🧩️component/🔣️.json`, 2 payload labels each), red until regenerated |
| `repo typecheck` plugin cad + spatial-kernel (233 files) | only the 3 existing errors (`semio/🌊️session/🧪️tests`, missing wasm module); 0 new |
| `repo typecheck ✏️s/🧑‍💻dev/📐️cad` | 1 existing error (missing `cad_geometry.js` binding) |
| vitest (`bun vitest.mjs run --config 🧑‍💻dev/📐️cad/🧪️tests/🎚️config`) renderer, artifact (core-interactions), stately, actions, runtime | 5 files, 232 tests passed (2 first-run failures were my own: a count `>` that is `>=`, and the framework ASCII normalizer, fixed) |
| vitest core-vec/geometry, layering, inferences | 3 files, 71 passed |
| `cargo test -p …cad-typology -p …cad-picking` | typology 25 passed (3 new), picking 46 passed |
| `cargo check --tests` kit, panels, modes, commands, interaction, editor | finished, no error |
| `cargo test` panels, kit, modes, interaction, editor | not run: two tries queued more than 12 minutes behind other builds on the `cad-test` artifact lock. Compile of all their tests is proven by the `check --tests` row. The German catalogue test (`Typologien`, `Quader`, `Platte`, `Stütze`, `Träger`, `Wand`, `Außenwand`) in `$A/✏️editor/📌️panels/🛍️catalogue/🧪️tests/🔬️unit` is the one to run first: `cargo test -p semio-s-artifact-cad-cad-panels --lib catalogue` |

Not run: the wasm/hub build, a browser pass, the Rust tests of the `viewer` crate (only `title: None` changed there).

## Open and for others

- Wasm agent, regenerate descriptors from fresh wasm (manifest payload label changed): `$P/🧩️extensions/🏢️aec-building/🧩️component/🔣️.json` and `🛂️.descriptor.semio`, `…/🔥️aec-building-energy/…`, `…/📐️spatial-shape/…`, `…/🏛️aec-building-structure/…`. The cad editor and viewer components need a rebuild too: the asset JSON is embedded with `include_str!` and the default layout (no titles) is part of the manifest.
- Files owned by others: none of `🎮️commands/📥️io`, panels artifact paging or the interaction commit code was edited; the `cad.export.empty-pane` notice was added in `📣️fault-notices` without touching the io file.
- `Cargo.lock` files change through the two new workspace dependencies.
- Not done: German for `Node {n}` (see above); machine example labels.

## Files changed

Assets: 169 JSON under `$A/📚️examples/🖼️assets/🏗️modelDefinitions`; fixture `$K/🧪️tests/🧫️fixtures/🔌️contributions/🔣️.json`.
Rust (`$A/✏️editor` unless noted): `⚙️engine/🧬️typology/🦀️.rs` (+tests, +Cargo.toml), `⚙️engine/🧲️picking/🦀️.rs`, `🎨️target-style/🦀️.rs`, tests, Cargo.toml; `🗣️terminology/🦀️.rs`; `🧰️kit/🦀️.rs`, Cargo.toml; `🎭️modes/✏️edit/🦀️.rs`; `$A/👁️viewer/🎭️modes/👁️view/🦀️.rs`; `📣️fault-notices/🦀️.rs`; `🎮️commands/🔄️transform/🦀️.rs`, `🎮️commands/🧱️object/🦀️.rs`; `⌨️command-from-action/🦀️.rs`; the four `$P/🧩️extensions/*/🦀️.rs`.
TS kernel: new `🏷️localized-label` module + facade + `package.json` export; edits in the 7 modules above.
TS cad and tests: as listed under Readers, plus `🗿️artifact/🧪️tests/…core-interactions/{🕰️history,🗂️registries/📚️loading,📜️docs,🔧️diffs}`, renderer tests `🔎️repl-engagement-and-search`, `📊️model-stats-pane`.
Framework: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx` and one test line.
Python law test: `$A/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🌐️languages/🐍️.py`.
Logs: `🗑️generated/localization-*.log` and `localization-ts/` (delete when the ticket closes); scripts `localization-run-tests.sh`, `localization-rust-chain.sh` stay.
