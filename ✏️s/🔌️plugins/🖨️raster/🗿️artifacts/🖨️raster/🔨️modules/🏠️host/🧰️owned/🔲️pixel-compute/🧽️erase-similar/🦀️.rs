//! 🧽️ The magic eraser of the chunked pixel computation: the connected region comes from the shared flood phases, the global
//! match is taken per pixel, and one pass writes the erased image by the same law as the cold replay
//! (`semio_framework_pixels::editing::similar`).

use super::*;
use semio_framework_pixels::editing::similar::erased_alpha;

impl RasterPixelComputeWork {
    /// 🧽️ Writes the next pixels of the erased image.
    pub(super) fn advance_erase(&mut self, operation: &RasterMutation, demand: semio_framework_value::RetirementDemand, grant: RetainedCloneGrant, work_budget: usize) -> Result<RetainedCloneStep, ValueError> {
        let RasterMutation::EraseSimilar(value) = operation else { return Err(compute_error("magic eraser operation missing")) };
        let count = self.count()?;
        let data = self.owned.as_mut().need("pixel compute data missing")?;
        let before = data.before.as_ref().need("pixel input missing")?;
        if value.seed.x >= before.width || value.seed.y >= before.height {
            return Err(compute_error("flood seed lies outside image"));
        }
        let seed = (value.seed.y as usize * before.width as usize + value.seed.x as usize) * 4;
        let selection = data.selection.as_deref();
        let after = data.after.as_mut().need("pixel result missing")?;
        let start = after.pixels.len() / 4;
        let end = (start + (demand.copy_bytes / 4).min(work_budget)).min(count);
        for index in start..end {
            let at = index * 4;
            let mut pixel = [before.pixels[at], before.pixels[at + 1], before.pixels[at + 2], before.pixels[at + 3]];
            let coverage = if value.contiguous {
                selection.map_or(0, |mask| mask[index])
            } else if pixel.iter().zip(&before.pixels[seed..seed + 4]).all(|(channel, seed)| u32::from(channel.abs_diff(*seed)) <= value.tolerance) {
                selection.map_or(255, |mask| mask[index])
            } else {
                0
            };
            let alpha = erased_alpha(pixel[3], coverage);
            if alpha != pixel[3] {
                if alpha == 0 && value.target != "mask" { pixel = [0; 4]; } else { pixel[3] = alpha; }
            }
            after.pixels.extend_from_slice(&pixel);
        }
        if end == count { self.phase = Phase::Done; }
        self.work_units = end - start;
        let receipt = RetainedCloneProgress { copied_items: usize::from(end > start), copied_bytes: (end - start) * 4, ..Default::default() };
        if !receipt.fits(grant) { return Err(compute_error("pixel computation exceeded its granted physical resources").with_retained_progress(receipt)); }
        Ok(if self.phase == Phase::Done { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }
}
