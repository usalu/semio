//! 🧊️ Remodeling play app — the Model window: the World3d scene carrying the reconstructed mesh, the
//! sparse/dense clouds, the recovered camera positions, the ground control points and, at the time cursor, what moves.

use crate::editor::remodeling::modes::model::windows::model::config::RemodelingModelWindowConfig;
use crate::editor::remodeling::modes::model::windows::model::motion;
use crate::editor::remodeling::modes::model::windows::model::options::layers;
use crate::editor::remodeling::transient::RemodelingTransient;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::RECONSTRUCTION_TRACE_CAMERA_MESH;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::RECONSTRUCTION_TRACE_MESH_LANE;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::RECONSTRUCTION_TRACE_POINT_MESH;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_coarser_view_data, remodeling_inline_view_data, remodeling_mesh_data_json, remodeling_view_data, RemodelingViewData};
use semio_ui_contract::{Buildable, HasBase, HasChildren, HasStackLayout};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::world3d_scene;
use semio_plugin::world3d_selection_json;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UtilityRef;
use semio_plugin::WindowEngagementSlot;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_plugin::WorldSunConfig;
// 🧬️ Two `SurfaceKind` enums coexist: `WindowKindDefinition` carries the retained `ui_wgpu` one
// (re-exported by the SDK root), while `scene_surface` takes the semantic contract's — same spelling,
// different types, so both are imported explicitly.
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
use serde_json::json;

//#region 🔖️Constants
pub const REMODELING_PLAY_WINDOW_MAIN: &str = "remodeling-main";
pub const REMODELING_PLAY_BODY_MAIN: &str = "remodeling.play.main";
const REMODELING_PLAY_SURFACE_MAIN: &str = "remodeling.play";
const REMODELING_MESH_ID: &str = "remodeling-result";
const INLINE_COARSER_STEPS: u32 = 4;
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: REMODELING_PLAY_WINDOW_MAIN.into(),
        label: LocalizedLabel::native("Model", "Modell"),
        body_key: REMODELING_PLAY_BODY_MAIN.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "remodeling-model".into(),
        options: WindowOptions { measures: Vec::new(), engagement: WindowEngagementSlot::None },
        actions: Vec::new(),
        utilities: ["select", "measure", "sculpt"].iter().map(|id| UtilityRef::from(*id)).collect(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// ☑️ The live chrome measures for this window, collected from its own `☑️options/*`.
pub fn window_measures(config: &RemodelingModelWindowConfig, labels: &RemodelingLabels) -> Vec<WindowMeasure> {
    vec![layers::measure(&config.layers, labels)]
}
//#endregion 🔖️Definition

//#region 🔖️Scene
/// 🧊️ The mesh lane: the reconstruction trace markers first, at the indices `instance3d` trace records
/// name (`RECONSTRUCTION_TRACE_MESH_LANE`), then the entry of the result mesh when one exists.
fn world_meshes_json(view: &RemodelingViewData, result: Option<String>) -> String {
    let marker = |lane: u32, mesh: semio_framework::MeshData| format!(r#"{{"id":"{}","data":{}}}"#, RECONSTRUCTION_TRACE_MESH_LANE[lane as usize], remodeling_mesh_data_json(&mesh));
    let mut meshes = vec![marker(RECONSTRUCTION_TRACE_POINT_MESH, trace_point_marker()), marker(RECONSTRUCTION_TRACE_CAMERA_MESH, trace_camera_marker())];
    if let Some(mesh) = result {
        meshes.push(format!(r#"{{"id":"{REMODELING_MESH_ID}",{mesh}}}"#));
    }
    format!("[{}]", meshes.join(","))
}

/// 🔹️ Unit octahedron a traced point instances.
fn trace_point_marker() -> semio_framework::MeshData {
    semio_framework::MeshData {
        positions: vec![1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0],
        indices: vec![0, 2, 4, 2, 1, 4, 1, 3, 4, 3, 0, 4, 2, 0, 5, 1, 2, 5, 3, 1, 5, 0, 3, 5],
        ..Default::default()
    }
}

/// 📷️ Unit viewing pyramid a traced camera instances: apex at the camera center, base along +z.
fn trace_camera_marker() -> semio_framework::MeshData {
    semio_framework::MeshData { positions: vec![0.0, 0.0, 0.0, -0.6, -0.45, 1.0, 0.6, -0.45, 1.0, 0.6, 0.45, 1.0, -0.6, 0.45, 1.0], indices: vec![0, 2, 1, 0, 3, 2, 0, 4, 3, 0, 1, 4, 1, 2, 3, 1, 3, 4], ..Default::default() }
}

fn world_instances_json(view: &RemodelingViewData, config: &RemodelingModelWindowConfig) -> String {
    if !config.layers.mesh || view.mesh_json.is_none() {
        return "[]".into();
    }
    json!([{ "id": REMODELING_MESH_ID, "meshId": REMODELING_MESH_ID, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0], "selected": false, "hovered": false }]).to_string()
}

/// ☁️ `World3dScene.points_json`: the stored sparse and dense clouds, the recovered cameras and the
/// control points the layer toggles admit. A running reconstruction shows its cameras and points
/// through the framework `toolRunTrace` lane until they are stored.
fn world_points_json(view: &RemodelingViewData, config: &RemodelingModelWindowConfig, moving: &[String]) -> Option<String> {
    let layers: Vec<&str> = [(config.layers.sparse, &view.sparse_layer), (config.layers.dense, &view.dense_layer), (config.layers.cameras, &view.camera_layer), (config.layers.gcps, &view.gcp_layer)]
        .into_iter()
        .filter_map(|(shown, layer)| layer.as_deref().filter(|_| shown))
        .chain(moving.iter().map(String::as_str))
        .collect();
    (!layers.is_empty()).then(|| format!("[{}]", layers.join(",")))
}

/// 🫙️ Why the window shows no mesh.
fn missing_mesh_reason(view: &RemodelingViewData, locale: semio_plugin::Locale) -> String {
    if view.bounds.is_some() {
        semio_plugin::surface_name(locale, "No mesh was reconstructed yet. The view shows the points and cameras found so far.", "Noch kein Netz rekonstruiert. Die Ansicht zeigt die bisher gefundenen Punkte und Kameras.").to_string()
    } else {
        semio_plugin::surface_name(locale, "Nothing reconstructed yet. Run a reconstruction or import a mesh.", "Noch nichts rekonstruiert. Rekonstruktion starten oder Netz importieren.").to_string()
    }
}

/// 🧊️ [`render_with_resources`] for a receiver without window resources: the coarse mesh travels inline.
pub fn render(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_with_resources(scene, config, cursor, locale, None)
}

/// 🚚️ Renders the window. A receiver of resource content gets the result mesh named by its content key, so it is
/// fetched in bounded pages and not sent again when only the camera or a layer changes; any other receiver gets
/// the coarse mesh.
pub fn render_with_resources(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let view = if requests.is_some_and(semio_plugin::WindowResourceRequests::receives_content) { remodeling_view_data(scene) } else { remodeling_inline_view_data(scene) };
    let name = semio_plugin::surface_name(locale, "Model view", "Modellansicht");
    let (view, surface, coarser) = match requests {
        Some(requests) => {
            let (world_scene, content) = world(scene, config, cursor, &view, true)?;
            let pages = semio_plugin::prepare_scene_pages_with_content(REMODELING_PLAY_SURFACE_MAIN, world_scene, content, requests.window_id)?;
            let surface = semio_plugin::scene_surface_from_pages(REMODELING_PLAY_SURFACE_MAIN, ContractSurfaceKind::World3d, &pages, name, None, requests)?;
            (view, surface, false)
        }
        None => inline_surface(scene, config, cursor, view, name)?,
    };
    let failed = || semio_plugin::PluginAssemblyError::new("ui.model-note", "the model view and its note could not be assembled");
    let note = |id: &str, message: String| semio_ui_contract::text(ui_label(message)?).try_id(id).map_err(|_| failed())?.try_build().map_err(|_| failed());
    let noted = |note: semio_plugin::BuiltNode, surface: semio_plugin::BuiltNode| semio_ui_contract::column().grow(true).try_id("remodeling-model.body").map_err(|_| failed())?.try_child(note).map_err(|_| failed())?.try_child(surface).map_err(|_| failed())?.try_build().map_err(|_| failed());
    if view.mesh_json.is_none() {
        return noted(note("remodeling-model.reason", missing_mesh_reason(&view, locale))?, surface);
    }
    if coarser {
        return noted(note("remodeling-model.coarser", semio_plugin::surface_name(locale, "Shown coarser so it fits this view.", "Vergröbert dargestellt, damit es in diese Ansicht passt.").to_string())?, surface);
    }
    Ok(surface)
}

/// 🌍️ The World3d scene of one view of the reconstruction, its mesh named by content or carried as data.
fn world(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, view: &RemodelingViewData, by_content: bool) -> semio_plugin::UiAssemblyResult<(semio_plugin::World3dScene, semio_plugin::SceneContent)> {
    let camera_json = semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&config.camera));
    let mut content = semio_plugin::SceneContent::default();
    let result = match &view.mesh_json {
        Some(mesh) if by_content => Some(format!(r#""content":"{}""#, content.insert(mesh.clone())?)),
        Some(mesh) => Some(format!(r#""data":{mesh}"#)),
        None => None,
    };
    let mut world_scene = world3d_scene(camera_json, world_meshes_json(view, result), world_instances_json(view, config), world3d_selection_json("rectangle", &[], None), &WorldSunConfig::default());
    let moving = if config.layers.motion { motion::point_layers(scene, cursor.stream_id.as_deref(), cursor.frame_index) } else { Vec::new() };
    world_scene.points_json = world_points_json(view, config, &moving);
    world_scene.fit_json = view.bounds.map(|bounds| semio_plugin::world3d_fit_json(view.revision, 1.2, Some(bounds)));
    Ok((world_scene, content))
}

/// 🪶️ The surface of a receiver without window resources: the coarse view, made coarser until it fits one publication.
fn inline_surface(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, mut view: RemodelingViewData, name: &str) -> semio_plugin::UiAssemblyResult<(RemodelingViewData, semio_plugin::BuiltNode, bool)> {
    for steps in 1..=INLINE_COARSER_STEPS {
        let (world_scene, _) = world(scene, config, cursor, &view, false)?;
        if let Some(surface) = semio_plugin::scene_surface_within_credits(REMODELING_PLAY_SURFACE_MAIN, ContractSurfaceKind::World3d, &world_scene, name, None)? {
            return Ok((view, surface, steps > 1));
        }
        view = remodeling_coarser_view_data(scene, steps);
    }
    let (world_scene, _) = world(scene, config, cursor, &view, false)?;
    let surface = semio_plugin::scene_surface(REMODELING_PLAY_SURFACE_MAIN, ContractSurfaceKind::World3d, &world_scene, name, None)?;
    Ok((view, surface, true))
}
//#endregion 🔖️Scene

//#region 🧪️Tests
//#endregion 🧪️Tests
