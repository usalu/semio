//! 🔲 `write-pixel-region` — writes one rectangle of RGBA8 samples into the image a layer (or its mask) shows. It is the
//! sparse restoration `paint-stroke`, `fill-region` and `fill-selection` invert to (the samples the repaint overwrote, read
//! from the base image), and a gesture of its own for a host that already holds the pixels to write.

use semio_s_artifact_raster_raster_diff::{RasterDiff, RasterPixelRegion};
use semio_s_artifact_raster_raster_diff::{canvas, rect_samples, restorable_by_region};
use crate::paint_stroke::{painted_inverse, refused, RASTER_PAINT_TARGETS};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

//#region 🔖️Payload
/// 🔲 RGBA8 `samples` written into the `width × height` rectangle at `(x, y)` of `layer_id`'s `target` image (`pixels` or
/// `mask`). `runs` names the written pixels as little-endian `u32` `(start, length)` pairs over the rectangle's row-major
/// pixels, ascending and disjoint; empty means every pixel. `samples` holds the written pixels alone, in that order.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct WritePixelRegion {
    pub layer_id: String,
    pub target: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub samples: Vec<u8>,
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub runs: Vec<u8>,
}

impl WritePixelRegion {
    /// 🧱️ The dense rectangle this write leaves over `current`, the samples the rectangle holds now; `None` when `runs` or
    /// `samples` do not describe pixels of it.
    fn written(&self, current: &[u8]) -> Option<Vec<u8>> {
        let area = (current.len() / 4) as u64;
        if self.samples.len() as u64 != covered_pixels(&self.runs, area)? * 4 {
            return None;
        }
        if self.runs.is_empty() {
            return Some(self.samples.clone());
        }
        let mut written = current.to_vec();
        let mut taken = 0;
        for (start, length) in pixel_runs(&self.runs) {
            let (at, bytes) = (start as usize * 4, length as usize * 4);
            written[at..at + bytes].copy_from_slice(&self.samples[taken..taken + bytes]);
            taken += bytes;
        }
        Some(written)
    }

    fn region(&self, samples: Vec<u8>) -> RasterPixelRegion {
        RasterPixelRegion { layer_id: self.layer_id.clone(), target: self.target.clone(), x: self.x, y: self.y, width: self.width, height: self.height, samples }
    }
}
//#endregion 🔖️Payload

//#region 🔖️Runs
/// 🧵️ The `(start, length)` pairs of `runs`.
pub fn pixel_runs(runs: &[u8]) -> impl Iterator<Item = (u32, u32)> + '_ {
    runs.chunks_exact(8).map(|run| (u32::from_le_bytes([run[0], run[1], run[2], run[3]]), u32::from_le_bytes([run[4], run[5], run[6], run[7]])))
}

/// 🧮️ The pixels `runs` names in a rectangle of `area` pixels (all of them when empty); `None` unless every pair is whole,
/// non-empty, ascending, disjoint and inside the rectangle.
pub fn covered_pixels(runs: &[u8], area: u64) -> Option<u64> {
    if runs.is_empty() {
        return Some(area);
    }
    if runs.len() % 8 != 0 {
        return None;
    }
    let (mut end, mut covered) = (0u64, 0u64);
    for (start, length) in pixel_runs(runs) {
        let (start, length) = (u64::from(start), u64::from(length));
        if length == 0 || start < end || start + length > area {
            return None;
        }
        end = start + length;
        covered += length;
    }
    Some(covered)
}

/// ➕️ Adds `pixel`, past every pixel already in `runs`, extending the last run when it is adjacent.
pub fn push_pixel(runs: &mut Vec<u8>, pixel: u32) {
    if let Some((start, length)) = runs.len().checked_sub(8).and_then(|at| pixel_runs(&runs[at..]).next()) {
        if start + length == pixel {
            let at = runs.len() - 4;
            runs[at..].copy_from_slice(&(length + 1).to_le_bytes());
            return;
        }
    }
    runs.extend_from_slice(&pixel.to_le_bytes());
    runs.extend_from_slice(&1u32.to_le_bytes());
}

/// ↩️ The write that puts `before` back over `after` (the same rectangle's samples), naming only the pixels that differ;
/// `None` when none does.
pub fn restoration(before: RasterPixelRegion, after: &[u8]) -> Option<WritePixelRegion> {
    let mut runs = Vec::new();
    let mut samples = Vec::new();
    for (pixel, (old, new)) in before.samples.chunks_exact(4).zip(after.chunks_exact(4)).enumerate() {
        if old != new {
            push_pixel(&mut runs, pixel as u32);
            samples.extend_from_slice(old);
        }
    }
    if samples.is_empty() {
        return None;
    }
    if samples.len() == before.samples.len() {
        runs = Vec::new();
    }
    Some(WritePixelRegion { layer_id: before.layer_id, target: before.target, x: before.x, y: before.y, width: before.width, height: before.height, samples, runs })
}
//#endregion 🔖️Runs

//#region 🔖️Diff
/// 🔺️ A sparse region on an image filed under its content, otherwise a filed image and binding. Error `target-missing`/`target-mismatch` when the layer or its image is
/// not there; Fatal `invariant` when the payload's vocabulary or rectangle is broken; Warning `no-op` when the rectangle
/// already holds the samples.
pub fn diff(payload: &WritePixelRegion, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    if !RASTER_PAINT_TARGETS.contains(&payload.target.as_str()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Write target \"{}\" is neither pixels nor mask.", payload.target), ["target".to_string()]);
    }
    let target = match canvas(&payload.layer_id, &payload.target, base) {
        Ok(target) => target,
        Err(refusal) => return refused(refusal, &payload.layer_id),
    };
    let Some(frame) = target.source.frames.first() else {
        return protocol::MutationOutcome::fatal("mutation.apply.image-invalid", "The target image has no frame.", [payload.layer_id.clone()]);
    };
    let (width, height) = (target.source.width, target.source.height);
    let fits = payload.width > 0
        && payload.height > 0
        && payload.x.checked_add(payload.width).is_some_and(|end| end <= width)
        && payload.y.checked_add(payload.height).is_some_and(|end| end <= height);
    let current = if fits { rect_samples(&frame.rgba8, width, payload.x, payload.y, payload.width, payload.height) } else { None };
    let Some((current, written)) = current.and_then(|current| payload.written(&current).map(|written| (current, written))) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("The {}×{} region at ({}, {}) must lie inside the {width}×{height} image, name ascending runs inside itself and carry 4 samples per named pixel.", payload.width, payload.height, payload.x, payload.y), ["region".to_string()]);
    };
    if current == written {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The region of layer \"{}\" already holds those samples.", payload.layer_id));
    }
    if !restorable_by_region(base, &payload.layer_id, &payload.target) {
        let Ok(painted) = semio_s_artifact_raster_raster_diff::painted_region(base, &payload.region(written)) else {
            return protocol::MutationOutcome::fatal("mutation.apply.invalid-region", "The validated pixel region could not be painted.", [payload.layer_id.clone()]);
        };
        return semio_s_artifact_raster_raster_diff::painted_diff(painted, base, &payload.layer_id, &payload.target, None);
    }
    protocol::MutationOutcome::new(RasterDiff { pixels: vec![payload.region(written)], ..Default::default() })
}
//#endregion 🔖️Diff

//#region 🔖️Inverse
/// ↩️ Restores the prior samples of the pixels this write changes, or restores an unbound target and its asset pool; no
/// inverse for unchanged samples.
pub fn inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &WritePixelRegion, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if !RASTER_PAINT_TARGETS.contains(&payload.target.as_str()) {
        return Ok(Vec::new());
    }
    let Ok(target) = canvas(&payload.layer_id, &payload.target, base) else { return Ok(Vec::new()) };
    let Some(current) = target.source.frames.first().and_then(|frame| rect_samples(&frame.rgba8, target.source.width, payload.x, payload.y, payload.width, payload.height)) else { return Ok(Vec::new()) };
    let Some(written) = payload.written(&current) else { return Ok(Vec::new()) };
    if restorable_by_region(base, &payload.layer_id, &payload.target) {
        return Ok(restoration(payload.region(current), &written).map(Op::from).into_iter().collect());
    }
    let Ok(painted) = semio_s_artifact_raster_raster_diff::painted_region(base, &payload.region(written)) else { return Ok(Vec::new()) };
    if painted.canvas.source.frames.first().map(|frame| &frame.rgba8) == painted.asset.frames.first().map(|frame| &frame.rgba8) {
        return Ok(Vec::new());
    }
    painted_inverse(painted, base, &payload.layer_id, &payload.target, None)
}
//#endregion 🔖️Inverse

//#region 🔖️Kind
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for WritePixelRegion where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {

    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "pixel-region", kind: "write-pixel-region", record: "WrittenPixelRegion" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Write {}×{} pixels at ({}, {}) on layer {}", self.width, self.height, self.x, self.y, self.layer_id), &format!("{}×{} Pixel bei ({}, {}) auf Ebene {} schreiben", self.width, self.height, self.x, self.y, self.layer_id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for WritePixelRegion where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse(self, base)
    }
}
//#endregion 🔖️Kind

//#region 🧪️Tests
//#endregion 🧪️Tests
