//! ✏️ The `edit` mode: the 3D layout beside the parts, containers and report tables; a phone stacks the layout over them.

use crate::editor::nest3d::modes::edit::tools::{measure, nest, transform};
use crate::editor::nest3d::modes::edit::windows::{containers, layout as viewport, parts, report};
use semio_plugin::{create_default_layout, Axis, ModeDefinition, WindowLayout};
use semio_ui_locale::LocalizedLabel;

/// ✏️ The mode id.
pub const NEST_3D_EDIT_MODE_ID: &str = "edit";

/// 🧱️ The mode with every tool.
pub fn definition() -> ModeDefinition {
    ModeDefinition {
        id: NEST_3D_EDIT_MODE_ID.into(),
        label: LocalizedLabel::native("Edit", "Bearbeiten"),
        icon_id: "pencil".into(),
        tools: [nest::TOOL_ID, nest::FILL_TOOL_ID, transform::TOOL_ID, measure::TOOL_ID].map(Into::into).to_vec(),
        layout_id: None,
        commands: Vec::new(),
    }
}

/// 🪟️ Desktop: the layout takes the width, the tables sit beside it. Smaller screens follow the window order, layout first.
pub fn layout() -> WindowLayout {
    create_default_layout(
        &[viewport::WINDOW.into(), parts::WINDOW.into(), containers::WINDOW.into(), report::WINDOW.into()],
        Axis::Horizontal,
        Some(&[0.55, 0.15, 0.15, 0.15]),
        Some(&["Layout".into(), "Parts".into(), "Containers".into(), "Report".into()]),
    )
}
