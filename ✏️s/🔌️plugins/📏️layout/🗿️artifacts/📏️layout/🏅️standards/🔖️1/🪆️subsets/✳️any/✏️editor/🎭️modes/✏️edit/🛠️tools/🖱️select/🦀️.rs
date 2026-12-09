//! 🖱️ Select tool: the default pointer. Click and shift-click picking stay on the canvas pointer
//! commands; this tool does not arm the transform gumball.

use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;

pub const TOOL_ID: &str = "select";

/// 🧱️ Stitched into the layout app manifest.
pub fn definition() -> ToolDefinition {
    ToolDefinition { id: TOOL_ID.into(), label: LocalizedLabel::native("Select", "Auswählen"), icon_id: "mouse-pointer".into(), keys: Some("v".into()), run: None }
}
