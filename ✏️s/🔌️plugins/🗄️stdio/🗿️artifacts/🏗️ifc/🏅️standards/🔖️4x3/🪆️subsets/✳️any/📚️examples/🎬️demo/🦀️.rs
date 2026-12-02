//! 🏗️ A small IFC4x3 wall with an extruded solid.

use semio_plugin::{ArtifactEditor, ExampleSource};
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "demo";
pub const EXCHANGE_TEXT: &str = include_str!("🏗️.ifc");

fn document() -> String {
    let snapshot = crate::editor::Ifc4x3AnyEditor::decode_natural_file(EXCHANGE_TEXT.as_bytes()).expect("authored IFC4x3 example");
    semio_framework_pack_json::to_json_string(&snapshot)
}

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, LocalizedLabel::native("Demo", "Demo"), document(), "file")
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
