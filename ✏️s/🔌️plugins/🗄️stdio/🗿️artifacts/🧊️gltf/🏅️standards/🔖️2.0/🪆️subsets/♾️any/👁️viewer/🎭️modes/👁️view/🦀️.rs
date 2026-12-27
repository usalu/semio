//! 👁️ glTF viewer — the `view` mode: a single full-pane Main window.

use crate::viewer::gltf::modes::view::windows::main;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::{Axis, WindowLayoutNode};

pub const GLTF_ANY_VIEW_MODE_ID: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by the surface root's `create_*_viewer`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: GLTF_ANY_VIEW_MODE_ID.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ Outliner, viewport and findings side by side.
pub fn layout() -> WindowLayout {
    let stack = |size, window_kind_id: &str| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: vec![WindowLayoutNode::Window { window_kind_id: window_kind_id.into(), title: None, instance_id: None, template_id: None, corner: None }] };
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![stack(0.2, main::OUTLINER_KIND_ID), stack(0.58, main::WINDOW_KIND_ID), stack(0.22, main::FINDINGS_KIND_ID)] } }
}
//#endregion 🔖️Definition
