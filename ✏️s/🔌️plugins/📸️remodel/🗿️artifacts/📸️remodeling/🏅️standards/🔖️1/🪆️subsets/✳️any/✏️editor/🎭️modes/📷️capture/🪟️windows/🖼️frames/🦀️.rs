//! 🖼️ Remodeling play app — the Frames window: a Canvas2d view of the currently cursored frame, with any
//! ground control point observations planted on it.

use crate::editor::remodeling::modes::capture::windows::frames::inspection;
use crate::editor::remodeling::transient::RemodelingTransient;
use crate::editor::remodeling::modes::model::{tools::reconstruction, windows::model::run_view::{self, RunState}};
use crate::editor::remodeling::modes::capture::windows::frames::config::{RemodelingFrameCursor, RemodelingFramesWindowConfig};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, remodeling_asset_dimensions, FrameRef, ImageAsset, MediaStream, excluded_photos};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::ToolRunState;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UtilityRef;
use semio_plugin::WindowEngagementSlot;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::{MeasureSelectItem, WindowMeasure};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::{kit::{remodeling_action, remodeling_window_action, ui_label, ui_value_map, ui_value_number, ui_value_text}, guidance::{frame_warning, FRAME_BLURRED, FRAME_UNREADABLE, FRAME_UNPLACED, FRAMES_RECORDED}, motion_paths::{motion_paths, playback_step}, terminology::RemodelingLabels};
// 🧬️ Two `SurfaceKind` enums coexist: `WindowKindDefinition` carries the retained `ui_wgpu` one
// (re-exported by the SDK root), while `scene_surface` takes the semantic contract's — same spelling,
// different types, so both are imported explicitly.
use semio_framework_pack_json::Value;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_downscaled_picture, remodeling_gallery_picture};
use semio_ui_contract::{Buildable, EdgeSpace, HasBase, HasChildren, HasStackLayout, SpaceToken};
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
        label: LocalizedLabel::native("Frames", "Bilder"),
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
    let index_args = semio_framework_value::DslValue::object([("streamId".to_string(), stream_id.clone().map_or(semio_framework_value::DslValue::Null, semio_framework_value::DslValue::String)), ("frameOrdinal".to_string(), semio_framework_value::DslValue::Bool(true))]);
    let position = stream.and_then(|stream| stream.frames.iter().position(|frame| frame.index == index)).unwrap_or(0);
    vec![
        WindowMeasure::Select { id: "remodeling-measure-frame-stream".into(), label: Some(labels.frame_stream.into()), value: stream_id.unwrap_or_default(), items: scene.streams.iter().map(|stream| MeasureSelectItem { id: format!("remodeling-measure-frame-stream-{}", stream.id), value: stream.id.clone(), label: if stream.name.is_empty() { stream.id.clone() } else { stream.name.clone() } }).collect(), on_change: remodeling_window_action("setFrameCursor", Some(args)) },
        WindowMeasure::Slider { id: "remodeling-measure-frame-index".into(), label: Some(labels.frame_index.into()), value: position as f64, min: 0.0, max: stream.map_or(0, |stream| stream.frames.len().saturating_sub(1)) as f64, step: Some(1.0), ready: None, loading: None, waiting: None, disabled: Some(!stream.is_some_and(|stream| !stream.frames.is_empty())), on_change: remodeling_window_action("setFrameCursor", Some(index_args)) },
    ]
}

//#region 🔖️Sheet
/// 📍️ Resolves a slider position to the source frame identity.
pub fn frame_index_at(stream: &MediaStream, position: usize) -> Option<u32> { stream.frames.get(position).map(|frame| frame.index) }

/// 🗂️ The cursor stream that shows every picture at once; no stream of a document is named like it.
pub const SHEET_STREAM: &str = "*sheet";
/// 🔲️ Width and height of one picture's cell on the sheet, and the gap between cells, in canvas pixels.
const SHEET_CELL: [f64; 3] = [160.0, 120.0, 8.0];
/// 🔢️ Most pictures one sheet draws.
const SHEET_PAGE_SIZE: usize = 24;

fn showing_sheet(cursor: &RemodelingFrameCursor) -> bool {
    cursor.stream_id.as_deref().is_none_or(|stream| stream == SHEET_STREAM)
}

fn sheet_page(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> (usize, usize, usize) {
    let total = scene.streams.iter().map(|stream| stream.frames.len()).sum::<usize>();
    let pages = total.div_ceil(SHEET_PAGE_SIZE).max(1);
    ((cursor.frame_index as usize).min(pages - 1), pages, total)
}

fn sheet_page_of_frame(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> usize {
    let Some(id) = cursor.stream_id.as_deref() else { return 0; };
    let mut previous = 0;
    for stream in &scene.streams {
        if stream.id == id {
            if let Some(position) = stream.frames.iter().position(|frame| frame.index == cursor.frame_index) {
                return (previous + position) / SHEET_PAGE_SIZE;
            }
        }
        previous += stream.frames.len();
    }
    0
}

/// 🗂️ The visible page in capture order, skipping whole preceding stream slices.
pub fn sheet_page_frames<'a>(scene: &'a RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> impl Iterator<Item = (usize, &'a MediaStream, &'a FrameRef)> + 'a {
    frames_on_sheet_page(scene, sheet_page(scene, cursor).0)
}

fn frames_on_sheet_page(scene: &RemodelingSnapshot, page: usize) -> impl Iterator<Item = (usize, &MediaStream, &FrameRef)> {
    let mut remaining = page * SHEET_PAGE_SIZE;
    scene.streams.iter().enumerate().flat_map(move |(ordinal, stream)| {
        let start = remaining.min(stream.frames.len());
        remaining -= start;
        stream.frames[start..].iter().map(move |frame| (ordinal, stream, frame))
    }).take(SHEET_PAGE_SIZE)
}

/// 🗂️ The place of picture number `at` of `count` on the sheet: the centre of its cell, the grid as square as it can be
/// and centred on the canvas origin.
pub fn sheet_cell(at: usize, count: usize) -> [f64; 2] {
    let columns = (count as f64).sqrt().ceil().max(1.0) as usize;
    let rows = count.div_ceil(columns);
    let [width, height, gap] = SHEET_CELL;
    [(at % columns) as f64 * (width + gap) - (columns - 1) as f64 * (width + gap) / 2.0, (at / columns) as f64 * (height + gap) - rows.saturating_sub(1) as f64 * (height + gap) / 2.0]
}

/// 📐️ The bounds of the whole sheet of `count` pictures, `[left, top, right, bottom]`.
pub fn sheet_bounds(count: usize) -> [f64; 4] {
    let columns = (count as f64).sqrt().ceil().max(1.0) as usize;
    let rows = count.div_ceil(columns).max(1);
    let [width, height, gap] = SHEET_CELL;
    picture_bounds(columns as f64 * (width + gap) - gap, rows as f64 * (height + gap) - gap)
}

/// 📐️ The bounds of a `width × height` picture centred on the canvas origin.
pub fn picture_bounds(width: f64, height: f64) -> [f64; 4] {
    [-width / 2.0, -height / 2.0, width / 2.0, height / 2.0]
}

/// 🖼️ Fits what the window shows, the sheet or the cursored picture, into the window at any size; the revision
/// changes with the bounds, so a zoom chosen by hand stays while pictures of one size follow each other.
pub fn frames_framing(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> Option<semio_plugin::Canvas2dFraming> {
    let bounds = if showing_sheet(cursor) {
        let (page, _, total) = sheet_page(scene, cursor);
        sheet_bounds((total - page * SHEET_PAGE_SIZE).min(SHEET_PAGE_SIZE))
    } else {
        let (stream, index) = cursored_frame(scene, cursor)?;
        let frame = stream.frames.iter().find(|frame| frame.index == index)?;
        let (width, height) = remodeling_asset_dimensions(scene, &frame.asset_id)?;
        picture_bounds(f64::from(width), f64::from(height))
    };
    Some(framing_for_bounds(bounds))
}

fn framing_for_bounds(bounds: [f64; 4]) -> semio_plugin::Canvas2dFraming {
    let revision = bounds.iter().flat_map(|value| value.to_le_bytes()).fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    semio_plugin::Canvas2dFraming { revision, bounds, padding: 8.0 }
}

/// 🩺️ Reconstruction quality flags for one shot.
#[derive(Clone, Copy, Default)]
struct FrameQuality {
    blurred: bool,
    unreadable: bool,
    unplaced: bool,
}

/// 🖼️ Reads quality for the requested stream and frame indices without deriving whole-scene metrics.
fn visible_frame_quality<'a>(scene: &'a RemodelingSnapshot, pictures: &[(usize, &'a MediaStream, &'a FrameRef)]) -> std::collections::BTreeMap<(&'a str, u32), FrameQuality> {
    let warnings = scene.results.qc.as_ref().map_or(&[][..], |qc| &qc.warnings);
    let recorded = warnings.iter().any(|warning| warning == FRAMES_RECORDED);
    let poses = scene.results.trajectory.as_ref().map_or(&[][..], |trajectory| trajectory.poses.as_slice());
    let infer_unplaced = !recorded && poses.iter().any(|pose| pose.capture.is_some());
    let visible: std::collections::BTreeMap<_, _> = pictures.iter().map(|(_, stream, frame)| ((stream.id.as_str(), frame.index), frame.asset_id.as_str())).collect();
    let mut quality: std::collections::BTreeMap<_, _> = visible.keys().map(|&key| (key, FrameQuality { unplaced: infer_unplaced, ..Default::default() })).collect();
    if infer_unplaced {
        for capture in poses.iter().filter_map(|pose| pose.capture.as_ref()) {
            let key = (capture.stream_id.as_str(), capture.frame_index);
            if visible.get(&key) == Some(&capture.asset_id.as_str()) {
                if let Some(quality) = quality.get_mut(&key) { quality.unplaced = false; }
            }
        }
    }
    for (kind, stream, index, asset) in warnings.iter().filter_map(|warning| frame_warning(warning)) {
        let key = (stream, index);
        if visible.get(&key) != Some(&asset) { continue; }
        let Some(quality) = quality.get_mut(&key) else { continue; };
        match kind {
            FRAME_BLURRED => quality.blurred = true,
            FRAME_UNREADABLE => quality.unreadable = true,
            FRAME_UNPLACED if recorded => quality.unplaced = true,
            _ => {}
        }
    }
    quality
}

/// 🖼️ Every picture as a thumbnail; a picture left out of the next run is crossed out, a rejected one struck through once.
fn sheet_layers(scene: &RemodelingSnapshot, page: usize, pictures: &[(usize, &MediaStream, &FrameRef)], selected: &RemodelingTransient, max_edge: u32, locale: semio_plugin::Locale, labels: &RemodelingLabels) -> Vec<Value> {
    let excluded = excluded_photos(scene);
    let first = page * SHEET_PAGE_SIZE;
    let quality = visible_frame_quality(scene, pictures);
    let visible_assets: std::collections::BTreeSet<_> = pictures.iter().map(|(_, _, frame)| frame.asset_id.as_str()).collect();
    let names: std::collections::BTreeMap<_, _> = scene.frame_priors.iter().filter_map(|prior| {
        let id = prior.asset_id.as_str();
        visible_assets.contains(id).then_some((id, prior.file_name.as_str()))
    }).collect();
    let map = |fields: &[(&str, Value)]| semio_framework_pack_json::object(fields.iter().map(|(key, value)| (key.to_string(), value.clone())).collect::<Vec<_>>());
    let mut layers = vec![map(&[("kind", Value::from("meta")), ("gallery", Value::from(semio_plugin::surface_name(locale, "All photos", "Alle Fotos")))])];
    for (at, (_, stream, frame)) in pictures.iter().enumerate() {
        let facts = quality[&(stream.id.as_str(), frame.index)];
        let dimensions = remodeling_asset_dimensions(scene, &frame.asset_id).map_or([160.0, 120.0], |(width, height)| [f64::from(width.max(1)), f64::from(height.max(1))]);
        let scale = (SHEET_CELL[0] / dimensions[0]).min(SHEET_CELL[1] / dimensions[1]);
        let (width, height) = (dimensions[0] * scale, dimensions[1] * scale);
        let [x, y] = sheet_cell(at, pictures.len());
        let (left, top, right, bottom) = (x - width / 2.0, y - height / 2.0, x + width / 2.0, y + height / 2.0);
        let out = excluded.contains(&frame.asset_id);
        let badge = [
            (out, labels.photo_excluded),
            (facts.unreadable, labels.photo_unreadable),
            (facts.blurred, labels.photo_blurred),
            (facts.unplaced, labels.photo_unplaced),
        ].into_iter().find(|(shown, _)| *shown).map(|(_, label)| label.as_str());
        let name = names.get(frame.asset_id.as_str()).copied().filter(|name| !name.trim().is_empty()).map_or_else(|| labels.photo_numbered.fill(&[("number", &(first + at + 1).to_string())]).into_string(), str::to_string);
        let data = remodeling_gallery_picture(scene, &frame.asset_id, max_edge);
        let id = format!("{}:{}", stream.id, frame.index);
        layers.push(map(&[
            ("kind", Value::from("image")), ("id", Value::from(id.as_str())), ("label", Value::from(name)),
            ("dataUrl", data.map_or(Value::Null, Value::from)), ("badge", badge.map_or(Value::Null, Value::from)),
            ("x", Value::from(left)), ("y", Value::from(top)), ("width", Value::from(width)), ("height", Value::from(height)),
            ("selected", Value::from(selected.stream_id.as_deref() == Some(stream.id.as_str()) && selected.frame_index == frame.index)),
            ("activate", map(&[("action", Value::from("setFrameCursor")), ("args", map(&[("streamId", Value::from(stream.id.as_str())), ("frameIndex", Value::from(f64::from(frame.index)))]))])),
            ("quickAction", map(&[("label", Value::from(if out { labels.photo_include.as_str() } else { labels.photo_exclude.as_str() })), ("action", Value::from("togglePhoto")), ("args", map(&[("streamId", Value::from(stream.id.as_str())), ("assetId", Value::from(frame.asset_id.as_str()))]))])),
        ]));
        let rejected = badge.is_some();
        let strokes: Vec<[[f64; 2]; 2]> = match (out, rejected) {
            (true, _) => vec![[[left, top], [right, bottom]], [[left, bottom], [right, top]]],
            (false, true) => vec![[[left, bottom], [right, top]]],
            (false, false) => Vec::new(),
        };
        for (stroke, ends) in strokes.iter().enumerate() {
            let points = ends.iter().map(|point| semio_framework_pack_json::array(point.map(Value::from).to_vec())).collect::<Vec<_>>();
            layers.push(semio_framework_pack_json::object([
                ("kind".to_string(), Value::from("polyline")),
                ("id".to_string(), Value::from(format!("sheet-mark-{stroke}-{id}"))),
                ("name".to_string(), Value::from(frame.asset_id.as_str())),
                ("points".to_string(), semio_framework_pack_json::array(points)),
            ]));
        }
    }
    layers
}

fn gallery_manifest_groups(cards: &str, count: usize, previews: Vec<(String, String)>) -> Vec<semio_plugin::CanvasRecordGroup> {
    let mut groups = vec![semio_plugin::CanvasRecordGroup { name: "meta:cards".into(), records: cards[1..cards.len()-1].to_string(), count }];
    for (id, url) in previews {
        let record = semio_framework_pack_json::object([("kind".to_string(), Value::from("gallery-preview")), ("photoId".to_string(), Value::from(id.as_str())), ("dataUrl".to_string(), Value::from(url.as_str()))]);
        groups.push(semio_plugin::CanvasRecordGroup { name: format!("meta:preview:{id}"), records: semio_framework_pack_json::to_string(&record), count: 1 });
    }
    groups
}

/// 🗂️ The button between one picture and the sheet of all of them.
fn sheet_button(id: &str, label: &str, page: usize) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-sheet", "the sheet button could not be assembled");
    let (action, args) = remodeling_action("setFrameCursor", Some(ui_value_map([("streamId", ui_value_text(SHEET_STREAM)?), ("frameIndex", ui_value_number(page as f64))])?))?;
    semio_ui_contract::button(ui_label(label)?)
        .try_id(id)
        .map_err(|_| failed())?
        .try_on_with(semio_ui_contract::Trigger::Activate, action, args.ok_or_else(failed)?)
        .map_err(|_| failed())?
        .try_build()
        .map_err(|_| failed())
}
//#endregion 🔖️Sheet

//#region 🔖️Scene
/// 🎯️ Half-side of a ground-control-point marker, in frame pixels. The host draws a `circle` layer
/// from its bounds rectangle, so the marker is a square box centred on the observed pixel.
const GCP_MARKER_RADIUS_PX: f64 = 6.0;

/// 🪶️ Longest edges the frame picture is tried at, finest first: as stored, then ever smaller copies.
const PICTURE_EDGES: [u32; 7] = [u32::MAX, 2048, 1024, 512, 256, 128, 64];
/// 📏️ No surface holds a longer layer payload, so a longer one is not even assembled.
const LAYERS_BYTES_MAX: usize = 1 << 20;
/// 📍️ Most records drawn on one frame picture.
const OVERLAYS_MAX: usize = 1000;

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

/// 🖼️ The current frame's image record, with its original pixel bounds at every display resolution.
fn frame_image_record(asset_id: &str, asset: &ImageAsset, max_edge: u32) -> Result<Option<String>, ()> {
    let downscaled;
    let data = if max_edge == u32::MAX {
        asset.data.as_str()
    } else {
        downscaled = remodeling_downscaled_picture(&asset.data, max_edge);
        let Some(data) = downscaled.as_deref() else { return Ok(None) };
        data
    };
    if data.len() > LAYERS_BYTES_MAX { return Err(()); }
    let width = f64::from(asset.width);
    let height = f64::from(asset.height);
    let record = semio_framework_pack_json::object([
        ("kind".to_string(), Value::from("image")),
        ("id".to_string(), Value::from(asset_id)),
        ("name".to_string(), Value::from(asset_id)),
        ("dataUrl".to_string(), Value::from(format!("data:{};base64,{data}", asset.mime))),
        ("x".to_string(), Value::from(-width / 2.0)),
        ("y".to_string(), Value::from(-height / 2.0)),
        ("width".to_string(), Value::from(width)),
        ("height".to_string(), Value::from(height)),
    ]);
    let record = semio_framework_pack_json::to_string(&record);
    if record.len() > LAYERS_BYTES_MAX { return Err(()); }
    Ok(Some(record))
}

/// 📍️ The visible prefix of observation and motion records, ordered above the photograph.
fn frame_overlay_layers(scene: &RemodelingSnapshot, stream_id: &str, frame_index: u32, extent: Option<(u32, u32)>) -> Vec<Value> {
    let mut layers = Vec::new();
    let origin = extent.map_or((0.0, 0.0), |(width, height)| (-f64::from(width) / 2.0, -f64::from(height) / 2.0));
    for gcp in &scene.gcps {
        for observation in &gcp.observations {
            if observation.stream_id == stream_id && observation.frame_index == frame_index {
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
                if layers.len() == OVERLAYS_MAX { return layers; }
            }
        }
    }
    if let Some((width, height)) = extent {
        for path in motion_paths(scene).iter().filter(|path| path.stream_id == stream_id) {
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
            if layers.len() == OVERLAYS_MAX { break; }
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
                if layers.len() == OVERLAYS_MAX { break; }
            }
        }
    }
    layers
}

/// 🚧️ Reuses the image source and overlay records across attempts to fit the frame in a publication.
fn frames_surface(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let current = cursored_frame(scene, cursor);
    let picture = current.and_then(|(stream, index)| stream.frames.iter().find(|frame| frame.index == index))
        .and_then(|frame| remodeling_asset(scene, &frame.asset_id).map(|asset| (frame.asset_id.as_str(), asset)));
    let extent = picture.as_ref().map(|(_, asset)| (asset.width, asset.height));
    let overlays: Vec<String> = current.map_or_else(Vec::new, |(stream, index)| frame_overlay_layers(scene, &stream.id, index, extent))
        .iter().map(semio_framework_pack_json::to_string).collect();
    let mut images = [const { None }; PICTURE_EDGES.len()];
    let framing = frames_framing(scene, cursor);
    let mut count = overlays.len();
    loop {
        let prefix = &overlays[..count];
        let overlay_bytes = prefix.iter().map(|record| record.len() + 1).sum::<usize>();
        for (index, max_edge) in PICTURE_EDGES.into_iter().enumerate() {
            let image = images[index].get_or_insert_with(|| picture.as_ref().map_or(Ok(None), |(id, asset)| frame_image_record(id, asset, max_edge)));
            let Ok(image) = image else { continue };
            let image_bytes = image.as_ref().map_or(0, |record| record.len() + 1);
            let bytes = 2 + overlay_bytes + image_bytes - usize::from(count != 0 || image.is_some());
            if bytes > LAYERS_BYTES_MAX { continue; }
            let mut layers_json = String::with_capacity(bytes);
            layers_json.push('[');
            for record in image.iter().chain(prefix.iter()) {
                if layers_json.len() > 1 { layers_json.push(','); }
                layers_json.push_str(record);
            }
            layers_json.push(']');
            let scene_2d = Canvas2dScene { framing: framing.clone(), camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json, snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() };
            if let Some(requests) = requests {
                return semio_plugin::scene_surface_with_resources(REMODELING_PLAY_SURFACE_FRAMES, ContractSurfaceKind::Canvas2d, scene_2d, semio_plugin::surface_name(locale, "Frames", "Bilder"), None, requests);
            }
            if let Some(surface) = semio_plugin::scene_surface_within_credits(REMODELING_PLAY_SURFACE_FRAMES, ContractSurfaceKind::Canvas2d, &scene_2d, semio_plugin::surface_name(locale, "Frames", "Bilder"), None)? {
                return Ok(surface);
            }
        }
        if count == 0 {
            return Err(semio_plugin::PluginAssemblyError::new("ui.frames-surface", "the frames view does not fit one publication"));
        }
        count /= 2;
    }
}

/// 🗂️ Publishes a bounded page of actionable thumbnails with its surrounding navigation.
fn sheet_surface(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor, chosen: &RemodelingTransient, locale: semio_plugin::Locale, labels: &RemodelingLabels, requests: Option<&semio_plugin::WindowResourceRequests<'_>>, prepared: Option<&dyn Fn(&str) -> Option<String>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-sheet", "the photo gallery could not be assembled");
    let title = semio_plugin::surface_name(locale, "All photos", "Alle Fotos");
    let mut body = semio_ui_contract::column().grow(true).padding(EdgeSpace::Each { top: SpaceToken::Xxl, right: SpaceToken::None, bottom: SpaceToken::None, left: SpaceToken::None }).try_id("remodeling-frames.body").map_err(|_| failed())?;
    let (page, pages, total) = sheet_page(scene, cursor);
    if pages > 1 {
        let first = page * SHEET_PAGE_SIZE + 1;
        let last = total.min(first + SHEET_PAGE_SIZE - 1);
        let of = semio_plugin::surface_name(locale, "of", "von");
        let mut navigation = semio_ui_contract::row().gap(SpaceToken::Sm);
        if page > 0 {
            navigation = navigation.try_child(sheet_button("remodeling-frames.previous", semio_plugin::surface_name(locale, "Previous photos", "Vorherige Fotos"), page - 1)?).map_err(|_| failed())?;
        }
        navigation = navigation.try_child(semio_ui_contract::text(ui_label(format!("{first}–{last} {of} {total}"))?).try_build().map_err(|_| failed())?).map_err(|_| failed())?;
        if page + 1 < pages {
            navigation = navigation.try_child(sheet_button("remodeling-frames.next", semio_plugin::surface_name(locale, "Next photos", "Weitere Fotos"), page + 1)?).map_err(|_| failed())?;
        }
        body = body.try_child(navigation.try_build().map_err(|_| failed())?).map_err(|_| failed())?;
    }
    let pictures: Vec<_> = frames_on_sheet_page(scene, page).collect();
    let framing = framing_for_bounds(sheet_bounds(pictures.len()));
    if let Some(requests) = requests.filter(|requests| requests.receives_content()) {
        let cards = sheet_layers(scene, page, &pictures, chosen, 0, locale, labels);
        let count = cards.len();
        let cards = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(cards));
        let previews = pictures.iter().filter_map(|(_, stream, frame)| prepared.and_then(|lookup| lookup(&frame.asset_id)).map(|url| (format!("{}:{}", stream.id, frame.index), url))).collect();
        let mut manifest = semio_plugin::CanvasManifest::default();
        manifest.rebuild(gallery_manifest_groups(&cards, count, previews))?;
        let canvas = Canvas2dScene { framing: Some(framing), camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json: String::new(), snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() };
        let surface = semio_plugin::canvas_manifest_surface(REMODELING_PLAY_SURFACE_FRAMES, canvas, &manifest, title, Some(requests))?;
        return body.try_child(surface).map_err(|_| failed())?.try_build().map_err(|_| failed());
    }
    for edge in [160, 96, 64, 0] {
        let layers = sheet_layers(scene, page, &pictures, chosen, edge, locale, labels);
        let layers_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(layers));
        if layers_json.len() <= LAYERS_BYTES_MAX {
            let canvas = Canvas2dScene { framing: Some(framing.clone()), camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json, snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() };
            if let Some(requests) = requests {
                let surface = semio_plugin::scene_surface_with_resources(REMODELING_PLAY_SURFACE_FRAMES, ContractSurfaceKind::Canvas2d, canvas, title, None, requests)?;
                return body.try_child(surface).map_err(|_| failed())?.try_build().map_err(|_| failed());
            }
            if let Some(surface) = semio_plugin::scene_surface_within_credits(REMODELING_PLAY_SURFACE_FRAMES, ContractSurfaceKind::Canvas2d, &canvas, title, None)? {
                return body.try_child(surface).map_err(|_| failed())?.try_build().map_err(|_| failed());
            }
        }
    }
    Err(failed())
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

fn detail_frame<'a>(scene: &'a RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> Option<(&'a MediaStream, &'a FrameRef)> {
    if showing_sheet(cursor) { return None; }
    let (stream, index) = cursored_frame(scene, cursor)?;
    stream.frames.iter().find(|frame| frame.index == index).map(|frame| (stream, frame))
}

/// 📐️ The camera centre fields for the photo currently displayed in Frames.
pub(crate) fn camera_position_measure(scene: &RemodelingSnapshot, config: &RemodelingFramesWindowConfig, locale: semio_plugin::Locale) -> Option<WindowMeasure> {
    let (stream, frame) = detail_frame(scene, &config.frame_cursor)?;
    crate::editor::remodeling::modes::model::windows::model::camera_position_measure_for_frame(scene, stream, frame, locale)
}

/// 🤝️ The cursor a Frames window shows: the picture selected anywhere (the time cursor, moved by a camera picked in
/// the Model window too), else the window's own.
pub fn followed(own: &RemodelingFrameCursor, selected_stream: Option<&str>, selected_frame: u32) -> RemodelingFrameCursor {
    if showing_sheet(own) { return own.clone(); }
    selected_stream.map_or_else(|| own.clone(), |stream| RemodelingFrameCursor { stream_id: Some(stream.to_string()), frame_index: selected_frame })
}

/// 🕳️ Room around an empty state, so the window tabs and the Actions button do not cover its first line.
pub const EMPTY_STATE_PADDING: EdgeSpace = EdgeSpace::Each { top: SpaceToken::Xxl, right: SpaceToken::Md, bottom: SpaceToken::Md, left: SpaceToken::Md };

/// 📥️ The buttons of an empty `window` that start a photo import and a video import, labelled `photos` and `video`.
pub fn import_buttons(window: &str, photos: &str, video: &str) -> semio_plugin::UiAssemblyResult<Vec<semio_plugin::BuiltNode>> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.import-button", "an import button could not be assembled");
    [("import-photos", photos, "importFrames"), ("import-video", video, "importVideo")]
        .into_iter()
        .map(|(id, label, command)| {
            let (action, _) = remodeling_action(command, None)?;
            semio_ui_contract::button(ui_label(label)?).try_id(format!("{window}.{id}")).map_err(|_| failed())?.try_on(semio_ui_contract::Trigger::Activate, action).map_err(|_| failed())?.try_build().map_err(|_| failed())
        })
        .collect()
}

/// 📭️ A document without media says what to do next and offers both imports where its frames would be.
fn empty_state(locale: semio_plugin::Locale, labels: &RemodelingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-empty", "the empty frames view could not be assembled");
    let line = |id: &str, message: &str| semio_ui_contract::text(ui_label(message)?).try_id(id).map_err(|_| failed())?.try_build().map_err(|_| failed());
    let next = semio_plugin::surface_name(locale, "Import photos or a video to start. Take overlapping pictures all around the object, then run the reconstruction.", "Zuerst Fotos oder ein Video importieren. Das Objekt rundherum mit Überlappung aufnehmen, dann die Rekonstruktion starten.");
    let mut body = semio_ui_contract::column().grow(true).padding(EMPTY_STATE_PADDING).try_id("remodeling-frames.media").map_err(|_| failed())?;
    let lines = [line("remodeling-frames.empty", labels.no_streams.as_str())?, line("remodeling-frames.next", next)?];
    for child in lines.into_iter().chain(import_buttons("remodeling-frames", labels.import_photos.as_str(), labels.import_video.as_str())?) {
        body = body.try_child(child).map_err(|_| failed())?;
    }
    body.try_build().map_err(|_| failed())
}

pub fn render(scene: &RemodelingSnapshot, config: &RemodelingFramesWindowConfig, playing: bool, locale: semio_plugin::Locale, labels: &RemodelingLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_inspected(scene, config, playing, &Default::default(), locale, labels, None, None, None, false, false)
}

/// 🔎️ [`render`] with what the window inspects: the picture, its depth or confidence, or the matches of two pictures.
fn selected_camera_buttons(scene: &RemodelingSnapshot, stream: &MediaStream, frame: &FrameRef, locale: semio_plugin::Locale, can_start: bool) -> semio_plugin::UiAssemblyResult<Vec<semio_plugin::BuiltNode>> {
    let stream_id = stream.id.as_str();
    let prior = scene.frame_priors.iter().find(|prior| prior.asset_id == frame.asset_id).and_then(|prior| prior.pose.as_ref());
    let recovered = scene.reconstructed_camera_for(stream_id, frame.index).is_some();
    let failed = || semio_plugin::PluginAssemblyError::new("ui.camera-actions", "camera actions could not be assembled");
    let mut buttons = Vec::new();
    if prior.is_some() || !recovered {
        let (mode, en, de) = if prior.is_some() { ("clear", "Clear camera pose prior", "Kamerapose-Vorgabe entfernen") } else { ("initialize", "Set camera position at origin", "Kameraposition auf Ursprung setzen") };
        let args = ui_value_map([("streamId", ui_value_text(stream_id)?), ("assetId", ui_value_text(&frame.asset_id)?), ("mode", ui_value_text(mode)?)])?;
        let (action, args) = remodeling_action("setCameraPoseMode", Some(args))?;
        let mut button = semio_ui_contract::button(ui_label(semio_plugin::surface_name(locale, en, de))?).try_id("remodeling-frames.camera-pose").map_err(|_| failed())?;
        button = match args { Some(args) => button.try_on_with(semio_ui_contract::Trigger::Activate, action, args), None => button.try_on(semio_ui_contract::Trigger::Activate, action) }.map_err(|_| failed())?;
        buttons.push(button.try_build().map_err(|_| failed())?);
    }
    if !can_start { return Ok(buttons); }
    buttons.push(estimate_camera_button(locale, false)?);
    Ok(buttons)
}

fn estimate_camera_button(locale: semio_plugin::Locale, retry: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.camera-actions", "camera actions could not be assembled");
    let args = ui_value_map([("toolId", ui_value_text("reconstruction")?)])?;
    let (action, args) = remodeling_action("toolRunStart", Some(args))?;
    let (en, de) = if retry { ("Retry camera position estimation", "Kamerapositionsschätzung erneut versuchen") } else { ("Estimate camera positions (reconstruct all photos)", "Kamerapositionen schätzen (alle Fotos rekonstruieren)") };
    let mut button = semio_ui_contract::button(ui_label(semio_plugin::surface_name(locale, en, de))?).try_id("remodeling-frames.estimate-cameras").map_err(|_| failed())?;
    button = match args { Some(args) => button.try_on_with(semio_ui_contract::Trigger::Activate, action, args), None => button.try_on(semio_ui_contract::Trigger::Activate, action) }.map_err(|_| failed())?;
    button.try_build().map_err(|_| failed())
}

fn frame_run_status(scene: &RemodelingSnapshot, run: Option<RunState<'_>>, locale: semio_plugin::Locale, importing: bool, transaction_open: bool) -> semio_plugin::UiAssemblyResult<Vec<semio_plugin::BuiltNode>> {
    if importing { return run_view::run_view_with_transaction(scene, run, locale, true); }
    if let Some(active) = run.filter(|run| !run.state.is_terminal()) {
        if active.tool_id == reconstruction::TOOL_ID { return run_view::run_view_with_transaction(scene, Some(active), locale, false); }
        let message = semio_plugin::surface_name(locale, "Wait for another operation to finish before estimating camera positions.", "Vor dem Schätzen der Kamerapositionen den anderen Vorgang abschließen.");
        return Ok(vec![semio_ui_contract::text(ui_label(message)?).try_id("remodeling-frames.run-busy").map_err(|_| semio_plugin::PluginAssemblyError::new("ui.frames-run", "the run status could not be assembled"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.frames-run", "the run status could not be assembled"))?]);
    }
    if transaction_open {
        let message = semio_plugin::surface_name(locale, "Finish the current edit before estimating camera positions.", "Vor dem Schätzen der Kamerapositionen die aktuelle Bearbeitung abschließen.");
        return Ok(vec![semio_ui_contract::text(ui_label(message)?).try_id("remodeling-frames.edit-busy").map_err(|_| semio_plugin::PluginAssemblyError::new("ui.frames-run", "the run status could not be assembled"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.frames-run", "the run status could not be assembled"))?]);
    }
    if let Some(run) = run.filter(|run| run.tool_id == reconstruction::TOOL_ID && run.state == ToolRunState::Faulted) {
        let title = semio_plugin::surface_name(locale, "Camera position estimation failed.", "Kamerapositionen konnten nicht geschätzt werden.");
        return run_view::fault_messages(&run, locale, title);
    }
    Ok(Vec::new())
}

pub fn render_inspected(scene: &RemodelingSnapshot, config: &RemodelingFramesWindowConfig, playing: bool, chosen: &RemodelingTransient, locale: semio_plugin::Locale, labels: &RemodelingLabels, requests: Option<&semio_plugin::WindowResourceRequests<'_>>, prepared: Option<&dyn Fn(&str) -> Option<String>>, run: Option<RunState<'_>>, importing: bool, transaction_open: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    if scene.streams.iter().all(|stream| stream.frames.is_empty()) {
        if !importing { return empty_state(locale, labels); }
        let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-import", "the import status could not be assembled");
        let mut body = semio_ui_contract::column().grow(true).padding(EMPTY_STATE_PADDING).try_id("remodeling-frames.media").map_err(|_| failed())?;
        for child in frame_run_status(scene, run, locale, importing, transaction_open)? { body = body.try_child(child).map_err(|_| failed())?; }
        return body.try_build().map_err(|_| failed());
    }
    if showing_sheet(&config.frame_cursor) {
        let mut status = frame_run_status(scene, run, locale, importing, transaction_open)?;
        if !importing && !transaction_open && run.is_some_and(|run| run.tool_id == reconstruction::TOOL_ID && run.state == ToolRunState::Faulted) { status.push(estimate_camera_button(locale, true)?); }
        let sheet = sheet_surface(scene, &config.frame_cursor, chosen, locale, labels, requests, prepared)?;
        if status.is_empty() { return Ok(sheet); }
        let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-sheet-status", "the gallery status could not be assembled");
        let mut body = semio_ui_contract::column().grow(true).try_id("remodeling-frames.sheet-status").map_err(|_| failed())?;
        for child in status.into_iter().chain(std::iter::once(sheet)) { body = body.try_child(child).map_err(|_| failed())?; }
        return body.try_build().map_err(|_| failed());
    }
    let (inspected, controls) = inspection::inspection(scene, &config.frame_cursor, chosen, locale)?.map_or((None, Vec::new()), |shown| (shown.surface, shown.controls));
    let surface = match inspected {
        Some(surface) => surface,
        None => frames_surface(scene, &config.frame_cursor, locale, requests)?,
    };
    let failed = || semio_plugin::PluginAssemblyError::new("ui.frames-body", "the frames view could not be assembled");
    let mut body = semio_ui_contract::column().grow(true).try_id("remodeling-frames.body").map_err(|_| failed())?;
    let page = sheet_page_of_frame(scene, &config.frame_cursor);
    let all = sheet_button("remodeling-frames.sheet", semio_plugin::surface_name(locale, "All photos", "Alle Fotos"), page)?;
    let mut toolbar = semio_ui_contract::row().wrap(true).try_id("remodeling-frames.toolbar").map_err(|_| failed())?;
    for action in [all, play_button(playing, labels)?] {
        toolbar = toolbar.try_child(action).map_err(|_| failed())?;
    }
    let shown_frame = detail_frame(scene, &config.frame_cursor);
    if let Some((stream, frame)) = shown_frame {
        let excluded = excluded_photos(scene).contains(&frame.asset_id);
        let label = if excluded { labels.photo_include } else { labels.photo_exclude };
        let args = ui_value_map([("streamId", ui_value_text(&stream.id)?), ("assetId", ui_value_text(&frame.asset_id)?)])?;
        let (action, args) = remodeling_action("togglePhoto", Some(args))?;
        let button = semio_ui_contract::button(ui_label(label.as_str())?)
            .try_id("remodeling-frames.photo-inclusion").map_err(|_| failed())?
            .try_on_with(semio_ui_contract::Trigger::Activate, action, args.ok_or_else(failed)?).map_err(|_| failed())?
            .try_build().map_err(|_| failed())?;
        toolbar = toolbar.try_child(button).map_err(|_| failed())?;
    }
    let status = frame_run_status(scene, run, locale, importing, transaction_open)?;
    let can_start = !importing && !transaction_open && run.is_none_or(|run| run.state.is_terminal());
    let camera_buttons = match shown_frame {
        Some((stream, frame)) => selected_camera_buttons(scene, stream, frame, locale, can_start)?,
        None => Vec::new(),
    };
    for child in std::iter::once(toolbar.try_build().map_err(|_| failed())?).chain(status).chain(std::iter::once(surface)).chain(controls).chain(camera_buttons) {
        body = body.try_child(child).map_err(|_| failed())?;
    }
    body.try_build().map_err(|_| failed())
}
//#endregion 🔖️Scene

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🗂️sheet/🦀️.rs"]
mod sheet_tests;
//#endregion 🧪️Tests
