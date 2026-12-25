# Crate splits (energy), 2026-12-23

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model`, `S` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any`, `MU` = `S/🧬️schema/🧬️mutations`, `E` = `S/✏️editor`, `W` = `E/🎭️modes/✏️edit/🪟️windows`, `P` = `📦️packages/🦀️rust/Cargo.toml`.
**Status:** §1, §2 and §4 applied to the live tree (with §5 registries); not compiled, `repo dependencies lock` not run. §3 files done earlier.
Differs from the text below: §2.1.1 inside `🧵️gestures` the prefix `crate::windows::model::gestures::` became `crate::`; the two window crates add `semio-framework-async-macros` as a dev-dependency; §4.2 the weather crate copies all `mut-model` dev-dependencies, and the root-link laws take their `Operation` from `crate::link_operation` (`🔋️model/🔗️root/🧪️tests/🪢️connect`, `🔋️model/⛅️weather/🧪️tests/🔗️operation`); the edit crate weather extern waits for 1c D.1.

Apply order (as asked): §1 window-layer, §2 editor-edit (before the mounts), §3 door (**files already done**), §4 model (before 1c). §5 registries for all. Then `repo dependencies lock`. Nothing compiled.

| Crate | Files | Bytes | Lines |
| --- | --- | --- | --- |
| mut-window-layer / -gas | 21 / 21 | ~30 KB each | ~600 |
| editor-window-model-gestures | 8 | 94,686 | 1,380 |
| editor-window-model | 20 | 94,208 | 1,264 |
| editor-window-results | 12 | 80,254 | 1,125 |
| editor-edit (rest) | 9 | 72,763 | 898 |
| mut-door / -properties (measured) | 13 / 25 | 18,007 / 34,102 | 271 / 512 |
| mut-model / -weather (after 1c) | 19 / 18 | <60 KB | <1,100 |

Editor rows include today's unmounted files (not later mount lines); lines = non-blank non-comment. Test builds add inline tests: model window 30 files, gestures 11, results 16, edit 16.

## 1. `semio-s-artifact-energy-model-mut-window-layer-gas`

Folder `MU/🥂️window-layer/🎈️gas/`.
1. New `🎈️gas/🦀️.rs`: the header of `🥂️window-layer/🦀️.rs` (inner attributes, 5 `extern crate`, 2 `use`) with doc `//! 🎈️ Energy model mutation domain `window-layer-gas`: …`; **move** there the mods `create_gas_material`, `delete_gas_material`, `rename_gas_material`, `change_gas_material_thickness`, `change_gas_material_gas` and their 5 `pub use`, prefixing the four leaf `#[path]`s with `../` (keep `#[path = "."]`). Remove the five kinds from the old doc line.
2. New `🎈️gas/P`: copy of `🥂️window-layer/P`, name `…-mut-window-layer-gas`, `workspace` one `../` more, description "domain window-layer-gas".
3. `extern crate semio_s_artifact_energy_model_mut_window_layer_gas as window_layer_gas_mutations;` beside the existing window-layer extern in: `MU/🦀️.rs`, `E/🦀️.rs`, `E/🔍️inspector/🦀️.rs`, `MU/🧪️tests/🔬️window-layer/🦀️.rs`, `MU/🧪️tests/🔬️fixtures/🦀️.rs`, and `MU/🧪️tests/🔬️aggregate-laws/🦀️.rs` if it declares the window-layer one.
4. `window_layer_mutations::` → `window_layer_gas_mutations::` for: `MU/🦀️.rs` variants `ChangeGasMaterialThickness`, `ChangeGasMaterialGas`, `RenameGasMaterial`, `CreateGasMaterial`, `DeleteGasMaterial`; inspector `rename_gas_material`, `change_gas_material_thickness`, `change_gas_material_gas` (~397-404); the five gas mods of `🔬️window-layer`.
5. `🔬️fixtures/🧵️probe-corpus/🦀️.rs:80`: move `change_gas_material_gas, change_gas_material_thickness, rename_gas_material, create_gas_material, delete_gas_material` into a new `use crate::window_layer_gas_mutations::{…};`.
6. Dependency `…-mut-window-layer-gas = { workspace = true }` beside `…-mut-window-layer` in: `MU/P`, `E/P`, `E/🔍️inspector/P`, `MU/🧪️tests/🔬️fixtures/P`.

## 2. editor-edit → three more crates

New: `…-editor-window-model-gestures` (root `W/🧊️model/🧵️gestures/🦀️.rs`), `…-editor-window-model` (root `W/🧊️model/🦀️.rs`), `…-editor-window-results` (root `W/📈️results/🦀️.rs`); prefix `semio-s-artifact-energy-model`. The edit crate re-exports the two windows, so editor, panels and bridge paths do not change.

### 2.1 Source edits
1. All `.rs` under `W/🧊️model` (tests too): `crate::windows::model::` → `crate::`. All under `W/📈️results`: `crate::windows::results::` → `crate::`.
2. `🧵️gestures/🦀️.rs`, after the `//!` block:
```rust
#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_scene as scene;

/// 🪟️ The manifest's window-kind id of the 3D model window, which its gesture state is bound to.
pub const WINDOW_KIND_ID: &str = "energy.model.3d";
#[path = "../🫧️transient/🦀️.rs"]
pub mod transient;
```
3. `W/🧊️model/🦀️.rs`: add the two `allow`s, externs `dsl`, `protocol`, `store` (as above), `model`, `scene`, `semio_s_artifact_energy_model_snapshot as snapshot`, `…_editor_commands as editor_commands`, `…_editor_config as editor_config`, `…_editor_interaction as editor_interaction`, `…_editor_results as editor_results`, and under `#[cfg(test)]` `…_model_examples as examples`, `semio_s_plugin_energy_engine_geometry as geometry`. Replace the `gestures` and `transient` mods (lines 23-26) with
```rust
pub use semio_s_artifact_energy_model_editor_window_model_gestures as gestures;
pub use gestures::transient;
```
and `pub const WINDOW_KIND_ID…` (~61) with `pub use gestures::WINDOW_KIND_ID;` (keep its doc on the gestures const).
4. `W/📈️results/🦀️.rs`: same header with externs `dsl`, `protocol`, `store`, `model`, `…engine_results as results`, `session`, `snapshot`, the four `editor_*`, test `examples`. Line 256 `crate::tools::simulation::TOOL_ID` → `crate::session::ENERGY_SIMULATION_TOOL_ID`.
5. `S/🧵️simulation-session/🦀️.rs` beside line 65: `/// ⚡️ The edit mode's simulation tool id.` `pub const ENERGY_SIMULATION_TOOL_ID: &str = "energySimulation";`. `E/🎭️modes/✏️edit/🛠️tools/⚡️simulation/🦀️.rs`: `pub const TOOL_ID: &str = crate::session::ENERGY_SIMULATION_TOOL_ID;`.
6. `E/🎮️commands/🦀️.rs` beside line 68: `/// 🌦️ Imports a weather file.` `pub const IMPORT_WEATHER_FILE_ACTION_ID: &str = "import-weather-file";`. `W/⚡️simulation/📎️own-weather/🦀️.rs:19`: `pub const IMPORT_ACTION_ID: &str = crate::editor_commands::IMPORT_WEATHER_FILE_ACTION_ID;`. `W/🧊️model/🈳️empty-state/🦀️.rs:7`: `use crate::editor_commands::IMPORT_WEATHER_FILE_ACTION_ID as IMPORT_WEATHER_ACTION_ID;` (breaks the only model → simulation edge).
7. `E/🎭️modes/✏️edit/🦀️.rs`, `mod windows`: replace the `model` and `results` mods with
```rust
    pub use semio_s_artifact_energy_model_editor_window_model as model;
    pub use semio_s_artifact_energy_model_editor_window_results as results;
```
(`pub mod simulation/structure/zones` stay.)

### 2.2 Manifests
Copy the edit `P`; change name/description, `workspace` (model and results 11×`../`, gestures 12×), and path dependencies (model/results +2 `../`, gestures +3). `[lib] path = "../../🦀️.rs"`. Keep these `[dependencies]` (all names as in the edit manifest):
- **B** (all three): `semio-os-kernel semio-plugin semio-ui-locale semio-framework-value semio-framework-value-derive pack semio-framework-pack-json semio-framework-diagnostic semio-framework-dsl-record semio-framework-dsl-record-derive semio-framework-value-native-owned semio-os-store-mutation-report semio-framework-schema-state semio-os-command semio-os-store-one-item semio-framework serde`, `semio-s-plugin-energy-engine-model`.
- gestures: B + `…engine-scene`. Dev: `serde_json`, `semio-plugin` (artifact-app-testing).
- model: B + gestures crate, `editor-commands editor-config editor-interaction editor-results snapshot engine-scene semio-ui-contract`. Dev: the whole edit `[dev-dependencies]`.
- results: B + `editor-commands editor-config editor-interaction editor-results session snapshot engine-results semio-framework-tool-run semio-ui-contract semio-plugin-window-kits`. Dev: the edit dev list.
- edit: add `…-editor-window-model` and `…-editor-window-results` (`{ workspace = true }`). Prune unused rows only after the first green check.

### 2.3 Mount-plan deltas
- R3: `model_mutations`/`mutations` externs stay in the edit crate (own-weather is there).
- K3 and every row adding a dependency for something under `W/🧊️model` or `W/📈️results` goes to that window's manifest, gestures files to the gestures one.
- Tests named `ed-edit` for window code now run in `…-editor-window-{model,model-gestures,results}`.
- Window files may no longer use `crate::tools`, `crate::windows::*` or the edit root; shared ids go in commands or session.

## 3. `…-mut-door` / `…-mut-door-properties` (files applied; unmounted)

Done: `MU/🚪️door/🦀️.rs` holds `create`, `delete`, `rename` (engine-geometry dependency removed); new `MU/🚪️door/🎚️properties/{🦀️.rs,P}` holds the six others; `MU/🧪️tests/🔬️door/🦀️.rs` uses `door_properties_mutations`. `🐍️doors-leaves.py` keeps differing files, so a rerun does not undo this.

Changes to the doors mount section (`🐍️doors-mount.py` still says one crate):
- Every `mut-door` member / workspace dependency / dependency / `extern crate` gets a twin: member `…/🚪️door/🎚️properties/📦️packages/🦀️rust`, `[workspace.dependencies.semio-s-artifact-energy-model-mut-door-properties]`, `extern crate semio_s_artifact_energy_model_mut_door_properties as door_properties_mutations;` (aggregate, editor, fixtures lib; `🧭️selection` instead of `mut-door`).
- `door_mutations::` → `door_properties_mutations::` for `ChangeDoor{Surface,Construction,Area,Height,SillHeight}`, `ReplaceDoorVertices` and builders (aggregate variants, move-selection inverse lines and bounds).
- `CreateDoor`, `DeleteDoor`, `RenameDoor` (surface delete) unchanged.

## 4. `…-mut-model-weather` (with mount step 1c)

Folder `MU/🔋️model/⛅️weather/`.
1. New `⛅️weather/🦀️.rs`: header of `🔋️model/🦀️.rs` (attributes, externs, two `use`), **move** `WEATHER_LINK_ROLE`, mods `bind_weather_file`, `unbind_weather_file` and their `pub use`, leaf paths prefixed `../`; 1c C.4 mounts `select_imported_weather`, `set_weather_column`, `clear_imported_weather` **here**.
2. New `⛅️weather/P`: copy of `🔋️model/P` (workspace +1 `../`, dev path rows +1 `../`), name `…-mut-model-weather`; dev-dependencies only `serde_json`.
3. Extern `semio_s_artifact_energy_model_mut_model_weather as model_weather_mutations` in `MU/🦀️.rs`, `E/🦀️.rs`, `E/🎭️modes/✏️edit/🦀️.rs` (R3), `🔬️model`, `🔬️fixtures`, `🔬️aggregate-laws`.
4. Repoint: aggregate `BindWeatherFile`, `UnbindWeatherFile` + the three; `E/🧮️reduce-and-helpers/🦀️.rs:202,210`; `own-weather/🦀️.rs:6`; `🔬️model` mods bind/unbind; `probe-corpus:42`; `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🌦️epw/🔖️energyplus/✳️any/{🦀️.rs:48,🧪️tests/🔬️unit/🦀️.rs:11}` → `…_mut_model_weather::WEATHER_LINK_ROLE`.
5. Dependency in `MU/P`, `E/P`, edit `P`, fixtures `P`; import `P` **replaces** `mut-model` with `mut-model-weather`.

## 5. Registries
For each new crate (window-layer-gas, three editor-window-*, door-properties, model-weather):
- `A/Cargo.toml`: `members` row and `[workspace.dependencies.<name>] path = "…"` (door-properties with the doors mount).
- `A/📦️packages/🦀️rust/📜️script.ts` `ENERGY_MODEL_PACKAGES` (~line 60): add the name, keep order.
- `/📋️build-owners.json`: `{ "name", "root", "manifest", "packages": [] }` row in name order.
- `repo dependencies lock` (artifact and hub locks). `🏭️bridge` needs no change.

## Other crates near a limit
- Build, after mounts (lower bounds, `crate-limits.md`): import 89 % (3,540 of 4,000 lines: the tightest), em-native-mutations 88 % (and doors add to the aggregate), session 85 % (31 files free, 223 KB of 262 KB), engine-sim 83 %, engine-kernel 81 % (engine, not artifact), export 75 %. No split now; re-measure import and session after step 1c.
- `em-mut-shw-system` skipped (HVAC postponed). Test-only overruns: split only if a test run is refused. Many mutation families sit at 29 of 32 files: one more leaf needs a second root.

## `🧭️selection` not counted
The memory failure does not reproduce: the repo counter finishes `lib` and `lib-test` in seconds. No self-include and no generated file. Today `🧮️kernel/🦀️.rs` mounts `../📐️geometry` and `../🏗️building`, which are not there yet (still in `W/🧊️model/🧵️gestures`), so the crate cannot build until that move lands. Counted with those two read from gestures: 9 files, 55,635 B, 975 lines. Cause of the original memory failure: unknown.
When the move lands it removes geometry and building from the gestures crate: add `…-mut-selection` to gestures, model and edit manifests as `mount-plan.md` says.
