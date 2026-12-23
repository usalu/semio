//! 🖼️ Resize of the whole image: every pixel layer and mask is resampled, placements and guides follow, the canvas changes
//! last. One resumable job; dropping it commits nothing.
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent;
use crate::controls::filter;
use crate::transform_selection::window;
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_pixels::editing::validate_extent;
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_resample::{constrained_side, Filter, Rect, ResizeJob};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_diff::{canvas, reshaped, Canvas, Refusal};
use semio_s_artifact_raster_raster_model::{find_layer, flatten_raster_layers, layer_node_id, require_layer_edit, RasterCanvas, RasterGuide, RasterGuideAxis, RasterImagePayload, RasterLayerMask, RasterLayerNode, RasterPixelContent, RasterTransform, RASTER_MAXIMUM_COORDINATE};
use semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas;
use semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform;
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_pixels::ChangeLayerPixels;
use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset;
use std::collections::{BTreeSet, VecDeque};

/// ⏱️ The pixels one step resamples.
pub const RESIZE_STEP_PIXELS: usize = 16_384;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "resize-image")]
pub struct ResizeImage {
    pub width: u32,
    pub height: u32,
    pub filter: String,
    pub constrain: bool,
}

/// 🕹️ The resize is a resumable job, which only the retained route runs.
pub fn handle(_: &ResizeImage, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(fault("raster.internal.invariant"))
}

/// 📏️ A side scaled by `ratio`, never empty.
pub fn scaled_side(side: u32, ratio: f64) -> u32 {
    (f64::from(side) * ratio).round().clamp(1.0, 16_384.0) as u32
}

/// 📐️ The placement that shows resampled pixels where document space scaled by `(x, y)` puts the old ones.
pub fn scaled_placement(placement: &RasterTransform, x: f64, y: f64) -> RasterTransform {
    RasterTransform { x: placement.x * x, y: placement.y * y, a: placement.a, b: placement.b * (y / x), c: placement.c * (x / y), d: placement.d }
}

/// 📏️ The guides of the document scaled by `(x, y)`: a horizontal guide follows `y`, a vertical one `x`.
pub fn scaled_guides(guides: &[RasterGuide], x: f64, y: f64) -> Vec<RasterGuide> {
    guides.iter().map(|guide| RasterGuide { axis: guide.axis, position: (guide.position * if guide.axis == RasterGuideAxis::Vertical { x } else { y }).clamp(-RASTER_MAXIMUM_COORDINATE, RASTER_MAXIMUM_COORDINATE) }).collect()
}

struct Sampling {
    layer_id: String,
    mask: bool,
    canvas: Canvas,
    job: ResizeJob,
    source: Vec<u8>,
    output: Vec<u8>,
    size: (u32, u32),
}

/// ⏳️ The resumable resize of every image of a document.
pub struct ImageResize {
    filter: Filter,
    ratio: (f64, f64),
    expected: RasterCanvas,
    canvas: RasterCanvas,
    queue: VecDeque<(String, bool)>,
    sampling: Option<Box<Sampling>>,
    mutations: Vec<RasterMutation>,
    replaced: BTreeSet<String>,
    kept: BTreeSet<String>,
}

impl ImageResize {
    /// 🎛️ Plans the resize `payload` asks for, emitting every change that needs no resampling; `None` when the size stays.
    pub fn from_command(payload: &ResizeImage, snapshot: &RasterSnapshot) -> Result<Option<Self>, &'static str> {
        let old = snapshot.canvas;
        let width = payload.width;
        let height = if payload.constrain { constrained_side(width, old.width, old.height) } else { payload.height };
        let filter = filter(&payload.filter)?;
        validate_extent(width, height).map_err(|_| "raster.image.too-large")?;
        if (width, height) == (old.width, old.height) {
            return Ok(None);
        }
        let (x, y) = (f64::from(width) / f64::from(old.width), f64::from(height) / f64::from(old.height));
        let canvas = RasterCanvas { x: old.x * x, y: old.y * y, width, height };
        canvas.validate().map_err(|_| "raster.image.too-large")?;
        let mut plan = Self { filter, ratio: (x, y), expected: old, canvas, queue: VecDeque::new(), sampling: None, mutations: Vec::new(), replaced: BTreeSet::new(), kept: BTreeSet::new() };
        for layer in flatten_raster_layers(&snapshot.layers) {
            plan.layer(snapshot, layer)?;
        }
        let guides = scaled_guides(&snapshot.guides, x, y);
        if guides != snapshot.guides {
            plan.mutations.push(RasterMutation::ChangeGuides(ChangeGuides { expected: snapshot.guides.clone(), guides }));
        }
        Ok(Some(plan))
    }

    fn layer(&mut self, snapshot: &RasterSnapshot, layer: &RasterLayerNode) -> Result<(), &'static str> {
        let id = layer_node_id(layer).to_string();
        require_layer_edit(&snapshot.layers, &id, false)?;
        let (x, y) = self.ratio;
        let mask = match layer {
            RasterLayerNode::Pixel { image_key, width, height, transform, mask, .. } => {
                if image_key.is_some() {
                    self.queue.push_back((id.clone(), false));
                } else {
                    let content = RasterPixelContent { image_key: None, width: Some(scaled_side(width.unwrap_or(512), x)), height: Some(scaled_side(height.unwrap_or(512), y)) };
                    self.mutations.push(RasterMutation::ChangeLayerPixels(ChangeLayerPixels { layer_id: id.clone(), expected_image_key: None, content, transform: Some(scaled_placement(transform, x, y)) }));
                }
                mask
            }
            RasterLayerNode::Group { transform, mask, .. } => {
                let scaled = scaled_placement(transform, x, y);
                if scaled != *transform {
                    self.mutations.push(RasterMutation::ChangeLayerTransform(ChangeLayerTransform { layer_id: id.clone(), expected: transform.clone(), transform: scaled }));
                }
                mask
            }
            RasterLayerNode::Adjustment { .. } => return Ok(()),
        };
        match mask {
            Some(mask) if mask.image_key.is_some() => self.queue.push_back((id, true)),
            Some(mask) => self.remask(id, mask, None),
            None => {}
        }
        Ok(())
    }

    fn remask(&mut self, layer_id: String, mask: &RasterLayerMask, image_key: Option<String>) {
        let (x, y) = self.ratio;
        let next = RasterLayerMask {
            width: mask.width.map(|side| scaled_side(side, x)),
            height: mask.height.map(|side| scaled_side(side, y)),
            image_key: image_key.or_else(|| mask.image_key.clone()),
            transform: scaled_placement(&mask.transform, x, y),
            ..mask.clone()
        };
        self.mutations.push(RasterMutation::ChangeLayerMask(ChangeLayerMask { layer_id, expected: Some(mask.clone()), mask: Some(next) }));
    }

    fn prepare(&self, snapshot: &RasterSnapshot, layer_id: String, mask: bool) -> Result<Sampling, &'static str> {
        let canvas = canvas(&layer_id, if mask { "mask" } else { "pixels" }, snapshot).map_err(|refusal| match refusal {
            Refusal::Error(..) | Refusal::Fatal(..) => "raster.paint.target-missing",
        })?;
        let (width, height) = (canvas.source.width, canvas.source.height);
        let size = (scaled_side(width, self.ratio.0), scaled_side(height, self.ratio.1));
        validate_extent(size.0, size.1).map_err(|_| "raster.image.too-large")?;
        let job = ResizeJob::new((width, height), size, self.filter, Rect { x: 0, y: 0, width: size.0, height: size.1 }).map_err(|_| "raster.transform.invalid")?;
        let pixels = &canvas.source.frames.first().ok_or("raster.paint.target-missing")?.rgba8;
        let source = window(pixels, width, height, job.source_rect(), 4);
        let output = vec![0; size.0 as usize * size.1 as usize * 4];
        Ok(Sampling { layer_id, mask, canvas, job, source, output, size })
    }

    fn file(&mut self, snapshot: &RasterSnapshot, sampling: Sampling) -> Result<(), &'static str> {
        let Sampling { layer_id, mask, canvas, output, size, .. } = sampling;
        let previous = canvas.previous.clone();
        let painted = reshaped(canvas, RasterImage { width: size.0, height: size.1, pixels: output }, &layer_id);
        let key = painted.key.clone();
        if !snapshot.assets.contains_key(&key) && !self.kept.contains(&key) {
            let asset = <RasterImagePayload as semio_framework_value_native_owned::owned::NativeReceiveMap<std::sync::Arc<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>>>::from_native(std::sync::Arc::new(painted.asset));
            self.mutations.push(RasterMutation::AddLayerAsset(AddLayerAsset { asset_id: key.clone(), asset }));
        }
        self.kept.insert(key.clone());
        self.replaced.extend(previous.clone());
        if mask {
            let mask = painted.canvas.mask.ok_or("raster.paint.target-missing")?;
            self.remask(layer_id, &mask, Some(key));
        } else {
            let Some(RasterLayerNode::Pixel { width, height, transform, .. }) = find_layer(&snapshot.layers, &layer_id) else { return Err("raster.paint.target-missing") };
            let (x, y) = self.ratio;
            let content = RasterPixelContent { image_key: Some(key), width: width.map(|side| scaled_side(side, x)), height: height.map(|side| scaled_side(side, y)) };
            self.mutations.extend(ChangeLayerContent::cleared(snapshot, &layer_id).map(RasterMutation::ChangeLayerContent));
            self.mutations.push(RasterMutation::ChangeLayerPixels(ChangeLayerPixels { layer_id, expected_image_key: previous, content, transform: Some(scaled_placement(transform, x, y)) }));
        }
        Ok(())
    }

    /// 👣️ Prepares one image or resamples at most [`RESIZE_STEP_PIXELS`]; the last call answers the mutations.
    pub fn step(&mut self, snapshot: &RasterSnapshot) -> Result<Option<Vec<RasterMutation>>, &'static str> {
        if let Some(sampling) = self.sampling.as_mut() {
            let progress = sampling.job.step(&sampling.source, &mut sampling.output, RESIZE_STEP_PIXELS).map_err(|_| "raster.transform.invalid")?;
            if progress.done {
                let sampling = *self.sampling.take().ok_or("raster.transform.invalid")?;
                self.file(snapshot, sampling)?;
            }
            return Ok(None);
        }
        if let Some((layer_id, mask)) = self.queue.pop_front() {
            self.sampling = Some(Box::new(self.prepare(snapshot, layer_id, mask)?));
            return Ok(None);
        }
        let mut mutations = std::mem::take(&mut self.mutations);
        mutations.extend(self.replaced.difference(&self.kept).map(|key| RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id: key.clone() })));
        mutations.push(RasterMutation::ChangeCanvas(ChangeCanvas { expected: self.expected, canvas: self.canvas }));
        Ok(Some(mutations))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
