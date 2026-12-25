//! 👁️ The `view` mode: the layout beside the report; a phone stacks them.

#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🗺️layout/🦀️.rs"]
    pub mod layout;
    #[path = "🪟️windows/📊️report/🦀️.rs"]
    pub mod report;
}

use semio_plugin::{create_default_layout, Axis, ModeDefinition, WindowLayout};
use semio_ui_locale::LocalizedLabel;

/// 👁️ The mode id.
pub const NEST_2D_VIEW_MODE_ID: &str = "view";

/// 🧱️ The mode.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: NEST_2D_VIEW_MODE_ID.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ Layout first, report beside it.
pub fn layout() -> WindowLayout {
    create_default_layout(&[windows::layout::WINDOW.into(), windows::report::WINDOW.into()], Axis::Horizontal, Some(&[0.7, 0.3]), Some(&["Layout".into(), "Report".into()]))
}
