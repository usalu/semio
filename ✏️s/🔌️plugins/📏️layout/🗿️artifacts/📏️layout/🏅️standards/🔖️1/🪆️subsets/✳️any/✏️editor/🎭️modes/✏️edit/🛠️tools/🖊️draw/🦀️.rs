//! 🖊️ Draw tools: one per built-in frame kind. A drag draws the frame between press and release, a click places it at its
//! default size; the canvas pointer commands run the gesture.

use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🪪️ `(tool id, frame kind, English, German, icon, key)` of every draw tool.
pub const DRAW_TOOLS: [(&str, &str, &str, &str, &str, &str); 3] = [
    ("drawRectangle", "rect", "Draw Rectangle", "Rechteck zeichnen", "square", "r"),
    ("drawText", "text", "Draw Text Frame", "Textrahmen zeichnen", "type", "shift+t"),
    ("drawImage", "image", "Draw Image Frame", "Bildrahmen zeichnen", "image", "i"),
];

/// 🔎️ The frame kind `tool_id` draws; `None` for every other tool.
pub fn kind_of(tool_id: &str) -> Option<&'static str> {
    DRAW_TOOLS.iter().find(|row| row.0 == tool_id).map(|row| row.1)
}

/// 🧱️ Stitched into the layout app manifest and listed in the edit mode.
pub fn definitions() -> [ToolDefinition; 3] {
    DRAW_TOOLS.map(|(id, _, en, de, icon, keys)| ToolDefinition { id: id.into(), label: LocalizedLabel::native(en, de), icon_id: icon.into(), keys: Some(keys.into()), run: None })
}
