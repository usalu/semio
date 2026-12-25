//! 🗄️ Example `cabinet-panels` — grained kitchen cabinet panels on guillotine-cut boards, with a reusable offcut.
//!
//! The committed `🔣️.json` beside this file is the one authority the Rust and TypeScript twins read.

use crate::schema::snapshot::Nest2dSnapshot;
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "cabinet-panels";
pub const ICON: &str = "cabinet";
const DOCUMENT_JSON: &str = include_str!("🔣️.json");

pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Cabinet Panels", "Schrankplatten")
}

/// 🗄️ The authored problem, every collection in ascending `id` order.
pub fn document() -> Nest2dSnapshot {
    semio_framework_pack_json::from_json_str(DOCUMENT_JSON, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed example matches the schema")
}

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), pack::snapshot::ArtifactDsl::print_dsl(&document()), ICON)
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
