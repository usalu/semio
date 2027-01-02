//! 🎛️ The retained command job: payload schema, extent, reduce and the bounded command work.

use super::*;
use super::model_window::actions as gestures;
#[path = "../🧮️native-extent/🦀️.rs"]
mod native_extent;
#[path = "📤️json/🦀️.rs"]
mod json;
use native_extent::native_tree_extent;

//#region 🧵️RetainedCommands
const ENERGY_MODEL_RETAINED_PAYLOAD_SCHEMA: &str = "energy.model.tool-command.v1";
pub(super) const ENERGY_MODEL_RETAINED_RAW_BYTES: usize = 262_144;
pub(super) const ENERGY_MODEL_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
/// 🧮️ One retained work item covers one whole-model edit.
pub(super) const ENERGY_MODEL_RETAINED_WORK_ITEMS: usize = 65_536;
/// 📏️ The nodes and text bytes of a document one command may read, about 1,400 furnished zones: an edit builds only the
/// branch it changes, so the bound guards against runaway documents and not against buildings.
pub(super) const ENERGY_MODEL_EXTENT_ITEMS: usize = 4_194_304;

pub(super) fn energy_model_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(ENERGY_MODEL_RETAINED_RAW_BYTES, ENERGY_MODEL_RETAINED_WORK_ITEMS, 128, ENERGY_MODEL_OUTPUT_BYTES, 7_500)
}

/// 🌦️ The retained station scan needs one full EPW line plus source and receipt headroom.
pub(super) fn energy_model_station_contract() -> ToolExecutionContract {
    ToolExecutionContract { max_work_units_per_step: 16_384, ..energy_model_contract() }
}

pub(super) fn energy_model_contract_for(tool: &str) -> ToolExecutionContract {
    if tool == crate::editor_commands::READ_WEATHER_STATION_ACTION_ID { energy_model_station_contract() } else { energy_model_contract() }
}

/// ⛔️ Refuses a first step whose document is larger than the declared retained extent, so an
/// oversized model is rejected at admission rather than truncated mid-edit.
pub(super) fn energy_model_extent(command: &EnergyModelEditorCommand, snapshot: &EnergyModelSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !ENERGY_MODEL_RETAINED_TOOL_IDS.contains(&command.action_id()) {
        return None;
    }
    match command {
        EnergyModelEditorCommand::ApplyNativeMutation { mutation, .. } => return mutation.as_ref().map(|_| 1),
        EnergyModelEditorCommand::ReadWeatherStation | EnergyModelEditorCommand::OpenWeatherFile | EnergyModelEditorCommand::StoreWeatherStation { .. } => return Some(1),
        _ => {}
    }
    let mut remaining = ENERGY_MODEL_EXTENT_ITEMS;
    native_tree_extent(&snapshot.model, &mut remaining, 0)?;
    Some(1)
}

#[allow(clippy::needless_pass_by_value)]
pub(super) fn energy_model_reduce(
    command: &EnergyModelEditorCommand,
    snapshot: &EnergyModelSnapshot,
    _config: &EnergyModelConfig,
    history: &HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<EnergyModelEditor>>>,
    operation: &AppOperationContext,
) -> Result<Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>, Fault> {
    if let Some(visibility) = visibility_emit(command, snapshot, interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice()), _context.and_then(|context| context.view_state.as_deref()), _context.and_then(|context| context.window_config.as_ref()).and_then(|config| config.get::<model_window::config::EnergyModelWindowConfigOwner>())) {
        return visibility;
    }
    if let Some(camera) = camera_emit(command, _context.and_then(|context| context.view_state.as_deref())) {
        return camera;
    }
    if let Some(results) = results_emit(command, _context.and_then(|context| context.original_tool_run()), _context.and_then(|context| context.view_state.as_deref()), _context.and_then(|context| context.window_config.as_ref()).and_then(|config| config.get::<results_window::config::EnergyResultsWindowConfigOwner>()), crate::editor_config::unit_system(_config)) {
        return results;
    }
    let selection = interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone()).with_original_tool_run(_context.and_then(|context| context.original_tool_run()));
    if arrange_reduce::handles(command) {
        return arrange_reduce::arrange_emit(command, &doc, selection, _context.and_then(|context| context.view_state.as_deref()));
    }
    if let Some(bundle) = bundle_emit(command, &doc, selection) {
        return bundle;
    }
    ensure_results_export_current(command, doc.original_tool_run().as_ref(), _config, Some(operation.canonical_base_revision)).map_err(|fault| localized(fault, _context.and_then(|context| context.view_state.as_deref()).map(|view| view.locale)))?;
    reduce_selected(command, &doc, _context.and_then(|context| context.view_state.as_deref()), selection)
}

pub(super) struct EnergyModelCommandJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl EnergyModelCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: ENERGY_MODEL_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_plugin::ToolJobFactory for EnergyModelCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<EnergyModelEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<EnergyModelEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        ENERGY_MODEL_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        energy_model_contract()
    }

    fn execution_contract_of(&self, key: &ToolFactoryKey) -> ToolExecutionContract {
        energy_model_contract_for(&key.tool_id)
    }

    semio_plugin_retained_command::retained_command_factory_admission!(maximum_raw_bytes: ENERGY_MODEL_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for EnergyModelCommandJobFactory {
    type Owner = EditorApp<EnergyModelEditor>;
    const TOOL_IDS: &'static [&'static str] = ENERGY_MODEL_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = ENERGY_MODEL_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &energy_publication_contracts();

}
//#endregion 🧵️RetainedCommands

/// 📬️ Authored and schema-derived native tools retain exact, compile-time publication authority.
const fn energy_publication_contracts() -> [ArtifactToolPublicationContract; ENERGY_MODEL_RETAINED_TOOL_IDS.len()] {
    let mut rows = [ArtifactToolPublicationContract { tool_id: "", lanes: &[ArtifactToolPublicationLane::Artifact] }; ENERGY_MODEL_RETAINED_TOOL_IDS.len()];
    let mut index = 0;
    while index < ENERGY_MODEL_RETAINED_TOOL_IDS.len() {
        let tool = ENERGY_MODEL_RETAINED_TOOL_IDS[index];
        rows[index].tool_id = tool;
        if tool_id_matches(tool, SET_ACTIVE_EXAMPLE_ACTION_ID) || tool_id_matches(tool, crate::editor_commands::EXPORT_MODEL_ACTION_ID) || tool_id_matches(tool, crate::editor_commands::EXPORT_SURFACE_RESULTS_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::HostOnly]; }
        if tool_id_matches(tool, simulation::SET_SETTINGS_ACTION_ID) || tool_id_matches(tool, simulation::SET_RESULT_FIELD_ACTION_ID) || tool_id_matches(tool, simulation::SET_UNIT_SYSTEM_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::Config]; }
        if tool_id_matches(tool, model_window::SET_CAMERA_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig]; }
        if tool_id_matches(tool, crate::editor_commands::HIDE_ZONES_ACTION_ID) || tool_id_matches(tool, crate::editor_commands::ISOLATE_ZONES_ACTION_ID) || tool_id_matches(tool, crate::editor_commands::SHOW_ALL_ZONES_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig]; }
        if tool_id_matches(tool, model_window::view::VIEW_PLAN_ACTION_ID) || tool_id_matches(tool, model_window::view::VIEW_3D_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig]; }
        if tool_id_matches(tool, crate::editor_commands::SELECT_WEATHER_FILE_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::EphemeralWrite]; }
        if tool_id_matches(tool, crate::editor_commands::READ_WEATHER_STATION_ACTION_ID) || tool_id_matches(tool, crate::editor_commands::STORE_WEATHER_STATION_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::EphemeralWrite]; }
        if tool_id_matches(tool, crate::editor_commands::OPEN_WEATHER_FILE_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::HostOnly]; }
        if tool_id_matches(tool, gestures::POINTER_DOWN_ACTION_ID) || tool_id_matches(tool, gestures::POINTER_UP_ACTION_ID) || tool_id_matches(tool, gestures::GESTURE_COMMIT_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient]; }
        if tool_id_matches(tool, gestures::POINTER_MOVE_ACTION_ID) || tool_id_matches(tool, gestures::GESTURE_POINT_ACTION_ID) || tool_id_matches(tool, gestures::GESTURE_CANCEL_ACTION_ID) || tool_id_matches(tool, gestures::SET_DRAW_HEIGHT_ACTION_ID) || tool_id_matches(tool, gestures::SET_RESULT_PERIOD_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowTransient]; }
        if tool_id_matches(tool, results_window::SET_VIEW_ACTION_ID) || tool_id_matches(tool, results_window::KEEP_RUN_ACTION_ID) || tool_id_matches(tool, results_window::DISCARD_RUNS_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::WindowConfig]; }
        if tool_id_matches(tool, results_window::EXPORT_ACTION_ID) { rows[index].lanes = &[ArtifactToolPublicationLane::HostOnly]; }
        index += 1;
    }
    rows
}

const fn tool_id_matches(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() { return false; }
    let mut index = 0;
    while index < left.len() { if left[index] != right[index] { return false; } index += 1; }
    true
}

#[path="🧬️original/🦀️.rs"]mod original;
pub(crate)use original::EnergyModelCommandWork;

#[cfg(test)]
#[path = "🌧️station-contract-test.rs"]
mod station_contract_tests;
