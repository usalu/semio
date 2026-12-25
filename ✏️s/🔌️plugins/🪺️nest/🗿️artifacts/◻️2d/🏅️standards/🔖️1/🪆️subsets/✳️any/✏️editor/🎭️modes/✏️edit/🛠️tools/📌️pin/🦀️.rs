//! 📌️ Pins placed copies so no run moves them.

use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "pin";

/// 🧱️ The toolbar entry.
pub fn definition() -> ToolDefinition {
    semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Pin", "Fixieren"), "pin"))
}
