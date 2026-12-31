//! 🖼️ One explicitly retained original image decoder and its page donor.
use super::{OriginalDonor, OriginalPages};
use semio_framework_pixels::{PagedRaster, image_decoding::{ImageDecodeError, PagedImageDecodeJob, PagedImageLimits, PagedRasterFormat}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

/// 🧳️ Holds both decoder and original page custody until explicit retirement.
pub struct OriginalPreviewDecode {
    donor: OriginalDonor,
    decoder: ControlledRetirement<PagedImageDecodeJob>,
    format: PagedRasterFormat,
    limits: PagedImageLimits,
    transferred: bool,
}

impl OriginalPreviewDecode {
    /// 📥️ Receives the complete paged source without scanning or decoding it.
    pub fn new(donor: ControlledRetirement<OriginalPages>, format: PagedRasterFormat, limits: PagedImageLimits) -> Self {
        Self { donor, decoder: ControlledRetirement::empty(), format, limits, transferred: false }
    }

    /// ✅️ Reports a decoded raster awaiting funded transfer.
    pub fn is_ready(&self) -> bool {
        !self.transferred && self.decoder.original().is_some_and(PagedImageDecodeJob::is_ready)
    }

    /// 📐️ Quotes the next admission or decoder turn and its computational work.
    pub fn demand(&self) -> Result<Option<(RetirementDemand, u64)>, ImageDecodeError> {
        if self.transferred || self.is_ready() { return Ok(None); }
        if let Some(decoder) = self.decoder.original() { return Ok(Some((decoder.demand()?, decoder.work_demand()?))); }
        let source = self.donor.original().ok_or(ImageDecodeError::Incomplete)?;
        let mut demand = PagedImageDecodeJob::source_birth_demand(source, self.format)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<PagedImageDecodeJob>>()).ok_or(ImageDecodeError::WorkLimit)?;
        let work = match self.format {
            PagedRasterFormat::Jpeg => 64,
            PagedRasterFormat::Gif => 32,
            PagedRasterFormat::Png => {
                let mut at = 0;
                let mut work: u64 = 48;
                while at < 8 {
                    let fragment = source.contiguous_at(at).ok_or(ImageDecodeError::Invalid("Truncated PNG signature"))?;
                    let count = fragment.len().min(8 - at);
                    if count == 0 { return Err(ImageDecodeError::Invalid("Truncated PNG signature")); }
                    work = work.checked_add(source.retained_bytes().get_source_work_demand(at).map_err(|_| ImageDecodeError::WorkLimit)?).ok_or(ImageDecodeError::WorkLimit)?;
                    at += count;
                }
                work
            }
        };
        Ok(Some((demand, work)))
    }

    /// 🪜️ Admits or advances only under the caller's original retained effect.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ImageDecodeError> {
        let Some((demand, work)) = self.demand()? else { return Ok(None) };
        if !effect.funds(demand, work).map_err(|_| ImageDecodeError::WorkLimit)? { return Ok(None); }
        if let Some(decoder) = self.decoder.original_mut() {
            return decoder.advance(effect).map(|(_, receipt)| Some(receipt));
        }
        if self.decoder.original_slot_mut().is_none_or(|slot| slot.is_some()) { return Err(ImageDecodeError::Incomplete); }
        let grant = RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - size_of::<Option<PagedImageDecodeJob>>(), ..effect.grant() };
        let Some((decoder, mut receipt)) = PagedImageDecodeJob::admit(&mut self.donor, self.format, self.limits, &mut effect.nested(grant))? else { return Ok(None) };
        let slot = self.decoder.original_slot_mut().ok_or(ImageDecodeError::Incomplete)?;
        if slot.is_some() { return Err(ImageDecodeError::Incomplete); }
        *slot = Some(decoder);
        receipt.copied_bytes += size_of::<Option<PagedImageDecodeJob>>();
        Ok(Some(receipt))
    }

    /// 🧾️ Reports retained work from the most recent decoder turn, including failures.
    pub fn last_turn_progress(&self) -> RetainedCloneProgress {
        self.decoder.original().map_or_else(RetainedCloneProgress::default, PagedImageDecodeJob::last_turn_progress)
    }

    /// 📏️ Quotes the final decoded raster move.
    pub fn result_demand(&self) -> Option<(RetirementDemand, u64)> {
        self.is_ready().then_some((RetirementDemand { copy_bytes: size_of::<PagedRaster>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers a complete raster without copying its backing pages.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PagedRaster, RetainedCloneProgress)>, ImageDecodeError> {
        let Some((demand, work)) = self.result_demand() else { return Ok(None) };
        if !effect.funds(demand, work).map_err(|_| ImageDecodeError::WorkLimit)? { return Ok(None); }
        let result = self.decoder.original_mut().ok_or(ImageDecodeError::Incomplete)?.take_paged_result(effect)?;
        if result.is_some() { self.transferred = true; }
        Ok(result)
    }

    /// 👁️ Borrows both owners to quote controlled retirement.
    pub fn owners(&self) -> (&OriginalDonor, &ControlledRetirement<PagedImageDecodeJob>) { (&self.donor, &self.decoder) }

    /// 🪢️ Lends both owners for controlled retirement without moving their backing.
    pub fn owners_mut(&mut self) -> (&mut OriginalDonor, &mut ControlledRetirement<PagedImageDecodeJob>) { (&mut self.donor, &mut self.decoder) }

    /// ♻️ Returns both original owners for controlled retirement on completion or cancellation.
    pub fn into_owners(self) -> (OriginalDonor, ControlledRetirement<PagedImageDecodeJob>) { (self.donor, self.decoder) }
}
