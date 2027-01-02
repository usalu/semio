//! 🌐️ Block 3D play app — the world window: the object kind's 3D representation viewport (block3d's
//! only window kind).

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{block3d_window_view, Block3dConfig};
use crate::edit::windows::world::options::{arrangement, brush, quick_representation, representations, spacing};
use crate::edit::windows::world::transient::Block3dBrushPreview;
use semio_s_artifact_block_3d_editor_terminology::Block3dLabels;
use crate::world::{visible_representations, Block3dGeometryCache, Block3dGeometryKey, Block3dMarks, world_camera_json, world_interaction_json, world_selection_json, world_vortices_json};
use crate::BLOCK3D_PLAY_SURFACE_ID;
use semio_plugin::world3d_fit_json;
use semio_plugin::World3dScene;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
// 🧬️ Two `SurfaceKind` enums coexist: `WindowKindDefinition` carries the retained `ui_wgpu` one
// (re-exported by the SDK root), while `scene_surface` takes the semantic contract's — same spelling,
// different types, so both are imported explicitly (flow's `🌊️main` window does the same).
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const BLOCK3D_WINDOW_WORLD: &str = "block3d-world";
pub const BLOCK3D_BODY_WORLD: &str = "block3d.play.world";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::block3d::create_block3d_app`. `options.measures`
/// stays empty here on purpose: block3d's measures are config-derived and rebuilt per frame by
/// [`window_measures`], not frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: BLOCK3D_WINDOW_WORLD.into(),
        label: LocalizedLabel::native("Object Kind", "Objektart"),
        body_key: BLOCK3D_BODY_WORLD.into(),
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

/// ☑️ The live chrome measures for this window, collected from its `☑️options/*` components.
pub fn window_measures(definition: &Block3dSnapshot, config: &Block3dConfig, window_id: &str, labels: &Block3dLabels) -> Vec<WindowMeasure> {
    vec![
        representations::measure(definition, config, window_id, labels),
        quick_representation::measure(definition, config, window_id, labels),
        arrangement::measure(config, window_id, labels),
        spacing::measure(config, window_id, labels),
        brush::measure(definition, config, labels),
    ]
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(definition: &Block3dSnapshot, config: &Block3dConfig, window_id: &str, active_utility: &str, brush_preview: Option<&Block3dBrushPreview>, marks: &Block3dMarks, labels: &Block3dLabels) -> UiAssemblyResult<BuiltNode> {
    render_revision(definition, config, window_id, active_utility, brush_preview, marks, labels, None, None)
}

thread_local! {
    static GEOMETRY: std::cell::RefCell<Block3dGeometryCache> = std::cell::RefCell::default();
}

/// ♻️ [`render`] of one committed document revision `(instance, content revision, provisional generation)`: the geometry lanes are kept while neither it nor the window's visibility changes.
#[expect(clippy::too_many_arguments, reason = "The world window reads each of these from a different owner.")]
pub fn render_revision(definition: &Block3dSnapshot, config: &Block3dConfig, window_id: &str, active_utility: &str, brush_preview: Option<&Block3dBrushPreview>, marks: &Block3dMarks, labels: &Block3dLabels, revision: Option<(u32, [u8; 32], u64)>, committed_revision: Option<[u8; 32]>) -> UiAssemblyResult<BuiltNode> {
    let view = block3d_window_view(config, window_id);
    let visible = visible_representations(definition, &view);
    let key = revision.map(|(instance, revision, provisional)| Block3dGeometryKey::new(instance, revision, provisional, &view));
    let geometry = GEOMETRY.with(|cache| cache.borrow_mut().geometry(key, definition, &view));
    let mut scene = World3dScene::base(world_camera_json(definition, config), geometry.meshes_json.clone(), geometry.instances_json.clone(), world_selection_json(definition, &visible, marks, active_utility));
    scene.set_committed_revision(committed_revision);
    let brush_preview = brush_preview.filter(|_| active_utility == crate::BLOCK3D_UTILITY_SURFACE_BRUSH);
    scene.vortices_json = Some(world_vortices_json(definition, config, &visible, &view, active_utility, brush_preview, marks));
    scene.interaction_json = Some(world_interaction_json(active_utility));
    scene.fit_json = Some(world3d_fit_json(geometry.fit_revision, semio_s_artifact_block_3d_model::BLOCK3D_FIT_PADDING, None));
    scene.domain_id = Some("vortex".into());
    scene.domain_granularity_id = Some("surface".into());
    semio_plugin::scene_surface(BLOCK3D_PLAY_SURFACE_ID, ContractSurfaceKind::World3d, &scene, labels.window_world.as_str(), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🪢️Mounts
#[path = "🫧️transient/🦀️.rs"]
pub mod transient;
#[path = "."]
pub mod options {
    #[path = "☑️options/↔️arrangement/🦀️.rs"]
    pub mod arrangement;
    #[path = "☑️options/🖌️brush/🦀️.rs"]
    pub mod brush;
    #[path = "☑️options/🔀️quick-representation/🦀️.rs"]
    pub mod quick_representation;
    #[path = "☑️options/🧱️representations/🦀️.rs"]
    pub mod representations;
    #[path = "☑️options/📏️spacing/🦀️.rs"]
    pub mod spacing;
}
//#endregion 🪢️Mounts
