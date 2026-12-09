//! 🧩️ EN 1994 signature window `composite`: the composite section of the beam in focus (slab, sheeting, steel section, plastic neutral axis); the slab and sheeting markers drag the thicknesses and the gestures pick the steel section, the slab thickness and the sheeting height through `setField`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature;

//#region 🔖️Constants
pub const WINDOW_COMPOSITE: &str = "norm-en1994-composite";
pub const BODY_COMPOSITE: &str = "norm.en1994.play.composite";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["composite-section", "stress-blocks"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1994_app`.
pub fn definition() -> WindowKindDefinition {
    signature::definition("composite", "Composite section", "Verbundquerschnitt", BODY_COMPOSITE, "layers")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the beam `focus` names, else the first one.
pub fn render(document: &En1994Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(subject) = signature::beam_of(document, focus) else { return signature::missing("The document has no composite beam.", "Das Dokument enthält keinen Verbundträger.", locale) };
    let shown = signature::entity_diagrams(document, report, &subject.id, KEYS);
    signature::body(BODY_COMPOSITE, ("Section and slab", "Querschnitt und Platte"), &signature::composite_gestures(subject), &shown, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
