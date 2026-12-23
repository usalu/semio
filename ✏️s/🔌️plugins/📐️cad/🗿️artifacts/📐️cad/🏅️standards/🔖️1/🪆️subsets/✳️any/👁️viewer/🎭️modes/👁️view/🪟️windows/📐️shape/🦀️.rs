//! 📐️ CAD viewer — the Shape window: a read-only world-3d render of the `spatial.shape` pane, built
//! from the same subset `🧬️schema/💡️inferences` pure snapshot→view-model helpers the editor's own
//! Shape window (`✏️editor/🎭️modes/✏️edit/🪟️windows/📐️shape`) uses — this file itself imports
//! nothing from the sibling editor surface (`policyViewerPurityBreaches` forbids it outright). No
//! selection, no engagement, no gumball/dislocate: a viewer has no utilities that edit and emits no
//! mutations by construction (`ViewEmit`).

use semio_s_artifact_cad_cad_inferences::cad_camera_projection_config;
use semio_s_artifact_cad_cad_model::{geometry::CadObjectName, snapshot::CadCamera, snapshot::CadPaneId, snapshot::CadSnapshot};
use semio_plugin::world3d_camera_projection_json;
use semio_plugin::world3d_selection_json;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::{scene_surface, surface_name, World3dScene, WorldSunConfig, world3d_scene};
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_declaration::ui::SurfaceKind;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "cad-view-shape";
pub const BODY_KEY: &str = "cad.view.shape";
pub const SURFACE_ID: &str = "cad.view.scene3d/shape";
pub const PANE: CadPaneId = CadPaneId::Shape;
/// 👁️ Matches the editor's `CAD_FALLBACK_MESH_KIND` literal ("box") — duplicated on purpose rather
/// than imported through the sibling `✏️editor` module, which `policyViewerPurityBreaches` forbids outright.
const CAD_VIEW_FALLBACK_MESH_KIND: &str = "box";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::cad::create_cad_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Shape", "Form"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "cad-shape".into(),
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
/// 👁️ Renders the live composed Shape child with the shared CAD world representation.
pub fn render(document: &CadSnapshot, children: &semio_plugin::ChildContentView, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    scene_surface(SURFACE_ID, semio_plugin::app::SurfaceKind::World3d, &world_scene(document, children), surface_name(locale, "3D view", "3D-Ansicht"), None)
}

fn world_scene(document: &CadSnapshot, children: &semio_plugin::ChildContentView) -> World3dScene {
    let camera = CadCamera::default();
    let camera_json = world3d_camera_projection_json(camera.position, camera.target, None, camera.zoom, &cad_camera_projection_config(&camera));
    let pane = semio_s_artifact_cad_cad_play::CadComposedPane::compose(document, children, PANE);
    let meshes_json = semio_s_artifact_cad_cad_play::world_scene::meshes(&pane.objects, pane.geometry(PANE), CAD_VIEW_FALLBACK_MESH_KIND);
    let instances_json = semio_s_artifact_cad_cad_play::world_scene::instances(&pane.objects, pane.geometry(PANE), |object| match &object.label {
        CadObjectName::Literal { text } => text.clone(),
        CadObjectName::Interaction { interaction_id, ordinal, part } => part.map_or_else(|| format!("{interaction_id} {ordinal}"), |part| format!("{interaction_id} {ordinal}.{part}")),
        CadObjectName::Typology { ordinal } => ordinal.map_or_else(|| object.typology.clone(), |ordinal| format!("{} {ordinal}", object.typology)),
    }, |_| "#8da0af".into(), |_| false, |_| false, 0.35);
    let selection_json = world3d_selection_json("rectangle", &[], None);
    let mut scene = world3d_scene(camera_json, meshes_json, instances_json, selection_json, &WorldSunConfig::default());
    scene.references_json = semio_s_artifact_cad_cad_play::world_scene::references(document, PANE);
    scene
}

//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
