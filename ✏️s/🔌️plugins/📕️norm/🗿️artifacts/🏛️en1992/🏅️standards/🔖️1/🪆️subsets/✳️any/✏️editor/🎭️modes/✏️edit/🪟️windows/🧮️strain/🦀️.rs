//! 🖐️ EN 1992 signature window `strain`: the strain plane and the parabola-rectangle concrete stress block of the member in focus at its design point, with the table twin of depth, strain and stress.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;


//#region 🔖️Constants
pub const WINDOW_STRAIN: &str = "norm-en1992-strain";
pub const BODY_STRAIN: &str = "norm.en1992.play.strain";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["stress-block"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1992_app`.
pub fn definition() -> WindowKindDefinition {
    super::signature::definition("strain", "Strain and stress block", "Dehnungs- und Spannungsblock", BODY_STRAIN, "activity")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the member `focus` names, else the first member.
pub fn render(document: &En1992Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    super::signature::render(BODY_STRAIN, KEYS, None, document, report, focus, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
