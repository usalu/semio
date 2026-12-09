//! 🖐️ EN 1992 signature window `section`: the concrete outline with its nominal cover line and the rebar layout of the member in focus; the cover and width markers, the marker rows and the rebar gestures edit the member through `setField`, `insertItem` and `removeItem`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature::Scope;

//#region 🔖️Constants
pub const WINDOW_SECTION: &str = "norm-en1992-section";
pub const BODY_SECTION: &str = "norm.en1992.play.section";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["rc-section"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1992_app`.
pub fn definition() -> WindowKindDefinition {
    super::signature::definition("section", "RC section designer", "Stahlbeton-Querschnittseditor", BODY_SECTION, "layers")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the member `focus` names, else the first member.
pub fn render(document: &En1992Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    super::signature::render(BODY_SECTION, KEYS, Some(Scope::Layout), document, report, focus, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
