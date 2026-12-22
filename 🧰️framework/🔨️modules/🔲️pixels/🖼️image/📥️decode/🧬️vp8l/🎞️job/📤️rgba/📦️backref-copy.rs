//! 📦️ Paid overlapping copy with exact owned raster custody.
use super::{owned_output::OwnedPagedRasterOutput, *};
use crate::entropy::backref::BackrefCommand;

/// 🧵️ Retains the raster until every command pixel has been copied.
pub(crate) struct OwnedBackrefCopy { output: Option<OwnedPagedRasterOutput>, command: BackrefCommand, remaining: usize, target: usize, closing: bool }

impl OwnedBackrefCopy {
    /// 🎟️ Moves the original output only after command bounds and transfer are paid.
    pub(crate) fn admit(input: &mut Option<OwnedPagedRasterOutput>, command: BackrefCommand, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let output = input.as_ref().ok_or_else(|| ValueError::invariant("paged WebP output unavailable"))?; let written = output.written()?;
        let target = written.checked_add(command.length).ok_or_else(|| ValueError::invariant("paged WebP backreference length overflow"))?;
        if command.length == 0 || command.distance == 0 || command.distance > written || target > output.total() { return Err(ValueError::invariant("paged WebP backreference bounds")); }
        let bytes = size_of::<Self>() + 2 * size_of::<Option<OwnedPagedRasterOutput>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self { output: input.take(), command, remaining: command.length, target, closing: false }, RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() })))
    }
    pub(crate) fn complete(&self) -> bool { self.remaining == 0 && !self.closing && self.output.is_some() }
    pub(crate) fn frontier(&self) -> Result<(usize, usize), ValueError> { Ok((self.output.as_ref().ok_or_else(|| ValueError::invariant("paged WebP output unavailable"))?.written()?, self.remaining)) }
    /// 📏️ Quotes the exact original output turn plus its retained command update.
    pub(crate) fn demand(&mut self) -> Result<(RetirementDemand, u64, usize), ValueError> {
        if self.closing || self.remaining == 0 { return Err(ValueError::invariant("paged WebP copy is not active")); }
        let (child, work, items) = self.output.as_mut().ok_or_else(|| ValueError::invariant("paged WebP output unavailable"))?.demand(Some(self.command.distance))?;
        Ok((RetirementDemand { copy_bytes: child.copy_bytes.checked_add(size_of::<usize>()).ok_or_else(|| ValueError::invariant("paged WebP copy quote overflow"))?, ..child }, work.checked_add(1).ok_or_else(|| ValueError::invariant("paged WebP copy work overflow"))?, items.checked_add(1).ok_or_else(|| ValueError::invariant("paged WebP copy items overflow"))?))
    }
    /// ▶️ Pays one reservation transition or one forward overlap pixel.
    pub(crate) fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (demand, work, items) = self.demand()?; let grant = effect.grant();
        if grant.maximum_items < items || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work || effect.actual().is_some() || !effect.performed(1)? { return Ok(None); }
        let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<usize>(), ..grant };
        let output = self.output.as_mut().ok_or_else(|| ValueError::invariant("paged WebP output unavailable"))?; let before = output.written()?;
        let result = output.copy_one(self.command.distance, &mut effect.nested(nested));
        let own = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>(), ..Default::default() };
        let mut progress = match result { Ok(Some(p)) => p, Ok(None) => return Err(ValueError::invariant("funded paged WebP copy stalled").with_retained_progress(own)), Err(error) => { let mut p=error.retained_progress(); p.copied_items += own.copied_items; p.copied_bytes += own.copied_bytes; return Err(error.with_retained_progress(p)); } };
        let fits = progress.fits(nested); progress.copied_items += own.copied_items; progress.copied_bytes += own.copied_bytes;
        if !fits { return Err(ValueError::invariant("paged WebP copy receipt exceeded grant").with_retained_progress(progress)); }
        let after = output.written()?; if after == before + 1 { self.remaining -= 1; } else if after != before { return Err(ValueError::invariant("paged WebP copy frontier changed unexpectedly").with_retained_progress(progress)); }
        Ok(Some(progress))
    }
    /// 📤️ Publishes the original output and frontier only after all copies completed.
    pub(crate) fn finish(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<((OwnedPagedRasterOutput, usize), RetainedCloneProgress)>, ValueError> {
        if !self.complete() || self.output.as_ref().ok_or_else(|| ValueError::invariant("paged WebP output unavailable"))?.written()? != self.target { return Err(ValueError::invariant("paged WebP backreference is incomplete")); }
        let bytes = 2 * size_of::<Option<OwnedPagedRasterOutput>>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        Ok(Some(((self.output.take().ok_or_else(|| ValueError::invariant("paged WebP output unavailable"))?, self.command.end_bit), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
    pub(crate) fn begin_close(&mut self) { self.closing = true; if let Some(output) = self.output.as_mut() { output.begin_close(); } }
    pub(crate) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.output.as_ref().map_or(Ok(Default::default()), |output| output.close_demand(body)) }
    pub(crate) fn close_work(&self, body: usize) -> Result<u64, ValueError> { self.output.as_ref().map_or(Ok(0), |output| output.close_work(body)) }
    pub(crate) fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Option<semio_framework_value::OriginalRetirementPoll> { self.begin_close(); self.output.as_mut().and_then(|output| output.close_step(body, effect)) }
    pub(crate) fn terminal_is_empty(&self) -> bool { self.output.as_ref().is_none_or(|output| output.terminal_is_empty()) }
}

#[cfg(test)]
#[path = "🧪️backref-copy.rs"]
mod tests;
