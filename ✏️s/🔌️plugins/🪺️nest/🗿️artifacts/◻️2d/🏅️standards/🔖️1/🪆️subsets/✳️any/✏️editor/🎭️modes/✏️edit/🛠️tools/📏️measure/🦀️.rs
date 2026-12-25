//! 📏️ Measures the distance between two points of the layout.

use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "measure";

/// 🧱️ The toolbar entry.
pub fn definition() -> ToolDefinition {
    semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Measure", "Messen"), "ruler"))
}
