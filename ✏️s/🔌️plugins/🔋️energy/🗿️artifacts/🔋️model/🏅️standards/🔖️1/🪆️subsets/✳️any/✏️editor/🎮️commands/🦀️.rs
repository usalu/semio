//! 🎮️ Energy model editor commands: the action ids every window and panel dispatches, `EnergyModelEditorCommand`
//! with its action bridge and op codecs, the inspector's action definitions and the UI id helpers.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_model as model;

use semio_framework_diagnostic::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use crate::model::SurfaceClass;
use semio_plugin_interaction::UiAssemblyResult;

//#region 🗣️Refusals
/// 🗣️ A refusal worded in both authored languages: its message is the bare code until [`localized`] puts in the reader's own.
pub fn refusal(code: &str, en: impl Into<String>, de: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), code).with_param("en", en).with_param("de", de)
}

/// 🌐️ `fault` with the message of the reader's language; without a reader the message stays the code.
pub fn localized(mut fault: Fault, locale: Option<semio_ui_locale::Locale>) -> Fault {
    let text = locale.and_then(|locale| fault.param(match locale { semio_ui_locale::Locale::En => "en", semio_ui_locale::Locale::De => "de" }).map(str::to_string));
    if let Some(text) = text {
        fault.message = text;
    }
    fault
}
//#endregion 🗣️Refusals

//#region 🏷️ActionIds
/// 🏷️ Every dispatchable verb of this editor, exactly once. `set-node`/`set-cell` come from the two
/// framework window kits; the rest are authored here. The DSL wire key of each command variant is
/// deliberately IDENTICAL to its manifest action id, so `command_id`, the proof rows and the
/// classification list can never drift apart by a rename.
pub const SET_NODE_ACTION_ID: &str = "set-node";
pub const SET_CELL_ACTION_ID: &str = "set-cell";
pub const CREATE_ZONE_ACTION_ID: &str = "create-zone";
pub const RENAME_ZONE_ACTION_ID: &str = "rename-zone";
pub const DELETE_ZONE_ACTION_ID: &str = "delete-zone";
pub const CREATE_SURFACE_ACTION_ID: &str = "create-surface";
pub const DELETE_SURFACE_ACTION_ID: &str = "delete-surface";
pub const ASSIGN_SURFACE_CONSTRUCTION_ACTION_ID: &str = "assign-surface-construction";
pub const SET_MATERIAL_PROPERTY_ACTION_ID: &str = "set-material-property";
/// 🔍️ The three generic inspector verbs, one per addressable entity family: `{<entity>, property,
/// value}` with `value` carried as TEXT, because one verb has to cover a name, an enum spelling, a
/// flag and a scalar alike — the shape a rendered control's own value arrives in.
pub const SET_SURFACE_PROPERTY_ACTION_ID: &str = "set-surface-property";
pub const SET_FENESTRATION_PROPERTY_ACTION_ID: &str = "set-fenestration-property";
pub const SET_ZONE_PROPERTY_ACTION_ID: &str = "set-zone-property";
pub const SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID: &str = "set-glazing-material-property";
pub const SET_LOAD_PROPERTY_ACTION_ID: &str = "set-load-property";
pub const SET_SHADING_PROPERTY_ACTION_ID: &str = "set-shading-property";
pub const SET_HVAC_PROPERTY_ACTION_ID: &str = "set-hvac-property";
pub const SET_SPACE_PROPERTY_ACTION_ID: &str = "set-space-property";
pub const SET_GAS_MATERIAL_PROPERTY_ACTION_ID: &str = "set-gas-material-property";
pub const SET_SIMULATION_SETTINGS_ACTION_ID: &str = "set-simulation-settings";
pub const SET_RESULT_FIELD_ACTION_ID: &str = "set-result-field";
pub const SET_CAMERA_ACTION_ID: &str = "setCamera";
/// 🧱️ The construction verb: `{construction, property, value}` where `property` is either `name` or
/// one of the LIST edits `addLayer`/`removeLayer`/`moveLayerUp`/`moveLayerDown`/`replaceLayer`, whose
/// operand travels in `value` (a material id, or an index, or `<index>:<materialId>`). One verb,
/// because the inspector's layer controls all carry a single merged `value`.
pub const SET_CONSTRUCTION_PROPERTY_ACTION_ID: &str = "set-construction-property";
pub const SET_THERMOSTAT_SETPOINTS_ACTION_ID: &str = "set-thermostat-setpoints";
pub const SET_SITE_ACTION_ID: &str = "set-site";
pub const SET_RUN_PERIOD_ACTION_ID: &str = "set-run-period";
pub const SELECT_WEATHER_FILE_ACTION_ID: &str = "select-weather-file";
pub const CAPTURE_PORTABLE_WEATHER_ACTION_ID: &str = "capture-portable-weather";
pub const CAPTURE_PORTABLE_WEATHER_MAXIMUM_BYTES: u32 = 8 * 1024 * 1024;
pub const CAPTURE_PORTABLE_WEATHER_MEDIA_TYPE: &str = "application/octet-stream";
pub const CLEAR_WEATHER_FILE_ACTION_ID: &str = "clear-weather-file";
/// 🌦️ Imports a weather file.
pub const IMPORT_WEATHER_FILE_ACTION_ID: &str = "import-weather-file";
pub const EXPORT_MODEL_ACTION_ID: &str = "export-model";
pub const EXPORT_SURFACE_RESULTS_ACTION_ID: &str = "export-surface-results";
/// 📄️ The model formats of the export command as `(id, stdio kind, label)`.
pub const MODEL_EXPORT_FORMATS: &[(&str, &str, &str)] = &[("idf", "stdio.idf", "EnergyPlus IDF"), ("epjson", "stdio.json", "EnergyPlus epJSON"), ("json", "stdio.json", "JSON"), ("txt", "stdio.txt", "Energy DSL"), ("zip", "stdio.zip", "ZIP"), ("svg", "stdio.svg", "SVG")];
/// 📊️ The result formats of the export command as `(id, stdio kind, label)`.
pub const RESULT_EXPORT_FORMATS: &[(&str, &str, &str)] = &[("csv", "stdio.csv", "CSV"), ("xlsx", "stdio.xlsx", "Excel XLSX")];
/// 🗂️ The schema-driven verbs over every catalogue family and the library.
pub const CREATE_ENTITY_ACTION_ID: &str = "create-entity";
pub const DELETE_ENTITY_ACTION_ID: &str = "delete-entity";
pub const SET_ENTITY_FIELD_ACTION_ID: &str = "set-entity-field";
/// 🌡️ A thermostat throttle entry must be a finite number.
pub const STALE_INPUT_CODE: &str = "energy.input.stale";
pub const STALE_INPUT_EN: &str = "The value changed. Review it and try again.";
pub const STALE_INPUT_DE: &str = "Der Wert wurde geändert. Prüfen Sie ihn und versuchen Sie es erneut.";
pub const THERMOSTAT_THROTTLE_CODE: &str = "energy.thermostat.invalid-throttle";
pub const THERMOSTAT_THROTTLE_EN: &str = "Enter a finite thermostat throttle range.";
pub const THERMOSTAT_THROTTLE_DE: &str = "Geben Sie einen endlichen Thermostat-Regelbereich ein.";
/// 🌬️ The fan efficiency edit cannot be applied outside its model range.
pub const FAN_EFFICIENCY_CODE: &str = "energy.ventilation.invalid-fan-efficiency";
/// 🌬️ English guidance for the refused edit.
pub const FAN_EFFICIENCY_EN: &str = "Enter a fan efficiency greater than 0% and at most 100%.";
/// 🌬️ German guidance for the refused edit.
pub const FAN_EFFICIENCY_DE: &str = "Geben Sie einen Ventilatorwirkungsgrad größer als 0 % und höchstens 100 % ein.";
pub const INSERT_LIBRARY_ITEM_ACTION_ID: &str = "insert-library-item";
pub const APPLY_LIBRARY_BUNDLE_ACTION_ID: &str = "apply-library-bundle";
pub const HIDE_ZONES_ACTION_ID: &str = "hide-zones";
pub const ISOLATE_ZONES_ACTION_ID: &str = "isolate-zones";
pub const SHOW_ALL_ZONES_ACTION_ID: &str = "show-all-zones";
pub const VIEW_PLAN_ACTION_ID: &str = "view-plan";
pub const VIEW_3D_ACTION_ID: &str = "view-3d";
pub const COPY_ZONES_ACTION_ID: &str = "copy-zones";
pub const ARRAY_ZONES_ACTION_ID: &str = "array-zones";
pub const MIRROR_ZONES_ACTION_ID: &str = "mirror-zones";
pub const ROTATE_ZONES_ACTION_ID: &str = "rotate-zones";
pub const STACK_STOREYS_ACTION_ID: &str = "stack-storeys";
pub const SET_UNIT_SYSTEM_ACTION_ID: &str = "set-unit-system";
pub const READ_WEATHER_STATION_ACTION_ID: &str = "read-weather-station";
pub const STORE_WEATHER_STATION_ACTION_ID: &str = "store-weather-station";
pub const OPEN_WEATHER_FILE_ACTION_ID: &str = "open-weather-file";
/// 🕹️ The verbs of direct editing and their typed twins.
pub const POINTER_DOWN_ACTION_ID: &str = "worldPointerDown";
pub const POINTER_MOVE_ACTION_ID: &str = "worldPointerMove";
pub const POINTER_UP_ACTION_ID: &str = "worldPointerUp";
pub const GESTURE_POINT_ACTION_ID: &str = "gesture-point";
pub const GESTURE_COMMIT_ACTION_ID: &str = "gesture-commit";
pub const GESTURE_CANCEL_ACTION_ID: &str = "gesture-cancel";
pub const SET_DRAW_HEIGHT_ACTION_ID: &str = "set-draw-height";
/// 🗓️ Chooses the month whose results the 3d window shows.
pub const SET_RESULT_PERIOD_ACTION_ID: &str = "set-result-period";
pub const DRAW_ZONE_ACTION_ID: &str = "draw-zone";
pub const ADD_WINDOW_ACTION_ID: &str = "add-window";
pub const SET_WINDOW_RATIO_ACTION_ID: &str = "set-window-ratio";
pub const MOVE_SELECTION_ACTION_ID: &str = "move-selection";
pub const MOVE_CORNER_ACTION_ID: &str = "move-corner";
pub const MATCH_ZONES_ACTION_ID: &str = "match-zones";
/// 📈️ The verbs of the results window.
pub const SET_RESULTS_VIEW_ACTION_ID: &str = "set-results-view";
pub const KEEP_RESULTS_RUN_ACTION_ID: &str = "keep-results-run";
pub const DISCARD_RESULTS_RUNS_ACTION_ID: &str = "discard-results-runs";
pub const EXPORT_RESULTS_ACTION_ID: &str = "export-results";
/// 📚️ Framework-fixed id: the react shell's example picker and the wgpu shell both dispatch exactly
/// `setActiveExample` with `{ exampleId }` (`🏛️ShellHost/🟦️.tsx` `dispatchActiveExample`,
/// `🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs:6481`). It is camelCase, unlike this editor's own kebab verbs,
/// because it is a shell contract rather than an authored name.
pub const SET_ACTIVE_EXAMPLE_ACTION_ID: &str = "setActiveExample";

/// 🧵️ The complete retained-tool roster. Order is the declaration order of
/// [`EnergyModelEditorCommand`] and is asserted equal to it, to the manifest's classification list
/// and to the proof rows by `retained_roster_is_exact_and_exhaustive`.
pub const ENERGY_MODEL_AUTHORED_TOOL_IDS: &[&str] = &[
    SET_NODE_ACTION_ID,
    SET_CELL_ACTION_ID,
    CREATE_ZONE_ACTION_ID,
    RENAME_ZONE_ACTION_ID,
    DELETE_ZONE_ACTION_ID,
    CREATE_SURFACE_ACTION_ID,
    DELETE_SURFACE_ACTION_ID,
    ASSIGN_SURFACE_CONSTRUCTION_ACTION_ID,
    SET_MATERIAL_PROPERTY_ACTION_ID,
    SET_THERMOSTAT_SETPOINTS_ACTION_ID,
    SET_SITE_ACTION_ID,
    SET_RUN_PERIOD_ACTION_ID,
    SET_ACTIVE_EXAMPLE_ACTION_ID,
    SET_SIMULATION_SETTINGS_ACTION_ID,
    SET_RESULT_FIELD_ACTION_ID,
    SET_SURFACE_PROPERTY_ACTION_ID,
    SET_FENESTRATION_PROPERTY_ACTION_ID,
    SET_ZONE_PROPERTY_ACTION_ID,
    SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID,
    SET_LOAD_PROPERTY_ACTION_ID,
    SET_SHADING_PROPERTY_ACTION_ID,
    SET_HVAC_PROPERTY_ACTION_ID,
    SET_SPACE_PROPERTY_ACTION_ID,
    SET_GAS_MATERIAL_PROPERTY_ACTION_ID,
    SET_CAMERA_ACTION_ID,
    SET_CONSTRUCTION_PROPERTY_ACTION_ID,
    SELECT_WEATHER_FILE_ACTION_ID,
    CLEAR_WEATHER_FILE_ACTION_ID,
    EXPORT_MODEL_ACTION_ID,
    EXPORT_SURFACE_RESULTS_ACTION_ID,
    CREATE_ENTITY_ACTION_ID,
    DELETE_ENTITY_ACTION_ID,
    SET_ENTITY_FIELD_ACTION_ID,
    INSERT_LIBRARY_ITEM_ACTION_ID,
    POINTER_DOWN_ACTION_ID,
    POINTER_MOVE_ACTION_ID,
    POINTER_UP_ACTION_ID,
    GESTURE_POINT_ACTION_ID,
    GESTURE_COMMIT_ACTION_ID,
    GESTURE_CANCEL_ACTION_ID,
    SET_DRAW_HEIGHT_ACTION_ID,
    DRAW_ZONE_ACTION_ID,
    ADD_WINDOW_ACTION_ID,
    SET_WINDOW_RATIO_ACTION_ID,
    MOVE_SELECTION_ACTION_ID,
    MOVE_CORNER_ACTION_ID,
    MATCH_ZONES_ACTION_ID,
    SET_RESULTS_VIEW_ACTION_ID,
    KEEP_RESULTS_RUN_ACTION_ID,
    DISCARD_RESULTS_RUNS_ACTION_ID,
    EXPORT_RESULTS_ACTION_ID,
    APPLY_LIBRARY_BUNDLE_ACTION_ID,
    HIDE_ZONES_ACTION_ID,
    ISOLATE_ZONES_ACTION_ID,
    SHOW_ALL_ZONES_ACTION_ID,
    VIEW_PLAN_ACTION_ID,
    VIEW_3D_ACTION_ID,
    COPY_ZONES_ACTION_ID,
    ARRAY_ZONES_ACTION_ID,
    MIRROR_ZONES_ACTION_ID,
    ROTATE_ZONES_ACTION_ID,
    STACK_STOREYS_ACTION_ID,
    SET_UNIT_SYSTEM_ACTION_ID,
    READ_WEATHER_STATION_ACTION_ID,
    STORE_WEATHER_STATION_ACTION_ID,
    OPEN_WEATHER_FILE_ACTION_ID,
    SET_RESULT_PERIOD_ACTION_ID,
];

/// ⚠️ The verbs that discard user content no later verb reconstructs — the two inspector deletes and
/// the whole-document example swap. `AppBuilder::action_destructive` reads this roster in
/// [`create_energy_model_editor`], which is what raises `ApprovalMode::WhenDestructive` so the MCP
/// gateway asks a human before an agent commits one.
pub const ENERGY_MODEL_DESTRUCTIVE_ACTION_IDS: &[&str] = &[DELETE_ZONE_ACTION_ID, DELETE_SURFACE_ACTION_ID, SET_ACTIVE_EXAMPLE_ACTION_ID, DELETE_ENTITY_ACTION_ID];

/// 📬️ The twelve verbs that publish a semantic mutation into the document store. `setActiveExample`
/// is deliberately NOT one of them — it swaps the whole document through `kernel::Effect::LoadDocument`
/// (outside history), so it publishes to no store lane and declares `HostOnly`.
pub const ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS: &[&str] = &[
    SET_NODE_ACTION_ID,
    SET_CELL_ACTION_ID,
    CREATE_ZONE_ACTION_ID,
    RENAME_ZONE_ACTION_ID,
    DELETE_ZONE_ACTION_ID,
    CREATE_SURFACE_ACTION_ID,
    DELETE_SURFACE_ACTION_ID,
    ASSIGN_SURFACE_CONSTRUCTION_ACTION_ID,
    SET_MATERIAL_PROPERTY_ACTION_ID,
    SET_THERMOSTAT_SETPOINTS_ACTION_ID,
    SET_SITE_ACTION_ID,
    SET_RUN_PERIOD_ACTION_ID,
    SET_SURFACE_PROPERTY_ACTION_ID,
    SET_FENESTRATION_PROPERTY_ACTION_ID,
    SET_ZONE_PROPERTY_ACTION_ID,
    SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID,
    SET_LOAD_PROPERTY_ACTION_ID,
    SET_SHADING_PROPERTY_ACTION_ID,
    SET_HVAC_PROPERTY_ACTION_ID,
    SET_SPACE_PROPERTY_ACTION_ID,
    SET_GAS_MATERIAL_PROPERTY_ACTION_ID,
    SET_CONSTRUCTION_PROPERTY_ACTION_ID,
    SELECT_WEATHER_FILE_ACTION_ID,
    CLEAR_WEATHER_FILE_ACTION_ID,
    CREATE_ENTITY_ACTION_ID,
    DELETE_ENTITY_ACTION_ID,
    SET_ENTITY_FIELD_ACTION_ID,
    INSERT_LIBRARY_ITEM_ACTION_ID,
    DRAW_ZONE_ACTION_ID,
    ADD_WINDOW_ACTION_ID,
    SET_WINDOW_RATIO_ACTION_ID,
    MOVE_SELECTION_ACTION_ID,
    MOVE_CORNER_ACTION_ID,
    MATCH_ZONES_ACTION_ID,
    APPLY_LIBRARY_BUNDLE_ACTION_ID,
    COPY_ZONES_ACTION_ID,
    ARRAY_ZONES_ACTION_ID,
    MIRROR_ZONES_ACTION_ID,
    ROTATE_ZONES_ACTION_ID,
    STACK_STOREYS_ACTION_ID,
];
pub const ENERGY_MODEL_NATIVE_DESCRIPTORS: &[protocol::MutationLeafDescriptor] = <semio_s_artifact_energy_model_mutations::EnergyModelMutation as protocol::Mutation<semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot>>::DESCRIPTORS;
const fn with_native_tools<const N: usize>(authored: &[&'static str]) -> [&'static str; N] {
    let mut tools = [""; N];
    let mut index = 0;
    while index < authored.len() { tools[index] = authored[index]; index += 1; }
    let mut native = 0;
    while native < ENERGY_MODEL_NATIVE_DESCRIPTORS.len() { tools[index] = ENERGY_MODEL_NATIVE_DESCRIPTORS[native].aggregate_variant; native += 1; index += 1; }
    tools
}
pub const ENERGY_MODEL_RETAINED_TOOL_IDS: &[&str] = &with_native_tools::<{ ENERGY_MODEL_AUTHORED_TOOL_IDS.len() + ENERGY_MODEL_NATIVE_DESCRIPTORS.len() }>(ENERGY_MODEL_AUTHORED_TOOL_IDS);
pub const ENERGY_MODEL_DOCUMENT_TOOL_IDS: &[&str] = &with_native_tools::<{ ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS.len() + ENERGY_MODEL_NATIVE_DESCRIPTORS.len() }>(ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS);
//#endregion 🏷️ActionIds

//#region 🔖️Command
/// ✏️ The editor's typed command channel. `SetStructureField`/`SetZoneCell` are the two generic
/// window-kit edit targets; the ten authored document verbs address `crate::model::Model` entities
/// by their own `EntityId`; `SetSimulationSettings` edits the config store's run settings.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum EnergyModelEditorCommand {
    #[dsl(key = "set-node")]
    SetStructureField { field: String, value: String },
    #[dsl(key = "set-cell")]
    SetZoneCell { row: u32, column: String, value: String },
    #[dsl(key = "create-zone")]
    CreateZone { name: String, volume_m3: f64, multiplier: u32, conditioned: bool },
    #[dsl(key = "rename-zone")]
    RenameZone { zone: u32, new_name: String },
    #[dsl(key = "delete-zone")]
    DeleteZone { zone: u32 },
    #[dsl(key = "create-surface")]
    CreateSurface { name: String, zone: u32, construction: u32, class: String },
    #[dsl(key = "delete-surface")]
    DeleteSurface { surface: u32 },
    #[dsl(key = "assign-surface-construction")]
    AssignSurfaceConstruction { surface: u32, construction: u32 },
    /// 🌾️ One material field by name. `value` is TEXT, like every other inspector verb: a material
    /// carries a NAME and a ROUGHNESS enum beside its seven SI scalars, and one verb has to spell all
    /// three. Numeric properties parse the text and refuse a non-finite or out-of-range reading.
    #[dsl(key = "set-material-property")]
    SetMaterialProperty { material: u32, property: String, value: String },
    #[dsl(key = "set-thermostat-setpoints")]
    SetThermostatSetpoints { thermostat: u32, zone: u32, heating_schedule: u32, cooling_schedule: u32, heating_throttle_range_k: f64, cooling_throttle_range_k: f64 },
    #[dsl(key = "set-site")]
    SetSite { latitude_deg: Option<f64>, longitude_deg: Option<f64>, elevation_m: Option<f64>, time_zone_hours: Option<f64>, north_axis_deg: Option<f64> },
    #[dsl(key = "set-run-period")]
    SetRunPeriod { start_month: u32, start_day: u32, end_month: u32, end_day: u32 },
    #[dsl(key = "setActiveExample")]
    SetActiveExample { example_id: String },
    #[dsl(key = "set-simulation-settings")]
    SetSimulationSettings { zone_timestep_minutes: u32, system_timestep_minutes: u32, warmup_days: u32 },
    /// 🎨️ Which published per-surface field the 3d model window colours by — a config-store verb, like
    /// `set-simulation-settings`, but one the simulation run does not read, so it never restarts a run.
    #[dsl(key = "set-result-field")]
    SetResultField { field: String },
    /// 🟫️ One surface field by name. `partner_surface` is the `Interzone` boundary's other half and
    /// is `0` (= none) for every other property and boundary kind — the union's two payload halves
    /// travel as two flat fields for the same reason `change-surface-boundary-condition` splits
    /// them: `dsl::DslScalar` binds unit variants only.
    #[dsl(key = "set-surface-property")]
    SetSurfaceProperty { surface: u32, property: String, value: String, partner_surface: u32 },
    /// 🪟️ One fenestration field by name — every scalar of the record plus its optional glazing
    /// construction (an empty `value` clears the binding).
    #[dsl(key = "set-fenestration-property")]
    SetFenestrationProperty { fenestration: u32, property: String, value: String },
    /// 🏘️ One zone field by name — the id-addressed twin of the `zones` table's positional
    /// `set-cell`, which the inspector cannot use because it addresses a ROW, not an entity.
    #[dsl(key = "set-zone-property")]
    SetZoneProperty { zone: u32, property: String, value: String },
    /// 🧊️ One glazing-material field by name. Only the five optical/thermal scalars this artifact's
    /// vocabulary names (`change-glazing-material-*`) plus the record's own name are addressable —
    /// the reflectance and infrared-transmittance fields still have no mutation kind and are refused
    /// rather than silently written.
    #[dsl(key = "set-glazing-material-property")]
    SetGlazingMaterialProperty { material: u32, property: String, value: String },
    /// 💨️ One gas-gap field by name: its thickness, its fill gas, or its name.
    #[dsl(key = "set-load-property")]
    SetLoadProperty { load: u32, property: String, value: String },
    #[dsl(key = "set-shading-property")]
    SetShadingProperty { shading: u32, property: String, value: String },
    #[dsl(key = "apply-native-mutation")]
    ApplyNativeMutation { kind: String, #[dsl(statements)] mutation: Option<semio_s_artifact_energy_model_mutations::EnergyModelMutation> },
    #[dsl(key = "set-hvac-property")]
    SetHvacProperty { system: u32, property: String, value: String },
    #[dsl(key = "set-space-property")]
    SetSpaceProperty { space: u32, property: String, value: String },
    #[dsl(key = "set-gas-material-property")]
    SetGasMaterialProperty { material: u32, property: String, value: String },
    /// 🎥️ The 3d window's orbit pose, as the canonical `{position,target,zoom,up?}` JSON the react
    /// `World3dHost` sends after every gesture. Carried as one text field because a `dsl::DslOps`
    /// variant binds scalars only — and because that string IS what `World3dScene::camera_json` wants.
    #[dsl(key = "setCamera")]
    SetCamera { camera: String },
    /// 🏞️ One construction field by name — its name, or one LIST edit of its layer stack. Appended
    /// LAST so no existing `OpBinary` ordinal moves.
    #[dsl(key = "set-construction-property")]
    SetConstructionProperty { construction: u32, property: String, value: String },
    #[dsl(key = "select-weather-file")]
    SelectWeatherFile { value: String },
    #[dsl(key = "clear-weather-file")]
    ClearWeatherFile,
    /// 📤️ The model as a file of one format.
    #[dsl(key = "export-model")]
    ExportModel { format: String },
    /// 📊️ The surface results of the current run as a file of one format.
    #[dsl(key = "export-surface-results")]
    ExportSurfaceResults { format: String },
    /// ➕️ One new entity of a catalogue family; `parent` is the target id its references should prefer.
    #[dsl(key = "create-entity")]
    CreateEntity { family: String, name: String, parent: String },
    #[dsl(key = "delete-entity")]
    DeleteEntity { target: String },
    /// ✏️ One field of any entity, addressed by target id; `value` is the control's text.
    #[dsl(key = "set-entity-field")]
    SetEntityField { target: String, field: String, value: String, typed: Option<String>, held: Option<String>, unit: Option<String>, original: Option<String> },
    /// 📚️ One sourced library entry, named in `language`, into the zone `parent` when it needs one.
    #[dsl(key = "insert-library-item")]
    InsertLibraryItem { item: String, parent: String, language: String },
    /// 👆️ A press of the host's engagement pointer on the window's working plane; `free` switches snapping off.
    #[dsl(key = "worldPointerDown")]
    WorldPointerDown { x: f64, y: f64, z: f64, units_per_pixel: f64, free: bool },
    #[dsl(key = "worldPointerMove")]
    WorldPointerMove { x: f64, y: f64, z: f64, units_per_pixel: f64, free: bool },
    #[dsl(key = "worldPointerUp")]
    WorldPointerUp { x: f64, y: f64, z: f64, units_per_pixel: f64, free: bool },
    /// ⌨️ A typed footprint corner of the zone being drawn.
    #[dsl(key = "gesture-point")]
    GesturePoint { x: f64, y: f64, relative: bool },
    #[dsl(key = "gesture-commit")]
    GestureCommit,
    #[dsl(key = "gesture-cancel")]
    GestureCancel,
    #[dsl(key = "set-draw-height")]
    SetDrawHeight { height: f64, base: Option<f64> },
    /// 🏠️ A zone from typed values: `footprint` points, else the `width` × `depth` rectangle at `x`, `y`.
    #[dsl(key = "draw-zone")]
    DrawZone { footprint: String, x: f64, y: f64, width: f64, depth: f64, height: f64, base: f64, name: String },
    /// 🪟️ A window from typed sizes; `surface` 0 means the selected wall, no `offset` centres it.
    #[dsl(key = "add-window")]
    AddWindow { surface: u32, width: f64, height: f64, sill: f64, offset: Option<f64> },
    #[dsl(key = "set-window-ratio")]
    SetWindowRatio { surface: u32, ratio: f64, sill: f64 },
    /// ↔️ A typed move; `element` 0 means the selection.
    #[dsl(key = "move-selection")]
    MoveSelection { element: u32, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "move-corner")]
    MoveCorner { element: u32, corner: u32, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "match-zones")]
    MatchZones,
    /// 📈️ One choice of the results window the gesture came from.
    #[dsl(key = "set-results-view")]
    SetResultsView { field: String, value: String },
    #[dsl(key = "keep-results-run")]
    KeepResultsRun,
    #[dsl(key = "discard-results-runs")]
    DiscardResultsRuns,
    /// 📤️ Downloads the run's results as `summaryCsv`, `seriesCsv` or `report`.
    #[dsl(key = "export-results")]
    ExportResults { format: String },
    /// 🎁️ One library bundle set on the zones `zones` (comma-separated ids), else on the selected ones.
    #[dsl(key = "apply-library-bundle")]
    ApplyLibraryBundle { bundle: String, zones: String, language: String },
    /// 🙈️ Hides the zones of the selection in one 3d model window.
    #[dsl(key = "hide-zones")]
    HideZones,
    /// 🔦️ Hides every zone outside the selection in one 3d model window.
    #[dsl(key = "isolate-zones")]
    IsolateZones,
    /// 🌍️ Shows every zone of one 3d model window again.
    #[dsl(key = "show-all-zones")]
    ShowAllZones,
    /// 🗺️ Shows the plan in the 3d model window.
    #[dsl(key = "view-plan")]
    ViewPlan,
    /// 🧊️ Returns the 3d model window to the perspective view.
    #[dsl(key = "view-3d")]
    View3d,
    /// 🧬️ Copies zones by an offset.
    #[dsl(key = "copy-zones")]
    CopyZones { zone: u32, dx: f64, dy: f64, dz: f64 },
    /// 🧱️ A row of copies of zones.
    #[dsl(key = "array-zones")]
    ArrayZones { zone: u32, count: u32, dx: f64, dy: f64, dz: f64 },
    /// 🪞️ Mirrors zones at a plan line.
    #[dsl(key = "mirror-zones")]
    MirrorZones { zone: u32, x1: f64, y1: f64, x2: f64, y2: f64, in_place: bool },
    /// 🔄️ Rotates zones about a plan point.
    #[dsl(key = "rotate-zones")]
    RotateZones { zone: u32, degrees: f64, x: Option<f64>, y: Option<f64>, in_place: bool },
    /// 🏢️ Repeats a floor upwards.
    #[dsl(key = "stack-storeys")]
    StackStoreys { zone: u32, count: u32, height: f64 },
    /// 📏️ Chooses the unit system values are shown and typed in.
    #[dsl(key = "set-unit-system")]
    SetUnitSystem { system: String },
    /// 🛰️ Reads the station of the linked weather artifact.
    #[dsl(key = "read-weather-station")]
    ReadWeatherStation,
    /// 📝️ Shows a station that was read in the simulation windows.
    #[dsl(key = "store-weather-station")]
    StoreWeatherStation { windows: String, station: String },
    /// 📂️ Opens the linked weather artifact and then reads its station.
    #[dsl(key = "open-weather-file")]
    OpenWeatherFile,
    /// 🗓️ Shows one closed month of the results, `0` the whole run.
    #[dsl(key = "set-result-period")]
    SetResultPeriod { period: u32 },
}

impl EnergyModelEditorCommand {
    /// 🧾️ The manifest action id this variant was declared under — identical to its DSL wire key.
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetStructureField { .. } => SET_NODE_ACTION_ID,
            Self::SetZoneCell { .. } => SET_CELL_ACTION_ID,
            Self::CreateZone { .. } => CREATE_ZONE_ACTION_ID,
            Self::RenameZone { .. } => RENAME_ZONE_ACTION_ID,
            Self::DeleteZone { .. } => DELETE_ZONE_ACTION_ID,
            Self::CreateSurface { .. } => CREATE_SURFACE_ACTION_ID,
            Self::DeleteSurface { .. } => DELETE_SURFACE_ACTION_ID,
            Self::AssignSurfaceConstruction { .. } => ASSIGN_SURFACE_CONSTRUCTION_ACTION_ID,
            Self::SetMaterialProperty { .. } => SET_MATERIAL_PROPERTY_ACTION_ID,
            Self::SetThermostatSetpoints { .. } => SET_THERMOSTAT_SETPOINTS_ACTION_ID,
            Self::SetSite { .. } => SET_SITE_ACTION_ID,
            Self::SetRunPeriod { .. } => SET_RUN_PERIOD_ACTION_ID,
            Self::SetActiveExample { .. } => SET_ACTIVE_EXAMPLE_ACTION_ID,
            Self::SetSimulationSettings { .. } => SET_SIMULATION_SETTINGS_ACTION_ID,
            Self::SetResultField { .. } => SET_RESULT_FIELD_ACTION_ID,
            Self::SetSurfaceProperty { .. } => SET_SURFACE_PROPERTY_ACTION_ID,
            Self::SetFenestrationProperty { .. } => SET_FENESTRATION_PROPERTY_ACTION_ID,
            Self::SetZoneProperty { .. } => SET_ZONE_PROPERTY_ACTION_ID,
            Self::SetGlazingMaterialProperty { .. } => SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID,
            Self::SetLoadProperty { .. } => SET_LOAD_PROPERTY_ACTION_ID,
            Self::SetShadingProperty { .. } => SET_SHADING_PROPERTY_ACTION_ID,
            Self::ApplyNativeMutation { kind, .. } => ENERGY_MODEL_NATIVE_DESCRIPTORS.iter().find(|descriptor| descriptor.semantic_kind == kind).map_or("native-mutation.invalid", |descriptor| descriptor.aggregate_variant),
            Self::SetHvacProperty { .. } => SET_HVAC_PROPERTY_ACTION_ID,
            Self::SetSpaceProperty { .. } => SET_SPACE_PROPERTY_ACTION_ID,
            Self::SetGasMaterialProperty { .. } => SET_GAS_MATERIAL_PROPERTY_ACTION_ID,
            Self::SetCamera { .. } => SET_CAMERA_ACTION_ID,
            Self::SetConstructionProperty { .. } => SET_CONSTRUCTION_PROPERTY_ACTION_ID,
            Self::SelectWeatherFile { .. } => SELECT_WEATHER_FILE_ACTION_ID,
            Self::ClearWeatherFile => CLEAR_WEATHER_FILE_ACTION_ID,
            Self::ExportModel { .. } => EXPORT_MODEL_ACTION_ID,
            Self::ExportSurfaceResults { .. } => EXPORT_SURFACE_RESULTS_ACTION_ID,
            Self::CreateEntity { .. } => CREATE_ENTITY_ACTION_ID,
            Self::DeleteEntity { .. } => DELETE_ENTITY_ACTION_ID,
            Self::SetEntityField { .. } => SET_ENTITY_FIELD_ACTION_ID,
            Self::InsertLibraryItem { .. } => INSERT_LIBRARY_ITEM_ACTION_ID,
            Self::WorldPointerDown { .. } => POINTER_DOWN_ACTION_ID,
            Self::WorldPointerMove { .. } => POINTER_MOVE_ACTION_ID,
            Self::WorldPointerUp { .. } => POINTER_UP_ACTION_ID,
            Self::GesturePoint { .. } => GESTURE_POINT_ACTION_ID,
            Self::GestureCommit => GESTURE_COMMIT_ACTION_ID,
            Self::GestureCancel => GESTURE_CANCEL_ACTION_ID,
            Self::SetDrawHeight { .. } => SET_DRAW_HEIGHT_ACTION_ID,
            Self::DrawZone { .. } => DRAW_ZONE_ACTION_ID,
            Self::AddWindow { .. } => ADD_WINDOW_ACTION_ID,
            Self::SetWindowRatio { .. } => SET_WINDOW_RATIO_ACTION_ID,
            Self::MoveSelection { .. } => MOVE_SELECTION_ACTION_ID,
            Self::MoveCorner { .. } => MOVE_CORNER_ACTION_ID,
            Self::MatchZones => MATCH_ZONES_ACTION_ID,
            Self::SetResultsView { .. } => SET_RESULTS_VIEW_ACTION_ID,
            Self::KeepResultsRun => KEEP_RESULTS_RUN_ACTION_ID,
            Self::DiscardResultsRuns => DISCARD_RESULTS_RUNS_ACTION_ID,
            Self::ExportResults { .. } => EXPORT_RESULTS_ACTION_ID,
            Self::ApplyLibraryBundle { .. } => APPLY_LIBRARY_BUNDLE_ACTION_ID,
            Self::HideZones => HIDE_ZONES_ACTION_ID,
            Self::IsolateZones => ISOLATE_ZONES_ACTION_ID,
            Self::ShowAllZones => SHOW_ALL_ZONES_ACTION_ID,
            Self::ViewPlan => VIEW_PLAN_ACTION_ID,
            Self::View3d => VIEW_3D_ACTION_ID,
            Self::CopyZones { .. } => COPY_ZONES_ACTION_ID,
            Self::ArrayZones { .. } => ARRAY_ZONES_ACTION_ID,
            Self::MirrorZones { .. } => MIRROR_ZONES_ACTION_ID,
            Self::RotateZones { .. } => ROTATE_ZONES_ACTION_ID,
            Self::StackStoreys { .. } => STACK_STOREYS_ACTION_ID,
            Self::SetUnitSystem { .. } => SET_UNIT_SYSTEM_ACTION_ID,
            Self::ReadWeatherStation => READ_WEATHER_STATION_ACTION_ID,
            Self::StoreWeatherStation { .. } => STORE_WEATHER_STATION_ACTION_ID,
            Self::OpenWeatherFile => OPEN_WEATHER_FILE_ACTION_ID,
            Self::SetResultPeriod { .. } => SET_RESULT_PERIOD_ACTION_ID,
        }
    }
}

//#region 🌉️ActionBridge
/// 🌉️ Host action arguments (`DslValue`) → typed command. Numbers arriving as numeric strings (the
/// shape a `<select>`-sourced argument takes) are accepted for every numeric field, so the same
/// action works from the command palette, a keybinding and a rendered form alike.
pub mod args_bridge {
    use super::{EnergyModelEditorCommand as Command, Fault};

    fn field<'a>(args: Option<&'a semio_framework_value::DslValue>, key: &str) -> Option<&'a semio_framework_value::DslValue> {
        args?.get(key)
    }

    fn text(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<String> {
        let value = field(args, key)?;
        value.as_str().map(str::to_owned).or_else(|| value.as_u64().map(|number| number.to_string())).or_else(|| value.as_i64().map(|number| number.to_string())).or_else(|| value.as_f64().map(|number| number.to_string()))
    }

    fn number(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<f64> {
        let value = field(args, key)?;
        value.as_f64().or_else(|| value.as_str()?.parse().ok())
    }

    fn flag(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<bool> {
        let value = field(args, key)?;
        value.as_bool().or_else(|| value.as_str()?.parse().ok())
    }

    /// 🌍️ The `{position,target,zoom,up?}` object the react `World3dHost` sends under `camera`,
    /// validated as a real pose and canonicalized back to the exact JSON string
    /// `World3dScene::camera_json` consumes. A malformed or non-finite pose answers `None`, which the
    /// bridge turns into an explicit refusal rather than a silently ignored gesture.
    fn camera_pose_json(args: Option<&semio_framework_value::DslValue>) -> Option<String> {
        let value = field(args, "camera")?;
        let pose = <store::Viewport3dOrbit as semio_framework_value::FromValue>::from_value(value.clone()).ok()?;
        pose.validate().ok()?;
        Some(semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&pose)))
    }

    /// 👆️ The engagement pointer payload: a plane point, the length of one pixel there and whether snapping is off. A
    /// payload without a point reads as not-a-number, which the gesture session ignores.
    fn pointer(args: Option<&semio_framework_value::DslValue>) -> (f64, f64, f64, f64, bool) {
        let position = match field(args, "position") {
            Some(semio_framework_value::DslValue::Array(values)) => values.iter().filter_map(semio_framework_value::DslValue::as_f64).collect::<Vec<f64>>(),
            _ => Vec::new(),
        };
        let at = |index: usize| position.get(index).copied().unwrap_or(f64::NAN);
        let held = |key: &str| flag(args, key).unwrap_or(false);
        (at(0), at(1), at(2), number(args, "unitsPerPixel").unwrap_or(0.0), held("ctrlKey") || held("metaKey"))
    }

    fn unknown(action: &str) -> Fault {
        super::refusal("app.command.unsupported", format!("the energy model editor has no command for action '{action}'"), format!("der Energiemodell-Editor kennt keinen Befehl für die Aktion „{action}“"))
    }

    pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Command, Fault> {
        let raw_args = args;
        let converted = crate::display_units::in_si(args);
        let args = converted.as_ref().or(args);
        let text_or = |key: &str, fallback: &str| text(args, key).unwrap_or_else(|| fallback.to_string());
        let f64_or = |key: &str, fallback: f64| number(args, key).unwrap_or(fallback);
        let u32_or = |key: &str, fallback: u32| number(args, key).map_or(fallback, |value| value as u32);
        let bool_or = |key: &str, fallback: bool| flag(args, key).unwrap_or(fallback);
        if let Some(descriptor) = super::ENERGY_MODEL_NATIVE_DESCRIPTORS.iter().find(|descriptor| descriptor.aggregate_variant == action) {
            let _ = descriptor;
            return Err(Fault::from("app.command.original-admission-required"));
        }
        Ok(match action {
            super::SET_NODE_ACTION_ID => Command::SetStructureField { field: text(args, "nodeId").or_else(|| text(args, "field")).unwrap_or_else(|| text_or("id", "")), value: text_or("value", "") },
            super::SET_CELL_ACTION_ID => Command::SetZoneCell { row: u32_or("row", 0), column: text_or("column", ""), value: text_or("value", "") },
            super::CREATE_ZONE_ACTION_ID => Command::CreateZone { name: text_or("name", "Zone"), volume_m3: f64_or("volumeM3", 100.0), multiplier: u32_or("multiplier", 1), conditioned: bool_or("conditioned", true) },
            super::RENAME_ZONE_ACTION_ID => Command::RenameZone { zone: u32_or("zone", 0), new_name: text_or("newName", "") },
            super::DELETE_ZONE_ACTION_ID => Command::DeleteZone { zone: u32_or("zone", 0) },
            super::CREATE_SURFACE_ACTION_ID => Command::CreateSurface { name: text_or("name", "Surface"), zone: u32_or("zone", 0), construction: u32_or("construction", 0), class: text_or("class", "exteriorWall") },
            super::DELETE_SURFACE_ACTION_ID => Command::DeleteSurface { surface: u32_or("surface", 0) },
            super::ASSIGN_SURFACE_CONSTRUCTION_ACTION_ID => Command::AssignSurfaceConstruction { surface: u32_or("surface", 0), construction: u32_or("construction", 0) },
            super::SET_MATERIAL_PROPERTY_ACTION_ID => {
                Command::SetMaterialProperty { material: u32_or("material", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_CONSTRUCTION_PROPERTY_ACTION_ID => {
                Command::SetConstructionProperty { construction: u32_or("construction", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_THERMOSTAT_SETPOINTS_ACTION_ID => {
                let edited = text(args, "field");
                let invalid_throttle = ["heatingThrottleRangeK", "coolingThrottleRangeK"].into_iter().any(|key| {
                    let submitted = if edited.as_deref() == Some(key) { Some("value") } else if edited.is_none() && field(args, key).is_some() { Some(key) } else { None };
                    submitted.is_some_and(|key| number(args, key).is_none_or(|value| !value.is_finite()))
                });
                if invalid_throttle {
                    return Err(super::refusal(super::THERMOSTAT_THROTTLE_CODE, super::THERMOSTAT_THROTTLE_EN, super::THERMOSTAT_THROTTLE_DE));
                }
                let merged = |key: &str, fallback: f64| if edited.as_deref() == Some(key) { number(args, "value").unwrap_or(fallback) } else { f64_or(key, fallback) };
                Command::SetThermostatSetpoints {
                    thermostat: u32_or("thermostat", u32_or("id", 0)),
                    zone: merged("zone", 0.0) as u32,
                    heating_schedule: merged("heatingSchedule", 0.0) as u32,
                    cooling_schedule: merged("coolingSchedule", 0.0) as u32,
                    heating_throttle_range_k: merged("heatingThrottleRangeK", 2.0),
                    cooling_throttle_range_k: merged("coolingThrottleRangeK", 2.0),
                }
            }
            super::SET_SITE_ACTION_ID => {
                let edited = text(args, "field");
                let field = |key: &str| match edited.as_deref() {
                    Some(edited) if edited == key => number(args, "value"),
                    Some(_) => None,
                    None => number(args, key),
                };
                Command::SetSite { latitude_deg: field("latitudeDeg"), longitude_deg: field("longitudeDeg"), elevation_m: field("elevationM"), time_zone_hours: field("timeZoneHours"), north_axis_deg: field("northAxisDeg") }
            }
            super::SELECT_WEATHER_FILE_ACTION_ID => Command::SelectWeatherFile { value: text_or("value", "") },
            super::CLEAR_WEATHER_FILE_ACTION_ID => Command::ClearWeatherFile,
            super::EXPORT_MODEL_ACTION_ID => Command::ExportModel { format: text_or("format", "idf") },
            super::EXPORT_SURFACE_RESULTS_ACTION_ID => Command::ExportSurfaceResults { format: text_or("format", "xlsx") },
            super::SET_RUN_PERIOD_ACTION_ID => Command::SetRunPeriod { start_month: u32_or("startMonth", 1), start_day: u32_or("startDay", 1), end_month: u32_or("endMonth", 12), end_day: u32_or("endDay", 31) },
            super::SET_ACTIVE_EXAMPLE_ACTION_ID => Command::SetActiveExample { example_id: text_or("exampleId", "") },
            super::SET_SURFACE_PROPERTY_ACTION_ID => Command::SetSurfaceProperty {
                surface: u32_or("surface", u32_or("id", 0)),
                property: text(args, "property").unwrap_or_else(|| text_or("field", "")),
                value: text_or("value", ""),
                partner_surface: u32_or("partnerSurface", 0),
            },
            super::SET_FENESTRATION_PROPERTY_ACTION_ID => {
                Command::SetFenestrationProperty { fenestration: u32_or("fenestration", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_ZONE_PROPERTY_ACTION_ID => Command::SetZoneProperty { zone: u32_or("zone", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") },
            super::SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID => {
                Command::SetGlazingMaterialProperty { material: u32_or("material", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_HVAC_PROPERTY_ACTION_ID => {
                Command::SetHvacProperty { system: u32_or("system", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_SPACE_PROPERTY_ACTION_ID => {
                Command::SetSpaceProperty { space: u32_or("space", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_LOAD_PROPERTY_ACTION_ID => {
                Command::SetLoadProperty { load: u32_or("load", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_SHADING_PROPERTY_ACTION_ID => {
                Command::SetShadingProperty { shading: u32_or("shading", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_GAS_MATERIAL_PROPERTY_ACTION_ID => {
                Command::SetGasMaterialProperty { material: u32_or("material", u32_or("id", 0)), property: text(args, "property").unwrap_or_else(|| text_or("field", "")), value: text_or("value", "") }
            }
            super::SET_SIMULATION_SETTINGS_ACTION_ID => {
                let defaults = semio_s_artifact_energy_model_editor_config::EnergyModelConfig::default();
                Command::SetSimulationSettings { zone_timestep_minutes: u32_or("zoneTimestepMinutes", defaults.zone_timestep_minutes), system_timestep_minutes: u32_or("systemTimestepMinutes", defaults.system_timestep_minutes), warmup_days: u32_or("warmupDays", defaults.warmup_days) }
            }
            super::SET_RESULT_FIELD_ACTION_ID => Command::SetResultField { field: text(args, "field").unwrap_or_else(|| text_or("value", semio_s_artifact_energy_model_editor_config::EnergyModelConfig::default().result_field.as_str())) },
            super::SET_CAMERA_ACTION_ID => Command::SetCamera { camera: camera_pose_json(args).unwrap_or_default() },
            super::CREATE_ENTITY_ACTION_ID => Command::CreateEntity { family: text_or("family", ""), name: text_or("name", ""), parent: text_or("parent", "") },
            super::DELETE_ENTITY_ACTION_ID => Command::DeleteEntity { target: text_or("target", "") },
            super::SET_ENTITY_FIELD_ACTION_ID => Command::SetEntityField { target: text(args, "target").unwrap_or_else(|| text_or("id", "")), field: text_or("field", ""), value: text(args, "value").or_else(|| flag(args, "value").map(|flag| flag.to_string())).unwrap_or_default(), typed: text(raw_args, "value"), held: text(raw_args, "held"), unit: text(raw_args, "unit"), original: text(raw_args, "original") },
            super::INSERT_LIBRARY_ITEM_ACTION_ID => Command::InsertLibraryItem { item: text_or("item", ""), parent: text_or("parent", ""), language: text_or("language", "") },
            super::POINTER_DOWN_ACTION_ID => {
                let (x, y, z, units_per_pixel, free) = pointer(args);
                Command::WorldPointerDown { x, y, z, units_per_pixel, free }
            }
            super::POINTER_MOVE_ACTION_ID => {
                let (x, y, z, units_per_pixel, free) = pointer(args);
                Command::WorldPointerMove { x, y, z, units_per_pixel, free }
            }
            super::POINTER_UP_ACTION_ID => {
                let (x, y, z, units_per_pixel, free) = pointer(args);
                Command::WorldPointerUp { x, y, z, units_per_pixel, free }
            }
            super::GESTURE_POINT_ACTION_ID => Command::GesturePoint { x: f64_or("x", f64::NAN), y: f64_or("y", f64::NAN), relative: bool_or("relative", false) },
            super::GESTURE_COMMIT_ACTION_ID => Command::GestureCommit,
            super::GESTURE_CANCEL_ACTION_ID => Command::GestureCancel,
            super::SET_DRAW_HEIGHT_ACTION_ID => Command::SetDrawHeight { height: f64_or("height", f64::NAN), base: number(args, "base") },
            super::DRAW_ZONE_ACTION_ID => Command::DrawZone { footprint: text_or("footprint", ""), x: f64_or("x", 0.0), y: f64_or("y", 0.0), width: f64_or("width", 0.0), depth: f64_or("depth", 0.0), height: f64_or("height", 3.0), base: f64_or("base", 0.0), name: text_or("name", "") },
            super::ADD_WINDOW_ACTION_ID => Command::AddWindow { surface: u32_or("surface", 0), width: f64_or("width", 0.0), height: f64_or("height", 0.0), sill: f64_or("sill", 0.9), offset: number(args, "offset") },
            super::SET_WINDOW_RATIO_ACTION_ID => Command::SetWindowRatio { surface: u32_or("surface", 0), ratio: f64_or("ratio", 0.0), sill: f64_or("sill", 0.9) },
            super::MOVE_SELECTION_ACTION_ID => Command::MoveSelection { element: u32_or("element", 0), dx: f64_or("dx", 0.0), dy: f64_or("dy", 0.0), dz: f64_or("dz", 0.0) },
            super::MOVE_CORNER_ACTION_ID => Command::MoveCorner { element: u32_or("element", 0), corner: u32_or("corner", u32::MAX), dx: f64_or("dx", 0.0), dy: f64_or("dy", 0.0), dz: f64_or("dz", 0.0) },
            super::MATCH_ZONES_ACTION_ID => Command::MatchZones,
            super::SET_RESULTS_VIEW_ACTION_ID => Command::SetResultsView { field: text_or("field", ""), value: text_or("value", "") },
            super::KEEP_RESULTS_RUN_ACTION_ID => Command::KeepResultsRun,
            super::DISCARD_RESULTS_RUNS_ACTION_ID => Command::DiscardResultsRuns,
            super::EXPORT_RESULTS_ACTION_ID => Command::ExportResults { format: text_or("format", "") },
            super::HIDE_ZONES_ACTION_ID => Command::HideZones,
            super::ISOLATE_ZONES_ACTION_ID => Command::IsolateZones,
            super::SHOW_ALL_ZONES_ACTION_ID => Command::ShowAllZones,
            super::VIEW_PLAN_ACTION_ID => Command::ViewPlan,
            super::VIEW_3D_ACTION_ID => Command::View3d,
            super::READ_WEATHER_STATION_ACTION_ID => Command::ReadWeatherStation,
            super::STORE_WEATHER_STATION_ACTION_ID => Command::StoreWeatherStation { windows: text_or("windows", ""), station: text_or("station", "") },
            super::OPEN_WEATHER_FILE_ACTION_ID => Command::OpenWeatherFile,
            super::SET_RESULT_PERIOD_ACTION_ID => Command::SetResultPeriod { period: u32_or("period", u32_or("value", 0)) },
            super::SET_UNIT_SYSTEM_ACTION_ID => Command::SetUnitSystem { system: text(args, "system").unwrap_or_else(|| text_or("value", "si")) },
            super::COPY_ZONES_ACTION_ID => Command::CopyZones { zone: u32_or("zone", 0), dx: f64_or("dx", 0.0), dy: f64_or("dy", 0.0), dz: f64_or("dz", 0.0) },
            super::ARRAY_ZONES_ACTION_ID => Command::ArrayZones { zone: u32_or("zone", 0), count: u32_or("count", 0), dx: f64_or("dx", 0.0), dy: f64_or("dy", 0.0), dz: f64_or("dz", 0.0) },
            super::MIRROR_ZONES_ACTION_ID => Command::MirrorZones { zone: u32_or("zone", 0), x1: f64_or("x1", f64::NAN), y1: f64_or("y1", f64::NAN), x2: f64_or("x2", f64::NAN), y2: f64_or("y2", f64::NAN), in_place: bool_or("inPlace", false) },
            super::ROTATE_ZONES_ACTION_ID => Command::RotateZones { zone: u32_or("zone", 0), degrees: f64_or("degrees", f64::NAN), x: number(args, "x"), y: number(args, "y"), in_place: bool_or("inPlace", false) },
            super::STACK_STOREYS_ACTION_ID => Command::StackStoreys { zone: u32_or("zone", 0), count: u32_or("count", 0), height: f64_or("height", 0.0) },
            super::APPLY_LIBRARY_BUNDLE_ACTION_ID => Command::ApplyLibraryBundle { bundle: text_or("bundle", ""), zones: text_or("zones", ""), language: text_or("language", "") },
            _ => return Err(unknown(action)),
        })
    }
}
//#endregion 🌉️ActionBridge

//#region 🔖️OpCodec
/// 🎯️ Handcrafted (P6: `#[derive(dsl::DslOps)]` emits `DslVariants` only — `OpText`/`OpBinary` are
/// handcrafted per artifact). Same shape as `📕️norm`'s `NormConfigMutation`/`🔱️trinity`'s
/// `TrinityJackCommand`.
impl protocol::OpText for EnergyModelEditorCommand {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_dsl_record::variants_text::parse_op(line)
    }
    fn print_op(&self) -> String {
        semio_framework_dsl_record::variants_text::print_op(self)
    }
}

impl protocol::OpBinary for EnergyModelEditorCommand {
    /// 🪪️ The exact manifest ids this typed command schema owns — the left-hand side of
    /// `validate_tool_job_rows`' `expected = TOOL_JOB_IDS ∩ migrated` set equality. Omitting it
    /// silently falls back to the trait default `["typed-command"]`, which makes `expected` empty
    /// and rejects every proof row this editor declares.
    const TOOL_JOB_IDS: &'static [&'static str] = ENERGY_MODEL_RETAINED_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(k, _)| *k == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: format!("keyword {keyword:?} is not a declared variant") })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut out = Vec::with_capacity(body.len() + 3);
        out.push(OP_BINARY_FORMAT);
        store::pack_rt::write_varint_u64(&mut out, ordinal as u64);
        out.extend_from_slice(&body);
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        let format = reader.read_u8()?;
        if format != OP_BINARY_FORMAT {
            return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: format!("unsupported op format {format}") });
        }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: format!("ordinal {ordinal} out of range for {} declared variants", variants.len()) })?;
        let spec = (spec_fn.ordinary)();
        let body = &bytes[reader.position()..];
        let (record, _report) = store::pack_rt::decode_record_body(body, &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }
}
//#endregion 🔖️OpCodec
//#endregion 🔖️Command

//#region 🔖️UiHelpers
/// 🎛️ The controller id every panel row and inspector control mints its action under — the canonical
/// surface id of this editor (`semio_framework::surface_app_id(MODEL_DIALECT, AppRole::Editor)`),
/// the same spelling `bounded_first_step_tool_proofs!` declares above.
pub const ENERGY_MODEL_EDITOR_CONTROLLER_ID: &str = "s.energy.model@1/*#editor";

/// 🚪️ Admits resolved energy text into the semantic UI contract.
pub fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin_ownership::sdk_fault::PluginAssemblyError::new("ui.fixed-capacity", "energy UI label admission failed"))
}

/// 🔽️ Mints one energy-editor action for a panel row or an inspector control binding.
pub fn energy_model_action(action: &str, args: Option<semio_ui_contract::UiValue>) -> UiAssemblyResult<(semio_ui_contract::ActionId, Option<semio_ui_contract::UiValue>)> {
    semio_plugin_window_kits::ActionFactory::new(ENERGY_MODEL_EDITOR_CONTROLLER_ID).action(action, args)
}

/// 🌀️ Wire spelling of a [`SurfaceClass`] — the inverse of [`surface_class_from_id`], so the
/// inspector's class select offers exactly the vocabulary `create-surface`/`set-surface-property`
/// accept.
pub fn surface_class_id(class: SurfaceClass) -> &'static str {
    match class {
        SurfaceClass::ExteriorWall => "exteriorWall",
        SurfaceClass::InteriorWall => "interiorWall",
        SurfaceClass::Roof => "roof",
        SurfaceClass::Ceiling => "ceiling",
        SurfaceClass::Floor => "floor",
        SurfaceClass::Interzone => "interzone",
        SurfaceClass::Adiabatic => "adiabatic",
        SurfaceClass::Ground => "ground",
    }
}

/// 👆️ Every surface class, in declaration order — the inspector's class select.
pub const SURFACE_CLASS_IDS: &[&str] = &["exteriorWall", "interiorWall", "roof", "ceiling", "floor", "interzone", "adiabatic", "ground"];

/// 🚧️ Wire spelling of an [`crate::model::OutsideBoundaryKind`].
pub fn outside_boundary_kind_id(kind: crate::model::OutsideBoundaryKind) -> &'static str {
    use crate::model::OutsideBoundaryKind as Kind;
    match kind {
        Kind::OutdoorAir => "outdoorAir",
        Kind::Ground => "ground",
        Kind::OtherSideTemperature => "otherSideTemperature",
        Kind::Adiabatic => "adiabatic",
        Kind::Interzone => "interzone",
    }
}

/// 🌁️ Every boundary kind, in declaration order — the inspector's boundary select.
pub const OUTSIDE_BOUNDARY_KIND_IDS: &[&str] = &["outdoorAir", "ground", "otherSideTemperature", "adiabatic", "interzone"];
//#endregion 🔖️UiHelpers

//#region 🆔️KindIds
/// 🧩️ Wire spelling of a [`crate::model::GasKind`] — camelCase, like every other enum this editor
/// carries over the action bus.
pub fn gas_kind_id(gas: crate::model::GasKind) -> &'static str {
    use crate::model::GasKind as Kind;
    match gas {
        Kind::Air => "air",
        Kind::Argon => "argon",
        Kind::Krypton => "krypton",
        Kind::Xenon => "xenon",
    }
}

/// 🪣️ Every fill gas, in declaration order — the inspector's gas select.
pub const GAS_KIND_IDS: &[&str] = &["air", "argon", "krypton", "xenon"];

/// 🔢️ Wire spelling of a [`crate::model::SurfaceRoughness`] — camelCase, like every other enum this
/// editor carries over the action bus.
pub fn surface_roughness_id(roughness: crate::model::SurfaceRoughness) -> &'static str {
    use crate::model::SurfaceRoughness as Kind;
    match roughness {
        Kind::VeryRough => "veryRough",
        Kind::Rough => "rough",
        Kind::MediumRough => "mediumRough",
        Kind::MediumSmooth => "mediumSmooth",
        Kind::Smooth => "smooth",
        Kind::VerySmooth => "verySmooth",
    }
}

/// 🌂️ Every roughness class, in declaration order — the inspector's roughness select.
pub const SURFACE_ROUGHNESS_IDS: &[&str] = &["veryRough", "rough", "mediumRough", "mediumSmooth", "smooth", "verySmooth"];
//#endregion 🆔️KindIds

//#region 🔍️InspectorActions
/// 🎬️ One inspector-dispatchable verb, declared as a command of the artifact rather than as an action of a window kind: it affects the whole artifact, so every window and panel reaches it.
fn inspector_action(id: &str, en: &str, de: &str, args: Vec<semio_framework::ActionArgDef>) -> semio_framework::CommandDefinition {
    semio_framework::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", semio_framework::ActionKind::Mutation).with_args(args)
}

/// 📤️ The export verbs as commands of the artifact.
pub fn transfer_command_definitions() -> Vec<semio_framework::CommandDefinition> {
    use semio_framework::ActionArgDef as Arg;
    let format = |formats: &[(&str, &str, &str)]| {
        vec![Arg::select("format", LocalizedLabel::native("File format", "Dateiformat"), formats.iter().map(|(id, _, label)| semio_framework::ActionArgOption { value: (*id).to_string(), label: LocalizedLabel::native(label, label) }).collect()).required()]
    };
    vec![
        semio_framework::CommandDefinition::bounded_catalog(EXPORT_MODEL_ACTION_ID, LocalizedLabel::native("Export model", "Modell exportieren"), "document", semio_framework::ActionKind::View)
            .with_args(format(MODEL_EXPORT_FORMATS))
            .describe(LocalizedLabel::native(
                "Downloads the energy model as an SVG elevation, IDF, epJSON, JSON, DSL text or ZIP file and names what the chosen format does not keep.",
                "Lädt das Energiemodell als SVG-Ansicht, IDF-, epJSON-, JSON-, DSL-Text- oder ZIP-Datei herunter und nennt, was das gewählte Format nicht behält.",
            )),
        semio_framework::CommandDefinition::bounded_catalog(EXPORT_SURFACE_RESULTS_ACTION_ID, LocalizedLabel::native("Export surface results", "Flächenergebnisse exportieren"), "document", semio_framework::ActionKind::View)
            .with_args(format(RESULT_EXPORT_FORMATS))
            .describe(LocalizedLabel::native(
                "Downloads the surface energy results of the current simulation run as a CSV or XLSX file; refused while there is no run.",
                "Lädt die Flächen-Energieergebnisse des aktuellen Simulationslaufs als CSV- oder XLSX-Datei herunter; ohne Lauf abgelehnt.",
            )),
    ]
}

/// 🗂️ Every verb the inspection panel can dispatch, in one place, as commands of the artifact.
pub fn inspector_action_definitions() -> Vec<semio_framework::CommandDefinition> {
    use semio_framework::ActionArgDef as Arg;
    let property = || Arg::text("property", LocalizedLabel::native("Property", "Eigenschaft")).required();
    let text_value = || Arg::text("value", LocalizedLabel::native("Value", "Wert")).required();
    let mut actions = vec![
        inspector_action(SELECT_WEATHER_FILE_ACTION_ID,"Select weather artifact","Wetterartefakt auswählen",vec![Arg::text("value",LocalizedLabel::native("EPW artifact address","EPW-Artefaktadresse")).required()])
            .describe(LocalizedLabel::native(
                "Binds the weather artifact at the given EPW artifact address to this energy model, so simulations read its climate data.",
                "Bindet das Wetterartefakt unter der angegebenen EPW-Artefaktadresse an dieses Energiemodell, damit Simulationen seine Klimadaten lesen.",
            )),
        inspector_action(CLEAR_WEATHER_FILE_ACTION_ID,"Clear weather artifact","Wetterartefakt lösen",Vec::new())
            .destructive()
            .describe(LocalizedLabel::native(
                "Removes the weather artifact binding from this energy model, so simulations no longer read external climate data.",
                "Löst die Bindung des Wetterartefakts von diesem Energiemodell, damit Simulationen keine externen Klimadaten mehr lesen.",
            )),
        inspector_action(
            SET_SURFACE_PROPERTY_ACTION_ID,
            "Set surface property",
            "Flächeneigenschaft setzen",
            vec![
                Arg::number("surface", LocalizedLabel::native("Surface id", "Flächen-Id")).required(),
                property(),
                text_value(),
                Arg::number("partnerSurface", LocalizedLabel::native("Interzone partner surface", "Nachbarfläche")),
            ],
        ),
        inspector_action(
            SET_FENESTRATION_PROPERTY_ACTION_ID,
            "Set window property",
            "Fenstereigenschaft setzen",
            vec![Arg::number("fenestration", LocalizedLabel::native("Window id", "Fenster-Id")).required(), property(), text_value()],
        ),
        inspector_action(SET_ZONE_PROPERTY_ACTION_ID, "Set zone property", "Zoneneigenschaft setzen", vec![Arg::number("zone", LocalizedLabel::native("Zone id", "Zonen-Id")).required(), property(), text_value()]),
        inspector_action(
            SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID,
            "Set glazing material property",
            "Verglasungsmaterial-Eigenschaft setzen",
            vec![Arg::number("material", LocalizedLabel::native("Glazing material id", "Verglasungsmaterial-Id")).required(), property(), text_value()],
        ),
        inspector_action(SET_LOAD_PROPERTY_ACTION_ID, "Set load property", "Lasteigenschaft setzen", vec![Arg::number("load", LocalizedLabel::native("Load id", "Last-Id")).required(), property(), text_value()]),
        inspector_action(SET_SHADING_PROPERTY_ACTION_ID, "Set shading property", "Verschattungseigenschaft setzen", vec![Arg::number("shading", LocalizedLabel::native("Shading surface id", "Verschattungsflächen-Id")).required(), property(), text_value()]),
        inspector_action(SET_HVAC_PROPERTY_ACTION_ID, "Set HVAC property", "HLK-Eigenschaft setzen", vec![Arg::number("system", LocalizedLabel::native("System id", "System-Id")).required(), property(), text_value()]),
        inspector_action(SET_SPACE_PROPERTY_ACTION_ID, "Set space property", "Raumeigenschaft setzen", vec![Arg::number("space", LocalizedLabel::native("Space id", "Raum-Id")).required(), property(), text_value()]),
        inspector_action(
            SET_GAS_MATERIAL_PROPERTY_ACTION_ID,
            "Set gas gap property",
            "Gasfüllungs-Eigenschaft setzen",
            vec![Arg::number("material", LocalizedLabel::native("Gas gap id", "Gasfüllungs-Id")).required(), property(), text_value()],
        ),
        inspector_action(
            SET_MATERIAL_PROPERTY_ACTION_ID,
            "Set material property",
            "Materialeigenschaft setzen",
            vec![Arg::number("material", LocalizedLabel::native("Material id", "Material-Id")).required(), property(), text_value()],
        ),
        inspector_action(
            SET_THERMOSTAT_SETPOINTS_ACTION_ID,
            "Set thermostat setpoints",
            "Thermostat-Sollwerte setzen",
            vec![
                Arg::number("thermostat", LocalizedLabel::native("Thermostat id", "Thermostat-Id")).required(),
                Arg::number("zone", LocalizedLabel::native("Thermal zone", "Thermische Zone")).required(),
                Arg::number("heatingSchedule", LocalizedLabel::native("Heating setpoint schedule", "Heiz-Sollwertprofil")).required(),
                Arg::number("coolingSchedule", LocalizedLabel::native("Cooling setpoint schedule", "Kühl-Sollwertprofil")).required(),
                Arg::number("heatingThrottleRangeK", LocalizedLabel::native("Heating throttle range (K)", "Heiz-Regelbereich (K)")),
                Arg::number("coolingThrottleRangeK", LocalizedLabel::native("Cooling throttle range (K)", "Kühl-Regelbereich (K)")),
            ],
        ),
        inspector_action(
            SET_SITE_ACTION_ID,
            "Set site",
            "Standort setzen",
            vec![
                Arg::slider("latitudeDeg", LocalizedLabel::native("Latitude (°)", "Breitengrad (°)"), -90.0, 90.0),
                Arg::slider("longitudeDeg", LocalizedLabel::native("Longitude (°)", "Längengrad (°)"), -180.0, 180.0),
                Arg::number("elevationM", LocalizedLabel::native("Elevation (m)", "Höhe (m)")),
                Arg::number("timeZoneHours", LocalizedLabel::native("Time zone (h)", "Zeitzone (h)")),
                Arg::number("northAxisDeg", LocalizedLabel::native("North axis (°)", "Nordachse (°)")),
            ],
        ),
        inspector_action(DELETE_ZONE_ACTION_ID, "Delete zone", "Zone löschen", vec![Arg::number("zone", LocalizedLabel::native("Zone id", "Zonen-Id")).required()]),
        inspector_action(DELETE_SURFACE_ACTION_ID, "Delete surface", "Fläche löschen", vec![Arg::number("surface", LocalizedLabel::native("Surface id", "Flächen-Id")).required()]),
        inspector_action(
            SET_CONSTRUCTION_PROPERTY_ACTION_ID,
            "Set construction property",
            "Konstruktionseigenschaft setzen",
            vec![Arg::number("construction", LocalizedLabel::native("Construction id", "Konstruktions-Id")).required(), property(), text_value()],
        ),
        inspector_action(
            CREATE_ENTITY_ACTION_ID,
            "Add entity",
            "Eintrag anlegen",
            vec![Arg::text("family", LocalizedLabel::native("Kind", "Art")).required(), Arg::text("name", LocalizedLabel::native("Name", "Name")), Arg::text("parent", LocalizedLabel::native("Belongs to (id)", "Gehört zu (ID)"))],
        ),
        inspector_action(DELETE_ENTITY_ACTION_ID, "Delete entity", "Eintrag löschen", vec![Arg::text("target", LocalizedLabel::native("Entity id", "Eintrags-ID")).required()]).destructive(),
        inspector_action(
            SET_ENTITY_FIELD_ACTION_ID,
            "Set entity field",
            "Eintragsfeld setzen",
            vec![Arg::text("target", LocalizedLabel::native("Entity id", "Eintrags-ID")).required(), Arg::text("field", LocalizedLabel::native("Field", "Feld")).required(), text_value()],
        ),
        inspector_action(
            INSERT_LIBRARY_ITEM_ACTION_ID,
            "Insert from library",
            "Aus der Bibliothek einfügen",
            vec![Arg::text("item", LocalizedLabel::native("Library entry", "Bibliothekseintrag")).required(), Arg::text("parent", LocalizedLabel::native("Zone id", "Zonen-ID")), Arg::text("language", LocalizedLabel::native("Language of new names", "Sprache neuer Namen")).required()],
        ),
        inspector_action(
            APPLY_LIBRARY_BUNDLE_ACTION_ID,
            "Apply library bundle",
            "Bibliothekspaket anwenden",
            vec![Arg::text("bundle", LocalizedLabel::native("Bundle", "Paket")).required(), Arg::text("zones", LocalizedLabel::native("Zone ids", "Zonen-IDs")), Arg::text("language", LocalizedLabel::native("Language of new names", "Sprache neuer Namen")).required()],
        ),
    ];
    actions.extend(native_mutation_actions());
    actions
}

//#endregion 🔍️InspectorActions

#[path = "📏️display-units/🦀️.rs"]
pub mod display_units;

#[path = "💬️descriptions/🦀️.rs"]
mod mutation_descriptions;

/// 🧬️ Each native mutation receives one precise schema-derived action form and one retained tool identity.
pub fn native_mutation_actions() -> Vec<semio_framework::CommandDefinition> {
    use protocol::Mutation;
    use semio_s_artifact_energy_model_mutations::EnergyModelMutation;
    use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;
    use semio_framework::{ActionArgDef, ArgSchema};
    let schemas = <EnergyModelMutation as Mutation<EnergyModelSnapshot>>::INPUT_SCHEMAS;
    let documents = <EnergyModelMutation as Mutation<EnergyModelSnapshot>>::INPUT_SCHEMA_DOCUMENTS;
    let resolver = |id: &str| documents.iter().flat_map(|row| row.iter()).find_map(|document| {
        let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(document, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
        (value.get("$id").and_then(semio_framework_value::DslValue::as_str) == Some(id)).then_some(value)
    }).or_else(|| semio_framework_manifest_mutation_inputs::registered_input_schema_document(id));
    fn schema_keys(schema: &mut ArgSchema) {
        match schema {
            ArgSchema::Object { fields } => action_keys(fields),
            ArgSchema::Array { items, .. } => schema_keys(items),
            _ => {}
        }
    }
    fn action_keys(fields: &mut [ActionArgDef]) {
        for field in fields {
            field.id = field.id.rsplit('/').next().unwrap_or(&field.id).replace("~1", "/").replace("~0", "~");
            schema_keys(&mut field.schema);
        }
    }
    ENERGY_MODEL_NATIVE_DESCRIPTORS.iter().zip(schemas).map(|(descriptor, schema)| {
        let mut fields = semio_framework_manifest_mutation_inputs::mutation_input_defs(schema, &resolver).unwrap_or_else(|error| panic!("{} input schema refused: {error:?}", descriptor.semantic_kind));
        action_keys(&mut fields);
        let mut action = inspector_action(descriptor.aggregate_variant, descriptor.display_name, descriptor.display_name, fields);
        let verb = match descriptor.semantic_kind.split('-').next().unwrap_or("") {
            "create" => "Erstellen", "delete" | "remove" => "Entfernen", "change" => "Ändern", "rename" => "Umbenennen", "replace" => "Ersetzen", "add" => "Hinzufügen", "insert" => "Einfügen", "reorder" => "Neu ordnen", "bind" => "Zuordnen", "clear" => "Löschen", _ => "Bearbeiten",
        };
        let entity = [
            ("fault", "Fehler"), ("daily-schedule", "Tagesprofil"), ("setpoint-manager", "Sollwertmanager"), ("infiltration", "Infiltration"), ("fenestration", "Fenster"), ("annual-schedule", "Jahresprofil"), ("weekly-schedule", "Wochenprofil"), ("lighting-gain", "Beleuchtungslast"), ("sizing-object", "Auslegungsobjekt"), ("room-air-model", "Raumluftmodell"), ("constant-schedule", "Konstantes Profil"), ("plant-loop", "Anlagenkreislauf"), ("shw-system", "Warmwassersystem"), ("battery", "Batterie"), ("refrigeration-system", "Kältesystem"), ("ideal-loads-system", "Ideales Lastsystem"), ("outdoor-air-system", "Außenluftsystem"), ("mechanical-ventilation", "Mechanische Lüftung"), ("electrical-load-center", "Elektrische Lastzentrale"), ("water-system", "Wassersystem"), ("equipment-gain", "Gerätelast"), ("air-loop", "Luftkreislauf"), ("time-series-schedule", "Zeitreihenprofil"), ("daylight-zone", "Tageslichtzone"), ("humidistat", "Feuchteregler"), ("surface", "Fläche"), ("glazing-material", "Verglasungsmaterial"), ("gas-material", "Gaszwischenraum"), ("material", "Material"), ("thermostat", "Thermostat"), ("shading-surface", "Verschattungsfläche"), ("thermal-enclosure", "Thermische Hülle"), ("pv-system", "PV-System"), ("solar-thermal-system", "Solarthermieanlage"), ("people-gain", "Personenlast"), ("zone-equipment", "Zonenausstattung"), ("zone", "Zone"), ("construction", "Konstruktion"), ("space", "Raum"), ("space-list", "Raumliste"), ("ground", "Erdboden"), ("site", "Standort"), ("run", "Simulationszeitraum"), ("airflow-network", "Luftströmungsnetz"), ("output-variable", "Ausgabegröße"), ("model", "Energiemodell"),
        ].into_iter().filter(|(kind, _)| descriptor.semantic_kind.contains(kind)).max_by_key(|(kind, _)| kind.len()).map_or("Energiemodell", |(_, label)| label);
        action.label = LocalizedLabel::from_fn(|terminology, locale| {
            if locale == semio_ui_locale::Locale::De {
                let field = action.args.iter().find(|field| field.id != "id" && field.id != "index").map(|field| field.label.resolve(terminology, locale));
                field.map_or_else(|| format!("{verb} · {entity}"), |field| format!("{verb} · {entity} · {field}"))
            } else { descriptor.display_name.to_string() }
        });
        if descriptor.semantic_kind == "configure-air-system" {
            action.label = LocalizedLabel::native("Configure central air", "Zentrale Lüftung konfigurieren");
        }
        let description = mutation_descriptions::description(schema).map_or_else(|| LocalizedLabel::from_fn(|terminology, locale| format!("{}.", action.label.resolve(terminology, locale))), |(en, de)| LocalizedLabel::native(&en, &de));
        action = action.describe(description);
        action.category = "document".to_string();
        if ["delete-", "remove-", "replace-", "clear-"].iter().any(|verb| descriptor.semantic_kind.starts_with(verb)) { action = action.destructive(); }
        action
    }).collect()
}

#[path="🛬️action/🦀️.rs"]pub mod original_action;
impl original_action::EnergyOriginalCommand<semio_s_artifact_energy_model_mutations::EnergyModelMutation> for EnergyModelEditorCommand{
 fn descriptor(index:usize)->Option<(&'static str,&'static str,semio_s_artifact_energy_model_native_mutations_single::action::NativeActionFactory<semio_s_artifact_energy_model_mutations::EnergyModelMutation>)>{let descriptor=ENERGY_MODEL_NATIVE_DESCRIPTORS.get(index)?;let(action,factory)=semio_s_artifact_energy_model_mutations::EnergyModelMutation::ORIGINAL_ACTION_RECEIVERS.get(index)?;if *action!=descriptor.aggregate_variant{return None}Some((action,descriptor.semantic_kind,*factory))}
 fn from_original_mutation(kind:String,mutation:semio_s_artifact_energy_model_mutations::EnergyModelMutation)->Self{Self::ApplyNativeMutation{kind,mutation:Some(mutation)}}
 fn original_wire(&self)->semio_plugin_command::command_admission::original_typed_command::original_wire::ArtifactPreparedOperationSource<'_>{let(_,ordinal,spec)=semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_identity(self);semio_plugin_command::command_admission::original_typed_command::original_wire::ArtifactPreparedOperationSource::Pack{tag:ordinal as u64,body:self,spec}}
 const MAXIMUM_WIRE_BYTES:usize=262144;
 fn from_action(action:&str,args:&mut Option<semio_framework_value::DslValue>,fault:&mut Option<Fault>)->Result<Self,Fault>{if let Some(fault)=fault.take(){return Err(fault)}args_bridge::command_from_action(action,args.as_ref())}
}
impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for EnergyModelEditorCommand{
 fn projection_view(&self,path:&[usize])->Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>,semio_framework_value::ValueError>{semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_view(self,path)}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,semio_framework_value::ValueError>{semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_key(self,path,index)}
}
pub static ENERGY_ORIGINAL_ACTION_FACTORY:original_action::EnergyActionFactory<EnergyModelEditorCommand,semio_s_artifact_energy_model_mutations::EnergyModelMutation>=original_action::EnergyActionFactory::new();

#[cfg(test)]
#[test]
fn ip_entity_action_retains_text_and_exact_baseline_in_binary_command() {
    use protocol::OpBinary;
    use semio_framework_value::DslValue;
    let entries = [("field", "design_flow_m3_s"), ("held", "0.4444444408428"), ("id", "64"), ("original", "0.000123456789123"), ("unit", "airFlowHourly"), ("value", "1.25")];
    let args = DslValue::Object(entries.into_iter().map(|(key, value)| (key.into(), DslValue::String(value.into()))).collect());
    let command = args_bridge::command_from_action(SET_ENTITY_FIELD_ACTION_ID, Some(&args)).unwrap();
    let wire = command.encode_op().unwrap();
    assert_eq!(EnergyModelEditorCommand::decode_op(&wire).unwrap(), command);
    assert!(matches!(command, EnergyModelEditorCommand::SetEntityField { target, field, value, typed: Some(typed), held: Some(held), unit: Some(unit), original: Some(original) }
        if value == "2.1237634944" && target == "64" && field == "design_flow_m3_s" && typed == "1.25" && held == "0.4444444408428" && unit == "airFlowHourly" && original == "0.000123456789123"));
}
