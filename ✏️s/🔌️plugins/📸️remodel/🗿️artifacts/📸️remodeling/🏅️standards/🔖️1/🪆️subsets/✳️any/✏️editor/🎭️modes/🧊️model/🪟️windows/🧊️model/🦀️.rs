//! 🧊️ Remodeling play app — the Model window: the World3d scene carrying the reconstructed mesh, the
//! sparse/dense clouds, the recovered cameras as pickable frustums, the ground control points and, at the time cursor,
//! what moves.

use crate::editor::remodeling::modes::capture::windows::frames::{import_buttons, EMPTY_STATE_PADDING};
use crate::editor::remodeling::modes::model::windows::model::config::{RemodelingLayerVisibility, RemodelingModelWindowConfig};
use crate::editor::remodeling::modes::model::windows::model::motion;
use crate::editor::remodeling::modes::model::windows::model::run_view::{capture_tips, run_view_with_transaction, RunState};
use crate::editor::remodeling::modes::model::windows::model::options::{cameras, display, layers, point_colours};
use crate::editor::remodeling::transient::RemodelingTransient;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::RECONSTRUCTION_TRACE_CAMERA_MESH;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::RECONSTRUCTION_TRACE_MESH_LANE;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::RECONSTRUCTION_TRACE_POINT_MESH;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, remodeling_window_action, ui_label, ui_value_map, ui_value_text};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::face_selection::{self, FaceCamera};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::align_edits::{region_world, ALIGN_PICK_TOOLS, ALIGN_UNITS};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_camera_frame, remodeling_camera_json, remodeling_coarser_view_data, remodeling_cursor_camera, remodeling_frustums, remodeling_inline_view_data, remodeling_mesh_data_json, remodeling_photo_planes_with_preview, remodeling_placement_transform, remodeling_selection_json, remodeling_view_data, remodeling_view_from, RemodelingViewData, REMODELING_VIEW_CLOUD_POINTS_MAX, REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX, REMODELING_VIEW_CAMERAS_MAX, REMODELING_VIEW_INLINE_CAMERAS_MAX};
use semio_ui_contract::{Buildable, HasBase, HasChildren, HasStackLayout, SpaceToken};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_mesh_content_handle_parts, FrameRef, MediaStream, RemodelingSnapshot};
use semio_plugin::world3d_scene;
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
pub const REMODELING_MESH_ID: &str = "remodeling-result";
const INLINE_COARSER_STEPS: u32 = 4;
/// 📏️ The pick mode of the armed `measure` utility while no alignment tool is active.
pub const MEASURE_TOOL: &str = "measure";
/// 🔲️ The id of the region box among the target volumes.
pub const REMODELING_REGION_VOLUME_ID: &str = "remodeling-region";
/// 👆️ Colour of the picked points.
const PICK_RGB: [u8; 3] = [255, 0, 200];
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
        utilities: ["select", "selectMarquee", "selectLasso", "measure", "sculpt"].iter().map(|id| UtilityRef::from(*id)).collect(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// ☑️ The live chrome measures for this window, collected from its own `☑️options/*`.
pub fn window_measures(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, labels: &RemodelingLabels) -> Vec<WindowMeasure> {
    let meshed = remodeling_mesh_content_handle_parts(&scene.results.mesh.mesh).is_some();
    let representation = semio_plugin::WindowMeasure::Select {
        id: "remodeling-measure-geometry".into(), label: Some(labels.geometry_representation.into()),
        value: format!("geometry:{}", if scene.component_assembly.is_none() || config.view.representation == "reconstruction" { "reconstruction" } else { "components" }),
        items: vec![
            semio_plugin::MeasureSelectItem { id: "remodeling-geometry-components".into(), value: "geometry:components".into(), label: labels.reusable_components.into() },
            semio_plugin::MeasureSelectItem { id: "remodeling-geometry-reconstruction".into(), value: "geometry:reconstruction".into(), label: labels.reconstruction.into() },
        ], on_change: semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::remodeling_window_action("setDisplayMode", None),
    };
    vec![layers::measure(&config.layers, meshed, labels), representation, display::measure(&config.view, labels), cameras::measure(&config.view, labels)]
}
//#endregion 🔖️Definition

//#region 🔖️Scene
/// 🧊️ The mesh lane: the reconstruction trace markers first, at the indices `instance3d` trace records
/// name (`RECONSTRUCTION_TRACE_MESH_LANE`), then the entry of the result mesh when one exists.
fn world_meshes_json(view: &RemodelingViewData, result: Option<String>, frustums: Vec<String>) -> String {
    let marker = |lane: u32, mesh: semio_framework::MeshData| format!(r#"{{"id":"{}","data":{}}}"#, RECONSTRUCTION_TRACE_MESH_LANE[lane as usize], remodeling_mesh_data_json(&mesh));
    let mut meshes = vec![marker(RECONSTRUCTION_TRACE_POINT_MESH, trace_point_marker()), marker(RECONSTRUCTION_TRACE_CAMERA_MESH, trace_camera_marker())];
    if let Some(mesh) = result {
        meshes.push(format!(r#"{{"id":"{REMODELING_MESH_ID}",{mesh}}}"#));
    }
    meshes.extend(frustums);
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

fn world_instances_json(scene: &RemodelingSnapshot, view: &RemodelingViewData, config: &RemodelingModelWindowConfig, frustums: Vec<String>, result_visible: bool) -> String {
    let (position, rotation, scale) = remodeling_placement_transform(&scene.placement);
    let mesh = (config.layers.mesh && result_visible && view.mesh_json.is_some()).then(|| json!({ "id": REMODELING_MESH_ID, "meshId": REMODELING_MESH_ID, "position": position, "rotation": rotation, "scale": scale, "selected": false, "hovered": false }).to_string());
    format!("[{}]", mesh.into_iter().chain(frustums).collect::<Vec<_>>().join(","))
}

/// ☁️ `World3dScene.points_json`: the stored sparse and dense clouds, the recovered cameras and the
/// control points the layer toggles admit. A running reconstruction shows its cameras and points
/// through the framework `toolRunTrace` lane until they are stored.
fn world_points_json(view: &RemodelingViewData, config: &RemodelingModelWindowConfig, moving: &[String]) -> Option<String> {
    let shown = |choice| RemodelingLayerVisibility::shown(choice, view.mesh_json.is_some());
    let layers: Vec<&str> = [(shown(config.layers.sparse), &view.sparse_layer), (shown(config.layers.dense), &view.dense_layer), (shown(config.layers.cameras), &view.camera_layer), (config.layers.gcps, &view.gcp_layer)]
        .into_iter()
        .filter_map(|(shown, layer)| layer.as_deref().filter(|_| shown))
        .chain(moving.iter().map(String::as_str))
        .collect();
    (!layers.is_empty()).then(|| format!("[{}]", layers.join(",")))
}

/// 👆️ Whether the active alignment tool asks for points on the mesh.
fn picking(cursor: &RemodelingTransient) -> bool {
    cursor.align_tool.as_deref().is_some_and(|tool| tool == MEASURE_TOOL || ALIGN_PICK_TOOLS.iter().any(|(name, _)| *name == tool))
}

/// 📏️ The measured length between the two picked points as the annotation of the scene, in the chosen distance unit.
fn measurement(scene: &RemodelingSnapshot, cursor: &RemodelingTransient) -> Option<semio_plugin::World3dAnnotationLayer> {
    if cursor.align_tool.as_deref().is_some_and(|tool| tool != MEASURE_TOOL && tool != "scale") {
        return None;
    }
    let &[first, second] = cursor.align_points.as_chunks::<3>().0 else { return None };
    let (from, to) = (scene.placement.world(first), scene.placement.world(second));
    let (en, de) = distance_texts((0..3).map(|axis| (to[axis] - from[axis]).powi(2)).sum::<f64>().sqrt(), cursor.align_unit.as_deref())?;
    (from != to).then(|| semio_plugin::World3dAnnotationLayer::new(vec![semio_plugin::World3dAnnotation::Dimension(semio_plugin::World3dDimension { id: "remodeling-measure".into(), from, to, offset: [0.0; 3], text: semio_plugin::World3dText::new(en, de), tone: semio_plugin::World3dTone::Primary, color: None })]))
}

/// 📏️ A length of `metres` in `unit` (metres when none or unknown is chosen), as English and German text.
pub fn distance_texts(metres: f64, unit: Option<&str>) -> Option<(String, String)> {
    let &(name, factor) = ALIGN_UNITS.iter().find(|(name, _)| Some(*name) == unit).unwrap_or(&ALIGN_UNITS[0]);
    let decimals = match name {
        "mm" => 0,
        "cm" => 1,
        _ => 3,
    };
    let value = format!("{:.decimals$}", metres / factor);
    metres.is_finite().then(|| (format!("{value} {name}"), format!("{} {name}", value.replace('.', ","))))
}

/// 📏️ The buttons under a finished measurement.
fn measure_actions() -> semio_plugin::UiAssemblyResult<Vec<(&'static str, &'static str, &'static str, semio_plugin::UiValue)>> {
    Ok(vec![
        ("remodeling-model.measure-clear", "Clear measurement", "Messung löschen", ui_value_map([("tool", ui_value_text("clearMeasure")?)])?),
        ("remodeling-model.measure-scale", "Use as known length", "Als bekannte Länge verwenden", ui_value_map([("tool", ui_value_text("measureScale")?)])?),
    ])
}

/// 👆️ The markers of the picked points.
fn pick_layer(scene: &RemodelingSnapshot, cursor: &RemodelingTransient) -> Option<String> {
    let points: Vec<[f64; 3]> = cursor.align_points.as_chunks::<3>().0.iter().map(|point| scene.placement.world(*point)).collect();
    let positions: Vec<u8> = points.iter().flatten().flat_map(|value| (*value as f32).to_le_bytes()).collect();
    let colors: Vec<u8> = points.iter().flat_map(|_| PICK_RGB).collect();
    (!points.is_empty()).then(|| json!({ "id": "remodeling-picks", "positionsB64": base64_codec::base64_standard_encode(positions), "colorsB64": base64_codec::base64_standard_encode(colors), "size": 14.0, "sizeAttenuation": false }).to_string())
}

/// 🔲️ The region box as a World3d target volume; it takes handles while the region tool is active.
fn region_volume(scene: &RemodelingSnapshot, cursor: &RemodelingTransient) -> Option<String> {
    let (center, rotation, size) = region_world(&scene.placement, scene.region.as_ref()?);
    let locked = cursor.align_tool.as_deref() != Some("region");
    (!picking(cursor)).then(|| format!("[{}]", json!({ "id": REMODELING_REGION_VOLUME_ID, "origin": center, "orientation": rotation, "scale": size, "color": "#f472b6", "hidden": false, "locked": locked })))
}

/// 💬️ What the active alignment tool waits for.
fn pick_prompt(cursor: &RemodelingTransient, placement_scale: f64, locale: semio_plugin::Locale) -> Option<String> {
    let tool = cursor.align_tool.as_deref()?;
    if tool == MEASURE_TOOL {
        let (en, de) = match cursor.align_points.as_chunks::<3>().0 {
            [] => ("Measure: click a first point on the model.".to_string(), "Messen: einen ersten Punkt auf dem Modell anklicken.".to_string()),
            [_] => ("Measure: click a second point.".to_string(), "Messen: einen zweiten Punkt anklicken.".to_string()),
            [first, second, ..] => {
                let length = (0..3).map(|axis| (second[axis] - first[axis]).powi(2)).sum::<f64>().sqrt() * placement_scale;
                let (en, de) = distance_texts(length, cursor.align_unit.as_deref())?;
                (format!("Distance: {en}. Click to measure again. Real sizes need a known length."), format!("Abstand: {de}. Klicken, um neu zu messen. Wirkliche Maße brauchen eine bekannte Länge."))
            }
        };
        return Some(semio_plugin::surface_name(locale, &en, &de).to_string());
    }
    let (_, wanted) = ALIGN_PICK_TOOLS.iter().find(|(name, _)| *name == tool)?;
    let have = cursor.align_points.len() / 3;
    let (en, de) = match tool {
        "scale" if have >= *wanted => ("Both points are picked. Type the distance in the Align and region tab.", "Beide Punkte sind gewählt. Geben Sie den Abstand im Reiter Ausrichten und Bereich ein."),
        "scale" => ("Set scale: click two points whose real distance you know.", "Maßstab: zwei Punkte anklicken, deren wirklicher Abstand bekannt ist."),
        "ground" => ("Set ground: click three points on the ground.", "Boden: drei Punkte auf dem Boden anklicken."),
        _ => ("Set origin: click the point that becomes the origin.", "Ursprung: den Punkt anklicken, der der Ursprung wird."),
    };
    Some(format!("{} ({have}/{wanted})", semio_plugin::surface_name(locale, en, de)))
}

/// 🫙️ Why the window shows no mesh.
fn missing_mesh_reason(view: &RemodelingViewData, has_media: bool, locale: semio_plugin::Locale) -> String {
    if view.bounds.is_some() {
        semio_plugin::surface_name(locale, "No mesh was reconstructed yet. The view shows the points and cameras found so far.", "Noch kein Netz rekonstruiert. Die Ansicht zeigt die bisher gefundenen Punkte und Kameras.").to_string()
    } else if has_media {
        semio_plugin::surface_name(locale, "Nothing reconstructed yet. Create the model.", "Noch nichts rekonstruiert. Modell erstellen.").to_string()
    } else {
        semio_plugin::surface_name(locale, "Nothing reconstructed yet. Import photos or a video, then create the model.", "Noch nichts rekonstruiert. Fotos oder ein Video importieren, dann das Modell erstellen.").to_string()
    }
}

/// 🎯️ Resolves the selected recovered camera, falling back to the current photo.
pub fn selected_camera(scene: &RemodelingSnapshot, cursor: &RemodelingTransient) -> Option<String> {
    match cursor.selected_camera.as_deref() {
        Some(id) => scene.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.camera_id == id).map(|pose| pose.camera_id.clone()),
        None => remodeling_cursor_camera(scene, cursor.stream_id.as_deref(), cursor.frame_index),
    }
}

/// 📷️ Which frame the selected camera took.
fn camera_note(scene: &RemodelingSnapshot, camera_id: &str, locale: semio_plugin::Locale) -> Option<String> {
    let (stream, frame) = remodeling_camera_frame(scene, camera_id)?;
    let stream_name = if stream.name.is_empty() { stream.id.as_str() } else { stream.name.as_str() };
    let name = scene.frame_priors.iter().find(|prior| prior.asset_id == frame.asset_id).map(|prior| prior.file_name.as_str()).filter(|name| !name.trim().is_empty()).unwrap_or(stream_name);
    let index = frame.index;
    Some(format!("{}: {name}, {} {index}", semio_plugin::surface_name(locale, "Camera", "Kamera"), semio_plugin::surface_name(locale, "frame", "Bild")))
}

/// 🎯️ Editable camera centre constraints for the next reconstruction.
pub fn camera_position_measure(scene: &RemodelingSnapshot, cursor: &RemodelingTransient, locale: semio_plugin::Locale) -> Option<WindowMeasure> {
    if cursor.selected_camera.is_some() {
        let camera = selected_camera(scene, cursor)?;
        let (stream, frame) = remodeling_camera_frame(scene, &camera)?;
        return camera_position_measure_for_frame(scene, stream, frame, locale);
    }
    let stream_id = cursor.stream_id.as_deref()?;
    let stream = scene.streams.iter().find(|stream| stream.id == stream_id)?;
    let frame = stream.frames.iter().find(|frame| frame.index == cursor.frame_index)?;
    camera_position_measure_for_frame(scene, stream, frame, locale)
}

/// 🎚️ Builds the same camera centre editor for a photo in either window.
pub(crate) fn camera_position_measure_for_frame(scene: &RemodelingSnapshot, stream: &MediaStream, frame: &FrameRef, locale: semio_plugin::Locale) -> Option<WindowMeasure> {
    use semio_framework_value::DslValue;
    let position = scene.frame_priors.iter().find(|prior| prior.asset_id == frame.asset_id).and_then(|prior| prior.pose.as_ref()).map(|pose| pose.position).or_else(|| scene.reconstructed_camera_for(&stream.id, frame.index).map(|pose| pose.translation.map(f64::from)))?;
    let children = [("x", "X"), ("y", "Y"), ("z", "Z")].into_iter().zip(position).map(|((axis, label), value)| {
        let args = DslValue::object([
            ("streamId".to_string(), DslValue::String(stream.id.clone())),
            ("assetId".to_string(), DslValue::String(frame.asset_id.clone())),
            ("axis".to_string(), DslValue::String(axis.into())),
        ]);
        WindowMeasure::Number { id: format!("remodeling-model.camera-position.{axis}"), label: Some(label.into()), value, min: None, max: None, step: Some(0.001), ready: None, loading: None, waiting: None, disabled: None, on_change: remodeling_window_action("setCameraPosition", Some(args)) }
    }).collect();
    let label = semio_plugin::surface_name(locale, "Next run camera position", "Kameraposition für nächsten Lauf");
    Some(WindowMeasure::Group { id: "remodeling-model.camera-position".into(), label: label.into(), default_open: Some(true), active_utility_id: None, value: None, min: None, max: None, step: None, ready: None, loading: None, waiting: None, on_change: None, children })
}

/// 🖱️ The selection of the window: the paint mode, the operand pick while a tool asks for points, and the region handles.
fn selection_json(config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, faces: Option<&FaceMode>) -> String {
    let base = remodeling_selection_json(config.view.display());
    let extra = if let Some(mode) = faces {
        let (x_axis, y_axis) = mode.camera.screen_axes();
        let plane = json!({ "origin": mode.camera.target, "xAxis": x_axis, "yAxis": y_axis });
        format!(r#""engagementSessionActive":true,"engagementDrag":true,"engagementPlane":{plane},"targets":{{"mesh":false,"vertex":false,"edge":false,"face":false,"exclusive":true}},"selectionMode":"face","granularity":"face","activeObjectId":"{REMODELING_MESH_ID}","componentIds":{}"#, json!(mode.selected))
    } else if picking(cursor) {
        r#""toolPick":{"accept":["solid"],"picked":[]}"#.to_string()
    } else if cursor.align_tool.as_deref() == Some("region") {
        format!(r#""targetVolumeIds":["{REMODELING_REGION_VOLUME_ID}"]"#)
    } else {
        return base;
    };
    base.strip_suffix('}').map_or_else(|| base.clone(), |open| format!("{open},{extra}}}"))
}

/// 🧊️ [`render_with_resources`] for a receiver without window resources: the coarse mesh travels inline.
pub fn render(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_with_resources(scene, config, cursor, locale, None)
}

/// 📷️ The view the window declares: the camera of the time cursor while it looks through it, else its own.
pub fn face_camera(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient) -> FaceCamera {
    let through = config.view.viewing.then(|| remodeling_view_from(scene, &selected_camera(scene, cursor).unwrap_or_default())).flatten();
    match through {
        Some(through) => FaceCamera { eye: through.position, target: through.target, up: through.up, orthographic: false },
        None => FaceCamera { eye: config.camera.position, target: config.camera.target, up: config.camera.up.unwrap_or([0.0, 0.0, 1.0]), orthographic: false },
    }
}

/// 🔺️ What a window whose utility picks faces shows and asks of the host.
struct FaceMode {
    selected: Vec<u32>,
    camera: FaceCamera,
    lasso: bool,
}

/// 🗝️ The face mode of the window; `None` while no face is pickable.
fn face_mode(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, view: &RemodelingViewData, faces: Option<bool>) -> Option<FaceMode> {
    let lasso = faces.filter(|_| config.layers.mesh && view.mesh_json.is_some() && !picking(cursor))?;
    let key = face_selection::mesh_key(&scene.results.mesh.mesh.child_id);
    let selected = (cursor.face_mesh == key).then(|| face_selection::decode_faces(&cursor.faces)).flatten().unwrap_or_default();
    Some(FaceMode { selected, camera: face_camera(scene, config, cursor), lasso })
}

/// ✏️ The outline of the gesture being drawn: the rectangle between its corners, or the closed lasso path.
fn face_outline(mode: &FaceMode, cursor: &RemodelingTransient) -> Option<String> {
    let points = cursor.face_stroke.as_chunks::<3>().0;
    let (&first, &last) = (points.first()?, points.last()?);
    let corners = if mode.lasso {
        points.to_vec()
    } else {
        let right = mode.camera.screen_axes().0;
        let across: f64 = (0..3).map(|axis| (last[axis] - first[axis]) * right[axis]).sum();
        let beside = |from: [f64; 3], sign: f64| std::array::from_fn(|axis| from[axis] + sign * across * right[axis]);
        vec![first, beside(first, 1.0), last, beside(last, -1.0)]
    };
    let segments: Vec<serde_json::Value> = (0..corners.len()).map(|at| json!({ "kind": "segment", "from": corners[at], "to": corners[(at + 1) % corners.len()] })).collect();
    Some(json!(segments).to_string())
}

/// 📝️ What is selected and which keys act on it.
fn face_note(selected: usize, locale: semio_plugin::Locale) -> String {
    if selected == 0 {
        return semio_plugin::surface_name(locale, "Click a face or drag around faces; Shift adds, Ctrl removes. Wireframe also selects hidden faces.", "Eine Fläche anklicken oder Flächen umfahren; Umschalt fügt hinzu, Strg entfernt. Drahtgitter wählt auch verdeckte Flächen.").to_string();
    }
    let selected_label = match selected {
        1 => semio_plugin::surface_name(locale, "face selected", "Fläche ausgewählt"),
        _ => semio_plugin::surface_name(locale, "faces selected", "Flächen ausgewählt"),
    };
    let keys = semio_plugin::surface_name(locale, "Delete removes them, L selects the connected part, Shift+G grows, Ctrl+I inverts.", "Entf löscht sie, L wählt das zusammenhängende Teil, Umschalt+G erweitert, Strg+I kehrt um.");
    format!("{selected} {selected_label}. {keys}")
}

/// 🚚️ Renders the window. A receiver of resource content gets the result mesh named by its content key, so it is
/// fetched in bounded pages and not sent again when only the camera or a layer changes; any other receiver gets
/// the coarse mesh.
pub fn render_with_resources(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_picking_faces(scene, config, cursor, locale, requests, None, None, false)
}

/// 🔺️ [`render_with_resources`] of a window whose armed utility picks faces of the result mesh. Faces are pickable only on
/// the copy a receiver of resource content shows: the inline copy is another reduction of the mesh.
pub fn render_picking_faces(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>, faces: Option<bool>, run: Option<RunState<'_>>, open_transaction: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_picking_faces_with_previews(scene, config, cursor, locale, requests, faces, run, open_transaction, None)
}

/// 🖼️ Renders Model using previews held by its mounted instance owner.
pub fn render_picking_faces_with_previews<'a>(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>, faces: Option<bool>, run: Option<RunState<'_>>, open_transaction: bool, prepared: Option<&dyn Fn(&str) -> Option<&'a [u8]>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let display = config.view.display();
    let receives = requests.is_some_and(semio_plugin::WindowResourceRequests::receives_content);
    let mut view = if receives { remodeling_view_data(scene, display) } else { remodeling_inline_view_data(scene, display) };
    point_colours::recolour(&mut view, scene, cursor, if receives { REMODELING_VIEW_CLOUD_POINTS_MAX } else { REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX });
    let name = semio_plugin::surface_name(locale, "Model view", "Modellansicht");
    let (view, surface, coarser) = match requests {
        Some(requests) => {
            let (world_scene, content) = world(scene, config, cursor, &view, receives, faces, prepared)?;
            let pages = semio_plugin::prepare_scene_pages_with_content(REMODELING_PLAY_SURFACE_MAIN, world_scene, content, requests.window_id)?;
            let surface = semio_plugin::scene_surface_from_pages(REMODELING_PLAY_SURFACE_MAIN, ContractSurfaceKind::World3d, &pages, name, None, requests)?;
            (view, surface, false)
        }
        None => inline_surface(scene, config, cursor, view, name)?,
    };
    let failed = || semio_plugin::PluginAssemblyError::new("ui.model-note", "the model view and its note could not be assembled");
    let note = |id: &str, message: String| semio_ui_contract::text(ui_label(message)?).try_id(id).map_err(|_| failed())?.try_build().map_err(|_| failed());
    let mut notes = Vec::new();
    if let Some(mode) = face_mode(scene, config, cursor, &view, faces).filter(|_| requests.is_some_and(semio_plugin::WindowResourceRequests::receives_content)) {
        notes.push(note("remodeling-model.faces", face_note(mode.selected.len(), locale))?);
    }
    let guided = run_view_with_transaction(scene, run, locale, open_transaction)?;
    let idle = guided.is_empty();
    notes.extend(guided);
    if view.mesh_json.is_none() {
        if idle {
            notes.push(note("remodeling-model.reason", missing_mesh_reason(&view, !scene.streams.is_empty(), locale))?);
        }
        if view.bounds.is_none() && scene.streams.is_empty() {
            let mut actions = semio_ui_contract::row().wrap(true).gap(SpaceToken::Sm).try_id("remodeling-model.import-actions").map_err(|_| failed())?;
            for button in import_buttons("remodeling-model", semio_plugin::surface_name(locale, "Import photos", "Fotos importieren"), semio_plugin::surface_name(locale, "Import video", "Video importieren"))? {
                actions = actions.try_child(button).map_err(|_| failed())?;
            }
            let (action, _) = remodeling_action("importModel", None)?;
            let model = semio_ui_contract::button(ui_label(semio_plugin::surface_name(locale, "Import model", "Modell importieren"))?).try_id("remodeling-model.import-model").map_err(|_| failed())?.try_on(semio_ui_contract::Trigger::Activate, action).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
            notes.push(actions.try_child(model).map_err(|_| failed())?.try_build().map_err(|_| failed())?);
            for (index, tip) in capture_tips(locale).into_iter().enumerate() {
                notes.push(note(&format!("remodeling-model.tip.{index}"), tip)?);
            }
        }
    } else if coarser {
        notes.push(note("remodeling-model.coarser", semio_plugin::surface_name(locale, "Shown coarser so it fits this view.", "Vergröbert dargestellt, damit es in diese Ansicht passt.").to_string())?);
    }
    if let Some(message) = pick_prompt(cursor, scene.placement.scale, locale) {
        notes.push(note("remodeling-model.pick", message)?);
    }
    if measurement(scene, cursor).is_some() && cursor.align_tool.as_deref() == Some(MEASURE_TOOL) {
        let mut actions = semio_ui_contract::row().wrap(true).gap(SpaceToken::Sm).try_id("remodeling-model.measure-actions").map_err(|_| failed())?;
        for (id, en, de, arguments) in measure_actions()? {
            let (action, args) = remodeling_action("alignTool", Some(arguments))?;
            let button = semio_ui_contract::button(ui_label(semio_plugin::surface_name(locale, en, de))?).try_id(id).map_err(|_| failed())?.try_on_with(semio_ui_contract::Trigger::Activate, action, args.ok_or_else(failed)?).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
            actions = actions.try_child(button).map_err(|_| failed())?;
        }
        notes.push(actions.try_build().map_err(|_| failed())?);
    }
    if let Some((id, component)) = scene.component_assembly.as_ref().filter(|_| shows_assembly(config, cursor, faces)).and_then(|assembly| assembly.occurrence_name(&config.view.selected_occurrence)) {
        let message = format!("{}: {id} — {}: {component}", semio_plugin::surface_name(locale, "Occurrence", "Instanz"), semio_plugin::surface_name(locale, "Component", "Komponente"));
        notes.push(note("remodeling-model.occurrence", message)?);
    }
    if let Some(message) = selected_camera(scene, cursor).and_then(|camera_id| camera_note(scene, &camera_id, locale)) {
        notes.push(note("remodeling-model.camera", message)?);
    }
    if idle {
        notes.extend(point_colours::notes(scene, cursor, locale, view.mesh_json.is_none())?);
    }
    if notes.is_empty() {
        return Ok(surface);
    }
    let mut body = semio_ui_contract::column().grow(true).try_id("remodeling-model.body").map_err(|_| failed())?;
    if view.mesh_json.is_none() {
        body = body.padding(EMPTY_STATE_PADDING);
    }
    for child in notes.into_iter().chain([surface]) {
        body = body.try_child(child).map_err(|_| failed())?;
    }
    body.try_build().map_err(|_| failed())
}

fn shows_assembly(config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, faces: Option<bool>) -> bool {
    config.layers.mesh && config.view.representation != "reconstruction" && !picking(cursor) && faces.is_none()
}

/// 🌍️ The World3d scene of one view of the reconstruction, its mesh named by content or carried as data.
fn world<'a>(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, view: &RemodelingViewData, by_content: bool, faces: Option<bool>, prepared: Option<&dyn Fn(&str) -> Option<&'a [u8]>>) -> semio_plugin::UiAssemblyResult<(semio_plugin::World3dScene, semio_plugin::SceneContent)> {
    let camera_json = semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&config.camera));
    let mut content = semio_plugin::SceneContent::default();
    let mode = face_mode(scene, config, cursor, view, faces).filter(|_| by_content);
    let assembly = if shows_assembly(config, cursor, faces) { semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::remodeling_assembly_scene(scene, config.view.display(), by_content, &mut content, Some(&config.view.selected_occurrence))? } else { None };
    let result_visible = assembly.is_none();
    let bounds = assembly.as_ref().map(|assembly| assembly.bounds).or(view.bounds);
    let result = if result_visible { match &view.mesh_json {
        Some(mesh) if by_content => Some(format!(r#""content":"{}""#, content.insert(mesh.clone())?)),
        Some(mesh) => Some(format!(r#""data":{mesh}"#)),
        None => None,
    } } else { None };
    let selected = selected_camera(scene, cursor).unwrap_or_default();
    let maximum = if by_content { REMODELING_VIEW_CAMERAS_MAX } else { REMODELING_VIEW_INLINE_CAMERAS_MAX };
    let cameras = RemodelingLayerVisibility::shown(config.layers.cameras, view.mesh_json.is_some()) && !picking(cursor);
    let mut frustums = if cameras { remodeling_frustums(scene, bounds, &selected, maximum) } else { Default::default() };
    let through = config.view.viewing.then(|| remodeling_view_from(scene, &selected)).flatten();
    if by_content && RemodelingLayerVisibility::shown(config.layers.photos, view.mesh_json.is_some()) && !picking(cursor) {
        if let Some(prepared) = prepared {
            remodeling_photo_planes_with_preview(scene, bounds, &selected, through.is_some(), &mut frustums, &mut content, prepared)?;
        } else {
            remodeling_photo_planes_with_preview(scene, bounds, &selected, through.is_some(), &mut frustums, &mut content, |_| None)?;
        }
    }
    let camera_json = through.map_or_else(|| camera_json.clone(), |through| {
        let posed = store::Viewport3dOrbit { position: through.position, target: through.target, zoom: config.camera.zoom, up: Some(through.up) };
        remodeling_camera_json(&semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&posed)), through.fov_degrees)
    });
    if let Some(assembly) = assembly { frustums.meshes.extend(assembly.meshes); frustums.instances.extend(assembly.instances); }
    let mut world_scene = world3d_scene(camera_json, world_meshes_json(view, result, frustums.meshes), world_instances_json(scene, view, config, frustums.instances, result_visible), selection_json(config, cursor, mode.as_ref()), &WorldSunConfig::default());
    let mut moving = if config.layers.motion { motion::point_layers(scene, cursor.stream_id.as_deref(), cursor.frame_index, RemodelingLayerVisibility::shown(config.layers.cameras, view.mesh_json.is_some())) } else { Vec::new() };
    moving.extend(pick_layer(scene, cursor));
    world_scene.target_volumes_json = region_volume(scene, cursor);
    if let Some(layer) = measurement(scene, cursor) {
        world_scene = world_scene.with_annotations(layer).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.model-measure", "the measurement could not be drawn"))?;
    }
    if cursor.align_tool.as_deref() == Some("region") {
        world_scene.interaction_json = Some(r#"{"activeUtility":"transform"}"#.to_string());
    }
    world_scene.points_json = world_points_json(view, config, &moving);
    world_scene.engagement_preview_json = mode.as_ref().and_then(|mode| face_outline(mode, cursor));
    world_scene.fit_json = match through.is_some() || mode.is_some() {
        true => Some(format!(r#"{{"enabled":false,"revision":{}}}"#, view.revision)),
        false => bounds.map(|bounds| semio_plugin::world3d_fit_json(view.revision, 1.2, Some(bounds))),
    };
    Ok((world_scene, content))
}

/// 🪶️ The surface of a receiver without window resources: the coarse view, made coarser until it fits one publication.
fn inline_surface(scene: &RemodelingSnapshot, config: &RemodelingModelWindowConfig, cursor: &RemodelingTransient, mut view: RemodelingViewData, name: &str) -> semio_plugin::UiAssemblyResult<(RemodelingViewData, semio_plugin::BuiltNode, bool)> {
    for steps in 1..=INLINE_COARSER_STEPS {
        let (world_scene, _) = world(scene, config, cursor, &view, false, None, None)?;
        if let Some(surface) = semio_plugin::plugin_app_close_prelude::scene_surface_within_credits(REMODELING_PLAY_SURFACE_MAIN, ContractSurfaceKind::World3d, &world_scene, name, None)? {
            return Ok((view, surface, steps > 1));
        }
        view = remodeling_coarser_view_data(scene, config.view.display(), steps);
        point_colours::recolour(&mut view, scene, cursor, REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX >> (2 * steps));
    }
    let (world_scene, _) = world(scene, config, cursor, &view, false, None, None)?;
    let surface = semio_plugin::scene_surface(REMODELING_PLAY_SURFACE_MAIN, ContractSurfaceKind::World3d, &world_scene, name, None)?;
    Ok((view, surface, true))
}
//#endregion 🔖️Scene

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️model-previews.rs"]
mod model_preview_tests;
//#endregion 🧪️Tests
