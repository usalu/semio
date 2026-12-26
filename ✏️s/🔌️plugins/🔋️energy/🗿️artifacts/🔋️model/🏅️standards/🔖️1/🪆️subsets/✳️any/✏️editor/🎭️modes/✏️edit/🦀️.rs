//! ✏️ Energy model editor — the `edit` mode: the 3d model viewport on the left with the structure
//! tree, the zone table and the simulation window stacked in a right-hand column, and the energy
//! simulation tool whose run the framework drives. Nothing pane-specific lives here; each window and
//! tool binds its own definition/render in its own file.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_artifact_energy_model_editor_commands as editor_commands;
extern crate semio_s_artifact_energy_model_editor_config as editor_config;
extern crate semio_s_artifact_energy_model_editor_interaction as editor_interaction;
extern crate semio_s_artifact_energy_model_editor_results as editor_results;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_results as results;
extern crate semio_s_plugin_energy_engine_scene as scene;
extern crate semio_s_artifact_energy_model_session as session;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;
#[cfg(test)]
extern crate semio_s_plugin_energy_engine_geometry as geometry;




use crate::windows::{model as model_window, results as results_window, simulation, structure, zones};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::{WindowLayoutNode, Axis};

pub const ENERGY_MODEL_EDIT_MODE_ID: &str = "edit";

//#region 🪟️SharedWindowActions
/// 🪟️ The whole-artifact verbs a WINDOW renders but any window may have to dispatch — the simulation window's three
/// config/document verbs (its settings tree and the inspector's own result-field select both reach
/// `set-result-field`), the surface construction assignment and the creation verbs the app keybindings `mod+shift+n`/`mod+shift+s`
/// fire. They are commands of the artifact, like `semio_s_artifact_energy_model_editor_commands::inspector_action_definitions`, so no window has to own them.
pub fn window_shared_command_definitions() -> Vec<semio_plugin::CommandDefinition> {
    let mut commands = vec![simulation::settings_command(), simulation::result_field_command(), simulation::unit_system_command(), simulation::run_period_command(), structure::create_surface_command(), structure::assign_surface_construction_command(), zones::create_zone_command(), zones::rename_zone_command()];
    commands.extend(simulation::epw_binding::station_commands());
    commands.extend(model_window::actions::command_definitions());
    commands.extend(model_window::view::command_definitions());
    commands.extend(model_window::actions::arrange::command_definitions());
    commands
}
//#endregion 🪟️SharedWindowActions

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `crate::editor::model::create_energy_model_editor`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: ENERGY_MODEL_EDIT_MODE_ID.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: vec![tools::simulation::TOOL_ID.into()], layout_id: None, commands: Vec::new() }
}

/// 🪟️ One pane of the split layout: a stack holding a single window kind. `size` is the pane's share
/// of its own axis — the 3d viewport takes the bigger half of the row, the three data windows split
/// the right-hand column in equal thirds.
fn model_window_stack(window_kind_id: &str, title: &str, size: f64) -> WindowLayoutNode {
    WindowLayoutNode::Stack { size: Some(size),
        active_window_id: None,
        children: vec![WindowLayoutNode::Window { window_kind_id: window_kind_id.into(), title: Some(title.into()), instance_id: None, template_id: None, corner: None }],
    }
}

/// 🪟️ The 3d model viewport left (≈55 % of the row) with the results window as its second tab, the structure tree, the zone table and the
/// simulation window stacked in a right-hand column — geometry and data side by side, so an edit to
/// either is visible without switching windows. Every window kind named here is declared by
/// `create_energy_model_editor`; `try_build_definition` refuses a layout that names an undeclared one.
pub fn layout() -> WindowLayout {
    let data_column = WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(MODEL_DATA_COLUMN_SHARE),
        children: vec![
            model_window_stack(structure::WINDOW_KIND_ID, "Structure", 1.0 / 3.0),
            model_window_stack(zones::WINDOW_KIND_ID, "Zones", 1.0 / 3.0),
            model_window_stack(simulation::WINDOW_KIND_ID, "Energy simulation", 1.0 / 3.0),
        ],
    };
    let viewport = WindowLayoutNode::Stack {
        size: Some(MODEL_VIEWPORT_SHARE),
        active_window_id: None,
        children: [(model_window::WINDOW_KIND_ID, "Model"), (results_window::WINDOW_KIND_ID, "Results")].map(|(kind, title)| WindowLayoutNode::Window { window_kind_id: kind.into(), title: Some(title.into()), instance_id: None, template_id: None, corner: None }).into(),
    };
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![viewport, data_column] } }
}

/// 🪟️ The 3d viewport's share of the edit-mode row.
pub const MODEL_VIEWPORT_SHARE: f64 = 0.55;
/// 🪟️ The data column's share of the edit-mode row — the remainder, spelled so the two always sum to one.
pub const MODEL_DATA_COLUMN_SHARE: f64 = 1.0 - MODEL_VIEWPORT_SHARE;
//#endregion 🔖️Definition

//#region 🛠️Tools
#[path = "🛠️tools"] pub mod tools {
    #[path = "⚡️simulation/🦀️.rs"]
    pub mod simulation;
}
//#endregion 🛠️Tools

//#region 🪟️Windows
#[path = "🪟️windows"] pub mod windows {
    pub use semio_s_artifact_energy_model_editor_window_model as model;
    #[path = "⚡️simulation/🦀️.rs"]
    pub mod simulation;
    #[path = "🌳️structure/🦀️.rs"]
    pub mod structure;
    #[path = "📊️zones/🦀️.rs"]
    pub mod zones;
    pub use semio_s_artifact_energy_model_editor_window_results as results;
}
//#endregion 🪟️Windows
