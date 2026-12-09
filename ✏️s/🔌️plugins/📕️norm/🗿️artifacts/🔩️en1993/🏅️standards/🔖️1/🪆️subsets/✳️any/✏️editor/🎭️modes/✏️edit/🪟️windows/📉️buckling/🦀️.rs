//! 📉️ EN 1993 signature window `buckling`: the buckling curves a₀ to d with the χ point of the member in focus about both axes; the markers drag the buckling lengths and the length factors 0.5, 0.7, 1.0 and 2.0 write them through `setField`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature;

//#region 🔖️Constants
pub const WINDOW_BUCKLING: &str = "norm-en1993-buckling";
pub const BODY_BUCKLING: &str = "norm.en1993.play.buckling";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["buckling"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1993_app`.
pub fn definition() -> WindowKindDefinition {
    signature::definition("buckling", "Buckling curve", "Knicklinie", BODY_BUCKLING, "chart-line")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the member `focus` names, else the first member.
pub fn render(document: &En1993Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = signature::member_of(document, focus) else { return signature::missing("The document has no steel member.", "Das Dokument enthält kein Stahlbauteil.", locale) };
    let shown = signature::entity_diagrams(document, report, &member.id, &member.id, KEYS);
    signature::body(BODY_BUCKLING, ("Buckling length", "Knicklänge"), &signature::buckling_gestures(member), &shown, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
