//! 📦️ Exact raster custody and retained reservation across paid VP8L output turns.
use super::*;
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🧵️ Holds the original raster and selection without retaining a self-referential borrow.
pub(crate) struct OwnedPagedRasterOutput { raster: Option<ControlledRetirement<PagedRaster>>, total: usize, selection: Option<PagedListReservationSelection>, closing: bool }

impl OwnedPagedRasterOutput {
    /// 🎟️ Moves the exact empty raster only after custody transfer is paid.
    pub(crate) fn admit(input: &mut ControlledRetirement<PagedRaster>, maximum_pixels: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if !input.original_is_untouched() { return Err(ValueError::invariant("paged WebP raster donor unavailable")); }
        let image = input.original().ok_or_else(|| ValueError::invariant("paged WebP raster donor unavailable"))?;
        let total = usize::try_from(u64::from(image.width) * u64::from(image.height)).map_err(|_| ValueError::invariant("paged WebP raster extent overflow"))?;
        if image.width == 0 || image.height == 0 || total > maximum_pixels || !image.samples.is_empty() { return Err(ValueError::invariant("paged WebP raster bounds or custody changed")); }
        let bytes = size_of::<Self>() + 2 * size_of::<Option<PagedRaster>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        let image = input.take_original().ok_or_else(|| ValueError::invariant("paged WebP raster donor changed"))?;
        Ok(Some((Self { raster: Some(ControlledRetirement::retain(image)), total, selection: None, closing: false }, RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() })))
    }
    pub(crate) fn written(&self) -> Result<usize, ValueError> { Ok(self.raster.as_ref().and_then(|r| r.original()).ok_or_else(|| ValueError::invariant("paged WebP raster unavailable"))?.samples.len()) }
    pub(crate) fn total(&self) -> usize { self.total }
    pub(crate) fn complete(&self) -> Result<bool, ValueError> { Ok(self.written()? == self.total) }
    /// 📏️ Quotes the output step and the detached selection transfer around it.
    pub(crate) fn demand(&mut self, distance: Option<usize>) -> Result<(RetirementDemand, u64, usize), ValueError> {
        if self.closing { return Err(ValueError::invariant("paged WebP raster is closing")); }
        let image = self.raster.as_mut().and_then(|r| r.original_mut()).ok_or_else(|| ValueError::invariant("paged WebP raster unavailable"))?;
        let view = PagedRasterOutput { image, total: self.total, selection: self.selection };
        let child = view.demand(distance)?; let work = view.work_demand(distance)?;
        let items = if view.image.samples.has_reserved_slot() && distance.is_some() { 2 } else { 1 };
        let bytes = 2 * size_of::<Option<PagedListReservationSelection>>();
        Ok((RetirementDemand { copy_bytes: child.copy_bytes.checked_add(bytes).ok_or_else(|| ValueError::invariant("paged WebP selection copy overflow"))?, ..child }, work.checked_add(1).ok_or_else(|| ValueError::invariant("paged WebP selection work overflow"))?, items + 1))
    }
    fn advance(&mut self, distance: Option<usize>, pixel: Option<&mut Option<[u8; 4]>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (demand, work, items) = self.demand(distance)?; let grant = effect.grant();
        if grant.maximum_items < items || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work { return Ok(None); }
        let image = self.raster.as_mut().and_then(|r| r.original_mut()).ok_or_else(|| ValueError::invariant("paged WebP raster unavailable"))?;
        if !image.samples.has_reserved_slot() && effect.actual().is_some() { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let bytes = 2 * size_of::<Option<PagedListReservationSelection>>();
        let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
        let mut view = PagedRasterOutput { image, total: self.total, selection: self.selection.take() };
        let result = match (distance, pixel) { (None, Some(pixel)) => view.append(pixel, &mut effect.nested(nested)), (Some(distance), None) => view.copy_one(distance, &mut effect.nested(nested)), _ => Err(ValueError::invariant("invalid paged WebP output turn")) };
        self.selection = view.selection;
        let own = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        match result {
            Ok(Some(mut progress)) => { let fits = progress.fits(nested); progress.copied_items += own.copied_items; progress.copied_bytes += own.copied_bytes; if !fits { return Err(ValueError::invariant("paged WebP output receipt exceeded grant").with_retained_progress(progress)); } Ok(Some(progress)) },
            Ok(None) => Err(ValueError::invariant("funded paged WebP output stalled").with_retained_progress(own)),
            Err(error) => { let mut progress = error.retained_progress(); progress.copied_items += own.copied_items; progress.copied_bytes += own.copied_bytes; Err(error.with_retained_progress(progress)) },
        }
    }
    pub(crate) fn append(&mut self, pixel: &mut Option<[u8; 4]>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.advance(None, Some(pixel), effect) }
    pub(crate) fn copy_one(&mut self, distance: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.advance(Some(distance), None, effect) }
    /// 📤️ Transfers only the completed original raster and its retirement authority.
    pub(crate) fn take_completed(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ControlledRetirement<PagedRaster>, RetainedCloneProgress)>, ValueError> {
        if self.closing || !self.complete()? { return Err(ValueError::invariant("paged WebP raster is not transferable")); }
        let bytes = 2 * size_of::<Option<ControlledRetirement<PagedRaster>>>() + size_of::<Option<PagedListReservationSelection>>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        self.selection = None;
        Ok(Some((self.raster.take().ok_or_else(|| ValueError::invariant("paged WebP raster unavailable"))?, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
    pub(crate) fn begin_close(&mut self) { self.closing = true; }
    pub(crate) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.raster.as_ref().map_or(Ok(Default::default()), |r| r.next_demand(body)) }
    pub(crate) fn close_work(&self, body: usize) -> Result<u64, ValueError> { self.raster.as_ref().map_or(Ok(0), |r| r.next_computational_work(body)) }
    pub(crate) fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Option<semio_framework_value::OriginalRetirementPoll> { self.closing = true; self.raster.as_mut().map(|r| r.step(body, effect)) }
    pub(crate) fn terminal_is_empty(&self) -> bool { self.raster.as_ref().is_none_or(|r| r.terminal_is_empty()) }
}

#[cfg(test)]
#[path = "🧪️owned-output.rs"]
mod tests;
