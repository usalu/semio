//! 🧊️ The editor's windows: the viewport with its gizmo utilities, the outliner, the inspector and the findings.

pub use crate::viewer::gltf::surface::windows::{findings as findings_definition, inspector as inspector_definition, interaction, outliner as outliner_definition, FINDINGS_BODY_KEY, FINDINGS_KIND_ID, INSPECTOR_BODY_KEY, INSPECTOR_KIND_ID, OUTLINER_BODY_KEY, OUTLINER_KIND_ID, SURFACE_ID, VIEWPORT_BODY_KEY as BODY_KEY, VIEWPORT_KIND_ID as WINDOW_KIND_ID};
use semio_plugin::WindowKindDefinition;

//#region 🔖️Definition
/// 🧱️ The viewport with box and lasso selection (Shift+drag draws a box without them), move, rotate and scale.
pub fn definition() -> WindowKindDefinition {
    crate::viewer::gltf::surface::windows::viewport(&["selectMarquee", "selectLasso", "move", "rotate", "scale"])
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
