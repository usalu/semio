//! 🔒️ The transparency lock of the chunked pixel computation: one pass over the finished image puts back the alpha of the
//! base image, by the same law as the cold replay (`semio_framework_pixels::editing::alpha_lock`).

use super::*;
use semio_framework_pixels::editing::alpha_lock::lock_pixel;

/// 🔒️ Whether `operation` edits pixels of a layer whose transparency is locked.
pub(super) fn locked(snapshot: &RasterSnapshot, operation: &RasterMutation) -> bool {
    matches!(pixel_target(operation), Some((layer, "pixels")) if !matches!(operation, RasterMutation::WritePixelRegion(_) | RasterMutation::TransformImage(_))
        && matches!(semio_s_artifact_raster_raster_model::find_layer(&snapshot.layers, layer), Some(semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { alpha_locked: true, .. })))
}

/// 🚫️ Whether `operation` takes transparency away or moves it, which a locked layer refuses.
pub(super) fn erases(operation: &RasterMutation) -> bool {
    match operation {
        RasterMutation::PaintStroke(value) => value.tool == "eraser",
        RasterMutation::ApplyFilter(value) => apply_filter::moves_alpha(&value.filter),
        RasterMutation::EraseSimilar(_) => true,
        _ => false,
    }
}

impl RasterPixelComputeWork {
    /// 🏁️ The phase after the pixels are computed: the lock pass on a locked layer, otherwise done.
    pub(super) fn finished_phase(&mut self, snapshot: &RasterSnapshot, operation: &RasterMutation) -> Phase {
        if !locked(snapshot, operation) { return Phase::Done; }
        self.cursor = 0;
        Phase::LockAlpha
    }

    /// 🔒️ Locks the next pixels of the result against the base image's, or against a blank layer's when it has none yet.
    pub(super) fn advance_lock(&mut self, snapshot: &RasterSnapshot, operation: &RasterMutation, demand: semio_framework_value::RetirementDemand, grant: RetainedCloneGrant, work_budget: usize) -> Result<RetainedCloneStep, ValueError> {
        let descriptor = self.source.as_ref().need("pixel compute source is absent")?.descriptor()?;
        let base = descriptor.image_key.as_deref().map(|key| snapshot.assets.get(key).and_then(|child| child.local_owner::<SemioImageSnapshot>()).need("locked base missing")).transpose()?;
        let frame = base.as_ref().map(|image| image.frames.first().map(|frame| frame.rgba8.as_slice()).need("locked base missing")).transpose()?;
        let count = self.count()?;
        let start = self.cursor;
        let end = (start + (demand.copy_bytes / 4).min(work_budget)).min(count);
        let after = self.owned.as_mut().and_then(|data| data.after.as_mut()).need("pixel result missing")?;
        for index in start..end {
            let at = index * 4;
            let before = unpainted(frame, false, index);
            lock_pixel(&before, &mut after.pixels[at..at + 4]);
        }
        self.cursor = end;
        if end == count { self.phase = Phase::Done; }
        self.work_units = end - start;
        let receipt = RetainedCloneProgress { copied_items: usize::from(end > start), copied_bytes: (end - start) * 4, ..Default::default() };
        if !receipt.fits(grant) { return Err(compute_error("pixel computation exceeded its granted physical resources").with_retained_progress(receipt)); }
        Ok(if self.phase == Phase::Done { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }
}
