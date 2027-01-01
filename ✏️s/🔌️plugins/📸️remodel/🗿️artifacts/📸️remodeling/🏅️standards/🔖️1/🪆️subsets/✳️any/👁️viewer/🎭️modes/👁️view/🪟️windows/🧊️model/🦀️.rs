//! 🧊️ Remodeling viewer — the Model window: a read-only World3d render of the reconstructed mesh, the
//! sparse/dense clouds, the recovered cameras as pickable frustums and the ground control points. Reads through
//! the same fixed-constant/committed-bounded resolver the sibling editor's Model window uses — this
//! file itself imports nothing from the sibling
//! editor surface (`policyViewerPurityBreaches` forbids it outright). No gumball and no utilities that
//! edit: the only writes are the window's own view configuration (layers, display mode, selected camera).
//!
//! MeshWindowKit note: contract §2.6 recommends `MeshWindowKit` for a viewer's 3D content, but its
//! `MeshView` view-model (`camera_json`/`meshes_json`/`instances_json`/`selection_json`) has no slot
//! for `World3dScene.points_json` — the sparse/dense clouds, camera-pose markers and GCP markers that
//! are this window's actual substance. A bespoke render function built directly on the framework
//! `world3d_*` helpers (the same escape hatch the `📐️cad` pilot's own viewer used, for the identical
//! reason) is the honest fit here, not `MeshWindowKit`.

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::world3d_scene;
use semio_plugin::{ActionDescriptor, MeasureSelectItem, WindowMeasure};
use semio_framework_value::DslValue;
use semio_ui_contract::{Buildable, HasBase, HasChildren, HasStackLayout};
use crate::viewer::remodeling::modes::view::windows::model::config::RemodelingViewerShow;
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
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_camera_frame, remodeling_camera_json, remodeling_frustums, remodeling_inline_view_data, remodeling_photo_planes_with_preview, remodeling_placement_transform, remodeling_selection_json, remodeling_view_data, remodeling_view_from, remodeling_recolour_sparse, REMODELING_VIEW_CLOUD_POINTS_MAX, REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX, RemodelingDisplay, RemodelingViewData, REMODELING_VIEW_CAMERAS_MAX, REMODELING_VIEW_INLINE_CAMERAS_MAX};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{depth_views, match_pairs, point_colours, point_quality, DepthFrame, InspectionControls};
use serde_json::json;

//#region 🔖️Constants
/// 🪪️ The controller every action of this viewer is dispatched to.
pub const VIEWER_CONTROLLER_ID: &str = "s.remodel.remodeling@1/*#viewer";
pub const SET_DISPLAY_MODE: &str = "setDisplayMode";
pub const SET_LAYER_VISIBILITY: &str = "setLayerVisibility";
pub const WORLD_PICK: &str = "worldPick";
pub const PREVIOUS_CAMERA: &str = "previousCamera";
pub const NEXT_CAMERA: &str = "nextCamera";
pub const VIEW_CAMERA: &str = "viewCamera";
pub const SET_INSPECTION: &str = "setInspection";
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

//#region 🔖️Measures
/// 🔗️ An action of this viewer.
fn action(action: &str, args: Option<DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: VIEWER_CONTROLLER_ID.into(), action: action.into(), args }
}

/// 🎚️ The layer toggles, the display mode select and the camera toggles of one viewer window.
pub fn window_measures(show: &RemodelingViewerShow, locale: semio_plugin::Locale, has_assembly: bool) -> Vec<WindowMeasure> {
    let name = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de).to_string();
    let toggle = |id: String, icon: &str, label: String, pressed: bool, on_change: ActionDescriptor| WindowMeasure::Toggle { id, icon_id: icon.into(), label: Some(label), pressed, text: None, on_change };
    let layer = |layer: &str, icon: &str, label: String, pressed: bool| {
        let args = DslValue::object([("layer".to_string(), DslValue::String(layer.to_string())), ("visible".to_string(), DslValue::Bool(!pressed))]);
        toggle(format!("remodeling-view-layer-{layer}"), icon, label, pressed, action(SET_LAYER_VISIBILITY, Some(args)))
    };
    let group = |id: &str, label: String, children: Vec<WindowMeasure>| WindowMeasure::Group {
        id: id.into(),
        label: label.into(),
        default_open: Some(true),
        active_utility_id: None,
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children,
    };
    vec![
        group(
            "remodeling-view-layers",
            name("Layers", "Ebenen"),
            vec![
                layer("mesh", "box", name("Mesh", "Netz"), show.mesh),
                layer("dense", "cloud", name("Dense cloud", "Dichte Punktwolke"), show.dense),
                layer("sparse", "sparkles", name("Sparse cloud", "Dünne Punktwolke"), show.sparse),
                layer("cameras", "camera", name("Cameras", "Kameras"), show.cameras),
                layer("photos", "image", name("Photos", "Fotos"), show.photos),
                layer("gcps", "crosshair", name("GCPs", "Passpunkte"), show.gcps),
            ],
        ),
        WindowMeasure::Select {
            id: "remodeling-view-geometry".into(), label: Some(name("Geometry", "Geometrie")),
            value: format!("geometry:{}", if !has_assembly || show.representation == "reconstruction" { "reconstruction" } else { "components" }),
            items: vec![
                MeasureSelectItem { id: "remodeling-view-geometry-components".into(), value: "geometry:components".into(), label: name("Reusable components", "Wiederverwendbare Bauteile") },
                MeasureSelectItem { id: "remodeling-view-geometry-reconstruction".into(), value: "geometry:reconstruction".into(), label: name("Reconstruction", "Rekonstruktion") },
            ], on_change: action(SET_DISPLAY_MODE, None),
        },
        WindowMeasure::Select {
            id: "remodeling-view-display".into(),
            label: Some(name("Display", "Darstellung")),
            value: show.display().word().into(),
            items: RemodelingDisplay::ALL.into_iter().map(|display| MeasureSelectItem { id: format!("remodeling-view-display-{}", display.word()), value: display.word().into(), label: name(display.names().0, display.names().1) }).collect(),
            on_change: action(SET_DISPLAY_MODE, None),
        },
        group(
            "remodeling-view-cameras",
            name("Cameras", "Kameras"),
            vec![
                WindowMeasure::Action { id: "remodeling-view-camera-previous".into(), icon_id: "chevron-left".into(), label: name("Previous camera", "Vorherige Kamera"), on_activate: action(PREVIOUS_CAMERA, None) },
                WindowMeasure::Action { id: "remodeling-view-camera-next".into(), icon_id: "chevron-right".into(), label: name("Next camera", "Nächste Kamera"), on_activate: action(NEXT_CAMERA, None) },
                toggle("remodeling-view-camera-view".into(), "eye", name("View from camera", "Aus der Kamera ansehen"), show.viewing, action(VIEW_CAMERA, None)),
            ],
        ),
    ]
}
//#endregion 🔖️Measures

//#region 🔖️Render
/// 👁️ The mesh entries: the result mesh, when one was reconstructed or imported, then the camera frustums.
fn world_meshes_json(result: Option<String>, frustums: Vec<String>) -> String {
    let meshes: Vec<String> = result.map(|mesh| format!(r#"{{"id":"{REMODELING_VIEW_MESH_ID}",{mesh}}}"#)).into_iter().chain(frustums).collect();
    format!("[{}]", meshes.join(","))
}

/// 👁️ The result mesh instance while its layer is shown, then the camera instances.
fn world_instances_json(scene: &RemodelingSnapshot, view: &RemodelingViewData, show: &RemodelingViewerShow, frustums: Vec<String>, result_visible: bool) -> String {
    let (position, rotation, scale) = remodeling_placement_transform(&scene.placement);
    let mesh = (show.mesh && result_visible && view.mesh_json.is_some()).then(|| json!({
        "id": REMODELING_VIEW_MESH_ID,
        "meshId": REMODELING_VIEW_MESH_ID,
        "position": position,
        "rotation": rotation,
        "scale": scale,
        "selected": false,
        "hovered": false,
    })
    .to_string());
    format!("[{}]", mesh.into_iter().chain(frustums).collect::<Vec<_>>().join(","))
}

/// 👁️ Every shown point layer.
fn world_points_json(view: &RemodelingViewData, show: &RemodelingViewerShow) -> Option<String> {
    let layers: Vec<&str> = [(show.sparse, &view.sparse_layer), (show.dense, &view.dense_layer), (show.cameras, &view.camera_layer), (show.gcps, &view.gcp_layer)].into_iter().filter_map(|(shown, layer)| layer.as_deref().filter(|_| shown)).collect();
    (!layers.is_empty()).then(|| format!("[{}]", layers.join(",")))
}

/// 📷️ Which frame the selected camera took.
fn camera_note(scene: &RemodelingSnapshot, camera_id: &str, locale: semio_plugin::Locale) -> Option<String> {
    let (stream, frame) = remodeling_camera_frame(scene, camera_id)?;
    let name = if stream.name.is_empty() { &stream.id } else { &stream.name };
    Some(format!("{}: {name}, {} {frame}", semio_plugin::surface_name(locale, "Camera", "Kamera"), semio_plugin::surface_name(locale, "frame", "Bild"), frame = frame.index))
}

/// 👁️ Pure `RemodelingSnapshot -> BuiltNode` read with the shared camera and sun, framed on the actual result.
pub fn render(scene: &RemodelingSnapshot, show: &RemodelingViewerShow, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_resources(scene, show, locale, None)
}

/// 🚚️ [`render`] naming the result mesh by content key for a receiver with window resources. A selected camera is
/// named above the surface and shows its picture, unless the window looks through it.
pub fn render_with_resources(scene: &RemodelingSnapshot, show: &RemodelingViewerShow, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    render_with_prepared_photos(scene, show, locale, requests, |_| None)
}

/// 📥️ Projects ready local thumbnails through the same Model picture layer as durable images.
pub(crate) fn render_with_prepared_photos<'a>(
    scene: &RemodelingSnapshot, show: &RemodelingViewerShow, locale: semio_plugin::Locale,
    requests: Option<&semio_plugin::WindowResourceRequests<'_>>, prepared: impl Fn(&str) -> Option<&'a [u8]>,
) -> UiAssemblyResult<BuiltNode> {
    let display = show.display();
    let mut view = if requests.is_some() { remodeling_view_data(scene, display) } else { remodeling_inline_view_data(scene, display) };
    let choice = show.inspection();
    if let (Some(by_views), Some(quality)) = (choice.by_views(), point_quality(scene)) {
        remodeling_recolour_sparse(&mut view, scene, &point_colours(&quality, by_views), if requests.is_some() { REMODELING_VIEW_CLOUD_POINTS_MAX } else { REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX });
    }
    let mut content = semio_plugin::SceneContent::default();
    let assembly = if show.mesh && show.representation != "reconstruction" { semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::remodeling_assembly_scene(scene, display, requests.is_some(), &mut content, Some(&show.selected_occurrence))? } else { None };
    let result_visible = assembly.is_none();
    let bounds = assembly.as_ref().map(|assembly| assembly.bounds).or(view.bounds);
    let result = if result_visible { match (&view.mesh_json, requests) {
        (Some(mesh), Some(_)) => Some(format!(r#""content":"{}""#, content.insert(mesh.clone())?)),
        (Some(mesh), None) => Some(format!(r#""data":{mesh}"#)),
        (None, _) => None,
    } } else { None };
    let selected = show.selected_camera.as_str();
    let maximum = if requests.is_some() { REMODELING_VIEW_CAMERAS_MAX } else { REMODELING_VIEW_INLINE_CAMERAS_MAX };
    let mut frustums = if show.cameras { remodeling_frustums(scene, bounds, selected, maximum) } else { Default::default() };
    let through = show.viewing.then(|| remodeling_view_from(scene, selected)).flatten();
    if show.photos && requests.is_some_and(semio_plugin::WindowResourceRequests::receives_content) {
        remodeling_photo_planes_with_preview(scene, bounds, selected, through.is_some(), &mut frustums, &mut content, prepared)?;
    }
    let pose = |viewport: &store::Viewport3dOrbit| semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(viewport));
    let camera_json = through.map_or_else(|| pose(&REMODELING_VIEW_VIEWPORT), |through| remodeling_camera_json(&pose(&store::Viewport3dOrbit { position: through.position, target: through.target, zoom: 1.0, up: Some(through.up) }), through.fov_degrees));
    if let Some(assembly) = assembly { frustums.meshes.extend(assembly.meshes); frustums.instances.extend(assembly.instances); }
    let mut world_scene = world3d_scene(camera_json, world_meshes_json(result, frustums.meshes), world_instances_json(scene, &view, show, frustums.instances, result_visible), remodeling_selection_json(display), &WorldSunConfig::default());
    world_scene.points_json = world_points_json(&view, show);
    world_scene.fit_json = match through {
        Some(_) => Some(format!(r#"{{"enabled":false,"revision":{}}}"#, view.revision)),
        None => bounds.map(|bounds| semio_plugin::world3d_fit_json(view.revision, 1.2, Some(bounds))),
    };
    let name = semio_plugin::surface_name(locale, "Model view", "Modellansicht");
    let surface = match requests {
        Some(requests) => {
            let pages = semio_plugin::prepare_scene_pages_with_content(SURFACE_ID, world_scene, content, requests.window_id)?;
            semio_plugin::scene_surface_from_pages(SURFACE_ID, ContractSurfaceKind::World3d, &pages, name, None, requests)?
        }
        None => semio_plugin::scene_surface(SURFACE_ID, ContractSurfaceKind::World3d, &world_scene, name, None)?,
    };
    let failed = || semio_plugin::PluginAssemblyError::new("ui.model-note", "the model view and its note could not be assembled");
    let mut notes = Vec::new();
    if let Some((id, component)) = scene.component_assembly.as_ref().filter(|_| !result_visible).and_then(|assembly| assembly.occurrence_name(&show.selected_occurrence)) {
        let message = format!("{}: {id} — {}: {component}", semio_plugin::surface_name(locale, "Occurrence", "Instanz"), semio_plugin::surface_name(locale, "Component", "Komponente"));
        let label = semio_ui_contract::Label::try_from(message.as_str()).map_err(|_| failed())?;
        notes.push(semio_ui_contract::text(label).try_id("remodeling-view-model.occurrence").map_err(|_| failed())?.try_build().map_err(|_| failed())?);
    }
    if let Some(message) = camera_note(scene, selected, locale) {
        let label = semio_ui_contract::Label::try_from(message.as_str()).map_err(|_| failed())?;
        notes.push(semio_ui_contract::text(label).try_id("remodeling-view-model.camera").map_err(|_| failed())?.try_build().map_err(|_| failed())?);
    }
    let (surface, controls) = inspected(scene, show, view.mesh_json.is_none(), locale, surface)?;
    notes.extend(controls);
    if notes.is_empty() {
        return Ok(surface);
    }
    let mut body = semio_ui_contract::column().grow(true).try_id("remodeling-view-model.body").map_err(|_| failed())?;
    for child in notes.into_iter().chain([surface]) {
        body = body.try_child(child).map_err(|_| failed())?;
    }
    body.try_build().map_err(|_| failed())
}

/// 🔎️ The inspection previews of this window, the ones the editor shows, from the window's own settings: the controls,
/// and the surface to show, a picture inspection in place of the 3D view where one is chosen and has data.
fn inspected(scene: &RemodelingSnapshot, show: &RemodelingViewerShow, meshless: bool, locale: semio_plugin::Locale, model: BuiltNode) -> UiAssemblyResult<(BuiltNode, Vec<BuiltNode>)> {
    let choice = show.inspection();
    let stored = || point_quality(scene).is_some() || depth_views(scene).is_some() || match_pairs(scene).is_some();
    let untouched = choice.by_views().is_none() && matches!(choice.picture.as_str(), "" | "photo");
    if scene.results.sparse.is_none() || (untouched && !meshless && !stored()) {
        return Ok((model, Vec::new()));
    }
    let controls = InspectionControls { controller: VIEWER_CONTROLLER_ID, prefix: "remodeling-view-model", locale };
    let pictures = controls.pictures(scene, &choice, ("3D model", "3D-Modell"), DepthFrame::Chosen)?;
    let mut nodes = pictures.controls;
    Ok(match pictures.surface {
        Some(surface) => (surface, nodes),
        None => {
            nodes.extend(controls.point_legend(scene, &choice)?);
            (model, nodes)
        }
    })
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
