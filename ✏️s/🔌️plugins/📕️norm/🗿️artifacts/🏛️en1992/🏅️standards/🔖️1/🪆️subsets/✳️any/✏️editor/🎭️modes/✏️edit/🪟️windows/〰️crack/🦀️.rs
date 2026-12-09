//! 🖐️ EN 1992 signature window `crack`: the crack width w_k over the moment and the crack pattern of the member in focus (EN 1992-1-1 7.3); the gestures change the count and the diameter of the tension layers through `setField`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature::Scope;

//#region 🔖️Constants
pub const WINDOW_CRACK: &str = "norm-en1992-crack";
pub const BODY_CRACK: &str = "norm.en1992.play.crack";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["crack-width-moment", "crack-pattern"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1992_app`.
pub fn definition() -> WindowKindDefinition {
    super::signature::definition("crack", "Crack width", "Rissbreite", BODY_CRACK, "ruler")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the member `focus` names, else the first member.
pub fn render(document: &En1992Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    super::signature::render(BODY_CRACK, KEYS, Some(Scope::Tension), document, report, focus, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
