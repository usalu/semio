//! 🔩️ EN 1993 signature window `connection`: the bolt layout of the joint in focus on its plate; the pitch, gauge, end and edge distance markers drag the distances and the bolt pattern gestures write rows, bolts per row and bolt diameter through `setField`.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use super::signature;

//#region 🔖️Constants
pub const WINDOW_CONNECTION: &str = "norm-en1993-connection";
pub const BODY_CONNECTION: &str = "norm.en1993.play.connection";
/// 🔑️ The diagram keys this window shows.
pub const KEYS: &[&str] = &["bolt-layout"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::create_en1993_app`.
pub fn definition() -> WindowKindDefinition {
    signature::definition("connection", "Bolted connection", "Schraubenanschluss", BODY_CONNECTION, "link")
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The window body for the joint `focus` names, else the first joint of the member in focus, else the first joint.
pub fn render(document: &En1993Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(joint) = signature::joint_of(document, focus) else { return signature::missing("The document has no bolted joint.", "Das Dokument enthält keinen Schraubanschluss.", locale) };
    let shown = signature::entity_diagrams(document, report, &joint.member_id, &joint.id, KEYS);
    signature::body(BODY_CONNECTION, ("Bolt pattern", "Schraubenbild"), &signature::connection_gestures(joint), &shown, windows, locale, Some(crate::CONTROLLER_ID))
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
