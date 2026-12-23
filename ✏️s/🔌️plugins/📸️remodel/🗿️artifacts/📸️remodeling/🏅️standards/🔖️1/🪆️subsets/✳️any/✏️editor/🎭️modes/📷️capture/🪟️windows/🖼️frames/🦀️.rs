//! 🖼️ Remodeling play app — the Frames window: a Canvas2d view of the currently cursored frame, with any
//! ground control point observations planted on it.

use crate::editor::remodeling::modes::capture::windows::frames::config::{RemodelingFrameCursor, RemodelingFramesWindowConfig};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UtilityRef;
use semio_plugin::WindowEngagementSlot;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::{MeasureSelectItem, WindowMeasure};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::{kit::{remodeling_action, remodeling_window_action, ui_label}, motion_paths::{motion_paths, playback_step}, terminology::RemodelingLabels};
// 🧬️ Two `SurfaceKind` enums coexist: `WindowKindDefinition` carries the retained `ui_wgpu` one
// (re-exported by the SDK root), while `scene_surface` takes the semantic contract's — same spelling,
// different types, so both are imported explicitly.
use semio_framework_pack_json::Value;
use semio_ui_contract::{Buildable, HasBase, HasChildren, HasStackLayout};
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const REMODELING_PLAY_WINDOW_FRAMES: &str = "remodeling-frames";
pub const REMODELING_PLAY_BODY_FRAMES: &str = "remodeling.play.frames";
const REMODELING_PLAY_SURFACE_FRAMES: &str = "remodeling.play.frames";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: REMODELING_PLAY_WINDOW_FRAMES.into(),
        label: LocalizedLabel::native("Frames", "Frames"),
        body_key: REMODELING_PLAY_BODY_FRAMES.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "layout-grid".into(),
        options: WindowOptions { measures: Vec::new(), engagement: WindowEngagementSlot::None },
        actions: Vec::new(),
        utilities: ["select", "gcpPlace"].iter().map(|id| UtilityRef::from(*id)).collect(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

/** 🎚️ Publishes frame selection for the addressed window's current cursor. */
pub fn window_measures(scene: &RemodelingSnapshot, config: &RemodelingFramesWindowConfig, labels: &RemodelingLabels) -> Vec<WindowMeasure> {
    let cursor = &config.frame_cursor;
    let selected = cursored_frame(scene, cursor);
    let stream = selected.map(|(stream, _)| stream);
    let index = selected.map_or(cursor.frame_index, |(_, index)| index);
    let stream_id = stream.map(|stream| stream.id.clone());
    let args = semio_framework_value::DslValue::object([("frameIndex".to_string(), semio_framework_value::DslValue::uint(u64::from(index)))]);
    let index_args = semio_framework_value::DslValue::object([("streamId".to_string(), stream_id.clone().map_or(semio_framework_value::DslValue::Null, semio_framework_value::DslValue::String))]);
    vec![
        WindowMeasure::Select { id: "remodeling-measure-frame-stream".into(), label: Some(labels.frame_stream.into()), value: stream_id.unwrap_or_default(), items: scene.streams.iter().map(|stream| MeasureSelectItem { id: format!("remodeling-measure-frame-stream-{}", stream.id), value: stream.id.clone(), label: if stream.name.is_empty() { stream.id.clone() } else { stream.name.clone() } }).collect(), on_change: remodeling_window_action("setFrameCursor", Some(args)) },
        WindowMeasure::Slider { id: "remodeling-measure-frame-index".into(), label: Some(labels.frame_index.into()), value: f64::from(index), min: 0.0, max: stream.and_then(|stream| stream.frames.iter().map(|frame| frame.index).max()).map_or(0.0, f64::from), step: Some(1.0), ready: None, loading: None, waiting: None, disabled: Some(!stream.is_some_and(|stream| !stream.frames.is_empty())), on_change: remodeling_window_action("setFrameCursor", Some(index_args)) },
    ]
}

//#region 🔖️Scene
/// 🎯️ Half-side of a ground-control-point marker, in frame pixels. The host draws a `circle` layer
/// from its bounds rectangle, so the marker is a square box centred on the observed pixel.
const GCP_MARKER_RADIUS_PX: f64 = 6.0;

/// ▶️ Whether the addressed window plays and the generation of its timer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Playback {
    pub playing: bool,
    pub generation: u32,
}

/// ⏯️ The cursor and playback after a press of play or pause (`tick` is `None`) or after the timer of generation
/// `tick`, with the milliseconds until the next timer; `None` for a timer that no longer counts and a stream that
/// cannot play.
pub fn playback(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor, state: Playback, tick: Option<u32>) -> Option<(RemodelingFrameCursor, Playback, Option<u64>)> {
    let (stream, index) = cursored_frame(scene, cursor)?;
    let shown = |frame_index| RemodelingFrameCursor { stream_id: Some(stream.id.clone()), frame_index };
    match tick {
        None if state.playing => Some((shown(index), Playback { playing: false, ..state }, None)),
        None => {
            let start = if playback_step(&stream.frames, index).is_some() { index } else { stream.frames.iter().map(|frame| frame.index).min()? };
            let (_, delay) = playback_step(&stream.frames, start)?;
            Some((shown(start), Playback { playing: true, generation: state.generation.wrapping_add(1) }, Some(delay)))
        }
        Some(generation) if state.playing && generation == state.generation => {
            let next = playback_step(&stream.frames, index).map_or(index, |(next, _)| next);
            let delay = playback_step(&stream.frames, next).map(|(_, delay)| delay);
            Some((shown(next), Playback { playing: delay.is_some(), ..state }, delay))
        }
        Some(_) => None,
    }
}

/// ⏯️ The play button of the window, pressed while it plays.
fn play_button(playing: bool, labels: &RemodelingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-play", "the play button could not be assembled");
    let (action, _) = remodeling_action("playFrames", None)?;
    let (label, icon) = if playing { (labels.pause, "pause") } else { (labels.play, "play") };
    semio_ui_contract::toggle(playing)
        .icon(semio_plugin::UiText::try_from_str(icon).ok_or_else(failed)?)
        .text(ui_label(label.as_str())?)
        .try_id("remodeling-frames.play")
        .map_err(|_| failed())?
        .try_on(semio_ui_contract::Trigger::Activate, action)
        .map_err(|_| failed())?
        .try_build()
        .map_err(|_| failed())
}

/// 🖼️ The cursored frame image plus every GCP observation planted on it, in the exact record shape
/// `JsonLayersCanvasSession` (`🧰️framework/…/📐️Canvas2dHost/🟦️.tsx`) reads: `kind` (never `type`),
/// `dataUrl` for the image, and an explicit `x`/`y`/`width`/`height` bounds rectangle per layer —
/// a record with no bounds falls through to the host's "print the label in the corner" branch and
/// draws nothing recognizable. Every moving track seen by the cursored frame adds its path so far (a
/// `polyline` of segment end-point pairs) and a circle where the point is now. The frame is laid out centred on the canvas origin (the host's own
/// camera transform centres the viewport there), and observation markers share that origin so their
/// document pixel coordinates land on the pixels they annotate. Keypoint circles and match lines are not in
/// the document, so they are not drawn.
fn frames_layers_json(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> String {
    let mut layers: Vec<Value> = Vec::new();
    let Some((stream, frame_index)) = cursored_frame(scene, cursor) else { return "[]".into() };
    let stream_id = &stream.id;
    let mut origin = (0.0_f64, 0.0_f64);
    let mut extent = None;
    if let Some(frame) = stream.frames.iter().find(|frame| frame.index == frame_index) {
        if let Some(asset) = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset(scene, &frame.asset_id) {
            let width = f64::from(asset.width);
            let height = f64::from(asset.height);
            origin = (-width / 2.0, -height / 2.0);
            extent = Some((asset.width, asset.height));
            layers.push(semio_framework_pack_json::object([
                ("kind".to_string(), Value::from("image")),
                ("id".to_string(), Value::from(frame.asset_id.as_str())),
                ("name".to_string(), Value::from(frame.asset_id.as_str())),
                ("dataUrl".to_string(), Value::from(format!("data:{};base64,{}", asset.mime, asset.data))),
                ("x".to_string(), Value::from(origin.0)),
                ("y".to_string(), Value::from(origin.1)),
                ("width".to_string(), Value::from(width)),
                ("height".to_string(), Value::from(height)),
            ]));
        }
    }
    for gcp in &scene.gcps {
        for observation in &gcp.observations {
            if &observation.stream_id == stream_id && observation.frame_index == frame_index {
                layers.push(semio_framework_pack_json::object([
                    ("kind".to_string(), Value::from("circle")),
                    ("id".to_string(), Value::from(format!("gcp-observation-{}-{}", gcp.id, observation.frame_index))),
                    ("name".to_string(), Value::from(gcp.name.as_str())),
                    ("role".to_string(), Value::from("handle")),
                    ("x".to_string(), Value::from(origin.0 + f64::from(observation.pixel[0]) - GCP_MARKER_RADIUS_PX)),
                    ("y".to_string(), Value::from(origin.1 + f64::from(observation.pixel[1]) - GCP_MARKER_RADIUS_PX)),
                    ("width".to_string(), Value::from(GCP_MARKER_RADIUS_PX * 2.0)),
                    ("height".to_string(), Value::from(GCP_MARKER_RADIUS_PX * 2.0)),
                ]));
            }
        }
    }
    if let Some((width, height)) = extent {
        for path in motion_paths(scene).iter().filter(|path| &path.stream_id == stream_id) {
            let place = |point: [f64; 2]| [origin.0 + point[0], origin.1 + point[1]];
            let points: Vec<Value> = path.trail(frame_index, width, height).into_iter().map(|point| semio_framework_pack_json::array(place(point).map(Value::from).to_vec())).collect();
            if !points.is_empty() {
                layers.push(semio_framework_pack_json::object([
                    ("kind".to_string(), Value::from("polyline")),
                    ("id".to_string(), Value::from(format!("motion-trail-{}", path.id))),
                    ("name".to_string(), Value::from(path.id.as_str())),
                    ("points".to_string(), semio_framework_pack_json::array(points)),
                ]));
            }
            if let Some(sample) = path.sample(frame_index) {
                let [x, y] = place(path.scaled(sample, width, height));
                layers.push(semio_framework_pack_json::object([
                    ("kind".to_string(), Value::from("circle")),
                    ("id".to_string(), Value::from(format!("motion-point-{}", path.id))),
                    ("name".to_string(), Value::from(path.id.as_str())),
                    ("role".to_string(), Value::from("handle")),
                    ("x".to_string(), Value::from(x - GCP_MARKER_RADIUS_PX)),
                    ("y".to_string(), Value::from(y - GCP_MARKER_RADIUS_PX)),
                    ("width".to_string(), Value::from(GCP_MARKER_RADIUS_PX * 2.0)),
                    ("height".to_string(), Value::from(GCP_MARKER_RADIUS_PX * 2.0)),
                ]));
            }
        }
    }
    semio_framework_pack_json::to_string(&semio_framework_pack_json::array(layers))
}

/// 🎯️ The stream and frame index this window shows. A cursor that names no stream at all — the shape a
/// window config boots with (`RemodelingFrameCursor::default()`) — shows the document's first stream, so
/// a document that carries frames (the committed Synthetic Orbit example, an imported sequence) is never
/// an empty canvas until the user steps the cursor; a frame index the stream does not carry falls back to
/// its first frame. A cursor that names a stream the document does NOT carry stays empty: that is the
/// window-ownership law's witness that two windows' cursors are isolated (`🔬️window`).
pub fn cursored_frame<'a>(scene: &'a RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> Option<(&'a MediaStream, u32)> {
    let stream = match &cursor.stream_id {
        Some(stream_id) => scene.streams.iter().find(|stream| &stream.id == stream_id)?,
        None => scene.streams.first()?,
    };
    let frame_index = if stream.frames.iter().any(|frame| frame.index == cursor.frame_index) { cursor.frame_index } else { stream.frames.first().map_or(cursor.frame_index, |frame| frame.index) };
    Some((stream, frame_index))
}

/// 📭️ A document without media offers both imports where its frames would be.
fn empty_state(labels: &RemodelingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let rows = semio_plugin::ui_node_list([
        semio_plugin::tree_item("remodeling-frames.empty", labels.no_streams.as_str()),
        semio_plugin::tree_item_with_action("remodeling-frames.import-photos", labels.import_photos.as_str(), None, remodeling_action("importFrames", None)?),
        semio_plugin::tree_item_with_action("remodeling-frames.import-video", labels.import_video.as_str(), None, remodeling_action("importVideo", None)?),
    ])?;
    semio_plugin::PanelTreeBuilder::new("remodeling-frames")?.section("remodeling-frames.media", Some(ui_label(labels.streams.as_str())?), true, rows)?.build()
}

pub fn render(scene: &RemodelingSnapshot, config: &RemodelingFramesWindowConfig, playing: bool, locale: semio_plugin::Locale, labels: &RemodelingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    if scene.streams.is_empty() {
        return empty_state(labels);
    }
    let scene_2d = Canvas2dScene { framing: None, camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json: frames_layers_json(scene, &config.frame_cursor), snapshot: None, tool_run_trace: None, raster_sources_json: None, overlay_layers_json: None, lanes: Vec::new() };
    let surface = semio_plugin::scene_surface(REMODELING_PLAY_SURFACE_FRAMES, ContractSurfaceKind::Canvas2d, &scene_2d, semio_plugin::surface_name(locale, "Frames", "Bilder"), None)?;
    let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-body", "the frames view could not be assembled");
    semio_ui_contract::column().grow(true).try_id("remodeling-frames.body").map_err(|_| failed())?.try_child(play_button(playing, labels)?).map_err(|_| failed())?.try_child(surface).map_err(|_| failed())?.try_build().map_err(|_| failed())
}
//#endregion 🔖️Scene

//#region 🧪️Tests
//#endregion 🧪️Tests
