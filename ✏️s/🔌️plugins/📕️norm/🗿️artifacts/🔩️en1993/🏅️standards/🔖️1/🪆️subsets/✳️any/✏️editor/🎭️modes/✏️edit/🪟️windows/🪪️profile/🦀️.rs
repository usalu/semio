//! 🪪️ EN 1993 signature window `profile`: the outline of the catalogue section of the member in focus with the class of every part and the catalogue picker; picking a section writes `sectionId` through `setField`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature;

//#region 🔖️Constants
pub const WINDOW_PROFILE: &str = "norm-en1993-profile";
pub const BODY_PROFILE: &str = "norm.en1993.play.profile";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["profile", "class"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1993_app`.
pub fn definition() -> WindowKindDefinition {
    signature::definition("profile", "Profile and section class", "Profil und Querschnittsklasse", BODY_PROFILE, "ruler")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the member `focus` names, else the first member.
pub fn render(document: &En1993Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = signature::member_of(document, focus) else { return signature::missing("The document has no steel member.", "Das Dokument enthält kein Stahlbauteil.", locale) };
    let shown = signature::entity_diagrams(document, report, &member.id, &member.id, KEYS);
    signature::body(BODY_PROFILE, ("Catalogue", "Katalog"), &signature::profile_gestures(document, member), &shown, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
