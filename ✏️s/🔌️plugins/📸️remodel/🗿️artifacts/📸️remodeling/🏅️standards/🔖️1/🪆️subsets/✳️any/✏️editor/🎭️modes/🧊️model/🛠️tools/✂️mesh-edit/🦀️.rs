//! ✂️ Model-mode tool — Mesh editing: one operation on the finished mesh as a mutating framework `ToolRun` with a preview,
//! progress, abort and one undoable finalize. The operation and its values live in the Model window config; the job is
//! supplied by the editor crate.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::mesh_edit_run::{mesh_edit_run_definition, MESH_EDIT_TOOL_ID};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;

//#region 🔖️Constants
pub const TOOL_ID: &str = MESH_EDIT_TOOL_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::remodeling::create_remodeling_app` and listed by the model mode.
pub fn definition() -> ToolDefinition {
    ToolDefinition { run: Some(mesh_edit_run_definition()), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Mesh editing", "Netzbearbeitung"), "remodeling-app")) }
}
//#endregion 🔖️Definition
