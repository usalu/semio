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

/// 📊️ One bounded output turn and the ownership accounting the caller must settle.
pub struct PsdRawPlaneTurn { pub written_bytes: usize, pub row_complete: bool, pub done: bool, pub progress: RetainedCloneProgress }

/// 🧵️ One selected channel, reborrowed from the same retained snapshot on every turn.
pub struct PsdRawPlaneWork {
    source: ManuallyDrop<Option<Arc<RasterSnapshot>>>,
    channel: usize,
    width: usize,
    total: usize,
    offset: usize,
    cancelled: bool,
}

impl PsdRawPlaneWork {
    /// 🎟️ Admits a snapshot clone only under the caller's original work and copy grant.
    pub fn admit(source: &Arc<RasterSnapshot>, channel: usize, quota: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<Arc<RasterSnapshot>>() || effect.remaining_work_units()? < LOOKUP_WORK { return Ok(None); }
            if !effect.performed(LOOKUP_WORK)? { return Err(fault("raster.psd.work-limit")); }
            if channel >= 4 { return Err(fault("raster.psd.channel")); }
            let image = source_image(source)?;
            let total = (image.width as usize).checked_mul(image.height as usize).ok_or_else(|| fault("raster.psd.pixel-budget"))?;
            if total > quota { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "raster.psd.output-quota")); }
            let work = Self { source: ManuallyDrop::new(Some(source.clone())), channel, width: image.width as usize, total, offset: 0, cancelled: false };
            Ok(Some((work, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Arc<RasterSnapshot>>(), ..Default::default() })))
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
            let image = source_image(source)?;
            let rgba = &image.frames[0].rgba8;
            for (at, byte) in output[..count].iter_mut().enumerate() { *byte = rgba[(self.offset + at) * 4 + self.channel]; }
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
