//! ✋️ Picks and transforms copies or resizes primitive targets with the gizmo.

use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "transform";

/// 🧱️ The toolbar entry.
pub fn definition() -> ToolDefinition {
    semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Move, Rotate and Resize", "Verschieben, Drehen und Größe ändern"), "mouse-pointer"))
}
