//! 🔎️ What lets a reconstruction be inspected: the quality of the sparse points, a depth and confidence picture per
//! dense view and the correspondences of matched picture pairs, stored as three application/json assets (schema beside
//! this file). The builders turn the engine's arrays into the asset texts, the readers hand them to the windows and the
//! views draw them as canvas layers. Editor and viewer share all of it.

use std::sync::{Arc, Mutex, PoisonError};

use super::{jpg_engine, preview::box_filtered};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, RemodelingSnapshot};
use serde_json::json;

#[path = "🎛️controls/🦀️.rs"]
mod controls;
pub use controls::*;

pub const POINT_QUALITY_ASSET_ID: &str = "point-quality";
pub const DEPTH_VIEWS_ASSET_ID: &str = "depth-views";
pub const MATCH_PAIRS_ASSET_ID: &str = "match-pairs";
pub const INSPECTION_MIME: &str = "application/json";

/// 🔢️ Most points the quality asset holds, the envelope of a stored sparse cloud.
const POINTS_MAX: usize = 1 << 20;
/// 📏️ Longest edge of a depth or confidence picture.
pub const DEPTH_PICTURE_EDGE_MAX: u32 = 320;
/// 📦️ Picture bytes (base64) the depth asset holds at most.
const DEPTH_VIEWS_MAX_BYTES: usize = 24 << 20;
/// 🔗️ Most correspondences one pair keeps; the cap the session passes to the engine.
pub const PAIR_CORRESPONDENCES_MAX: usize = 200;
/// 👯️ Most pairs the match asset holds.
const PAIRS_MAX: usize = 1_024;

//#region 🔖️Forms
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct PointQualityAsset {
    pub count: u32,
    pub reprojection_error_px: String,
    pub view_count: String,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct DepthPicture {
    pub stream_id: String,
    pub frame_index: u32,
    pub width: u32,
    pub height: u32,
    pub nearest: f32,
    pub farthest: f32,
    pub depth_png: String,
    pub confidence_png: String,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct DepthViews {
    pub views: Vec<DepthPicture>,
    pub omitted: u32,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct PairPicture {
    pub stream_id: String,
    pub frame_index: u32,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct MatchPair {
    pub first: PairPicture,
    pub second: PairPicture,
    pub pixels: Vec<f32>,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct MatchPairs {
    pub pairs: Vec<MatchPair>,
    pub omitted: u32,
}
//#endregion 🔖️Forms

/// 🎞️ The stream id and frame index of an engine frame entity, `stream_ids` being indexed by the engine's stream ordinal.
fn frame_of(entity: u64, stream_ids: &[String]) -> Option<(String, u32)> {
    let stream = stream_ids.get(usize::try_from(entity >> 32).ok()?)?;
    Some((stream.clone(), (entity & u64::from(u32::MAX)) as u32))
}

//#region 🔖️Colours
/// 🌈️ Far or unsure to near or sure: the five stops of the viridis map.
const RAMP: [[u8; 3]; 5] = [[68, 1, 84], [59, 82, 139], [33, 145, 140], [94, 201, 98], [253, 231, 37]];

/// 🎨️ The colour at `t` in `0..=1`.
pub fn ramp(t: f32) -> [u8; 3] {
    let at = f64::from(t.clamp(0.0, 1.0)) * (RAMP.len() - 1) as f64;
    let low = (at.floor() as usize).min(RAMP.len() - 2);
    let share = at - low as f64;
    std::array::from_fn(|channel| (f64::from(RAMP[low][channel]) * (1.0 - share) + f64::from(RAMP[low + 1][channel]) * share).round() as u8)
}

/// 🚦️ Good to bad: blue, light blue, orange, red.
pub const QUALITY_COLOURS: [[u8; 3]; 4] = [[33, 102, 172], [103, 169, 207], [241, 163, 64], [178, 24, 43]];

/// 🎯️ The class of a reprojection error: below 0.5 px, below 1 px, below 2 px, above.
pub fn error_class(error_px: f32) -> usize {
    if error_px < 0.5 { 0 } else if error_px < 1.0 { 1 } else if error_px < 2.0 { 2 } else { 3 }
}

/// 👀️ The class of a view count: six or more, four or five, three, two or fewer.
pub fn views_class(views: u16) -> usize {
    match views {
        6.. => 0,
        4 | 5 => 1,
        3 => 2,
        _ => 3,
    }
}

/// 🎨️ One RGB triple per point, by error or by view count.
pub fn point_colours(quality: &[(f32, u16)], by_views: bool) -> Vec<u8> {
    quality.iter().flat_map(|(error, views)| QUALITY_COLOURS[if by_views { views_class(*views) } else { error_class(*error) }]).collect()
}

/// 🔢️ How many points fall into each class.
pub fn class_counts(quality: &[(f32, u16)], by_views: bool) -> [usize; 4] {
    let mut counts = [0; 4];
    for (error, views) in quality {
        counts[if by_views { views_class(*views) } else { error_class(*error) }] += 1;
    }
    counts
}
//#endregion 🔖️Colours

//#region 🔖️Builders
/// 🎯️ The `point-quality` asset text of the first `published_points` points (the published sparse cloud is a prefix of the
/// engine's points); `quality` yields `(reprojection_error_px, view_count)` in the engine's point order.
pub fn point_quality_text(quality: impl IntoIterator<Item = (f32, u16)>, published_points: usize) -> Option<String> {
    let mut errors = Vec::new();
    let mut views = Vec::new();
    let mut count = 0u32;
    for (error, seen) in quality.into_iter().take(published_points.min(POINTS_MAX)) {
        errors.extend_from_slice(&error.to_le_bytes());
        views.extend_from_slice(&seen.to_le_bytes());
        count += 1;
    }
    (count > 0).then(|| semio_framework_pack_json::to_json_string(&PointQualityAsset { count, reprojection_error_px: base64_codec::base64_standard_encode(errors), view_count: base64_codec::base64_standard_encode(views) }))
}

/// 📐️ The size of a picture of a `width` by `height` map.
pub fn picture_extent(width: u32, height: u32) -> [u32; 2] {
    let long = width.max(height);
    if long <= DEPTH_PICTURE_EDGE_MAX {
        return [width, height];
    }
    let scale = |side: u32| ((u64::from(side) * u64::from(DEPTH_PICTURE_EDGE_MAX) + u64::from(long) / 2) / u64::from(long)).max(1) as u32;
    [scale(width), scale(height)]
}

/// 🖼️ A base64 PNG of the map, nearest-sampled to the picture size; `colour` gives `None` for an unknown pixel (black).
fn picture(values: &[f32], width: u32, height: u32, colour: impl Fn(f32) -> Option<[u8; 3]>) -> Option<String> {
    let [columns, rows] = picture_extent(width, height);
    let source = |at: u32, to: u32, from: u32| (((u64::from(at) * 2 + 1) * u64::from(from)) / (u64::from(to) * 2)) as usize;
    let mut data = Vec::with_capacity(columns as usize * rows as usize * 4);
    for row in 0..rows {
        let y = source(row, rows, height);
        for column in 0..columns {
            let [r, g, b] = colour(values[y * width as usize + source(column, columns, width)]).unwrap_or_default();
            data.extend_from_slice(&[r, g, b, 255]);
        }
    }
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: columns, height: rows, pixels: data }).ok()?;
    Some(base64_codec::base64_standard_encode(png))
}

/// 🌫️ Collects the `depth-views` asset one dense view at a time, so that each map can be handed over while it still
/// exists.
#[derive(Debug, Default, semio_framework_value::RetireOwned)]
pub struct DepthViewsBuilder {
    views: DepthViews,
    bytes: usize,
}

impl DepthViewsBuilder {
    /// ➕️ Adds one dense view; `false` for a released or ill-sized map, an unknown stream and a view over the size bound.
    pub fn push(&mut self, frame: u64, width: u32, height: u32, depth: &[f32], confidence: impl IntoIterator<Item = f32>, stream_ids: &[String]) -> bool {
        let pixels = width as usize * height as usize;
        if pixels == 0 || depth.len() != pixels {
            return false;
        }
        let confidence: Vec<f32> = confidence.into_iter().collect();
        if confidence.len() != pixels {
            return false;
        }
        let Some((stream_id, frame_index)) = frame_of(frame, stream_ids) else { return false };
        let known = |value: f32| value.is_finite() && value > 0.0;
        let (nearest, farthest) = depth.iter().copied().filter(|value| known(*value)).fold((f32::INFINITY, 0.0_f32), |(low, high), value| (low.min(value), high.max(value)));
        let nearest = if nearest.is_finite() { nearest } else { 0.0 };
        let span = farthest - nearest;
        let depth_png = picture(depth, width, height, |value| known(value).then(|| ramp(if span > 0.0 { (farthest - value) / span } else { 1.0 })));
        let confidence_png = picture(&confidence, width, height, |value| known(value).then(|| ramp(value)));
        let (Some(depth_png), Some(confidence_png)) = (depth_png, confidence_png) else { return false };
        let bytes = depth_png.len() + confidence_png.len();
        if self.bytes + bytes > DEPTH_VIEWS_MAX_BYTES {
            self.views.omitted += 1;
            return false;
        }
        self.bytes += bytes;
        let [width, height] = picture_extent(width, height);
        self.views.views.push(DepthPicture { stream_id, frame_index, width, height, nearest, farthest, depth_png, confidence_png });
        true
    }

    /// 🏁️ The asset text; `None` without any view.
    pub fn finish(self) -> Option<String> {
        (!self.views.views.is_empty()).then(|| semio_framework_pack_json::to_json_string(&self.views))
    }
}

/// 🔗️ Collects the `match-pairs` asset one matched pair at a time.
#[derive(Debug, Default, semio_framework_value::RetireOwned)]
pub struct MatchPairsBuilder {
    matches: MatchPairs,
}

impl MatchPairsBuilder {
    /// ➕️ Adds one pair; `pixels` are `[x1, y1, x2, y2]` on the picture grids `first_extent` and `second_extent` and are
    /// stored as fractions of them, so that any size of the two pictures can be drawn on. `false` for an empty pair, an
    /// unknown stream and a pair over the bound.
    pub fn push(&mut self, first: u64, second: u64, pixels: &[[f32; 4]], first_extent: [u32; 2], second_extent: [u32; 2], stream_ids: &[String]) -> bool {
        let (Some((first_stream, first_index)), Some((second_stream, second_index))) = (frame_of(first, stream_ids), frame_of(second, stream_ids)) else { return false };
        if pixels.is_empty() || first_extent.contains(&0) || second_extent.contains(&0) {
            return false;
        }
        if self.matches.pairs.len() >= PAIRS_MAX {
            self.matches.omitted += 1;
            return false;
        }
        let step = pixels.len().div_ceil(PAIR_CORRESPONDENCES_MAX);
        let extents = [first_extent[0], first_extent[1], second_extent[0], second_extent[1]];
        let fraction = |value: f32, extent: u32| ((value / extent as f32).clamp(0.0, 1.0) * 100_000.0).round() / 100_000.0;
        let pixels = pixels.iter().step_by(step).filter(|row| row.iter().all(|value| value.is_finite())).flat_map(|row| std::array::from_fn::<f32, 4, _>(|at| fraction(row[at], extents[at]))).collect();
        self.matches.pairs.push(MatchPair { first: PairPicture { stream_id: first_stream, frame_index: first_index }, second: PairPicture { stream_id: second_stream, frame_index: second_index }, pixels });
        true
    }

    /// 🏁️ The asset text; `None` without any pair.
    pub fn finish(self) -> Option<String> {
        (!self.matches.pairs.is_empty()).then(|| semio_framework_pack_json::to_json_string(&self.matches))
    }
}
//#endregion 🔖️Builders

//#region 🔖️Readers
type Cache<T> = Mutex<Option<(String, Arc<T>)>>;

/// 🗃️ The decoded asset, derived once per stored content; `None` without sparse points, since the asset belongs to them.
fn cached<T>(scene: &RemodelingSnapshot, asset_id: &str, slot: &Cache<T>, decode: impl FnOnce(&str) -> Option<T>) -> Option<Arc<T>> {
    scene.results.sparse.as_ref()?;
    let key = scene.assets.get(asset_id)?.child_id.as_str().to_string();
    let mut latest = slot.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, value)) = latest.as_ref().filter(|(cached, _)| *cached == key) {
        return Some(value.clone());
    }
    let asset = remodeling_asset(scene, asset_id).filter(|asset| asset.mime == INSPECTION_MIME)?;
    let text = String::from_utf8(base64_codec::base64_standard_decode(asset.data.as_bytes()).ok()?).ok()?;
    let value = Arc::new(decode(&text)?);
    *latest = Some((key, value.clone()));
    Some(value)
}

/// 🔓️ The `(reprojection_error_px, view_count)` rows of a quality asset text.
pub fn decode_point_quality(text: &str) -> Option<Vec<(f32, u16)>> {
    let asset = semio_framework_pack_json::from_json_str::<PointQualityAsset>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let errors = base64_codec::base64_standard_decode(asset.reprojection_error_px.as_bytes()).ok()?;
    let views = base64_codec::base64_standard_decode(asset.view_count.as_bytes()).ok()?;
    let count = asset.count as usize;
    if count > POINTS_MAX || errors.len() != count * 4 || views.len() != count * 2 {
        return None;
    }
    Some(errors.as_chunks::<4>().0.iter().zip(views.as_chunks::<2>().0).map(|(error, seen)| (f32::from_le_bytes(*error), u16::from_le_bytes(*seen))).collect())
}

/// 🎯️ The quality of every stored sparse point.
pub fn point_quality(scene: &RemodelingSnapshot) -> Option<Arc<Vec<(f32, u16)>>> {
    static LATEST: Cache<Vec<(f32, u16)>> = Mutex::new(None);
    cached(scene, POINT_QUALITY_ASSET_ID, &LATEST, decode_point_quality)
}

/// 🌫️ The depth and confidence pictures.
pub fn depth_views(scene: &RemodelingSnapshot) -> Option<Arc<DepthViews>> {
    static LATEST: Cache<DepthViews> = Mutex::new(None);
    cached(scene, DEPTH_VIEWS_ASSET_ID, &LATEST, |text| semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok())
}

/// 🔗️ The matched pairs.
pub fn match_pairs(scene: &RemodelingSnapshot) -> Option<Arc<MatchPairs>> {
    static LATEST: Cache<MatchPairs> = Mutex::new(None);
    cached(scene, MATCH_PAIRS_ASSET_ID, &LATEST, |text| semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok())
}
//#endregion 🔖️Readers

//#region 🔖️Layout
/// ↔️ The top-left corners of two pictures side by side, centred on the origin with `gap` between them.
pub fn pair_layout(first: [f64; 2], second: [f64; 2], gap: f64) -> [[f64; 2]; 2] {
    let left = -(first[0] + gap + second[0]) / 2.0;
    [[left, -first[1] / 2.0], [left + first[0] + gap, -second[1] / 2.0]]
}

/// 📏️ The segment end points of every correspondence of `pair` between pictures drawn `first` and `second` big.
pub fn match_segments(pair: &MatchPair, first: [f64; 2], second: [f64; 2], gap: f64) -> Vec<[f64; 2]> {
    let [left, right] = pair_layout(first, second, gap);
    let place = |origin: [f64; 2], size: [f64; 2], x: f32, y: f32| [origin[0] + f64::from(x) * size[0], origin[1] + f64::from(y) * size[1]];
    pair.pixels.as_chunks::<4>().0.iter().flat_map(|[x1, y1, x2, y2]| [place(left, first, *x1, *y1), place(right, second, *x2, *y2)]).collect()
}

/// ✂️ The first corner of a window of `edge` pixels around the fraction `centre` of a side of `side` pixels, kept inside.
pub fn crop_origin(centre: f32, side: u32, edge: u32) -> u32 {
    let at = (f64::from(centre) * f64::from(side)).round() - f64::from(edge) / 2.0;
    at.clamp(0.0, f64::from(side.saturating_sub(edge))) as u32
}
//#endregion 🔖️Layout

//#region 🔖️Pictures
/// 📏️ Long edges of the two match pictures, the next smaller one where the surface would overdraw its publication.
pub const MATCH_PICTURE_EDGES: [u32; 3] = [1_024, 640, 384];
/// 🔬️ Edge of the full-size window a zoom shows of each picture.
pub const MATCH_CROP_EDGE: u32 = 320;

/// 🧱️ A decoded stored picture.
struct Raster {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

/// 🖼️ A picture ready for the canvas.
struct Picture {
    url: String,
    width: u32,
    height: u32,
}

/// 🗃️ The last few values derived from stored content, newest last.
type Recent<T> = Mutex<Vec<(String, Arc<T>)>>;

fn recent<T>(cache: &Recent<T>, keep: usize, key: String, make: impl FnOnce() -> Option<T>) -> Option<Arc<T>> {
    let mut entries = cache.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(at) = entries.iter().position(|(kept, _)| *kept == key) {
        let entry = entries.remove(at);
        let value = entry.1.clone();
        entries.push(entry);
        return Some(value);
    }
    let value = Arc::new(make()?);
    if entries.len() >= keep {
        entries.remove(0);
    }
    entries.push((key, value.clone()));
    Some(value)
}

/// 🎞️ The asset id of one frame's stored picture.
fn frame_asset_id<'a>(scene: &'a RemodelingSnapshot, stream_id: &str, frame_index: u32) -> Option<&'a str> {
    let frame = scene.streams.iter().find(|stream| stream.id == stream_id)?.frames.iter().find(|frame| frame.index == frame_index)?;
    Some(&frame.asset_id)
}

/// 🔓️ The decoded picture of an asset, decoded once per stored content while it is one of the last two.
fn raster(scene: &RemodelingSnapshot, asset_id: &str) -> Option<Arc<Raster>> {
    static DECODED: Recent<Raster> = Mutex::new(Vec::new());
    let key = scene.assets.get(asset_id)?.child_id.as_str().to_string();
    recent(&DECODED, 2, key, || {
        let bytes = base64_codec::base64_standard_decode(remodeling_asset(scene, asset_id)?.data.as_bytes()).ok()?;
        if bytes.starts_with(&[0xFF, 0xD8]) {
            let image = jpg_engine::decode_jpg(&bytes).ok()?.image;
            Some(Raster { width: image.width, height: image.height, pixels: image.pixels })
        } else {
            let image = semio_framework_pixels::decode_png(&bytes).ok()?;
            Some(Raster { width: image.width, height: image.height, pixels: image.pixels })
        }
    })
}

/// 📤️ A JPEG data URL of RGBA pixels.
fn jpeg_picture(width: u32, height: u32, pixels: Vec<u8>) -> Option<Picture> {
    let snapshot = semio_s_artifact_stdio_jpg::JpgSnapshot { image: semio_s_artifact_stdio_jpg::JpgImage { width, height, pixels, ..Default::default() }, ..Default::default() };
    let bytes = jpg_engine::encode_jpg(&snapshot, &jpg_engine::JpgEncodeOptions { quality: 75, ..Default::default() }).ok()?;
    Some(Picture { url: format!("data:image/jpeg;base64,{}", base64_codec::base64_standard_encode(bytes)), width, height })
}

/// 🔽️ The picture of an asset with neither side over `edge`, derived once per stored content and edge.
fn reduced(scene: &RemodelingSnapshot, asset_id: &str, edge: u32) -> Option<Arc<Picture>> {
    static REDUCED: Recent<Picture> = Mutex::new(Vec::new());
    let key = format!("{}|{edge}", scene.assets.get(asset_id)?.child_id.as_str());
    recent(&REDUCED, 8, key, || {
        let full = raster(scene, asset_id)?;
        let factor = full.width.max(full.height).div_ceil(edge).max(1);
        let (width, height, pixels) = box_filtered(&full.pixels, full.width as usize, full.height as usize, factor as usize)?;
        jpeg_picture(width as u32, height as u32, pixels)
    })
}
//#endregion 🔖️Pictures

//#region 🔖️Views
/// 🗺️ One canvas picture: its layers, the region to fit and a number that changes when the region does.
pub struct CanvasView {
    pub layers_json: String,
    pub bounds: [f64; 4],
    pub revision: u32,
}

fn image_layer(id: &str, url: &str, origin: [f64; 2], size: [f64; 2]) -> serde_json::Value {
    json!({ "kind": "image", "id": id, "name": id, "dataUrl": url, "x": origin[0], "y": origin[1], "width": size[0], "height": size[1] })
}

fn line_layer(points: Vec<[f64; 2]>) -> serde_json::Value {
    json!({ "kind": "polyline", "id": "remodeling-match-lines", "name": "remodeling-match-lines", "points": points })
}

fn canvas_view(layers: Vec<serde_json::Value>, bounds: [f64; 4], identity: String) -> CanvasView {
    let revision = identity.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    CanvasView { layers_json: serde_json::Value::Array(layers).to_string(), bounds, revision }
}

/// 🌫️ The depth or confidence picture of one frame, stretched over the frame's extent.
pub fn depth_picture_view(scene: &RemodelingSnapshot, view: &DepthPicture, confidence: bool) -> Option<CanvasView> {
    let asset = remodeling_asset(scene, frame_asset_id(scene, &view.stream_id, view.frame_index)?)?;
    let size = [f64::from(asset.width), f64::from(asset.height)];
    let data = if confidence { &view.confidence_png } else { &view.depth_png };
    let layer = image_layer("remodeling-inspection", &format!("data:image/png;base64,{data}"), [-size[0] / 2.0, -size[1] / 2.0], size);
    Some(canvas_view(vec![layer], [-size[0] / 2.0, -size[1] / 2.0, size[0] / 2.0, size[1] / 2.0], format!("depth|{}|{}", view.stream_id, view.frame_index)))
}

/// 🔗️ Both pictures of a pair reduced to `edge`, side by side, with a line per correspondence.
pub fn match_view(scene: &RemodelingSnapshot, pair: &MatchPair, edge: u32) -> Option<CanvasView> {
    let first = reduced(scene, frame_asset_id(scene, &pair.first.stream_id, pair.first.frame_index)?, edge)?;
    let second = reduced(scene, frame_asset_id(scene, &pair.second.stream_id, pair.second.frame_index)?, edge)?;
    let size = |picture: &Picture| [f64::from(picture.width), f64::from(picture.height)];
    let (first_size, second_size) = (size(&first), size(&second));
    let gap = (first_size[0] / 50.0).max(8.0);
    let [left, right] = pair_layout(first_size, second_size, gap);
    let layers = vec![image_layer("remodeling-match-first", &first.url, left, first_size), image_layer("remodeling-match-second", &second.url, right, second_size), line_layer(match_segments(pair, first_size, second_size, gap))];
    let height = first_size[1].max(second_size[1]);
    Some(canvas_view(layers, [left[0], -height / 2.0, right[0] + second_size[0], height / 2.0], format!("pair|{}|{}|{}|{}", pair.first.stream_id, pair.first.frame_index, pair.second.stream_id, pair.second.frame_index)))
}

/// 🔬️ Full-size windows of both pictures around correspondence `number` (from 1), with every correspondence that lies in
/// both; the chosen one is marked.
pub fn zoom_view(scene: &RemodelingSnapshot, pair: &MatchPair, number: usize) -> Option<CanvasView> {
    let rows = pair.pixels.as_chunks::<4>().0;
    let chosen = rows.get(number.checked_sub(1)?)?;
    let window = |picture: &PairPicture, centre: [f32; 2]| {
        let full = raster(scene, frame_asset_id(scene, &picture.stream_id, picture.frame_index)?)?;
        let size = [full.width.min(MATCH_CROP_EDGE), full.height.min(MATCH_CROP_EDGE)];
        let origin = [crop_origin(centre[0], full.width, size[0]), crop_origin(centre[1], full.height, size[1])];
        let pixels: Vec<u8> = (origin[1]..origin[1] + size[1]).flat_map(|row| {
            let start = (row as usize * full.width as usize + origin[0] as usize) * 4;
            full.pixels[start..start + size[0] as usize * 4].iter().copied()
        }).collect();
        Some((jpeg_picture(size[0], size[1], pixels)?, origin.map(f64::from), [f64::from(full.width), f64::from(full.height)]))
    };
    let (first, first_origin, first_full) = window(&pair.first, [chosen[0], chosen[1]])?;
    let (second, second_origin, second_full) = window(&pair.second, [chosen[2], chosen[3]])?;
    let size = |picture: &Picture| [f64::from(picture.width), f64::from(picture.height)];
    let (first_size, second_size) = (size(&first), size(&second));
    let gap = 8.0;
    let [left, right] = pair_layout(first_size, second_size, gap);
    let inside = |x: f64, y: f64, origin: [f64; 2], full: [f64; 2], size: [f64; 2], corner: [f64; 2]| {
        let at = [x * full[0] - origin[0], y * full[1] - origin[1]];
        (at[0] >= 0.0 && at[1] >= 0.0 && at[0] <= size[0] && at[1] <= size[1]).then(|| [corner[0] + at[0], corner[1] + at[1]])
    };
    let ends = |row: &[f32; 4]| Some([inside(f64::from(row[0]), f64::from(row[1]), first_origin, first_full, first_size, left)?, inside(f64::from(row[2]), f64::from(row[3]), second_origin, second_full, second_size, right)?]);
    let mut layers = vec![image_layer("remodeling-match-first", &first.url, left, first_size), image_layer("remodeling-match-second", &second.url, right, second_size), line_layer(rows.iter().filter_map(ends).flatten().collect())];
    for (side, point) in ends(chosen)?.into_iter().enumerate() {
        layers.push(json!({ "kind": "circle", "id": format!("remodeling-match-chosen-{side}"), "name": format!("remodeling-match-chosen-{side}"), "role": "handle", "x": point[0] - 6.0, "y": point[1] - 6.0, "width": 12.0, "height": 12.0 }));
    }
    let height = first_size[1].max(second_size[1]);
    Some(canvas_view(layers, [left[0], -height / 2.0, right[0] + second_size[0], height / 2.0], format!("zoom|{}|{}|{number}", pair.first.frame_index, pair.second.frame_index)))
}

/// 🖼️ The canvas surface of the view `at` gives for the largest picture edge whose surface fits one publication.
pub fn inspection_surface(id: &str, name: &str, at: impl Fn(u32) -> Option<CanvasView>) -> semio_plugin::UiAssemblyResult<Option<semio_plugin::BuiltNode>> {
    let scene = |view: CanvasView| semio_plugin::Canvas2dScene { framing: Some(semio_plugin::Canvas2dFraming { revision: view.revision, bounds: view.bounds, padding: 8.0 }), camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json: view.layers_json, snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() };
    for edge in MATCH_PICTURE_EDGES {
        let Some(view) = at(edge) else { return Ok(None) };
        if let Some(surface) = semio_plugin::scene_surface_within_credits(id, semio_ui_contract::SurfaceKind::Canvas2d, &scene(view), name, None)? {
            return Ok(Some(surface));
        }
    }
    Ok(None)
}
//#endregion 🔖️Views

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
