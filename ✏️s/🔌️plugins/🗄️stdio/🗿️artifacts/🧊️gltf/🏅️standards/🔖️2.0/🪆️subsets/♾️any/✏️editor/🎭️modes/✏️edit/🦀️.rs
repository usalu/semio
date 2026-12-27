//! ✏️ glTF editor — the `edit` mode: a single full-pane Main window.

use crate::editor::gltf::modes::edit::windows::main;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::{Axis, WindowLayout, WindowLayoutNode};

pub const GLTF_ANY_EDIT_MODE_ID: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by the surface root's `create_*_editor`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: GLTF_ANY_EDIT_MODE_ID.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ Outliner, viewport, then the inspector stacked with findings, details and source.
pub fn layout() -> WindowLayout {
    use semio_s_artifact_stdio_contract::editing::{SNAPSHOT_DETAILS_WINDOW_KIND_ID, SNAPSHOT_SOURCE_WINDOW_KIND_ID};
    let stack = |size, window_kind_ids: &[&str]| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: window_kind_ids.iter().map(|window_kind_id| WindowLayoutNode::Window { window_kind_id: (*window_kind_id).into(), title: None, instance_id: None, template_id: None, corner: None }).collect() };
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![stack(0.18, &[main::OUTLINER_KIND_ID]), stack(0.58, &[main::WINDOW_KIND_ID]), stack(0.24, &[main::INSPECTOR_KIND_ID, main::FINDINGS_KIND_ID, SNAPSHOT_DETAILS_WINDOW_KIND_ID, SNAPSHOT_SOURCE_WINDOW_KIND_ID])] } }
}
//#endregion 🔖️Definition
