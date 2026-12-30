//! ✏️ DWG AC1024 editor — the `edit` mode: the canvas beside layers, properties, sheets and the snapshot windows.

use crate::editor::dwg_ac1024::modes::edit::windows::main;
use crate::editor::dwg_ac1024::panels;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::{Axis, ModeDefinition, WindowLayout, WindowLayoutNode};
use semio_s_artifact_stdio_contract::editing;

pub const DWG_AC1024_EDIT_MODE_ID: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by the surface root's `create_*_editor`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: DWG_AC1024_EDIT_MODE_ID.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: crate::editor::dwg_ac1024::interaction::TOOLS.iter().copied().filter(|id| crate::editor::dwg_ac1024::commands::is_app_tool(id)).map(semio_plugin::ToolRef::from).collect(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ Canvas with a tabbed side stack.
pub fn layout() -> WindowLayout {
    let window = |id: &str| WindowLayoutNode::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None };
    let stack = |size: f64, ids: &[&str]| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: ids.iter().map(|id| window(id)).collect() };
    WindowLayout {
        root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![
            stack(0.74, &[main::WINDOW_KIND_ID]),
            stack(0.26, &[panels::PROPERTIES_WINDOW_KIND_ID, panels::LAYERS_WINDOW_KIND_ID, panels::DRAWING_WINDOW_KIND_ID, editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID]),
        ] },
    }
}
//#endregion 🔖️Definition
