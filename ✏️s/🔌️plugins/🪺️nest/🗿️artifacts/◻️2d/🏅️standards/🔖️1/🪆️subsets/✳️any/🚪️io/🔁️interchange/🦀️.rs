//! 🔁️ Interchange of `s.nest.nest2d`: SVG, DXF and CSV in and out, and the nesting report as JSON and text.
//! Every leaf is a pure function over the schema types; nothing here depends on a third-party library.

#[path = "⚠️error/🦀️.rs"]
pub mod error;
#[path = "📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "📰️xml/🦀️.rs"]
pub mod xml;
#[path = "🏷️fields/🦀️.rs"]
pub mod fields;
#[path = "🧱️assembly/🦀️.rs"]
pub mod assembly;
#[path = "🗺️layout/🦀️.rs"]
pub mod layout;
#[path = "📋️report/🦀️.rs"]
pub mod report;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
pub mod svg_import;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
pub mod dxf_import;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_import;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
pub mod svg_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
pub mod dxf_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod report_json;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
pub mod report_text;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
