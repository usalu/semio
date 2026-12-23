//! 📜️ Trinity Rewriting viewer — the Rule window: the readable form of the rule, on the framework's `TextWindowKit`. It imports
//! nothing from the editor surface.

use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_plugin::WindowKindDefinition;
// 🚧️ SDK GAP: `TextWindowKit`/`TextView`/`WindowKit` (contract §2.6) are not yet in
// `semio_plugin`'s curated crate-root re-export list (`🔌️plugin/🦀️.rs`) — the
// whole `//#region 🔖️WindowKits` region lives inside `pub mod app`, same gap category as
// `InteractionView`. Not fixable here (`🧰️framework/**` is outside this packet's lease); flagged in
// this packet's notes file for W1-A.
use semio_plugin::app::{TextView, TextWindowKit, WindowKit};

//#region 🔖️Definition
pub const WINDOW_KIND_ID: &str = TextWindowKit::KIND_ID;
pub const BODY_KEY: &str = TextWindowKit::KIND_ID;

/// 🧱️ Stitched into the viewer manifest by `crate::viewer::rewriting::create_trinity_rewriting_viewer` —
/// the read-only variant (`TextWindowKit::window_kind`, no `replace-text` action).
pub fn definition() -> WindowKindDefinition {
    TextWindowKit::window_kind()
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ The readable form of the rule.
pub fn render(document: &RewritingSnapshot, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    TextWindowKit::render(&TextView { text: semio_s_artifact_trinity_rewriting_inferences::rule_text(&document.rule), language: Some("jack".into()) }, locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
