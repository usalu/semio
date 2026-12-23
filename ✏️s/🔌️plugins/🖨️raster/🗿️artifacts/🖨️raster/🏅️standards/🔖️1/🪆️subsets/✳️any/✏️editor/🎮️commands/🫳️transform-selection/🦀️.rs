//! 🫳️ Free transform of the pixel selection: the selected pixels are lifted, transformed and dropped over their own layer,
//! which grows to hold them. A mask keeps its extent and clips. The selection moves with them.
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent;
use crate::controls::{filter, identity, RasterTransformControls};
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_pixels::editing::validate_extent;
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_resample::{bounds, drop_floating, Filter, Matrix, Rect, SampleKind, TransformJob};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_diff::{canvas, released, reshaped, Canvas, Refusal};
use semio_s_artifact_raster_raster_editor_session::config::SetPixelSelectionEdit;
use semio_s_artifact_raster_raster_editor_session::selection::RasterPixelSelection;
use semio_s_artifact_raster_raster_model::{find_layer, layer_visible, require_layer_edit, RasterImagePayload, RasterLayerMask, RasterPixelContent, RasterSelectionSpan, RasterSelectionSpans, RasterTransform};
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_pixels::ChangeLayerPixels;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::selection_mask;
use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset;

/// ⏱️ The pixels one step transforms.
pub const STEP_PIXELS: usize = 16_384;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "transform-selection")]
pub struct TransformSelection {
    pub layer_id: String,
    pub target: String,
    #[dsl(block)]
    pub controls: RasterTransformControls,
    pub filter: String,
}

/// 🕹️ The transform is a resumable job, which only the retained route runs.
pub fn handle(_: &TransformSelection, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(fault("raster.internal.invariant"))
}

/// 🔲️ The rectangle that holds both.
fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let right = (i64::from(a.x) + i64::from(a.width)).max(i64::from(b.x) + i64::from(b.width));
    let bottom = (i64::from(a.y) + i64::from(a.height)).max(i64::from(b.y) + i64::from(b.height));
    Rect { x, y, width: (right - i64::from(x)) as u32, height: (bottom - i64::from(y)) as u32 }
}

/// ✂️ The part of `a` inside the `width × height` image; `None` when they share no pixel.
fn clip(a: Rect, width: u32, height: u32) -> Option<Rect> {
    let (x, y) = (a.x.max(0), a.y.max(0));
    let right = (i64::from(a.x) + i64::from(a.width)).min(i64::from(width));
    let bottom = (i64::from(a.y) + i64::from(a.height)).min(i64::from(height));
    (right > i64::from(x) && bottom > i64::from(y)).then(|| Rect { x, y, width: (right - i64::from(x)) as u32, height: (bottom - i64::from(y)) as u32 })
}

/// 🧱️ The `rect` of an `channels`-byte image; pixels outside the image are zero.
pub(crate) fn window(image: &[u8], width: u32, height: u32, rect: Rect, channels: usize) -> Vec<u8> {
    let mut out = vec![0; rect.width as usize * rect.height as usize * channels];
    if let Some(inside) = clip(rect, width, height) {
        for row in 0..inside.height as usize {
            let from = ((inside.y as usize + row) * width as usize + inside.x as usize) * channels;
            let to = (((inside.y - rect.y) as usize + row) * rect.width as usize + (inside.x - rect.x) as usize) * channels;
            let bytes = inside.width as usize * channels;
            out[to..to + bytes].copy_from_slice(&image[from..from + bytes]);
        }
    }
    out
}

/// 📥️ Writes the RGBA `patch` that covers `rect` of the `into` rectangle's image; `rect` lies inside `into`.
fn blit(image: &mut [u8], into: Rect, patch: &[u8], rect: Rect) {
    for row in 0..rect.height as usize {
        let to = (((rect.y - into.y) as usize + row) * into.width as usize + (rect.x - into.x) as usize) * 4;
        let bytes = rect.width as usize * 4;
        image[to..to + bytes].copy_from_slice(&patch[row * bytes..(row + 1) * bytes]);
    }
}

/// ⏳️ The resumable lift, transform and drop of the covered pixels of one image; pure pixel work.
pub struct LiftedTransform {
    pixels: Vec<u8>,
    size: (u32, u32),
    coverage: Vec<u8>,
    window: Rect,
    whole: Rect,
    job: TransformJob,
    source: Vec<u8>,
    mask: Vec<u8>,
    floating: Vec<u8>,
    coverage_job: TransformJob,
    moved: Vec<u8>,
    sampled: bool,
}

impl LiftedTransform {
    /// 🎛️ Moves the pixels of the `width × height` RGBA8 `pixels` that `coverage` (one byte per pixel) holds by `matrix`;
    /// `clipped` keeps the image's extent, otherwise it grows to hold them.
    pub fn new(pixels: Vec<u8>, width: u32, height: u32, coverage: Vec<u8>, matrix: Matrix, filter: Filter, clipped: bool) -> Result<Self, &'static str> {
        let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
        for (index, value) in coverage.iter().enumerate() {
            if *value == 0 {
                continue;
            }
            let (x, y) = ((index % width as usize) as u32, (index / width as usize) as u32);
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1));
        }
        if right == 0 {
            return Err("raster.selection.empty");
        }
        let [a, b, c, d, e, f] = matrix;
        let (x, y) = (f64::from(left), f64::from(top));
        let shifted = [a, b, c, d, a * x + c * y + e, b * x + d * y + f];
        let destination = bounds(shifted, right - left, bottom - top).map_err(|_| "raster.transform.invalid")?;
        let both = union(Rect { x: left as i32, y: top as i32, width: right - left, height: bottom - top }, destination);
        let image = Rect { x: 0, y: 0, width, height };
        let (window_rect, whole) = if clipped { (clip(both, width, height).ok_or("raster.transform.invalid")?, image) } else { (both, union(image, both)) };
        validate_extent(whole.width, whole.height).map_err(|_| "raster.image.too-large")?;
        let job = TransformJob::new((width, height), matrix, filter, SampleKind::Pixels, window_rect).map_err(|_| "raster.transform.invalid")?;
        let coverage_job = TransformJob::new((width, height), matrix, filter, SampleKind::Mask, window_rect).map_err(|_| "raster.transform.invalid")?;
        let (source, mask) = match job.source_rect() {
            Some(read) => (window(&pixels, width, height, read, 4), window(&coverage, width, height, read, 1)),
            None => (Vec::new(), Vec::new()),
        };
        let floating = vec![0; window_rect.width as usize * window_rect.height as usize * 4];
        let moved = vec![0; window_rect.width as usize * window_rect.height as usize];
        Ok(Self { pixels, size: (width, height), coverage, window: window_rect, whole, job, source, mask, floating, coverage_job, moved, sampled: false })
    }

    /// 👣️ Transforms at most `units` pixels, first the colours, then the coverage; `true` once both are done.
    pub fn step(&mut self, units: usize) -> Result<bool, &'static str> {
        if !self.sampled {
            self.sampled = self.job.step(&self.source, &self.mask, &mut self.floating, units).map_err(|_| "raster.transform.invalid")?.done;
            return Ok(false);
        }
        Ok(self.coverage_job.step(&self.mask, &[], &mut self.moved, units).map_err(|_| "raster.transform.invalid")?.done)
    }

    /// 🫳️ Drops the transformed pixels over the holed image and answers it, the rectangle it now covers, stated in the old
    /// image's coordinates, and the transformed coverage of that rectangle.
    pub fn finish(mut self) -> Result<(Vec<u8>, Rect, Vec<u8>), &'static str> {
        let (width, height) = self.size;
        drop_floating(&window(&self.pixels, width, height, self.window, 4), &window(&self.coverage, width, height, self.window, 1), &mut self.floating).map_err(|_| "raster.transform.invalid")?;
        let mut result = window(&self.pixels, width, height, self.whole, 4);
        blit(&mut result, self.whole, &self.floating, self.window);
        let mut coverage = vec![0; self.whole.width as usize * self.whole.height as usize];
        for row in 0..self.window.height as usize {
            let to = ((self.window.y - self.whole.y) as usize + row) * self.whole.width as usize + (self.window.x - self.whole.x) as usize;
            let from = row * self.window.width as usize;
            coverage[to..to + self.window.width as usize].copy_from_slice(&self.moved[from..from + self.window.width as usize]);
        }
        Ok((result, self.whole, coverage))
    }
}

/// 🧵️ The row-major runs of equal coverage.
pub fn coverage_spans(coverage: &[u8]) -> Vec<RasterSelectionSpan> {
    let mut spans: Vec<RasterSelectionSpan> = Vec::new();
    for (at, value) in coverage.iter().copied().enumerate().filter(|(_, value)| *value != 0) {
        match spans.last_mut().filter(|span| (span.start + span.length) as usize == at && span.coverage == u32::from(value)) {
            Some(span) => span.length += 1,
            None => spans.push(RasterSelectionSpan { start: at as u32, length: 1, coverage: u32::from(value) }),
        }
    }
    spans
}

/// 📦️ The document edit of a finished transform and the selection that follows it; `None` when nothing is left selected.
pub struct SelectionEdit {
    pub mutations: Vec<RasterMutation>,
    pub selection: Option<RasterPixelSelection>,
}

impl SelectionEdit {
    /// 🎚️ Splits the edit into its document mutations and the config edit that takes over the moved selection; packed
    /// selection pages are handed on, never copied and dropped.
    pub fn into_parts(self) -> (Vec<RasterMutation>, RasterConfigMutation) {
        (self.mutations, RasterConfigMutation::SetPixelSelection(SetPixelSelectionEdit { selection: self.selection }))
    }
}

/// ⏳️ The resumable transform of one layer's pixel selection; dropping it commits nothing.
pub struct SelectionTransform {
    layer_id: String,
    target: String,
    matrix: Matrix,
    filter: Filter,
    sampling: Option<Box<(Canvas, LiftedTransform)>>,
}

impl SelectionTransform {
    /// 🎛️ A transform of the selection of `layer_id`'s `target` by `matrix` in image pixel coordinates.
    pub fn new(layer_id: String, target: String, matrix: Matrix, filter: Filter) -> Self {
        Self { layer_id, target, matrix, filter, sampling: None }
    }

    /// 🎛️ The transform `payload` asks for; `None` when it moves nothing.
    pub fn from_command(payload: &TransformSelection) -> Result<Option<Self>, &'static str> {
        let matrix = payload.controls.matrix()?;
        let filter = filter(&payload.filter)?;
        Ok((!identity(matrix)).then(|| Self::new(payload.layer_id.clone(), payload.target.clone(), matrix, filter)))
    }

    fn prepare(&self, snapshot: &RasterSnapshot, config: &RasterConfig) -> Result<(Canvas, LiftedTransform), &'static str> {
        let selection = config.pixel_selection.as_ref().filter(|selection| selection.layer_id == self.layer_id && selection.target == self.target).ok_or("raster.selection.empty")?;
        selection.validate_fields().map_err(|_| "raster.selection.empty")?;
        require_layer_edit(&snapshot.layers, &self.layer_id, false)?;
        if !find_layer(&snapshot.layers, &self.layer_id).is_some_and(layer_visible) {
            return Err("raster.paint.layer-hidden");
        }
        let canvas = canvas(&self.layer_id, &self.target, snapshot).map_err(|refusal| match refusal {
            Refusal::Error(..) | Refusal::Fatal(..) => "raster.paint.target-missing",
        })?;
        let (width, height) = (canvas.source.width, canvas.source.height);
        if (selection.width, selection.height) != (width, height) {
            return Err("raster.selection.empty");
        }
        let coverage = selection_mask(&selection.spans, width as usize * height as usize).ok_or("raster.selection.empty")?;
        let pixels = canvas.source.frames.first().ok_or("raster.paint.target-missing")?.rgba8.clone();
        let lift = LiftedTransform::new(pixels, width, height, coverage, self.matrix, self.filter, canvas.mask.is_some())?;
        Ok((canvas, lift))
    }

    /// 👣️ Prepares once, then transforms at most [`STEP_PIXELS`] per call; the last call answers the edit.
    pub fn step(&mut self, snapshot: &RasterSnapshot, config: &RasterConfig) -> Result<Option<SelectionEdit>, &'static str> {
        let Some(sampling) = self.sampling.as_mut() else {
            self.sampling = Some(Box::new(self.prepare(snapshot, config)?));
            return Ok(None);
        };
        if !sampling.1.step(STEP_PIXELS)? {
            return Ok(None);
        }
        let (canvas, lift) = *self.sampling.take().ok_or("raster.transform.invalid")?;
        let (width, height) = lift.size;
        let (mut pixels, whole, coverage) = lift.finish()?;
        let spans = coverage_spans(&coverage);
        let selection = match spans.is_empty() {
            true => None,
            false => Some(RasterPixelSelection { layer_id: self.layer_id.clone(), target: self.target.clone(), width: whole.width, height: whole.height, spans: RasterSelectionSpans::from_rows(spans.into_iter()).map_err(|_| "raster.selection.empty")? }),
        };
        if canvas.mask.is_some() {
            pixels.chunks_exact_mut(4).for_each(|pixel| pixel[..3].fill(255));
        }
        let same_extent = whole == Rect { x: 0, y: 0, width, height };
        if same_extent && canvas.source.frames.first().is_some_and(|frame| frame.rgba8 == pixels) {
            return Ok(Some(SelectionEdit { mutations: Vec::new(), selection }));
        }
        let grown = (!same_extent).then(|| (whole.width, whole.height, grown_placement(&canvas.placement, canvas.extent, (width, height), whole)));
        let image = RasterImage { width: whole.width, height: whole.height, pixels };
        Ok(Some(SelectionEdit { mutations: repaint(snapshot, canvas, image, &self.layer_id, &self.target, grown), selection }))
    }
}

/// 📐️ The placement that keeps the old pixels where they were after the image grew to `whole`; the old display scale
/// folds into the linear part.
pub fn grown_placement(placement: &RasterTransform, display: (Option<u32>, Option<u32>), source: (u32, u32), whole: Rect) -> RasterTransform {
    let sx = f64::from(display.0.unwrap_or(source.0)) / f64::from(source.0.max(1));
    let sy = f64::from(display.1.unwrap_or(source.1)) / f64::from(source.1.max(1));
    let (a, b, c, d) = (placement.a * sx, placement.b * sx, placement.c * sy, placement.d * sy);
    let dx = f64::from(whole.x) + f64::from(whole.width) / 2.0 - f64::from(source.0) / 2.0;
    let dy = f64::from(whole.y) + f64::from(whole.height) / 2.0 - f64::from(source.1) / 2.0;
    RasterTransform { a, b, c, d, x: placement.x + a * dx + c * dy, y: placement.y + b * dx + d * dy }
}

/// 🧾️ The mutations that show `image` on `layer_id`'s `target` instead of what `canvas` read: the asset filed, the layer
/// (or mask) repointed, the replaced asset released when nothing else shows it.
pub fn repaint(snapshot: &RasterSnapshot, canvas: Canvas, image: RasterImage, layer_id: &str, target: &str, grown: Option<(u32, u32, RasterTransform)>) -> Vec<RasterMutation> {
    let previous = canvas.previous.clone();
    let painted = reshaped(canvas, image, layer_id);
    let key = painted.key.clone();
    if previous.as_ref() == Some(&key) && grown.is_none() {
        return Vec::new();
    }
    let mut mutations = Vec::new();
    if !snapshot.assets.contains_key(&key) {
        let asset = <RasterImagePayload as semio_framework_value_native_owned::owned::NativeReceiveMap<std::sync::Arc<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>>>::from_native(std::sync::Arc::new(painted.asset));
        mutations.push(RasterMutation::AddLayerAsset(AddLayerAsset { asset_id: key.clone(), asset }));
    }
    match painted.canvas.mask {
        Some(mask) => mutations.push(RasterMutation::ChangeLayerMask(ChangeLayerMask { layer_id: layer_id.to_string(), expected: Some(mask.clone()), mask: Some(RasterLayerMask { image_key: Some(key.clone()), ..mask }) })),
        None => {
            mutations.extend(ChangeLayerContent::cleared(snapshot, layer_id).map(RasterMutation::ChangeLayerContent));
            mutations.push(RasterMutation::ChangeLayerPixels(ChangeLayerPixels {
            layer_id: layer_id.to_string(),
            expected_image_key: previous.clone(),
            content: RasterPixelContent { image_key: Some(key.clone()), width: grown.as_ref().map_or(painted.canvas.extent.0, |grown| Some(grown.0)), height: grown.as_ref().map_or(painted.canvas.extent.1, |grown| Some(grown.1)) },
            transform: grown.map(|grown| grown.2),
        }));
        }
    }
    if let Some(previous) = previous.filter(|previous| *previous != key && released(snapshot, previous, layer_id, target)) {
        mutations.push(RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id: previous }));
    }
    mutations
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
