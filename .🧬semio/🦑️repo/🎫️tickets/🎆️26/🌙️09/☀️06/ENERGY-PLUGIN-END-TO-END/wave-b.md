
## Row 9 — library bundles (new files, unmounted, never compiled)

Paths relative to `✏️editor`. New: `🕹️interaction/🗂️catalogue/🎁️bundles/{🔣️.json,🧬️schema,🦀️.rs,🧪️tests}`, `🧮️reduce-and-helpers/🎁️bundle/🦀️.rs`, `📌️panels/🔍️inspection/🎁️bundles/🦀️.rs`; oracle `🐍️library-bundles-oracle.py` (passes: 3 cases, 3 refusals).

1. `🕹️interaction/🗂️catalogue/🦀️.rs`, after `pub mod library;`: `#[path = "🎁️bundles/🦀️.rs"]` / `pub mod bundles;`
2. `🦀️.rs` (editor root), after `mod reduce_and_helpers;`: `#[path = "🧮️reduce-and-helpers/🎁️bundle/🦀️.rs"]` / `mod library_bundle;` (import `library_bundle::bundle_emit` where `reduce` is imported by the two callers in 4).
3. `🎮️commands/🦀️.rs`, next to every `INSERT_LIBRARY_ITEM` occurrence:
   - `pub const APPLY_LIBRARY_BUNDLE_ACTION_ID: &str = "apply-library-bundle";` and the id in all three action lists
   - variant: `/// 🎁️ One library bundle set on the zones \`zones\` (comma-separated ids), else on the selected ones.` / `#[dsl(key = "apply-library-bundle")]` / `ApplyLibraryBundle { bundle: String, zones: String, language: String },`
   - `Self::ApplyLibraryBundle { .. } => APPLY_LIBRARY_BUNDLE_ACTION_ID,`
   - `super::APPLY_LIBRARY_BUNDLE_ACTION_ID => Command::ApplyLibraryBundle { bundle: text_or("bundle", ""), zones: text_or("zones", ""), language: text_or("language", "") },`
4. Dispatch, immediately before the final `reduce(command, …)`:
   - `🖥️editor-impl/🦀️.rs`: `if let Some(bundle) = bundle_emit(command, doc, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids) { return bundle; }`
   - `🎛️retained-commands/🦀️.rs` (`energy_model_reduce`): `if let Some(bundle) = bundle_emit(command, &ArtifactView::with_operation(snapshot, history, operation.clone()), _interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice())) { return bundle; }`
   - `reduce_rows` in `🧮️reduce-and-helpers/🦀️.rs`: if its match is exhaustive, add `EnergyModelEditorCommand::ApplyLibraryBundle { .. } => return Ok(Emit::default()),`
5. `📚️examples-and-manifest/🦀️.rs`:
   - `inspector_action(APPLY_LIBRARY_BUNDLE_ACTION_ID, "Apply library bundle", "Bibliothekspaket anwenden", vec![Arg::text("bundle", LocalizedLabel::native("Bundle", "Paket")).required(), Arg::text("zones", LocalizedLabel::native("Zone ids", "Zonen-IDs")), Arg::text("language", LocalizedLabel::native("Language of new names", "Sprache neuer Namen")).required()]),`
   - `builder = builder.action_describe("apply-library-bundle", LocalizedLabel::native("Sets the loads, schedules, setpoints, infiltration and ideal loads of a sourced bundle on the named or selected zones in one undo step.", "Setzt Lasten, Zeitpläne, Sollwerte, Infiltration und Idealanlage eines belegten Pakets in einem Rückgängig-Schritt auf die genannten oder ausgewählten Zonen."));`
6. `📌️panels/🔍️inspection/🗂️entities/🦀️.rs`: `#[path = "../🎁️bundles/🦀️.rs"]` / `pub(super) mod bundles;`
7. `📌️panels/🔍️inspection/🦀️.rs`, in the `family.family == "zones"` block before `library_section`: `builder = entities::bundles::section(builder, windows, &view, selection, locale)?;` with `selection` = the selected ids of the interaction domain (until the render passes them, `&[id.to_string()]`).
## Row 13: month selector in the 3D window (written, unmounted, not compiled)

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `M` = `A/🎭️modes/✏️edit/🪟️windows/🧊️model`.
Mount **after** the ledger change of `ledger-layout-row13.md`. Only `🐍️month-colours-oracle.py` was run (it wrote the fixture).

New: `A/📊️results/🗓️monthly/` (module, `📡️published/`, `🟦️.ts`, tests, fixture), `M/🗓️period/` (module, test).

1. `A/📊️results/🦀️.rs`, after the `indexed` mount:
   ```rust
   #[path="🗓️monthly/🦀️.rs"]
   pub mod monthly;
   ```
2. `A/📊️results/🗓️monthly/🦀️.rs`, before the test mount:
   ```rust
   #[path = "📡️published/🦀️.rs"]
   pub mod published;
   ```
3. `A/📊️results/🔎️indexed/🦀️.rs`:
   - add
     ```rust
     /// 🏷️ The name of a result field.
     pub fn field_label(field:ResultField,locale:Locale)->&'static str{match locale{Locale::En=>["Conduction loss","Conduction gain","Solar transmitted","Solar absorbed"],Locale::De=>["Wärmeleitungsverlust","Wärmeleitungsgewinn","Solare Transmission","Solare Absorption"]}[column(field)]}
     impl<S:EnergyResultSource> EnergyResultSource for &S{fn complete(&self)->bool{(**self).complete()}fn byte_len(&self)->usize{(**self).byte_len()}fn read_fixed<const N:usize>(&self,offset:usize)->Option<[u8;N]>{(**self).read_fixed(offset)}}
     ```
   - `caption`: drop `let labels=…;`, use `field_label(field,locale)` for `labels[column(field)]`.
   - in `impl IndexedEnergyResults` add `source`, `len`, `row_of` and replace the body of `color`:
     ```rust
     pub fn source(&self)->&S{&self.source}
     pub fn len(&self)->usize{self.counts[0]+self.counts[1]}
     pub fn row_of(&self,id:u32)->Option<usize>{
      let mut start=0;for count in self.counts{let mut low=0;let mut high=count;while low<high{let middle=low+(high-low)/2;let candidate=u32::from_le_bytes(self.source.read_fixed::<4>(76+(start+middle)*24)?);if candidate<id{low=middle+1;}else{high=middle;}}if low<count&&u32::from_le_bytes(self.source.read_fixed::<4>(76+(start+low)*24)?)==id{return Some(start+low);}start+=count;}None
     }
     pub fn color(&self,id:u32,field:ResultField)->Option<[f64;3]>{
      let band=self.source.read_fixed::<4>(76+self.row_of(id)?*24+20)?[column(field)]as usize;SURFACE_ENERGY_BANDS.get(band).map(|hex|hex_to_rgb01(hex))
     }
     ```
4. `M/🦀️.rs`, after the `actions` mount:
   ```rust
   #[path = "🗓️period/🦀️.rs"]
   pub mod period;
   ```
5. `A/🎮️commands/🦀️.rs`: `pub const SET_RESULT_PERIOD_ACTION_ID: &str = "set-result-period";` (next to `SET_DRAW_HEIGHT_ACTION_ID`,
   also in the id list at ~149); variant `#[dsl(key = "set-result-period")] SetResultPeriod { period: u32 },`; id arm
   `Self::SetResultPeriod { .. } => SET_RESULT_PERIOD_ACTION_ID,`; parse arm (the slider sends `value`)
   `super::SET_RESULT_PERIOD_ACTION_ID => Command::SetResultPeriod { period: u32_or("period", u32_or("value", 0)) },`
6. `M/🎬️actions/🦀️.rs`: add `SET_RESULT_PERIOD_ACTION_ID` to the `pub use`; in `window_actions()`:
   ```rust
   window_action(SET_RESULT_PERIOD_ACTION_ID, "Show results of a month", "Ergebnisse eines Monats zeigen", ActionKind::View, vec![number("period", "Month of the run (0: whole run)", "Monat des Laufs (0: gesamter Lauf)")]),
   ```
7. `M/🫧️transient/🦀️.rs`: add `pub period: u32,` to the struct, `period` to `artifact_retire_struct!`, `period: u32` to the
   `transient_root!` `fields`. Check the window transient schema beside it, if any, for the same field.
8. `M/🧵️gestures/🖱️session/🦀️.rs` `idle`: `State { tool: …, height: state.height, base: state.base, period: state.period, ..State::default() }`.
9. `A/🧵️gesture-reduce/🦀️.rs`: add `| Command::SetResultPeriod { .. }` to the match at ~27, and beside `SetDrawHeight`:
   ```rust
   Command::SetResultPeriod { period } => Some(session::Step { state: session::State { period: *period, ..transient.clone() }, commit: None }),
   ```
10. `A/🧮️reduce-and-helpers/🦀️.rs` ~297: add `| EnergyModelEditorCommand::SetResultPeriod { .. }` to the `direct @` pattern.
11. `A/🎛️retained-commands/🦀️.rs` ~106: add `|| tool_id_matches(tool, gestures::SET_RESULT_PERIOD_ACTION_ID)` (window transient
    lane; re-export the id wherever `SET_DRAW_HEIGHT_ACTION_ID` is re-exported as `gestures::…`). Same id in the law
    `A/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs` ~75.
12. `A/🖥️editor-impl/🦀️.rs` ~276, replace the `model_window::render_indexed(…)` call:
    ```rust
    let months=energy.as_ref().and_then(crate::editor_results::monthly::published::PublishedMonths::new);
    model_window::period::render_period(&doc.snapshot.model.read(),interaction,energy.as_ref(),months.as_ref(),gesture.period,crate::editor_config::result_field(cfg.snapshot),view_state.locale,model_window::config::current(cfg),Some(model_window::Editing{state:gesture,tool:model_window::gestures::session::Tool::of(view_state.active_utility_id.as_deref())}))?
    ```
13. Test registration: add `📊️results/🗓️monthly/🧪️tests/🟦️.ts` wherever `📊️results/🧪️tests/🟦️.ts` is run from.

Keyboard: the slider (arrows, Home, End) and the `set-result-period` action. No autoplay.

## Row 2 — copy, array, mirror, rotate zones, storeys (new files, unmounted, never compiled)

Base: `…/✳️any/✏️editor`, `M` = `🎭️modes/✏️edit/🪟️windows/🧊️model`. New: `M/🧵️gestures/🛠️plan/🗺️arrange/` (planner, test, fixture from `T/🐍️zone-arrange-oracle.py`), `M/🎬️actions/🗺️arrange/`, `🧵️arrange-reduce/` (+test).

Mount lines:

1. `M/🧵️gestures/🛠️plan/🦀️.rs`, after the `use` lines: `#[path = "🗺️arrange/🦀️.rs"]` / `pub mod arrange;`
2. `M/🎬️actions/🦀️.rs`: `#[path = "🗺️arrange/🦀️.rs"]` / `pub mod arrange;`
3. `🎭️modes/✏️edit/🦀️.rs`, `window_shared_command_definitions`: `commands.extend(model_window::actions::arrange::command_definitions());`
4. `🦀️.rs`, after `mod gesture_reduce;`: `#[path = "🧵️arrange-reduce/🦀️.rs"]` / `mod arrange_reduce;`
5. `🧵️gesture-reduce/🦀️.rs`: `fn building(` → `pub(super) fn building(`
6. `🖥️editor-impl/🦀️.rs` `handle`, before the `gesture_reduce::handles` block:
```rust
        if arrange_reduce::handles(command) {
            return arrange_reduce::arrange_emit(command, doc, &interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids, _view_state);
        }
```
7. `🧮️reduce-and-helpers/🦀️.rs` `reduce`, before the `direct @` arm:
```rust
        arranging @ (EnergyModelEditorCommand::CopyZones { .. } | EnergyModelEditorCommand::ArrayZones { .. } | EnergyModelEditorCommand::MirrorZones { .. } | EnergyModelEditorCommand::RotateZones { .. } | EnergyModelEditorCommand::StackStoreys { .. }) => return arrange_reduce::arrange_emit(arranging, doc, &[], view_state),
```
7b. `🎛️retained-commands/🦀️.rs` `energy_model_reduce`, before the final `reduce(…)` (row 3: `reduce_selected(…)`). The `reduce` arm of step 7 has no selection, so without these lines a command with `zone` 0 is refused on the retained route:
```rust
    if crate::arrange_reduce::handles(command) {
        return crate::arrange_reduce::arrange_emit(command, &ArtifactView::with_operation(snapshot, history, operation.clone()), _interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice()), _context.and_then(|context| context.view_state.as_deref()));
    }
```
8. `🎮️commands/🦀️.rs`:
   - consts after `MATCH_ZONES_ACTION_ID`:
```rust
pub const COPY_ZONES_ACTION_ID: &str = "copy-zones";
pub const ARRAY_ZONES_ACTION_ID: &str = "array-zones";
pub const MIRROR_ZONES_ACTION_ID: &str = "mirror-zones";
pub const ROTATE_ZONES_ACTION_ID: &str = "rotate-zones";
pub const STACK_STOREYS_ACTION_ID: &str = "stack-storeys";
```
   - in both `ENERGY_MODEL_AUTHORED_TOOL_IDS` and `ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS`, after `MATCH_ZONES_ACTION_ID,`: `COPY_ZONES_ACTION_ID, ARRAY_ZONES_ACTION_ID, MIRROR_ZONES_ACTION_ID, ROTATE_ZONES_ACTION_ID, STACK_STOREYS_ACTION_ID,` (fix "twelve verbs"-style counts if asserted)
   - enum, after `MatchZones,`:
```rust
    #[dsl(key = "copy-zones")]
    CopyZones { zone: u32, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "array-zones")]
    ArrayZones { zone: u32, count: u32, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "mirror-zones")]
    MirrorZones { zone: u32, x1: f64, y1: f64, x2: f64, y2: f64, in_place: bool },
    #[dsl(key = "rotate-zones")]
    RotateZones { zone: u32, degrees: f64, x: Option<f64>, y: Option<f64>, in_place: bool },
    #[dsl(key = "stack-storeys")]
    StackStoreys { zone: u32, count: u32, height: f64 },
```
   - action-id match:
```rust
            Self::CopyZones { .. } => COPY_ZONES_ACTION_ID,
            Self::ArrayZones { .. } => ARRAY_ZONES_ACTION_ID,
            Self::MirrorZones { .. } => MIRROR_ZONES_ACTION_ID,
            Self::RotateZones { .. } => ROTATE_ZONES_ACTION_ID,
            Self::StackStoreys { .. } => STACK_STOREYS_ACTION_ID,
```
   - action bridge:
```rust
            super::COPY_ZONES_ACTION_ID => Command::CopyZones { zone: u32_or("zone", 0), dx: f64_or("dx", 0.0), dy: f64_or("dy", 0.0), dz: f64_or("dz", 0.0) },
            super::ARRAY_ZONES_ACTION_ID => Command::ArrayZones { zone: u32_or("zone", 0), count: u32_or("count", 0), dx: f64_or("dx", 0.0), dy: f64_or("dy", 0.0), dz: f64_or("dz", 0.0) },
            super::MIRROR_ZONES_ACTION_ID => Command::MirrorZones { zone: u32_or("zone", 0), x1: f64_or("x1", f64::NAN), y1: f64_or("y1", f64::NAN), x2: f64_or("x2", f64::NAN), y2: f64_or("y2", f64::NAN), in_place: bool_or("inPlace", false) },
            super::ROTATE_ZONES_ACTION_ID => Command::RotateZones { zone: u32_or("zone", 0), degrees: f64_or("degrees", f64::NAN), x: number(args, "x"), y: number(args, "y"), in_place: bool_or("inPlace", false) },
            super::STACK_STOREYS_ACTION_ID => Command::StackStoreys { zone: u32_or("zone", 0), count: u32_or("count", 0), height: f64_or("height", 0.0) },
```
9. `🟦️.ts`, after `"match-zones",` in the tool id list (and the document-verb list): `"copy-zones", "array-zones", "mirror-zones", "rotate-zones", "stack-storeys",`

Open: not compiled or run (Rust tests included); oracle is stdlib Python only (no third-party geometry library available). Not carried: air-loop terminal membership, space lists / thermal enclosures, faults, building shading surfaces.

## Row 12 — parametric runs

State: written, unmounted, not compiled. Design: `parametric-design.md`. `A` = `…/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `A/✏️editor`, `R` = `E/🎭️modes/✏️edit/🪟️windows/📈️results`. No framework change.

New (module + `🧪️tests/🔬️unit`; fixtures from `🐍️parametric-runs-oracle.py`, `--check` passes): `A/🧵️simulation-session/{🎛️variation,🚦️run-queue}`, `E/📊️results/🆚️parametric/{,🚂️driver,🧾️journal}`, `R/🔁️parametric`, `E/🔁️parametric-reduce`, `E/🎭️modes/✏️edit/🛠️tools/🔁️parametric`, `E/🎚️config/🧬️schema/🧬️mutations/🔒️change-parametric-hold`; scenario `acceptance/scenarios/98c-parametric.ts` (typechecks). `rustfmt --check` passes.

Wiring: results window section `parametric` edits axes through `set-results-view` → `start-parametric-runs` journals the queue in that window's config, sets `parametricHold` and arms `advance-parametric-run` → each beat folds the window's parametric run into events and asks for `toolRunStart energyParametricRun`, `toolRunAbort` or `toolRunDismiss`, then re-arms → the run job records `VariantTag{queue, round, entry}` in its step log and writes the settings into its private model copy → figures are ranked and put into `comparison_table` → `apply-parametric-variant` emits ordinary leaves in one `Emit`.

Three rules:
- **Variants are never shown as the model's results.** They run on their own tool; every other window reads `energySimulation` alone and each variant run is dismissed once read, so the last normal results come back.
- **A manual run never counts.** Only a run whose recorded tag matches the current entry does. While the queue runs, a normal run is held back: its job refuses with the reason, and the simulation window names it and offers to cancel. The framework's own start button cannot be greyed by a plugin.
- **An edit stops the queue after the current run**; the section says so and offers "Continue with the changed model" (baseline again, then the entries not yet run; earlier variants stay, marked, outside the comparison) or "Discard these runs".

### Mount lines (pure parts, mount-plan step 13)

- `A/🧵️simulation-session/🦀️.rs`, after the `run_job` mount:
```rust
#[path = "🎛️variation/🦀️.rs"]
pub mod variation;
#[path = "🚦️run-queue/🦀️.rs"]
pub mod run_queue;
```
- `A/🧵️simulation-session/📦️packages/🦀️rust/Cargo.toml` `[dependencies]`: `semio-s-plugin-energy-engine-air-exchange = { workspace = true }`
- `E/📊️results/🦀️.rs`: after `pub mod report;` add
```rust
#[path="🆚️parametric/🦀️.rs"]
pub mod parametric;
```
and delete the `#[cfg(test)]` above `extern crate semio_s_plugin_energy_engine_model as model;`. `E/📊️results/📦️packages/🦀️rust/Cargo.toml`: move `semio-s-plugin-energy-engine-model` from `[dev-dependencies]` to `[dependencies]`.

### Feature mount (mount-plan last step)

### Prove first, each with a small test, before anything else of the feature is mounted

1. **The re-dispatched verb keeps its window.** `advance-parametric-run` must arrive with `view_state.window_id` = the results window while another window has focus. Read so far: `effectDispatchScope` takes the *address* window from `args.windowId`, but `makeEffectDispatchOne` passes the originating session's `viewState` unchanged. Test: extend `🧑‍🎨engine/🧪️tests/📣️command-categories-and-dispatch` (it already dispatches with `args.windowId: "background-window"`) to assert the `viewState` handed to `handleAction`.
2. **One verb may publish window config, config and a host effect.** `start`/`advance`/`cancel`/`discard` declare `[WindowConfig, Config]` and emit `DispatchAction`s. Test: an editor app test that dispatches a probe verb with that emission and asserts both stores changed and the effect is in `requested_effects`.

If 1 or 2 fails, stop: the driver needs another trigger. Then, as cheap probes:

3. A `Freeze` run keeps computing and publishes after a document edit (`…/👀️generation-watch-and-turn-driver` bumps the generation and calls `rebind`, which a plain job ignores).
4. With two run tools declared, `mod+enter` and the run panel still start `energySimulation` (`tool_run_ready_tool` answers only the active tool, or the only declared one).
5. A run reported `complete` already shows its final ledger, and a dismissed run leaves the last normal run as the window's view.

Then, paths as above:

1. `E/🎮️commands/🦀️.rs`: beside the other ids
```rust
pub const START_PARAMETRIC_RUNS_ACTION_ID: &str = "start-parametric-runs";
pub const ADVANCE_PARAMETRIC_RUN_ACTION_ID: &str = "advance-parametric-run";
pub const CANCEL_PARAMETRIC_RUNS_ACTION_ID: &str = "cancel-parametric-runs";
pub const APPLY_PARAMETRIC_VARIANT_ACTION_ID: &str = "apply-parametric-variant";
pub const DISCARD_PARAMETRIC_RUNS_ACTION_ID: &str = "discard-parametric-runs";
```
All five at the END of `ENERGY_MODEL_AUTHORED_TOOL_IDS` in this order (ordinals 68..72); `APPLY_PARAMETRIC_VARIANT_ACTION_ID` also at the END of `ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS`. At the END of the enum:
```rust
    #[dsl(key = "start-parametric-runs")]
    StartParametricRuns,
    #[dsl(key = "advance-parametric-run")]
    AdvanceParametricRun { resume: bool },
    #[dsl(key = "cancel-parametric-runs")]
    CancelParametricRuns { run: Option<u32> },
    #[dsl(key = "apply-parametric-variant")]
    ApplyParametricVariant { run: u32 },
    #[dsl(key = "discard-parametric-runs")]
    DiscardParametricRuns,
```
`action_id`:
```rust
            Self::StartParametricRuns => START_PARAMETRIC_RUNS_ACTION_ID,
            Self::AdvanceParametricRun { .. } => ADVANCE_PARAMETRIC_RUN_ACTION_ID,
            Self::CancelParametricRuns { .. } => CANCEL_PARAMETRIC_RUNS_ACTION_ID,
            Self::ApplyParametricVariant { .. } => APPLY_PARAMETRIC_VARIANT_ACTION_ID,
            Self::DiscardParametricRuns => DISCARD_PARAMETRIC_RUNS_ACTION_ID,
```
bridge, before `_ =>`:
```rust
            super::START_PARAMETRIC_RUNS_ACTION_ID => Command::StartParametricRuns,
            super::ADVANCE_PARAMETRIC_RUN_ACTION_ID => Command::AdvanceParametricRun { resume: bool_or("resume", false) },
            super::CANCEL_PARAMETRIC_RUNS_ACTION_ID => Command::CancelParametricRuns { run: number(args, "run").map(|run| run as u32) },
            super::APPLY_PARAMETRIC_VARIANT_ACTION_ID => Command::ApplyParametricVariant { run: u32_or("run", 0) },
            super::DISCARD_PARAMETRIC_RUNS_ACTION_ID => Command::DiscardParametricRuns,
```
2. `E/🟦️.ts`: the five ids at the END of `ENERGY_MODEL_AUTHORED_TOOL_IDS`; all but `apply-` also in `ENERGY_MODEL_UNPUBLISHED_TOOL_IDS`.
3. Config field `parametricHold` (string, default empty), in the same places as row 15 A1-A4 (`E/🎚️config`): record field `pub parametric_hold: String,`, `Default` empty, `is_valid`: `&& self.parametric_hold.len() <= 128`; diff `pub parametric_hold: Option<String>` with `absorb`, `apply`, `is_empty`, `inverse` as `result_field`; schema json/ts/graphql/proto (`"parametricHold": {"type":"string","default":"","x-semio-state":"config"}`, required); mutations: `#[path = "🔒️change-parametric-hold/🦀️.rs"] mod change_parametric_hold; pub use change_parametric_hold::ChangeParametricHold;`, variant `ChangeParametricHold(ChangeParametricHold),` LAST, `exchange`: `Self::ChangeParametricHold(ChangeParametricHold { window }) => Self::ChangeParametricHold(ChangeParametricHold { window: std::mem::replace(&mut post.parametric_hold, window) }),`, `admissible`: `Self::ChangeParametricHold(change) => change.window.len() <= 128,`, `payload_bytes`: `Self::ChangeParametricHold(change) => change.window.len(),`; `🔣️.json` branch `changeParametricHold`; `🌱️initialization` segment `=>15` / `"parametric-hold"`; codecs, fixtures, oracle and full config literals as for row 15.
4. Tool: `E/🎭️modes/✏️edit/🦀️.rs`, in `mod tools`: `#[path = "🔁️parametric/🦀️.rs"] pub mod parametric;` (beside the simulation one, same path prefix), and `tools: vec![tools::simulation::TOOL_ID.into(), tools::parametric::TOOL_ID.into()]`; `E/📚️examples-and-manifest/🦀️.rs` after `.tool(tools::simulation::definition())`: `.tool(tools::parametric::definition())`.
5. `A/🧵️simulation-session/🦀️.rs`, `EnergySimulationRunReason`: variants `Variant,` and `ParametricHold,` LAST; `ALL` `[Self; 45]` ending `…, Self::WeatherNotOpen, Self::Variant, Self::ParametricHold]`; `id`: `"variant"`, `"parametricHold"`; `verdict`: `Variant` with the `Success` arm, `ParametricHold` with the `Danger` arm; `template`:
```rust
            Self::Variant => LocalizedLabel::native("Parametric run: queue {0}, continuation {1}, entry {2}", "Parameterlauf: Folge {0}, Fortsetzung {1}, Eintrag {2}"),
            Self::ParametricHold => LocalizedLabel::native("Parametric runs are in progress: wait for them or cancel them in the results window", "Parameterläufe sind unterwegs: warten oder im Ergebnisfenster abbrechen"),
```
`…/🧾️record/🦀️.rs`, `EnergyRunRecord`: `pub variant: Option<crate::run_queue::VariantTag>,` and `pub held_back: bool,`; in `run_record`, more branches:
```rust
        } else if reason == EnergySimulationRunReason::Variant {
            if let (Some(queue), Some(round), Some(entry)) = (number(args.first()), number(args.get(1)), number(args.get(2))) {
                record.variant = Some(crate::run_queue::VariantTag { queue: queue as u64, round: round as u32, entry: entry as u32 });
            }
        } else if reason == EnergySimulationRunReason::ParametricHold {
            record.held_back = true;
```
The `EnergyRunRecord { .. }` literal in the session unit test gets `..Default::default()`.
6. `A/🧵️simulation-session/🧵️run-job/🦀️.rs`: fields `variation: Vec<crate::variation::Setting>,`, `variant: Option<crate::run_queue::VariantTag>,`, `held_back: bool,` (empty, `None`, `false` in the constructor); after `with_linked_weather`:
```rust
    /// 🎛️ The tag and settings of a parametric run; the settings go into the job's private copy of the model.
    pub fn with_variant(mut self, variant: Option<(crate::run_queue::VariantTag, Vec<crate::variation::Setting>)>) -> Self {
        if let Some((tag, variation)) = variant {
            (self.variant, self.variation) = (Some(tag), variation);
        }
        self
    }

    /// 🔒️ A normal run started while parametric runs are in progress refuses with that reason.
    pub fn held_back(mut self, held_back: bool) -> Self {
        self.held_back = held_back;
        self
    }
```
`write_record`, after `write_run_record(..)`:
```rust
        if let Some(tag) = self.variant {
            let _ = writer.step(ToolRunStepKind::Info, EnergySimulationRunStage::Prepare.index(), EnergySimulationRunReason::Variant.code(), None, &[ToolRunStepArg::Unsigned(tag.queue), ToolRunStepArg::Unsigned(u64::from(tag.round)), ToolRunStepArg::Unsigned(u64::from(tag.entry))]);
        }
```
first arm of `let grant = match self.phase {`: `_ if self.held_back => self.refuse(EnergySimulationRunReason::ParametricHold, &[]),`. In `admit`, `admission_stage==0`: `self.admission_model=Some(X);` → `let mut model=X;crate::variation::apply(&mut model,&self.variation);self.admission_model=Some(model);` (`X` = the unchanged `self.capture.take()…finish()`).
7. `E/🦀️.rs`, beside `mod gesture_reduce;`: `#[path = "🔁️parametric-reduce/🦀️.rs"]` / `mod parametric_reduce;`. `E/📦️packages/🦀️rust/Cargo.toml`: move `semio-framework-tool-run = { workspace = true }` into `[dependencies]`. Lock.
8. `E/🖥️editor-impl/🦀️.rs`, `handle`, before its last expression:
```rust
        if let Some(parametric) = parametric_reduce::parametric_emit(command, doc, _view_state, _cfg.window::<results_window::config::EnergyResultsWindowConfigOwner>(), &_cfg.snapshot.parametric_hold) {
            return parametric;
        }
```
`E/🎛️retained-commands/🦀️.rs`, `energy_model_reduce`, after the `results_emit` block:
```rust
    if let Some(parametric) = parametric_reduce::parametric_emit(command, &ArtifactView::with_operation(snapshot, history, operation.clone()).with_original_tool_run(_context.and_then(|context| context.original_tool_run())), _context.and_then(|context| context.view_state.as_deref()), _context.and_then(|context| context.window_config.as_ref()).and_then(|config| config.get::<results_window::config::EnergyResultsWindowConfigOwner>()), &_config.parametric_hold) {
        return parametric;
    }
```
same file, `energy_publication_contracts`, before `index += 1;` (apply keeps the default Artifact lane):
```rust
        if tool_id_matches(tool, results_window::parametric::START_ACTION_ID) || tool_id_matches(tool, results_window::parametric::ADVANCE_ACTION_ID) || tool_id_matches(tool, results_window::parametric::CANCEL_ACTION_ID) || tool_id_matches(tool, results_window::parametric::DISCARD_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::Config]; }
```
Law test `…/🧰️definition-and-vocabulary-laws/🦀️.rs`: an arm before `_` for the four ids with those two lanes. `E/🧮️reduce-and-helpers/🦀️.rs`, `reduce_rows`, beside the `SetResultsView` refusal arm:
```rust
        EnergyModelEditorCommand::StartParametricRuns | EnergyModelEditorCommand::AdvanceParametricRun { .. } | EnergyModelEditorCommand::CancelParametricRuns { .. } | EnergyModelEditorCommand::ApplyParametricVariant { .. } | EnergyModelEditorCommand::DiscardParametricRuns => {
            return Err(refusal("energy.results.window-required", "this action requires a results window", "diese Aktion braucht ein Ergebnisfenster"));
        }
```
9. `E/🖥️editor-impl/🦀️.rs`, `build_tool_run_job`: replace the guard by
```rust
        let parametric = request.tool_id == tools::parametric::TOOL_ID;
        if (request.tool_id != tools::simulation::TOOL_ID && !parametric) || request.purpose != ToolRunJobPurpose::Run {
            return Ok(None);
        }
        let variant = if parametric {
            let queue = request.window_config.as_ref().and_then(|config| config.get::<results_window::config::EnergyResultsWindowConfigOwner>()).map(|config| crate::editor_results::parametric::journal::read(&config.view.parametric_journal));
            let Some(variant) = queue.filter(|queue| queue.base_revision() == request.identity.base_revision).and_then(|queue| queue.ticket().map(|(tag, settings)| (tag, settings.to_vec()))) else { return Ok(None) };
            Some(variant)
        } else {
            None
        };
        let held_back = !parametric && !request.config.parametric_hold.is_empty();
```
and `Ok(Some(Box::new(job)))` → `Ok(Some(Box::new(job.with_variant(variant).held_back(held_back))))`. `render_body`, replace the `results_window::BODY_KEY` arm:
```rust
        results_window::BODY_KEY => {
            let view = results_window::stored(cfg.window::<results_window::config::EnergyResultsWindowConfigOwner>());
            let revision = doc.render_operation().map(|operation| operation.canonical_base_revision);
            if view.section == results_window::Section::Parametric.id() {
                let catalog = parametric_reduce::catalog(doc.snapshot).map_err(|_| semio_plugin::PluginAssemblyError::new("energy.results", "the model rows cannot be read"))?;
                results_window::parametric::render(&view, &catalog, revision, view_state.locale)?
            } else {
                results_window::render(doc.original_tool_run(), cfg.snapshot, &view, revision, view_state.locale)?
            }
        }
```
(row 6 adds arguments to `render`: keep them in the `else` branch).
10. Results window `R/🦀️.rs`: after `pub mod config;` add `#[path = "🔁️parametric/🦀️.rs"]` / `pub mod parametric;`; `Section` variant `Parametric` after `Comparison`, in `ALL` after `Self::Comparison` (length +1), `id` `"parametric"`, `label` `say(locale, "Parametric runs", "Parameterläufe")`; `body`: `Section::Prices | Section::Factors | Section::Parametric => {}`; `definition`: `actions: actions().into_iter().chain(parametric::actions()).collect(),`; first statement of `with_choice`: `if field.starts_with("parametric.") { return parametric::with_choice(view, field, value); }`.
11. Simulation window `E/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🦀️.rs`: `actions: std::iter::once(import_weather_action()).chain(crate::windows::results::parametric::actions().into_iter().filter(|action| action.id == crate::windows::results::parametric::CANCEL_ACTION_ID)).collect(),`; in `render`, make `roots` a `let mut roots: Vec<_>` and add
```rust
    if !settings.parametric_hold.is_empty() {
        roots.insert(0, leaf("energy-parametric-hold", crate::windows::results::parametric::hold_reason(locale).to_string()));
    }
```
and before `announce_run`:
```rust
    if !settings.parametric_hold.is_empty() {
        let release = crate::editor_commands::energy_model_action(crate::windows::results::parametric::CANCEL_ACTION_ID, None).and_then(|action| semio_plugin::tree_item_with_action("energy-parametric-release", crate::editor_commands::ui_label(say(locale, "Cancel parametric runs", "Parameterläufe abbrechen"))?, None, action));
        if let Ok(item) = release {
            let _ = tree.children.try_push(item);
        }
    }
```
12. `R/🎚️config/🧬️schema/🦀️.rs`: `ResultsViewState` after `kept_count`: `pub parametric_axes: String,`, `pub parametric_journal: String,`, `pub parametric_sort: String,`, `pub parametric_run: u32,`; `Default`: empty strings and `0`; `is_valid`: `&& self.parametric_axes.len() <= 512 && self.parametric_journal.len() <= 8_192`. `R/🎚️config/🦀️.rs`: `MAXIMUM_PUBLICATION_BYTES: usize = 2 * (KEPT_BYTES + 8_704);`. `R/🎚️config/🧬️schema/🔣️.json` and `…/🧬️mutations/🎚️set-view/🧬️schema/🔣️.json`: append `"parametricAxes","parametricJournal","parametricSort","parametricRun"` to `view.required` and to `view.properties`:
```json
"parametricAxes": {"type": "string", "x-semio-ui": {"widget": "text", "role": "value", "label": {"en": "Varied inputs", "de": "Variierte Größen"}, "group": "view", "order": 150}},
"parametricJournal": {"type": "string", "x-semio-ui": {"widget": "text", "role": "value", "label": {"en": "Parametric run journal", "de": "Protokoll der Parameterläufe"}, "group": "view", "order": 155}},
"parametricSort": {"type": "string", "x-semio-ui": {"widget": "text", "role": "value", "label": {"en": "Sorted by", "de": "Sortiert nach"}, "group": "view", "order": 160}},
"parametricRun": {"type": "integer", "minimum": 0, "x-semio-ui": {"widget": "stepper", "role": "value", "label": {"en": "Chosen run", "de": "Gewählter Lauf"}, "group": "view", "order": 165}}
```
The results test `actions().len() == 4` stays (the parametric verbs are chained in `definition`).

Tests: `session`, `ed-config`, `ed-results`, `ed-edit`, `editor`, scenario 98c. Step 14c later: `parametric::{ranked_table,best_table}` take `Measure` like `comparison_table`.

## Row 11 — chart hover

Unmounted, nothing compiled or run in a browser. Domain neutral: the guest words every drawn point into `role: "meta"` layer records (schema-first), the host finds the nearest one itself; `hover: false` on the header stops idle `canvasPointerMove` actions, so no body rebuild.

New files (kit = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📈️chart`, host = `…/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`):
- kit `🎯️readout/{🦀️.rs, 🧬️schema/🔣️.json, 🧪️tests/🦀️.rs, 🧪️tests/🧫️fixtures/🔣️.json}`
- host `📈️chart-readout/{🟦️.tsx, 🧮️nearest/🟦️.ts}`, `🧪️tests/📈️chart-readout/🟦️.tsx`
- ticket `🐍️chart-readout-oracle.py` (second implementation; `--write` regenerates), `🧪️chart-readout-third-party.mjs` (d3-scale, d3-array, pure host module), `acceptance/scenarios/98-chart-hover.ts`

Ran: oracle pass, third-party script pass, tsc over the new TS and the scenario (no error in these files; the repo program they pull in has unrelated ones), rustfmt applied to the new Rust. Not run: cargo, vitest, browser.

### Mount 1: kit `📈️chart/🦀️.rs`
Location confirmed: `readout` mounts inside `semio-plugin-window-kits`, no package split (`mount-plan.md`, Step 0: 168757 of 262144 bytes with tests).
After the `use std::fmt::Write;` line:
```rust
#[path = "🎯️readout/🦀️.rs"]
pub mod readout;
```
In `chart_layers_json`, replace the statements from `let legend = …` through the end of `let x_of = … };` (keep `let series = …`) with:
```rust
    let plot = readout::chart_plot(view);
    let readout::ChartPlot { left, right, bottom, low, high, samples, .. } = plot;
    let (band, y_of, x_of) = (plot.band(), |value: f64| plot.y_of(value), |position: f64| plot.x_of(position));
```
Replace the whole body of `chart_surface` with:
```rust
    readout::framed_chart(id, view, chart_layers_json(view), name, description, revision)
```
and delete the then unused imports: `use semio_plugin_window_transient::scene_surface;`, `use semio_ui_scene::{Canvas2dFraming, Canvas2dScene};`, `ui_assembly_error` from the interaction `use`, `SurfaceKind` from the contract `use`.

### Mount 2: host `📐️Canvas2dHost/🟦️.tsx`
Import next to the outline import:
```tsx
import { CanvasChartReadoutV1 } from "./📈️chart-readout/🟦️.tsx";
```
Line after `<CanvasOutlineV1 … />`:
```tsx
      <CanvasChartReadoutV1 layersJson={scene.layersJson} camera={cameraRef} surface={containerRef} viewportWidth={viewportSize.width} viewportHeight={viewportSize.height} />
```

### Mount 3: energy `✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs` (energy-editor)
Replace `use semio_plugin_window_kits::chart_kit::{chart_surface, ChartView};` with:
```rust
use semio_plugin_window_kits::chart_kit::readout::{chart_readout_surface, chart_unit, ChartReadout};
use semio_plugin_window_kits::chart_kit::ChartView;
```
Replace `fn chart`:
```rust
fn chart(id: &str, view: &ChartView, name: &str, table: &Table, at: &dyn Fn(usize) -> String, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let description = chart_description(name, view.series.len(), &view.x_title, table.rows.len(), &table.title, locale);
    chart_readout_surface(&format!("{ROOT}.{id}"), view, name, ui::UiText::clipped(&description).as_str(), view.series.len() as u32, &ChartReadout { unit: chart_unit(&view.y_title), at, locale })
}
```
The three calls in `body`:
```rust
            let drawn = report::monthly_chart(figures, locale);
            body.chart = Some(chart("monthly-chart", &drawn, &table.title, &table, &|index| drawn.x_ticks.get(index).map_or_else(String::new, |(_, label)| label.clone()), locale)?);
```
```rust
                body.chart = Some(chart("duration-chart", &report::duration_chart(&values, &label, locale), &label, &table, &|index| format!("{index} h"), locale)?);
```
```rust
                let hours: Vec<u32> = samples.iter().filter(|(first, count, _)| *first < end && first + count > start).map(|(first, _, _)| *first).collect();
                body.chart = Some(chart("hourly-chart", &report::series_chart(figures, &samples, &label, span, start, end, locale), &label, &table, &|index| hours.get(index).map_or_else(String::new, |hour| report::time_label(figures, *hour, locale)), locale)?);
```
The schedule profile (`📌️panels/🔍️inspection/📈️schedule-profile`) keeps `chart_surface`; the same swap gives it a readout once it has a label per sample.

### After mounting
`cargo test -p semio-plugin-window-kits`, the Canvas2dHost vitest file, results window tests (surface payload grows by up to ~20 KB per long series), scenario 98.

### Open risks
- Long lines are read at the drawn envelope points (at most 2 per 2 px, extremes kept), not at all 8760 hours.
- Charts without a readout still send `canvasPointerMove` on idle hover (no meta record).
- The marker follows pointer release, wheel and host resize; a keyboard-driven camera fit may leave it stale until the next key.

## Row 15 — display units (new files, unmounted, never compiled; `rustfmt --check`, oracle and `tsc` ran)

Rules: model, mutations, history, command values and exports to other programs (IDF, epJSON) stay SI. The preference (`unitSystem` `si`|`ip`, editor config, persisted local-only) converts only what a person reads or types. An IP control adds `unit` (dimension id) and `held` (SI text it was filled from) to its arguments; `args_bridge` turns `value` into SI before the command exists, and typing back the shown text answers `held` (no drift). Agents and the command palette send SI (palette labels already say `(m)`), or `unit` + IP value. Electric figures (grid, generation, battery, prices per kWh/kW) stay kW/kWh in IP, as US practice does. The framework has no physical unit system (`lookupUnitV1` is the build cache; `NumberStepperProps.display_factor` is multiplicative only, so no °F).

Paths relative to `✏️editor`. New: `🎚️config/📏️display-units/{🦀️.rs,🧬️schema,🧪️tests}` (the one table, 35 quantities), `🎚️config/🧬️schema/🧬️mutations/📐️change-unit-system/`, `🎮️commands/📏️display-units/`, `📊️results/📑️report/📏️measure/`, `📌️panels/🔍️inspection/📐️units/`; oracle `🐍️display-units-oracle.py` (exact fractions, passes: 35 rows equal to the Rust table, 245 conversions, 20 typed inputs, worst f64 round trip 1.6e-15); acceptance `acceptance/scenarios/98b-units.ts`.

### A. Preference (mount first, compiles alone)
1. `🎚️config/🦀️.rs`: before `#[path = "🧬️schema/🦀️.rs"] pub mod schema;` add `#[path = "📏️display-units/🦀️.rs"]` / `pub mod display_units;`. `EnergyModelConfig`: field `pub unit_system: String,` after `result_field`; `Default`: `unit_system: "si".to_string()`; `is_valid`: `&& display_units::UnitSystem::from_id(&self.unit_system).is_some()`. `EnergyModelConfigDiff`: `#[value(skip_serializing_if = "Option::is_none")] pub unit_system: Option<String>,`; `absorb`, `apply` (`next.unit_system = value.clone()`), `is_empty`, `inverse` (`self.unit_system.as_ref().map(|_| base.unit_system.clone())`) as for `result_field`. Add `pub fn unit_system(cfg: &EnergyModelConfig) -> display_units::UnitSystem { display_units::UnitSystem::from_id(&cfg.unit_system).unwrap_or_default() }`.
2. `🎚️config/🧬️schema/🔣️.json` (then regenerate the neighbouring `🦀️.rs` through the surface-schema projection, it says "do not edit"): `"unitSystem": {"type":"string","enum":["si","ip"],"default":"si","x-semio-state":"config"}` + in `required`; `🟦️.ts`: `unitSystem: string;`; `🔗️.graphql`: `unitSystem: String! @state(class: CONFIG)`; `🛰️.proto`: `string unit_system = 5;`.
3. `🎚️config/🧬️schema/🧬️mutations/🦀️.rs`: `#[path = "📐️change-unit-system/🦀️.rs"] mod change_unit_system; pub use change_unit_system::ChangeUnitSystem;`; variant `ChangeUnitSystem(ChangeUnitSystem),`; `exchange`: `Self::ChangeUnitSystem(ChangeUnitSystem { system }) => Self::ChangeUnitSystem(ChangeUnitSystem { system: std::mem::replace(&mut post.unit_system, system) }),`; `admissible`: `Self::ChangeUnitSystem(change) => crate::display_units::UnitSystem::from_id(&change.system).is_some(),`; `payload_bytes`: `Self::ChangeUnitSystem(change) => change.system.len(),`. `🔣️.json` there: a third `oneOf` branch `changeUnitSystem` → `…/mutation/change-unit-system/schema.json`.
4. `🎚️config/🌱️initialization/🦀️.rs` lines 45-46: `Self::ChangeUnitSystem(_)=>11` and `=>"unit-system"`; in `initial_state_demands` the funded default strings grow by `"si"`: `copy_bytes:2*size_of::<State>()+super::DEFAULT_RESULT_FIELD.len()+2,capacity_bytes:super::DEFAULT_RESULT_FIELD.len()+2`. The full `EnergyModelConfig {…}` literals in `🎚️config/🧪️tests/🔬️unit/🦀️.rs` (57, 65, 84) need `unit_system` or `..Default::default()`. Text/binary mutation codecs under `🎚️config/🚪️io/*/🧬️mutations` and the config fixtures (`🧪️tests/🧫️fixtures`, `🌱️initialization/🧪️tests`) gain `unitSystem`; `🔮️oracles/🔣️.json` likewise.
5. `🎮️commands/🦀️.rs`, beside every `SET_RESULT_FIELD_ACTION_ID` (57, 123, both other id lists, 385): `pub const SET_UNIT_SYSTEM_ACTION_ID: &str = "set-unit-system";`, variant `#[dsl(key = "set-unit-system")] SetUnitSystem { system: String },`, `Self::SetUnitSystem { .. } => SET_UNIT_SYSTEM_ACTION_ID,`, bridge arm `super::SET_UNIT_SYSTEM_ACTION_ID => Command::SetUnitSystem { system: text(args, "system").unwrap_or_else(|| text_or("value", "si")) },`.
6. `🧮️reduce-and-helpers/🦀️.rs` after the `SetResultField` arm (279): refuse an unknown id (`"'{system}' is not a unit system"` / `"„{system}“ ist kein Einheitensystem"`), else `Emit { config_mutations: vec![EnergyModelConfigMutation::ChangeUnitSystem(ChangeUnitSystem { system: system.clone() })], ui_scope: <Partial: results, simulation, zones, 3d bodies + artifact and inspection panels> }`; import `ChangeUnitSystem` in editor `🦀️.rs:81`.
7. `🎭️modes/✏️edit/🪟️windows/⚡️simulation/🦀️.rs`: `unit_system_command()` shaped like `result_field_command()` (`LocalizedLabel::native("Set units", "Einheiten setzen")`, select `system` with `UnitSystem::ALL` and both `label`s); `🎭️modes/✏️edit/🦀️.rs:43` add it; `🎛️retained-commands/🦀️.rs:103` add `crate::editor_commands::SET_UNIT_SYSTEM_ACTION_ID` to the Config lane; `📚️examples-and-manifest/🦀️.rs:141` `action_describe("set-unit-system", native("Chooses SI or IP units for shown and typed values; the model, messages and command forms stay SI.", "Wählt SI- oder IP-Einheiten für angezeigte und eingegebene Werte; Modell, Meldungen und Befehlsformulare bleiben in SI."))`; `🟦️.ts` lines 43 and 86 and `🪟️windows/🌳️structure/🟦️.ts:48` (`{ en: "Set units", de: "Einheiten setzen" }`).

### B. Inspector input and labels
1. `🎮️commands/🦀️.rs`: at crate level `#[path = "📏️display-units/🦀️.rs"] pub mod display_units;`; first lines of `args_bridge::command_from_action`: `let converted = crate::display_units::in_si(args);` / `let args = converted.as_ref().or(args);`. If action argument admission refuses undeclared keys, declare optional `unit`, `held` on the `set-*` definitions.
2. `📌️panels/🔍️inspection/🦀️.rs`: `#[path = "📐️units/🦀️.rs"] mod units;`; `results_rows` appends `units::system_rows(crate::editor_config::unit_system(config), locale)?` rows and the section is titled for both. `render` passes the system down to the row builders (`surface_rows`, `geometry_section`, `fenestration_rows`, `zone_rows`, `space_rows`, `load_rows`, `hvac_rows`, `material_rows`, `glazing_material_rows`, `gas_material_rows`, `construction_rows`, `thermostat_rows`, `site_rows`). Each dimensional `number_row(sfx, say(.., "X (u)", ..), v, step, action, field, id)` becomes `units::number_row(sfx, say(.., "X", "X-de"), Dimension::D, v, step, Trigger::Change, units::Target { system, action, field, id: Some(&id) })` (labels lose the hand-written unit):
   - 376 vertices `Length`; 363 polygon `units::text_row(.., Dimension::Length, &polygon, ..)`
   - 352 area: `read_only_row` with `units::caption(.., Area, system)` and `system.convert(Area, area)`; 396-397 frame/divider `Conductance`; 389 U `Transmittance`; 392 area `Area`; 393-394, 397-400 heights, sill, overhang, fin `Length`
   - 412 volume `Volume`; 430 floor area `Area`
   - 451 people `PeoplePerArea` (label "People"/"Personen"); 465/479 `ElectricPowerDensity`
   - infiltration: flow per area `FlowPerArea`, leakage area `LeakageArea`, stack height `Length`; only when `method == WindAndStack`: constant `AirFlow`, temperature `PerTemperature`, velocity `PerSpeed`, squared `PerSpeedSquared` (under ELA those coefficients are Pa, Pa/K, m/s: keep SI and add "(SI)")
   - hvac: supply temperatures `Temperature`, outdoor air `AirFlow` / `FlowPerArea`, capacities `units::text_row(.., Capacity, ..)`
   - material/glazing/gas thickness `Thickness`, conductivity `Conductivity`, density `Density`, specific heat `SpecificHeat`
   - 843 construction U read-only: convert inside `construction_u_value_text` (`Transmittance`), caption via `units::caption`
   - `thermostat_number`: label/value via `units::caption` and `system.shown(TemperatureDifference, ..)`; `thermostat_args` pushes `("unit", "temperatureDifference")` between `thermostat` and `value` when IP (held = the restated SI entry)
   - `site_rows` elevation `Length`: `site_args` adds `held`, `unit` in IP (after `field`)
3. `📌️panels/🔍️inspection/🗂️entities/🦀️.rs` 97-101 (schema-driven forms, all families): `let dimension = Dimension::of_field(&input.unit, &field.name).filter(|_| system == UnitSystem::Ip);` — with `Some(d)`: `units::number_row(&suffix, &caption_without_unit, d, value * input.factor, 1.0, Trigger::Commit, target)` (the bridge yields the schema's shown SI unit, which `catalogue` divides by `factor` as before); `caption` (54-58) prints `system.symbol(d)`. Array rows of lengths likewise with `units::text_row`. Line 316-325 ground temperatures: `Temperature`. Same for create/add forms showing `input.unit`.
4. `📌️panels/🗿️artifact/🦀️.rs` 120, 124, 132: `system.convert(Volume|Area, ..)` + `system.symbol(..)`; its render takes the config's system.
5. `🎭️modes/✏️edit/🪟️windows/📊️zones/🦀️.rs` 66-67 headers `({symbol(Volume)})`, volume cells `system.shown(Volume, ..)`; the cell binding adds `unit`, `held` in IP (the bridge covers `set-cell` as is). Line 34 form stays SI.
6. `🎭️modes/✏️edit/🪟️windows/⚡️simulation/🦀️.rs` 190-204 weather: `Temperature`, `EnergyPerArea`. `🧊️model` legend (`🦀️.rs:151`, 337) and `📊️results/🦀️.rs` 164/178 `legend_caption` / `legend_bounds_labels` take `UnitSystem`, convert `Energy`; `📊️results/🔎️indexed` caption and `🗓️monthly/🦀️.rs:82` alike. Draw height and footprint entry in the 3d window stay SI, labelled `(m)`.

### C. Report, charts, CSV, HTML
1. `📊️results/📑️report/🦀️.rs`: `#[path = "📏️measure/🦀️.rs"] mod measure; pub use measure::*;`. These take `measure: Measure` instead of `locale` (body: `let locale = measure.locale;`): `environment_table`, `summary_table`, `monthly_table`, `monthly_chart`, `peak_table`, `comfort_table`, `balance_table`, `series_csv`, `comparison_table`, `report_tables`, `summary_csv`, `report_html`. `electricity_table`, `electricity_monthly_table`, `costs`, prices: unchanged.
   - environment (199-240): headers "Supplied", "Primary energy" via `measure.heading(.., Energy)`, "Emissions" `Emissions`, factor `EmissionFactor`; values `measure.number(Some(..), ..)`; primary energy factor stays `kWh/kWh`
   - summary (270-311): "Value [kBtu unless stated]", "[per ft²]"; `number(measure.value(Some(Energy), kwh))`, intensity `measure.intensity`, weighted totals `Energy`/`Emissions` (`weighted_label` through `relabel`), floor area `Area` + symbol, cost per area `measure.per_area`
   - monthly (358-384): headers and values `Energy`; chart series `measure.values(Some(Energy), ..)`, y title `heading`
   - peaks (389): SI unchanged; IP header "Peak"/"Spitze" and each row name carries its unit: heating/cooling loads `Load`, carriers `carrier_dimension(c, true)`, flows "[kW]"
   - comfort and sizing tables come from step 1b of `mount-plan.md` (`P/🎯️setpoint-hours`, `P/📐️sizing`; the old `comfort_table` is gone): see step 14c there. Balance values and header `Energy`
   - comparison (694-702): `relabel(name, compared_dimension(index))`, values and differences `measure.value(compared_dimension(index), ..)` (differences of converted values; no temperature among them)
   - series_csv (758-775): loads and thermal carriers `carrier_dimension(c, false)` / `Capacity`, header through `relabel`, series through `series_dimension`; convert each sample before the 3-decimal rounding; flows unchanged
2. `🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs`: `body`/`render` build `Measure { system: unit_system(settings), locale }` (render already has `settings`); Hourly/Duration (406-427): `let dimension = report::trace_dimension(figures, trace); let label = measure.relabel(&label, dimension);` and map each sample value with `measure.value(dimension, ..)` right after `report::samples` — `series_chart`, `series_table`, `duration_*` stay as they are; the trace select labels `relabel` too. `export(.., locale)` takes `measure`; `🧮️reduce-and-helpers/🦀️.rs:339` `results_emit` gets a `system: UnitSystem` parameter from its two callers' config snapshot.
3. Parametric runs (`📊️results/🆚️parametric`, row 12) show energies and parameter values: mount with the same `Measure` / `Dimension::of_field`.

In IP the inspector shows one row under the units select saying that messages and command forms stay SI (`UnitSystem::notice`); what that covers is listed in `si-ip-open.md`.

Open: nothing compiled (the new Rust tests never ran); engine finding/coverage texts and input refusals quote SI numbers; history labels name SI values; report tests and `80-results.ts` call the changed signatures (tests pass `Measure { system: UnitSystem::Si, locale }`; so does the parametric test `the_existing_comparison_table_takes_the_queue_results`); a second plugin needing units should move the table into a framework module.

## Row 11 — chart hover, addendum: idle pointer moves and the schedule profile

The host switch is sufficient, no host change: `wantsHover()` is false when the first meta record says `hover: false` (and no gesture, no non-select utility). Charts never declare a gesture, so every chart layer array carries one such record: `chart` for plain charts, the `readout` header otherwise. No highlight side effect: the local hover only hits circles and lines, a chart has neither.

This replaces the `chart_surface` body of Mount 1:
```rust
    readout::framed_chart(id, view, readout::chart_quiet_layers_json(view), name, description, revision)
```
Until mounted, charts still send `canvasPointerMove` on idle hover (this also replaces the second open risk above). A press on a chart still sends down, move and up, as on every canvas.

Readout points now cover every sample up to 1024 per series (was the drawn envelope), and neighbouring samples with the same label and value are one point, so step lines read once per hour. The first open risk above applies only beyond 1024 samples; the payload grows by up to ~40 KB per long series.

New: host test `🧪️tests/🤫️chart-quiet/🟦️.ts` (fixture-driven: plain and readout charts send nothing on a move, a chart without the record does). Typechecked, not run. Mount Mount 1 before wave A row 10: the schedule profile now uses the readout.

Row 15 law test: `📐️change-unit-system/🧪️tests/⚖️law/🦀️.rs`, same layout as its siblings (within 256 characters; over 256 only counted in UTF-8 bytes, like the sibling paths).
