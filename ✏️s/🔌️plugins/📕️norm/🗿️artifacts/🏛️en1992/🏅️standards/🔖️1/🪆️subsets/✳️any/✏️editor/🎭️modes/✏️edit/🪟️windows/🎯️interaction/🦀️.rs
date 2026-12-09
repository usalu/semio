//! 🖐️ EN 1992 signature window `interaction`: the M–N capacity polygon of the member in focus with the design point and the utilisation ray, with the table twin of the polygon.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;


//#region 🔖️Constants
pub const WINDOW_INTERACTION: &str = "norm-en1992-interaction";
pub const BODY_INTERACTION: &str = "norm.en1992.play.interaction";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["interaction-my-n"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1992_app`.
pub fn definition() -> WindowKindDefinition {
    super::signature::definition("interaction", "M–N interaction", "M–N-Interaktion", BODY_INTERACTION, "target")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the member `focus` names, else the first member.
pub fn render(document: &En1992Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    super::signature::render(BODY_INTERACTION, KEYS, None, document, report, focus, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
