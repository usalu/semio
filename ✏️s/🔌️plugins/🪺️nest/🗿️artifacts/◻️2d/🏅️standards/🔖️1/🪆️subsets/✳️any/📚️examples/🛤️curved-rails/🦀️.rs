//! 🛤️ A bent target with two sizes of rail and pinned reference pieces.

use crate::schema::snapshot::Nest2dSnapshot;
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "curved-rails";
pub const ICON: &str = "ruler";
const DOCUMENT_JSON: &str = include_str!("🔣️.json");

pub fn label() -> LocalizedLabel { LocalizedLabel::native("Curved Rails", "Gebogene Schienen") }

/// 🛤️ The authored stock-independent rail plan.
pub fn document() -> Nest2dSnapshot {
    semio_framework_pack_json::from_json_str(DOCUMENT_JSON, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed example matches the schema")
}

pub fn source() -> ExampleSource { ExampleSource::new(ID, label(), pack::snapshot::ArtifactDsl::print_dsl(&document()), ICON) }

#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod tests;
