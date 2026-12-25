//! 🏗️ structure (nodes, bar/frame members, meshed solids, supports, loads) — the exact scene the
//! 🧱️ FEM 3D viewer — the `view` mode's Model window: a read-only World3d render of the undeformed
//! editor's own Model window renders (the shared `🎬️scene` node's `fem3d_scene_parts(doc, None,
//! deformation_scale, None)` call: no displacement offset, no stress coloring), never imported
//! through the sibling editor module, which `policyViewerPurityBreaches` forbids outright. Camera is a hardcoded default
//! (`semio_s_artifact_fem_3d_scene::viewport::INITIAL`) — a viewer has no persisted per-session camera
//! (`Config = NoConfig`). Mirrors fem3d's own editor style: the manifest declares this window with the
//! scalar `.window_kind(..)` builder call directly (see `crate::viewer::fem3d::create_fem3d_viewer`) —
//! no `WindowKindDefinition` object is built anywhere, so this node exports just its id/body-key
//! constants and `render()`.

use semio_plugin::world3d_scene;

use semio_plugin::world3d_selection_json;

use semio_plugin::WorldSunConfig;

//#region 🔖️Constants
/// 🪟️ The manifest's viewer Model window kind id.
pub const WINDOW_KIND_ID: &str = "fem3d-view-model";
/// 📄️ The viewer Model window's sole render body key.
pub const BODY_KEY: &str = "fem3d.view.model";
//#endregion 🔖️Constants

//#region 🔖️Render
/// 🧱️ Renders the undeformed structure with a hardcoded default camera — no persisted per-session
/// camera (`Config = NoConfig`), no displacement offset, no stress coloring: the exact same scene the
/// editor's own Model window renders for the same document.
pub fn render(doc: &semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot, visual: Option<&semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualLease>, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let camera = semio_s_artifact_fem_3d_scene::viewport::INITIAL;
    let (meshes_json, instances_json) = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_scene_parts(doc, None, doc.analysis.deformation_scale, None, locale).map_err(|_| semio_plugin::PluginAssemblyError::new("fem3d.scene-identity", "FEM3d scene target identity refused"))?;
    let mut scene = world3d_scene(semio_s_artifact_fem_3d_scene::viewport::scene_camera_json(&camera), meshes_json, instances_json, world3d_selection_json("rectangle", &[], None), &WorldSunConfig::default());
    scene.snapshot = visual.map(semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualLease::snapshot);
    semio_s_fem_app_surface::with_viewer_caption(semio_s_fem_app_surface::world_3d_surface(BODY_KEY, scene, semio_plugin::surface_name(locale, "Model view", "Modellansicht"), None)?, doc.load_cases.first().map(|case| case.id.as_str()), locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
