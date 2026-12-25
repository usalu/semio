
## Rows 5 and 7: sizing data and setpoint hours (energy-engine, unmounted, not compiled)

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`. Both change `ZONE_SUMMARY_BYTES`; mount together or 7 before 5.

New: `E/🧾️results/📒️ledger/📐️sizing-basis/`, `E/🧾️results/📒️ledger/🎯️setpoint-band/`, `E/📏️sizing/🪧️basis/` (module, tests, fixtures each). Oracle: `🐍️sizing-setpoint-oracle.py` (run, writes the three fixtures).

Sizing values are **estimates**: `SizingConfig::default()` is used, the design days are not simulated (surface area, volume, design temperatures). The editor must show `sizing-estimate`, and `sizing-default-conditions` when `default_conditions`.

### Public names (`results::ledger`)

`SizingBasis`, `DesignCondition`, `DesignHumidity`, `SizedLoad`, `ZoneSizing`, `SIZING_TEXTS`, `SETPOINT_TEXTS` (`(key, en, de)`), `SETPOINT_TOLERANCE_K`; `LedgerFigures::sizing_basis: Option<SizingBasis>`, `ZoneFigures::sizing: Option<ZoneSizing>`, `ZoneFigures::{below_heating_setpoint_hours, above_cooling_setpoint_hours}: u32`.

### `E/📏️sizing/🦀️.rs` (before `#[cfg(test)]`) and its `Cargo.toml`

```rust
#[path = "🪧️basis/🦀️.rs"]
mod basis;
pub use basis::*;
```
```toml
[dev-dependencies]
serde_json = { workspace = true }
```

### `E/🧾️results/📒️ledger/🦀️.rs`

- Before the `factors` mount:
```rust
#[path = "📐️sizing-basis/🦀️.rs"]
mod sizing_basis;
pub use sizing_basis::*;
#[path = "🎯️setpoint-band/🦀️.rs"]
mod setpoint_band;
pub use setpoint_band::*;
```
- Constants: add `const SIZED_AT: usize = 48;`; `ZONE_COUNTERS: usize = 9;`; `ZONE_SUMMARY_BYTES: usize = 2 * SITE_PEAK_BYTES + 9 * 8 + ZONE_COUNTERS * 4 + ZONE_SIZING_BYTES;`
- `LedgerPlan`: add `pub sizing: Option<SizingBasis>,`; `from_model`'s `Self { … }`: add `sizing: None,`.
- `extent`, end of `directory`: `+ sizing_basis_bytes(plan.sizing.as_ref())`
- `admit`, before `let book = bytes.len() + 4;`: `encode_sizing_basis(plan.sizing.as_ref(), &mut bytes);`
- `ZoneHour`: add `pub heating_setpoint_c: Option<f64>,` `pub cooling_setpoint_c: Option<f64>,`
- `record_zone`: before `let counters`, `let [below, above] = setpoint_misses(hour_values.air_temperature_c, hour_values.heating_setpoint_c, hour_values.cooling_setpoint_c);`; append `below,` `above,` after `hour_values.air_temperature_c < 10.0,` in the array.
- New method:
```rust
    /// 📐️ Records the design loads of the next zone, in directory order.
    pub fn record_sizing(&mut self, zone: usize, sizing: ZoneSizing) {
        if zone >= self.zones.len() {
            return;
        }
        let at = self.offsets.zones + (zone + 1) * ZONE_SUMMARY_BYTES - ZONE_SIZING_BYTES;
        self.bytes[at..at + ZONE_SIZING_BYTES].copy_from_slice(&sizing.to_bytes());
        self.bytes[SIZED_AT..SIZED_AT + 4].copy_from_slice(&(zone as u32 + 1).to_le_bytes());
    }
```

### `E/🧾️results/📒️ledger/👁️view/🦀️.rs`

- `ZoneFigures`: add `pub below_heating_setpoint_hours: u32,` `pub above_cooling_setpoint_hours: u32,` `pub sizing: Option<ZoneSizing>,`
- `LedgerFigures`: add `pub sizing_basis: Option<SizingBasis>,` (and to the final `Self { … }`).
- `read`, before `cursor.offset = LEDGER_HEADER_BYTES;`: `cursor.offset = SIZED_AT;` `let sized = cursor.u32()? as usize;`
- after the approximations loop: `let sizing_basis = decode_sizing_basis(source, &mut cursor.offset)?;`
- zone records: `.map(|spec| {` -> `.enumerate().map(|(index, spec)| {`; turn `Some(ZoneFigures { … })` into `let mut figures = ZoneFigures { …, below_heating_setpoint_hours: cursor.u32()?, above_cooling_setpoint_hours: cursor.u32()?, sizing: None };` (the two counters follow `hours_below_10c`), then
```rust
                let loads = ZoneSizing::from_bytes(cursor.array()?);
                figures.sizing = (index < sized).then_some(loads);
                Some(figures)
```

### Kernel and sim

- `E/🌰️kernel/⚙️config-and-state/🦀️.rs` `ZoneState`: add `pub heating_setpoint_c: Option<f64>,` `pub cooling_setpoint_c: Option<f64>,`; `new`: both `None`.
- `E/🌰️kernel/🧮️zone-balance/🦀️.rs`, at the `if let Some(zone)=…` commit (~591): before it `let loads=&self.zone_loads[work.zone_cursor];`, inside `zone.heating_setpoint_c=loads.controlled.then_some(loads.heating_setpoint_c);zone.cooling_setpoint_c=loads.controlled.then_some(loads.cooling_setpoint_c);`
- `E/🧪️sim/🦀️.rs` 31: `use crate::sizing::{sizing_basis, zone_sizing, SizingBuilder, SizingConfig};`
- `E/🧪️sim/🔍️pipeline/🦀️.rs`: `record_zone_hour` literal add `heating_setpoint_c: state.heating_setpoint_c,` `cooling_setpoint_c: state.cooling_setpoint_c,`; in `admit_ledger` before `Ledger::admit`: `plan.sizing = Some(sizing_basis(&SizingConfig::default()));`; add
```rust
    /// 📐️ Writes one zone's design loads into the ledger per call; `true` once all are written.
    pub(super) fn step_zone_sizing(&mut self) -> bool {
        let (Some(ledger), Some(tables)) = (self.ledger.as_mut(), self.final_sizing.as_ref()) else { return true };
        let Some(sizing) = zone_sizing(tables, self.ledger_cursor) else {
            self.ledger_cursor = 0;
            return true;
        };
        ledger.record_sizing(self.ledger_cursor, sizing);
        self.ledger_cursor += 1;
        false
    }
```
- `E/🧪️sim/🏃️run/🦀️.rs` `EnergyJobStage::Size`: replace the arm body as in `engine-next-edits.md` item 2.

### Other literals and tests

- `A/✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs` `LedgerPlan` literal: `sizing: None,`
- `E/🧾️results/📒️ledger/🚰️water-volume/🧪️tests/🔬️unit/🦀️.rs` `LedgerPlan` literal (unmounted water-volume module, same crate): `sizing: None,` once both are mounted
- `E/🧾️results/📒️ledger/🧪️tests/🦀️.rs`: `plan()` `sizing: None,`; `ZoneHour` literal `heating_setpoint_c: Some(20.0), cooling_setpoint_c: Some(26.0),`; expected Office 8/15, Lager Süd 19/16. Integration tests for `record_sizing` and `sizing_basis` (engine-next-edits items 2 and 3) are still to write at mount.

## Row 6: findings with selectable entities (written, unmounted, not compiled)

`E` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`. No `Cargo.toml` change.

New files:

- `E/🕹️interaction/🗂️catalogue/🚨️findings/🦀️.rs` (resolution, rows, batching), with `🧪️tests/🔬️unit/🦀️.rs` and `🧪️tests/🧫️fixtures/🔣️.json`.
- `E/🕹️interaction/🗂️catalogue/🚨️findings/🗃️cache/🦀️.rs` (findings and problems once per document revision; mounted by `findings` itself), with `🧪️tests/🔬️unit/🦀️.rs`.
- `E/🎭️modes/✏️edit/🪟️windows/📈️results/🚨️findings/🦀️.rs` (tree section of both lists), with `🧪️tests/🔬️unit/🦀️.rs`.
- `T/🐍️findings-oracle.py` (`python3` verifies the fixture, `--write` regenerates it; passes).

### Mount

1. `E/🕹️interaction/🗂️catalogue/🦀️.rs`, after `pub mod library;`:

```rust

#[path = "🚨️findings/🦀️.rs"]
pub mod findings;
```

2. Same file: delete the function `coverage_findings` with its doc line (its only caller goes in step 6).

3. `E/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs`:
   - after `pub mod config;`:

```rust

#[path = "🚨️findings/🦀️.rs"]
pub mod findings;
```

   - imports: add `use crate::snapshot::EnergyModelSnapshot;`, `use crate::editor_interaction::catalogue::findings::cache::RevisionKey;` and `TreeWindows` to the `use semio_plugin::{…}` list.
   - replace the `render` signature with:

```rust
pub fn render(run: Option<ToolRunView<'_>>, settings: &EnergyModelConfig, view: &ResultsViewState, revision: Option<[u8; 32]>, snapshot: &EnergyModelSnapshot, key: Option<&RevisionKey>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
```

   - directly before `let shown = body(section, &figures, &source, view, locale)?;`:

```rust
    if section == Section::Notes {
        return column(vec![line("banner", &banner(&run, &figures, settings, revision, locale))?, tree(controls, locale)?, findings::run_tree(&figures, snapshot, key, windows, locale)?]);
    }
```

   - in `body`, replace `Section::Notes => body.table = Some(report::notes_table(figures, locale)),` with `Section::Notes => {}` (`notes_table` stays: the HTML report uses it).

4. `E/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🔬️unit/🦀️.rs`, in `without_results_every_section_still_renders_and_prices_stay_editable`: before the `for section` loop add `let snapshot = EnergyModelSnapshot::from_model(&crate::examples::demo::model()).expect("admissible model");`, and call `render(None, &EnergyModelConfig::default(), &view, None, &snapshot, None, &TreeWindows::unhosted(), locale)`.

5. `E/🖥️editor-impl/🦀️.rs`, in the `results_window::BODY_KEY` arm: replace the last argument `view_state.locale)?,` with `doc.snapshot, crate::editor_interaction::catalogue::findings::cache::RevisionKey::of(doc).as_ref(), &semio_plugin::TreeWindows::for_body(view_state, results_window::BODY_KEY), view_state.locale)?,`.

6. Inspector:
   - `E/📌️panels/🔍️inspection/🗂️entities/🦀️.rs`: delete `findings_section` with its doc line.
   - `E/📌️panels/🔍️inspection/🦀️.rs`: replace `let builder = entities::findings_section(builder, windows, snapshot, locale)?;` with `let builder = crate::editor_edit::windows::results::findings::model_section(builder, windows, &format!("{ROOT}.findings"), snapshot, key, locale)?;`.
   - Same file, thread the key: add `use crate::editor_interaction::catalogue::findings::cache::RevisionKey;`; add the parameter `key: Option<&RevisionKey>` before `locale` to `render`, `render_rows` and `summary`, pass `key` at the calls `render_rows(&rows, snapshot, interaction, config, …)` and `summary(model, snapshot, config, …)`; replace `entities::problems_section(builder, windows, &view, locale)?` with `entities::problems_section(builder, windows, &view, key, locale)?`.
   - `E/📌️panels/🔍️inspection/🗂️entities/🦀️.rs`, `problems_section`: add the parameter `key: Option<&catalogue::findings::cache::RevisionKey>` before `locale`, and replace `let found = problems::problems(view);` with `let found = catalogue::findings::cache::problems_for(key, view);`.
   - `E/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs`: pass `None` before the locale in both `render(snapshot, &selecting(ids), …)` calls.
   - `E/🖥️editor-impl/🦀️.rs`, in the `inspection_panel::BODY_KEY` arm: pass `crate::editor_interaction::catalogue::findings::cache::RevisionKey::of(doc).as_ref()` before `view_state.locale`.

7. `E/📚️examples-and-manifest/🦀️.rs`, after `.window_kind_interactions(model_window::WINDOW_KIND_ID, …)`:

```rust
        .window_kind_interactions(results_window::WINDOW_KIND_ID, vec![semio_plugin::InteractionRef::new(ENERGY_MODEL_INTERACTION_DOMAIN)])
```

### Behaviour and checks after the mount

- One flat windowed list: each finding row (selects all its entities), then one row per entity. Keyboard: the tree's own arrows and Enter. EN and DE.
- A `targets` argument holds at most `UI_TEXT_MAX_BYTES` (512, about 14 entities), so larger findings get extra "Add objects a–b of n" rows (`merge: additive`).
- Entity texts resolve wider than the design: by name in the finding's collection, then zones, then any named family, then `#id` (only the trailing id of `Zone #12`).
- Check in the app: the results window pages its windowed section (tree-window requests for `energy.results`), and a pick in it updates the 3D selection.

## Row 3

Multi-edit, written unmounted on 2026-12-23. Not compiled and no Rust test run. `rustfmt --check` parses the two new modules; `node 🧪️multi-edit-oracle.mjs` (fast-json-patch; `jsonpatch` is not installed) agrees with all 10 fixture cases.

`E` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

New files: `E/🕹️interaction/🧺️multi-selection/🦀️.rs` (peers of one family, EN/DE heading), `E/🧮️reduce-and-helpers/🧮️multi-edit/🦀️.rs` (`reduce_selected`), `E/🧪️tests/🔬️unit/🧺️multi-edit-laws/🦀️.rs` (fixture cases, headings, one history row and one undo through the real route). No new verb, schema, Cargo dependency or keybinding: the existing inspector controls (Tab, Enter) drive it.

Mount, all seven together:

1. `E/🕹️interaction/🦀️.rs`, after `pub mod catalogue;`:

```rust
#[path = "🧺️multi-selection/🦀️.rs"]
pub mod multi_selection;
```

2. `E/🧮️reduce-and-helpers/🦀️.rs`, after `use crate::editor_interaction::catalogue;`:

```rust

#[path = "🧮️multi-edit/🦀️.rs"]
mod multi_edit;
pub(super) use multi_edit::reduce_selected;
```

3. `E/🖥️editor-impl/🦀️.rs`, last expression of `handle`: replace `        reduce(command, doc, _view_state)` with

```rust
        reduce_selected(command, doc, _view_state, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids)
```

4. `E/🎛️retained-commands/🦀️.rs`, last expression of `energy_model_reduce`: replace the `    reduce(command, &ArtifactView::with_operation(...), ...)` line with

```rust
    reduce_selected(command, &ArtifactView::with_operation(snapshot, history, operation.clone()).with_original_tool_run(_context.and_then(|context| context.original_tool_run())), _context.and_then(|context| context.view_state.as_deref()), _interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice()))
```

5. `E/📌️panels/🔍️inspection/🦀️.rs`, in `render_rows`: replace `        let title = format!("{} {}", interaction.selected_ids.len(), say(locale, "selected", "ausgewählt"));` with

```rust
        let title = crate::editor_interaction::multi_selection::heading(&view, &interaction.selected_ids, locale).unwrap_or_else(|| format!("{} {}", interaction.selected_ids.len(), say(locale, "selected", "ausgewählt")));
```

6. `E/🧪️tests/🔬️unit/🦀️.rs`, after `include!("✏️direct-editing-laws/🦀️.rs");`:

```rust

include!("🧺️multi-edit-laws/🦀️.rs");
```

Behaviour beyond the design: these also stay with the primary row because they address a list position or a list of that row: `removeLayer`, `moveLayerUp`, `moveLayerDown`, `replaceLayer*` (`addLayer` reaches all), and every `add:` / `remove:` field of `set-entity-field`. `set-cell` (zones table) is unchanged.

7. `E/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs`, `a_multi_selection_headers_the_count_and_inspects_the_first` selects two surfaces and a window, which is now a mixed selection: replace `    assert!(json.contains("3 selected"), "{json}");` with

```rust
    assert!(json.contains("Only surface items change"), "{json}");
```

Check at mount: the `interactionSelect` step of the third law is written from the framework's argument readers and has never run.

## Row 10 — schedule profile

Written unmounted, never compiled. A selected constant, daily, weekly, annual or time series schedule gets a section "Profile / Profil" (chart from the framework chart kit, `canvas-2d` surface as the content of a tree row) and a section "Profile values / Profilwerte" (the text alternative: one row per run of equal values).

New files (under `✏️editor/📌️panels/🔍️inspection/📈️schedule-profile/`): `🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🧫️fixtures/🔣️.json`. Oracle in this folder: `🐍️schedule-profile-oracle.py` (stdlib; 9 cases, 0 failures; `--write` regenerates the expectations).

### Mount

1. `✏️editor/📌️panels/🔍️inspection/🦀️.rs`
   - after the two lines `#[path = "🗂️entities/🦀️.rs"]` / `mod entities;` add:

     ```rust
     #[path = "📈️schedule-profile/🦀️.rs"]
     mod schedule_profile;
     ```
   - in `use crate::editor_interaction::{…}` add `ENERGY_GRANULARITY_SCHEDULE,`.
   - in `render_rows`, in `builder = match kind {`, directly before the arm `_ => entities::family_sections(builder, windows, &view, family, index, id, locale)?,` add:

     ```rust
             ENERGY_GRANULARITY_SCHEDULE => {
                 let builder = schedule_profile::profile_section(builder, windows, &view, &family.family, index, locale)?;
                 entities::family_sections(builder, windows, &view, family, index, id, locale)?
             }
     ```
2. `✏️editor/📌️panels/🦀️.rs`: delete the `#[cfg(test)]` line above `extern crate semio_s_plugin_energy_engine_schedule as schedule;`.
3. `✏️editor/📌️panels/📦️packages/🦀️rust/Cargo.toml`
   - move `semio-s-plugin-energy-engine-schedule = { workspace = true }` from `[dev-dependencies]` to `[dependencies]`.
   - add to `[dependencies]`:

     ```toml
     semio-plugin-window-kits = { path = "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📦️packages/🦀️rust" }
     ```
4. Test: `-p semio-s-artifact-energy-model-editor-panels`, filter `schedule_profile`.

## Row 8 — plan view

Written unmounted, never compiled. `E` = the editor root, `W` = `E/🎭️modes/✏️edit/🪟️windows/🧊️model`, `C` = `W/🎚️config`.
**Mount order: row 14 first, then row 8.** Every line below is written against the code as row 14 leaves it (`camera: Option<…>`, record and diff without `Copy`). Row 14's addendum line "With row 8 mounted: … `SetCamera { camera: Some(pose) }`" is obsolete: the view module no longer uses `SetCamera`.

| Item | Value |
| --- | --- |
| Verbs | `view-plan` (`View plan` / `Draufsicht`, `shift+p`), `view-3d` (`View 3D` / `3D-Ansicht`, `shift+o`); `ActionKind::View`, lane `WindowConfig`, no undo step |
| Plan | orthographic (`projection` = `orthographic` / cardinal `plan`, up `[0,1,0]`), rotation locked by the host, zoom fitted by the host's content frame |
| 3D | perspective, the pose left when the plan was entered; a never-moved window is framed by the host |
| Repeat | `camera_emit` is **not** changed. Each view command moves the eye `(revision % 1000 + 1) × 10 µm` back along the view ray: the host ignores a published camera whose position, target and zoom equal the last one it sent (`worldCameraPoseApproxEqual` ignores projection) |
| New | `W/🧭️view/` (module, tests), `C/🧬️schema/🧬️mutations/🧭️show-view/` and `🧭️restore-view/` (mutation, schema, law test) |
| Fixtures | `W/🧪️tests/🧫️fixtures/🧭️plan-pose/`, `🧭️view-commands/` (targets, 3D poses, 11 transitions); `C/🧪️tests/🧫️fixtures/🧭️show-view/`, `🧭️restore-view/` |
| Oracle | `python3 -I 🐍️wave-a-view-oracle.py` (stdlib) passes; also checks parallel projection keeps vertical edges upright while 45° perspective leans them. The plan part was removed from `🐍️wave-a-fixtures-oracle.py`, which still passes |
| Ran | oracles, `rustfmt --check`, `tsc` on `92-view.ts`. No Rust compiled or tested |

The BIM editor's view commands were read only as far as its scene: it publishes `world3d_camera_projection_json` with a `WorldProjectionConfig`, which this uses too. The host's `cameraSeedKey` follows the published string and `detachEpoch`; neither gets past the echo test without a pose change.

Drawing in the plan (read, not run): the pointer ray comes from the active r3f camera (`CameraRefBridge`), and `worldRayFromNdc` unprojects an orthographic camera correctly, so zone corners on the horizontal working plane land where clicked.

### Mount, per existing file

1. `W/🦀️.rs`: beside the other mounts `#[path = "🧭️view/🦀️.rs"]` `pub mod view;`. In `render_editing`, replace row 14's
   `if let Some(pose) = camera.and_then(|window| window.camera) { scene.camera_json = pose.scene_camera_json(); }` with
```rust
    if let Some(window) = camera {
        view::apply(&mut scene, window);
    }
```
2. `C/🧬️schema/🦀️.rs`: `use super::EnergyModelViewState;`. Record, after `hidden_zones`:
```rust
    #[dsl(block)]
    #[value(skip_serializing_if = "EnergyModelViewState::is_default")]
    #[cfg_attr(test, serde(skip_serializing_if = "EnergyModelViewState::is_default"))]
    pub view: EnergyModelViewState,
```
   Diff: `#[value(skip_serializing_if = "Option::is_none")] pub view: Option<EnergyModelViewState>,` plus `view` in `absorb`, `apply`, `is_empty`, `inverse`, like `hidden_zones`.
3. `C/🧬️schema/🧬️mutations/🦀️.rs`:
```rust
#[path = "🧭️restore-view/🦀️.rs"]
mod restore_view;
#[path = "🧭️show-view/🦀️.rs"]
mod show_view;
pub use restore_view::{EnergyModelViewState, RestoreView};
pub use show_view::ShowView;
```
   after `SetHiddenZones` (binary tags 2 and 3): `#[dsl(key = "show-view")] ShowView(ShowView),` `#[dsl(key = "restore-view")] RestoreView(RestoreView),`
4. `C/🦀️.rs`, `exchange` arms:
```rust
            Self::ShowView(show) => {
                let (camera, view) = show.applied(post);
                Self::RestoreView(RestoreView { camera: std::mem::replace(&mut post.camera, Some(camera)), view: std::mem::replace(&mut post.view, view) })
            }
            Self::RestoreView(RestoreView { camera, view }) => Self::RestoreView(RestoreView { camera: std::mem::replace(&mut post.camera, camera), view: std::mem::replace(&mut post.view, view) }),
```
   `admissible` arms: `Self::ShowView(ShowView { preset, .. }) => preset.is_valid(),` and `Self::RestoreView(RestoreView { camera, view }) => [*camera, view.published, view.saved].into_iter().flatten().all(|pose| pose.is_valid()),`. Row 14's 8192-byte limit suffices.
5. Schema set and catalogues, as row 14 does for `set-hidden-zones`:
   - `🧬️schema/🔣️.json`: `"view": { "type": "object", "x-semio-state": "config", "x-semio-owner": "window" }` with `plan`, `framed` (boolean), `revision` (integer), `published`, `saved` (the camera shape).
   - `.graphql`, `.proto`, `.ts`: type `EnergyModelViewState` with those five fields; record field `view`; mutations `show-view { plan, preset }` and `restore-view { camera?, view }`.
   - mutations `.json` oneOf: the two `$id`s from the new `🧬️schema/🔣️.json` files. `C/🔮️oracles/🔣️.json`: kinds `show-view`, `restore-view`, manifest and evidence entries. The mutate-config feature and runner: the two new vector folders.
6. `E/🎮️commands/🦀️.rs`:
   - `pub const VIEW_PLAN_ACTION_ID: &str = "view-plan";` `pub const VIEW_3D_ACTION_ID: &str = "view-3d";`
   - end of `ENERGY_MODEL_AUTHORED_TOOL_IDS` (after row 14's three, not the document roster): `VIEW_PLAN_ACTION_ID,` `VIEW_3D_ACTION_ID,`
   - end of the enum, same order: `#[dsl(key = "view-plan")] ViewPlan,` `#[dsl(key = "view-3d")] View3d,`
   - `action_id()`: `Self::ViewPlan => VIEW_PLAN_ACTION_ID,` `Self::View3d => VIEW_3D_ACTION_ID,`
   - `args_bridge::command_from_action`: `super::VIEW_PLAN_ACTION_ID => Command::ViewPlan,` `super::VIEW_3D_ACTION_ID => Command::View3d,`
7. `E/🎭️modes/✏️edit/🦀️.rs`, in `window_shared_command_definitions`: `commands.extend(model_window::view::command_definitions());`
8. `E/🧮️reduce-and-helpers/🦀️.rs` (`camera_emit` stays as row 14 leaves it):
```rust
/// 🧭️ A view command shows the plan or the 3d view in the addressed 3d window; `None` for every other command.
fn view_emit(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, view_state: Option<&semio_plugin::ViewModel>) -> Option<Result<Emit<EnergyModelMutation, EnergyModelConfigMutation>, Fault>> {
    let plan = match command {
        EnergyModelEditorCommand::ViewPlan => true,
        EnergyModelEditorCommand::View3d => false,
        _ => return None,
    };
    Some(model_window::view::mutations(plan, &doc.snapshot.model.read(), view_state).map(|window_config_mutations| Emit {
        window_config_mutations,
        ui_scope: UiDirtyScope::Partial { window_bodies: vec![model_window::BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: false, labels: false },
        ..Default::default()
    }))
}
```
   - first lines of `reduce` (both dispatch routes end there): `if let Some(emit) = view_emit(command, doc, view_state) { return emit; }`
   - `reduce_rows`, refusal arm: add `| EnergyModelEditorCommand::ViewPlan | EnergyModelEditorCommand::View3d`
9. `E/🎛️retained-commands/🦀️.rs::energy_publication_contracts`:
```rust
        if tool_id_matches(tool, model_window::view::VIEW_PLAN_ACTION_ID) || tool_id_matches(tool, model_window::view::VIEW_3D_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig]; }
```
10. `E/📚️examples-and-manifest/🦀️.rs`: `for (keys, action) in model_window::view::KEYBINDINGS { builder = builder.keybinding(*keys, *action); }`
11. `E/🟦️.ts`: `"view-plan", "view-3d",` at the end of `ENERGY_MODEL_AUTHORED_TOOL_IDS`; both into `ENERGY_MODEL_UNPUBLISHED_TOOL_IDS`.
12. `E/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs`, lane match: `model_window::view::VIEW_PLAN_ACTION_ID | model_window::view::VIEW_3D_ACTION_ID => &[ArtifactToolPublicationLane::WindowConfig],`
13. `E/🖥️editor-impl/🦀️.rs`, `window_engagements_with_request_context`, directly after `let (hint, problem) = session::status(…);` (row 14 follow-up 2 renames `_cfg` to `cfg` there; if it is not mounted, rename it now):
```rust
        let hint = model_window::view::plan_hint(model_window::config::current(cfg), tool, view_state.locale).unwrap_or(hint);
```

### Open risks

- Walls are edge-on in the plan: the window tool cannot draw there (its status line says so, step 13), and a gesture on a vertical working plane gets no point. Zone drawing and typed commands work.
- The host frames the plan from the footprint only (`frameWorldProjectionPose`): a building roughly six times taller than wide could be clipped at the top. Framework fix.
- Unverified until compiled: DSL record derive for the nested `EnergyModelViewState` with two optional blocks.
- A view command reaches one window: the calling or focused 3D window, else all of them.

## Row 14 — hide and isolate (energy-browser, unmounted, not compiled)

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `W` = `A/🎭️modes/✏️edit/🪟️windows/🧊️model`, `C` = `W/🎚️config`.

New: `W/👁️visibility/` (module, tests, fixture), `C/🧬️schema/🧬️mutations/👁️set-hidden-zones/`, `C/🧪️tests/🧫️fixtures/👁️set-hidden-zones/`, oracle `🐍️zone-visibility-oracle.py` (stdlib, ran: 11/11), `acceptance/scenarios/92b-visibility.ts`. Ran: oracle, `rustfmt --check`, `tsc` on the scenario. No Rust compiled or tested.

Verbs `hide-zones` `h`, `isolate-zones` `i`, `show-all-zones` `shift+h` (no framework or energy chord uses them). Window-config lane, `ActionKind::View`, no document mutation. Hidden zones persist per window instance. A selected surface or window counts as its zone. The legend line says `N zones hidden (Shift+H shows all)` / `N Zonen ausgeblendet (Umschalt+H zeigt alle)`.

### `W/🦀️.rs`
- beside the other mounts: `#[path = "👁️visibility/🦀️.rs"]` `pub mod visibility;`
- `definition()`: `actions: std::iter::once(set_camera_action()).chain(actions::window_actions()).chain(visibility::action_definitions()).collect(),`
- `render_editing`, replace from `let building = …` to the `engage` block:
```rust
    let hidden = camera.map_or(&[][..], |window| window.hidden_zones.as_slice());
    let visible = visibility::Visible::new(model, hidden);
    let building = editing.map(|_| gestures::building::Building::of(&visible));
    let shown = building.as_ref().map_or_else(|| interaction.clone(), |building| grabbable(building, interaction));
    let style = EnergySceneStyle { selected_ids: &shown.selected_ids, hovered_ids: &shown.hovered_ids, overlay };
    let mut scene = energy_model_scene(model, &style, Some((ENERGY_MODEL_INTERACTION_DOMAIN, ENERGY_GRANULARITY_SURFACE)));
    visible.restrict(&mut scene, &style);
    if let Some(pose) = camera.and_then(|window| window.camera) {
        scene.camera_json = pose.scene_camera_json();
    }
    if let (Some(editing), Some(building)) = (editing, building.as_ref()) {
        engage(&mut scene, building, editing, &visible.selection(&selected_entities(interaction)), locale);
    }
    let caption = visible.caption(caption, locale);
```
  and end with `match caption.as_deref() {`. `energy_model_scene` keeps the whole model on purpose: hiding must not re-fit the camera.

### `C/🧬️schema/🦀️.rs`
- record: drop `Copy`; fields
```rust
    #[dsl(block)]
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub camera: Option<EnergyModelCameraPose>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(test, serde(skip_serializing_if = "Vec::is_empty"))]
    pub hidden_zones: Vec<u32>,
```
  (camera becomes optional so that a first hide does not pin the default pose over the fitted camera).
- diff: drop `Copy`; `camera: Option<Option<EnergyModelCameraPose>>` with `#[value(default, skip_serializing_if = "Option::is_none", deserialize_with = "deserialize_double_option")]` and that helper, copied from jack's `🌐️graph/🎚️config/🧬️schema/🦀️.rs`; add `#[value(skip_serializing_if = "Option::is_none")] pub hidden_zones: Option<Vec<u32>>,`. `absorb`, `apply` (`clone_from`), `is_empty`, `inverse` cover both fields.

### `C/🧬️schema/🧬️mutations/🦀️.rs`
```rust
#[path = "👁️set-hidden-zones/🦀️.rs"]
mod set_hidden_zones;
pub use set_hidden_zones::SetHiddenZones;
```
drop `Copy`; second variant `#[dsl(key = "set-hidden-zones")]` `SetHiddenZones(SetHiddenZones),`.

### `…/🎥️set-camera/🦀️.rs` and its schema/law
`SetCamera.camera: Option<EnergyModelCameraPose>` (drop `Copy`); no-op test `base.camera == self.camera`; diff `camera: Some(self.camera), ..Default::default()`; inverse returns `SetCamera { camera: base.camera }` (the inverse of the first orbit is "no pose"). `🧬️schema/🔣️.json`: camera type `["object","null"]`. Law test: wrap poses in `Some`, `zoomed` from `base.camera.unwrap()`.

### `C/🦀️.rs`
- `exchange` arms: `Self::SetCamera(SetCamera { camera }) => Self::SetCamera(SetCamera { camera: std::mem::replace(&mut post.camera, camera) }),` `Self::SetHiddenZones(SetHiddenZones { hidden_zones }) => Self::SetHiddenZones(SetHiddenZones { hidden_zones: std::mem::replace(&mut post.hidden_zones, hidden_zones) }),`
- `admissible` arms: `Self::SetCamera(SetCamera { camera }) => camera.is_none_or(|pose| pose.is_valid()),` `Self::SetHiddenZones(SetHiddenZones { hidden_zones }) => hidden_zones.len() <= 512 && hidden_zones.windows(2).all(|pair| pair[0] < pair[1]),`
- `MAXIMUM_PUBLICATION_BYTES: usize = 8192;` (docstring: a pose and 512 zone ids).
- `addressed` messages: "a camera change requires …" → "this view change requires a concrete 3d model window" / "diese Ansichtsänderung braucht ein bestimmtes 3D-Modellfenster" (both faults).

### Schema set and catalogues
- `🧬️schema/🔣️.json`: remove `"required": ["camera"]`, add `"hiddenZones": { "type": "array", "items": { "type": "integer", "minimum": 0 }, "maxItems": 512, "uniqueItems": true, "x-semio-state": "config", "x-semio-owner": "window" }`.
- `.graphql`: `camera: EnergyModelCameraPose @state(class: CONFIG)` and `hiddenZones: [Int!] @state(class: CONFIG)`. `.proto`: `repeated uint32 hidden_zones = 2;`. `.ts`: `{ camera?: EnergyModelCameraPose; hiddenZones?: number[] }`; parser accepts an absent camera and checks `hiddenZones`.
- mutations `.json` oneOf: add `{"$ref": "https://json.schemas.assets.semio-tech.com/app/energy/model/model3d-window/config/mutation/set-hidden-zones/schema.json"}`; `.graphql`: `| SetEnergyModelHiddenZones`, `type SetEnergyModelHiddenZones { hiddenZones: [Int!]! }`; `.proto`: `message SetHiddenZones { repeated uint32 hidden_zones = 1; }` and `SetHiddenZones set_hidden_zones = 2;`; `.ts`: union member `{ kind: "set-hidden-zones"; hiddenZones: number[] }`, apply `mutation.kind === "set-camera" ? { ..._state, camera: mutation.camera } : { ..._state, hiddenZones: mutation.hiddenZones }`.
- `C/🔮️oracles/🔣️.json`: add `set-hidden-zones` to `kinds`, a manifest entry like `set-camera` (variant `SetHiddenZones`), the two `testEvidence` rows printed by the oracle `--evidence` (same other keys as the camera rows), and "hidden zones" in the rationale. Add the vectors to `A/../🧪️tests/🎚️mutate-energy-model-1-any-editor-edit-model-config/{🥒️.feature,🦀️.rs}` like the camera ones.
- `C/🚪️io`: no change (codecs are on the enum).

### `A/🎮️commands/🦀️.rs`
- `pub const HIDE_ZONES_ACTION_ID: &str = "hide-zones";` `ISOLATE_ZONES_ACTION_ID = "isolate-zones";` `SHOW_ALL_ZONES_ACTION_ID = "show-all-zones";`, all three in `ENERGY_MODEL_RETAINED_TOOL_IDS`.
- enum `#[dsl(key = "hide-zones")] HideZones,` `#[dsl(key = "isolate-zones")] IsolateZones,` `#[dsl(key = "show-all-zones")] ShowAllZones,`; `action_id` arms; bridge arms `super::HIDE_ZONES_ACTION_ID => Command::HideZones,` (and the two others).

### `A/📚️examples-and-manifest/🦀️.rs`
beside the gesture keybindings: `for (keys, action) in model_window::visibility::KEYBINDINGS { builder = builder.keybinding(*keys, *action); }`

### `A/🎛️retained-commands/🦀️.rs`
- contracts: `if tool_id_matches(tool, crate::editor_commands::HIDE_ZONES_ACTION_ID) || …ISOLATE… || …SHOW_ALL… { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig]; }`
- `energy_model_reduce` (rename `_interaction` to `interaction`), before `camera_emit`:
```rust
    if let Some(visibility) = visibility_emit(command, snapshot, interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice()), _context.and_then(|context| context.view_state.as_deref()), _context.and_then(|context| context.window_config.as_ref()).and_then(|config| config.get::<model_window::config::EnergyModelWindowConfigOwner>())) {
        return visibility;
    }
```

### `A/🧮️reduce-and-helpers/🦀️.rs`
```rust
/// 👁️ The visibility verbs: one window-config publication, never a document edit. `None` for every other command.
pub(super) fn visibility_emit(command: &EnergyModelEditorCommand, snapshot: &EnergyModelSnapshot, selection: &[String], view_state: Option<&semio_plugin::ViewModel>, stored: Option<&model_window::config::EnergyModelWindowConfig>) -> Option<Result<Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>, Fault>> {
    let verb = model_window::visibility::Verb::of(command.action_id())?;
    Some(model_window::visibility::publication(verb, &snapshot.model.read(), selection, view_state, stored).map(|mutation| Emit {
        ui_scope: UiDirtyScope::Partial { window_bodies: mutation.iter().map(|_| model_window::BODY_KEY.to_string()).collect(), panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false },
        window_config_mutations: mutation.into_iter().collect(),
        ..Default::default()
    }).map_err(|fault| localized(fault, view_state.map(|view| view.locale))))
}
```
and in `reduce_rows` add the three variants to the `SetCamera` window-required refusal arm (exhaustive match).

### `A/🖥️editor-impl/🦀️.rs` `handle`, before `camera_emit`
```rust
        if let Some(visibility) = visibility_emit(command, doc.snapshot, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids, _view_state, model_window::config::current(_cfg)) {
            return visibility;
        }
```

### Hidden surfaces must not be grabbed by a gesture (`A/🧵️gesture-reduce/🦀️.rs`)
`gesture_emit` and `gesture_step` get a `hidden: &[u32]` parameter; in `gesture_step` after `let model = …`:
```rust
    let selection = if matches!(command, Command::WorldPointerDown { .. } | Command::WorldPointerMove { .. } | Command::WorldPointerUp { .. }) { model_window::visibility::Visible::new(&model, hidden).selection(&selection) } else { selection };
```
Callers: `🧬️original` `gesture_step` passes `input.context.and_then(|context| context.window_config.as_ref()).and_then(|config| config.get::<model_window::config::EnergyModelWindowConfigOwner>()).map_or(&[][..], |window| window.hidden_zones.as_slice())`; `handle` passes `model_window::config::current(_cfg).map_or(&[][..], |window| window.hidden_zones.as_slice())`; `reduce_rows` passes `&[]`.

### Tests to adjust at mount
`W/🧪️tests/🔬️unit/🦀️.rs` 191/196: `camera: Some(…), hidden_zones: Vec::new()` and `stored.camera.unwrap().scene_camera_json()`. `C/🧪️tests/🔬️unit/🦀️.rs`: poses in `Some`, `..Default::default()` in the config literals, clones where `Copy` was used. Existing set-camera fixtures stay valid. Manifest/vocabulary law tests may count actions and tool ids.

### Open
- Zones added after an isolate are visible. Drawing snaps still see hidden corners; typed commands (move by values) still act on a hidden selection.
- Unverified: DSL record derive with `Option<pose>` block plus `Vec<u32>`; whether the palette lists window actions.

### Row 14 — addendum (read with the notes above)
- The three tool ids go into `ENERGY_MODEL_AUTHORED_TOOL_IDS` (`ENERGY_MODEL_RETAINED_TOOL_IDS` is derived from it), in the same order as the enum variants. Not into the document roster.
- `A/🟦️.ts`: `"hide-zones", "isolate-zones", "show-all-zones",` at the end of `ENERGY_MODEL_AUTHORED_TOOL_IDS`; the same three in `ENERGY_MODEL_UNPUBLISHED_TOOL_IDS`.
- `A/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs`, lane match: `model_window::visibility::HIDE_ZONES_ACTION_ID | model_window::visibility::ISOLATE_ZONES_ACTION_ID | model_window::visibility::SHOW_ALL_ZONES_ACTION_ID => &[ArtifactToolPublicationLane::WindowConfig],`
- `A/🧮️reduce-and-helpers/🦀️.rs` `camera_emit`: `SetCamera { camera: Some(pose) }`.
- With row 8 mounted: `W/🧭️view/🦀️.rs` line 75 becomes `SetCamera { camera: Some(pose) }`, and any read of `window.camera` there takes the `Option`.

## Row 16 — empty-model guidance

Written unmounted, never compiled. On a model without zones, with the select tool, the 3D window draws the framework's surface empty state (`emptyState` in the scene's selection JSON) with four starts. It disappears once a zone exists, and while a drawing tool is armed (the overlay would cover the viewport).

| Start (EN / DE) | Action | Args |
| --- | --- | --- |
| Draw zone / Zone zeichnen | `setActiveUtility` | `utilityId: "draw-zone"` (the host adds `windowId`) |
| Load example / Beispiel laden | `setActiveExample` | `exampleId: "demo"` |
| Import model / Modell importieren | `openArtifactFile` | none |
| Choose weather / Wetter wählen | `openArtifactFile` | `bindAction: "select-weather-file"`, `extensions: ".epw"` |

Message: `No zones yet. Draw one, load an example, import a model or choose the weather.` / `Noch keine Zonen. Zone zeichnen, Beispiel laden, Modell importieren oder Wetter wählen.` Keyboard: the starts are native buttons (Tab, Enter).

New, under `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🈳️empty-state/`: `🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs` (3 tests), `🧪️tests/🧫️fixtures/🔣️.json` (8 cases). Oracle in this folder: `node 🧪️empty-guidance-oracle.ts` (ajv against the framework's `semio.surface-empty-state` schema; 4 states valid). `acceptance/scenarios/94-guidance.ts` matches these labels.

This replaces design row 16's status line and inspector section; neither is written.

### Mount, per existing file (both in `…/🪟️windows/🧊️model/🦀️.rs`)

1. Next to the other `#[path]` modules:
```rust
#[path = "🈳️empty-state/🦀️.rs"]
pub mod empty_state;
```
2. In `engage`, as the last statement (after `scene.engagement_preview_json = …`):
```rust
    empty_state::attach(&mut scene.selection_json, building.zones.len(), editing.tool, locale);
```
No `Cargo.toml` change. Test: `-p semio-s-artifact-energy-model-editor-edit`, filter `empty_state`.

### Framework dependencies to check before the browser run (state on 12-23 about 19:55)

- `World3dHost` draws the overlay (`SurfaceEmptyStateOverlayV1`); this wiring was missing at 19:45 and back at 19:51, so it may be overwritten again.
- `naturalBindV1` (`🏛️ShellHost/📥️open-and-bind`) has no non-test caller: until the shell wires it, "Choose weather" is a plain Open file and binds nothing (same for row 1).
- `openArtifactFile` is a command from the natural file codec; the shell performs it for an un-addressed dispatch only if a window kind or the app declares it as an action (today the simulation window does).
- `setActiveExample` is in `ENERGY_MODEL_DESTRUCTIVE_ACTION_IDS`; if the shell asks for confirmation, scenario 94's last step has to accept it.
- The wgpu renderer does not draw `emptyState` in a 3D window.

## Row 1: bind an imported EPW to `weatherLink` and read its station at once

Written unmounted; nothing compiled or run. `E` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `W` = `E/🎭️modes/✏️edit/🪟️windows/⚡️simulation`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `H` = `R/🏛️ShellHost`.

New files: `W/🌦️epw-binding/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}`, `W/🫧️transient/🦀️.rs`, `S/🌦️weather/🛰️station/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}` (`S` = `…/✳️any/🧵️simulation-session`), `E/🧪️tests/🔬️unit/🌦️bind-epw-laws/🦀️.rs`, `H/📥️open-and-bind/{🟦️.ts, 🔣️.json, 🧪️tests/🟦️.test.ts}`, `R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🪢️open-and-bind/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}`. Fixtures `W/🧪️tests/🧫️fixtures/🌦️bind-epw` and `H/🧪️tests/🧫️fixtures/📥️open-and-bind` existed already.

**Mount the guest and the React shell together.** Without the shell lines the import entry only opens the file: nothing calls `naturalBindV1`.

### Session crate: `S/🦀️.rs`

Beside `pub mod weather_sources;`:
```rust
#[path = "🌦️weather/🛰️station/🦀️.rs"]
pub mod station;
pub use station::station_summary;
```

### Guest: `W/🦀️.rs`

1. After `//#endregion 🔖️Constants` add:
   ```rust
   #[path = "🫧️transient/🦀️.rs"]
   pub mod transient;
   #[path = "🌦️epw-binding/🦀️.rs"]
   pub mod epw_binding;
   ```
2. Delete `fn import_weather_action` with its docstring; in `definition()` use `actions: vec![epw_binding::import_weather_action()],`.
3. In `weather_controls` replace the `controls.push(semio_plugin::tree_item_with_action("energy-weather-import", …)?);` line with `controls.push(epw_binding::import_tree_item(locale)?);`.
4. `render` gets a parameter before `locale`: `station: &transient::EnergySimulationWindowTransient`. At its start: `let station = epw_binding::Station::of(station, weather);`
5. `preview_nodes(weather, station: Option<&epw_binding::Station>, record, document_changed, locale)`; its first arm:
   ```rust
   EnergyWeatherSource::Linked if station.and_then(epw_binding::Station::weather_summary).is_some() => station.and_then(epw_binding::Station::weather_summary).map(|summary| summary_nodes(&summary, locale)).unwrap_or_default(),
   ```
   and replace the pending text by `say(locale, "The station of this artifact has not been read yet", "Die Station dieses Artefakts ist noch nicht gelesen")`. `render` passes `station.as_ref()`.
6. `weather_controls` and `weather_section` get `station: Option<&epw_binding::Station>, read: bool` before `locale`. In `weather_controls`, after the `if staleness.outdated() { … }` block: `controls.extend(epw_binding::station_controls(weather, station, read, locale)?);`, and change that block's condition to `if staleness.outdated() && !station.is_some_and(epw_binding::Station::blocks_run)` (the disabled entry from `station_controls` then says why no run can start)
7. In `render`, before `let roots = …`: `let read = !staleness.document && record.weather.is_some_and(|used| used.source == EnergyWeatherSource::Linked);` and call `weather_section(weather, staleness, station.as_ref(), read, locale)`.
8. In `W/🧪️tests/🔬️unit/🦀️.rs` every `render(…)` call gets `&Default::default()` before the locale.

### Commands: `E/🎮️commands/🦀️.rs`

- Constants beside `SELECT_WEATHER_FILE_ACTION_ID`:
  ```rust
  pub const READ_WEATHER_STATION_ACTION_ID: &str = "read-weather-station";
  pub const STORE_WEATHER_STATION_ACTION_ID: &str = "store-weather-station";
  pub const OPEN_WEATHER_FILE_ACTION_ID: &str = "open-weather-file";
  ```
- Add all three to the END of `ENERGY_MODEL_AUTHORED_TOOL_IDS` (not to the document list).
- Variants appended LAST in `EnergyModelEditorCommand` (binary ordinals):
  ```rust
  #[dsl(key = "read-weather-station")]
  ReadWeatherStation,
  #[dsl(key = "store-weather-station")]
  StoreWeatherStation { windows: String, station: String },
  #[dsl(key = "open-weather-file")]
  OpenWeatherFile,
  ```
- `action_id()`: `Self::ReadWeatherStation => READ_WEATHER_STATION_ACTION_ID,` and `Self::StoreWeatherStation { .. } => STORE_WEATHER_STATION_ACTION_ID,`
- Also `Self::OpenWeatherFile => OPEN_WEATHER_FILE_ACTION_ID,` and `super::OPEN_WEATHER_FILE_ACTION_ID => Command::OpenWeatherFile,`
- `command_from_action`: `super::READ_WEATHER_STATION_ACTION_ID => Command::ReadWeatherStation,` and `super::STORE_WEATHER_STATION_ACTION_ID => Command::StoreWeatherStation { windows: text_or("windows", ""), station: text_or("station", "") },`

`E/🟦️.ts`: append `"read-weather-station", "store-weather-station", "open-weather-file",` to `ENERGY_MODEL_AUTHORED_TOOL_IDS` and all three to `ENERGY_MODEL_UNPUBLISHED_TOOL_IDS`.

`E/🎭️modes/✏️edit/🦀️.rs`, in `window_shared_command_definitions` before `commands`: `commands.extend(simulation::epw_binding::station_commands());`

### Reducer and editor

`E/🧮️reduce-and-helpers/🦀️.rs` (use the path under which that file already reaches the simulation window, `W` as `simulation`):
```rust
EnergyModelEditorCommand::SelectWeatherFile { value } => {
    let link = semio_s_artifact_energy_model_import::epw::weather_link(value).map_err(|error| refusal("energy.weather.link", error.en, error.de))?;
    let mut emit = simulation::epw_binding::reading_emit(&link, view_state)?;
    emit.artifact_mutations = vec![crate::model_mutations::bind_weather_file(link)];
    return Ok(emit);
}
EnergyModelEditorCommand::ReadWeatherStation => return doc.snapshot.weather_link.get().as_ref().map_or_else(|| Ok(Emit::default()), |link| simulation::epw_binding::reading_emit(link, view_state)),
EnergyModelEditorCommand::StoreWeatherStation { windows, station } => return Ok(Emit { ephemeral_writes: simulation::epw_binding::station_writes(windows, station), ..Default::default() }),
EnergyModelEditorCommand::OpenWeatherFile => return Ok(doc.snapshot.weather_link.get().as_ref().map_or_else(Emit::default, simulation::epw_binding::open_emit)),
```

`E/🎛️retained-commands/🦀️.rs::energy_publication_contracts`, after the existing `if`s:
```rust
if tool_id_matches(tool, crate::editor_commands::SELECT_WEATHER_FILE_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::EphemeralWrite]; }
if tool_id_matches(tool, crate::editor_commands::READ_WEATHER_STATION_ACTION_ID) || tool_id_matches(tool, crate::editor_commands::STORE_WEATHER_STATION_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::EphemeralWrite]; }
```
`open-weather-file` needs `[ArtifactToolPublicationLane::HostOnly]` in the same way. The same rows as `match` arms in `E/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs`, BEFORE the `ENERGY_MODEL_DOCUMENT_TOOL_IDS` arm.

`E/🖥️editor-impl/🦀️.rs`:
- `register_window_transient_owners`: `model_window::transient::register(registry)?;` then `simulation::transient::register(registry)`.
- `render_body` gets `station: &simulation::transient::EnergySimulationWindowTransient` and passes it to `simulation::render` before the locale; `render` passes `&Default::default()`, `render_with_request_context` passes `&simulation::transient::current(transient)`.

### Guest test: `E/🧪️tests/🔬️unit/🦀️.rs`

After `include!("🔍️inspector-and-verb-laws/🦀️.rs");` add `include!("🌦️bind-epw-laws/🦀️.rs");`.

### React shell (the call site)

`H/📨️program-invocation/🟦️.ts`:
- add `import { naturalBindV1, type NaturalBindV1 } from "../📥️open-and-bind/🟦️.ts";`
- signature: `export function performShellOwnedTransferV1(verb: string, transfer: Readonly<{ exportDocumentArchive: () => unknown; importDocumentArchive: () => unknown; saveNaturalFile: () => unknown; openNaturalFile: (dropped?: File, bind?: NaturalBindV1 | null) => unknown }>, args?: unknown): boolean {`
- `void transfer.openNaturalFile();` → `void transfer.openNaturalFile(undefined, naturalBindV1(args));`

`H/🖱️shell-actions/🧭️input-funnel/🟦️.ts`: `performShellOwnedTransferV1(verb, core.documentTransferRef.current);` → `performShellOwnedTransferV1(verb, core.documentTransferRef.current, action.args);`

`H/🔎️command-bar/🔸️command/🟦️.tsx`: `performShellOwnedTransferV1(commandId, documentTransferRef.current)` → `performShellOwnedTransferV1(commandId, documentTransferRef.current, args)`

`H/🧩️shell-core-state/🟦️.ts`: `openNaturalFile: (dropped?: File) => Promise<void>;` → `openNaturalFile: (dropped?: File, bind?: import("../📥️open-and-bind/🟦️.ts").NaturalBindV1 | null) => Promise<void>;`

`H/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`:
- add `import { boundPickedFileFlowV1, type NaturalBindV1 } from "../../📥️open-and-bind/🟦️.ts";`
- add `type PickedFileFlowPortV1` to the existing `📂️picked-file-opening` import
- `const openNaturalFile = (dropped?: File): Promise<void> => {` → `const openNaturalFile = (dropped?: File, bind: NaturalBindV1 | null = null): Promise<void> => {`
- before `return openPickedFileV1…` add `const invoking = resolveSyncTargetSession();`
- `(await requestFileSelectionV1(acceptedExtensions))[0]` → `(await requestFileSelectionV1(bind?.extensions.join(",") ?? acceptedExtensions))[0]`
- `return openPickedFileV1<{ readonly handle: PluginWasmHandle; readonly app: AppDefinition }, File>({` → `const flow: PickedFileFlowPortV1<{ readonly handle: PluginWasmHandle; readonly app: AppDefinition }, File> = {`
- replace the closing `    });` of that call (directly before the `};` that ends `openNaturalFile`) with:
  ```ts
      };
      return openPickedFileV1(bind === null ? flow : boundPickedFileFlowV1(flow, bind, {
        invokingAlive: () => {
          const host = core.sessionRef.current;
          return hostSession !== null && host?.pluginId === hostSession.pluginId && host.app.id === hostSession.app.id && host.instanceId === hostSession.instanceId;
        },
        keep: async (owner, instanceId, task) => {
          const { parent_document_id: documentId } = await owner.handle.readAppDocumentIdentity(instanceId);
          const kept = await keepProgramDocument(owner, instanceId, pickedName, task, hostSession, () => !core.pluginOpInFlightRef.current.has(owner.handle.pluginId), () => true);
          return kept ? documentId : null;
        },
        show: async (owner, instanceId, task) => {
          if (!hostMode) return false;
          const program = spacePrograms.find((entry) => entry.pluginId === owner.handle.pluginId && entry.appId === owner.app.id);
          return publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label ?? pickedName, breadcrumb: program?.breadcrumb }, task, () => !core.pluginOpInFlightRef.current.has(owner.handle.pluginId));
        },
        returnToInvoker: () => returnToProgram(invoking),
        dispatch: (action, args) => onActionStable({ controllerId: hostSession!.app.controllerId, action, args }),
        tell: (text, kind) => showTransientNoticeRef.current(text, kind),
        report: (message, error) => console.warn(`[os-shell] ${message}`, error),
        locale: () => uiLocaleRef.current,
      }));
  ```

Same file, so that a linked artifact can be opened and left again:
- beside `focusSpawnedProgram`:
  ```ts
  const returnToProgram = (program: ActiveSession | null): void => {
    const primary = core.sessionRef.current;
    if (program !== null && program.instanceId !== primary?.instanceId) focusSpawnedProgram({ pluginId: program.pluginId, appId: program.app.id, instanceId: program.instanceId, label: undefined, breadcrumb: undefined });
  };
  ```
- `openKeptFile = async (document: LocalDocument, signal: AbortSignal): Promise<void>` → `openKeptFile = async (document: LocalDocument, signal: AbortSignal, show = true): Promise<void>`; in the existing-session branch start with `if (!show) return;`; `if (receipt === null || !await publishOpenedProgram(…))` → `if (receipt === null || (show && !await publishOpenedProgram(…)))`, and `notifyDocumentTransfer("file-opened", …)` only when `show`.

`H/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` and the `documentTransferRef` type in `H/🧩️shell-core-state/🟦️.ts`: add `openKeptFile: (document: LocalDocument, signal: AbortSignal, show?: boolean) => Promise<void>` and `returnToProgram: (program: ActiveSession | null) => void` to both ref object literals and to the type (return both from `buildScopeState`).

`H/⚡️host-effects/🎯️replay-shell-command-effect/🟦️.ts`, import `{ linkedOpenV1, openLinkedArtifactV1 }` from `../../📥️open-and-bind/🟦️.ts`; in the `os.open-artifact` branch wrap the existing `await replayOpenArtifactV1({…})` in `const openOther = () => replayOpenArtifactV1({…});` and then:
```ts
const linked = actionId === "os.open-artifact" ? linkedOpenV1(argsRecord) : null;
if (linked === null) await openOther();
else await openLinkedArtifactV1(linked, {
  hasTabs: core.hostMode,
  isKept: (documentId) => core.localCatalogRef.current.documents.some((entry) => entry.documentId === documentId),
  openKept: (documentId, show) => core.documentTransferRef.current.openKeptFile(core.localCatalogRef.current.documents.find((entry) => entry.documentId === documentId)!, new AbortController().signal, show),
  openOther,
  returnToInvoker: () => core.documentTransferRef.current.returnToProgram(baseSession),
  dispatch: async (action) => {
    const plugin = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === baseSession.pluginId);
    if (plugin) await makeEffectDispatchOne(plugin, baseSession, applyDeferredResponse, () => true, core.resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null })(action, {});
  },
});
```
(Use the names that file already binds for `localCatalogRef`, `loadedPluginsRef` and `resolvedTargetViewState`.)

`H/📥️open-and-bind/🧪️tests/🟦️.test.ts` needs no registration (run it as a test file).

### Native wgpu shell: decision module only

`📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs`, beside the `natural_route` mount:
```rust
#[path = "🪢️open-and-bind/🦀️.rs"]
mod open_and_bind;
pub use open_and_bind::{NaturalBind, NaturalBindAnswer};
```
**Not wired:** `start_native_open` / `start_browser_open` (`🔀️actions/🎬️shell-actions/🎯️dispatch-action/{📂️,🌐️}open.rs`) ignore the two args, so the wgpu shell still opens the EPW and does not bind it. Wiring needs the bind carried through `start_native_file_open` / `start_browser_file_open` to the two commit paths (keep the document open, dispatch `NaturalBind::answer`).

### What a person sees

After import the EPW stays open (its own tab in the tabbed OS shell, back on the energy document; open but unseen in a single-program host, which has no tabs). `select-weather-file` marks every simulation window "reading" and a keyed `AsyncTask` resolves the link; the preview then shows location, coverage, temperatures and sun without a run.

| State | EN | DE |
| --- | --- | --- |
| open button | Open weather file | Wetterdatei öffnen |
| read button | Read station | Station lesen |
| reading | Reading the station… | Station wird gelesen… |
| not open | The weather file is not open. | Die Wetterdatei ist nicht geöffnet. |
| disabled run entry | Run unavailable: the weather file is not open | Lauf nicht möglich: Die Wetterdatei ist nicht geöffnet |
| native | Imported weather is not available in the desktop app yet. Choose a built-in weather source below. | Importiertes Wetter ist in der Desktop-App noch nicht verfügbar. Unten eine mitgelieferte Wetterquelle wählen. |
| native, disabled run entry | Run unavailable: imported weather is not supported here yet | Lauf nicht möglich: Importiertes Wetter wird hier noch nicht unterstützt |
| unreadable | The linked file holds no readable weather | Die verknüpfte Datei enthält kein lesbares Wetter |

The buttons are tree items (Tab, Enter). Before any read (for example after a reload) the window shows "Open weather file" and "Read station". "Open weather file" opens the artifact, comes back and reads the station.

### Known gaps (read from the code, not run)

- **A file imported on this device is still not readable in the browser, open or not.** `ReservationLinkedReads` needs `executionTargetLease`, which `🎭️actor-lifecycle` sets only on the hub plan and socket-grant path. A locally kept EPW has none, so the window will keep saying it is not open. It works for hub documents that are open. Needs: a lease (or a read actor) for local documents.
- Native: `link-resolve` answers `not_wired`, shown as the native message after the first read; before it the open and read entries are visible. If the poll effect has no executor, the window stays at "reading".
- Tabs do not survive a reload: the tab list is session view state in memory and I found no restore path. "Open weather file" covers it.
- The framework's own run button still starts and then fails with the `weatherNotOpen` reason; only the window's run entries are disabled. That reason text also says "open the file" on native.

### Also open

`weather-run-settings.md` "Import … does not bind automatically" becomes outdated on mount.

## Row 14 — follow-up: no snapping to hidden zones (supersedes "Drawing snaps still see hidden corners")

Mount with row 14. No anchor of rows 8 or 16 moves: `render_editing` and `engage` are untouched. Added to the fixture `👁️zone-visibility` (`snaps`, 5 cases), the row 14 unit tests (`drawing_snaps_only_to_visible_zones`, needs the lines below) and `🐍️zone-visibility-oracle.py` (ran: 11/11 fixtures). The snaps covered are footprint points, corner drags and zone moves.

`W/🧵️gestures/🏗️building/🦀️.rs`
- `Building`, after `pub pairs: Vec<(u32, u32)>,`: `pub concealed: Vec<u32>,`
- `Building::of`, last line: `Self { zones, faces, apertures, pairs: Vec::new(), concealed: Vec::new() }`
- in `impl Building`, before `face`:
```rust
    /// 🧲️ The faces a point or a move may snap to: none of a hidden zone.
    pub fn snappable(&self) -> impl Iterator<Item = &Face> + Clone { self.faces.iter().filter(|face| !self.concealed.contains(&face.zone)) }
```

`W/🧵️gestures/🖱️session/🦀️.rs`
- `snap_footprint`: `let rings = building.faces.iter().map(|face| &face.ring);` becomes `let rings = building.snappable().map(|face| &face.ring);`
- `snap_delta`: `let others: Vec<P3> = building.faces.iter().filter(…)` becomes `let others: Vec<P3> = building.snappable().filter(…)` (same filter and `flat_map`).

`A/🧵️gesture-reduce/🦀️.rs`, `gesture_step` (with the `hidden` parameter of row 14): `let before = building(&model, &rows);` becomes
```rust
    let mut before = building(&model, &rows);
    before.concealed = hidden.to_vec();
```
`before` keeps every face, so overlap refusals and the edit diff still see hidden zones; `edits` does not compare `concealed`.

Open: the live preview is built without hidden zones, so a footprint over a hidden zone previews as valid and is refused only on finishing ("zones overlap").

## Row 14 — follow-up 2: the live preview checks hidden zones (supersedes the previous follow-up's "Open" line)

Mount with row 14 and its snapping follow-up. New fixture list `overlaps` (5 cases), test `the_preview_of_a_footprint_sees_hidden_zones`, oracle extended (ran: 11/11 fixtures). Not compiled.

The preview now runs on the full model with `concealed` set; snapping stays limited by `snappable()`, selection by `Visible::selection`. A footprint or move that overlaps only hidden zones is refused as `energy.gesture.hidden-zone-overlaps`: `A hidden zone overlaps here.` / `Hier überlappt eine ausgeblendete Zone.` If a visible zone overlaps too, the plain message stays.

### `W/🧵️gestures/🏗️building/🦀️.rs`
- `enum Refusal`, after `ZoneOverlaps,`: `HiddenZoneOverlaps,`
- `ALL: [Self; 17]`, with `Self::HiddenZoneOverlaps` after `Self::ZoneOverlaps`
- `code`: `Self::HiddenZoneOverlaps => "energy.gesture.hidden-zone-overlaps",`
- `message`: `Self::HiddenZoneOverlaps => ("A hidden zone overlaps here.", "Hier überlappt eine ausgeblendete Zone."),`
- `refusal`, replace the `for zone in &touched { … }` loop and the final `None` with
```rust
        let overlapping: Vec<u32> = touched.iter().flat_map(|zone| self.zones.iter().filter(move |other| other.id != *zone && zones_overlap(self, *zone, other.id) && !zones_overlap(before, *zone, other.id)).map(|other| other.id)).collect();
        (!overlapping.is_empty()).then(|| if overlapping.iter().all(|id| before.concealed.contains(id)) { Refusal::HiddenZoneOverlaps } else { Refusal::ZoneOverlaps })
```

### `W/🦀️.rs` (changes the row 14 `render_editing` block above; row 8's anchor line `if let Some(pose) = …` is unchanged)
- `let building = …` becomes
```rust
    let building = editing.map(|_| gestures::building::Building { concealed: hidden.to_vec(), ..gestures::building::Building::of(model) });
```
- the `engage` block and `let caption = …` become
```rust
    let mut refused = None;
    if let (Some(editing), Some(building)) = (editing, building.as_ref()) {
        refused = engage(&mut scene, building, editing, &visible.selection(&selected_entities(interaction)), locale);
    }
    let caption = visible.caption(caption, locale);
    let caption = match refused.filter(|refusal| *refusal == gestures::building::Refusal::HiddenZoneOverlaps) {
        Some(refusal) => Some(caption.map_or_else(|| refusal.message(locale).to_string(), |caption| format!("{} · {caption}", refusal.message(locale)))),
        None => caption,
    };
```
  The caption carries the message because pointer moves re-render the window but do not republish the status line.
- `engage`: return type `-> Option<gestures::building::Refusal>`; its last statement becomes
```rust
    let preview = session::preview(editing.state, building, editing.tool, selection, locale);
    scene.engagement_preview_json = preview_json(&preview.marks);
```
  followed by the trailing expression `preview.refusal`. **Row 16 anchor:** its `empty_state::attach(…);` goes after `scene.engagement_preview_json = …` and before `preview.refusal`.

### `A/🖥️editor-impl/🦀️.rs`, `window_engagements_with_request_context`
Rename `_cfg` to `cfg`; replace `session::status(&gesture, &Building::of(&doc.snapshot.model.read()), tool, &selection, view_state.locale)` with
```rust
        let model = doc.snapshot.model.read();
        let hidden = model_window::config::current(cfg).map_or(&[][..], |window| window.hidden_zones.as_slice());
        let building = Building { concealed: hidden.to_vec(), ..Building::of(&model) };
        let (hint, problem) = session::status(&gesture, &building, tool, &model_window::visibility::Visible::new(&model, hidden).selection(&selection), view_state.locale);
```
(replacing the `let (hint, problem) = …` statement).

Row 10, addendum (row 11 readout): the profile chart now reads values on hover and by keyboard (`chart_readout_surface`; `Profile.at` names every sample; fixture probes `expected.<en|de>.at`, oracle regenerated, 0 failures). **Mount wave B row 11 "Mount 1" (kit) and "Mount 2" (host) first**, otherwise this module does not compile (`chart_kit::readout`). Scenario `93-schedule.ts` checks the keyboard readout with `context.pending`.

## Row 16 — follow-up: "Choose weather" is Open File (supersedes the weather row and the `naturalBindV1` risk above)

Coordinator decision: imported weather is stored in the energy model, through the editor's Open File (`.epw`); the link stays for hub documents only. "Choose weather / Wetter wählen" is therefore `openArtifactFile` with no args, the same action as "Import model". `WEATHER_EXTENSION` and the `select-weather-file` use are gone; module, fixtures and scenario 94 are updated, the mount lines are unchanged.

**Dependency (energy-editor, not in the live source at this writing):** `E/📄️natural-file/🦀️.rs` `OPEN_EXTENSIONS` has no `.epw` and its decoder reads no EPW. Until that is mounted, "Choose weather" opens a dialog that does not offer `.epw`. If energy-editor gives the import its own action instead, change that one `start(…)` line and the fixture.

## Row 16 — follow-up 2: "Choose weather" is `import-weather-file` (supersedes the follow-up above)

energy-editor's decision: Open File creates a new artifact and cannot attach weather to the open model, so `.epw` stays out of `OPEN_EXTENSIONS`. "Choose weather / Wetter wählen" now dispatches `import-weather-file` (no args), which opens an `.epw` file dialog and stages the file in the simulation window; the person confirms there with "Use this file". "Import model" stays `openArtifactFile`. Module, fixtures and mount-plan.md step 11 are updated; the two mount lines are unchanged.

Mount order: after "Weather carried by the model" step D, because the module imports `crate::windows::simulation::own_weather::IMPORT_ACTION_ID`.

To check at mount:
- `import-weather-file` must be dispatchable from the 3D window's overlay, which sends an un-addressed action, exactly like the step D.9 entry "Import weather file…".
- `openArtifactFile` is dispatchable only while a window kind declares it (today `import_weather_action` in the simulation window). If step D removes that declaration, "Import model" is dropped as undeclared.
