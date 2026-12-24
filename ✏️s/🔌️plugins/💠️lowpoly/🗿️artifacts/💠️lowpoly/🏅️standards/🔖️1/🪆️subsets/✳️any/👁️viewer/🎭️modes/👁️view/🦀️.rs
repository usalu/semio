//! 👁️ Lowpoly viewer — the `view` mode: the Model stack and the object list, the read-only counterpart of the editor's modes.

use crate::modes::view::windows::model::DisplayMode;
use crate::modes::view::windows::objects;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Axis;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::WindowLayoutNode;

pub const LOWPOLY_VIEW_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::lowpoly::create_lowpoly_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: LOWPOLY_VIEW_MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The object list beside one stack with a tab per display mode.
pub fn layout() -> WindowLayout {
    let window = |id: &str| WindowLayoutNode::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None };
    let stack = |size: f64, children: Vec<WindowLayoutNode>| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children };
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![stack(0.75, DisplayMode::ALL.iter().map(|mode| window(mode.window_kind_id())).collect()), stack(0.25, vec![window(objects::WINDOW_KIND_ID)])] } }
}
//#endregion 🔖️Definition
