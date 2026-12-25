//! ♻️ Trinity Rewriting editor — the `edit` mode: the two-row layout (both rule sides and the rule
//! text over Before, After and Parameters) stitching this app's seven modeless windows into the taxonomy's mode dir. The app
//! itself has no other mode; this is the only `ModeDefinition` `create_rewriting_app` registers.

use crate::editor::rewriting::ids::{TRINITY_REWRITING_PLAY_WINDOW_AFTER, TRINITY_REWRITING_PLAY_WINDOW_BEFORE, TRINITY_REWRITING_PLAY_WINDOW_EXPRESSION, TRINITY_REWRITING_PLAY_WINDOW_JACK, TRINITY_REWRITING_PLAY_WINDOW_LHS, TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS, TRINITY_REWRITING_PLAY_WINDOW_RHS};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::{WindowLayoutNode, Axis};

pub const TRINITY_REWRITING_MODE_EDIT: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::rewriting::create_rewriting_app`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: TRINITY_REWRITING_MODE_EDIT.into(), label: LocalizedLabel::native("Explore", "Erkunden"), icon_id: "focus".into(), tools: vec![::semio_framework_async::poll::resolve_ready(semio_plugin::ToolRef::new(crate::editor::rewriting::ids::TRINITY_REWRITING_PREVIEW_TOOL))], layout_id: None, commands: Vec::new() }
}

/// 🪟️ One place of the layout: a stack of window kinds, the first one in front.
fn window_stack(window_kind_ids: &[&str], size: f64) -> WindowLayoutNode {
    WindowLayoutNode::Stack { size: Some(size),
        active_window_id: None,
        children: window_kind_ids.iter().map(|id| WindowLayoutNode::Window { window_kind_id: (*id).into(), title: None, instance_id: None, template_id: None, corner: None }).collect(),
    }
}

/// 🪟️ The rule above, what it does below: both sides of the rule with its text, then the settings, the graph and the result.
pub fn layout() -> WindowLayout {
    WindowLayout {
        root: WindowLayoutNode::Split { axis: Axis::Vertical, size: None,
            children: vec![
                WindowLayoutNode::Split { axis: Axis::Horizontal, size: Some(0.45),
                    children: vec![window_stack(&[TRINITY_REWRITING_PLAY_WINDOW_LHS], 0.37), window_stack(&[TRINITY_REWRITING_PLAY_WINDOW_RHS], 0.37), window_stack(&[TRINITY_REWRITING_PLAY_WINDOW_JACK, TRINITY_REWRITING_PLAY_WINDOW_EXPRESSION], 0.26)],
                },
                WindowLayoutNode::Split { axis: Axis::Horizontal, size: Some(0.55),
                    children: vec![window_stack(&[TRINITY_REWRITING_PLAY_WINDOW_BEFORE], 0.37), window_stack(&[TRINITY_REWRITING_PLAY_WINDOW_AFTER], 0.37), window_stack(&[TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS], 0.26)],
                },
            ],
        },
    }
}
//#endregion 🔖️Definition
