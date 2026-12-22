//! 📄️ Funded page-backed VP8L output and overlapping LZ77 copies.
use semio_framework_pixels_raster::PagedRaster;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, PagedListReservationSelection, retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

/// 🧵️ Borrows the caller-owned paged raster and never takes its retirement custody.
pub struct PagedRasterOutput<'a> { image: &'a mut PagedRaster, total: usize, selection: Option<PagedListReservationSelection> }
impl<'a> PagedRasterOutput<'a> {
    /// 🎟️ Binds one empty bounded output without allocating or moving it.
    pub fn admit(image: &'a mut PagedRaster, maximum_pixels: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let total = usize::try_from(u64::from(image.width) * u64::from(image.height)).map_err(|_| ValueError::invariant("paged WebP raster extent overflow"))?;
        if image.width == 0 || image.height == 0 || total > maximum_pixels || !image.samples.is_empty() { return Err(ValueError::invariant("paged WebP raster bounds or custody changed")); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self { image, total, selection: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
    pub fn total(&self) -> usize { self.total }
    pub fn written(&self) -> usize { self.image.samples.len() }
    pub fn complete(&self) -> bool { self.written() == self.total }
    fn index(&self, distance: usize) -> Result<usize, ValueError> { if self.complete() || distance == 0 || distance > self.written() { return Err(ValueError::invariant("paged WebP backreference exceeds its original output")); } Ok(self.written() - distance) }
    /// 📏️ Quotes the next page reservation or exact reserved-slot transfer and optional source read.
    pub fn demand(&self, distance: Option<usize>) -> Result<RetirementDemand, ValueError> {
        if self.complete() { return Err(ValueError::invariant("paged WebP output already complete")); }
        let read = distance.map(|value| self.index(value)).transpose()?;
        if !self.image.samples.has_reserved_slot() { return Ok(self.reservation_demand().0); }
        let mut demand = self.image.samples.push_reserved_source_demand()?;
        if let Some(index) = read { demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<[u8; 4]>()).ok_or_else(|| ValueError::invariant("paged WebP copy quote overflow"))?; demand.depth = demand.depth.max(self.image.samples.next_get_depth_demand(index)?); }
        Ok(demand)
    }
    /// ⛽️ Quotes the next bounded backing, append or overlapping-copy work.
    pub fn work_demand(&self, distance: Option<usize>) -> Result<u64, ValueError> {
        let read = distance.map(|value| self.index(value)).transpose()?;
        if !self.image.samples.has_reserved_slot() { return Ok(self.reservation_demand().1); }
        let mut work = self.image.samples.push_reserved_source_work_demand()?;
        if let Some(index) = read { work = work.checked_add(self.image.samples.get_source_work_demand(index)?).ok_or_else(|| ValueError::invariant("paged WebP copy work overflow"))?; }
        Ok(work)
    }
    fn reservation_demand(&self) -> (RetirementDemand, u64) {
        if let Some(selected) = self.selection.as_ref() {
            if self.image.samples.reservation_selection_matches(selected) { return (selected.demand(), selected.reserve_work_demand()); }
            return (RetirementDemand { copy_bytes: size_of::<Option<PagedListReservationSelection>>(), depth: 1, ..Default::default() }, 16);
        }
        (RetirementDemand { copy_bytes: size_of::<Option<PagedListReservationSelection>>(), depth: 1, ..Default::default() }, semio_framework_value::PagedList::<[u8; 4], {usize::MAX}>::reservation_selection_work_demand())
    }
    fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if effect.actual().is_some() { return Ok(None); }
        if self.selection.as_ref().is_some_and(|s| !self.image.samples.reservation_selection_matches(s)) {
            if !effect.performed(16)? { return Ok(None); }
            self.selection = None;
            return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<PagedListReservationSelection>>(), ..Default::default() }));
        }
        if let Some(selected) = self.selection.take() {
            let turn = self.image.samples.reserve_selected(&selected, effect.grant(), effect.remaining_work_units()?, effect.actual());
            return match turn {
                Ok(p) => { if !effect.performed(p.work)? { return Err(ValueError::invariant("paged WebP reservation work refused")); } Ok(Some(RetainedCloneProgress { copied_items: usize::from(p.progressed), copied_bytes: p.placed_bytes, retained_capacity_bytes: p.allocated_bytes, released_bytes: p.released_allocation_bytes })) },
                Err(error) => { let _ = effect.performed(error.work); Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })) },
            };
        }
        let turn = self.image.samples.select_reservation(self.total, effect.remaining_work_units()?);
        let work = u64::try_from(turn.work).map_err(|_| ValueError::invariant("paged WebP selection work overflow"))?;
        if !effect.performed(work)? { return Ok(None); }
        self.selection = turn.result.map_err(ValueError::from)?;
        if self.selection.is_none() { return Err(ValueError::invariant("paged WebP reservation selection missing")); }
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<PagedListReservationSelection>>(), ..Default::default() }))
    }
    /// 🫴️ Places the actual pixel donor after reservation, leaving it present on denial.
    pub fn append(&mut self, pixel: &mut Option<[u8; 4]>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if pixel.is_none() { return Err(ValueError::invariant("paged WebP pixel donor is absent")); }
        let demand = self.demand(None)?; let work = self.work_demand(None)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
        if !self.image.samples.has_reserved_slot() { return self.reserve(effect); }
        let turn = self.image.samples.push_reserved_effect(pixel, effect);
        let step = turn.result?;
        if pixel.is_some() { Ok(None) } else { Ok(Some(step.progress())) }
    }
    /// 🔁️ Copies one prior pixel forward after funding both original paths.
    pub fn copy_one(&mut self, distance: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let index = self.index(distance)?; let demand = self.demand(Some(distance))?; let work = self.work_demand(Some(distance))?; let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work { return Ok(None); }
        if !self.image.samples.has_reserved_slot() { return self.reserve(effect); }
        if grant.maximum_items < 2 { return Ok(None); }
        let read_work = self.image.samples.get_source_work_demand(index)?;
        if !effect.performed(read_work)? { return Ok(None); }
        let read = self.image.samples.get_source_step(index, read_work);
        let pixel = *read.result?.ok_or_else(|| ValueError::invariant("paged WebP funded backreference stalled"))?;
        let mut donor = Some(pixel); let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<[u8; 4]>(), ..grant };
        let turn = self.image.samples.push_reserved_effect(&mut donor, &mut effect.nested(nested));
        let step = turn.result?;
        if donor.is_some() { return Err(ValueError::invariant("paged WebP funded copy stalled")); }
        let mut progress = step.progress(); progress.copied_items += 1; progress.copied_bytes += size_of::<[u8; 4]>(); Ok(Some(progress))
    }
}

/// 🌿️ Applies the inverse subtract-green transform once per funded raster pixel.
pub struct PagedSubtractGreen<'a> { image: &'a mut PagedRaster, position: usize, total: usize }
impl<'a> PagedSubtractGreen<'a> {
    /// 🎟️ Binds only a complete nonempty caller-owned raster.
    pub fn admit(image: &'a mut PagedRaster, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let total = usize::try_from(u64::from(image.width) * u64::from(image.height)).map_err(|_| ValueError::invariant("paged WebP inverse extent overflow"))?;
        if total == 0 || image.samples.len() != total { return Err(ValueError::invariant("paged WebP inverse requires a complete raster")); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self { image, position: 0, total }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
    pub fn position(&self) -> usize { self.position }
    pub fn complete(&self) -> bool { self.position == self.total }
    /// 📏️ Quotes the original mutable page path and fixed pixel mutation.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.complete() { return Ok(Default::default()); }
        let depth = self.image.samples.next_get_depth_demand(self.position)?.checked_add(1).ok_or_else(|| ValueError::invariant("paged WebP inverse depth overflow"))?;
        Ok(RetirementDemand { copy_bytes: size_of::<Self>() + 2 * size_of::<[u8; 4]>(), depth, ..Default::default() })
    }
    /// ⛽️ Quotes the exact original path and bounded channel updates.
    pub fn work_demand(&self) -> Result<u64, ValueError> {
        if self.complete() { return Ok(0); }
        self.image.samples.get_source_work_demand(self.position)?.checked_add(4).ok_or_else(|| ValueError::invariant("paged WebP inverse work overflow"))
    }
    /// ▶️ Pays one page path and transforms its actual pixel in place.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>, crate::subtract_green::SubtractGreenError>, ValueError> {
        if cancelled { return Ok(Err(crate::subtract_green::SubtractGreenError::Cancelled)); }
        if self.complete() { return Ok(Ok(None)); }
        let demand = self.demand()?; let work = self.work_demand()?; let grant = effect.grant();
        if grant.maximum_items < 1 || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(Ok(None)); }
        let read_work = work - 4;
        let turn = self.image.samples.get_mut_source_step(self.position, read_work);
        let pixel = turn.result?.ok_or_else(|| ValueError::invariant("paged WebP funded inverse lookup stalled"))?;
        pixel[0] = pixel[0].wrapping_add(pixel[1]); pixel[2] = pixel[2].wrapping_add(pixel[1]); self.position += 1;
        Ok(Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}

impl crate::entropy::output::paged::PagedPixelTarget for PagedRasterOutput<'_> {
    fn total(&self) -> usize { PagedRasterOutput::total(self) }
    fn written(&self) -> usize { PagedRasterOutput::written(self) }
    fn demand(&self, distance: Option<usize>) -> Result<RetirementDemand, ValueError> { PagedRasterOutput::demand(self, distance) }
    fn work_demand(&self, distance: Option<usize>) -> Result<u64, ValueError> { PagedRasterOutput::work_demand(self, distance) }
    fn append(&mut self, pixel: &mut Option<[u8; 4]>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { PagedRasterOutput::append(self, pixel, effect) }
    fn copy_one(&mut self, distance: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { PagedRasterOutput::copy_one(self, distance, effect) }
}

#[cfg(test)]
#[path = "🧪️paged-output.rs"]
mod tests;
