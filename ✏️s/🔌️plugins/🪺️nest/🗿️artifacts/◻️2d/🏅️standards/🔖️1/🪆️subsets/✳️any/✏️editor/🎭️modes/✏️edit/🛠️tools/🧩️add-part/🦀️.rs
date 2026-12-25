//! 🧩️ Declares a new part to nest.

use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "add-part";

/// 🧱️ The toolbar entry.
pub fn definition() -> ToolDefinition {
    semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Add Part", "Teil hinzufügen"), "puzzle"))
}
