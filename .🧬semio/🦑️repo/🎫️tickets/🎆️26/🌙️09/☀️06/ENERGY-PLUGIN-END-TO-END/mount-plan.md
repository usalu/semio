# Mount plan (wave A + wave B)

## Crate splits applied (`crate-splits.md` §1, §2, §4; on top of every line below)

| Now | Holds | Consequence for the lines below |
| --- | --- | --- |
| `…-editor-window-model-gestures` (`M/🧵️gestures`, `M/🫧️transient`) | planners, session, gesture state, `WINDOW_KIND_ID` | inside it `crate::X` is `gestures::X`; `crate::model` / `crate::scene` are the engine crates |
| `…-editor-window-model` (rest of `M`) | 3d model window; `gestures` and `transient` re-exported | inside it `crate::gestures::…`, `crate::transient::…`, `crate::config::…` replace `crate::windows::model::…` |
| `…-editor-window-results` (`R`) | results window | `crate::…` replaces `crate::windows::results::…`; simulation tool id is `crate::session::ENERGY_SIMULATION_TOOL_ID` |
| `…-mut-model-weather` (`MU/🔋️model/⛅️weather`) | `WEATHER_LINK_ROLE`, bind/unbind, then the three 1c leaves | `crate::model_weather_mutations` for the five weather mutations |
| `…-mut-window-layer-gas` (`MU/🥂️window-layer/🎈️gas`) | five gas-material leaves | `window_layer_gas_mutations::` for them |

A dependency or `extern crate` that a line below adds for a file under `M` or `R` goes to that window crate's manifest and root, not to the edit crate. Window files cannot use `crate::tools`, `crate::windows::*` or the edit root; shared ids live in the commands or session crate. Tests named `ed-edit` for window code run in `ed-window-model`, `ed-window-model-gestures` or `ed-window-results`.

## Step 0 (window-kits Source budget): no package split, mount row 11 where it is

Counted with `🐍️window-kits-source-count.py` (equals the admission's own `readRustSourceClosureV1`, run with bun on the present `lib`/`test` cfg). The limit is 262144.

| Crate closure | `lib` bytes (files) | `lib` + `test` cfg bytes (files) |
| --- | --- | --- |
| `semio-plugin-window-kits` today | 132381 (9), 50% | 156527 (16), 60% |
| chart removed | 120485 (8) | 141655 (14) |
| **readout mounted in window-kits (row 11)** | **141214 (10), 54%** | **168757 (18), 64%** |
| chart + readout as own crate (not needed) | 20729 (2) | 27102 (4) |
| `semio-plugin-window-kits-rich` today | 161898 (5), 62% | 182231 (7), 70% |

- What counts (`…/🏃️process/📦️artifacts/🏗️native-build/📥️source/{🟦️.ts,🎟️admission/🟦️.ts}`, `…/🏗️build/🚧️limits/🦀️crates/🟦️.ts`): raw bytes of the `.rs` files reached from `[lib] path` through cfg-selected `mod`/`include!`, per compiler unit, so the test unit counts its test modules; `include_str!` data does not count (own ceiling); files of another package do not count. Limits: min(repo policy, crate table) = 262144 bytes, 32 files, 4000 active lines; warning above 90%; breach refuses before cargo (`process.source.boundary-exceeded`).
- The ~288 KB is the folder `🪟️window-kits` including `🌳️tree`, `📊️table`, `🌍️world3d`, `📃️document`: those are already the `🧱️rich` crate. Nothing is over the limit and row 11 stays far below it.
- Row 11's mount lines (step 2, `wave-b.md` Mounts 1 to 3) are unchanged.

Only if `window-kits` ever nears 235929 bytes (90%), split the chart kit, which uses nothing of its parent crate (`K` = the `🪟️window-kits` folder):

1. New `K/📈️chart/📦️packages/🦀️rust/Cargo.toml`: copy of the `🧱️rich` one with `name = "semio-plugin-window-kits-chart"`, `id = "plugin-window-kits-chart"`, description "Chart window kit and hover readout of the plugin SDK", `[lib] path = "../../🦀️.rs"`, `workspace` unchanged (same depth). Dependencies: `semio-plugin-interaction`, `semio-plugin-window-transient`, `semio_ui_contract`, `semio_ui_scene` (same `../` paths as rich), `semio-ui-locale`, `serde_json`; dev `semio-ui-contract-values` (`testkit`) if the tests need the arena. Keep `[lints]` and `[features] artifact-app-testing = []`.
2. New `K/📈️chart/📦️packages/🦀️rust/📋️project.json`: `{"name": "@semio-tech/plugin-window-kits-chart-rs", "tags": ["scope:framework", "language:rust"]}`. No source file moves: `📈️chart/🦀️.rs`, `🧪️tests`, `🎯️readout` stay.
3. `K/🦀️.rs` (~line 921): replace `#[path = "📈️chart/🦀️.rs"]` + `pub mod chart_kit;` with `pub use semio_plugin_window_kits_chart as chart_kit;`. `K/📦️packages/🦀️rust/Cargo.toml`: add `semio-plugin-window-kits-chart = { path = "../../../📈️chart/📦️packages/🦀️rust" }` and `"semio-plugin-window-kits-chart/artifact-app-testing"` to its `artifact-app-testing` feature. Callers keep `semio_plugin_window_kits::chart_kit::…`.
4. Root `Cargo.toml` `members` (next to line 659): `"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📈️chart/📦️packages/🦀️rust",`. Every `Cargo.lock` that holds `semio-plugin-window-kits` gets the new package: regenerate with `repo dependencies lock`, never by hand.
5. Registries that list the rich package: `📋️build-owners.json` (add the `-chart-rs` row before the `-rich-rs` one). Its other mentions are fixtures to re-check by their own tests: `…/🏗️native-build/📏️paths/🧪️tests/🧫️fixtures/🔣️.json`, `…/🧊️wgpu/🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/🔣️.json`; also `…/🔌️plugin/🧪️tests/📦️units/📋️feature-consumers.json` lists window-kits feature consumers. No TypeScript change (the kit has no TS twin).

Sources: `wave-a.md` (with the rewritten row 1 of 20:16 local), `wave-b.md`, `ledger-layout-row13.md`, `engine-next-edits.md`. Anchors checked by reading the live source; nothing compiled. This file gives the order and the **corrections**; the code to paste stays in the sources.

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `A/✏️editor`, `W` = `E/🎭️modes/✏️edit/🪟️windows`, `M` = `W/🧊️model`, `C` = `M/🎚️config`, `R` = `W/📈️results`, `S` = `A/🧵️simulation-session`, `G` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`, `L` = `G/🧾️results/📒️ledger`.

Test: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path <✏️s/🔌️plugins/🔋️energy/Cargo.toml | A/../…/🔋️model/Cargo.toml> -p <crate> --jobs 2`. Crate short names: `ed-X` = `semio-s-artifact-energy-model-editor-X`, `editor` = `semio-s-artifact-energy-model-editor`, `session` = `semio-s-artifact-energy-model-session`, `eng-X` = `semio-s-plugin-energy-engine-X`. After any `Cargo.toml` edit: `repo dependencies lock` before the build.

## First mount: two conditions

1. The compact move (`move-selection`) is NOT part of the first mount: its retained preparation is unwritten. Until it lands, large moves use the present path (3,000 operations for 500 zones). Order once crates compile (energy-browser, own cargo slot after energy-editor's check): stepwise move planner without the quadratic passes (with the oracle's cases), then `GeometryRowsPreparation`, then door rows (2a) after doors are mounted.
2. No browser build is called usable before BIM's guard (nothing is saved that does not open) is live.

## Compact gestures: `apply-batch` (402, proto 1102) and `apply-arrangement` (403, proto 1103)

**Not part of the first mount.** Part of the one schema change; both need their retained preparation first (the aggregate is `retained`, and no existing preparation category spans several collections; same gap as `move-selection`). Do not mount either without it. `A/🧬️schema/🧬️mutations/🧺️bulk/`: `🧾️apply-batch` (descriptor, schema, reference Rust: payload, diff, inverse; test), `🗺️apply-arrangement` (descriptor, schema only), `🟦️.ts`, crate manifest; fixtures `A/🧪️tests/🧫️fixtures/🧬️mutations/🧺️bulk/`. Checks: `🐍️bulk-mutation-oracle.py` (independent), `node 🧪️bulk-mutation-schema.mjs` (Ajv); both pass. No Rust compiled.

| Mutation | State | Missing |
| --- | --- | --- |
| `apply-batch` | design only (reference Rust needs a compiler) | retained preparation: replay of the groups on a working model across any collection; `ArtifactOperationTargets` over `ids()` |
| `apply-arrangement` | design only | move `M/🧵️gestures/🛠️plan/🗺️arrange` with `match_zones`, `split`, `apply_split`, `exposed_class` and `next_entity_id` into `🧭️selection/🧮️kernel`; Rust payload, diff (copied zones, surfaces, windows, then the 13 `CARRIED_FAMILIES`; ids from `next_entity_id` in that order, name `"{source} {id}"`), inverse (an `apply-batch` of deletes, or the old vertices when in place); preparation |

Mount, after the move leaf, ordinals and lines at the END of every list:

1. Workspace `members` and `[workspace.dependencies]`: `semio-s-artifact-energy-model-mut-bulk`; aggregate dependency; `repo dependencies lock`.
2. `🧬️mutations/🦀️.rs`: `ApplyBatch(crate::bulk_mutations::ApplyBatch)`, then `ApplyArrangement(…)`; `KINDS`, `DIRECTORIES` (`("apply-batch", "🧺️bulk/🧾️apply-batch")`), `wire_probes()`. The batch leaf needs `From<ApplyBatch>` and `FromValue` of the aggregate only; it names no sibling crate.
3. `🛰️.proto`: `ApplyBatch apply_batch = 1102;`, `ApplyArrangement apply_arrangement = 1103;` with `message BatchGroup { string mutation = 1; uint32 count = 2; google.protobuf.Struct shared = 3; google.protobuf.Struct columns = 4; }` (use the file's existing open-value type if it has one), `message ApplyBatch { repeated BatchGroup groups = 1; }`, `message ApplyArrangement { repeated uint32 ids = 1; oneof arrangement { … the five cases of the JSON Schema } }`.
4. `🔗️.graphql`: `type BatchGroup { mutation: String! count: Int! shared: JSON! columns: JSON! }`, `type ApplyBatch { groups: [BatchGroup!]! }`, `type ApplyArrangement { ids: [Int!]! arrangement: JSON! }`, both in the union. `🟦️.ts`: re-export from `🧺️bulk/🟦️.ts` into the union. Text grammar, binary, oracle catalogue: as any kind; ledger rows 1102, 1103.
5. Test: fixtures crate `[[test]]` for `🧺️bulk/🧾️apply-batch/🧪️tests/🦀️.rs`.
6. Editor, then: every gesture that emits more than one mutation ends in `vec![compact(&sorted_by_kind)?.into()]` (multi-edit `reduce_selected`, `bundle_emit`, match-zones, delete of a selection, weather import). Sort by kind only where the order stays valid (deletes: children first). `arrange_emit` emits `apply-arrangement` instead of `spell`.

Proto 1104-1109 and tags 404-409 stay free.

## Rules that hold for every step

1. **Command enum** (`E/🎮️commands/🦀️.rs`): the binary ordinal is the declaration order, asserted equal to `ENERGY_MODEL_AUTHORED_TOOL_IDS`. 52 variants now (ordinals 0..51, `ExportResults` last). **Every new variant goes to the END of the enum and its id to the END of the authored list**, whatever the source note says ("after `MatchZones`", "next to `SET_DRAW_HEIGHT`", "beside `SET_RESULT_FIELD`", "next to `INSERT_LIBRARY_ITEM`" are all overridden). Document verbs also go to the END of `ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS`. `action_id` and bridge arms: anywhere.
2. **`E/🟦️.ts`**: same ids appended to `ENERGY_MODEL_AUTHORED_TOOL_IDS`; non-document ids also to `ENERGY_MODEL_UNPUBLISHED_TOOL_IDS`.
3. **Law test** `E/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs` (lane match ~70): every non-document id that is not `HostOnly` needs an arm **before** `_`; row 1's arms also before the document arm.

| Ord | Verb | Step | Keys | Lane | TS unpublished |
| --- | --- | --- | --- | --- | --- |
| 52-54 | `hide-zones`, `isolate-zones`, `show-all-zones` | 3 | `h`, `i`, `shift+h` | WindowConfig | yes |
| 55-56 | `view-plan`, `view-3d` | 4 | `shift+p`, `shift+o` | WindowConfig | yes |
| 57-61 | `copy-zones`, `array-zones`, `mirror-zones`, `rotate-zones`, `stack-storeys` | 8 | – | Artifact | no |
| 62 | `apply-library-bundle` | 9 | – | Artifact | no |
| 63-65 | `read-weather-station`, `store-weather-station`, `open-weather-file` | 10 | – | EphemeralWrite, EphemeralWrite, HostOnly | yes |
| 66 | `set-result-period` | 12 | – | WindowTransient | yes |
| 67 | `set-unit-system` | 14a | – | Config | yes |
| 68-70 | `start-parametric-runs`, `advance-parametric-run`, `cancel-parametric-runs` | 15 | – | WindowConfig+Config | yes |
| 71 | `apply-parametric-variant` | 15 | – | Artifact | no |
| 72 | `discard-parametric-runs` | 15 | – | WindowConfig+Config | yes |
| next free | `import-weather-file` | 1c D.1 | – | HostOnly | yes |
| next free | `add-door` (also `…_DOCUMENT_TOOL_IDS`) | Doors UI | – | Artifact | no |

The numbers are mount-order counts, not reservations: the last two rows take whatever is next when they land (1c D.1 lands early, so the rows above then shift by one). See Review 2, R1.

A skipped step shifts later ordinals down: take the next free one.

**Double claims:** no action id, key binding, message key, node id or binary tag is claimed by two rows. Existing chords are `escape`, `enter`, `mod+shift+n/s/g`. Window-config mutation tags: `set-camera`, `set-hidden-zones` (step 3), `show-view`, `restore-view` (step 4), in that order. Config mutation `ChangeUnitSystem` is third (the `11` in row 15 A4 is the length of `"unit-system"`, not a tag). `energy.model.3d.window-required` is shared on purpose; step 3 rewords only its text in `C/🦀️.rs::addressed`.

## Corrections to the source notes (each found in the live source)

| # | Where | Problem | Do |
| --- | --- | --- | --- |
| K1 | rows 3, 9, 2 in `E/🎛️retained-commands/🦀️.rs` | row 14 renames `_interaction` to `interaction` | write `interaction` |
| K2 | row 2, dispatch | the note passes `&[]` from `reduce`; the retained route (the live one) would ignore the selection (`🧬️original` only diverts gesture commands) | also add to `energy_model_reduce`, before the last expression: `if arrange_reduce::handles(command) { return arrange_reduce::arrange_emit(command, &<the ArtifactView of the last line>, <selection ids as in the row 9 line>, _context.and_then(\|c\| c.view_state.as_deref())); }` |
| K3 | row 13, results crate | `📊️results/🗓️monthly` implements `crate::scene::EnergySceneColors`; `ed-results` has no scene dependency (orphan rule: the impl cannot move) | `E/📊️results/📦️packages/🦀️rust/Cargo.toml`: `semio-s-plugin-energy-engine-scene = { workspace = true }`; `E/📊️results/🦀️.rs`: `extern crate semio_s_plugin_energy_engine_scene as scene;` |
| K4 | row 9 item 5 | `inspector_action` is private to the commands crate | put it in `inspector_action_definitions()` (`E/🎮️commands/🦀️.rs` ~767, after the `INSERT_LIBRARY_ITEM` entry); only `action_describe` goes to `📚️examples-and-manifest` |
| K5 | rows 9, 13 | TS list not mentioned | rule 2 |
| K6 | rows 13, 15 | law arms: row 15's not mentioned | `SET_RESULT_PERIOD` into the `WindowTransient` arm; `simulation::SET_UNIT_SYSTEM_ACTION_ID` (re-export) into the `Config` arm |
| K7 | rows 5/7 vs `engine-next-edits.md` §2 | two versions of `step_zone_sizing`; §2 also declares `ZONE_SIZING_BYTES` | method body from `wave-a.md`, `Size` arm from §2; the constant already exists in `📐️sizing-basis`, do not redeclare. Sizing `Cargo.toml` is `G/📏️sizing/📦️packages/🦀️rust/Cargo.toml` |
| K8 | row 8 step 13 | `_cfg` | `cfg` (already fixed in the note) |

## Steps

Step 0: engine and artifact compile and tests are green, lock files fresh. No `wasm32` build until energy-main says so.

### 1. Ledger layout: rows 5, 7 and the engine half of 13 (one change)
Sources: `wave-a.md` "Rows 5 and 7"; `ledger-layout-row13.md`. K7.
- `L/🦀️.rs`: mounts `sizing_basis`, `setpoint_band` before `factors`, and `#[path = "🚰️water-volume/🦀️.rs"] mod water_volume; pub use water_volume::*;` (Review 2, R2); `SIZED_AT=48`, `FACES_AT=52`; `ZONE_COUNTERS` 7→9; `ZONE_SUMMARY_BYTES` + `ZONE_SIZING_BYTES`; `LedgerPlan { sizing, faces }`; `extent` = directory (+ `sizing_basis_bytes`) + … + `face_block_bytes`; `admit` writes the basis before the book and the face block after the series; `begin_hour`, `record_zone`, `record_sizing`, `record_face`.
- `L/👁️view/🦀️.rs`: basis, zone fields, `sized`; final length check `offset + face_block_bytes(F)`; `FaceMonths`.
- `G/📏️sizing/🦀️.rs` (mount `basis`) + its `Cargo.toml` (dev `serde_json`); `G/🌰️kernel/{⚙️config-and-state,🧮️zone-balance}`; `G/🧪️sim/{🦀️.rs,🔍️pipeline,🏃️run}` (pipeline: setpoints, `plan.sizing`, `step_zone_sizing`, `record_face`).
- `LedgerPlan` literals get `sizing: None, faces: …`: `L/🧪️tests/🦀️.rs`, `E/📊️results/📑️report/🧪️tests/🦀️.rs`. `ZoneHour` literal gets the two setpoints.
- Test: `eng-results`, `eng-sizing`, `eng-kernel`, `eng-sim`, `ed-results`.

### 1c. Weather carried by the model (directly after the ledger step, before doors and HVAC inputs)

**NOT MOUNTED.** Until `several_imports_with_undo_and_redo_always_save_and_load` and `two_concurrent_imports_converge_on_one_whole_file_and_load` have run green, no window entry imports a file and the simulation window keeps saying that your own weather is not available (A).

The weather is part of the model document (`document-size-limit.md`: 8 MiB in the React shell), not an owned member. New files, unmounted, nothing compiled: `P/📎️embedded/` (codec, schema, tests, fixture), `A/🧬️schema/📸️snapshot/🌦️imported-weather/` (types, schema), `A/🧬️schema/🧬️mutations/🔋️model/{⛈️select-imported-weather,🌨️set-weather-column,🌩️clear-imported-weather}/`, `S/🌦️weather/📎️imported/`, `S/🧪️tests/🔬️embedded-weather/`, `W/📎️own-weather/`, `E/🧪️tests/🌦️imported-weather-laws/`. (`P` = `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw`, `W` = `E/🎭️modes/✏️edit/🪟️windows/⚡️simulation`.) Oracle `🐍️weather-embedded-oracle.py`: 19 cases; Denver stored 75136 B in 15 columns, largest 9787 B; incompressible leap year at most 37057 B per column.

#### Edit path of one import (one edit: 1 select + 15 column operations)

| Step | Bound | Result (read from source, not run) |
| --- | --- | --- |
| Guest block of 64 KiB | one operation per column, ≤ 37057 B worst case | each operation fits. The snapshot pack and the history of a document that holds weather exceed 64 KiB as one buffer, as every large model already does; the constant is not enforced on these paths |
| Operation / edit / backbone | `ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` 258048, edit 64 MiB, cut 262144 | 16 operations, about 76 KB: fits |
| History on load | binary 80 MiB, text 1 MiB (`DOCUMENT_ARCHIVE_HISTORY_LIMITS`) | operations are binary: fits |
| 4096 B string decoder (`ARTIFACT_ENVELOPE_HISTORY_ENTRY_BYTES`) | owned SPR edit decoder | no production caller found (only exports and tests) |
| 128 KiB retained snapshot | `ARTIFACT_ENVELOPE_RETAINED_SNAPSHOT_MAXIMUM_BYTES` | used by process3d only; does not count Energy |
| Energy command limits | `ENERGY_MODEL_RETAINED_RAW_BYTES` 262144; work extent walks `snapshot.model` | the file goes through the paged file route, not a command argument; weather sits **beside** `model`, so it is not counted |

#### A. Mountable now: the honest notice

`W/🦀️.rs`, `weather_controls`, directly after `let mut controls = Vec::new();`:
```rust
    controls.push(semio_plugin::tree_item_with_action("energy-weather-own-unavailable", ui_label(say(locale, "Your own weather files are not available yet. Choose a built-in weather source or a linked EPW artifact that is open.", "Eigene Wetterdateien sind noch nicht verfügbar. Eine mitgelieferte Wetterquelle oder ein geöffnetes, verknüpftes EPW-Artefakt wählen."))?, None, energy_model_action(CLEAR_WEATHER_FILE_ACTION_ID, None)?)?);
    if let Some(item) = controls.last_mut() { item.disabled = true; }
```
Step D removes these lines.

#### B. Codec (changes no document)

1. `P/🦀️.rs`, before `#[cfg(test)]`: `#[path = "📎️embedded/🦀️.rs"]` / `pub mod embedded;`
2. `P/Cargo.toml` `[workspace.dependencies]` (`F` = `../../../../../🧰️framework/🔨️modules`): `semio-framework-deflate`, `semio-framework-hash`, `semio-framework-io-base64` (`F/🗜️deflate`, `F/🔏️hash`, `F/🚪️io/🔤️base64`, each `…/📦️packages/🦀️rust`); in the package manifest the first two under `[dependencies]`, base64 under `[dev-dependencies]`; `repo dependencies lock`.
3. Test: `-p semio-s-plugin-energy-epw`, filter `embedded`.

#### C. Schema, state, run

1. Snapshot, schema first: `importedWeather?` (`🌦️imported-weather/🔣️.json`) beside `weatherLink` in every facet; mount `🌦️imported-weather/🦀️.rs` as `snapshot::imported_weather`. Native `🧬️original`: `pub imported_weather: SealedShared<Option<ImportedWeather>>` (shared, so other edits copy no columns), **not** inside `model`. Then every place that handles `weather_link`: reference, state, genesis (one more `seal!`), carrier, pack, diff, text grammar, binary, SQLite (one `energy_imported_weather` row, 15 BLOB columns), descriptor, `EnergyModelLinkSlots`.
2. Diff: `EnergyImportedWeatherDelta { Selected { source }, Column { column, data }, Cleared }`, field `imported_weather`. `Selected` keeps the held columns.
3. Invariant: never both `weatherLink` and `importedWeather`; `bind-weather-file` also clears the weather; its inverse answers `select-imported-weather` and the 15 columns when the base held them.
4. Mutations: mount the three leaves in `🔋️model/⛅️weather/🦀️.rs` (leaf `#[path]`s prefixed `../`; their dependencies are in that manifest) and the aggregates (`crate::model_weather_mutations::…`), numbers as recorded in `📓️mutation-tag-ledger.md` (ledger/proto 13, 14, 15; `binaryTag` 313, 314, 315; each leaf has its `🔣️.json` descriptor), vectors `applies`/`refuses`/`no-op`, and the native-derive category `weather-source` (the leaves carry no `EnergyNativeMutation` derive yet).
5. `S/🦀️.rs`: `#[path = "🌦️weather/📎️imported/🦀️.rs"] pub mod weather_imported;` `EnergyWeatherSource::Imported` ("Imported weather file" / "Importierte Wetterdatei", `WeatherRunPeriod`, no artifact id); in `for_document` (`S/🧵️run-job/🦀️.rs`, not `S/🦀️.rs`), before `let Some(link) = … else` (a model with imported weather has no link), when `snapshot.imported_weather` is set: `job.linked_weather = Some(LinkedWeather::captured(weather_imported::run_pack(weather).map_err(..)?, port)); job.phase = EnergyRunPhase::Weather;`. Never another source instead. `S/🧪️tests/🔬️unit/🦀️.rs`: `#[path = "../🔬️embedded-weather/🦀️.rs"] mod embedded_weather;`

#### D. Verb, window, export, shell

1. Verb `import-weather-file` (end of the tool list and enum; lane `HostOnly`): `own_weather::open_emit(history)` with the `HistoryView` `energy_model_reduce` receives. `E/🖥️editor-impl`: `const FILE_ACTIONS = &[own_weather::FILE_ACTION];`, `file_action_stream` → `own_weather::stream(snapshot, args)`; `E/📚️examples-and-manifest`: the hidden args `fileAccept`, `fileMediaType`, `fileMaximumBytes` (as BIM's `importIssues`). `W/🦀️.rs`: `#[path = "📎️own-weather/🦀️.rs"] pub mod own_weather;`. `E/🎭️modes/✏️edit/🦀️.rs` adds `extern crate semio_s_artifact_energy_model_mut_model_weather as model_weather_mutations;` and `extern crate semio_s_artifact_energy_model_mutations as mutations;`; its `Cargo.toml` adds those two and `semio-s-plugin-energy-epw` (all `{ workspace = true }`); then `repo dependencies lock`
2. **Shell, one additive line (not edited):** the paged route gives the guest no file name. `…/📥️document-load-effects/📚️natural-file-action/🟦️.ts`, the line `const operations = !batch ? admitted.map((entry) => ({ ...entry, args }))`: `args: encodePackValue({ ...(decodePackValue(args) as object), fileName: entry.name })` (import `encodePackValue` beside `decodePackValue`). Without it the source name is `weather.epw`.
3. Guard (in the stream): refused when document pack + history estimate + this edit would pass 6 MiB. **The history size is not readable**: it is estimated as 500 B per operation plus 80 KiB per earlier import found in the history rows (about 75 imports); the shell's 8 MiB save refusal is the backstop, the hub path has none. Two concurrent imports add under 0.2 MiB and stay inside the margin.
4. **Only after step 10 is mounted and both weather tests are green** (step 10 adds the `import_tree_item` this replaces). Window, top of the simulation window when `importedWeather` is set: `headline_lines`, then `energy-weather-undo-import` (`undo_label`, action `undo`, only while the import is the latest step); always the entry "Import weather file…" / "Wetterdatei importieren…" on `import-weather-file` (replaces A and row 1's `import_tree_item`; row 16's "Choose weather" calls it, not Open File).
5. Export and reopen: native JSON, text and ZIP serialize the snapshot (`to_json_string(snapshot)` and its DSL), so `importedWeather` travels and reopens with no framework change **(to verify: the bytes' text form)**. epJSON and IDF do not carry it: add `export_note` as notice `energy.export.weather` there.
6. `E/📄️natural-file::fault_notices`: every `energy.weather.*` code of `Refusal::code`, `energy.weather.imported`, `energy.weather.unchanged` ("This file is already the model's weather. Nothing changed." / "Diese Datei ist bereits das Wetter des Modells. Nichts wurde geändert.").
7. Laws: `E/🧪️tests/🔬️unit/🦀️.rs`: `include!("../🌦️imported-weather-laws/🦀️.rs");`; dev-dependencies `semio-plugin-decl-media`, `semio-framework-replication-command-ingress`. Test: `-p semio-s-artifact-energy-model-editor`, filter `imported_weather_laws`. They need C and D.1 in a tree where they can run; the window entry (D.4) follows only on green and after step 10. Order: 1c A–C, D.1–D.3 and D.5–D.7, the two weather tests, step 10, then D.4, then step 11's "Choose weather".

### 2. Chart kit and host (row 11 Mounts 1, 2 + addendum)
- Kit `🧰️framework/…/🪟️window-kits/📈️chart/🦀️.rs`: `pub mod readout;`, the `chart_layers_json` edit, `chart_surface` body = the **addendum** line (`chart_quiet_layers_json`), delete the four unused imports.
- `…/📐️Canvas2dHost/🟦️.tsx`: import + element.
- Test: `semio-plugin-window-kits`, Canvas2dHost vitest, `🧪️tests/🤫️chart-quiet`.

### 3. Row 14 hide and isolate (+ addendum, follow-up 1, follow-up 2)
Read all four sections before editing; the later ones win. In `M/🦀️.rs` apply follow-up 2 on top of the first `render_editing` block; `Building.concealed` + `snappable()` + `HiddenZoneOverlaps` (`ALL: 17`).
- `C/…` (record and diff lose `Copy`, `camera: Option`, mutation `set-hidden-zones`, schema set, oracles, fixtures), `M/{🦀️.rs,🧵️gestures/{🏗️building,🖱️session}}`, `E/{🎮️commands,🎛️retained-commands (+`🧬️original`),🧮️reduce-and-helpers (`visibility_emit`, `camera_emit` → `Some(pose)`),🖥️editor-impl (handle, engagements),🧵️gesture-reduce (`hidden` parameter, `concealed`),📚️examples-and-manifest,🟦️.ts}`, law test.
- Order in `handle`: `visibility_emit` first, then `camera_emit`.
- Test: `ed-commands`, `ed-edit`, `editor`.

### 4. Row 8 plan view (needs 3)
- `M/🦀️.rs`: `pub mod view;`, replace the `if let Some(pose) = camera.and_then(…)` block by `view::apply`. `camera_emit` stays as step 3 left it.
- `C/…` (field `view`, `show-view`, `restore-view`), `E/{🎮️commands,🎭️modes/✏️edit/🦀️.rs,🧮️reduce-and-helpers (`view_emit` at the top of `reduce`, refusal arm),🎛️retained-commands,📚️examples-and-manifest,🖥️editor-impl (hint),🟦️.ts}`, law test.
- Test: `ed-edit`, `editor`.

### 5. Row 6 findings, then row 11 Mount 3 (same file)
- 5a: row 6 as written. `R/🦀️.rs` `render(run, settings, view, revision, snapshot, windows, locale)`; `E/🖥️editor-impl/🦀️.rs` results arm; `E/📌️panels/🔍️inspection` (both files); `E/🕹️interaction/🗂️catalogue/🦀️.rs` (mount, delete `coverage_findings`); `📚️examples-and-manifest` `window_kind_interactions`.
- 5b: `R/🦀️.rs`: `chart` gets `at`, the three calls (needs 2).
- Test: `ed-interaction`, `ed-edit`, `ed-panels`, `editor`.

### 6. Row 10 schedule profile (needs 2)
- `E/📌️panels/🔍️inspection/🦀️.rs` (mount, import, `ENERGY_GRANULARITY_SCHEDULE` arm before `_`), `E/📌️panels/🦀️.rs` (drop the `#[cfg(test)]` above `extern crate … schedule`), panels `Cargo.toml` (schedule dev→normal; window-kits with **13** `../`). Lock.
- Test: `ed-panels` (filter `schedule_profile`).

### 7. Row 3 multi-edit (after 3: K1)
- `E/🕹️interaction/🦀️.rs`, `E/🧮️reduce-and-helpers/🦀️.rs`, `E/🖥️editor-impl/🦀️.rs` (last line of `handle` → `reduce_selected`), `E/🎛️retained-commands/🦀️.rs` (last expression), inspection heading + its unit test, unit `include!`.
- Test: `ed-interaction`, `ed-panels`, `editor`.

### 8. Row 2 arrange zones (K2)
- `M/🧵️gestures/🛠️plan/🦀️.rs`, `M/🎬️actions/🦀️.rs`, `E/🎭️modes/✏️edit/🦀️.rs`, `E/🦀️.rs` (`mod arrange_reduce;`), `E/🧵️gesture-reduce/🦀️.rs` (`pub(super) fn building`), `handle` (before the `gesture_reduce::handles` block), `reduce_rows` arm (before `direct @`), retained (K2), `E/🎮️commands`, `E/🟦️.ts`.
- Test: `ed-edit`, `editor`.

### 9. Row 9 library bundles (K4, K5)
- `E/🕹️interaction/🗂️catalogue/🦀️.rs`, `E/🦀️.rs` (`mod library_bundle; use library_bundle::bundle_emit;`), `E/🎮️commands`, `handle` and retained: `bundle_emit` directly before `reduce_selected`, `reduce_rows` arm `ApplyLibraryBundle => return Ok(Emit::default())`, `📚️examples-and-manifest`, inspection `🗂️entities` mount + `🦀️.rs` zones block, `E/🟦️.ts`.
- Test: `ed-interaction`, `ed-panels`, `editor`.

### 10. Row 1 EPW binding (guest, React shell and TS together)
- As written. `render_body` gains `station`; `simulation::render` gains it before `locale`. `E/🧮️reduce-and-helpers` `SelectWeatherFile` arm is replaced, not added.
- `S/🦀️.rs` (station), `W/⚡️simulation/{🦀️.rs,tests}`, `E/{🎮️commands,🎭️modes/✏️edit/🦀️.rs,🧮️reduce-and-helpers,🎛️retained-commands,🖥️editor-impl,🟦️.ts}`, law test, unit `include!`; shell files under `🏛️ShellHost` (program-invocation, input funnel, command bar, shell core state, document-transfer scope and ref, `⚡️host-effects/🎯️replay-shell-command-effect`); wgpu decision module.
- The row 1 section was rewritten at 20:16 (third verb `open-weather-file`, tab and return behaviour): use the current text.
- Test: `session`, `ed-edit`, `editor`, `🏛️ShellHost/📥️open-and-bind/🧪️tests/🟦️.test.ts`, shell typecheck.

### 11. Row 16 empty-model guidance (after 3 and 10; its "Choose weather" entry only after "1c. Weather carried by the model" D.4, so after the two weather tests are green)
- `M/🦀️.rs`: mount; in `engage`, after `scene.engagement_preview_json = …` and **before** the trailing `preview.refusal`.
- "Choose weather" is `import-weather-file`; "Import model" is a plain `openArtifactFile`, so some window kind must keep declaring that action (today `W/🦀️.rs::import_weather_action`; do not drop it in step 1c D.4). Details: `wave-a.md`, "Row 16 — follow-up 2".
- Test: `ed-edit` (filter `empty_state`).

### 12. Row 13 month selector (needs 1; K3, K5, K6)
- `E/📊️results/{🦀️.rs,🔎️indexed,🗓️monthly}` + results `Cargo.toml`; `M/{🦀️.rs,🎬️actions,🫧️transient,🧵️gestures/🖱️session (`period: state.period` in `idle`)}`; `E/{🎮️commands,🧵️gesture-reduce (both matches),🧮️reduce-and-helpers (`direct @`),🎛️retained-commands (~106),🖥️editor-impl (model arm),🟦️.ts}`, law test, TS test registration. Lock.
- Test: `ed-results`, `ed-edit`, `editor`.

### 13. Row 12, pure parts only
- `S/🦀️.rs` (`variation`, `run_queue`), session `Cargo.toml` (`semio-s-plugin-energy-engine-air-exchange = { workspace = true }`), `E/📊️results/🦀️.rs` (`parametric`). Lock.
- Test: `session`, `ed-results`.

### 14. Row 15 units (last: it changes signatures touched by 5, 12, 13)
- 14a (A): preference, `set-unit-system` (ordinal 67, K6). Test `ed-config`, `ed-edit`, `editor`.
- 14b (B): input and labels. `args_bridge` conversion; inspection, entities, artifact panel, zones, simulation window, model legend, `legend_caption`/`legend_bounds_labels`; also the month caption from step 12 and `📊️results/🔎️indexed`. Test `ed-commands`, `ed-panels`, `ed-edit`.
- 14c (C): `Measure` in report, results window, CSV/HTML, `results_emit(…, system)` from both callers, and `📊️results/🆚️parametric`. In `R/🦀️.rs` the step 5b line becomes `report::monthly_chart(figures, measure)`; tests pass `Measure { system: UnitSystem::Si, locale }`. Test `ed-results`, `ed-edit`, `editor`.

### 15. Row 12 feature (last; needs 13 and, for the anchors, 5, 9 and 14c)
`wave-b.md` "Row 12" → "Feature mount".

**First, each with a small test, before anything else of this step is mounted:**
1. The re-dispatched `advance-parametric-run` arrives with `view_state.window_id` = the results window while another window has focus (the shell passes the originating session's `viewState`; only the address takes `args.windowId`).
2. One verb may publish window config, config and a `DispatchAction` effect together.

Stop if 1 or 2 fails. Then probe: a `Freeze` run survives a document edit; `mod+enter` still starts `energySimulation` with two run tools; a `complete` run already shows its final ledger and a dismissed run leaves the last normal one.

Then items 1-12. Anchors that moved by then:
- `handle`: the new block goes before whatever is the last expression (`reduce_selected` after steps 7 and 9).
- `render_body`: the `else` branch takes the arguments `render` has after steps 5 and 14c. `Section::ALL` is `[Self; 16]`.
- After 14c `comparison_table` takes a `Measure`: `📊️results/🆚️parametric/🦀️.rs` `figure_names`, `ranked_table` and `best_table` get `system: UnitSystem` and pass `Measure { system, locale }` (values converted with `compared_dimension`); `R/🔁️parametric` passes the config's system down from `render_body`; their tests pass `UnitSystem::Si`. `apply-parametric-variant` and the journal stay SI.
- Item 3 lands after 14a (`ChangeParametricHold` follows `ChangeUnitSystem`).
- Test: `session`, `ed-config`, `ed-results`, `ed-edit`, `editor`; scenario `98c-parametric.ts`.

### After the last step
Regenerate (`dsl-derive-rs:generate`, window-layer fixtures, plugin descriptor/manifest), TS tests for `E/🟦️.ts`, scenarios `92b`, `93`, `94`, `98`, `98b`, `98c`.

## Per-file index (step numbers, apply in this order)

| File | Steps |
| --- | --- |
| `E/🎮️commands/🦀️.rs` | 3, 4, 8, 9, 10, 12, 14a, 14b |
| `E/🟦️.ts` | 3, 4, 8, 9, 10, 12, 14a |
| law test (lanes) | 3, 4, 10, 12, 14a |
| `E/🖥️editor-impl/🦀️.rs` | 3, 4, 5, 7, 8, 9, 10, 12, 14c |
| `E/🎛️retained-commands/🦀️.rs` | 3, 4, 7, 8, 9, 10, 12, 14a, 14c |
| `E/🧮️reduce-and-helpers/🦀️.rs` | 3, 4, 7, 8, 9, 10, 12, 14a, 14c |
| `E/🧵️gesture-reduce/🦀️.rs` | 3, 8, 12 |
| `E/🦀️.rs` | 8, 9, 14a (import) |
| `E/📚️examples-and-manifest/🦀️.rs` | 3, 4, 5, 9, 14a |
| `E/🎭️modes/✏️edit/🦀️.rs` | 4, 8, 10, 14a |
| `M/🦀️.rs` | 3, 4, 11, 12, 14b |
| `M/🎚️config/…` | 3, 4 |
| `M/🧵️gestures/🖱️session` | 3, 12 |
| `M/🎬️actions/🦀️.rs` | 8, 12 |
| `R/🦀️.rs` | 5a, 5b, 14c |
| `W/⚡️simulation/🦀️.rs` | 10, 14a, 14b |
| `E/📌️panels/🔍️inspection/🦀️.rs` | 5, 6, 7, 9, 14b |
| `E/📌️panels/🔍️inspection/🗂️entities/🦀️.rs` | 5, 9, 14b |
| `E/🕹️interaction/…` | 5 (catalogue), 7, 9 |
| `E/📊️results/🦀️.rs` | 12, 13, 14b |
| `E/📊️results/📑️report` | 1 (test literal), 14c |
| `E/🎚️config/…` | 14a |
| `S/🦀️.rs` | 10, 13 |
| `Cargo.toml` + lock | 1 (sizing), 6 (panels), 12 (results), 13 (session) |

## Not covered by any mount note

| Item | State |
| --- | --- |
| Row 4 doors (and the HVAC input rows) | design only (`schema-change-design.md`); no section in `wave-b.md`. Rows 2, 9, 13 are there |
| Rows 5/7 in the editor (sizing values with `sizing-estimate` notices, setpoint-hour columns) | not written; engine publishes after step 1 |
| Row 1 native wgpu call site | not wired; linked read after import needs a framework fix |
| `engine-next-edits.md` 1a/1b (HVAC steps 2, 6) | separate, after the artifact is green |
| Row 17 | later |

## Step 1b. Rows 5/7 display (after step 1; new files written and unmounted, not compiled)

`P` = `E/📊️results/📑️report`. New: `P/📐️sizing/`, `P/🎯️setpoint-hours/` (module, unit test, fixture each); oracle `🐍️sizing-display-oracle.py` (passes). No new verb, roster or enum entry, keybinding or dependency (`serde_json`, `csv` are already dev-dependencies). Test: `ed-results`, `ed-edit`, `editor`.

1. `P/🦀️.rs`, before `#[cfg(test)]` at the end:

```rust
#[path = "📐️sizing/🦀️.rs"]
mod sizing;
pub use sizing::*;
#[path = "🎯️setpoint-hours/🦀️.rs"]
mod setpoint_hours;
pub use setpoint_hours::*;
```

2. Same file: delete the old `comfort_table` with its doc line. In `report_tables` replace `comfort_table(figures, locale), ` by `comfort_table(figures, locale), comfort_notes_table(locale), `, and after the `vec![…];` statement add `tables.extend(sizing_tables(figures, locale));`. This covers CSV and HTML.
3. Same file, `comparison_table`: `"Unmet heating [h]", "Heizlast ungedeckt [h]"` -> `"Heating load not delivered [h]", "Heizlast nicht geliefert [h]"`; cooling likewise (`"Cooling load not delivered [h]", "Kühllast nicht geliefert [h]"`).
4. `R/🦀️.rs`, `Section`: add variant `Sizing` after `Peaks`; in `ALL` add `Self::Sizing` after `Self::Peaks` (`[Self; 14]` -> `[Self; 15]`); `id`: `Self::Sizing => "sizing",`; `label`: `Self::Sizing => say(locale, "Sizing", "Auslegung"),`.
5. `R/🦀️.rs`, `body`: `Section::Sizing => body.table = figures.sizing_basis.is_some().then(|| report::sizing_table(figures, locale)),`.
6. `R/🦀️.rs`, `render`, after the `if let Some(table) = &shown.table { … }` block that pushes the table:

```rust
    let notes = match section {
        Section::Sizing => report::sizing_notes(&figures, locale),
        Section::Comfort => report::comfort_notes(locale),
        _ => Vec::new(),
    };
    for (index, note) in notes.iter().enumerate() {
        children.push(line(&format!("note.{index}"), note)?);
    }
```

Keyboard: the section selector, table page input and export buttons are the existing controls.

Step 14c then also converts these two modules. `sizing_table`, `sizing_notes`, `sizing_tables`, `comfort_table`, `comfort_notes`, `comfort_notes_table` (and `cells`, `condition_text`) take `measure: Measure` instead of `locale` (body: `let locale = measure.locale;`); `report_tables` and the step 1b `body`/`render` lines pass it.

- `📐️sizing`: all nine headers go through `measure.relabel(header, Some(d))`: design and simulated peak loads `Capacity`, supply flows `AirFlow`. `cells`: `load_w` and `peak.watts` as `measure.number(Some(Capacity), v, 0)`, `flow_m3_s` as `measure.number(Some(AirFlow), v, measure.decimals(AirFlow, 3))`; the `peak.watts > 0.0` test stays on the SI value. `condition_text`: `measure.number(Some(Temperature), dry_bulb_max_c, 1)` followed by `measure.system.symbol(Temperature)` instead of `°C`. Factors stay.
- `🎯️setpoint-hours`: hour columns are not converted. "Above 32 °C [h]" → `measure.requote(header, Temperature, 32.0)`, "Below 10 °C [h]" with `10.0`; minimum/maximum headers `relabel(.., Some(Temperature))`, values `measure.number(Some(Temperature), v, 1)`. In `comfort_notes`, `setpoint-rule` → `measure.requote(text, TemperatureDifference, SETPOINT_TOLERANCE_K)` (0.2 K → 0.36 °F) and the undelivered-load sentence `measure.requote(text, Capacity, 1.0)` (1 W → 3.41 Btu/h).
- Their unit tests pass `Measure { system: UnitSystem::Si, locale }`; SI output is unchanged, so their fixtures stay.

## Engine steps (energy-engine; moved from `mount-order.md`)

`E` here is the engine, `L` = `E/🧾️results/📒️ledger`, `K` = `E/🌰️kernel`. Positions: **X1** is step 1 above (ledger layout with rows 5, 7, 13 and the water volume block); then the stored weather ("Weather carried by the model", energy-editor); then **X2** the one schema change (doors and HVAC inputs, `hvac-schema-steps.md`, including zone equipment `design`); then **X3** to **X6**, one at a time, each compiled and tested.

| Step | Content | Source | Needs |
| --- | --- | --- | --- |
| X1 | Ledger layout (= step 1) | `wave-a.md`, `ledger-layout-row13.md`, `hvac-inputs-other.md` "Ledger (water volume)", K7 | green results, kernel, sim |
| X2 | Zone equipment design in the kernel, zone-unit rules | `engine-next-edits.md`, `hvac-zone-unit-rules.md` | the schema change |
| X3 | Hot water | `hvac-inputs-shw.md` | X1, schema change |
| X4 | Central plant | `hvac-inputs-plant.md` | X3 (array size) |
| X5 | Air system | `hvac-inputs-air.md` | X4 |
| X6 | Airflow, refrigeration, water use, faults | `hvac-inputs-other.md` | X1, X4, X5 |

After each step: `repo dependencies lock` if a `Cargo.toml` changed, then test.

### Compact move: `move-selection` (joins X2, the one schema change; written, unmounted, not compiled)

Position: inside X2 with doors and HVAC inputs (touches none of their fields), after editor step 3 (it moves `🏗️building/🦀️.rs`, which step 3 edits) and before or after step 8. energy-editor must agree to: the slot; variant `MoveSelection` at the END of `EnergyModelMutation` (leaf `🧭️selection/↔️move`, `binaryTag` 400, proto 1100, ledger 1100; 401 / 1101 stay spare); moving `📐️geometry` and `🏗️building` out of the editor. No snapshot field and no command changes.

`Y` = `A/🧬️schema/🧬️mutations/🧭️selection` (new: domain `🦀️.rs`, `🧮️kernel`, `↔️move/{payload, schema, diff, inverse, reference, tests}`, `🟦️.ts`, `Cargo.toml` `semio-s-artifact-energy-model-mut-selection`), `G` = `M/🧵️gestures`. Fixtures (6 quintets): `A/🧪️tests/🧫️fixtures/🧬️mutations/🧭️selection/↔️move/`; oracle `🐍️move-selection-oracle.py` (passes, numpy cross-check); sizes `🐍️move-selection-size.py`.

**Gate:** do not mount before the workspace compiles and its tests pass with the current layout (`G/📐️geometry`, `G/🏗️building` in place). energy-editor agreed to the shared kernel on that condition and on step 2 (every path updated, no re-export shim).

**Blocker, first (open):** the aggregate is `retained`. `ArtifactOperationTargets` is written (`Y/↔️move/🎯️targets`); `RetainedMutationLeaf` over `original::EnergyModelSnapshot` is **not written**, so the aggregate does not compile with this variant and no step below may be mounted. Nothing may depend on the category named here until it exists.

- Precedent: `✂️deletion/🧱️surface::SurfaceDeletePreparation` already rewrites `surfaces`, `fenestrations` and `adjacency_pairs` in one decision (one `CascadeFilter` per list, one `RetainedBranchProjection<ModelGeometryState>`, one sealed branch in the diff) and issues several inverse items.
- To write, in `🧳️native/🗂️geometry-rows`: `GeometryRowsPreparation<S: GeometryRowsPlan>`, a `RowFieldPreparation` core under the existing `RowLeafPreparation` (diagnostics, inverse issuance, cancellation). Plan: one bounded step over the original state per turn, then row edits (set or remove by rank) for `zones`, `surfaces`, `fenestrations`, `adjacency_pairs` (`doors`). Core: per list one rewrite (`RowListPreparation` for removals; a set needs a row copy with several fields exchanged, as `RowTail` does for one, with computed vertex lists admitted as their own source), one branch projection, then one `inverse_quote`/`take_inverse` per restored value.
- The kernel's `changes` is whole-value and unbounded (`release_broken_pairs` and `zones_overlap` are quadratic): it must first become that stepper, with `changes` looping it, so preview and replay keep one rule set. The committed quintets are its law.

1. `mv G/📐️geometry/🦀️.rs Y/📐️geometry/🦀️.rs`; `mv G/🏗️building/🦀️.rs Y/🏗️building/🦀️.rs`. In the moved geometry, `apart` becomes `{ let (x, y) = (a[0] - b[0], a[1] - b[1]); (x * x + y * y).sqrt() }` (`hypot` differs between platforms).
2. **Every user of the moved code imports it from the kernel; nothing re-exports it.** `K` = `crate::selection_mutations::kernel`, declared in the crate roots that use it: `E/🦀️.rs`, `G/🦀️.rs`, `M/🦀️.rs` (and `E/🎭️modes/✏️edit/🦀️.rs` only if a file of that crate names it) get `extern crate semio_s_artifact_energy_model_mut_selection as selection_mutations;`. Re-run `grep -rnE "gestures::(building|geometry)|super::(building|geometry)\b|\b(Targets|move_by|GROUND_LEVEL_M|checked|exposed_class)\b" E` before mounting; modules mounted later than this list follow the same rule.

   | File | Change |
   | --- | --- |
   | `G/🦀️.rs` | delete the modules `geometry` and `building` |
   | `G/🛠️plan/🦀️.rs` | delete `GROUND_LEVEL_M`, `Targets` + impl, `checked`, `partners`, `coupled`, `shift_vertices`, `follow_hosts`, `same_face`, `coincident`, `exposed_class`, `release_broken_pairs`, `move_by`; `use super::building::…` and `use super::geometry…` become `use K::building::…`, `use K::geometry…`; add `use K::{checked, coincident, coupled, follow_hosts, release_broken_pairs, same_face, shift_vertices, move_by, Targets, GROUND_LEVEL_M};` (only those the file still names) |
   | `G/🛠️plan/🗺️arrange/🦀️.rs` | `use super::{checked, exposed_class, match_zones, GROUND_LEVEL_M};` → `use super::match_zones;` + `use K::{checked, exposed_class, GROUND_LEVEL_M};`; `super::super::building` / `super::super::geometry` → `K::building` / `K::geometry` |
   | `G/🖱️session/🦀️.rs` | `super::building`, `super::geometry` → `K::…`; `use super::plan::{self, Targets};` → `use super::plan;` + `use K::Targets;`; `plan::move_by` → `K::move_by` |
   | `G/🧪️tests/🔬️unit/🦀️.rs` | same: `super::building`, `super::geometry` → `K::…`; `Targets`, `move_by` from `K` |
   | `G/🚪️doors/🦀️.rs` (unmounted) | `super::building`, `super::geometry` → `K::…` (see 2a) |
   | `G/🚪️doors/🧪️tests/🔬️unit/🦀️.rs` (unmounted) | `crate::{building, geometry}` → `K::{building, geometry}` |
   | `M/🦀️.rs` | `gestures::building::Building` (`render_editing`, `grabbable`, `engage`) and `gestures::building::Refusal` (step 3 text) → `K::building::…` |
   | `M/👁️visibility/🧪️tests/🔬️unit/🦀️.rs` | `crate::gestures::building::{Building, Refusal as GestureRefusal}` → `K::building::…` |
   | `E/🖥️editor-impl/🦀️.rs` (~104) | `gestures::{building::Building, session}` → `gestures::session` + `use K::building::Building;` |
   | `E/🧵️gesture-reduce/🦀️.rs` | `super::model_window::gestures::building::{…}` → `K::building::{…}`; `plan::{self, Targets}` → `plan` + `K::Targets`; `plan::move_by` → `K::move_by`; `super::model_window::gestures::doors::door_at` unchanged |
   | `E/🧵️gesture-reduce/🚪️doors/🦀️.rs` (unmounted) | takes `Building`, `Edit` through `use super::*;`, no change of its own |
   | `E/🧵️arrange-reduce/🦀️.rs` | `…gestures::building::{Boundary, Building, Edit}` → `K::building::{…}`; `…gestures::plan::Targets` → `K::Targets` |

   `🈳️empty-state`, `🧭️view`, `🪛️utilities`, the period window and the results modules use only `gestures::session` / `actions`: no change.

   **2a. With doors mounted** (`Doors UI`): `🏗️building` then imports `super::doors`, so `ApertureKind`, `read` and `paired` move too, into `Y/🚪️doors/🦀️.rs` mounted in the kernel as `pub mod doors;` (the planners stay in `G/🚪️doors` and import the three from `K::doors`; `ApertureKind` importers there and in `E/🧵️gesture-reduce/🚪️doors` change to `K::doors::ApertureKind`). `K::changes` must then also write doors: its window loop looks an id up in `model.doors` when `model.fenestrations` lacks it and yields door variants of `Polygon`/`Sill`/`Height`/`Area` (patches on `doors`, inverse `replace-door-vertices`, `change-door-{sill-height,height,area}`). Without this a moved wall leaves its doors behind.
3. `E/📦️packages/🦀️rust/Cargo.toml`, `G/📦️packages/🦀️rust/Cargo.toml` and `M/📦️packages/🦀️rust/Cargo.toml`: `semio-s-artifact-energy-model-mut-selection = { workspace = true }`.
4. `G/🖱️session/🦀️.rs`: `Step` gains `pub moved: Option<(Vec<u32>, P3)>`; every `Step { .. }` literal (also the two in `E/🧵️gesture-reduce`) gains `moved: None`. `dragged` returns `Option<(Result<Building, Refusal>, Option<(Vec<u32>, P3)>)>`: the `"move"` arm `Some((plan::move_by(building, &targets, delta), Some((targets.ids(), delta))))`, the other arms `None` as second value. In `Phase::Up`: `Some((outcome, moved)) => { let step = finished(&next, tool, outcome); Step { moved: moved.filter(|_| step.commit.is_some()), ..step } }`.
5. `E/🧵️gesture-reduce/🦀️.rs::gesture_step`: the match on `step` yields a fourth value `moved` (`step.moved`; typed branch `None`), and the `let artifact_mutations = …` line becomes:
   ```rust
       let moved = moved.or_else(|| match command {
           Command::MoveSelection { element, dx, dy, dz } => Some((Targets::of(&before, if *element == 0 { selection.clone() } else { vec![*element] }).ids(), [*dx, *dy, *dz])),
           _ => None,
       });
       let artifact_mutations = match (after, moved) {
           (Some(after), Some((ids, offset))) if !after.edits(&before).is_empty() => vec![crate::selection_mutations::move_selection(ids.into_iter().map(EntityId).collect(), offset)],
           (after, _) => after.map_or_else(Vec::new, |after| mutations(&before, &after, &model, &rows, locale)),
       };
   ```
6. Manifests: root `Cargo.toml` `members` gets `Y/📦️packages/🦀️rust`; the energy `Cargo.toml` `[workspace.dependencies]` the crate; `{ workspace = true }` in the mutations `Cargo.toml` (editor and edit window: step 3); `repo dependencies lock`.
7. Aggregate, per `📓️mutation-tag-ledger.md` §4 (all last): `extern crate` + variant `MoveSelection(crate::selection_mutations::MoveSelection)`, `KINDS`, `DIRECTORIES`, one `wire_probes()` literal; `🔣️.json` `$ref` + `$defs`; `🟦️.ts` `import type { MoveSelection } from "./🧭️selection/🟦️.ts";` + union member; `🔗️.graphql` `type MoveSelection { ids: [Int!]!, offsetM: [Float!]! }` + union member; `🛰️.proto` `message MoveSelection { repeated uint32 ids = 1; repeated double offset_m = 2; }` + `MoveSelection move_selection = 1100;`; `📖️.grammar.semio`; package `🦀️.rs`; oracle catalog, feature, subset `🦀️.rs`/`🐍️.py` vectors. Mount `Y/↔️move/🧪️tests/🦀️.rs` beside the sibling leaf tests.
8. Test: `-p semio-s-artifact-energy-model-mut-selection` (compile), the mutations crate filter `move_selection`, `ed-edit` (gesture tests pass unchanged: same rules), `editor`.

Per move (500 zones, all dragged): 3000 operations (3500 with drawn windows) become 1, so 1 operation id instead of 3000; payload 543 000 B (636 000 B) becomes 1 578 B. Corner drags, draw and match keep their per-row operations.

### Ledger layout (step 1)

Resulting image order: header (64), directory (+ sizing basis), book offset word, book, **water (96)**, column summaries, zone summaries, columns, series, **face block**.

| Item | Result |
| --- | --- |
| header 48..52 / 52..56 / 56..60 | `SIZED_AT` / face count / face block offset. No other claim; water uses no header bytes |
| `ZONE_COUNTERS`, `ZONE_SUMMARY_BYTES` | 9, `+ ZONE_SIZING_BYTES` (rows 5/7 only). Declare `ZONE_SIZING_BYTES` only in `📐️sizing-basis` |
| `LedgerPlan` | `sizing` and `faces`; no HVAC note adds a field |
| `LEDGER_COLUMNS`, `BOOK_BYTES`, `END_USES` | unchanged; no note adds an `EndUse` or `Carrier` variant |

| Conflict | Resolution |
| --- | --- |
| Row 13 says no summary, zone or series offset moves; water moves all of them by 96 bytes | Intended. `extent`: `summary = BOOK_BYTES + WATER_BYTES + …`, then add `face_block_bytes`. `admit`: `columns = book + BOOK_BYTES + WATER_BYTES`; `face_at = series_data + sample * 4`. View: read the 12 water values between the meter loop and the column loop, add `water_monthly_m3` to the figures literal. Update the SQLite ledger oracle once for both |
| `🚰️water-volume` test `LedgerPlan` literal | needs `sizing: None` (named in `wave-a.md`) **and** `faces: 0` (named nowhere) |

### Shared kernel files

`DeliveredEnergy` and `facility_purchases` (`K/⚙️config-and-state`):

| Conflict | Resolution |
| --- | --- |
| Array size: now 3, SHW says 4, plant adds four entries | 4 after step 2, **8** after step 3: add `(Electricity, Heating)`, `(Electricity, Cooling)`, `(NaturalGas, Heating)`, `(OtherFuel, Heating)` to SHW's `(NaturalGas, WaterSystems)` |
| Fields `shw_gas_w`, `plant_heating_electric_w`, `plant_cooling_electric_w`, `plant_gas_w`, `plant_other_fuel_w`, `water_m3` | no name clash. Each also goes into `scaled` and `accumulate_delivered` (`🧰️kernel-helpers`); the plant note omits the latter |

`L` `affected_end_uses` (edited by steps 2 to 5). Final arms:

| Codes | End uses |
| --- | --- |
| `"plant-loop" \| "water"` arm, `"refrigeration"` arm | deleted (plant rewrites the first to `"water"`, step 5 removes it) |
| `plant-loop-simplified`, `-condenser`, `-inoperable`, `plant-equipment-unused`, `plant-connection-invalid` | Heating, Cooling, Pumps |
| `air-loop`, `air-loop-invalid`, `-sensible`, `-cooling-constant`, `-heat-recovery`, `outdoor-air-system` | Heating, Cooling, Fans |
| `service-hot-water-heat-pump`, `solar-thermal` | WaterSystems |
| `airflow-network-lagged`, `infiltration-replaced-by-airflow-network`, `refrigeration-case-heat`, `fault-coil-fouling`, `fault-without-target` | Heating, Cooling |
| `airflow-network`, `fault`, `service-hot-water`, `plant-loop` | removed |

- Conflict: step 5 lists `fault-without-target` under "remove", but it is also `TARGET_CODE`. Keep the code in the `[Heating, Cooling]` arm; only its old text in `COVERAGE_TEXTS` is replaced by `TARGET_TEXT`.
- `setpoint-manager` stays in its arm: `air_findings` still emits it.

Coverage (`K/🧾️coverage`): each step replaces different `DECLARATION` rows, so no row is claimed twice.

| Conflict | Resolution |
| --- | --- |
| Plant and air give rows as slices (`PLANT_DECLARATION`, `AIR_COVERAGE`), which a const array cannot splice | `CollectionCoverage` is `Copy`: list `crate::hydronic_plant::PLANT_DECLARATION[0]` to `[3]` and `crate::air_loop::AIR_COVERAGE[0]` to `[3]` |
| Plant and air both add a `coverage_text` fallback | one chain: `COVERAGE_TEXTS`, then `plant_text`, then `air_text` |
| New collections | the declaration must list every `Model` collection once: add the rows in the same step that adds the `Model` field |

Other files touched by several steps (additive, different places):

| File | Steps and note |
| --- | --- |
| `K/🦀️.rs`, `K` `Cargo.toml` | 2 to 5: `extern crate` and module lines; step 3 also drops `use crate::plant::{…}` |
| `K/🧮️zone-balance` | 1 (commit), 3 (`ZoneEquipment`, `Clear`), 4 (solve, `ZoneEquipment`), 5 (mixing terms). In `ZoneEquipment`: `terminal_reheat` first, then the plant-connected zone unit |
| `K/🏭️commit-and-secondary-systems` | 2 (`step_service_hot_water`), 3 (`step_plant_bounded`), 5 (refrigeration, water) |
| `E/🧪️sim/🔍️pipeline` | 1 (setpoints, faces, sizing), 4 (`AirPurchases::book`), 5 (`book_water`) |
| `E/🧪️sim/🏃️run` | 1 (`Size` arm), 2 (`admit_hot_water` after `admit_batteries`) |
| `E/🔋️model` and its aggregate | 2 to 5: every `Model` literal and fixture changes per step |
| coverage fixture, kernel tests | 2 to 5: update per step, not once at the end |

### Open before step 5

`hvac-inputs-other.md` shows the water volume with `WATER_TEXTS`, which lives in `E/💧️water/🚰️use`, not in `L`. The editor needs that crate or the text must move; decide when the display is written.

## Model side of the hot water, plant, air and zone unit inputs: deferred, not part of the change

Mount nothing for it with the one schema change. State and remaining work: `hvac-inputs.md`.

## Doors UI (editor; after the doors data mounts of section "Doors" / `doors-interface.md`; written unmounted, not compiled)

**Door crate is now two** (`…-mut-door`, `…-mut-door-properties`): apply `crate-splits.md` §3 on top of the lines below.

`E` = `A/✏️editor`, `M` = `E/🎭️modes/✏️edit/🪟️windows/🧊️model`, `G` = `M/🧵️gestures`, `SC` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene`.
New files: `G/🚪️doors/{🦀️.rs,🧫️fixtures,🧪️tests/{🔬️unit,🔮️oracle}}`, `E/🧵️gesture-reduce/🚪️doors/🦀️.rs`, `E/📌️panels/🗿️artifact/🚪️doors/🦀️.rs`, `SC/🚪️doors/🦀️.rs`.
Needs from the data mounts: `crate::model::Door`, `view.doors` / `rows.doors` (same shape as `fenestrations`), `crate::door_mutations`, create leaf of family `doors` with keys as the snapshot.

**Crates.** `E/🦀️.rs` next to line 44: `extern crate semio_s_artifact_energy_model_mut_door as door_mutations;`; `E/📦️packages/🦀️rust/Cargo.toml` next to `…-mut-fenestration`: `semio-s-artifact-energy-model-mut-door = { workspace = true }`; then `repo dependencies lock`.

**`SC/🦀️.rs`**
- after `pub use read::{…};`: `#[path="🚪️doors/🦀️.rs"]pub mod doors;` and `pub use doors::{model_door_polygon,EnergySceneDoor,ENERGY_SCENE_DOOR_COLOR,ENERGY_SCENE_DOOR_MESH_PREFIX,ENERGY_SCENE_OBJECT_KIND_DOOR};`
- `model_fenestration_polygon`: replace `count.max(1));lift_off_host` with `(count+model.doors().filter(|door|door.surface_id==window.surface_id).count()).max(1));lift_off_host`
- `energy_model_scene_parts`, before `for shading in model.shading_surfaces() {`: `doors::push_doors(model, style, &mut meshes, &mut instances);`
- `energy_model_fit_revision`, before its `for shading` loop: `doors::hash_doors(model, &mut hasher);`

**`SC/👁️read/🦀️.rs`**: trait `EnergySceneModel` gains `fn doors(&self)->impl Iterator<Item=crate::EnergySceneDoor<'_>>;`; `impl … for Model` gains `fn doors(&self)->impl Iterator<Item=crate::EnergySceneDoor<'_>>{self.doors.iter().map(Into::into)}`.
**`A/🧬️schema/📸️snapshot/🧳️state/👁️read/🦀️.rs`** (~104, scene impl): `fn doors(&self)->impl Iterator<Item=semio_s_plugin_energy_engine_scene::EnergySceneDoor<'_>>{self.doors.iter().map(|row|semio_s_plugin_energy_engine_scene::EnergySceneDoor{id:row.id,surface_id:row.surface_id,name:&row.name,area_m2:row.area_m2,height_m:row.height_m,sill_height_m:row.sill_height_m,vertices_m:&row.vertices_m})}`

**`M/👁️visibility/🦀️.rs`**
- `selected_zones`: after `let hosts…`, make it `let mut hosts…` and add `hosts.extend(model.doors().filter(|door| selected.contains(&door.id.0)).map(|door| door.surface_id.0));`
- `Visible::new`, before `concealed.extend(surfaces);`: `concealed.extend(model.doors().filter(|door| surfaces.contains(&door.surface_id.0)).map(|door| door.id.0));`
- `impl EnergySceneModel for Visible`: `fn doors(&self) -> impl Iterator<Item = crate::scene::EnergySceneDoor<'_>> { self.model.doors().filter(|row| !self.concealed.contains(&row.id.0)) }`
**`M/🧭️view/🦀️.rs`** line 31: after `.chain(model.fenestrations().flat_map(|window| window.vertices_m.iter()))` add `.chain(model.doors().flat_map(|door| door.vertices_m.iter()))`.

**`G/🦀️.rs`**: before `pub mod plan;`: `#[path = "🚪️doors/🦀️.rs"]` `pub mod doors;`
**`G/🏗️building/🦀️.rs`**
- imports: `use super::doors::{self, ApertureKind};`
- `struct Aperture`: after `pub id: u32,` add `pub kind: ApertureKind,`
- `Building::of`: `let apertures = model` → `let mut apertures: Vec<Aperture> = model`; in its `Some(Aperture { id: window.id.0,` add `kind: ApertureKind::Window,`; after `.collect();` add `apertures.extend(doors::read(model, &faces));`
- `Refusal`: add variant `PairedOpenings` after `NoSuchCorner`; `ALL: [Self; 18]` ending `, Self::PairedOpenings]` (17 are there after step 3's `HiddenZoneOverlaps`); code `Self::PairedOpenings => "energy.gesture.paired-openings",`; message `Self::PairedOpenings => ("A wall between two zones carries its openings on one side only.", "Eine Wand zwischen zwei Zonen trägt ihre Öffnungen nur auf einer Seite."),`
- messages: `WindowOutside` → `("The opening must stay inside its wall.", "Die Öffnung muss innerhalb ihrer Wand bleiben.")`; `WindowOverlaps` → `("Windows and doors must not overlap.", "Fenster und Türen dürfen sich nicht überschneiden.")`; `WindowTooSmall` → `("The opening is too small.", "Die Öffnung ist zu klein.")`; `NotAWall` → `("Windows and doors belong on upright walls.", "Fenster und Türen gehören in aufrechte Wände.")`; `NothingSelected` → `("Select a zone, surface, window or door first.", "Zuerst eine Zone, Fläche, ein Fenster oder eine Tür auswählen.")`
- `refusal()`, after `if !moved && … { continue; }`: `if moved && doors::paired(self, window.surface) { return Some(Refusal::PairedOpenings); }`
**`G/🛠️plan/🦀️.rs`**: `new_window`: `Aperture { id, kind: super::doors::ApertureKind::Window, surface: wall,`; `window_ratio`: `after.apertures.retain(|window| window.surface != *wall || window.kind == super::doors::ApertureKind::Door);`

**`G/🖱️session/🦀️.rs`**
- imports: `use super::doors::{self, DRAW_DOOR_UTILITY};`
- `enum Tool`: add `DrawDoor,`; `of`: `Some(DRAW_DOOR_UTILITY) => Self::DrawDoor,` before `_`; `id`: `Self::DrawDoor => DRAW_DOOR_UTILITY,`
- `dragged`: `"door" => Some(doors::door_between(building, state.target, from, to, locale)),`
- `advance`: arm head `Tool::DrawWindow => {` → `Tool::DrawWindow | Tool::DrawDoor => {`; in `Phase::Down` replace `"window".to_string()` with `if tool == Tool::DrawDoor { "door" } else { "window" }.to_string()`; in `Phase::Up` replace the `if geometry::distance(from, at) <= reach { … }` line with `if geometry::distance(from, at) <= reach { return if tool == Tool::DrawDoor { finished(&next, tool, doors::door_click(building, next.target, at, locale)) } else { stay(idle(&next, tool)) }; }` and the last line with `finished(&next, tool, if tool == Tool::DrawDoor { doors::door_between(building, next.target, from, at, locale) } else { plan::window_between(building, next.target, from, at, locale) })`
- `engagement`: `Tool::DrawWindow =>` → `Tool::DrawWindow | Tool::DrawDoor =>`
- `preview`: `Tool::DrawWindow | Tool::Select =>` → `Tool::DrawWindow | Tool::DrawDoor | Tool::Select =>`; `("window", Ok(` → `("window" | "door", Ok(`
- `status`: add before the `Select` arm: `Tool::DrawDoor if upright_selection(building, selection).is_some() => ("Click the selected wall for a door, or drag its outline. Escape cancels.", "Für eine Tür auf die ausgewählte Wand klicken oder ihren Umriss aufziehen. Escape bricht ab."),` and `Tool::DrawDoor => ("Select a wall, then click or drag a door on it.", "Eine Wand auswählen und dann eine Tür darauf klicken oder aufziehen."),`
**`M/🪛️utilities/🦀️.rs`**: import `use crate::gestures::doors::DRAW_DOOR_UTILITY;`; array row after the window: `(DRAW_DOOR_UTILITY, "Draw door", "Tür zeichnen", "frame", "d"),`; docstring "…draw a window, draw a door."

**`E/🧵️gesture-reduce/🦀️.rs`**
- after imports: `#[path = "🚪️doors/🦀️.rs"]` `pub(crate) mod doors;`
- `handles`: `| Command::AddDoor { .. }`
- `mutations`: before the loop `let mut door_construction = None;`; first statement inside `for edit in after.edits(before) {`: `if let Some(found) = doors::steps(&edit, before, rows, &mut ids, &mut next, &mut door_construction, locale) { steps.extend(found); continue; }`
- `typed`: arm `Command::AddDoor { surface, width, height, sill, offset } => { let wall = *walls(before, *surface, selection).first().ok_or_else(|| refuse(Refusal::NoWall))?; super::model_window::gestures::doors::door_at(before, wall, *width, *height, *sill, *offset, locale).map_err(refuse)? }`
**`E/🧮️reduce-and-helpers/🦀️.rs`** line 297: add `| EnergyModelEditorCommand::AddDoor { .. }` to the `direct @ (…)` pattern.
**`E/🧵️arrange-reduce/🦀️.rs`** `spell` (import `use crate::gesture_reduce::doors as openings;`)
- `CreateWindow`: `"fenestrations"` (both) → `window.kind.family()`; `replace_fenestration_vertices(EntityId(id), window.ring)` → `openings::replace_vertices(window.kind, EntityId(id), window.ring)`. Doors carry `verticesM` in the stored row, so the vertices step stays valid.
- add `let kind = |id: u32| before.aperture(id).map_or_else(Default::default, |opening| opening.kind);` then `Edit::Window` → `openings::replace_vertices(kind(id), EntityId(id), ring)`, `Edit::RemoveWindow` → `openings::delete(kind(window), EntityId(window))`, `Edit::Rehost` → `openings::rehost(kind(window), EntityId(window), known(surface, &ids))`.

**Command `add-door`** (rules 1 to 3: END of enum and lists; document verb)
- `E/🎮️commands/🦀️.rs`: `pub const ADD_DOOR_ACTION_ID: &str = "add-door";`, end of `ENERGY_MODEL_AUTHORED_TOOL_IDS` and `…_DOCUMENT_TOOL_IDS`; last variant `/// 🚪️ A door from typed sizes; `surface` 0 means the selected wall, no `offset` centres it.` `#[dsl(key = "add-door")] AddDoor { surface: u32, width: f64, height: f64, sill: f64, offset: Option<f64> },`; `Self::AddDoor { .. } => ADD_DOOR_ACTION_ID,`; bridge `super::ADD_DOOR_ACTION_ID => Command::AddDoor { surface: u32_or("surface", 0), width: f64_or("width", 0.9), height: f64_or("height", 2.1), sill: f64_or("sill", 0.0), offset: number(args, "offset") },`
- `E/🟦️.ts`: append `"add-door"` to `ENERGY_MODEL_AUTHORED_TOOL_IDS`.
- `M/🎬️actions/🦀️.rs`: add `ADD_DOOR_ACTION_ID` to the `pub use`; after the add-window `command(…)`: `command(ADD_DOOR_ACTION_ID, "Add door by values", "Tür nach Werten hinzufügen", "Adds a door to a wall; without sizes it is 0.9 m by 2.1 m on the floor, without an offset from the left edge it is centred.", "Fügt einer Wand eine Tür hinzu; ohne Maße ist sie 0,9 m × 2,1 m und steht auf dem Boden, ohne Abstand von der linken Kante wird sie zentriert.", vec![number("surface", "Wall id (empty: selection)", "Wand-Id (leer: Auswahl)"), number("width", "Width (m)", "Breite (m)"), number("height", "Height (m)", "Höhe (m)"), number("sill", "Sill height (m)", "Schwellenhöhe (m)"), number("offset", "Offset from the left (m)", "Abstand von links (m)")]),`

**Tree, inspector, catalogue**
- `E/🕹️interaction/🦀️.rs`: `pub const ENERGY_GRANULARITY_DOOR: &str = "door";`
- `E/🕹️interaction/🗂️catalogue/🔣️.json`: after the `fenestrations` family: `{"family": "doors", "granularity": "door", "group": "geometry", "icon": "frame", "label": {"en": "Door", "de": "Tür"}, "plural": {"en": "Doors", "de": "Türen"}, "idSpace": "entity", "keyField": "id", "create": {"areaM2": 1.89, "heightM": 2.1, "sillHeightM": 0, "verticesM": []}, "referenceKind": "door"},`; `surfaces.cascade` → `["fenestrations", "doors", "adjacency_pairs"]`. The inspector needs no arm (`entities::family_sections`).
- `…/🗂️catalogue/🦀️.rs`: `with_list!`: `"doors" => { let $list = $view.doors; $body }`; beside line 398: `"doors" => entity!(view.doors),`
- `…/🗂️catalogue/🔎️problems/🦀️.rs` `rules`: `"fenestrations" => {` → `"fenestrations" | "doors" => {`; texts "window outline" → "opening outline" / "Fensterumriss" → "Öffnungsumriss".
- `E/📌️panels/🗿️artifact/🦀️.rs`: add `ENERGY_GRANULARITY_DOOR` to the interaction import; `#[path = "🚪️doors/🦀️.rs"]` `mod doors;` `pub use doors::door_label;`; in `surface_row` after `let openings = …;`: `let leaves = model.doors.positions(|door| door.surface_id == owner);`, count `openings.len() + leaves.len()`, first statement of the closure: `if let Some(at) = index.checked_sub(openings.len()) { return doors::door_row(&model.doors.get(*leaves.get(at).ok_or_else(missing_row)?).ok_or_else(missing_row)?, interaction, locale); }`

Tests after mounting: `G/🚪️doors/🧪️tests/🔬️unit` (crate of `G`), `…/🔮️oracle/🟦️.ts` (vitest, like `G/🧪️tests/🔮️oracle`; check it is in that project's include).

## Doors in exchange formats (io; mount after "Doors": needs `Door`, `Model.doors`, `Model::door_is_glazed`)

`I` = `A/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any`, `O` = `A/🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any`, `X` = `A/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml`. New files are written, nothing compiled. IDF export and import need no code: both go through the epJSON objects, and the dictionary already has `Door`, `GlassDoor` and `outside_boundary_condition_object`.

**Export** (`O`)
1. `O/🦀️.rs`: before `#[path = "🌉️bridge/🦀️.rs"]` add `#[path = "🚪️openings/🦀️.rs"]` / `mod openings;` / `pub use openings::OTHER_SIDE_SUFFIX;`.
2. `O/🧬️encoder/🦀️.rs`, `encode_model_with_diagnostics`: after the `encode_surfaces(…);` line add `super::openings::encode_openings(model, &mut document, &mut diagnostics);`.
3. Same file, window loop of `encode_surfaces`: replace `aperture_rectangle(surface, window, index, hosted.len())` with `aperture_rectangle(surface, window, index, hosted.len() + model.doors.iter().filter(|door| door.surface_id == surface.id).count())` (windows take the first bays, doors the following ones).

**Import epJSON** (`I/🦀️.rs`)
1. After the `mod schedule_decoder` block: `#[path = "🚪️doors/🦀️.rs"]` / `mod doors;` / `use doors::{decode_door, extent_on_host, left_out, mirrored_openings};`.
2. At the end: `#[cfg(test)]` / `#[path = "🧪️tests/🚪️openings/🦀️.rs"]` / `mod opening_tests;`.
3. `decode_apertures`: before `for (index, (name, fields)) in …` add `let mirrored = mirrored_openings(root, model, diagnostics);`.
4. Replace the whole `if surface_type.eq_ignore_ascii_case("Door") { … continue; }` block (notice `epjson.fenestration.door-skipped`) with:
```rust
        if left_out(name, &mirrored, &host, model, diagnostics) {
            continue;
        }
        let zone_name = model.zones.iter().find(|zone| zone.id == host.zone_id).map_or(String::new(), |zone| zone.name.clone());
        let corners = geometry.world(&zone_name, aperture_corners(fields));
        if decode_door(name, fields, &host, &corners, model, diagnostics) {
            continue;
        }
```
5. Same loop, delete the later two lines `let zone_name = …;` and `let corners = …;`, and replace everything from `let (sill, height) = match surface_normal(&host.vertices_m) {` through `let area = if corners.len() == 4 { … };` with `let (sill, height, area) = extent_on_host(&host, &corners);`.
6. Final shading loop, replace the `if !model.fenestrations.iter().any(…) { … }` body with:
```rust
            let target = text(fields, "window_or_door_name");
            if model.doors.iter().any(|door| target == Some(door.name.as_str())) {
                diagnostics.push(notice("epjson.shading.door-unsupported", kind, name, "skipped, a door carries no overhang or fins", "übersprungen, eine Tür trägt keinen Überstand und keine Seitenblenden"));
            } else if !model.fenestrations.iter().any(|window| target == Some(window.name.as_str())) {
                diagnostics.push(notice("epjson.shading.unknown-window", kind, name, "skipped, its window is not imported", "übersprungen, sein Fenster wurde nicht übernommen"));
            }
```
7. `I/🔎️audit/🦀️.rs`, rule `FenestrationSurface:Detailed`: add `"outside_boundary_condition_object"` to `read`.

**Import gbXML** (`X/🦀️.rs`)
1. After `use schedules::Schedules;`: `#[path = "🚪️openings/🦀️.rs"]` / `mod openings;` / `use openings::decode_opening;`.
2. `decode_surface`, partner branch: replace the `if raw.element.child("Opening").is_some() { … "gbxml.opening.interior-skipped" … }` block with
```rust
        for opening in raw.element.children_named("Opening") {
            decode_opening(opening, raw, id, assemblies, context, model, length);
        }
```
3. Delete the old `fn decode_opening` (up to `fn floor_of`).
4. At the end: `#[cfg(test)]` / `#[path = "🧪️tests/🚪️openings/🦀️.rs"]` / `mod opening_tests;`.
5. `X/🧱️assemblies/🦀️.rs`, after `use super::*;`: `#[path = "🚪️door/🦀️.rs"]` / `mod door;`.
6. `X/🧪️tests/🔬️unit/🦀️.rs`, `every_loss_is_noticed_with_type_and_name`: replace `("gbxml.opening.skipped", "Opening", "East door"),` with `("gbxml.door.construction-assumed", "Opening", "East door"),`.
7. `X/🧪️tests/🔬️unit/🐍️.py`, `facts`: replace `if sides == 1:` / loop with the loop one level out (`for opening in surface.findall("g:Opening", NS):`), so interior windows count once; then `python3 -I` it (regenerates `expected.json`; no committed fixture has an interior window, so no change is expected).

**Checks**: `python3 -I X/🧪️tests/🚪️openings/🐍️.py --check`; `python3 -I I/🧪️tests/🚪️openings/🐍️.py --check`; then the export and import crate tests of `import-export.md`. Source closure (limit 32 files / 262144 bytes per unit), counted by following `mod` from the lib root: import goes from 22 files / 212 KB to 27 / about 227 KB, export from 28 to 29 files (above the 90 % warning, under the limit).

## Doors (data part; written unmounted, not compiled)
Interface: `doors-interface.md`. Prefixes: `A` model subset, `SC` = `A/🧬️schema`, `MU` = `SC/🧬️mutations`, `SN` = `SC/📸️snapshot`, `ST` = `SN/🧳️state`, `DF` = `SC/🔺️diff`, `SQ` = `A/🚪️io/🪶️sqlite/📸️snapshot`, `SS` = `A/🧵️simulation-session`, `TS` = `A/🧪️tests/🏛️mutate-energy-model-1`, `E` engine, `M` = `E/🔋️model`, `W` = the `🔋️model` artifact folder. Regenerate and re-check anchors: `python3 -I T/🐍️doors-mount.py .`. Mount M1-M5, M7 and M8 as one batch (the enum, fields and fixtures only compile together); M6 after `move-selection` 2a. M3 before "Doors UI".

### M1. Model crate (engine folder; owner energy-engine or energy-editor)
- New, unmounted: `M/🚪️door/{🦀️.rs,🧪️tests}`.

`M/🦀️.rs`: after
````
mod refusal;
pub use refusal::*;
````
insert:
````
#[path = "🚪️door/🦀️.rs"]
mod door;
pub use door::*;
````

`M/🧬️model-aggregate-and-fixtures/🦀️.rs`: after
````
    pub fenestrations: Vec<Fenestration>,
````
insert:
````
    pub doors: Vec<Door>,
````

`M/🧬️model-aggregate-and-fixtures/🦀️.rs`: before
````
        for pv in &self.pv_systems {
            if !pv.thermal_parameters_valid() {
````
insert:
````
        for refusal in self.door_refusals() {
            diag.push(Error::severe(format!("{} {} breaks a door or opening rule", refusal.rule.id(), refusal.entity)));
        }
````

`M/🚫️refusal/🦀️.rs`: replace
````
    FenestrationPolygon,
}
````
with:
````
    FenestrationPolygon,
    DuplicateDoor,
    DoorHost,
    DoorProperties,
    DoorConstruction,
    DoorPolygon,
    OpeningArea,
    OpeningPair,
}
````

`M/🚫️refusal/🦀️.rs`: replace
````
pub const ALL: [Self; 23]
````
with:
````
pub const ALL: [Self; 30]
````

`M/🚫️refusal/🦀️.rs`: replace
````
Self::DuplicateZoneName, Self::FenestrationPolygon];
````
with:
````
Self::DuplicateZoneName, Self::FenestrationPolygon, Self::DuplicateDoor, Self::DoorHost, Self::DoorProperties, Self::DoorConstruction, Self::DoorPolygon, Self::OpeningArea, Self::OpeningPair];
````

`M/🚫️refusal/🦀️.rs`: replace
````
            Self::FenestrationPolygon => "fenestrationPolygon",
````
with:
````
            Self::FenestrationPolygon => "fenestrationPolygon",
            Self::DuplicateDoor => "duplicateDoor",
            Self::DoorHost => "doorHost",
            Self::DoorProperties => "doorProperties",
            Self::DoorConstruction => "doorConstruction",
            Self::DoorPolygon => "doorPolygon",
            Self::OpeningArea => "openingArea",
            Self::OpeningPair => "openingPair",
````

### M2. Run session: reason texts and capture of the doors

`SS/🦀️.rs`: replace
````
pub const ALL: [Self; 43]
````
with:
````
pub const ALL: [Self; 50]
````

`SS/🦀️.rs`: replace
````
Self::ModelRefused(ModelRule::FenestrationPolygon)
````
with:
````
Self::ModelRefused(ModelRule::FenestrationPolygon), Self::ModelRefused(ModelRule::DuplicateDoor), Self::ModelRefused(ModelRule::DoorHost), Self::ModelRefused(ModelRule::DoorProperties), Self::ModelRefused(ModelRule::DoorConstruction), Self::ModelRefused(ModelRule::DoorPolygon), Self::ModelRefused(ModelRule::OpeningArea), Self::ModelRefused(ModelRule::OpeningPair)
````
- If `ALL` no longer ends its refusals with `FenestrationPolygon`, append the seven at the END of `ALL` (the code is the index).

`SS/🦀️.rs`: after
````
                ModelRule::FenestrationPolygon => "modelFenestrationPolygon",
````
insert:
````
                ModelRule::DuplicateDoor => "modelDuplicateDoor",
                ModelRule::DoorHost => "modelDoorHost",
                ModelRule::DoorProperties => "modelDoorProperties",
                ModelRule::DoorConstruction => "modelDoorConstruction",
                ModelRule::DoorPolygon => "modelDoorPolygon",
                ModelRule::OpeningArea => "modelOpeningArea",
                ModelRule::OpeningPair => "modelOpeningPair",
````

`SS/🦀️.rs`: after
````
LocalizedLabel::native("The outline of window {0} is not a polygon in the plane of its surface", "Der Umriss von Fenster {0} ist kein Vieleck in der Ebene seiner Fläche"),
````
insert:
````
                ModelRule::DuplicateDoor => LocalizedLabel::native("Door {0} shares its id with another surface, window or door", "Tür {0} hat dieselbe ID wie eine andere Fläche, ein Fenster oder eine Tür"),
                ModelRule::DoorHost => LocalizedLabel::native("Door {0} sits in a surface the model does not have", "Tür {0} liegt in einer Fläche, die das Modell nicht enthält"),
                ModelRule::DoorProperties => LocalizedLabel::native("Door {0} needs a positive area and height and a sill height of zero or more", "Tür {0} braucht eine positive Fläche und Höhe und eine Brüstungshöhe ab null"),
                ModelRule::DoorConstruction => LocalizedLabel::native("Door {0} needs a construction of opaque layers or a glazing stack", "Tür {0} braucht einen Aufbau aus opaken Schichten oder einen Verglasungsaufbau"),
                ModelRule::DoorPolygon => LocalizedLabel::native("The outline of door {0} is not a polygon in the plane of its surface", "Der Umriss von Tür {0} ist kein Vieleck in der Ebene seiner Fläche"),
                ModelRule::OpeningArea => LocalizedLabel::native("The windows and doors of surface {0} are larger than the surface", "Die Fenster und Türen der Fläche {0} sind größer als die Fläche"),
                ModelRule::OpeningPair => LocalizedLabel::native("Surface {0} and its interzone partner both carry openings; keep them on one side", "Fläche {0} und ihr Zonen-Gegenstück haben beide Öffnungen; nur eine Seite darf welche haben"),
````
- Any localization or JSON roster of session reason ids (`SS/🔣️.json`, editor catalogue) gains the seven `model…` ids with the same texts.

`SS/🦀️.rs`: replace
````
const CAPTURE_LAST_LANE: u8 = 47;
````
with:
````
const CAPTURE_LAST_LANE: u8 = 48;
````
- Lane 48 = doors. If another change already took 48, use the next free lane in all three places and set `CAPTURE_LAST_LANE` to it.

`SS/🧮️retained-input/🦀️.rs`: before
````
            _ => return Ok(true),
        }
        Ok(self.lane > CAPTURE_LAST_LANE)
    }
}

fn vector_credit
````
insert:
````
            48 => nested!(doors, |item: &native::StateDoor| (item.name.capacity(), item.name.capacity())),
````

`SS/🧮️retained-input/🦀️.rs`: before
````
            _ => return Ok(true),
        }
        Ok(self.lane > CAPTURE_LAST_LANE)
    }


    pub(super) fn demand
````
insert:
````
            48 => dynamic!(doors, source_item, target_item, |item: &native::StateDoor| crate::model::Door { id: item.id, name: String::new(), surface_id: item.surface_id, construction_id: item.construction_id, area_m2: item.area_m2, height_m: item.height_m, sill_height_m: item.sill_height_m, vertices_m: Vec::new() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    1 => items!(&mut target_item.vertices_m, &source_item.vertices_m),
                    _ => finish_record!(),
                }
            }),
````

`SS/🧮️retained-input/🦀️.rs`: after
````
         47=>{if let Some((target,row))=rows!(gas_materials){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},
````
insert:
````
         48=>{if let Some((target,row))=rows!(doors){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.vertices_m,&row.vertices_m), _=>{}}}},
````

### M3. Snapshot: state, reads, diff rows, genesis, structure, schemas
- `StateDoor` takes exactly the attribute lines that stand above `pub struct StateFenestration`.

`ST/🦀️.rs`: before
````
/// 🧱️ Original Material fields
````
insert:
````
/// 🚪️ Original Door fields retain independent immutable payload authorities.
pub struct StateDoor {
 pub id: EntityId,
 pub name: SealedShared<String>,
 pub surface_id: EntityId,
 pub construction_id: EntityId,
 pub area_m2: f64,
 pub height_m: f64,
 pub sill_height_m: f64,
 pub vertices_m: SealedShared<Vec<[f64; 3]>>,
}
````

`ST/🦀️.rs`: replace
````
 fenestrations:PersistentList<StateFenestration>,shading_surfaces:
````
with:
````
 fenestrations:PersistentList<StateFenestration>,doors:PersistentList<StateDoor>,shading_surfaces:
````

`ST/👁️read/🦀️.rs`: after
````
 pub fenestrations:&'a PersistentList<StateFenestration>,
````
insert:
````
 pub doors:&'a PersistentList<StateDoor>,
````

`ST/👁️read/🦀️.rs`: after
````
fenestrations:&state.geometry.fenestrations,
````
insert:
````
 doors:&state.geometry.doors,
````

`ST/👁️read/🦀️.rs`: after
````
 pub fenestrations:Rows<'a,StateFenestration,Fenestration>,
````
insert:
````
 pub doors:Rows<'a,StateDoor,Door>,
````

`ST/👁️read/🦀️.rs`: after
````
fenestrations:Rows::over(self.fenestrations,fault),
````
insert:
````
  doors:Rows::over(self.doors,fault),
````
- Import `Door` and `StateDoor` in that file beside `Fenestration` / `StateFenestration` if they are named one by one.

`ST/🔺️diff/🦀️.rs`: before
````
state_patch!(StateMaterialPatch,
````
insert:
````
state_patch!(StateDoorPatch,state_door_fields for StateDoor {
 name:SealedShared<String>,
 surface_id:EntityId,
 construction_id:EntityId,
 area_m2:f64,
 height_m:f64,
 sill_height_m:f64,
 vertices_m:SealedShared<Vec<[f64; 3]>>,
});
````

`ST/🪡️fields/🔎️key/🦀️.rs`: replace
````
StateSurface,StateFenestration,
````
with:
````
StateSurface,StateFenestration,StateDoor,
````

`SN/🧬️original/🌱️genesis/🦀️.rs`: replace
````
fenestrations:PersistentList::default(),
````
with:
````
fenestrations:PersistentList::default(),doors:PersistentList::default(),
````

`SN/🌳️structure/🦀️.rs`: after
````
                ("fenestrations", model.fenestrations.len()),
````
insert:
````
                ("doors", model.doors.len()),
````

`SN/🌳️structure/🦀️.rs`: replace
````
        "fenestrations" => "Öffnungen",
````
with:
````
        "fenestrations" => "Fenster",
        "doors" => "Türen",
````

`DF/🧱️entities/🦀️.rs`: before
````
row_patch! {
    /// 🩹 Sparse patch over one [`Fenestration`] row.
````
insert:
````
row_patch! {
    /// 🩹 Sparse patch over one [`Door`] row.
    DoorPatch for crate::model::Door {
        key id: crate::model::EntityId;
        Set name: String,
        Set surface_id: crate::model::EntityId,
        Set construction_id: crate::model::EntityId,
        Set area_m2: f64,
        Set height_m: f64,
        Set sill_height_m: f64,
        Set vertices_m: Vec<[f64; 3]>,
    }
}
````

`DF/🧱️entities/🦀️.rs`: after
````
        Coll fenestrations: FenestrationPatch,
````
insert:
````
        Coll doors: DoorPatch,
````

`SN/⚡️model/🔣️.json`: replace
````
    "fenestrations",
````
with:
````
    "fenestrations",
    "doors",
````

`SN/⚡️model/🔣️.json`: before
````
    "materials": {
      "type": "array",
````
insert:
````
    "doors": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Door"
      }
    },
````

`SN/⚡️model/🔣️.json`: before
````
    "Fenestration": {
````
insert:
````
    "Door": {
      "type": "object",
      "additionalProperties": false,
      "required": ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m", "vertices_m"],
      "properties": {
        "id": {"type": "integer", "minimum": 0},
        "name": {"type": "string"},
        "surface_id": {"type": "integer", "minimum": 0},
        "construction_id": {"type": "integer", "minimum": 0},
        "area_m2": {"type": "number"},
        "height_m": {"type": "number"},
        "sill_height_m": {"type": "number"},
        "vertices_m": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}}
      }
    },
````

`SN/⚡️model/🟦️.ts`: before
````
export interface EnergyFenestration{
````
insert:
````
export interface EnergyDoor{id:number;name:string;surface_id:number;construction_id:number;area_m2:EnergyFloat;height_m:EnergyFloat;sill_height_m:EnergyFloat;vertices_m:EnergyVertex[]}
````

`SN/⚡️model/🟦️.ts`: replace
````
fenestrations:EnergyFenestration[];
````
with:
````
fenestrations:EnergyFenestration[];doors:EnergyDoor[];
````

`DF/🔣️.json`: replace
````
            "fenestrations",
````
with:
````
            "fenestrations",
            "doors",
````

`DF/🔣️.json`: before
````
            "shading_surfaces": {
              "$ref"
````
insert:
````
            "doors": {
              "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/model.json#/properties/doors"
            },
````

`DF/🟦️.ts`: replace
````
"surfaces"|"fenestrations"|"shading_surfaces"
````
with:
````
"surfaces"|"fenestrations"|"doors"|"shading_surfaces"
````

`DF/🧊️reference/🔗️.graphql`: before
````
type EnergyMaterialPatch {
````
insert:
````
type EnergyDoorPatch {
  id: Int!
  name: String
  surface_id: Int
  construction_id: Int
  area_m2: Float
  height_m: Float
  sill_height_m: Float
  vertices_m: [[Float!]!]
}

type EnergyDoorRows {
  removed: [EnergyRowCut!]
  inserted: [EnergyRowPut!]
  modified: [EnergyDoorPatch!]
}
````

`DF/🧊️reference/🔗️.graphql`: after
````
  fenestrations: EnergyFenestrationRows
````
insert:
````
  doors: EnergyDoorRows
````

`DF/🧊️reference/🛰️.proto`: before
````
message EnergyMaterialPatch {
````
insert:
````
message EnergyDoorPatch {
  uint32 id = 1;
  optional string name = 2;
  optional uint32 surface_id = 3;
  optional uint32 construction_id = 4;
  optional double area_m2 = 5;
  optional double height_m = 6;
  optional double sill_height_m = 7;
  repeated repeated double vertices_m = 8;
}

message EnergyDoorRows {
  repeated EnergyRowCut removed = 1;
  repeated EnergyRowPut inserted = 2;
  repeated EnergyDoorPatch modified = 3;
}
````

`DF/🧊️reference/🛰️.proto`: after
````
  optional EnergyFenestrationRows fenestrations = 7;
````
insert:
````
  optional EnergyDoorRows doors = 959;
````
- `vertices_m = 8` copies the neighbouring `EnergyFenestrationPatch` spelling.

`DF/🧊️reference/🟦️.ts`: before
````
export interface EnergyMaterialPatch 
````
insert:
````
export interface EnergyDoorPatch { readonly id:number; name?:string; surface_id?:number; construction_id?:number; area_m2?:EnergyFloat; height_m?:EnergyFloat; sill_height_m?:EnergyFloat; vertices_m?:((EnergyFloat)[])[] }
````
- In `DF/🧊️reference/🟦️.ts` also add `EnergyDoor` to the type import of line 2 and, in `EnergyModelPatch`, `doors?:EnergyRows<EnergyDoor,number,EnergyDoorPatch>;`.

`DF/🧊️reference/🔣️.json`: before
````
    "Fenestration": {
````
insert:
````
    "Door": {"type": "object", "additionalProperties": false, "required": ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m", "vertices_m"], "properties": {"id": {"type": "integer", "minimum": 0}, "name": {"type": "string"}, "surface_id": {"type": "integer", "minimum": 0}, "construction_id": {"type": "integer", "minimum": 0}, "area_m2": {"type": "number"}, "height_m": {"type": "number"}, "sill_height_m": {"type": "number"}, "vertices_m": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}}}},
    "DoorPatch": {"type": "object", "additionalProperties": false, "required": ["id"], "properties": {"id": {"type": "integer", "minimum": 0}, "name": {"type": "string"}, "surface_id": {"type": "integer", "minimum": 0}, "construction_id": {"type": "integer", "minimum": 0}, "area_m2": {"type": "number"}, "height_m": {"type": "number"}, "sill_height_m": {"type": "number"}, "vertices_m": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}}}},
    "DoorRows": {"type": "object", "additionalProperties": false, "properties": {"removed": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["index", "key"], "properties": {"index": {"type": "integer", "minimum": 0}, "key": {"type": "integer", "minimum": 0}}}}, "inserted": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["index", "row"], "properties": {"index": {"type": "integer", "minimum": 0}, "row": {"$ref": "#/$defs/Door"}}}}, "modified": {"type": "array", "items": {"$ref": "#/$defs/DoorPatch"}}}},
````

`DF/🧊️reference/🔣️.json`: before
````
        "fenestrations": {
          "$ref": "#/$defs/FenestrationRows"
````
insert:
````
        "doors": {
          "$ref": "#/$defs/DoorRows"
        },
````
- Every committed snapshot document (mutation, snapshot, diff, SQLite and io fixtures, `W/**/🗣️.dsl.semio` assets that spell every collection) gains `"doors": []` right after `fenestrations`, by hand, in the same batch as the schema change. The door vectors already have it.

### M4. Crates, aggregate, ledger
- Record in `📓️mutation-tag-ledger.md`: 950-958 = the nine door kinds (table in `doors-interface.md`); `binaryTag` 320-328. Then `repo dependencies lock`.

`W/Cargo.toml`: after
````
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪟️fenestration/📦️packages/🦀️rust",
````
insert:
````
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚪️door/📦️packages/🦀️rust",
````

`W/Cargo.toml`: before
````
[workspace.dependencies.semio-s-artifact-energy-model-mut-fenestration]
````
insert:
````
[workspace.dependencies.semio-s-artifact-energy-model-mut-door]
path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚪️door/📦️packages/🦀️rust"
````

`MU/📦️packages/🦀️rust/Cargo.toml`: before
````
semio-s-artifact-energy-model-mut-fenestration = { workspace = true }
````
insert:
````
semio-s-artifact-energy-model-mut-door = { workspace = true }
````

`MU/🧱️surface/📦️packages/🦀️rust/Cargo.toml`: before
````
semio-s-artifact-energy-model-mut-fenestration = { workspace = true }
````
insert:
````
semio-s-artifact-energy-model-mut-door = { workspace = true }
````

`MU/🧪️tests/🔬️fixtures/📦️packages/🦀️rust/Cargo.toml`: before
````
semio-s-artifact-energy-model-mut-fenestration = { workspace = true }
````
insert:
````
semio-s-artifact-energy-model-mut-door = { workspace = true }
````

`MU/🦀️.rs`: after
````
extern crate semio_s_artifact_energy_model_mut_fenestration as fenestration_mutations;
````
insert:
````
extern crate semio_s_artifact_energy_model_mut_door as door_mutations;
````

`MU/🦀️.rs`: after
````
    DeleteGasMaterial(crate::window_layer_gas_mutations::DeleteGasMaterial),
````
insert:
````
    CreateDoor(crate::door_mutations::CreateDoor),
    DeleteDoor(crate::door_mutations::DeleteDoor),
    RenameDoor(crate::door_mutations::RenameDoor),
    ChangeDoorSurface(crate::door_mutations::ChangeDoorSurface),
    ChangeDoorConstruction(crate::door_mutations::ChangeDoorConstruction),
    ChangeDoorArea(crate::door_mutations::ChangeDoorArea),
    ChangeDoorHeight(crate::door_mutations::ChangeDoorHeight),
    ChangeDoorSillHeight(crate::door_mutations::ChangeDoorSillHeight),
    ReplaceDoorVertices(crate::door_mutations::ReplaceDoorVertices),
````
- Door variants go at the END of the enum (before `MoveSelection` if that is mounted in the same batch or later; order in the enum is the binary ordinal, so follow what is already landed).

`MU/🔣️.json`: after
````
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/delete-gas-material/schema.json"
    },
````
insert:
````
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/create-door/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/delete-door/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/rename-door/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/change-door-surface/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/change-door-construction/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/change-door-area/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/change-door-height/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/change-door-sill-height/schema.json"
    },
    {
      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/replace-door-vertices/schema.json"
    },
````

`MU/🟦️.ts`: after
````
from "./🪟️fenestration/🟦️.ts";
````
insert:
````
import type { CreateDoor, DeleteDoor, RenameDoor, ChangeDoorSurface, ChangeDoorConstruction, ChangeDoorArea, ChangeDoorHeight, ChangeDoorSillHeight, ReplaceDoorVertices } from "./🚪️door/🟦️.ts";
````

`MU/🟦️.ts`: after
````
  | DeleteGasMaterial
````
insert:
````
  | CreateDoor
  | DeleteDoor
  | RenameDoor
  | ChangeDoorSurface
  | ChangeDoorConstruction
  | ChangeDoorArea
  | ChangeDoorHeight
  | ChangeDoorSillHeight
  | ReplaceDoorVertices
````

`MU/🔗️.graphql`: after
````
  | DeleteGasMaterial
````
insert:
````
  | CreateDoor
  | DeleteDoor
  | RenameDoor
  | ChangeDoorSurface
  | ChangeDoorConstruction
  | ChangeDoorArea
  | ChangeDoorHeight
  | ChangeDoorSillHeight
  | ReplaceDoorVertices
````

`MU/🔗️.graphql`: before
````
type ChangePvSystemTemperatureCoefficient {
````
insert:
````
type CreateDoor { id:Int! name:String! surfaceId:Int! constructionId:Int! areaM2:Float! heightM:Float! sillHeightM:Float! verticesM:[[Float!]!]! index:Int }
type DeleteDoor { id:Int! }
type RenameDoor { id:Int! newName:String! }
type ChangeDoorSurface { id:Int! newSurfaceId:Int! }
type ChangeDoorConstruction { id:Int! newConstructionId:Int! }
type ChangeDoorArea { id:Int! newAreaM2:Float! }
type ChangeDoorHeight { id:Int! newHeightM:Float! }
type ChangeDoorSillHeight { id:Int! newSillHeightM:Float! }
type ReplaceDoorVertices { id:Int! newVerticesM:[[Float!]!]! }
````

`MU/🛰️.proto`: after
````
    DeleteGasMaterial delete_gas_material = 940;
````
insert:
````
    CreateDoor create_door = 950;
    DeleteDoor delete_door = 951;
    RenameDoor rename_door = 952;
    ChangeDoorSurface change_door_surface = 953;
    ChangeDoorConstruction change_door_construction = 954;
    ChangeDoorArea change_door_area = 955;
    ChangeDoorHeight change_door_height = 956;
    ChangeDoorSillHeight change_door_sill_height = 957;
    ReplaceDoorVertices replace_door_vertices = 958;
````

`MU/🛰️.proto`: before
````
message ChangePvSystemTemperatureCoefficient {
````
insert:
````
message Vertex3 { double x = 1; double y = 2; double z = 3; }
message CreateDoor { uint32 id = 1; string name = 2; uint32 surface_id = 3; uint32 construction_id = 4; double area_m2 = 5; double height_m = 6; double sill_height_m = 7; repeated Vertex3 vertices_m = 8; optional uint32 index = 9; }
message DeleteDoor { uint32 id = 1; }
message RenameDoor { uint32 id = 1; string new_name = 2; }
message ChangeDoorSurface { uint32 id = 1; uint32 new_surface_id = 2; }
message ChangeDoorConstruction { uint32 id = 1; uint32 new_construction_id = 2; }
message ChangeDoorArea { uint32 id = 1; double new_area_m2 = 2; }
message ChangeDoorHeight { uint32 id = 1; double new_height_m = 2; }
message ChangeDoorSillHeight { uint32 id = 1; double new_sill_height_m = 2; }
message ReplaceDoorVertices { uint32 id = 1; repeated Vertex3 new_vertices_m = 2; }
````
- If `Vertex3` (or another three-double message used for polygons) already exists in that proto, use it and drop the added one.

`A/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio`: after
````
record delete-gas-material tag=312
field payload bytes
````
insert:
````
record create-door tag=320
field payload bytes
record delete-door tag=321
field payload bytes
record rename-door tag=322
field payload bytes
record change-door-surface tag=323
field payload bytes
record change-door-construction tag=324
field payload bytes
record change-door-area tag=325
field payload bytes
record change-door-height tag=326
field payload bytes
record change-door-sill-height tag=327
field payload bytes
record replace-door-vertices tag=328
field payload bytes
````

`A/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio`: after
````
delete-gas-material = "delete-gas-material" "id" "=" NUMBER
````
insert:
````
create-door = "create-door" "id" "=" NUMBER "name" "=" TEXT "surface-id" "=" NUMBER "construction-id" "=" NUMBER "area-m2" "=" NUMBER "height-m" "=" NUMBER "sill-height-m" "=" NUMBER "vertices-m" "=" TEXT "index" "=" NUMBER
delete-door = "delete-door" "id" "=" NUMBER
rename-door = "rename-door" "id" "=" NUMBER "new-name" "=" TEXT
change-door-surface = "change-door-surface" "id" "=" NUMBER "new-surface-id" "=" NUMBER
change-door-construction = "change-door-construction" "id" "=" NUMBER "new-construction-id" "=" NUMBER
change-door-area = "change-door-area" "id" "=" NUMBER "new-area-m2" "=" NUMBER
change-door-height = "change-door-height" "id" "=" NUMBER "new-height-m" "=" NUMBER
change-door-sill-height = "change-door-sill-height" "id" "=" NUMBER "new-sill-height-m" "=" NUMBER
replace-door-vertices = "replace-door-vertices" "id" "=" NUMBER "new-vertices-m" "=" TEXT
````

`A/🚪️io/📝️text/🧬️mutations/📖️mutations.grammar.semio`: after
````
delete-gas-material = "delete-gas-material" "id" "=" NUMBER
````
insert:
````
create-door = "create-door" "id" "=" NUMBER "name" "=" TEXT "surface-id" "=" NUMBER "construction-id" "=" NUMBER "area-m2" "=" NUMBER "height-m" "=" NUMBER "sill-height-m" "=" NUMBER "vertices-m" "=" TEXT "index" "=" NUMBER
delete-door = "delete-door" "id" "=" NUMBER
rename-door = "rename-door" "id" "=" NUMBER "new-name" "=" TEXT
change-door-surface = "change-door-surface" "id" "=" NUMBER "new-surface-id" "=" NUMBER
change-door-construction = "change-door-construction" "id" "=" NUMBER "new-construction-id" "=" NUMBER
change-door-area = "change-door-area" "id" "=" NUMBER "new-area-m2" "=" NUMBER
change-door-height = "change-door-height" "id" "=" NUMBER "new-height-m" "=" NUMBER
change-door-sill-height = "change-door-sill-height" "id" "=" NUMBER "new-sill-height-m" "=" NUMBER
replace-door-vertices = "replace-door-vertices" "id" "=" NUMBER "new-vertices-m" "=" TEXT
````
- The two grammars: add each new rule name to the file's mutation alternation as well, wherever `delete-gas-material` is listed there. Vertex rings follow the spelling of `replace-shading-surface-vertices`.

`MU/🧪️tests/🔬️fixtures/🦀️.rs`: after
````
extern crate semio_s_artifact_energy_model_mut_fenestration as fenestration_mutations;
````
insert:
````
extern crate semio_s_artifact_energy_model_mut_door as door_mutations;
````

`MU/🧪️tests/🔬️fixtures/🏷️kinds/🦀️.rs`: after
````
    "delete-gas-material",
````
insert:
````
    "create-door",
    "delete-door",
    "rename-door",
    "change-door-surface",
    "change-door-construction",
    "change-door-area",
    "change-door-height",
    "change-door-sill-height",
    "replace-door-vertices",
````

`MU/🧪️tests/🔬️fixtures/🗂️directories/🦀️.rs`: after
````
    ("delete-gas-material", "🥂️window-layer/💨️delete-gas"),
````
insert:
````
    ("create-door", "🚪️door/🛎️create"),
    ("delete-door", "🚪️door/🗝️delete"),
    ("rename-door", "🚪️door/🔐️rename"),
    ("change-door-surface", "🚪️door/🛗️change-surface"),
    ("change-door-construction", "🚪️door/🪜️change-construction"),
    ("change-door-area", "🚪️door/🚏️change-area"),
    ("change-door-height", "🚪️door/⛩️change-height"),
    ("change-door-sill-height", "🚪️door/🕌️change-sill-height"),
    ("replace-door-vertices", "🚪️door/🧵️replace-vertices"),
````

`MU/🧪️tests/🔬️fixtures/📦️packages/🦀️rust/Cargo.toml`: before
````
[[test]]
name = "enclosure_vectors"
````
insert:
````
[[test]]
name = "door_vectors"
path = "../../../🔬️door/🦀️.rs"
````
- `🧵️probe-corpus` / `wire_probes()`: add one literal per door variant where the corpus lists the variants.

### M5. Native paths: ring rule, host-plane rule for doors, wall deletion, construction deletion

`MU/✨️derive/🌱️create/🧭️rules/🦀️.rs`: replace
````
 "finite-points"=>{let Type::Array(array)=ty
````
with:
````
 "finite-points"|"finite-ring"=>{let Type::Array(array)=ty
````

`MU/✨️derive/🌱️create/🧭️rules/🦀️.rs`: replace
````
quote!(input.get().#field[offset][0].is_finite()&&input.get().#field[offset][1].is_finite()&&input.get().#field[offset][2].is_finite())},
````
with:
````
let finite=quote!(input.get().#field[offset][0].is_finite()&&input.get().#field[offset][1].is_finite()&&input.get().#field[offset][2].is_finite());if kind=="finite-ring"{quote!(input.get().#field.len()>=3&&#finite)}else{finite}},
````
- `finite-ring` = empty, or at least three finite points. If `kind` is a `String` there, compare `kind.as_str()`.

`MU/✨️derive/🧬️schema/🔣️.json`: replace
````
"finite-points",
              "ordered-identifiers"
````
with:
````
"finite-points",
              "finite-ring",
              "ordered-identifiers"
````

`MU/✨️derive/🧬️schema/🔣️.json`: replace
````
"fenestrations",
        "adjacency_pairs"
      ]
````
with:
````
"fenestrations",
        "doors",
        "adjacency_pairs"
      ]
````

`MU/✨️derive/🦀️.rs`: replace
````
if row!="StateFenestration"||field!="vertices_m"
````
with:
````
if (row!="StateFenestration"&&row!="StateDoor")||field!="vertices_m"
````

`MU/✨️derive/🦀️.rs`: replace
````
OriginalFenestrationPlane for #plan{const TOLERANCE
````
with:
````
OriginalFenestrationPlane for #plan{type Row=#snapshot::state::#row;const TOLERANCE
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace
````
use crate::snapshot::state::{StateFenestration,StateSurface};
````
with:
````
use crate::snapshot::state::{StateDoor,StateFenestration,StateSurface};
/// 🕳️ An opening row names the surface whose plane holds its polygon.
pub trait HostedRow:EntityRow+'static{fn host(&self)->&u32;}
impl HostedRow for StateFenestration{fn host(&self)->&u32{&self.surface_id.0}}
impl HostedRow for StateDoor{fn host(&self)->&u32{&self.surface_id.0}}
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace
````
pub trait OriginalFenestrationPlane:Send+Sync+'static{const TOLERANCE:f64;
````
with:
````
pub trait OriginalFenestrationPlane:Send+Sync+'static{type Row:HostedRow;const TOLERANCE:f64;
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace
````
r:RetainedCloneRef<'_,StateFenestration>)->Result<(),ValueError>{
````
with:
````
r:RetainedCloneRef<'_,S::Row>)->Result<(),ValueError>{
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace
````
OwnedRowValidation<Vec<[f64;3]>,StateFenestration> for
````
with:
````
OwnedRowValidation<Vec<[f64;3]>,S::Row> for
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace
````
r:RetainedCloneRef<'_,StateFenestration>,body:usize,_:u64)
````
with:
````
r:RetainedCloneRef<'_,S::Row>,body:usize,_:u64)
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace
````
r:RetainedCloneRef<'_,StateFenestration>,body:usize,max:u64,
````
with:
````
r:RetainedCloneRef<'_,S::Row>,body:usize,max:u64,
````

`MU/🧳️native/🧬️value/🌐️plane/🦀️.rs`: replace (all 2)
````
r.project(0,|r|&r.surface_id.0)
````
with:
````
r.project(0,|r|r.host())
````
- `EntityRow` comes in through `use super::*`; if not, import it from `crate::snapshot::state::fields`. Re-export `HostedRow` next to `OriginalFenestrationPlane` in `🧳️native/🧬️value/🦀️.rs` only if a caller names it (the derive does not).

`MU/✨️derive/✂️delete/🧱️surface/🦀️.rs`: replace
````
json!(["fenestrations","adjacency_pairs"])
````
with:
````
json!(["fenestrations","doors","adjacency_pairs"])
````

`MU/✨️derive/✂️delete/🧱️surface/🦀️.rs`: replace
````
let cascade=diagnostic(&r["diagnostics"],"cascade",c)?;
````
with:
````
let cascade=diagnostic(&r["diagnostics"],"cascade",c)?;let door=quote::format_ident!("{}Door",plan);let door_spec=quote!(<<crate::CreateDoor as ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowRecreation>::Spec as ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowBirthSpec>);
````

`MU/✨️derive/✂️delete/🧱️surface/🦀️.rs`: replace
````
Vertices(crate::ReplaceFenestrationVertices),Pair(crate::ConnectSurfaces)}
````
with:
````
Vertices(crate::ReplaceFenestrationVertices),Door(crate::CreateDoor),Pair(crate::ConnectSurfaces)}
 #[doc(hidden)]pub struct #door;impl ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowBirthSpec for #door{type Payload=#s::state::StateDoor;type Context=usize;type Row=#item;type Fields=#door_spec::Fields;fn validate_context(rank:usize)->Result<(),::semio_framework_value::ValueError>{#door_spec::validate_context(rank)}fn finish(p: ::semio_framework_value::RetainedCloneRef<'_,Self::Payload>,f:<Self::Fields as ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowFieldsPreparation<Self::Payload>>::Fields,rank:usize)->Result<Self::Row,::semio_framework_value::ValueError>{Ok(#item::Door(#door_spec::finish(p,f,rank)?))}}
````

`MU/✨️derive/✂️delete/🧱️surface/🦀️.rs`: replace
````
type Vertices=#vertices;const CASCADE
````
with:
````
type Vertices=#vertices;type Door=#door;const CASCADE
````

`MU/✨️derive/✂️delete/🧱️surface/🦀️.rs`: replace
````
+From<crate::ReplaceFenestrationVertices>+From<crate::ConnectSurfaces>)
````
with:
````
+From<crate::ReplaceFenestrationVertices>+From<crate::CreateDoor>+From<crate::ConnectSurfaces>)
````

`MU/✨️derive/✂️delete/🧱️surface/🦀️.rs`: replace
````
#item::Vertices(p)=>p.into(),#item::Pair(p)=>p.into()}
````
with:
````
#item::Vertices(p)=>p.into(),#item::Door(p)=>p.into(),#item::Pair(p)=>p.into()}
````

`MU/🧱️surface/🦀️.rs`: after
````
pub use fenestration_mutations::{CreateFenestration};
````
insert:
````
pub use door_mutations::CreateDoor;
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
StateFenestration,StateAdjacencyPair,fields::RetainedBranchProjection}
````
with:
````
StateFenestration,StateDoor,StateAdjacencyPair,fields::RetainedBranchProjection}
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: after
````
 type Vertices:RowBirthSpec<Payload=StateFenestration,Context=usize,Row=Self::Inverse>;
````
insert:
````
 type Door:RowBirthSpec<Payload=StateDoor,Context=usize,Row=Self::Inverse>;
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
 surfaces:Option<Box<CascadeFilter<StateSurface>>>,
````
with:
````
 doors:Option<Box<CascadeFilter<StateDoor>>>,next_doors:Held<PersistentList<StateDoor>>,old_doors:Held<PersistentList<StateDoor>>,door_inverse:Option<Box<RowBirthPreparation<S::Door,OwnedRecordForm>>>,
 surfaces:Option<Box<CascadeFilter<StateSurface>>>,
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
custody_impl!(surface_inverse,window_inverse,
````
with:
````
custody_impl!(door_inverse,doors,next_doors,old_doors,surface_inverse,window_inverse,
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
   31=>Ok((nested(self.branch.as_ref().ok_or_else(invalid)?.take_demand()?,
````
with:
````
   33=>Ok((birth::<CascadeFilter<StateDoor>>(),1)),
   34=>{let(d,w)=self.doors.as_ref().ok_or_else(invalid)?.quote(ge.project(3,|g|&g.doors),nb,max)?;Ok((nested(d,1)?,w))},
   35=>{let(d,w)=self.doors.as_ref().ok_or_else(invalid)?.take_quote(nb)?;Ok((nested(d,2*size_of::<Option<PersistentList<StateDoor>>>()+2*size_of::<usize>()+1)?,w))},
   36=>Ok((Cursor::demand(&self.doors,b)?,Cursor::work(&self.doors,b)?)),
   37=>Ok((nested(RetainedBranchProjection::<Geometry>::exchange_demand::<PersistentList<StateDoor>>(),1)?,1)),
   31=>Ok((nested(self.branch.as_ref().ok_or_else(invalid)?.take_demand()?,
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
p=step.progress();if self.pairs.is_none(){self.phase=24;}},
````
with:
````
p=step.progress();if self.pairs.is_none(){self.phase=33;}},
    33=>{self.doors=Some(Box::new(CascadeFilter::new(|r:&StateDoor,k|usize::from(r.surface_id.0==k))));self.phase=34;p=receipt(birth::<CascadeFilter<StateDoor>>());},
    34=>{let key=self.key;let c=self.doors.as_mut().ok_or_else(invalid)?;let src=ge.project(3,|g|&g.doors);let step=protocol::retained_routed!(self.flight,effect,recover,1,b,max,None,work,|r| c.advance_reply(src,key,nb,max,&mut effect.nested(child(g,1)),r,false),c.advance_reply(src,key,nb,max,&mut effect.nested(child(g,1)),r,true));p=add(step?.progress(),1)?;if c.ready(){self.phase=35;}},
    35=>{let extra=2*size_of::<Option<PersistentList<StateDoor>>>()+2*size_of::<usize>()+1;let c=self.doors.as_mut().ok_or_else(invalid)?;let(v,paid)=c.take(nb,effect,&mut work)?;p=add(paid,extra)?;if let Some(v)=v{self.count=self.count.checked_add(c.weight()).ok_or_else(invalid)?;self.next_doors.set(v);c.begin_close();self.phase=36;}},
    36=>{let step=custody::finish(&mut self.flight,&mut self.doors,b,effect,&mut work,recover)?;p=step.progress();if self.doors.is_none(){self.phase=24;}},
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
p=add(c.exchange(|b|&mut b.adjacency_pairs,next_pairs.slot(),old_pairs.slot(),&mut effect.nested(child(g,1)))?.1,1)?;self.phase=29;},
````
with:
````
p=add(c.exchange(|b|&mut b.adjacency_pairs,next_pairs.slot(),old_pairs.slot(),&mut effect.nested(child(g,1)))?.1,1)?;self.phase=37;},
    37=>{let Self{branch,next_doors,old_doors,..}=self;let c=branch.as_mut().ok_or_else(invalid)?;p=add(c.exchange(|b|&mut b.doors,next_doors.slot(),old_doors.slot(),&mut effect.nested(child(g,1)))?.1,1)?;self.phase=29;},
````
- The guard `self.phase>=99` and the terminal phases 99/100 are unchanged; 33-37 are the unused numbers below them.

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
0=>Ok((scalar(size_of::<StateAdjacencyPair>()+size_of::<StateFenestration>()+
````
with:
````
0=>Ok((scalar(size_of::<StateAdjacencyPair>()+size_of::<StateFenestration>()+size_of::<StateDoor>()+
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>Ok((birth::<RowBirthPreparation<S::Surface,OwnedRecordForm>>(),1)),_=>Err(invalid())},
````
with:
````
3=>Ok((birth::<RowBirthPreparation<S::Surface,OwnedRecordForm>>(),1)),6=>Ok((birth::<RowBirthPreparation<S::Door,OwnedRecordForm>>(),1)),_=>Err(invalid())},
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
    3=>{let(d,w)=self.surface_inverse.as_ref().ok_or_else(invalid)?.quote(
````
with:
````
    6=>{let(d,w)=self.door_inverse.as_ref().ok_or_else(invalid)?.quote(Self::door_of(&self.source,self.inverse_rank)?,nb,max)?;Ok((nested(d,1)?,w))},
    3=>{let(d,w)=self.surface_inverse.as_ref().ok_or_else(invalid)?.quote(
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>self.surface_inverse.as_ref().ok_or_else(invalid)?.take_quote()?,_=>return Err(invalid())}
````
with:
````
3=>self.surface_inverse.as_ref().ok_or_else(invalid)?.take_quote()?,6=>self.door_inverse.as_ref().ok_or_else(invalid)?.take_quote()?,_=>return Err(invalid())}
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>Ok((Cursor::demand(&self.surface_inverse,b)?,Cursor::work(&self.surface_inverse,b)?)),_=>Err(invalid())},
````
with:
````
3=>Ok((Cursor::demand(&self.surface_inverse,b)?,Cursor::work(&self.surface_inverse,b)?)),6=>Ok((Cursor::demand(&self.door_inverse,b)?,Cursor::work(&self.door_inverse,b)?)),_=>Err(invalid())},
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: before
````
 fn check_body(&self,b:usize)
````
insert:
````
 fn door_of(source:&Sourced<GeometryAlias>,rank:usize)->Result<RetainedCloneRef<'_,StateDoor>,ValueError>{source.get().ok_or_else(invalid)?.borrow().try_project(rank,|g|g.get().doors.get(rank).ok_or_else(invalid))}
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
0=>{if self.inverse_rank==0{self.inverse_mode=1;self.inverse_rank=ge.get().fenestrations.len();}
````
with:
````
0=>{if self.inverse_rank==0{self.inverse_mode=5;self.inverse_rank=ge.get().doors.len();}
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
      1=>{if self.inverse_rank==0{self.inverse_mode=3;
````
with:
````
      5=>{if self.inverse_rank==0{self.inverse_mode=1;self.inverse_rank=ge.get().fenestrations.len();}else{self.inverse_rank-=1;let row=ge.get().doors.get(self.inverse_rank).ok_or_else(invalid)?;if row.surface_id.0==self.key{self.inverse_mode=6;self.inverse_phase=1;}}},
      1=>{if self.inverse_rank==0{self.inverse_mode=3;
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>self.surface_inverse=Some(Box::new(RowBirthPreparation::with_context(self.rank.ok_or_else(invalid)?))),
````
with:
````
3=>self.surface_inverse=Some(Box::new(RowBirthPreparation::with_context(self.rank.ok_or_else(invalid)?))),6=>self.door_inverse=Some(Box::new(RowBirthPreparation::with_context(self.inverse_rank))),
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
let Self{source,row,vertices_inverse,window_inverse,surface_inverse,
````
with:
````
let Self{source,row,door_inverse,vertices_inverse,window_inverse,surface_inverse,
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>drive!(surface_inverse,row.as_ref().ok_or_else(invalid)?.borrow()?),
````
with:
````
3=>drive!(surface_inverse,row.as_ref().ok_or_else(invalid)?.borrow()?),6=>drive!(door_inverse,Self::door_of(source,rank)?),
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(g,extra)))?,
````
with:
````
3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(g,extra)))?,6=>self.door_inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(g,extra)))?,
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.begin_close(),_=>{}}
````
with:
````
3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.begin_close(),6=>self.door_inverse.as_mut().ok_or_else(invalid)?.begin_close(),_=>{}}
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>custody::finish(&mut self.flight,&mut self.surface_inverse,b,effect,work,recover)?,
````
with:
````
3=>custody::finish(&mut self.flight,&mut self.surface_inverse,b,effect,work,recover)?,6=>custody::finish(&mut self.flight,&mut self.door_inverse,b,effect,work,recover)?,
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>self.surface_inverse.is_none(),_=>false};
````
with:
````
3=>self.surface_inverse.is_none(),6=>self.door_inverse.is_none(),_=>false};
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
3=>{self.inverse_mode=4;self.inverse_phase=5;},
````
with:
````
3=>{self.inverse_mode=4;self.inverse_phase=5;},6=>{self.inverse_mode=5;self.inverse_phase=0;},
````

`MU/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs`: replace
````
surface_inverse:None,window_inverse:None,vertices_inverse:None,
````
with:
````
surface_inverse:None,window_inverse:None,vertices_inverse:None,doors:None,next_doors:Default::default(),old_doors:Default::default(),door_inverse:None,
````
- In `MU/🧱️surface/🪚️delete/🧬️schema/🔣️.json`: `"cascade": ["fenestrations", "doors", "adjacency_pairs"]` and the cascade message `Surface deletion also removed hosted fenestrations, doors and adjacency pairs.` (same key order as the file).

`MU/🧱️surface/🪚️delete/🔺️diff/🦀️.rs`: replace
````
AdjacencyPairPatch, FenestrationPatch, ModelPatch
````
with:
````
AdjacencyPairPatch, DoorPatch, FenestrationPatch, ModelPatch
````

`MU/🧱️surface/🪚️delete/🔺️diff/🦀️.rs`: after
````
    let fenestrations = base.model.fenestrations.iter().filter(|item| item.surface_id == payload.id).count();
````
insert:
````
    let doors = base.model.doors.iter().filter(|item| item.surface_id == payload.id).count();
````

`MU/🧱️surface/🪚️delete/🔺️diff/🦀️.rs`: after
````
        fenestrations: Rows::<FenestrationPatch>::removing_where(&base.model.fenestrations, |item| item.surface_id == payload.id),
````
insert:
````
        doors: Rows::<DoorPatch>::removing_where(&base.model.doors, |item| item.surface_id == payload.id),
````

`MU/🧱️surface/🪚️delete/🔺️diff/🦀️.rs`: replace
````
if fenestrations + pairs == 0 {
````
with:
````
if fenestrations + doors + pairs == 0 {
````

`MU/🧱️surface/🪚️delete/🔺️diff/🦀️.rs`: replace
````
{fenestrations} fenestration(s) and {pairs} adjacency pair(s)
````
with:
````
{fenestrations} fenestration(s), {doors} door(s) and {pairs} adjacency pair(s)
````

`MU/🧱️surface/🪚️delete/↩️inverse/🦀️.rs`: replace
````
+ From<crate::fenestration_geometry_mutations::ReplaceFenestrationVertices>,
````
with:
````
+ From<crate::fenestration_geometry_mutations::ReplaceFenestrationVertices> + From<crate::door_mutations::CreateDoor>,
````

`MU/🧱️surface/🪚️delete/↩️inverse/🦀️.rs`: before
````
    for (pair_index, pair) in base.model.adjacency_pairs.iter()
````
insert:
````
    for (door_index, door) in base.model.doors.iter().enumerate().filter(|(_, item)| item.surface_id == payload.id) {
        steps.push(crate::door_mutations::create_door(door.id, door.name.clone(), door.surface_id, door.construction_id, door.area_m2, door.height_m, door.sill_height_m, door.vertices_m.clone(), Some(door_index as u32)));
    }
````
- In `MU/🧱️surface/🪚️delete/🧊️reference/🦀️.rs` add `+ From<crate::door_mutations::CreateDoor>` to both `Op:` bound lists (as `CreateFenestration` stands there).

`MU/🧱️surface/🦀️.rs`: after
````
extern crate semio_s_artifact_energy_model_mut_fenestration as fenestration_mutations;
````
insert:
````
extern crate semio_s_artifact_energy_model_mut_door as door_mutations;
````

`MU/🏗️construction/🧨️delete/🔺️diff/🦀️.rs`: replace
````
        || base.model.fenestrations.iter().any(|fenestration| fenestration.glazing_construction_id == Some(payload.id)) {
````
with:
````
        || base.model.fenestrations.iter().any(|fenestration| fenestration.glazing_construction_id == Some(payload.id))
        || base.model.doors.iter().any(|door| door.construction_id == payload.id) {
````

`MU/🏗️construction/🧨️delete/🔺️diff/🦀️.rs`: replace
````
is still assigned to a surface or fenestration.
````
with:
````
is still assigned to a surface, fenestration or door.
````

`MU/🏗️construction/🧨️delete/↩️inverse/🦀️.rs`: replace
````
if base.model.surfaces.iter().any(|surface| surface.construction_id == payload.id) {
````
with:
````
if base.model.surfaces.iter().any(|surface| surface.construction_id == payload.id) || base.model.doors.iter().any(|door| door.construction_id == payload.id) {
````

`MU/🏗️construction/🧨️delete/🧬️schema/🔣️.json`: before
````
        {
          "kind": "references",
          "row": "StateFenestration",
````
insert:
````
        {
          "kind": "references",
          "row": "StateDoor",
          "branch": "geometry",
          "collection": "doors",
          "field": "construction_id",
          "storage": "direct"
        },
````
- Adjust the indentation of that block to the file.

`MU/🧪️tests/🔬️surface/🦀️.rs`: after
````
    mod tests_cascades_a_window;
````
insert:
````
    #[path = "../../🧱️surface/🪚️delete/🧪️tests/✅️cascades-a-door/🦀️.rs"]
    mod tests_cascades_a_door;
````

`MU/🧪️tests/🔬️construction/🦀️.rs`: after
````
    #[path = "../../🏗️construction/🧨️delete/🧪️tests/✅️applies/🦀️.rs"]
    mod tests_applies;
````
insert:
````
    #[path = "../../🏗️construction/🧨️delete/🧪️tests/⛔️refuses-a-door/🦀️.rs"]
    mod tests_refuses_a_door;
````

### M6. `move-selection` carries doors (after its own mount and its step 2a, which puts doors into `Building::apertures`)

`MU/🧭️selection/🧮️kernel/🦀️.rs`: after
````
    Area(u32, f64),
````
insert:
````
    DoorPolygon(u32, Vec<P3>),
    DoorSill(u32, f64),
    DoorHeight(u32, f64),
    DoorArea(u32, f64),
````

`MU/🧭️selection/🧮️kernel/🦀️.rs`: before
````
    for zone in &before.zones {
        let (was, now)
````
insert:
````
    for new in after.apertures.iter().filter(|opening| opening.authored) {
        let (Some(old), Some(stored)) = (before.aperture(new.id), model.doors.iter().find(|door| door.id.0 == new.id)) else { continue };
        if old.ring == new.ring && old.area == new.area && old.height == new.height && old.sill == new.sill { continue; }
        let held = found.len();
        if (old.area - new.area).abs() > 1e-9 { found.push(Change::DoorArea(new.id, new.area)); }
        if (old.height - new.height).abs() > 1e-9 { found.push(Change::DoorHeight(new.id, new.height)); }
        if (old.sill - new.sill).abs() > 1e-9 { found.push(Change::DoorSill(new.id, new.sill)); }
        if stored.vertices_m != new.ring { found.push(Change::DoorPolygon(new.id, new.ring.clone())); }
        let host = model.surfaces.iter().find(|surface| surface.id == stored.surface_id);
        let restorable = stored.has_valid_properties() && host.is_none_or(|host| crate::engine_geometry::polygon_lies_on_plane(&stored.vertices_m, &host.vertices_m, FENESTRATION_PLANE_TOLERANCE_M));
        if found.len() > held && !restorable { return Err(Rejection::Unrestorable(new.id)); }
    }
````

`MU/🧭️selection/↔️move/🔺️diff/🦀️.rs`: replace
````
use crate::diff::{AdjacencyPairPatch, FenestrationPatch,
````
with:
````
use crate::diff::{AdjacencyPairPatch, DoorPatch, FenestrationPatch,
````

`MU/🧭️selection/↔️move/🔺️diff/🦀️.rs`: after
````
    let window = |row: FenestrationPatch| ModelPatch { fenestrations: Rows::modifying(row), ..Default::default() };
````
insert:
````
    let door = |row: DoorPatch| ModelPatch { doors: Rows::modifying(row), ..Default::default() };
````

`MU/🧭️selection/↔️move/🔺️diff/🦀️.rs`: after
````
            Change::Area(id, area) => window(FenestrationPatch { area_m2: Some(area), ..FenestrationPatch::of(EntityId(id)) }),
````
insert:
````
            Change::DoorPolygon(id, ring) => door(DoorPatch { vertices_m: Some(ring), ..DoorPatch::of(EntityId(id)) }),
            Change::DoorSill(id, sill) => door(DoorPatch { sill_height_m: Some(sill), ..DoorPatch::of(EntityId(id)) }),
            Change::DoorHeight(id, height) => door(DoorPatch { height_m: Some(height), ..DoorPatch::of(EntityId(id)) }),
            Change::DoorArea(id, area) => door(DoorPatch { area_m2: Some(area), ..DoorPatch::of(EntityId(id)) }),
````

`MU/🧭️selection/↔️move/↩️inverse/🦀️.rs`: replace
````
        + From<crate::zone_mutations::ChangeZoneVolume>,
````
with:
````
        + From<crate::zone_mutations::ChangeZoneVolume>
        + From<crate::door_mutations::ReplaceDoorVertices>
        + From<crate::door_mutations::ChangeDoorSillHeight>
        + From<crate::door_mutations::ChangeDoorHeight>
        + From<crate::door_mutations::ChangeDoorArea>,
````

`MU/🧭️selection/↔️move/↩️inverse/🦀️.rs`: after
````
    let window = |id: u32| model.fenestrations.iter().find(|row| row.id.0 == id);
````
insert:
````
    let door = |id: u32| model.doors.iter().find(|row| row.id.0 == id);
````

`MU/🧭️selection/↔️move/↩️inverse/🦀️.rs`: before
````
                Change::Unpair(a, b) => {
````
insert:
````
                Change::DoorPolygon(id, _) => (3, 0, crate::door_mutations::replace_door_vertices(EntityId(id), door(id)?.vertices_m.clone())),
                Change::DoorSill(id, _) => (3, 0, crate::door_mutations::change_door_sill_height(EntityId(id), door(id)?.sill_height_m)),
                Change::DoorHeight(id, _) => (3, 0, crate::door_mutations::change_door_height(EntityId(id), door(id)?.height_m)),
                Change::DoorArea(id, _) => (3, 0, crate::door_mutations::change_door_area(EntityId(id), door(id)?.area_m2)),
````
- The `🧊️reference` bounds of `move-selection` list the same `From` set: add the four door payloads there. `🧭️selection` crate: `extern crate semio_s_artifact_energy_model_mut_door as door_mutations;` and the dependency. Any consumer matching `kernel::Change` exhaustively (live preview, `GeometryRowsPreparation`) gets the four arms.

### M7. SQLite snapshot (without it doors are silently lost on export)

`SQ/🏘️envelope/🦀️.rs`: after
````
const SPACE:&[FloatColumn]=&[FloatColumn::Binary64(6)];
````
insert:
````
const DOOR:&[FloatColumn]=&[FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(9)];
````

`SQ/🏘️envelope/🦀️.rs`: before
````
 for(n,v)in m.materials.iter().enumerate(){
````
insert:
````
 for(n,v)in m.doors.iter().enumerate(){let parent=emit(p,"energy_door",n,&[i(v.id.0),Cell::Text(&v.name),i(v.surface_id.0),i(v.construction_id.0),Cell::Real(v.area_m2),Cell::Real(v.height_m),Cell::Real(v.sill_height_m)],DOOR)?;vertices(p,"energy_door_vertex",parent,&v.vertices_m)?;}
````

`SQ/🏘️envelope/🦀️.rs`: before
````
 for v in r.rows("energy_material",1,13,MATERIAL)?{
````
insert:
````
 for v in r.rows("energy_door",1,10,DOOR)?{m.doors.push(Door{id:entity(v,3)?,name:r.text(v,4)?,surface_id:entity(v,5)?,construction_id:entity(v,6)?,area_m2:v.real(7)?,height_m:v.real(8)?,sill_height_m:v.real(9)?,vertices_m:read_vertices(r,"energy_door_vertex",v.rowid)?});}
````

`SQ/📏️cells/🦀️.rs`: after
````
("energy_fenestration_vertex",12),
````
insert:
````
("energy_door",16),
("energy_door_vertex",12),
````

`SQ/📏️cells/🦀️.rs`: before
````
 collection(m,"materials","energy_material",
````
insert:
````
 for v in items(member(m,"doors",n)?)?{entity("energy_door",v,&[("id",U32),("name",Text),("surface_id",U32),("construction_id",U32),("area_m2",Float),("height_m",Float),("sill_height_m",Float)],c,n)?;vertices(member(v,"vertices_m",n)?,"energy_door_vertex",c,n)?;}
````

`SQ/🗄️.sql`: before
````
CREATE TABLE energy_material (
````
insert:
````
CREATE TABLE energy_door (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES energy_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), entity_id INTEGER NOT NULL CHECK(entity_id BETWEEN 0 AND 4294967295), name TEXT NOT NULL, surface_id INTEGER NOT NULL CHECK(surface_id BETWEEN 0 AND 4294967295), construction_id INTEGER NOT NULL CHECK(construction_id BETWEEN 0 AND 4294967295), area_m2 REAL, height_m REAL, sill_height_m REAL, area_m2_ieee754_bits INTEGER NOT NULL, area_m2_ieee754_class TEXT NOT NULL, height_m_ieee754_bits INTEGER NOT NULL, height_m_ieee754_class TEXT NOT NULL, sill_height_m_ieee754_bits INTEGER NOT NULL, sill_height_m_ieee754_class TEXT NOT NULL);
CREATE TABLE energy_door_vertex (id INTEGER PRIMARY KEY, door_id INTEGER NOT NULL REFERENCES energy_door(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x_m REAL, y_m REAL, z_m REAL, x_m_ieee754_bits INTEGER NOT NULL, x_m_ieee754_class TEXT NOT NULL, y_m_ieee754_bits INTEGER NOT NULL, y_m_ieee754_class TEXT NOT NULL, z_m_ieee754_bits INTEGER NOT NULL, z_m_ieee754_class TEXT NOT NULL);
````

`SQ/🏘️envelope/🟦️.ts`: replace
````
const ZONE=columns([5]),
````
with:
````
const DOOR=columns([7,8,9]),ZONE=columns([5]),
````

`SQ/🏘️envelope/🟦️.ts`: before
````
 for(let n=0;n<m.fenestrations.length;n++){
````
insert:
````
 for(let n=0;n<m.doors.length;n++){const v=m.doors[n]!,parent=await emit(p,"energy_door",n,[uint(v.id),v.name,uint(v.surface_id),uint(v.construction_id),v.area_m2,v.height_m,v.sill_height_m],DOOR,o);await vertices(p,"energy_door_vertex",parent,v.vertices_m,o)}
````

`SQ/🏘️envelope/🟦️.ts`: replace
````
|"fenestrations"|"materials"
````
with:
````
|"fenestrations"|"doors"|"materials"
````

`SQ/🏘️envelope/🟦️.ts`: replace
````
fenestrations:[],materials:[]
````
with:
````
fenestrations:[],doors:[],materials:[]
````

`SQ/🏘️envelope/🟦️.ts`: before
````
 for(const v of await r.rows("energy_fenestration",
````
insert:
````
 for(const v of await r.rows("energy_door",1n,10,DOOR))m.doors.push({id:v.u(3),name:v.text(4),surface_id:v.u(5),construction_id:v.u(6),area_m2:v.float(7),height_m:v.float(8),sill_height_m:v.float(9),vertices_m:await readVertices(r,"energy_door_vertex",v.rowid,o)});
````
- Copy the exact argument list of the `readVertices` call on the `energy_fenestration` line. `⚙️systems/🟦️.ts`: add `|"doors"` to the `Omit<EnergyModel,…>` list beside `"fenestrations"`. The SQLite cell corpus (`🧪️tests/🧫️fixtures`) gains the two tables with its next regeneration by hand.

`SQ/⚙️systems/🟦️.ts`: replace
````
|"fenestrations"|"materials"
````
with:
````
|"fenestrations"|"doors"|"materials"
````

### M8. Subset law `mutate-energy-model-1` (second implementation already written)
- New, unmounted: `TS/📆️schedules-and-layers/🚪️doors/{🐍️.py,🦀️.rs}`.

`TS/📆️schedules-and-layers/🐍️.py`: after
````
c2 = _load("mutate_energy_model_1_schedules_glazing", "🧊️glazing-and-materials")
````
insert:
````
c3 = _load("mutate_energy_model_1_schedules_doors", "🚪️doors")
````

`TS/📆️schedules-and-layers/🐍️.py`: after
````
    **c2.VECTOR_ROOTS,
````
insert:
````
    **c3.VECTOR_ROOTS,
````

`TS/📆️schedules-and-layers/🐍️.py`: after
````
    **c2.VOCABULARY,
````
insert:
````
    **c3.VOCABULARY,
````

`TS/📆️schedules-and-layers/🐍️.py`: after
````
    **c2.EXTRA_INVERT,
````
insert:
````
    **c3.EXTRA_INVERT,
````

`TS/🦀️.rs`: after
````
#[path = "📆️schedules-and-layers/🦀️.rs"]
mod schedules;
````
insert:
````
#[path = "📆️schedules-and-layers/🚪️doors/🦀️.rs"]
mod doors;
use self::doors::DOOR_VECTORS;
````

`TS/🦀️.rs`: replace
````
.chain(SCHEDULE_VECTORS)
````
with:
````
.chain(SCHEDULE_VECTORS).chain(DOOR_VECTORS)
````

`TS/🏷️kinds/🦀️.rs`: after
````
    "delete-gas-material",
````
insert:
````
    "create-door",
    "delete-door",
    "rename-door",
    "change-door-surface",
    "change-door-construction",
    "change-door-area",
    "change-door-height",
    "change-door-sill-height",
    "replace-door-vertices",
````

`TS/🥒️.feature`: after (all 2)
````
      | delete-gas-material-refuses | 🥂️window-layer/💨️delete-gas | ⛔️refuses |
````
insert:
````
      | create-door-applies | 🚪️door/🛎️create | ✅️adds |
      | create-door-refuses | 🚪️door/🛎️create | ⛔️refuses |
      | delete-door-applies | 🚪️door/🗝️delete | ✅️removes |
      | delete-door-refuses | 🚪️door/🗝️delete | ⛔️refuses |
      | rename-door-applies | 🚪️door/🔐️rename | ✅️renames |
      | rename-door-refuses | 🚪️door/🔐️rename | ⛔️refuses |
      | change-door-surface-applies | 🚪️door/🛗️change-surface | ✅️moves |
      | change-door-surface-refuses | 🚪️door/🛗️change-surface | ⛔️refuses |
      | change-door-construction-applies | 🚪️door/🪜️change-construction | ✅️glazes |
      | change-door-construction-refuses | 🚪️door/🪜️change-construction | ⛔️refuses |
      | change-door-area-applies | 🚪️door/🚏️change-area | ✅️grows |
      | change-door-area-refuses | 🚪️door/🚏️change-area | ⛔️refuses |
      | change-door-height-applies | 🚪️door/⛩️change-height | ✅️raises |
      | change-door-height-refuses | 🚪️door/⛩️change-height | ⛔️refuses |
      | change-door-sill-height-applies | 🚪️door/🕌️change-sill-height | ✅️raises |
      | change-door-sill-height-refuses | 🚪️door/🕌️change-sill-height | ⛔️refuses |
      | replace-door-vertices-applies | 🚪️door/🧵️replace-vertices | ✅️reshapes |
      | replace-door-vertices-refuses | 🚪️door/🧵️replace-vertices | ⛔️refuses |
````

`TS/🏠️building/🐍️.py`: after
````
    windows = [row for row in before["model"]["fenestrations"] if row["surface_id"] == entity_id]
````
insert:
````
    doors = [row for row in before["model"]["doors"] if row["surface_id"] == entity_id]
````

`TS/🏠️building/🐍️.py`: after
````
    after["model"]["fenestrations"] = [row for row in after["model"]["fenestrations"] if row["surface_id"] != entity_id]
````
insert:
````
    after["model"]["doors"] = [row for row in after["model"]["doors"] if row["surface_id"] != entity_id]
````

`TS/🏠️building/🐍️.py`: replace
````
    if not windows and not pairs:
````
with:
````
    if not windows and not doors and not pairs:
````

`TS/🏠️building/🐍️.py`: before
````
    for pair_index, pair in enumerate(before["model"]["adjacency_pairs"]):
        if entity_id in (pair["surface_a_id"], pair["surface_b_id"]):
            steps.append(("connect-surfaces"
````
insert:
````
    for door_index, door in enumerate(before["model"]["doors"]):
        if door["surface_id"] == entity_id:
            steps.append(("create-door", {"id": door["id"], "name": door["name"], "surfaceId": door["surface_id"], "constructionId": door["construction_id"], "areaM2": door["area_m2"], "heightM": door["height_m"], "sillHeightM": door["sill_height_m"], "verticesM": door["vertices_m"], "index": door_index}))
````

`TS/🪨️fabric-and-gains/🐍️.py`: replace
````
if any(row["construction_id"] == payload["id"] for row in before["model"]["surfaces"]):
        return unchanged(before), rejected("mutation.target-referenced"
````
with:
````
if any(row["construction_id"] == payload["id"] for row in before["model"]["surfaces"] + before["model"]["doors"]):
        return unchanged(before), rejected("mutation.target-referenced"
````
- `A/🔮️oracles/🔣️.json`: one mutation entry per door kind in the shape of `rename-gas-material` (`mutationId`, `sourceMutationDirectoryName` and `mutationDirectoryName` = the leaf folder, scenarios `<kind>-applies` in the `✅️…` folder of the feature rows and `<kind>-refuses` in `⛔️refuses`). The carrier/dsl vocabulary of the adapter (`TS/🐍️.py`) reads collections generically; no edit.

## Review 2 (checked against the live source; where this differs from the text above, this wins)

Anchors: `python3 -I T/🐍️doors-mount.py <root>` reports 155 edits, 0 problems, and the "Doors (data part)" text equals its output. The literal anchors spot-checked for 1b, 1c, Doors UI, io and the compact move exist. Scoped, not unique file-wide: `for shading in model.shading_surfaces() {` (3 in `SC/🦀️.rs`; take the one inside the named function). `R/🦀️.rs` `[Self; 14]` for 1b is current.

| # | Problem | Do |
| --- | --- | --- |
| R1 | Ordinal table lacked `import-weather-file` and `add-door` | rows added; next free ordinal at mount time, id appended to the TS lists as rule 2 says |
| R2 | Step 1 did not mount `L/🚰️water-volume` although the image layout and X1 include the water block | mount it in step 1 (fixed above); `water_monthly_m3` as `hvac-inputs-other.md` "Ledger (water volume)"; its test literal gets `sizing: None` |
| R3 | `own_weather` sits in the edit crate (`W`) and imports `crate::model_weather_mutations::{…}` and `crate::model_mutations::EnergyModelMutation`; that crate has no such aliases, and the leaf crate has no `EnergyModelMutation` | 1c D.1 adds to `E/🎭️modes/✏️edit/🦀️.rs` `extern crate semio_s_artifact_energy_model_mut_model_weather as model_weather_mutations;` and `extern crate semio_s_artifact_energy_model_mutations as mutations;`, to its `Cargo.toml` those two and `semio-s-plugin-energy-epw` (all `{ workspace = true }`); line 6 of `📎️own-weather/🦀️.rs` becomes `use crate::model_weather_mutations::{select_imported_weather, set_weather_column};` + `use crate::mutations::EnergyModelMutation;`; then `repo dependencies lock` |
| R4 | The three weather leaves have no numbers anywhere (no `🔣️.json` descriptor, nothing in `📓️mutation-tag-ledger.md`), so 1c C.4 cannot be followed as written | record first, proposed free values: ledger/proto 13, 14, 15 and `binaryTag` 313, 314, 315 for select-imported-weather, set-weather-column, clear-imported-weather (clear of doors 320-328, deferred HVAC 340-356, move 400, bulk 402/403); add the descriptors |
| R5 | 1c D.4 replaces row 1's `import_tree_item`, which step 10 only adds later; step 11 offers import although 1c allows no window entry before its two tests are green | D.4 and step 11's "Choose weather" come after step 10 and after the green run; if D.4 is in first, step 10 skips `controls.push(epw_binding::import_tree_item(locale)?)` |
| R6 | `ALL` of `Refusal` in Doors UI ignored step 3 | 18 (fixed above) |
| R7 | `for_document` is in `S/🧵️run-job/🦀️.rs` | fixed above |

### Path updates of the geometry-kernel move for the doors and arrange modules

`K` = `crate::selection_mutations::kernel`, `Y` = `A/🧬️schema/🧬️mutations/🧭️selection`. Valid in either order of move and Doors UI; whichever comes second applies them.

| File | Change |
| --- | --- |
| `G/🚪️doors/🦀️.rs` | `super::building::{Aperture, Boundary, Building, Face, Refusal}` → `K::building::{…}`; `super::geometry::{…}` → `K::geometry::{…}`; `super::plan::{self, MINIMUM_WINDOW_M}` stays |
| same, with 2a | `ApertureKind`, `read`, `paired` move to `Y/🚪️doors/🦀️.rs` (imports `super::building::{Aperture, Boundary, Building, Face}`, `super::geometry::Frame`, `crate::scene::EnergySceneModel`); the planners add `use K::doors::ApertureKind;`, so their test's `use super::{…, ApertureKind, …}` still resolves |
| `G/🚪️doors/🧪️tests/🔬️unit/🦀️.rs` | `crate::{building, geometry}` → `K::{building, geometry}`; `plan`, `session` stay |
| `E/🧵️gesture-reduce/🚪️doors/🦀️.rs` | with 2a: `gestures::doors::ApertureKind` → `K::doors::ApertureKind` (no `building` import of its own) |
| `G/🛠️plan/🦀️.rs` (`new_window`, `window_ratio` as Doors UI writes them) | `super::doors::ApertureKind` → `K::doors::ApertureKind` (a private `use` in `doors` is not visible to `plan`) |
| `G/🛠️plan/🗺️arrange/🦀️.rs` | lines 4-6 as in the step 2 table; its copy uses `..window.clone()`, so `kind` needs nothing; tests (`draw_zone`, `window_at`) unchanged |
| `E/🧵️arrange-reduce/🦀️.rs` | `gestures::building::{…}` → `K::building::{…}`, `gestures::plan::Targets` → `K::Targets`; `gestures::plan::arrange::{…}` and `gesture_reduce::{building, doors}` stay; tests unchanged |
| Doors UI text for `G/🏗️building/🦀️.rs` | apply to `Y/🏗️building/🦀️.rs` (`use super::doors::{self, ApertureKind};` then means the kernel's `doors`); in `G/🦀️.rs` anchor `pub mod doors;` before `pub mod plan;` (`pub mod building;` is gone after the move; fixed above) |
| `M/🪛️utilities`, `G/🖱️session` (`DRAW_DOOR_UTILITY`), `SC/🚪️doors`, `E/📌️panels/🗿️artifact/🚪️doors` | no change |

Order for 2a: Doors UI's `EnergySceneModel::doors` (scene crate and state read) must be mounted before `Y/🚪️doors`, then M6.

### Unmounted files that need something no step gives
Only R3 (own-weather) and R4 (weather descriptors) were found in the weather, doors and arrange modules. The HVAC engine modules and `🚿️shw-system` leaves stay unmounted on purpose (deferred). The other unmounted modules were not checked symbol by symbol in this pass.
