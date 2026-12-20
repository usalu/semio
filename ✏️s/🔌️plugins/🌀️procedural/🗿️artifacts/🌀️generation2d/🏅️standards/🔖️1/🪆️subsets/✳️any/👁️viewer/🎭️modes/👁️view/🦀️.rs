//! 👁️ Generation2d viewer — the `view` mode: a single full-pane Preview window, the read-only
//! counterpart of the editor's two-window `edit` mode. Ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1 only requires a genuinely independent,
//! minimal viewer with ≥1 real window — a Generate-mode read-only twin is a follow-up, not a purity or
//! completeness requirement.

use crate::modes::view::windows::preview;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::ToolRef;
use semio_plugin::WindowLayout;
use semio_plugin::WindowLayoutNode;

pub const GENERATION2D_VIEW_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::generation2d::create_generation2d_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition {
        id: GENERATION2D_VIEW_MODE_VIEW.into(),
        label: LocalizedLabel::native("View", "Ansicht"),
        icon_id: "eye".into(),
        tools: vec![semio_framework_async::poll::resolve_ready(ToolRef::new(semio_s_artifact_procedural_2d_preview_eval::PREVIEW_EVAL_TOOL_ID))],
        layout_id: None,
        commands: Vec::new(),
    }
}

/// 🪟️ Single full-pane Preview window — the read-only viewer has no multi-window layout to allocate.
pub fn layout() -> WindowLayout {
    WindowLayout {
        root: WindowLayoutNode::Stack { size: None,
            active_window_id: None,
            children: vec![WindowLayoutNode::Window { window_kind_id: preview::WINDOW_KIND_ID.into(), title: Some("Preview".into()), instance_id: None, template_id: None, corner: None }],
        },
    }
}
//#endregion 🔖️Definition
