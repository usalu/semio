//! 🗜️ Compresses a bounded projection of the original Raster selection.
use super::{compressed::CompressedClipboardPng, scanline::{ScanlineAdvance, SelectedScanlineInput}};
use semio_framework_pixels::editing::PixelRect;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;

const MAXIMUM_TRANSITIONS_PER_TURN: usize = 512;

pub struct ProjectedClipboardPng {
    source: SelectedScanlineInput,
    encoder: CompressedClipboardPng,
    pending: Option<u8>,
    source_complete: bool,
}

impl ProjectedClipboardPng {
    pub fn new(
        source: Option<&[u8]>,
        source_width: u32,
        source_height: u32,
        bounds: PixelRect,
        spans: Option<&RasterSelectionSpans>,
        maximum_png_bytes: usize,
        final_release_ceiling: usize,
    ) -> Result<Self, ValueError> {
        let source = SelectedScanlineInput::new(source, source_width, source_height, bounds, spans)?;
        let encoder = CompressedClipboardPng::new(bounds.width, bounds.height, maximum_png_bytes, final_release_ceiling)?;
        Ok(Self { source, encoder, pending: None, source_complete: false })
    }

    pub fn advance(
        &mut self,
        source: Option<&[u8]>,
        spans: Option<&RasterSelectionSpans>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let mut grant = effect.grant();
        let mut total = RetainedCloneProgress::default();
        for _ in 0..MAXIMUM_TRANSITIONS_PER_TURN {
            if grant.maximum_items == 0 || effect.remaining_work_units()? == 0 { break; }
            let work_before = effect.performed_work();
            let step = self.advance_one(source, spans, &mut effect.nested(grant));
            let (done, progress) = match step {
                Ok(step) => (matches!(step, RetainedCloneStep::Complete(_)), step.progress()),
                Err(error) => {
                    let accounted = total.saturating_add(error.retained_progress());
                    return Err(error.with_retained_progress(accounted));
                }
            };
            total = total.checked_add(progress)?;
            if !progress.fits(grant) {
                return Err(ValueError::invariant("clipboard compression exceeded its retained turn").with_retained_progress(total));
            }
            if done { return Ok(RetainedCloneStep::Complete(total)); }
            if progress.retained_capacity_bytes != 0 || effect.actual().is_some()
                || progress == RetainedCloneProgress::default() && work_before == effect.performed_work()
            {
                break;
            }
            grant.maximum_items -= progress.copied_items;
            grant.maximum_copy_bytes -= progress.copied_bytes;
            grant.maximum_capacity_bytes -= progress.retained_capacity_bytes;
            grant.maximum_release_bytes -= progress.released_bytes;
        }
        Ok(RetainedCloneStep::Progress(total))
    }

    fn advance_one(
        &mut self,
        source: Option<&[u8]>,
        spans: Option<&RasterSelectionSpans>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if self.pending.is_some() || self.source_complete {
            return self.encoder.advance(&mut self.pending, self.source_complete, effect);
        }
        let progress = match self.source.advance(source, spans, effect)? {
            ScanlineAdvance::Progress(progress) => progress,
            ScanlineAdvance::Byte(byte, progress) => { self.pending = Some(byte); progress }
            ScanlineAdvance::Complete => {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.source_complete = true;
                RetainedCloneProgress { copied_items: 1, ..Default::default() }
            }
        };
        Ok(RetainedCloneStep::Progress(progress))
    }

    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<u8>, RetainedCloneProgress)> {
        self.encoder.take_output(grant)
    }

    pub fn cancel(&mut self) { self.encoder.cancel(); }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.encoder.close_demands(body)
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.encoder.close_step(body, effect)
    }

    pub fn terminal_is_empty(&self) -> bool { self.encoder.terminal_is_empty() }
}
