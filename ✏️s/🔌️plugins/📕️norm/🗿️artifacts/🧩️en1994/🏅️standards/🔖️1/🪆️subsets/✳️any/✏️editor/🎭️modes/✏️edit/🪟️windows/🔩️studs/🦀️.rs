//! 🔩️ EN 1994 signature window `studs`: the stud layout of the beam in focus along its span with the degree of shear connection; the station markers drag the stud positions and the gestures add or remove a stud through `insertItem` and `removeItem`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature;

//#region 🔖️Constants
pub const WINDOW_STUDS: &str = "norm-en1994-studs";
pub const BODY_STUDS: &str = "norm.en1994.play.studs";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["stud-layout", "partial-connection"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1994_app`.
pub fn definition() -> WindowKindDefinition {
    signature::definition("studs", "Stud layout", "Dübelanordnung", BODY_STUDS, "link")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the beam `focus` names, else the first one.
pub fn render(document: &En1994Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(subject) = signature::beam_of(document, focus) else { return signature::missing("The document has no composite beam.", "Das Dokument enthält keinen Verbundträger.", locale) };
    let shown = signature::entity_diagrams(document, report, &subject.id, KEYS);
    signature::body(BODY_STUDS, ("Studs", "Dübel"), &signature::stud_gestures(document, subject), &shown, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
