//! 🖼️ Lowpoly play app — the UV window: the texture, a checker or a stretch map under the UV net with seams and the selection the
//! model view shares, the box and lasso of an open drag, and the utilities that select, move, rotate and scale islands or paint.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_kit::{framing::{UV_CAMERA_PARAM, UV_FIT_PARAM}, lowpoly_window_action, utility_param_slider};
use semio_s_artifact_lowpoly_lowpoly_options::{self as options, select::SelectState};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{utility_param_bool, utility_params_value, MESH_INTERACTION_DOMAIN};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_UV_CANVAS_EXTENT;
use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh};
use semio_plugin::{scene_surface, Canvas2dScene, PluginAssemblyError, SurfaceKind, UtilityRef, WindowEngagement, WindowEngagementOption, WindowEngagementSlot, WindowKindDefinition, WindowMeasure, WindowOptions};
use semio_ui_locale::LabelText;
use serde_json::{json, Value};
use std::collections::BTreeSet;

//#region 🔖️Constants
pub const LOWPOLY_PLAY_WINDOW_UV: &str = "lowpoly-uv";
pub const LOWPOLY_PLAY_BODY_UV: &str = "lowpoly.play.uv";
const LOWPOLY_PLAY_SURFACE_UV: &str = "lowpoly.play.uv";

/// 📇️ Every action this window scopes — the fills it shares with the model window; the UV verbs are commands of the whole artifact.
pub const LOWPOLY_UV_ACTIONS: &[&str] = &["paintFill", "fillBucket"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::lowpoly::create_lowpoly_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: LOWPOLY_PLAY_WINDOW_UV.into(),
        label: semio_ui_locale::LocalizedLabel::native("UV", "UV"),
        body_key: LOWPOLY_PLAY_BODY_UV.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "layout-grid".into(),
        options: WindowOptions { measures: Vec::new(), engagement: WindowEngagementSlot::None },
        actions: Vec::new(),
        utilities: ["uvSelect", "uvLasso", "uvMove", "uvRotate", "uvScale", "brush", "eraser", "fill", "eyedropper"].iter().map(|id| UtilityRef::from(*id)).collect(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The live chrome measures of this window: what acts on texture coordinates and the settings of the paint utilities.
pub fn window_measures(config: &LowpolyConfig, labels: &LowpolyLabels, side: usize) -> Vec<WindowMeasure> {
    let params = utility_params_value(config);
    let toggle = |id: &str, icon: &str, label: LabelText, key: &str, default: bool| {
        let pressed = utility_param_bool(&params, key, default);
        let args = semio_framework_value::DslValue::object([("key".to_string(), semio_framework_value::DslValue::String(key.to_string())), ("value".to_string(), semio_framework_value::DslValue::Bool(!pressed))]);
        WindowMeasure::Toggle { id: format!("lowpoly-measure-{id}"), icon_id: icon.into(), label: Some(label.into()), pressed, text: None, on_change: lowpoly_window_action("setUtilityParam", Some(args)) }
    };
    let button = |id: &str, icon: &str, label: LabelText, action: &str, argument: Option<(&str, &str)>| {
        let args = argument.map(|(key, value)| semio_framework_value::DslValue::object([(key.to_string(), semio_framework_value::DslValue::String(value.to_string()))]));
        WindowMeasure::Toggle { id: format!("lowpoly-measure-{id}"), icon_id: icon.into(), label: Some(label.into()), pressed: false, text: None, on_change: lowpoly_window_action(action, args) }
    };
    let group = |id: &str, label: LabelText, children: Vec<WindowMeasure>| WindowMeasure::Group {
        id: format!("lowpoly-measure-{id}"),
        label: label.into(),
        default_open: Some(false),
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
    let mut measures = vec![
        group("uv-view", labels.uv_view, vec![
            toggle("uv-checker", "grid-3x3", labels.uv_checker, "uvChecker", false),
            toggle("uv-stretch", "scaling", labels.uv_stretch, "uvStretch", false),
            toggle("uv-pixel-snap", "magnet", labels.uv_pixel_snap, "uvPixelSnap", false),
            toggle("uv-select-island", "box", labels.uv_select_island, "uvSelectIsland", false),
            button("uv-fit", "maximize-2", labels.uv_fit, "cameraView", Some(("view", "fitUv"))),
        ]),
        group("uv-islands", labels.uv_islands, vec![
            button("uv-unwrap", "layout-grid", labels.uv_unwrap, "unwrapActive", None),
            button("uv-pack", "layout-grid", labels.uv_pack, "packUvIslands", None),
            button("uv-average", "scaling", labels.uv_average, "averageUvScale", None),
            utility_param_slider("uv-margin", labels.uv_margin, "uvMargin", &params, 2.0, 0.0, 32.0, 0.5),
            toggle("uv-pack-rotate", "rotate-cw", labels.uv_pack_rotate, "uvRotate", true),
            utility_param_slider("uv-seam-angle", labels.uv_seam_angle, "uvSeamAngle", &params, 60.0, 1.0, 179.0, 1.0),
            button("uv-seams-by-angle", "minus", labels.uv_seams_by_angle, "seamByAngle", None),
        ]),
        group("uv-projection", labels.uv_projection, vec![
            button("uv-project-box", "box", labels.uv_project_box, "projectUv", Some(("kind", "box"))),
            button("uv-project-view", "square", labels.uv_project_view, "projectUv", Some(("kind", "view"))),
            button("uv-project-camera", "square", labels.uv_project_camera, "projectUv", Some(("kind", "camera"))),
            button("uv-project-cylinder", "circle", labels.uv_project_cylinder, "projectUv", Some(("kind", "cylinder"))),
            button("uv-project-x", "square", labels.uv_project_x, "projectUv", Some(("kind", "x"))),
            button("uv-project-y", "square", labels.uv_project_y, "projectUv", Some(("kind", "y"))),
            button("uv-project-z", "square", labels.uv_project_z, "projectUv", Some(("kind", "z"))),
        ]),
        group("uv-transform", labels.uv_transform, vec![
            utility_param_slider("uv-move-u", labels.uv_move_u, "uvMoveU", &params, 0.0, -1.0, 1.0, 1.0 / side as f64),
            utility_param_slider("uv-move-v", labels.uv_move_v, "uvMoveV", &params, 0.0, -1.0, 1.0, 1.0 / side as f64),
            utility_param_slider("uv-angle", labels.uv_angle, "uvAngle", &params, 0.0, -180.0, 180.0, 1.0),
            utility_param_slider("uv-scale-u", labels.uv_scale_u, "uvScaleU", &params, 1.0, 0.05, 4.0, 0.05),
            utility_param_slider("uv-scale-v", labels.uv_scale_v, "uvScaleV", &params, 1.0, 0.05, 4.0, 0.05),
            button("uv-apply", "square", labels.uv_apply, "transformUv", None),
            button("uv-mirror-u", "scaling", labels.uv_mirror_u, "transformUv", Some(("mirror", "u"))),
            button("uv-mirror-v", "scaling", labels.uv_mirror_v, "transformUv", Some(("mirror", "v"))),
            button("uv-snap", "magnet", labels.uv_snap, "snapUv", None),
            button("uv-align-left", "minus", labels.uv_align_left, "alignUv", Some(("edge", "left"))),
            button("uv-align-right", "minus", labels.uv_align_right, "alignUv", Some(("edge", "right"))),
            button("uv-align-top", "minus", labels.uv_align_top, "alignUv", Some(("edge", "top"))),
            button("uv-align-bottom", "minus", labels.uv_align_bottom, "alignUv", Some(("edge", "bottom"))),
            button("uv-align-center-u", "minus", labels.uv_align_center_u, "alignUv", Some(("edge", "centerU"))),
            button("uv-align-center-v", "minus", labels.uv_align_center_v, "alignUv", Some(("edge", "centerV"))),
            button("uv-distribute-u", "minus", labels.uv_distribute_u, "distributeUv", Some(("axis", "u"))),
            button("uv-distribute-v", "minus", labels.uv_distribute_v, "distributeUv", Some(("axis", "v"))),
        ]),
    ];
    measures.extend([options::paint_params_brush::measure(config, labels), options::paint_params_eraser::measure(config, labels), options::paint_params_fill::measure(config, labels)]);
    measures
}
//#endregion 🔖️Definition

//#region 🔖️Engagement
/// 🎛️ `shared`, the Model window's engagement, cut down to what acts on texture coordinates: the component granularity, islands,
/// checker, pixel snap and fitting the view; its status line and the rows that end a running operation or job stay.
pub fn engagement(shared: WindowEngagement, config: &LowpolyConfig, labels: &LowpolyLabels, select: &SelectState) -> WindowEngagement {
    let params = utility_params_value(config);
    let text = |key: &str, value: &str| (key.to_string(), semio_framework_value::DslValue::String(value.to_string()));
    let option = |id: &str, icon: &str, label: LabelText, pressed: Option<bool>, action: &str, args: semio_framework_value::DslValue| WindowEngagementOption {
        id: format!("lowpoly.opt.{id}"),
        label: Some(label.into()),
        icon_id: Some(icon.into()),
        pressed,
        disabled: None,
        action: Some(lowpoly_window_action(action, Some(args))),
    };
    let granularity = |id: &str, icon: &str, label: LabelText| option(&format!("select-{id}"), icon, label, Some(select.granularity == id), "setInteractionGranularity", semio_framework_value::DslValue::object([text("domainId", MESH_INTERACTION_DOMAIN), text("granularityId", id)]));
    let toggle = |id: &str, icon: &str, label: LabelText, key: &str| {
        let pressed = utility_param_bool(&params, key, false);
        option(id, icon, label, Some(pressed), "setUtilityParam", semio_framework_value::DslValue::object([text("key", key), ("value".to_string(), semio_framework_value::DslValue::Bool(!pressed))]))
    };
    WindowEngagement {
        options: Some(vec![
            granularity("vertex", "circle", labels.vertex),
            granularity("edge", "minus", labels.edge),
            granularity("face", "square", labels.face),
            toggle("uv-island", "box", labels.uv_select_island, "uvSelectIsland"),
            toggle("uv-checker", "grid-3x3", labels.uv_checker, "uvChecker"),
            toggle("uv-pixel-snap", "magnet", labels.uv_pixel_snap, "uvPixelSnap"),
            option("uv-fit", "maximize-2", labels.uv_fit, None, "cameraView", semio_framework_value::DslValue::object([text("view", "fitUv")])),
        ]),
        input: None,
        control: None,
        controls: None,
        possible_engagements: shared.possible_engagements.map(|rows| rows.into_iter().filter(|row| row.shortcut.as_deref() == Some("escape")).collect()),
        ..shared
    }
}
//#endregion 🔖️Engagement

//#region 🔖️Scene
/// 🗺️ What the window shows: the active object's mesh (an open drag or typed transform already applied), the shared selection,
/// the armed utility, the open box or lasso and the painted texture.
pub struct UvWindow<'a> {
    pub config: &'a LowpolyConfig,
    pub mesh: Option<&'a HalfedgeMesh>,
    pub granularity: &'a str,
    pub ids: &'a [u32],
    pub utility: &'a str,
    pub marquee: Option<(&'a str, &'a [[f32; 2]])>,
    pub texture: Option<&'a str>,
}

/// 🔁️ Texture coordinates to canvas world units: texels, `v` down, centred.
pub fn world_point(uv: [f32; 2]) -> [f64; 2] {
    let size = f64::from(LOWPOLY_UV_CANVAS_EXTENT);
    let round = |value: f64| (value * 100.0).round() / 100.0;
    [round(f64::from(uv[0]) * size - size * 0.5), round(size * 0.5 - f64::from(uv[1]) * size)]
}

fn outline(segments: &mut Vec<Value>, points: &[[f32; 2]], close: bool) {
    for (index, point) in points.iter().enumerate() {
        segments.push(json!({ "kind": if index == 0 { "move" } else { "line" }, "to": world_point(*point) }));
    }
    if close {
        segments.push(json!({ "kind": "close" }));
    }
}

fn filled(id: &str, segments: Vec<Value>, color: [f64; 4]) -> Option<Value> {
    (!segments.is_empty()).then(|| json!({ "id": id, "segments": segments, "fill": { "color": color } }))
}

fn stroked(id: &str, segments: Vec<Value>, color: [f64; 4], width: f64, dash: &[f64]) -> Option<Value> {
    (!segments.is_empty()).then(|| {
        let mut stroke = json!({ "color": color, "width": width, "screenSpace": true });
        if !dash.is_empty() {
            stroke["dash"] = json!(dash);
        }
        json!({ "id": id, "segments": segments, "stroke": stroke })
    })
}

fn square(segments: &mut Vec<Value>, low: [f32; 2], side: f32) {
    outline(segments, &[low, [low[0] + side, low[1]], [low[0] + side, low[1] + side], [low[0], low[1] + side]], true);
}

fn checker(layers: &mut Vec<Value>) {
    let (mut light, mut dark) = (Vec::new(), Vec::new());
    square(&mut light, [0.0, 0.0], 1.0);
    for row in 0..16 {
        for column in (row % 2..16).step_by(2) {
            square(&mut dark, [column as f32 / 16.0, row as f32 / 16.0], 1.0 / 16.0);
        }
    }
    layers.extend(filled("uv-checker-light", light, [0.82, 0.82, 0.84, 1.0]));
    layers.extend(filled("uv-checker-dark", dark, [0.36, 0.36, 0.42, 1.0]));
}

/// 🌡️ The stretch colours from squeezed (blue) over even (green) to stretched (red), with the ratio each begins at.
const STRETCH: [(f32, [f64; 4]); 5] = [(0.0, [0.15, 0.3, 0.9, 0.6]), (0.67, [0.2, 0.7, 0.85, 0.6]), (0.9, [0.25, 0.75, 0.3, 0.6]), (1.1, [0.95, 0.7, 0.15, 0.6]), (1.5, [0.9, 0.2, 0.15, 0.6])];

/// 🗺️ The layers of the window, bottom up.
pub fn layers(window: &UvWindow<'_>) -> Vec<Value> {
    let params = utility_params_value(window.config);
    let mut layers = vec![json!({ "id": "uv-meta", "role": "meta", "utility": window.utility })];
    if utility_param_bool(&params, "uvChecker", false) {
        checker(&mut layers);
    } else if let Some(texture) = window.texture {
        let size = f64::from(LOWPOLY_UV_CANVAS_EXTENT);
        layers.push(json!({ "id": "uv-paint-texture", "kind": "image", "x": -size * 0.5, "y": -size * 0.5, "width": size, "height": size, "dataUrl": format!("data:image/png;base64,{texture}") }));
    }
    let mut frame = Vec::new();
    square(&mut frame, [0.0, 0.0], 1.0);
    layers.extend(stroked("uv-frame", frame, [0.55, 0.55, 0.6, 1.0], 1.0, &[]));
    if let Some(mesh) = window.mesh {
        net(&mut layers, mesh, window, utility_param_bool(&params, "uvStretch", false));
    }
    if let Some((mode, path)) = window.marquee.filter(|(_, path)| path.len() > 1) {
        let mut segments = Vec::new();
        if mode == "uvLasso" {
            outline(&mut segments, path, true);
        } else {
            let (first, last) = (path[0], path[path.len() - 1]);
            outline(&mut segments, &[first, [last[0], first[1]], last, [first[0], last[1]]], true);
        }
        layers.extend(stroked("uv-marquee", segments, [0.98, 0.75, 0.14, 1.0], 1.0, &[4.0, 3.0]));
    }
    layers
}

fn net(layers: &mut Vec<Value>, mesh: &HalfedgeMesh, window: &UvWindow<'_>, stretch: bool) {
    let chosen: BTreeSet<u32> = window.ids.iter().copied().collect();
    let outlines: Vec<Vec<(u32, u32, [f32; 2])>> = (0..mesh.face_count() as u32)
        .filter_map(|face| mesh.face_halfedge_ids(FaceId(face)).ok())
        .map(|corners| corners.into_iter().filter_map(|corner| Some((corner, mesh.halfedges[corner as usize].vertex, mesh.corner_uv(EdgeId(corner)).ok()?))).collect())
        .collect();
    let shape = |outline: &[(u32, u32, [f32; 2])]| -> Vec<[f32; 2]> { outline.iter().map(|(_, _, uv)| *uv).collect() };
    if stretch {
        if let Ok(ratios) = mesh.uv_stretch() {
            let mut buckets: [Vec<Value>; 5] = Default::default();
            for (face, ratio) in ratios.iter().enumerate() {
                let bucket = STRETCH.iter().rposition(|(from, _)| ratio >= from).unwrap_or(0);
                if let Some(held) = outlines.get(face) {
                    outline(&mut buckets[bucket], &shape(held), true);
                }
            }
            for (index, segments) in buckets.into_iter().enumerate() {
                layers.extend(filled(&format!("uv-stretch-{index}"), segments, STRETCH[index].1));
            }
        }
    }
    let seam_of = |corner: u32| mesh.is_uv_seam(EdgeId(corner));
    let chosen_edge = |corner: u32| window.granularity == "edge" && (chosen.contains(&corner) || mesh.halfedges[corner as usize].twin.is_some_and(|twin| chosen.contains(&twin)));
    let (mut faces, mut edges, mut seams, mut picked, mut dots, mut held_dots) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (face, held) in outlines.iter().enumerate() {
        if window.granularity == "face" && chosen.contains(&(face as u32)) {
            outline(&mut faces, &shape(held), true);
        }
        for (index, &(corner, vertex, uv)) in held.iter().enumerate() {
            let next = held[(index + 1) % held.len()].2;
            let target = if chosen_edge(corner) { &mut picked } else if seam_of(corner) { &mut seams } else { &mut edges };
            outline(target, &[uv, next], false);
            if window.granularity == "vertex" {
                let side = 3.0 / LOWPOLY_UV_CANVAS_EXTENT;
                square(if chosen.contains(&vertex) { &mut held_dots } else { &mut dots }, [uv[0] - side * 0.5, uv[1] - side * 0.5], side);
            }
        }
    }
    layers.extend(filled("uv-selected-faces", faces, [0.98, 0.75, 0.14, 0.4]));
    layers.extend(stroked("uv-edges", edges, [0.2, 0.55, 0.95, 1.0], 1.0, &[]));
    layers.extend(stroked("uv-seams", seams, [0.95, 0.3, 0.25, 1.0], 2.0, &[6.0, 4.0]));
    layers.extend(stroked("uv-selected-edges", picked, [0.98, 0.75, 0.14, 1.0], 3.0, &[]));
    layers.extend(filled("uv-vertices", dots, [0.2, 0.55, 0.95, 1.0]));
    layers.extend(filled("uv-selected-vertices", held_dots, [0.98, 0.75, 0.14, 1.0]));
}

/// 🎥️ This user's pan and zoom of the view as `[x, y, zoom]`, `None` until the view was first moved.
pub fn stored_camera(config: &LowpolyConfig) -> Option<[f64; 3]> {
    let params = utility_params_value(config);
    let values = params.get(UV_CAMERA_PARAM)?.as_array()?;
    let mut numbers = values.iter().filter_map(Value::as_f64);
    Some([numbers.next()?, numbers.next()?, numbers.next()?])
}

pub fn render(window: &UvWindow<'_>, labels: &LowpolyLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    if window.mesh.is_none() {
        return semio_plugin::built_text_node(labels.failed_uv.into()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "lowpoly uv window failed-load text admission failed"));
    }
    let half = f64::from(LOWPOLY_UV_CANVAS_EXTENT) * 0.5;
    let camera = stored_camera(window.config);
    let fitted = utility_params_value(window.config).get(UV_FIT_PARAM).and_then(Value::as_u64).unwrap_or(0) as u32;
    let framing = camera.is_none().then_some(semio_plugin::Canvas2dFraming { revision: fitted.wrapping_add(1), bounds: [-half, -half, half, half], padding: 16.0 });
    let [camera_x, camera_y, zoom] = camera.unwrap_or([0.0, 0.0, 1.0]);
    scene_surface(LOWPOLY_PLAY_SURFACE_UV, semio_ui_contract::SurfaceKind::Canvas2d, &Canvas2dScene { framing, camera_x, camera_y, zoom, layers_json: Value::Array(layers(window)).to_string(), snapshot: None, tool_run_trace: None, raster_sources_json: None, overlay_layers_json: None, lanes: Vec::new() }, labels.surface_uv.as_str(), None)
}
//#endregion 🔖️Scene

//#region 🧪️Tests
//#endregion 🧪️Tests
