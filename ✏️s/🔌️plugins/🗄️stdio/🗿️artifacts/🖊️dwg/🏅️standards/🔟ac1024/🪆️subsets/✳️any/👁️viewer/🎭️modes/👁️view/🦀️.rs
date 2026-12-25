//! 👁️ DWG AC1024 viewer — the `view` mode: a single full-pane Main window.

use crate::viewer::dwg_ac1024::modes::view::windows::main;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::{Axis, WindowLayout};
use semio_plugin::WindowLayoutNode;

pub const DWG_AC1024_VIEW_MODE_ID: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by the surface root's `create_*_viewer`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: DWG_AC1024_VIEW_MODE_ID.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The canvas beside layers and measurements.
pub fn layout() -> WindowLayout {
    let stack = |size: f64, id: &str| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: vec![WindowLayoutNode::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None }] };
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![stack(0.8, main::WINDOW_KIND_ID), stack(0.2, main::LAYERS_WINDOW_KIND_ID)] } }
}
//#endregion 🔖️Definition
