//! 🌐️ Read-only Block 5D world window.

use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_plugin::app::{MeshWindowKit, WindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, WindowKindDefinition};

//#region 🔖️Constants
/// 👁️ `MeshWindowKit::KIND_ID` — frozen id/body-key pair (contract §2.6): `"framework.window.mesh"`.
pub const WINDOW_KIND_ID: &str = MeshWindowKit::KIND_ID;
pub const BODY_KEY: &str = MeshWindowKit::KIND_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::block5d::create_block5d_viewer`. Read-only
/// (`window_kind()`, not `editable_window_kind()`) — a viewer never emits the `set-vertex` mutation.
pub fn definition() -> WindowKindDefinition {
    MeshWindowKit::window_kind()
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ Shows the authored world without editor interaction metadata.
pub fn render(document: &Block5dSnapshot, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(BODY_KEY, semio_plugin::app::SurfaceKind::World3d, &semio_s_artifact_block_5d_model::world_scene(document, false), semio_plugin::surface_name(locale, "World", "Welt"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
