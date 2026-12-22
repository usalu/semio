//! 📄️ One original-source literal, backreference and page-target output coordinator.
use super::{OutputError, OutputTurn};
use super::super::{LiteralError, PagedVp8lLiteralCursor, backref::PagedVp8lBackrefCursor};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::size_of;

/// 🖼️ A caller-owned paged output exposes its actual frontier and paid operations.
pub trait PagedPixelTarget {
    fn total(&self) -> usize;
    fn written(&self) -> usize;
    fn demand(&self, distance: Option<usize>) -> Result<RetirementDemand, ValueError>;
    fn work_demand(&self, distance: Option<usize>) -> Result<u64, ValueError>;
    fn append(&mut self, pixel: &mut Option<[u8; 4]>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>;
    fn copy_one(&mut self, distance: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>;
}
/// 🧵️ Holds one exact literal and target borrow until all output transitions finish.
pub struct PagedVp8lOutputStore<'l, 's, 't, 'a, 'd, const N: usize> {
    literal: &'l mut PagedVp8lLiteralCursor<'s, 't, 'a, N>, target: &'d mut dyn PagedPixelTarget, backref: Option<PagedVp8lBackrefCursor<'s, 't, 'a, N>>, pending: Option<[u8; 4]>, copy_remaining: usize, copy_distance: usize, copy_expected: usize, copy_end: usize, failure: Option<OutputError>, last: RetainedCloneProgress,
}
impl<'l, 's, 't, 'a, 'd, const N: usize> PagedVp8lOutputStore<'l, 's, 't, 'a, 'd, N> {
    /// 🎟️ Binds a fresh uncached literal to the exact empty target without taking either owner.
    pub fn admit(literal: &'l mut PagedVp8lLiteralCursor<'s, 't, 'a, N>, target: &'d mut dyn PagedPixelTarget, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, OutputError>, ValueError> {
        if cancelled { return Ok(Err(OutputError::Cancelled)); }
        if !literal.state.fresh_uncached() || target.written() != 0 || target.total() != literal.state.total() { return Ok(Err(OutputError::Mismatch)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { literal, target, backref: None, pending: None, copy_remaining: 0, copy_distance: 0, copy_expected: 0, copy_end: 0, failure: None, last: Default::default() }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn complete(&self) -> bool { self.failure.is_none() && self.literal.complete() && self.pending.is_none() && self.backref.is_none() && self.copy_distance == 0 && self.target.written() == self.target.total() }
    pub fn written(&self) -> usize { self.target.written() }
    pub fn failure(&self) -> Option<OutputError> { self.failure }
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { self.last }
    fn child_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.pending.is_some() { return Ok((self.target.demand(None)?, self.target.work_demand(None)?)); }
        if self.copy_remaining > 0 { return Ok((self.target.demand(Some(self.copy_distance))?, self.target.work_demand(Some(self.copy_distance))?)); }
        if self.copy_distance != 0 { return Ok((Default::default(), 0)); }
        if let Some(backref) = &self.backref { return if backref.outcome().is_none() { Ok((backref.demand()?, 4)) } else { Ok((Default::default(), 0)) }; }
        if self.literal.failure() == Some(LiteralError::BackReference) { return Ok((RetirementDemand { copy_bytes: size_of::<PagedVp8lBackrefCursor<'s, 't, 'a, N>>() + size_of::<Option<u16>>(), depth: 1, ..Default::default() }, 2)); }
        if self.literal.failure().is_some() || self.literal.complete() { return Ok((Default::default(), 0)); }
        Ok((self.literal.demand()?, 4))
    }
    /// 📏️ Quotes the wrapper and its exact next child transition.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.complete() || self.failure.is_some() { return Ok(Default::default()); }
        let (child, _) = self.child_demand()?;
        Ok(RetirementDemand { copy_bytes: size_of::<Self>().checked_add(child.copy_bytes).ok_or_else(|| ValueError::invariant("paged VP8L output quote overflow"))?, depth: child.depth.max(1), ..child })
    }
    /// ⛽️ Quotes the wrapper and child Work for one output turn.
    pub fn work_demand(&self) -> Result<u64, ValueError> { if self.complete() || self.failure.is_some() { return Ok(0); } self.child_demand()?.1.checked_add(1).ok_or_else(|| ValueError::invariant("paged VP8L output work overflow")) }
    /// ▶️ Pays one literal, donor append, backreference or actual raster-copy transition.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<OutputTurn>, OutputError>, ValueError> {
        if cancelled { return Ok(Err(OutputError::Cancelled)); }
        if self.complete() || self.failure.is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let work = self.work_demand()?; let grant = effect.grant();
        if grant.maximum_items < 3 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(Ok(None)); }
        let own = size_of::<Self>(); let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
        self.last = RetainedCloneProgress { copied_items: 1, copied_bytes: own, ..Default::default() }; let mut progress = self.last;
        macro_rules! paid { ($p:expr) => {{ let p = $p; progress.copied_items += p.copied_items; progress.copied_bytes += p.copied_bytes; progress.retained_capacity_bytes += p.retained_capacity_bytes; progress.released_bytes += p.released_bytes; }} }
        if self.pending.is_some() {
            if let Some(p) = self.target.append(&mut self.pending, &mut effect.nested(nested))? { paid!(p); }
        } else if self.copy_remaining > 0 {
            let before = self.target.written();
            if let Some(p) = self.target.copy_one(self.copy_distance, &mut effect.nested(nested))? { paid!(p); }
            let after = self.target.written();
            if after == before + 1 { self.copy_remaining -= 1; } else if after != before { return Err(ValueError::invariant("paged VP8L copy frontier changed")); }
        } else if self.copy_distance != 0 {
            if self.target.written() != self.copy_expected { return Err(ValueError::invariant("paged VP8L completed copy frontier changed")); }
            self.literal.state.resume_backreference(self.copy_end, self.target.written())?; self.copy_distance = 0;
        } else if let Some(backref) = self.backref.as_mut() {
            if let Some(outcome) = backref.outcome() {
                match outcome { Ok(command) => { if self.target.written() != self.literal.state.emitted() { return Err(ValueError::invariant("paged VP8L literal and output frontiers differ")); } self.copy_expected = self.target.written().checked_add(command.length).ok_or_else(|| ValueError::invariant("paged VP8L output extent overflow"))?; self.copy_remaining = command.length; self.copy_distance = command.distance; self.copy_end = command.end_bit; }, Err(error) => self.failure = Some(OutputError::Backref(error)) }
                self.backref = None;
            } else { match backref.advance(false, &mut effect.nested(nested))? { Ok(Some(turn)) => paid!(turn.progress), Ok(None) => return Err(ValueError::invariant("funded paged VP8L backreference stalled")), Err(error) => self.failure = Some(OutputError::Backref(error)) } }
        } else if self.literal.failure() == Some(LiteralError::BackReference) {
            match PagedVp8lBackrefCursor::admit_from_literal(self.literal, false, &mut effect.nested(nested))? { Ok(Some((child, p))) => { paid!(p); self.backref = Some(child); }, Ok(None) => return Err(ValueError::invariant("funded paged VP8L backreference admission stalled")), Err(error) => self.failure = Some(OutputError::Backref(error)) }
        } else if let Some(error) = self.literal.failure() { self.failure = Some(OutputError::Literal(error)); }
        else if !self.literal.complete() {
            if self.target.written() != self.literal.state.emitted() { return Err(ValueError::invariant("paged VP8L literal target changed")); }
            match self.literal.advance(false, &mut effect.nested(nested))? { Ok(Some(turn)) => { paid!(turn.progress); self.pending = turn.pixel; }, Ok(None) => return Err(ValueError::invariant("funded paged VP8L literal turn stalled")), Err(error) => self.failure = Some(OutputError::Literal(error)) }
        }
        self.last = progress;
        Ok(Ok(Some(OutputTurn { progress, written: self.target.written(), complete: self.complete(), failure: self.failure })))
    }
}
