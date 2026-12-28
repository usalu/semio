//! 🌐️ Lowpoly play app — the Model window: the live 3D world-3d mesh scene (every mesh-editing/
//! transform/UV-unwrap operation runs here). The app-wide paint tools also accept gestures from the UV
//! window.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{document_object_row_id, document_target_row_id, is_paint_tool, LowpolyView, LowpolyWorldSelection, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN};
use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh, VertexId};
use semio_s_artifact_lowpoly_lowpoly_kit::gumball::{self, LowpolyPivot};
use crate::lowpoly_window_measures;
use semio_s_artifact_lowpoly_lowpoly_kit::framing;
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{LowpolyOperation, OPERATION_PARAM};
use semio_s_artifact_lowpoly_lowpoly_model::axes::{to_view, view_rotation};
use semio_plugin::{scene_surface, world3d_scene, InteractionRef, PluginAssemblyError, SurfaceKind, UtilityRef, WindowEngagementSlot, WindowKindDefinition, WindowMeasure, WindowOptions};

//#region 🔖️Constants
pub const LOWPOLY_PLAY_WINDOW_MAIN: &str = "lowpoly-main";
pub const LOWPOLY_PLAY_BODY_MAIN: &str = "lowpoly.play.main";
const LOWPOLY_PLAY_SURFACE_MAIN: &str = "lowpoly.play.main";
/// 🧰️ The transform gumball utility a Model window falls back to when the host hasn't set an active utility.
pub const LOWPOLY_TRANSFORM_UTILITY_DEFAULT: &str = "move";

/// 📇️ Every action this window scopes — the canvas paint gestures it shares with the UV window; the whole-artifact verbs are commands.
pub const LOWPOLY_MAIN_ACTIONS: &[&str] = &["paintFill", "fillBucket", "worldPointerDown", "worldPointerMove", "worldPointerUp", "canvasEscape"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::lowpoly::create_lowpoly_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: LOWPOLY_PLAY_WINDOW_MAIN.into(),
        label: semio_ui_locale::LocalizedLabel::native("Model", "Modell"),
        body_key: LOWPOLY_PLAY_BODY_MAIN.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "lowpoly-model".into(),
        options: WindowOptions { measures: Vec::new(), engagement: WindowEngagementSlot::None },
        actions: Vec::new(),
        utilities: ["move", "rotate", "scale"].iter().map(|id| UtilityRef::from(*id)).collect(),
        interactions: vec![InteractionRef::new(MESH_INTERACTION_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The live chrome measures for this window, collected from the app-level `🛠️options/*` shared by
/// both windows (see the master ticket's TEMPLATE.md §12.2 pattern).
pub fn window_measures(config: &LowpolyConfig, labels: &LowpolyLabels) -> Vec<WindowMeasure> {
    lowpoly_window_measures(config, labels, &semio_s_artifact_lowpoly_lowpoly_options::select::SelectState::default())
}
//#endregion 🔖️Definition

//#region 🔖️Scene
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the mesh domain's selection/hover is
/// framework-owned `InteractionState` now, never `LowpolyConfig` — and `ArtifactApp::render` (unlike
/// `handle`/`copy_fragment`/`cut_operations`) is not threaded an `InteractionView` this wave, so this
/// scene JSON can no longer embed a live selection/hover/gumball summary itself (deleted:
/// `granularity`/`targets`/`componentIds`/`selectionMode`/`selectionMergeMode`/`hoveredComponent`/
/// `gumballActive`/`gumballTarget`, plus the per-instance `selected`/`hovered` flags below). The shell
/// renders every peer's (and the local) selection/hover generically off the SAME "mesh" domain this
/// window declares via `.window_kind_interactions` — see `📋️master.md`'s UI section ("scene payloads
/// fed from InteractionView") — so this app never needs to re-embed it.
///
/// 🕹️ 2026-09-17 (ticket 26/08/29/LOWPOLY-END-TO-END-COMMANDS-IO-AND-MUTATIONS): `render_with_request_context`
/// now threads the live `InteractionView`, so the scene carries what `World3dHost` needs to pick and
/// paint the mesh domain — `targets`/`selectionMode` (the granularity the next pick addresses),
/// `componentIds` on the active object, the selected object `ids`, and the gumball anchor.
fn world_selection_json_for(view: LowpolyView<'_>, loaded: &LowpolyDocument, active_control: &str, selection: &LowpolyWorldSelection) -> String {
    let config = view.config;
    let paint = is_paint_tool(active_control);
    let interaction_mode = if paint { "paint" } else { "model" };
    let granularity = selection.granularity.as_str();
    let object_level = granularity == MESH_GRANULARITY_OBJECT;
    let host_mode = if object_level { "mesh" } else { granularity };
    let targets = semio_framework_value::DslValue::object([
        ("mesh".to_string(), semio_framework_value::DslValue::Bool(object_level)),
        ("vertex".to_string(), semio_framework_value::DslValue::Bool(granularity == "vertex")),
        ("edge".to_string(), semio_framework_value::DslValue::Bool(granularity == "edge")),
        ("face".to_string(), semio_framework_value::DslValue::Bool(granularity == "face")),
    ]);
    let params = semio_s_artifact_lowpoly_lowpoly_view::utility_params_value(config);
    let pivot = gumball_pivot(view, loaded, selection);
    let operation = LowpolyOperation::read(&params, OPERATION_PARAM);
    let mut entries = vec![
        ("transformMode".to_string(), semio_framework_value::DslValue::String(active_control.to_string())),
        ("interactionMode".to_string(), semio_framework_value::DslValue::String(interaction_mode.to_string())),
        ("activeObjectId".to_string(), semio_framework_value::DslValue::String(selection.active_object_id.clone())),
        ("showEdges".to_string(), semio_framework_value::DslValue::Bool(config.show_edges || matches!(shading(&params).as_str(), "wireframe" | "xray" | "orientation"))),
        ("shading".to_string(), semio_framework_value::DslValue::String(shading(&params))),
        ("targets".to_string(), targets),
        ("selectionMode".to_string(), semio_framework_value::DslValue::String(host_mode.to_string())),
        ("granularity".to_string(), semio_framework_value::DslValue::String(host_mode.to_string())),
        ("ids".to_string(), semio_framework_value::DslValue::Array(selection.object_ids.iter().cloned().map(semio_framework_value::DslValue::String).collect())),
        ("componentIds".to_string(), semio_framework_value::DslValue::Array(selection.component_ids.iter().map(|id| semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(u64::from(*id)))).collect())),
        ("componentSelectionIds".to_string(), semio_framework_value::ToValue::to_value(&selection.component_selection_ids)),
        ("gumballActive".to_string(), semio_framework_value::DslValue::Bool(!paint && pivot.is_some() && operation.is_none() && !locked(config, selection))),
    ];
    if matches!(granularity, "vertex" | "edge" | "face") && !selection.component_ids.is_empty() {
        let ids: Vec<String> = selection.component_ids.iter().map(|id| document_target_row_id(&selection.active_object_id, granularity, *id)).collect();
        entries.push(("gumballSelectionIds".to_string(), semio_framework_value::ToValue::to_value(&ids)));
    }
    if matches!(active_control, "brush" | "eraser") {
        let side = view.snapshot.objects.iter().find(|object| object.id == selection.active_object_id).map_or(semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_PAINT_DEFAULT_SIDE as usize, |object| object.texture_side());
        let brush = semio_framework_value::DslValue::object([
            ("radius".to_string(), semio_framework_value::DslValue::float(semio_s_artifact_lowpoly_lowpoly_view::utility_param_f64(&params, "brushSize", 16.0).clamp(0.5, 128.0) / side as f64)),
            ("square".to_string(), semio_framework_value::DslValue::Bool(semio_s_artifact_lowpoly_lowpoly_view::utility_param_bool(&params, "brushSquare", false))),
        ]);
        entries.push(("paintBrush".to_string(), brush));
    }
    if let Some(pivot) = pivot {
        entries.push(("gumballTarget".to_string(), semio_framework_value::ToValue::to_value(&pivot)));
        if object_level {
            entries.push(("gumballPivotScope".to_string(), semio_framework_value::DslValue::String("selection".into())));
        }
    }
    if let Some(operation) = &operation {
        entries.push(("engagementGesture".to_string(), semio_framework_value::DslValue::Bool(true)));
        if operation.kind.granularity().is_none() || operation.selection.count > 0 {
            let view = params.get(framing::CAMERA_VIEW_PARAM).and_then(|value| value.as_str()).unwrap_or_default();
            let (right, up) = framing::screen_axes(config.world_camera_position, config.world_camera_target, view);
            let plane = semio_framework_value::DslValue::object([
                ("origin".to_string(), semio_framework_value::ToValue::to_value(&config.world_camera_target)),
                ("xAxis".to_string(), semio_framework_value::ToValue::to_value(&right)),
                ("yAxis".to_string(), semio_framework_value::ToValue::to_value(&up)),
            ]);
            entries.push(("engagementSessionActive".to_string(), semio_framework_value::DslValue::Bool(true)));
            entries.push(("engagementDrag".to_string(), semio_framework_value::DslValue::Bool(true)));
            entries.push(("engagementCancel".to_string(), semio_framework_value::DslValue::Bool(true)));
            entries.push(("engagementPlane".to_string(), plane));
        }
    }
    let lasso = params.get("marqueeMethod").and_then(|value| value.as_str()) == Some("lasso");
    if matches!(selection.granularity.as_str(), "vertex" | "edge" | "face") && !selection.component_ids.is_empty() {
        if let Some(mesh) = view.snapshot.objects.iter().position(|object| object.id == selection.active_object_id).and_then(|index| loaded.mesh_at(index)) {
            let vertices = selected_component_vertices(mesh, &selection.granularity, &selection.component_ids);
            entries.push(("componentTransform".to_string(), semio_framework_value::DslValue::object([
                ("instanceId".to_string(), semio_framework_value::DslValue::String(selection.active_object_id.clone())),
                ("vertexIds".to_string(), semio_framework_value::ToValue::to_value(&vertices)),
            ])));
        }
    }
    entries.push(("gumballFrame".to_string(), semio_framework_value::ToValue::to_value(&gumball_frame(view, loaded, selection, &params))));
    let through = semio_s_artifact_lowpoly_lowpoly_view::utility_param_bool(&params, gumball::SELECT_THROUGH_PARAM, matches!(shading(&params).as_str(), "wireframe" | "xray"));
    entries.push(("marqueeVisibleOnly".to_string(), semio_framework_value::DslValue::Bool(!through)));
    entries.push(("doubleClickAction".to_string(), semio_framework_value::DslValue::String("selectLoop".to_string())));
    entries.push(("method".to_string(), semio_framework_value::DslValue::String(if lasso { "lasso" } else { "rectangle" }.to_string())));
    let handles = semio_s_artifact_lowpoly_lowpoly_options::gumball::GumballHandles::from_config(config);
    entries.push((
        "gumballConfig".to_string(),
        semio_framework_value::DslValue::object(vec![
            ("moveAxes".to_string(), semio_framework_value::DslValue::Bool(handles.r#move)),
            ("movePlanes".to_string(), semio_framework_value::DslValue::Bool(handles.r#move)),
            ("rotate".to_string(), semio_framework_value::DslValue::Bool(handles.rotate)),
            ("scaleAxes".to_string(), semio_framework_value::DslValue::Bool(handles.scale)),
            ("scalePlanes".to_string(), semio_framework_value::DslValue::Bool(handles.scale)),
            ("scaleUniform".to_string(), semio_framework_value::DslValue::Bool(handles.scale)),
        ]
        .into_iter()
        .chain(gumball_snaps(&params))),
    ));
    if let Some(hovered) = &selection.hovered_object_id {
        entries.push(("hoveredId".to_string(), semio_framework_value::DslValue::String(hovered.clone())));
    }
    if let Some(component) = &selection.hovered_component {
        entries.push((
            "hoveredComponent".to_string(),
            semio_framework_value::DslValue::object([
                ("objectId".to_string(), semio_framework_value::DslValue::String(component.object_id.clone())),
                ("mode".to_string(), semio_framework_value::DslValue::String(component.mode.clone())),
                ("id".to_string(), semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(u64::from(component.id)))),
            ]),
        ));
    }
    semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Object(entries))
}

/// 🔒️ Whether everything the gumball would move is locked against own edits.
fn locked(config: &LowpolyConfig, selection: &LowpolyWorldSelection) -> bool {
    let held = semio_s_artifact_lowpoly_lowpoly_view::flagged_objects(config, semio_s_artifact_lowpoly_lowpoly_view::LOCKED_OBJECTS_PARAM);
    if selection.granularity == MESH_GRANULARITY_OBJECT && !selection.object_ids.is_empty() {
        selection.object_ids.iter().all(|id| held.contains(id))
    } else {
        held.contains(&selection.active_object_id)
    }
}

/// 🌗️ The chosen display: `textured` (default), `solid`, `wireframe`, `xray` or `orientation`.
fn shading(params: &serde_json::Value) -> String {
    params.get("shading").and_then(serde_json::Value::as_str).unwrap_or("textured").to_string()
}

/// 🧲️ The gumball's snap steps: always on while grid snapping is switched on, else held by Shift (grid, 15°, 10 %).
fn gumball_snaps(params: &serde_json::Value) -> Vec<(String, semio_framework_value::DslValue)> {
    let grid = semio_s_artifact_lowpoly_lowpoly_view::utility_param_f64(params, "snapGrid", 0.25);
    let mut steps = vec![("shiftTranslationSnap", grid)];
    if semio_s_artifact_lowpoly_lowpoly_view::utility_param_bool(params, "snapDrag", false) {
        steps.extend([("translationSnap", grid), ("rotationSnap", std::f64::consts::PI / 12.0), ("scaleSnap", 0.1)]);
    }
    steps.into_iter().map(|(key, step)| (key.to_string(), semio_framework_value::DslValue::float(step))).collect()
}

/// 🌍️ The scene's meshes; the solid display leaves the paint textures out.
fn meshes_json(snapshot: &semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot, solid: bool) -> Result<String, semio_s_artifact_lowpoly_lowpoly_engine::LowpolyCoreError> {
    if !solid {
        return semio_s_artifact_lowpoly_lowpoly_engine::world_meshes_json(snapshot);
    }
    let mut items = Vec::with_capacity(snapshot.objects.len());
    for object in &snapshot.objects {
        let data = semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(object)?.data_json()?;
        items.push(format!("{{\"id\":{},\"data\":{data}}}", semio_framework_pack_json::to_json_string(&object.id)));
    }
    Ok(format!("[{}]", items.join(",")))
}

/// 🧲️ The gumball's anchor under the chosen pivot, `None` when nothing is selected: the median or bounding box centre of the
/// selection's vertices, the active object's origin, what was selected last, or the world origin.
fn gumball_pivot(view: LowpolyView<'_>, loaded: &LowpolyDocument, selection: &LowpolyWorldSelection) -> Option<[f64; 3]> {
    let index_of = |id: &str| view.snapshot.objects.iter().position(|object| object.id == id);
    let pivot = LowpolyPivot::read(view.config);
    let origin = index_of(&selection.active_object_id).map_or([0.0; 3], |index| view.snapshot.objects[index].transform.position.map(f64::from));
    let world = [0.0; 3];
    if selection.granularity == MESH_GRANULARITY_OBJECT {
        let objects = selection.object_ids.iter().filter_map(|id| index_of(id)).filter_map(|index| {
            Some((&view.snapshot.objects.get(index)?.transform, loaded.mesh_at(index)?))
        });
        let last = (pivot == LowpolyPivot::Last).then(|| objects.clone().last().map(|(transform, _)| transform.position.map(f64::from))).flatten();
        let mut points = objects.flat_map(|(transform, mesh)| {
            let rotation = euler_degrees_to_quaternion(transform.rotation);
            (0..mesh.vertex_count()).filter_map(move |index| placed_pivot_vertex(mesh, VertexId(index as u32), transform, rotation))
        }).peekable();
        points.peek()?;
        return Some(to_view(pivot.of_iter(points, origin, last, world)));
    }

    let index = index_of(&selection.active_object_id)?;
    let transform = &view.snapshot.objects[index].transform;
    let mesh = loaded.mesh_at(index)?;
    let rotation = euler_degrees_to_quaternion(transform.rotation);
    let place = |vertex| placed_pivot_vertex(mesh, vertex, transform, rotation);
    let mut vertices = Vec::new();
    let mut last = None;
    for (index, id) in selection.component_ids.iter().enumerate() {
        let held = component_vertices(mesh, &selection.granularity, *id);
        if pivot == LowpolyPivot::Last && index + 1 == selection.component_ids.len() {
            let mut selected = held.iter().copied().filter_map(place).peekable();
            if selected.peek().is_some() {
                last = Some(LowpolyPivot::Median.of_iter(selected, origin, None, world));
            }
        }
        vertices.extend(held);
    }
    vertices.sort_unstable_by_key(|vertex| vertex.0);
    vertices.dedup_by_key(|vertex| vertex.0);
    let mut points = vertices.into_iter().filter_map(place).peekable();
    points.peek()?;
    Some(to_view(pivot.of_iter(points, origin, last, world)))
}

/// 🧮️ Places one borrowed mesh vertex in the document coordinate frame used by the gumball.
fn placed_pivot_vertex(mesh: &HalfedgeMesh, vertex: VertexId, transform: &semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTransform, rotation: [f64; 4]) -> Option<[f64; 3]> {
    let position = mesh.vertex_position(vertex).ok()?;
    let scaled = std::array::from_fn(|axis| f64::from(position.0[axis] * transform.scale[axis]));
    let rotated = rotate(rotation, scaled);
    Some(std::array::from_fn(|axis| rotated[axis] + f64::from(transform.position[axis])))
}

fn component_vertices(mesh: &HalfedgeMesh, granularity: &str, id: u32) -> Vec<VertexId> {
    match granularity {
        "vertex" => vec![VertexId(id)],
        "edge" => mesh.edge_endpoints(EdgeId(id)).map(|(a, b)| vec![a, b]).unwrap_or_default(),
        "face" => mesh.face_vertex_ids(FaceId(id)).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// 🎯️ The source vertices addressed by the selected components, in stable order.
fn selected_component_vertices(mesh: &HalfedgeMesh, granularity: &str, ids: &[u32]) -> Vec<u32> {
    let mut vertices: Vec<u32> = ids.iter().flat_map(|id| component_vertices(mesh, granularity, *id)).map(|vertex| vertex.0).collect();
    vertices.sort_unstable();
    vertices.dedup();
    vertices
}

/// 🕸️ Resolves the selected faces or the unique faces incident to selected vertices and edges.
fn selected_normal_faces(mesh: &HalfedgeMesh, granularity: &str, ids: &[u32]) -> std::collections::BTreeSet<u32> {
    if granularity == "face" {
        return ids.iter().copied().filter(|id| (*id as usize) < mesh.face_count()).collect();
    }
    let held: std::collections::HashSet<_> = ids.iter().flat_map(|id| component_vertices(mesh, granularity, *id)).map(|vertex| vertex.0).collect();
    if held.is_empty() {
        return Default::default();
    }
    mesh.halfedges.iter().filter(|corner| held.contains(&corner.vertex)).filter_map(|corner| corner.face).collect()
}

/// 🧭️ The orientation of the gumball axes in view space: global, the active object's own, or the selection's mean normal (an
/// object selection has no normal of its own, so it uses the object's axes).
fn gumball_frame(view: LowpolyView<'_>, loaded: &LowpolyDocument, selection: &LowpolyWorldSelection, params: &serde_json::Value) -> [f64; 4] {
    let chosen = params.get(gumball::ORIENTATION_PARAM).and_then(serde_json::Value::as_str).unwrap_or("global");
    if !matches!(chosen, "local" | "normal") {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let found = view.snapshot.objects.iter().position(|object| object.id == selection.active_object_id);
    let Some((index, object)) = found.and_then(|index| view.snapshot.objects.get(index).map(|object| (index, object))) else { return [0.0, 0.0, 0.0, 1.0] };
    let rotation = euler_degrees_to_quaternion(object.transform.rotation);
    match chosen {
        "local" => gumball::local_frame(rotation),
        "normal" if selection.granularity != MESH_GRANULARITY_OBJECT => {
            let Some(mesh) = loaded.mesh_at(index) else { return gumball::local_frame(rotation) };
            let normals = selected_normal_faces(mesh, &selection.granularity, &selection.component_ids)
                .into_iter().filter_map(|id| mesh.face_normal(FaceId(id)).ok().map(|normal| normal.0));
            let sum = placed_normal_sum(normals, object.transform.scale.map(f64::from), rotation);
            gumball::normal_frame(to_view(sum))
        }
        "normal" => gumball::local_frame(rotation),
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

fn placed_normal_sum(normals: impl IntoIterator<Item = [f32; 3]>, scale: [f64; 3], rotation: [f64; 4]) -> [f64; 3] {
    let mut sum = [0.0_f64; 3];
    for normal in normals {
        let scaled: [f64; 3] = std::array::from_fn(|axis| if scale[axis] == 0.0 { 0.0 } else { f64::from(normal[axis]) / scale[axis] });
        let length = scaled.iter().map(|component| component * component).sum::<f64>().sqrt();
        if length.is_finite() && length > 0.0 {
            sum = std::array::from_fn(|axis| sum[axis] + scaled[axis] / length);
        }
    }
    rotate(rotation, sum)
}

fn rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let [x, y, z, w] = q;
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])]
}

/// 🕹️ `selected`/`hovered` per-instance flags are DELETED — see `world_selection_json_for`'s doc: the
/// shell overlays the mesh domain's live selection/hover generically now.
fn world_instances_json(view: LowpolyView<'_>) -> String {
    let instances: Vec<semio_framework_value::DslValue> = view
        .snapshot
        .objects
        .iter()
        .map(|object| {
            let rotation = view_rotation(euler_degrees_to_quaternion(object.transform.rotation));
            let position = to_view(object.transform.position.map(f64::from));
            let scale: [f64; 3] = [object.transform.scale[0] as f64, object.transform.scale[1] as f64, object.transform.scale[2] as f64];
            semio_framework_value::DslValue::object([
                ("id".to_string(), semio_framework_value::DslValue::String(object.id.clone())),
                ("meshId".to_string(), semio_framework_value::DslValue::String(object.id.clone())),
                ("interactionId".to_string(), semio_framework_value::DslValue::String(document_object_row_id(&object.id))),
                ("interactionGranularityId".to_string(), semio_framework_value::DslValue::String(MESH_GRANULARITY_OBJECT.to_string())),
                ("position".to_string(), semio_framework_value::ToValue::to_value(&position)),
                ("rotation".to_string(), semio_framework_value::ToValue::to_value(&rotation)),
                ("scale".to_string(), semio_framework_value::ToValue::to_value(&scale)),
                ("label".to_string(), semio_framework_value::DslValue::String(object.name.clone())),
                ("smoothShading".to_string(), semio_framework_value::DslValue::Bool(object.smooth_shading)),
            ])
        })
        .collect();
    semio_framework_pack_json::to_json_string(&instances)
}

pub fn render(view: LowpolyView<'_>, loaded: Option<&LowpolyDocument>, active_control: &str, selection: &LowpolyWorldSelection, labels: &LowpolyLabels, preview_lines: Option<String>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let config = view.config;
    match loaded {
        Some(loaded) => {
            let params = semio_s_artifact_lowpoly_lowpoly_view::utility_params_value(config);
            let camera_json = |view: &str, projection: &str| {
                let text = |key: &str| params.get(key).and_then(|value| value.as_str()).unwrap_or_default().to_string();
                framing::camera_json(config.world_camera_position, config.world_camera_target, config.world_camera_fov, &text(view), &text(projection))
            };
            let mut scene = world3d_scene(
                camera_json(framing::CAMERA_VIEW_PARAM, framing::CAMERA_PROJECTION_PARAM),
                meshes_json(view.snapshot, matches!(shading(&params).as_str(), "solid" | "orientation")).map_err(|error| PluginAssemblyError::new("lowpoly.render", error.to_string()))?,
                world_instances_json(view),
                world_selection_json_for(view, loaded, active_control, selection),
                &semio_s_artifact_lowpoly_lowpoly_config::lowpoly_sun_config(config),
            );
            scene.engagement_preview_json = preview_lines;
            scene.domain_id = Some(MESH_INTERACTION_DOMAIN.into());
            scene.domain_granularity_id = Some(MESH_GRANULARITY_OBJECT.into());
            scene_surface(LOWPOLY_PLAY_SURFACE_MAIN, semio_ui_contract::SurfaceKind::World3d, &scene, labels.surface_main.as_str(), None)
        }
        None => semio_plugin::built_text_node(labels.failed_model.into()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "lowpoly main window failed-load text admission failed")),
    }
}
//#endregion 🔖️Scene

//#region 🧪️Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_gumball_publishes_domain_target_keys_without_object_ids() {
        let mut doc = LowpolyDocument::new(Default::default()).unwrap();
        doc.add_primitive("box").unwrap();
        let snapshot = doc.snapshot();
        let object_id = snapshot.objects[0].id.clone();
        let config = LowpolyConfig::default();
        for mode in ["vertex", "edge", "face"] {
            let selection = LowpolyWorldSelection { granularity: mode.into(), active_object_id: object_id.clone(), component_ids: vec![0], ..Default::default() };
            let json = world_selection_json_for(LowpolyView { snapshot, config: &config }, &doc, "move", &selection);
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(value["ids"], serde_json::json!([]));
            assert_eq!(value["gumballSelectionIds"], serde_json::json!([document_target_row_id(&object_id, mode, 0)]));
        }
    }

    #[test]
    fn component_normal_neighborhood_matches_the_indexed_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️normal-neighborhood.json")).unwrap();
        let positions: Vec<[f32; 3]> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let faces: Vec<Vec<u32>> = serde_json::from_value(fixture["faces"].clone()).unwrap();
        let mesh = HalfedgeMesh::from_faces(&positions, &faces).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let ids: Vec<u32> = serde_json::from_value(row["ids"].clone()).unwrap();
            let expected: Vec<u32> = serde_json::from_value(row["faces"].clone()).unwrap();
            let actual: Vec<u32> = selected_normal_faces(&mesh, row["mode"].as_str().unwrap(), &ids).into_iter().collect();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn component_placed_normals_average_unit_directions() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️normal-neighborhood.json")).unwrap();
        for row in fixture["placedNormals"].as_array().unwrap() {
            let normals: Vec<[f32; 3]> = serde_json::from_value(row["normals"].clone()).unwrap();
            let scale: [f64; 3] = serde_json::from_value(row["scale"].clone()).unwrap();
            let rotation: [f64; 4] = serde_json::from_value(row["rotation"].clone()).unwrap();
            let expected: [f64; 3] = serde_json::from_value(row["direction"].clone()).unwrap();
            let actual = placed_normal_sum(normals, scale, rotation);
            let length = actual.iter().map(|component| component * component).sum::<f64>().sqrt();
            for (actual, expected) in actual.into_iter().zip(expected) {
                assert!(((if length > 0.0 { actual / length } else { 0.0 }) - expected).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn component_preview_vertices_are_sorted_unique_source_ids() {
        let mut doc = LowpolyDocument::new(Default::default()).unwrap();
        doc.add_primitive("box").unwrap();
        let mesh = doc.mesh_at(0).unwrap();
        for mode in ["vertex", "edge", "face"] {
            let vertices = selected_component_vertices(mesh, mode, &[0, 0]);
            let mut expected: Vec<u32> = component_vertices(mesh, mode, 0).into_iter().map(|vertex| vertex.0).collect();
            expected.sort_unstable();
            expected.dedup();
            assert_eq!(vertices, expected);
            assert!(!vertices.is_empty() && vertices.len() < mesh.vertex_count());
        }
    }
}
//#endregion 🧪️Tests

use semio_s_artifact_lowpoly_lowpoly_model::axes::euler_degrees_to_quaternion;
