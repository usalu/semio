//! 🖌️ `paint-stroke` — one brush or eraser stroke on a layer's pixels or on its mask, stated as its intent: the layer,
//! the target, the tool, the brush and the points in the target image's pixels, in drawing order. The pixels are
//! rasterized on every application by the ONE deterministic rasterizer
//! (`semio_framework_pixels::editing::paint_stroke_region`, one chunk of points at a time), so a history edit of the brush or of the points
//! replays onto whatever base it lands on. The painted image becomes a new content-addressed asset in the lossless
//! image-pack carrier, the layer (or its mask) points at it, and the image it replaced leaves the pool once nothing
//! else shows it. The canvas — resolving the target image, filing a repainted one and restoring it — is shared with
//! `🪣️fill-region`. Design §17.2, ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING.

use semio_s_artifact_raster_raster_diff::Painted;
use semio_s_artifact_raster_raster_diff::Refusal;
use semio_s_artifact_raster_raster_diff::RasterAssetsDelta;
use semio_s_artifact_raster_raster_diff::Reshape;
use semio_s_artifact_raster_raster_diff::asset_shared;
use semio_s_artifact_raster_raster_diff::canvas;
use semio_s_artifact_raster_raster_diff::canvas_view;
use semio_s_artifact_raster_raster_diff::inverse_pixel_region;
use semio_s_artifact_raster_raster_diff::painted;
use semio_s_artifact_raster_raster_diff::painted_diff;
use semio_s_artifact_raster_raster_diff::rect_samples;
use semio_s_artifact_raster_raster_diff::released;
use semio_s_artifact_raster_raster_diff::restorable_by_region;
use semio_s_artifact_raster_raster_diff::{RasterDiff, RasterPixelRegion};

#[cfg(test)] use semio_s_artifact_raster_raster_model::find_layer;
use semio_s_artifact_raster_raster_model::{semio_image_from_rgba8, RasterLayerMask, RasterPixelContent};
#[cfg(test)] use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_framework_pixels::editing::{paint_stroke_region, stroke_bounds, PixelAlphaBrush, PixelBrush, PixelEditError, PixelOperation, PixelRect, StrokePen, StrokeRegion};
use semio_framework_pixels::RasterImage;

//#region 🔖️Payload
/// 🧮️ The most points one dispatch carries and one rasterization walks at once: it bounds a pointer event's wire size and
/// one chunk's segment scratch.
pub const RASTER_STROKE_MAXIMUM_POINTS: usize = 2_048;
/// ✂️ The most points one authored leaf holds, so that it fits one sync message even at the eight bytes a point costs at
/// worst: a longer stroke is authored as several leaves ([`stroke_parts`]) of one edit.
pub const RASTER_STROKE_PART_POINTS: usize = 12 * (RASTER_STROKE_MAXIMUM_POINTS - 1) + 1;
/// 📐️ The steps per pixel of the grid every stroke point lies on: a point is at most 1/128 px from where it was drawn.
pub const RASTER_STROKE_POINT_STEPS: f64 = 64.0;
/// 🧱️ The farthest from the image's origin a stroke point lies, in pixels.
pub const RASTER_STROKE_MAXIMUM_COORDINATE: f64 = 262_144.0;
/// 📚️ The most points one leaf holds: about 18 minutes of continuous drawing at 120 samples a second, 2 MiB of points
/// in memory. A longer stroke is refused, never shortened.
pub const RASTER_STROKE_MAXIMUM_LEAF_POINTS: usize = 131_072;
/// 🎯️ The images a stroke paints: the layer's own pixels, or its mask's coverage.
pub const RASTER_PAINT_TARGETS: [&str; 2] = ["pixels", "mask"];
/// 🖌️ The tools a stroke paints with: the brush lays its colour down, the eraser takes alpha (a mask: coverage) away.
pub const RASTER_PAINT_TOOLS: [&str; 2] = ["brush", "eraser"];

/// 📍️ One stroke point in the target image's pixels: pixel edges at whole numbers, pixel centres at `+ 0.5`.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive)]
pub struct RasterStrokePoint {
    pub x: f64,
    pub y: f64,
    pub pressure: u32,
}

impl RasterStrokePoint {
    /// 📐️ The grid point nearest `x`, `y`: the one place a drawn position is rounded, by the author, before any pixel is
    /// computed. A position outside [`RASTER_STROKE_MAXIMUM_COORDINATE`] is clamped to it, one that is no number stays.
    pub fn on_grid(x: f64, y: f64) -> Self {
        let near = |value: f64| (value.clamp(-RASTER_STROKE_MAXIMUM_COORDINATE, RASTER_STROKE_MAXIMUM_COORDINATE) * RASTER_STROKE_POINT_STEPS).round() / RASTER_STROKE_POINT_STEPS;
        Self { pressure: 255, x: near(x), y: near(y) }
    }

    /// 🖊️ The same point drawn with `pressure` of 0..=255.
    pub fn with_pressure(self, pressure: u32) -> Self {
        Self { pressure, ..self }
    }

    /// 🔢️ The point in grid steps, its exact wire form.
    pub fn steps(&self) -> [i64; 2] {
        [(self.x * RASTER_STROKE_POINT_STEPS) as i64, (self.y * RASTER_STROKE_POINT_STEPS) as i64]
    }

    /// 🔢️ The point `x`, `y` grid steps from the origin.
    pub fn from_steps(x: i64, y: i64) -> Self {
        Self { pressure: 255, x: x as f64 / RASTER_STROKE_POINT_STEPS, y: y as f64 / RASTER_STROKE_POINT_STEPS }
    }
}

/// 🧵️ What makes a leaf one of the parts of a longer stroke: its paint is measured against the image the target showed
/// before the first part, kept in the document under `original` for as long as the edit that paints the parts needs it,
/// so the parts together paint exactly what the one unsplit stroke paints. The part that `opens` the stroke keeps that
/// image; the edit ends by removing it (`remove-layer-asset`).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive)]
pub struct RasterStrokeSplit {
    pub original: String,
    pub opens: bool,
}

/// 🔑️ The asset key the stroke of edit `edit` keeps its original image under.
pub fn stroke_original_key(edit: &str) -> String {
    format!("stroke-original-{edit}")
}

/// ✂️ The point ranges a `count`-point stroke is authored in: at most [`RASTER_STROKE_PART_POINTS`] points each,
/// consecutive ranges sharing one point so no segment is lost.
pub fn stroke_parts(count: usize) -> impl ExactSizeIterator<Item = std::ops::Range<usize>> {
    let step = RASTER_STROKE_PART_POINTS - 1;
    let parts = count.saturating_sub(1).div_ceil(step).max(usize::from(count > 0));
    (0..parts).map(move |index| index * step..count.min(index * step + RASTER_STROKE_PART_POINTS))
}

/// 🖌️ The brush a stroke paints with: its diameter in pixels, the fraction of the radius painted at full strength, its
/// opacity, and its straight-alpha sRGB colour (four channels, each 0..1). On a mask the brush paints the colour's grey
/// level as coverage; the eraser ignores the colour.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive)]
pub struct RasterBrush {
    pub size: f64,
    pub hardness: f64,
    pub opacity: f64,
    pub color: Vec<f64>,
    pub pressure_size: bool,
    pub pressure_opacity: bool,
}

pub use semio_s_artifact_raster_raster_model::RasterSelectionSpan;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct PaintStroke {
    pub layer_id: String,
    pub target: String,
    pub tool: String,
    pub brush: RasterBrush,
    pub points: Vec<RasterStrokePoint>,
    pub selection: Option<RasterSelectionSpans>,
    pub split: Option<RasterStrokeSplit>,
}

/// 🏗️ Builder — wraps an unclipped stroke in its dispatch variant.
pub fn paint_stroke<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(layer_id: impl Into<String>, target: &str, tool: &str, brush: RasterBrush, points: Vec<RasterStrokePoint>) -> Op {
    Op::from(PaintStroke { layer_id: layer_id.into(), target: target.to_string(), tool: tool.to_string(), brush, points, selection: None, split: None })
}
/// ✂️ The point ranges a `count`-point stroke is rasterized in: at most [`RASTER_STROKE_MAXIMUM_POINTS`] points each,
/// consecutive ranges sharing one point so no segment is lost.
pub fn stroke_chunks(count: usize) -> impl Iterator<Item = std::ops::Range<usize>> {
    let step = RASTER_STROKE_MAXIMUM_POINTS - 1;
    (0..count.saturating_sub(1).div_ceil(step).max(usize::from(count > 0))).map(move |index| index * step..count.min(index * step + RASTER_STROKE_MAXIMUM_POINTS))
}

/// 🥇️ Of two paintings of one pixel over the same `original`, keeps in `current` the one farther from it and answers
/// whether `candidate` won. Every brush law moves each channel one way only as coverage grows, so the farther painting is
/// the one under the stronger coverage: chunks merged this way equal one unbroken stroke.
pub fn keep_strongest(original: [u8; 4], current: &mut [u8], candidate: &[u8]) -> bool {
    let distance = |pixel: &[u8]| pixel.iter().zip(original).map(|(channel, before)| u32::from(channel.abs_diff(before))).sum::<u32>();
    let stronger = distance(candidate) > distance(current);
    if stronger { current.copy_from_slice(candidate); }
    stronger
}

/// 🔑️ A 64-bit fingerprint of everything that decides what `stroke` paints onto the image stored under `base_key`.
pub fn fingerprint(stroke: &PaintStroke, base_key: Option<&str>) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut put = |bytes: &[u8]| for byte in bytes { hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3); };
    for text in [base_key.unwrap_or(""), &stroke.layer_id, &stroke.target, &stroke.tool] { put(text.as_bytes()); }
    for value in [stroke.brush.size, stroke.brush.hardness, stroke.brush.opacity].iter().chain(stroke.brush.color.iter()) { put(&value.to_bits().to_le_bytes()); }
    put(&[u8::from(stroke.brush.pressure_size), u8::from(stroke.brush.pressure_opacity)]);
    put(&stroke.selection.as_ref().map_or(0, |spans| spans.len()).to_le_bytes());
    put(&stroke.selection.as_ref().map_or(0, |spans| spans.maximum_end()).to_le_bytes());
    if let Some(split) = &stroke.split { put(split.original.as_bytes()); put(&[u8::from(split.opens)]); }
    for point in &stroke.points { put(&point.x.to_bits().to_le_bytes()); put(&point.y.to_bits().to_le_bytes()); put(&point.pressure.to_le_bytes()); }
    hash
}

/// 🔎️ The coverage byte of pixel `index` under a sorted disjoint paged `selection`, found by binary search without flattening it: 255 without a selection, 0 outside every span.
pub fn selection_coverage(selection: Option<&RasterSelectionSpans>, index: usize) -> u8 {
    let Some(spans) = selection else { return 255 };
    let at = index as u64;
    let (mut low, mut high) = (0, spans.len());
    while low < high {
        let mid = (low + high) / 2;
        if spans.get(mid).is_some_and(|span| u64::from(span.start) + u64::from(span.length) <= at) { low = mid + 1 } else { high = mid }
    }
    spans.get(low).filter(|span| u64::from(span.start) <= at).map_or(0, |span| span.coverage as u8)
}

/// 🔎️ The coverage byte of pixel `index` under sorted disjoint `spans`: 255 without a selection, 0 outside every span.
pub fn span_coverage(spans: Option<&[RasterSelectionSpan]>, index: usize) -> u8 {
    let Some(spans) = spans else { return 255 };
    let at = index as u64;
    let rank = spans.partition_point(|span| u64::from(span.start) + u64::from(span.length) <= at);
    spans.get(rank).filter(|span| u64::from(span.start) <= at).map_or(0, |span| span.coverage as u8)
}

fn image_key_of<'a>(layers: &'a [semio_s_artifact_raster_raster_model::RasterLayerNode], id: &str, target: &str) -> Option<&'a str> {
    use semio_s_artifact_raster_raster_model::RasterLayerNode::{Group, Pixel};
    layers.iter().find_map(|node| match node {
        Pixel { id: layer, image_key, mask, .. } if layer == id => if target == "mask" { mask.as_ref().and_then(|mask| mask.image_key.as_deref()) } else { image_key.as_deref() },
        Group { id: layer, mask, .. } if layer == id && target == "mask" => mask.as_ref().and_then(|mask| mask.image_key.as_deref()),
        Group { children, .. } => image_key_of(children, id, target),
        _ => None,
    })
}

/// 🌱️ What a finished preview of an open stroke leaves for the next tick: the image it painted and the key it is stored
/// under. The next tick paints only its new segments onto that image ([`keep_strongest`]), so its cost does not grow with
/// the stroke.
pub struct PreviewSeed { pub image: Option<std::sync::Arc<SemioImageSnapshot>>, pub chain: Option<String> }

impl PreviewSeed {
    /// 🌱️ The seed `preview` of `stroke` leaves.
    pub fn from_preview(preview: &RasterSnapshot, stroke: &PaintStroke) -> Self {
        let key = image_key_of(&preview.layers, &stroke.layer_id, &stroke.target);
        let image = key.and_then(|key| preview.assets.get(key)).and_then(|child| child.local_owner::<SemioImageSnapshot>());
        Self { image, chain: key.map(str::to_string) }
    }

    /// 🌱️ A seed that continues nothing.
    pub fn none() -> Self { Self { image: None, chain: None } }
}

//#endregion 🔖️Payload

//#region 🎨️Raster
/// 🔢️ One unit channel as the byte the rasterizer paints.
pub fn channel_byte(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// 🌗️ The coverage a mask brush of `color` paints: the colour's Rec. 709 grey level as a byte.
pub fn grey_byte(color: &[f64]) -> u8 {
    (255.0 * (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2])).clamp(0.0, 255.0).round() as u8
}

/// 🧯️ The payload-intrinsic laws the schema states (vocabularies, bounds, finite points), checked again before any pixel
/// moves; the first one broken, as the field it names.
pub fn invariant_fields(payload: &PaintStroke) -> Result<(), (&'static str, String)> {
    let unit = |value: f64| value.is_finite() && (0.0..=1.0).contains(&value);
    if !RASTER_PAINT_TARGETS.contains(&payload.target.as_str()) {
        return Err(("target", format!("Paint target \"{}\" is neither pixels nor mask.", payload.target)));
    }
    if !RASTER_PAINT_TOOLS.contains(&payload.tool.as_str()) {
        return Err(("tool", format!("Paint tool \"{}\" is neither brush nor eraser.", payload.tool)));
    }
    if payload.points.is_empty() || payload.points.len() > RASTER_STROKE_MAXIMUM_LEAF_POINTS {
        return Err(("points", format!("A stroke carries 1 to {RASTER_STROKE_MAXIMUM_LEAF_POINTS} points, not {}.", payload.points.len())));
    }
    if !payload.points.iter().all(|point| point.pressure <= 255 && *point == RasterStrokePoint::on_grid(point.x, point.y).with_pressure(point.pressure)) {
        return Err(("points", "raster.paint.points-off-grid".to_string()));
    }
    if payload.split.as_ref().is_some_and(|split| split.original.is_empty()) {
        return Err(("split", "A part of a longer stroke names the asset that keeps the original image.".to_string()));
    }
    let brush = &payload.brush;
    if !(brush.size.is_finite() && (0.1..=4096.0).contains(&brush.size)) || !unit(brush.hardness) || !unit(brush.opacity) || brush.color.len() != 4 || !brush.color.iter().all(|channel| unit(*channel)) {
        return Err(("brush", "The brush needs a size of 0.1 to 4096 pixels, hardness and opacity within 0..1 and four colour channels within 0..1.".to_string()));
    }
    Ok(())
}

/// 🧯️ Complete intrinsic stroke validation for cold application.
pub fn invariant(payload: &PaintStroke) -> Result<(), (&'static str, String)> {
    invariant_fields(payload)
}

/// ✂️ The per-pixel coverage `spans` select on an image of `count` pixels; `None` when a run reaches past the image.
pub fn selection_mask(spans: &RasterSelectionSpans, count: usize) -> Option<Vec<u8>> {
    if spans.maximum_end()>count as u64{return None;}
    let mut mask = vec![0_u8; count];
    for span in spans {
        let start = span.start as usize;
        mask.get_mut(start..start.checked_add(span.length as usize)?)?.fill(span.coverage as u8);
    }
    Some(mask)
}

/// 🖌️ The rasterizer operation `payload` means on its target.
pub fn operation(payload: &PaintStroke) -> PixelOperation {
    let points = payload.points.iter().map(|point| [point.x, point.y]).collect();
    operation_with_points(payload,points,0)
}

/// 🖊️ The pen of the `count` points from `first`.
fn pen(payload: &PaintStroke, first: usize, count: usize) -> Option<StrokePen> {
    StrokePen::new(payload.points.iter().skip(first).take(count).map(|point| point.pressure.min(255) as u8), payload.brush.pressure_size, payload.brush.pressure_opacity)
}

/// 🧵️ Adopts points already copied and validated by the bounded interactive owner.
pub fn operation_with_points(payload:&PaintStroke,points:Vec<[f64;2]>,first:usize)->PixelOperation {
    let brush = &payload.brush;
    let erase = payload.tool == "eraser";
    let pen = pen(payload, first, points.len());
    match payload.target.as_str() {
        "mask" => PixelOperation::AlphaStroke(PixelAlphaBrush { pen, points, size: brush.size, opacity: brush.opacity, hardness: brush.hardness, alpha: if erase { 0 } else { grey_byte(&brush.color) } }),
        _ => PixelOperation::Stroke(PixelBrush {
            pen,
            points,
            size: brush.size,
            opacity: brush.opacity,
            hardness: brush.hardness,
            color: [channel_byte(brush.color[0]), channel_byte(brush.color[1]), channel_byte(brush.color[2]), channel_byte(brush.color[3])],
            erase,
        }),
    }
}


/// 🧱️ What `payload` changes of the `width × height` image `pixel` reads: its [`stroke_chunks`] painted one by one over
/// those same original pixels and merged by [`keep_strongest`]. `pixel` reads what the target shows now and `original` what
/// the paint is measured against: the same image, except for a later part of a split stroke.
fn stroke_region(width: u32, height: u32, pixel: &dyn Fn(usize) -> [u8; 4], original: Option<&dyn Fn(usize) -> [u8; 4]>, payload: &PaintStroke, coverage: &dyn Fn(usize) -> u8) -> Result<Option<StrokeRegion>, PixelEditError> {
    if original.is_none() && payload.points.len() <= RASTER_STROKE_MAXIMUM_POINTS {
        return paint_stroke_region(width, height, pixel, &operation(payload), coverage);
    }
    let path: Vec<[f64; 2]> = payload.points.iter().map(|point| [point.x, point.y]).collect();
    let Some(rect) = stroke_bounds(&path, payload.brush.size, width, height) else { return Ok(None) };
    let columns = rect.width as usize;
    let read = |source: &dyn Fn(usize) -> [u8; 4]| -> Vec<u8> {
        let mut samples = Vec::with_capacity(columns * rect.height as usize * 4);
        for y in rect.y..rect.y + rect.height {
            for x in rect.x..rect.x + rect.width {
                samples.extend_from_slice(&source(y as usize * width as usize + x as usize));
            }
        }
        samples
    };
    let before = read(pixel);
    let measured = original.map(&read);
    let original = original.unwrap_or(pixel);
    let mut after = before.clone();
    for chunk in stroke_chunks(path.len()) {
        let Some(region) = paint_stroke_region(width, height, original, &operation_with_points(payload, path[chunk.clone()].to_vec(), chunk.start), coverage)? else { continue };
        for (row, painted) in region.after.chunks_exact(region.rect.width as usize * 4).enumerate() {
            let at = (region.rect.y - rect.y) as usize + row;
            for (column, candidate) in painted.chunks_exact(4).enumerate() {
                let offset = (at * columns + (region.rect.x - rect.x) as usize + column) * 4;
                let base = measured.as_deref().unwrap_or(&before);
                keep_strongest([base[offset], base[offset + 1], base[offset + 2], base[offset + 3]], &mut after[offset..offset + 4], candidate);
            }
        }
    }
    let Some(changed) = changed_region(rect.width, &before, &after, &payload.layer_id, &payload.target) else { return Ok(None) };
    let Some(before) = rect_samples(&before, rect.width, changed.x, changed.y, changed.width, changed.height) else { return Ok(None) };
    Ok(Some(StrokeRegion { rect: PixelRect { x: rect.x + changed.x, y: rect.y + changed.y, width: changed.width, height: changed.height }, before, after: changed.samples }))
}

/// 🧷️ What a later part of a split stroke measures its paint against: the image kept under its key, or `Some(None)` for
/// the one blank pixel kept for a target that showed no image when the stroke began. `None` for every other stroke.
fn kept(payload: &PaintStroke, base: &RasterSnapshot, width: u32, height: u32) -> Result<Option<Option<std::sync::Arc<SemioImageSnapshot>>>, Refusal> {
    let Some(split) = payload.split.as_ref().filter(|split| !split.opens) else { return Ok(None) };
    let image = asset_shared(base, &split.original)?;
    if image.width == width && image.height == height && !image.frames.is_empty() { return Ok(Some(Some(image))); }
    if image.width == 1 && image.height == 1 { return Ok(Some(None)); }
    Err(Refusal::Error("mutation.target-mismatch", format!("The original image of the stroke is not {width}×{height}.")))
}

/// 🧼️ Pixel `index` of a kept original as the stroke found it: a mask read as its coverage, a missing image blank.
fn kept_pixel(image: Option<&SemioImageSnapshot>, mask: bool, index: usize) -> [u8; 4] {
    let Some(frame) = image.and_then(|image| image.frames.first()) else { return blank_pixel(mask) };
    let at = index * 4;
    let pixel = [frame.rgba8[at], frame.rgba8[at + 1], frame.rgba8[at + 2], frame.rgba8[at + 3]];
    if mask { [255, 255, 255, semio_framework_pixels::compositing::layers::mask_coverage(pixel)] } else { pixel }
}

/// ⬜️ The pixel of a target that shows no image: transparent, or a mask that covers everything.
fn blank_pixel(mask: bool) -> [u8; 4] {
    if mask { [255; 4] } else { [0; 4] }
}

/// 🖌️ Rasterizes `payload` on `base`; `Ok(None)` when no pixel changes (out of reach, or already painted).
fn paint(payload: &PaintStroke, base: &RasterSnapshot) -> Result<Option<Painted>, Refusal> {
    let canvas = canvas(&payload.layer_id, &payload.target, base)?;
    if canvas.alpha_locked && payload.tool == "eraser" {
        return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{}\" has its transparent pixels locked.", payload.layer_id)));
    }
    let Some(frame) = canvas.source.frames.first() else { return Err(Refusal::Fatal("mutation.apply.image-invalid", "The target image has no frame.".to_string())) };
    let mut image = RasterImage { width: canvas.source.width, height: canvas.source.height, pixels: frame.rgba8.clone() };
    let selection = match &payload.selection {
        Some(spans) => Some(selection_mask(spans, image.pixels.len() / 4).ok_or_else(|| Refusal::Error("mutation.target-mismatch", format!("The selection reaches past the {}×{} image.", image.width, image.height)))?),
        None => None,
    };
    let pixel = |index: usize| -> [u8; 4] { let at = index * 4; [frame.rgba8[at], frame.rgba8[at + 1], frame.rgba8[at + 2], frame.rgba8[at + 3]] };
    let coverage = |index: usize| selection.as_deref().map_or(255, |mask| mask[index]);
    let measured = kept(payload, base, image.width, image.height)?;
    let original = measured.as_ref().map(|image| move |index: usize| kept_pixel(image.as_deref(), payload.target == "mask", index));
    let Some(region) = stroke_region(image.width, image.height, &pixel, original.as_ref().map(|read| read as &dyn Fn(usize) -> [u8; 4]), payload, &coverage).map_err(|error| Refusal::Fatal("mutation.apply.rasterize", error.to_string()))? else { return Ok(None) };
    let row_bytes = region.rect.width as usize * 4;
    for (row, painted) in region.after.chunks_exact(row_bytes).enumerate() {
        let at = ((region.rect.y as usize + row) * image.width as usize + region.rect.x as usize) * 4;
        image.pixels[at..at + row_bytes].copy_from_slice(painted);
    }
    Ok(Some(painted(canvas, image.pixels, &payload.layer_id)))
}

/// 🧱️ What a stroke does to an existing image, found over the stroke's bounds alone.
enum Bounded {
    Unchanged,
    Region(RasterPixelRegion, RasterPixelRegion),
}

/// 🔭️ The changed rectangle of `payload` on `base` as the region that paints it and the region that restores it, read
/// through the shared image without copying it or building a dense selection; `Ok(None)` when the target shows no image yet
/// (or a selection that is not sorted and disjoint), which the whole-image route files instead.
fn bounded(payload: &PaintStroke, base: &RasterSnapshot) -> Result<Option<Bounded>, Refusal> {
    let view = canvas_view(&payload.layer_id, &payload.target, base)?;
    let Some(image) = view.image else { return Ok(None) };
    let Some(frame) = image.frames.first() else { return Err(Refusal::Fatal("mutation.apply.image-invalid", "The target image has no frame.".to_string())) };
    let spans: Option<Vec<RasterSelectionSpan>> = match &payload.selection {
        Some(selection) => {
            if selection.maximum_end() > u64::from(image.width) * u64::from(image.height) {
                return Err(Refusal::Error("mutation.target-mismatch", format!("The selection reaches past the {}×{} image.", image.width, image.height)));
            }
            let spans: Vec<RasterSelectionSpan> = selection.iter().copied().collect();
            if !spans.windows(2).all(|pair| u64::from(pair[0].start) + u64::from(pair[0].length) <= u64::from(pair[1].start)) {
                return Ok(None);
            }
            Some(spans)
        }
        None => None,
    };
    let coverage = |index: usize| span_coverage(spans.as_deref(), index);
    let pixels = &frame.rgba8;
    let pixel = |index: usize| -> [u8; 4] {
        let at = index * 4;
        if view.mask { [255, 255, 255, semio_framework_pixels::compositing::layers::mask_coverage([pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]])] } else { [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]] }
    };
    let measured = kept(payload, base, image.width, image.height)?;
    let original = measured.as_ref().map(|image| move |index: usize| kept_pixel(image.as_deref(), view.mask, index));
    let region = stroke_region(image.width, image.height, &pixel, original.as_ref().map(|read| read as &dyn Fn(usize) -> [u8; 4]), payload, &coverage).map_err(|error| Refusal::Fatal("mutation.apply.rasterize", error.to_string()))?;
    let Some(region) = region else { return Ok(Some(Bounded::Unchanged)) };
    let make = |samples: Vec<u8>| RasterPixelRegion { layer_id: payload.layer_id.clone(), target: payload.target.clone(), x: region.rect.x, y: region.rect.y, width: region.rect.width, height: region.rect.height, samples };
    Ok(Some(Bounded::Region(make(region.after.clone()), make(region.before))))
}

//#endregion 🎨️Raster

//#region 🔖️Region

/// 🧱️ The smallest rectangle holding every pixel that differs between `before` and `after` (same extent), with `after`'s
/// samples; `None` when nothing differs.
fn changed_region(image_width: u32, before: &[u8], after: &[u8], layer_id: &str, target: &str) -> Option<RasterPixelRegion> {
    if before.len() != after.len() || image_width == 0 {
        return None;
    }
    let width = image_width as usize;
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for (index, (old, new)) in before.chunks_exact(4).zip(after.chunks_exact(4)).enumerate() {
        if old != new {
            let (x, y) = (index % width, index / width);
            bounds = Some(match bounds {
                Some((left, top, right, bottom)) => (left.min(x), top.min(y), right.max(x), bottom.max(y)),
                None => (x, y, x, y),
            });
        }
    }
    let (left, top, right, bottom) = bounds?;
    let (x, y, region_width, region_height) = (left as u32, top as u32, (right - left + 1) as u32, (bottom - top + 1) as u32);
    Some(RasterPixelRegion { layer_id: layer_id.to_string(), target: target.to_string(), x, y, width: region_width, height: region_height, samples: rect_samples(after, image_width, x, y, region_width, region_height)? })
}

/// 🔺️ The diff a repaint makes: one pixel region (the changed rectangle with its new samples) when the layer shows an image
/// filed under its content, otherwise the image filed whole (`painted_diff`).
pub fn repainted_diff(painted: Painted, base: &RasterSnapshot, layer_id: &str, target: &str) -> protocol::MutationOutcome<RasterDiff> {
    if restorable_by_region(base, layer_id, target) {
        if let (Some(before), Some(after)) = (painted.canvas.source.frames.first(), painted.asset.frames.first()) {
            if let Some(region) = changed_region(painted.canvas.source.width, &before.rgba8, &after.rgba8, layer_id, target) {
                return protocol::MutationOutcome::new(RasterDiff { pixels: vec![region], ..Default::default() });
            }
        }
    }
    painted_diff(painted, base, layer_id, target, None)
}


/// ↩️ The steps that undo a repaint: one `write-pixel-region` with `base`'s samples of the changed pixels when the layer
/// showed an image filed under its content, otherwise the whole-image restoration (`painted_inverse`).
pub fn repainted_inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(painted: Painted, base: &RasterSnapshot, layer_id: &str, target: &str) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if restorable_by_region(base, layer_id, target) {
        if let (Some(before), Some(after)) = (painted.canvas.source.frames.first(), painted.asset.frames.first()) {
            if let Some(region) = changed_region(painted.canvas.source.width, &before.rgba8, &after.rgba8, layer_id, target) {
                if let Some(restore) = inverse_pixel_region(&region, base) {
                    return Ok(crate::write_pixel_region::restoration(restore, &region.samples).map(Op::from).into_iter().collect());
                }
            }
        }
    }
    painted_inverse(painted, base, layer_id, target, None)
}
//#endregion 🔖️Region

//#region 🔖️Diff
/// 🔺️ The stroke's diff on `base`: the painted image filed under its content key, the layer (or its mask) pointed at
/// it, the replaced image released when nothing else shows it. The part that opens a split stroke also keeps the image it
/// found under the split's key.
pub fn diff(payload: &PaintStroke, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    if let Err((field, message)) = invariant(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [field.to_string()]);
    }
    let painted = match painted_change(payload, base) {
        Ok(painted) => painted,
        Err(outcome) => return outcome,
    };
    let Some(split) = payload.split.as_ref().filter(|split| split.opens) else {
        return match painted {
            Some(diff) => protocol::MutationOutcome::new(diff),
            None => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The stroke changes no pixel of layer \"{}\".", payload.layer_id)),
        };
    };
    if base.assets.len() + 2 > semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        return protocol::MutationOutcome::fatal("mutation.apply.capacity", format!("The asset pool already holds {} images.", base.assets.len()), [payload.layer_id.clone()]);
    }
    let found = match canvas_view(&payload.layer_id, &payload.target, base) {
        Ok(view) => view.image.map_or_else(|| semio_image_from_rgba8(1, 1, blank_pixel(view.mask).to_vec()), |image| image.as_ref().clone()),
        Err(refusal) => return refused(refusal, &payload.layer_id),
    };
    let mut diff = painted.unwrap_or_default();
    diff.assets.get_or_insert_with(|| RasterAssetsDelta { entries: Default::default() }).entries.insert(split.original.clone(), Some(found));
    protocol::MutationOutcome::new(diff)
}

/// 🎨️ What the stroke's paint changes on `base`: `Ok(None)` when no pixel, `Err` with the outcome that refuses it.
fn painted_change(payload: &PaintStroke, base: &RasterSnapshot) -> Result<Option<RasterDiff>, protocol::MutationOutcome<RasterDiff>> {
    let refuse = |refusal| refused(refusal, &payload.layer_id);
    match bounded(payload, base).map_err(refuse)? {
        Some(Bounded::Region(after, _)) if restorable_by_region(base, &payload.layer_id, &payload.target) => return Ok(Some(RasterDiff { pixels: vec![after], ..Default::default() })),
        Some(Bounded::Unchanged) => return Ok(None),
        Some(Bounded::Region(..)) | None => {}
    }
    let Some(painted) = paint(payload, base).map_err(refuse)? else { return Ok(None) };
    let outcome = repainted_diff(painted, base, &payload.layer_id, &payload.target);
    if !outcome.messages().is_empty() {
        return Err(outcome);
    }
    Ok(Some(outcome.into_parts().0))
}

/// ⚠️ The outcome a refused repaint of `layer_id` raises.
pub fn refused(refusal: Refusal, layer_id: &str) -> protocol::MutationOutcome<RasterDiff> {
    match refusal {
        Refusal::Error(code, message) => protocol::MutationOutcome::error(code, message, [layer_id.to_string()]),
        Refusal::Fatal(code, message) => protocol::MutationOutcome::fatal(code, message, [layer_id.to_string()]),
    }
}

//#endregion 🔖️Diff

//#region 🔖️Inverse
/// ↩️ The steps that undo the stroke on `base`: the image it released back into the pool (in the lossless carrier, so
/// the restored child is the exact one), the layer (or its mask) pointed back at it, and the painted image released
/// when the stroke brought it in, and for the part that opens a split stroke the kept original removed. Nothing when the
/// stroke changed nothing and kept nothing.
pub fn inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &PaintStroke, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    let mut steps = paint_inverse(payload, base)?;
    if let Some(split) = payload.split.as_ref().filter(|split| split.opens && invariant(payload).is_ok() && canvas_view(&payload.layer_id, &payload.target, base).is_ok()) {
        steps.insert(0, Op::from(crate::remove_layer_asset::mutation::RemoveLayerAsset { asset_id: split.original.clone() }));
    }
    Ok(steps)
}

/// ↩️ The steps that give back the pixels the stroke painted over.
fn paint_inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &PaintStroke, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
    if invariant(payload).is_err() {
        return Ok(Vec::new());
    }
    match bounded(payload, base) {
        Ok(Some(Bounded::Region(after, restore))) if restorable_by_region(base, &payload.layer_id, &payload.target) => return Ok(crate::write_pixel_region::restoration(restore, &after.samples).map(Op::from).into_iter().collect()),
        Ok(Some(Bounded::Unchanged)) | Err(_) => return Ok(Vec::new()),
        Ok(Some(Bounded::Region(..)) | None) => {}
    }
    let Ok(Some(painted)) = paint(payload, base) else { return Ok(Vec::new() )};
    repainted_inverse(painted, base, &payload.layer_id, &payload.target)?

    })
}

/// ↩️ The steps that undo a repaint of `layer_id`'s `target` on `base`: the image it released back into the pool (in the
/// lossless carrier, so the restored child is the exact one), the layer (or its mask) pointed back at it — with its prior
/// placement when the repaint was `reshape`d — and the painted image released when the repaint brought it in.
pub fn painted_inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(painted: Painted, base: &RasterSnapshot, layer_id: &str, target: &str, reshape: Option<&Reshape>) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    use crate::add_layer_asset::mutation::AddLayerAsset;
    use crate::change_layer_mask::ChangeLayerMask;
    use crate::change_layer_pixels::ChangeLayerPixels;
    use crate::remove_layer_asset::mutation::RemoveLayerAsset;
    let mut steps = Vec::new();
    let previous=painted.canvas.previous.as_deref().filter(|previous| *previous != painted.key && released(base, previous, layer_id, target));
    let detach=previous.is_some()&&!base.assets.contains_key(&painted.key)&&base.assets.len()==semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY;
    if detach{
        match &painted.canvas.mask{
            Some(mask)=>steps.push(Op::from(ChangeLayerMask{layer_id:layer_id.into(),expected:Some(RasterLayerMask{image_key:Some(painted.key.clone()),..mask.clone()}),mask:None})),
            None=>steps.push(Op::from(ChangeLayerPixels{layer_id:layer_id.into(),expected_image_key:Some(painted.key.clone()),content:RasterPixelContent{image_key:None,width:reshape.map_or(painted.canvas.extent.0,|shape|Some(shape.width)),height:reshape.map_or(painted.canvas.extent.1,|shape|Some(shape.height))},transform:None})),
        }
        steps.push(Op::from(RemoveLayerAsset{asset_id:painted.key.clone()}));
    }
    if let Some(previous) = previous {
        let owner=base.assets.get(previous).and_then(|child|child.local_owner::<semio_s_artifact_raster_raster_model::SemioImageSnapshot>()).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"raster.asset-owner-unavailable"))?;
        let asset=<semio_s_artifact_raster_raster_model::RasterImagePayload as semio_framework_value_native_owned::owned::NativeReceiveMap<std::sync::Arc<semio_s_artifact_raster_raster_model::SemioImageSnapshot>>>::from_native(owner);
        steps.push(Op::from(AddLayerAsset { asset_id: previous.to_string(), asset }));
    }
    match &painted.canvas.mask {
        Some(mask) => steps.push(Op::from(ChangeLayerMask { layer_id: layer_id.to_string(), expected: if detach{None}else{Some(RasterLayerMask { image_key: Some(painted.key.clone()), ..mask.clone() })}, mask: Some(mask.clone()) })),
        None => steps.push(Op::from(ChangeLayerPixels {
            layer_id: layer_id.to_string(),
            expected_image_key: if detach{None}else{Some(painted.key.clone())},
            content: RasterPixelContent { image_key: painted.canvas.previous.clone(), width: painted.canvas.extent.0, height: painted.canvas.extent.1 },
            transform: reshape.map(|_| painted.canvas.placement.clone()),
        })),
    }
    if !detach&&!base.assets.contains_key(&painted.key) {
        steps.push(Op::from(RemoveLayerAsset { asset_id: painted.key }));
    }
    Ok(steps)
}
//#endregion 🔖️Inverse

//#region 🔖️Kind
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for PaintStroke where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {

    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "paint", entity: "stroke", kind: "paint-stroke", record: "PaintedStroke" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let count = self.points.len();
        let (en_points, de_points) = if count == 1 { ("1 point".to_string(), "1 Punkt".to_string()) } else { (format!("{count} points"), format!("{count} Punkten")) };
        let (en, de) = match (self.target.as_str(), self.tool.as_str()) {
            ("mask", "eraser") => ("Mask eraser stroke", "Masken-Radierstrich"),
            ("mask", _) => ("Mask stroke", "Maskenstrich"),
            (_, "eraser") => ("Eraser stroke", "Radierstrich"),
            _ => ("Brush stroke", "Pinselstrich"),
        };
        if self.split.is_some() {
            return semio_ui_locale::LocalizedLabel::native(&format!("Long {} on layer {}", en.to_lowercase(), self.layer_id), &format!("Langer {de} auf Ebene {}", self.layer_id));
        }
        semio_ui_locale::LocalizedLabel::native(&format!("{en} of {en_points} on layer {}", self.layer_id), &format!("{de} mit {de_points} auf Ebene {}", self.layer_id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for PaintStroke where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Kind

//#region 🧪️Tests
//#endregion 🧪️Tests
