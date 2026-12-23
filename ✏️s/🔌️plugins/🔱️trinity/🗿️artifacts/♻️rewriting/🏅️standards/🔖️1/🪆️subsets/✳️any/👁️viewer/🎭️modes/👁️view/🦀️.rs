//! ♻️ Trinity Rewriting viewer — the `view` mode: the rule drawn on its two sides and written out.

use crate::viewer::rewriting::modes::view::windows::rule;
use crate::viewer::rewriting::rule_canvas;
use semio_plugin::Axis;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::WindowLayoutNode;

pub const TRINITY_REWRITING_VIEW_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::rewriting::create_trinity_rewriting_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: TRINITY_REWRITING_VIEW_MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The two drawn sides of the rule above its readable form.
pub fn layout() -> WindowLayout {
    let stack = |id: &str, size| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: vec![WindowLayoutNode::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None }] };
    WindowLayout {
        root: WindowLayoutNode::Split {
            axis: Axis::Vertical,
            size: None,
            children: vec![WindowLayoutNode::Split { axis: Axis::Horizontal, size: Some(0.65), children: vec![stack(rule_canvas::WINDOW_LEFT, 0.5), stack(rule_canvas::WINDOW_RIGHT, 0.5)] }, stack(rule::WINDOW_KIND_ID, 0.35)],
        },
    }
}
//#endregion 🔖️Definition
