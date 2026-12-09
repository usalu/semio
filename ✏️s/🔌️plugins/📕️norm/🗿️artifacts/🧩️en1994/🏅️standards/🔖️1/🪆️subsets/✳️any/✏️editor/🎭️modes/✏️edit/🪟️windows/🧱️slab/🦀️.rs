//! 🧱️ EN 1994 signature window `slab`: the composite slab in focus with its moment over the span against the bending resistance; the span marker drags the span and the gestures change the concrete thickness and the sheeting height through `setField`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature;

//#region 🔖️Constants
pub const WINDOW_SLAB: &str = "norm-en1994-slab";
pub const BODY_SLAB: &str = "norm.en1994.play.slab";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["slab-span"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1994_app`.
pub fn definition() -> WindowKindDefinition {
    signature::definition("slab", "Composite slab", "Verbunddecke", BODY_SLAB, "layers")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the slab `focus` names, else the first one.
pub fn render(document: &En1994Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(subject) = signature::slab_of(document, focus) else { return signature::missing("The document has no composite slab.", "Das Dokument enthält keine Verbunddecke.", locale) };
    let shown = signature::entity_diagrams(document, report, &subject.id, KEYS);
    signature::body(BODY_SLAB, ("Slab and sheeting", "Decke und Profilblech"), &signature::slab_gestures(subject), &shown, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
