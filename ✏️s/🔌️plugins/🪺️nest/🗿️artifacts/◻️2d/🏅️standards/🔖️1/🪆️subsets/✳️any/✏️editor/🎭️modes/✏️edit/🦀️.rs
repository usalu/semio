//! ✏️ The `edit` mode: the canvas beside the parts, stock and report tables; a phone stacks the canvas over them.

use crate::editor::nest2d::modes::edit::tools::{add_part, add_stock, measure, nest, pin, transform};
use crate::editor::nest2d::modes::edit::windows::{layout as canvas, parts, report, stock};
use semio_plugin::{create_default_layout, Axis, ModeDefinition, WindowLayout};
use semio_ui_locale::LocalizedLabel;

/// ✏️ The mode id.
pub const NEST_2D_EDIT_MODE_ID: &str = "edit";

/// 🧱️ The mode with every tool.
pub fn definition() -> ModeDefinition {
    ModeDefinition {
        id: NEST_2D_EDIT_MODE_ID.into(),
        label: LocalizedLabel::native("Edit", "Bearbeiten"),
        icon_id: "pencil".into(),
        tools: [nest::TOOL_ID, nest::CURVE_FILL_TOOL_ID, nest::SHEET_FILL_TOOL_ID, transform::TOOL_ID, pin::TOOL_ID, add_part::TOOL_ID, add_stock::TOOL_ID, measure::TOOL_ID].map(Into::into).to_vec(),
        layout_id: None,
        commands: Vec::new(),
    }
}

/// 🪟️ Desktop: the canvas takes the width, the tables sit beside it. Smaller screens follow the window order, canvas first.
pub fn layout() -> WindowLayout {
    create_default_layout(
        &[canvas::WINDOW.into(), parts::WINDOW.into(), stock::WINDOW.into(), report::WINDOW.into()],
        Axis::Horizontal,
        Some(&[0.55, 0.15, 0.15, 0.15]),
        Some(&["Layout".into(), "Parts".into(), "Stock".into(), "Report".into()]),
    )
}
