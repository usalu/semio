//! 🧵️ Paid, source-bound projection of one Raw plane from a narrow Raster snapshot.
use super::*;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use std::mem::{ManuallyDrop, size_of};
use std::sync::Arc;

const LOOKUP_WORK: u64 = 1024;
const BYTE_WORK: u64 = 5;
const MAXIMUM_TURN_BYTES: usize = 4096;
const MAXIMUM_PIXELS: usize = 16 * 1024 * 1024;

fn fault(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }

fn source_image(snapshot: &RasterSnapshot) -> Result<&SemioImageSnapshot, ValueError> {
    if snapshot.schema.len() != RASTER_DOCUMENT_SCHEMA.len() || snapshot.schema != RASTER_DOCUMENT_SCHEMA || !snapshot.guides.is_empty() || snapshot.layers.len() != 1 || snapshot.assets.len() != 1 { return Err(fault("raster.psd.single-layer-required")); }
    let canvas = &snapshot.canvas;
    canvas.validate().map_err(|_| fault("raster.psd.canvas"))?;
    if *canvas != semio_s_artifact_raster_raster_model::RasterCanvas::centered(canvas.width, canvas.height) || canvas.width > 30_000 || canvas.height > 30_000 { return Err(fault("raster.psd.canvas")); }
    let RasterLayerNode::Pixel { visible, locked, clipping, alpha_locked, opacity, blend_mode, transform, mask, width, height, image_key, content, style, .. } = &snapshot.layers[0] else { return Err(fault("raster.psd.single-layer-required")); };
    if !*visible || *locked || *clipping || *alpha_locked || *opacity != 1.0 || blend_mode.name() != "normal" || *transform != RasterTransform::default() || mask.is_some() || content.is_some() || style.is_some() { return Err(fault("raster.psd.layer-properties")); }
    let key = image_key.as_ref().filter(|key| key.len() <= 256).ok_or_else(|| fault("raster.psd.image-key"))?;
    let image = snapshot.assets.get(key).and_then(|child| child.local_owner_ref::<SemioImageSnapshot>()).ok_or_else(|| fault("raster.psd.image-unavailable"))?;
    if image.schema.len() != STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.len() || image.schema != STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA || image.width != canvas.width || image.height != canvas.height || width.unwrap_or(image.width) != image.width || height.unwrap_or(image.height) != image.height || image.bit_depth != 8 || image.colorspace != SemioColorspace::Rgba || image.frames.len() != 1 || image.frames[0].delay_ms != 0 || image.icc.is_some() || !image.metadata.is_empty() { return Err(fault("raster.psd.image-properties")); }
    let pixels = (image.width as usize).checked_mul(image.height as usize).filter(|n| *n > 0 && *n <= MAXIMUM_PIXELS).ok_or_else(|| fault("raster.psd.pixel-budget"))?;
    if image.frames[0].rgba8.len() != pixels.checked_mul(4).ok_or_else(|| fault("raster.psd.image-length"))? { return Err(fault("raster.psd.image-length")); }
    Ok(image)
}

#[derive(Clone, Copy)]
enum PlaneInput {
    Composite(usize),
    Layer { path: [u8; 33], depth: usize, channel: i16 },
}

#[derive(Clone, Copy)]
enum Sample {
    Rgba(usize),
    Mask { invert: bool },
}

fn layer_image<'a>(snapshot: &'a RasterSnapshot, path: &[u8], channel: i16) -> Result<(&'a SemioImageSnapshot, Sample), ValueError> {
    let (&last, groups) = path.split_last().ok_or_else(|| fault("raster.psd.layer-path"))?;
    let mut nodes = snapshot.layers.as_slice();
    for &index in groups {
        let Some(RasterLayerNode::Group { children, .. }) = nodes.get(usize::from(index)) else { return Err(fault("raster.psd.layer-path")); };
        nodes = children.as_slice();
    }
    let Some(RasterLayerNode::Pixel { image_key, mask, width, height, .. }) = nodes.get(usize::from(last)) else { return Err(fault("raster.psd.layer-path")); };
    let get = |key: Option<&String>| {
        let key = key.filter(|value| !value.is_empty() && value.len() <= 256).ok_or_else(|| fault("raster.psd.image-key"))?;
        snapshot.assets.get(key).and_then(|child| child.local_owner_ref::<SemioImageSnapshot>()).ok_or_else(|| fault("raster.psd.image-unavailable"))
    };
    let image = get(image_key.as_ref())?;
    if width.unwrap_or(image.width) != image.width || height.unwrap_or(image.height) != image.height {
        return Err(fault("raster.psd.image-properties"));
    }
    match channel {
        0..=2 => Ok((image, Sample::Rgba(channel as usize))),
        -1 => Ok((image, Sample::Rgba(3))),
        -2 => {
            let mask = mask.as_ref().filter(|mask| mask.linked && mask.transform == RasterTransform::default())
                .ok_or_else(|| fault("raster.psd.mask-placement"))?;
            let source = get(mask.image_key.as_ref())?;
            if (source.width, source.height) != (image.width, image.height)
                || mask.width.unwrap_or(source.width) != source.width || mask.height.unwrap_or(source.height) != source.height {
                return Err(fault("raster.psd.mask-extent"));
            }
            Ok((source, Sample::Mask { invert: mask.invert }))
        }
        _ => Err(fault("raster.psd.channel")),
    }
}

fn copy_samples(image: &SemioImageSnapshot, sample: Sample, offset: usize, output: &mut [u8]) -> Result<(), ValueError> {
    let start = 4 * offset;
    let end = start + 4 * output.len();
    let rgba = image.frames.first().and_then(|frame| frame.rgba8.get(start..end)).ok_or_else(|| fault("raster.psd.image-length"))?;
    for (pixel, byte) in rgba.chunks_exact(4).zip(output) {
        *byte = match sample {
            Sample::Rgba(channel) => pixel[channel],
            Sample::Mask { invert } => {
                let coverage = semio_framework_pixels::compositing::layers::mask_coverage([pixel[0], pixel[1], pixel[2], pixel[3]]);
                if invert { 255 - coverage } else { coverage }
            }
        };
    }
    Ok(())
}

pub(super) fn write_layer_samples(snapshot: &RasterSnapshot, path: &[u8], channel: i16, offset: usize, output: &mut [u8]) -> Result<(), ValueError> {
    let (image, sample) = layer_image(snapshot, path, channel)?;
    copy_samples(image, sample, offset, output)
}

impl PlaneInput {
    fn image(self, snapshot: &RasterSnapshot) -> Result<(&SemioImageSnapshot, Sample), ValueError> {
        match self {
            Self::Composite(channel) if channel < 4 => Ok((source_image(snapshot)?, Sample::Rgba(channel))),
            Self::Composite(_) => Err(fault("raster.psd.channel")),
            Self::Layer { path, depth, channel } => layer_image(snapshot, &path[..depth], channel),
        }
    }
}

/// 📊️ One bounded output turn and the ownership accounting the caller must settle.
pub struct PsdRawPlaneTurn { pub written_bytes: usize, pub row_complete: bool, pub done: bool, pub progress: RetainedCloneProgress }

/// 🧵️ One selected channel, reborrowed from the same retained snapshot on every turn.
pub struct PsdRawPlaneWork {
    source: ManuallyDrop<Option<Arc<RasterSnapshot>>>,
    input: PlaneInput,
    sample: Sample,
    width: usize,
    total: usize,
    offset: usize,
    cancelled: bool,
}

impl PsdRawPlaneWork {
    /// 🎟️ Admits a snapshot clone only under the caller's original work and copy grant.
    pub fn admit(source: &Arc<RasterSnapshot>, channel: usize, quota: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>> {
        Self::admit_input(source, None, channel, 0, quota, effect)
    }

    /// ⛽️ Quotes the selected-layer address and source alias before paid construction.
    pub fn layer_admission_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand {
            copy_bytes: size_of::<Arc<RasterSnapshot>>() + size_of::<PlaneInput>(),
            depth: 1, ..Default::default()
        }
    }

    /// 🧮️ Quotes the source lookup work for a new plane or a paid copy turn.
    pub const fn lookup_work() -> u64 { LOOKUP_WORK }

    /// 🎚️ Selects an exact nested layer's Raw red, green, blue, alpha, or user-mask channel.
    pub fn admit_layer(source: &Arc<RasterSnapshot>, path: &[u8], channel: i16, quota: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>> {
        Self::admit_input(source, Some(path), 0, channel, quota, effect)
    }

    fn admit_input(source: &Arc<RasterSnapshot>, path: Option<&[u8]>, composite: usize, channel: i16, quota: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let grant = effect.grant();
            let copy_bytes = path.map_or(size_of::<Arc<RasterSnapshot>>(), |_| Self::layer_admission_demand().copy_bytes);
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy_bytes || effect.remaining_work_units()? < LOOKUP_WORK { return Ok(None); }
            if !effect.performed(LOOKUP_WORK)? { return Err(fault("raster.psd.work-limit")); }
            let input = match path {
                None => PlaneInput::Composite(composite),
                Some(path) if !path.is_empty() && path.len() <= 33 => {
                    let mut fixed = [0; 33];
                    fixed[..path.len()].copy_from_slice(path);
                    PlaneInput::Layer { path: fixed, depth: path.len(), channel }
                }
                Some(_) => return Err(fault("raster.psd.layer-path")),
            };
            let (image, sample) = input.image(source)?;
            let total = (image.width as usize).checked_mul(image.height as usize)
                .filter(|&pixels| pixels != 0 && pixels <= MAXIMUM_PIXELS).ok_or_else(|| fault("raster.psd.pixel-budget"))?;
            if total > quota { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "raster.psd.output-quota")); }
            if image.schema != STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA || image.bit_depth != 8 || image.colorspace != SemioColorspace::Rgba
                || image.frames.len() != 1 || image.frames[0].rgba8.len() != total * 4 {
                return Err(fault("raster.psd.image-properties"));
            }
            let work = Self { source: ManuallyDrop::new(Some(source.clone())), input, sample, width: image.width as usize, total, offset: 0, cancelled: false };
            Ok(Some((work, RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🪜️ Copies no more than one row and the admitted work/copy budget into caller-owned output.
    pub fn advance(&mut self, witness: &Arc<RasterSnapshot>, output: &mut [u8], budget: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<PsdRawPlaneTurn>> {
        let before = effect.performed_work();
        let result = (|| {
            if self.cancelled { return Err(fault("raster.psd.cancelled")); }
            let source = self.source.as_ref().ok_or_else(|| fault("raster.psd.closed"))?;
            if !Arc::ptr_eq(source, witness) { return Err(fault("raster.psd.source-changed")); }
            let grant = effect.grant();
            if budget == 0 || output.is_empty() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes == 0 { return Ok(None); }
            let remaining = effect.remaining_work_units()?;
            if remaining <= LOOKUP_WORK { return Ok(None); }
            let allowed = usize::try_from((remaining - LOOKUP_WORK) / BYTE_WORK).unwrap_or(usize::MAX);
            let row_left = self.width - self.offset % self.width;
            let count = budget.min(output.len()).min(grant.maximum_copy_bytes).min(MAXIMUM_TURN_BYTES).min(allowed).min(row_left).min(self.total - self.offset);
            if count == 0 { return Ok(None); }
            let work = LOOKUP_WORK + (count as u64) * BYTE_WORK;
            if !effect.performed(work)? { return Err(fault("raster.psd.work-limit")); }
            let (image, _) = self.input.image(source)?;
            copy_samples(image, self.sample, self.offset, &mut output[..count])?;
            self.offset += count;
            Ok(Some(PsdRawPlaneTurn { written_bytes: count, row_complete: count == row_left, done: self.offset == self.total, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() } }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🛑️ Cancels output; the retained source still requires paid close.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// ♻️ Returns the cloned source only while its exact enclosing witness is still live.
    pub fn close(&mut self, witness: &Arc<RasterSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(source) = self.source.as_ref() else { return Ok(Some(RetainedCloneProgress::default())); };
            if !Arc::ptr_eq(source, witness) { return Err(fault("raster.psd.source-changed")); }
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<Arc<RasterSnapshot>>() || effect.remaining_work_units()? == 0 { return Ok(None); }
            if !effect.performed(1)? { return Err(fault("raster.psd.work-limit")); }
            drop(self.source.take());
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Arc<RasterSnapshot>>(), ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🧼️ Whether the retained source has been returned.
    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() }
}

impl Drop for PsdRawPlaneWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "PSD Raw plane source requires paid close");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.source); } }
    }
}

/// 🧩️ A borrowed RGBA composite in equally sized pages, except for its last page.
pub struct PsdMergedFrame<'a> {
    pub width: u32,
    pub height: u32,
    pub pages: &'a [Vec<u8>],
    pub page_bytes: usize,
}

impl PsdMergedFrame<'_> {
    fn key(&self, length: usize) -> Option<usize> {
        if self.page_bytes == 0 || self.page_bytes % 4 != 0 { return None; }
        let tail = self.pages.last()?;
        let extent = self.pages.len().checked_sub(1)?.checked_mul(self.page_bytes)?.checked_add(tail.len())?;
        (extent == length && !tail.is_empty() && tail.len() <= self.page_bytes).then_some(self.pages.as_ptr() as usize)
    }

    fn span(&self, offset: usize) -> Option<&[u8]> {
        self.pages.get(offset / self.page_bytes)?.get(offset % self.page_bytes..)
    }
}

/// 🌈️ Walks the four Photoshop merged planes over a single retained Raster composite.
pub struct PsdMergedPlaneCursor {
    source: usize,
    pixels: usize,
    channel: usize,
    offset: usize,
}

impl PsdMergedPlaneCursor {
    /// 📏️ Binds the exact allocation already held by the completed, funded compositor.
    pub fn new(frame: &PsdMergedFrame<'_>) -> Result<Self, ValueError> {
        let (width, height) = (frame.width, frame.height);
        let pixels = (width as usize).checked_mul(height as usize).filter(|n| (1..=MAXIMUM_PIXELS).contains(n))
            .ok_or_else(|| fault("raster.psd.pixel-budget"))?;
        let source = frame.key(pixels * 4).ok_or_else(|| fault("raster.psd.image-length"))?;
        Ok(Self { source, pixels, channel: 0, offset: 0 })
    }

    /// 🪜️ Copies one grant-limited span without retaining or duplicating the merged RGBA image.
    pub fn advance(&mut self, frame: &PsdMergedFrame<'_>, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<super::RasterPsdChannelTurn>> {
        let start = effect.performed_work();
        let result = (|| {
            if frame.key(self.pixels * 4) != Some(self.source) {
                return Err(fault("raster.psd.source-changed"));
            }
            if self.channel == 4 {
                return Ok(Some(super::RasterPsdChannelTurn { written: 0, done: true, progress: RetainedCloneProgress::default() }));
            }
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
            let available = (effect.remaining_work_units()? / BYTE_WORK) as usize;
            let span = frame.span(self.offset * 4).filter(|span| span.len() >= 4).ok_or_else(|| fault("raster.psd.image-length"))?;
            let count = output.len().min(grant.maximum_copy_bytes).min(MAXIMUM_TURN_BYTES).min(available).min(self.pixels - self.offset).min(span.len() / 4);
            if count == 0 { return Ok(None); }
            if !effect.performed(count as u64 * BYTE_WORK)? { return Err(fault("raster.psd.work-limit")); }
            for (byte, pixel) in output[..count].iter_mut().zip(span[..count * 4].chunks_exact(4)) {
                *byte = pixel[self.channel];
            }
            self.offset += count;
            let ended_plane = self.offset == self.pixels;
            if ended_plane {
                self.channel += 1;
                self.offset = 0;
            }
            Ok(Some(super::RasterPsdChannelTurn { written: count, done: self.channel == 4,
                progress: RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() } }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}
