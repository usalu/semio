//! 🧊️ The viewer's read-only windows: viewport, outliner and findings. The viewer imports nothing from the sibling editor module.

pub use crate::viewer::gltf::surface::windows::{findings as findings_definition, interaction, outliner as outliner_definition, FINDINGS_BODY_KEY, FINDINGS_KIND_ID, OUTLINER_BODY_KEY, OUTLINER_KIND_ID, SURFACE_ID, VIEWPORT_BODY_KEY as BODY_KEY, VIEWPORT_KIND_ID as WINDOW_KIND_ID};
use semio_plugin::WindowKindDefinition;

//#region 🔖️Definition
/// 🧱️ The viewport without gizmos.
pub fn definition() -> WindowKindDefinition {
    crate::viewer::gltf::surface::windows::viewport(&[])
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
