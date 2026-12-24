//! 👁️ CAD viewer — the `view` mode: the read-only counterpart of the editor's quad `edit` mode, one window per pane.

use crate::modes::view::windows::{building, energy, shape, structure_classic};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Axis;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::WindowLayoutNode;

pub const CAD_VIEW_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::cad::create_cad_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: CAD_VIEW_MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The editor's quadrants: shape over building on the left, energy over structure on the right.
pub fn layout() -> WindowLayout {
    let window = |id: &str| WindowLayoutNode::Stack { size: Some(0.5), active_window_id: None, children: vec![WindowLayoutNode::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None }] };
    let column = |top: &str, bottom: &str| WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.5), children: vec![window(top), window(bottom)] };
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![column(shape::WINDOW_KIND_ID, building::WINDOW_KIND_ID), column(energy::WINDOW_KIND_ID, structure_classic::WINDOW_KIND_ID)] } }
}
//#endregion 🔖️Definition
