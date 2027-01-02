//! 🌐️ Block 5D play app — the world window: the part representation and grip templates in 3D.

use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::terminology::Block5dLabels;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions, World3dScene};
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const BLOCK5D_WINDOW_WORLD: &str = "block5d-world";
pub const BLOCK5D_BODY_WORLD: &str = "block5d.play.world";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::block5d::create_block5d_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: BLOCK5D_WINDOW_WORLD.into(),
        label: LocalizedLabel::native("World", "Welt"),
        body_key: BLOCK5D_BODY_WORLD.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "box".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🌍️ Projects the shared authored world.
pub fn world_scene(document: &Block5dSnapshot) -> World3dScene {
    semio_s_artifact_block_5d_model::world_scene(document, true)
}

/// 🎯️ Projects the selected grip identities for this interactive window.
pub fn world_scene_with_selection(document: &Block5dSnapshot, selected_ids: &[String]) -> World3dScene {
    semio_s_artifact_block_5d_model::world_scene_with_selection(document, true, selected_ids)
}

pub fn render(definition: &Block5dSnapshot, labels: &Block5dLabels) -> UiAssemblyResult<BuiltNode> {
    render_with_selection(definition, labels, &[])
}

pub fn render_with_selection(definition: &Block5dSnapshot, labels: &Block5dLabels, selected_ids: &[String]) -> UiAssemblyResult<BuiltNode> {
    render_with_camera(definition, labels, selected_ids, None, None)
}

/// 🎥️ The world through the camera the config kept, with the live grip selection marked.
pub fn render_with_camera(definition: &Block5dSnapshot, labels: &Block5dLabels, selected_ids: &[String], camera: Option<&semio_s_plugin_block::BlockCamera3d>, committed_revision: Option<[u8; 32]>) -> UiAssemblyResult<BuiltNode> {
    let mut scene = semio_s_artifact_block_5d_model::world_scene_with_camera(definition, true, selected_ids, camera);
    scene.set_committed_revision(committed_revision);
    semio_plugin::scene_surface("block5d-play-world", ContractSurfaceKind::World3d, &scene, labels.window_world.as_str(), None)
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
