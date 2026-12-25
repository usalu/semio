//! ✋️ Picks, moves and rotates copies with the gizmo.

use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "transform";

/// 🧱️ The toolbar entry.
pub fn definition() -> ToolDefinition {
    semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Move and Rotate", "Verschieben und Drehen"), "mouse-pointer"))
}
