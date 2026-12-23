//! 🧊️ Remodeling viewer — the Model window: a read-only World3d render of the reconstructed mesh, the
//! sparse/dense clouds, the recovered camera positions and the ground control points. Reads through
//! the same fixed-constant/committed-bounded resolver the sibling editor's Model window uses — this
//! file itself imports nothing from the sibling
//! editor surface (`policyViewerPurityBreaches` forbids it outright). No selection, no gumball, no
//! layer-visibility toggles: a viewer has no utilities that edit and emits no mutations by
//! construction (`ViewEmit`); every point layer the editor gates behind a config toggle is
//! unconditionally shown here instead, since a viewer keeps no persisted per-session layer state.
//!
//! MeshWindowKit note: contract §2.6 recommends `MeshWindowKit` for a viewer's 3D content, but its
//! `MeshView` view-model (`camera_json`/`meshes_json`/`instances_json`/`selection_json`) has no slot
//! for `World3dScene.points_json` — the sparse/dense clouds, camera-pose markers and GCP markers that
//! are this window's actual substance. A bespoke render function built directly on the framework
//! `world3d_*` helpers (the same escape hatch the `📐️cad` pilot's own viewer used, for the identical
//! reason) is the honest fit here, not `MeshWindowKit`.

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::world3d_scene;
use semio_plugin::world3d_selection_json;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::WorldSunConfig;
// 🧬️ Two `SurfaceKind` enums coexist: `WindowKindDefinition` carries the retained `ui_wgpu` one
// (re-exported by the SDK root), while `scene_surface` takes the semantic contract's — same spelling,
// different types, so both are imported explicitly.
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_inline_view_data, remodeling_view_data, RemodelingViewData};
use serde_json::json;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "remodeling-view-model";
pub const BODY_KEY: &str = "remodeling.view.model";
const SURFACE_ID: &str = "remodeling.view.scene3d/model";
/// 👁️ Matches the editor's `REMODELING_MESH_ID` literal — duplicated on purpose rather than imported
/// through the sibling editor module, which `policyViewerPurityBreaches` forbids outright.
const REMODELING_VIEW_MESH_ID: &str = "remodeling-result";
/// 👁️ A viewer has no persisted navigation owner, so every render uses this explicit shared pose.
const REMODELING_VIEW_VIEWPORT: store::Viewport3dOrbit = store::Viewport3dOrbit { position: [4.0, -4.0, 3.0], target: [0.0; 3], zoom: 1.0, up: None };
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Model", "Modell"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "remodeling-model".into(),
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
/// 👁️ The entry of the result mesh; no mesh entity while nothing was reconstructed or imported.
fn world_meshes_json(result: Option<String>) -> String {
    result.map_or_else(|| "[]".into(), |mesh| format!(r#"[{{"id":"{REMODELING_VIEW_MESH_ID}",{mesh}}}]"#))
}

/// 👁️ Unconditionally visible mesh instance — a viewer has no persisted per-session layer toggles, so
/// unlike the editor's `world_instances_json` this never gates on a `layers.mesh` flag.
fn world_instances_json(view: &RemodelingViewData) -> String {
    if view.mesh_json.is_none() {
        return "[]".into();
    }
    serde_json::to_string(&vec![json!({
        "id": REMODELING_VIEW_MESH_ID,
        "meshId": REMODELING_VIEW_MESH_ID,
        "position": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0],
        "scale": [1.0, 1.0, 1.0],
        "selected": false,
        "hovered": false,
    })])
    .unwrap_or_else(|_| "[]".into())
}

/// 👁️ Every point layer; a viewer keeps no layer-visibility state.
fn world_points_json(view: &RemodelingViewData) -> Option<String> {
    let layers: Vec<&str> = [&view.sparse_layer, &view.dense_layer, &view.camera_layer, &view.gcp_layer].into_iter().filter_map(|layer| layer.as_deref()).collect();
    (!layers.is_empty()).then(|| format!("[{}]", layers.join(",")))
}

/// 👁️ Pure `RemodelingSnapshot -> BuiltNode` read with the shared camera and sun, framed on the actual result.
pub fn render(scene: &RemodelingSnapshot, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_resources(scene, locale, None)
}

/// 🚚️ [`render`] naming the result mesh by content key for a receiver with window resources.
pub fn render_with_resources(scene: &RemodelingSnapshot, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    let view = if requests.is_some() { remodeling_view_data(scene) } else { remodeling_inline_view_data(scene) };
    let mut content = semio_plugin::SceneContent::default();
    let result = match (&view.mesh_json, requests) {
        (Some(mesh), Some(_)) => Some(format!(r#""content":"{}""#, content.insert(mesh.clone())?)),
        (Some(mesh), None) => Some(format!(r#""data":{mesh}"#)),
        (None, _) => None,
    };
    let mut world_scene = world3d_scene(
        semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&REMODELING_VIEW_VIEWPORT)),
        world_meshes_json(result),
        world_instances_json(&view),
        world3d_selection_json("rectangle", &[], None),
        &WorldSunConfig::default(),
    );
    world_scene.points_json = world_points_json(&view);
    world_scene.fit_json = view.bounds.map(|bounds| semio_plugin::world3d_fit_json(view.revision, 1.2, Some(bounds)));
    let name = semio_plugin::surface_name(locale, "Model view", "Modellansicht");
    match requests {
        Some(requests) => {
            let pages = semio_plugin::prepare_scene_pages_with_content(SURFACE_ID, world_scene, content, requests.window_id)?;
            semio_plugin::scene_surface_from_pages(SURFACE_ID, ContractSurfaceKind::World3d, &pages, name, None, requests)
        }
        None => semio_plugin::scene_surface(SURFACE_ID, ContractSurfaceKind::World3d, &world_scene, name, None),
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
