//! 🎞️ Paid borrowed spans over one immutable original package member range.
use super::intake::PackageSnapshotInput;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::paged::PagedBytes;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Fresh, Ready, Done, Closed }
/// 🎞️ Borrows the same snapshot for its lifetime; ordinal, source pages and requested range cannot change.
pub struct PackageMemberRange<'a> {
    source: Option<&'a PackageSnapshotInput>,
    cursor: PackageMemberRangeCursor,
}

/// 🧭️ A fixed cursor driven by the same package owner on every turn.
pub(super) struct PackageMemberRangeCursor {
    ordinal: usize, start: usize, end: usize, at: usize, maximum: usize,
    page_depth: usize, page_work: u64, offered: usize, phase: Phase,
}
fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn add(value: usize, other: usize) -> Result<usize, ValueError> { value.checked_add(other).ok_or_else(|| invalid("member range copy or depth overflow")) }
fn work_add(value: u64, other: u64) -> Result<u64, ValueError> { value.checked_add(other).ok_or_else(|| invalid("member range work overflow")) }
fn paid(effect: &mut RetainedAllocationEffect<'_>, units: u64, prior: RetainedCloneProgress) -> Result<(), ValueError> {
    if effect.performed(units).map_err(|error| error.with_retained_progress(prior))? { Ok(()) }
    else { Err(invalid("member range exceeded original Work").with_retained_progress(prior)) }
}
impl PackageMemberRangeCursor {
    pub(super) fn new(ordinal: usize, range: Range<usize>, maximum_span: usize) -> Result<Self, ValueError> {
        if range.start > range.end || maximum_span == 0 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid member range or span width")); }
        Ok(Self { ordinal, start: range.start, end: range.end, at: range.start, maximum: maximum_span.min(4096), page_depth: 0, page_work: 0, offered: 0, phase: Phase::Fresh })
    }
    pub fn position(&self) -> usize { self.at }
    pub(super) fn remaining(&self) -> usize { self.end - self.at }
    pub(super) fn offered(&self) -> usize { self.offered }
    pub(super) fn is_fresh(&self) -> bool { self.phase == Phase::Fresh }
    pub fn is_done(&self) -> bool { self.phase == Phase::Done }
    pub fn is_closed(&self) -> bool { self.phase == Phase::Closed }
    fn page_quote(&self, member: &PagedBytes<{1 << 30}>, at: usize) -> Result<(usize, u64), ValueError> {
        let pages = member.retained_bytes();
        let depth = pages.next_get_depth_demand(at).map_err(ValueError::from)?;
        let work = semio_framework_pack_json::JsonReadSource::byte_span_work_demand(pages, at)?.ok_or_else(|| invalid("member JSON span quote is absent"))?;
        Ok((depth, work))
    }
    /// 📐️ Quotes the next outer member descent, optional leaf descent, and fixed cursor handoff.
    pub(super) fn next_demand(&self, source: &PackageSnapshotInput) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if matches!(self.phase, Phase::Done | Phase::Closed) { return Ok(None); }
        if self.offered != 0 { return Err(invalid("member span awaits consumption")); }
        let (outer, outer_work) = source.member_demand(self.ordinal)?;
        let extra = if self.phase == Phase::Ready {
            3 * std::mem::size_of::<usize>() + std::mem::size_of::<u64>() + std::mem::size_of::<Phase>() + std::mem::size_of::<&[u8]>()
        } else { 2 * std::mem::size_of::<usize>() + std::mem::size_of::<u64>() + std::mem::size_of::<Phase>() };
        let depth = if self.phase == Phase::Ready { outer.depth.max(self.page_depth) } else { outer.depth };
        let work = if self.phase == Phase::Ready { work_add(outer_work, self.page_work)? } else { outer_work };
        Ok(Some((RetirementDemand { copy_bytes: add(outer.copy_bytes, extra)?, depth: add(depth, 1)?, ..outer }, work_add(work, 1)?)))
    }
    /// ✅️ Pays the original member lookup and validates the whole requested extent before lending bytes.
    pub(super) fn prepare(&mut self, source: &PackageSnapshotInput, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase != Phase::Fresh { return Err(invalid("member range is not fresh")); }
        let (demand, work) = self.next_demand(source)?.ok_or_else(|| invalid("member range has no preparation demand"))?;
        if effect.grant().maximum_items < 2 || !effect.funds(demand, work)? { return Ok(None); }
        let Some((outer, member)) = source.member(self.ordinal, effect)? else { return Ok(None); };
        if self.end > member.len() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "member range exceeds its source").with_retained_progress(outer)); }
        let (depth, page_work) = if self.start < self.end { self.page_quote(member, self.start).map_err(|error| error.with_retained_progress(outer))? } else { (0, 0) };
        paid(effect, 1, outer)?; self.page_depth = depth; self.page_work = page_work; self.phase = if self.start == self.end { Phase::Done } else { Phase::Ready };
        Ok(Some(RetainedCloneProgress { copied_items: 2, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 🫴️ Lends a maximal same-leaf span without advancing; the caller separately funds reading it.
    pub(super) fn next_span_up_to<'a>(&mut self, source: &'a PackageSnapshotInput, width: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, &'a [u8])>, ValueError> {
        if self.phase != Phase::Ready || self.offered != 0 { return Err(invalid("member range cannot offer another span")); }
        if width == 0 { return Ok(None); }
        let (demand, work) = self.next_demand(source)?.ok_or_else(|| invalid("member range has no span demand"))?;
        if effect.grant().maximum_items < 2 || !effect.funds(demand, work)? { return Ok(None); }
        let Some((outer, member)) = source.member(self.ordinal, effect)? else { return Ok(None); };
        if self.end > member.len() { return Err(invalid("member source extent changed").with_retained_progress(outer)); }
        let pages = member.retained_bytes(); let maximum = self.maximum.min(self.remaining()).min(width);
        let turn = pages.byte_span_source_step(self.at, maximum, self.page_work);
        let actual = u64::try_from(turn.work).map_err(|_| invalid("member span work overflow").with_retained_progress(outer))?;
        paid(effect, actual, outer)?;
        let span = turn.result.map_err(|error| ValueError::from(error).with_retained_progress(outer))?.ok_or_else(|| invalid("member span disappeared").with_retained_progress(outer))?;
        if span.is_empty() || span.len() > maximum { return Err(invalid("member span has invalid extent").with_retained_progress(outer)); }
        paid(effect, 1, outer)?; self.offered = span.len();
        Ok(Some((RetainedCloneProgress { copied_items: 2, copied_bytes: demand.copy_bytes, ..Default::default() }, span)))
    }
    /// 📐️ Quotes acknowledgement of a nonempty prefix of the outstanding span.
    pub(super) fn consume_demand(&self, source: &PackageSnapshotInput, count: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.phase != Phase::Ready || count == 0 || count > self.offered { return Err(invalid("invalid member span consumption")); }
        let next = self.at.checked_add(count).filter(|next| *next <= self.end).ok_or_else(|| invalid("member span offset overflow"))?;
        let copy = 3 * std::mem::size_of::<usize>() + std::mem::size_of::<u64>() + std::mem::size_of::<Phase>();
        if next == self.end { return Ok((RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }, 1)); }
        let (outer, work) = source.member_demand(self.ordinal)?;
        Ok((RetirementDemand { copy_bytes: add(outer.copy_bytes, copy)?, depth: add(outer.depth, 1)?, ..outer }, work_add(work, 1)?))
    }
    /// ✅️ Advances only the acknowledged prefix; an unconsumed suffix is offered again on the next turn.
    pub(super) fn consume(&mut self, source: &PackageSnapshotInput, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (demand, work) = self.consume_demand(source, count)?; let next = self.at + count; let terminal = next == self.end;
        let items = if terminal { 1 } else { 2 };
        if effect.grant().maximum_items < items || !effect.funds(demand, work)? { return Ok(None); }
        let (depth, page_work, prior) = if terminal { (0, 0, RetainedCloneProgress::default()) } else {
            let Some((outer, member)) = source.member(self.ordinal, effect)? else { return Ok(None); };
            if self.end > member.len() { return Err(invalid("member source extent changed").with_retained_progress(outer)); }
            let (depth, page_work) = self.page_quote(member, next).map_err(|error| error.with_retained_progress(outer))?; (depth, page_work, outer)
        };
        paid(effect, 1, prior)?; self.at = next; self.offered = 0; self.page_depth = depth; self.page_work = page_work; if terminal { self.phase = Phase::Done; }
        Ok(Some(RetainedCloneProgress { copied_items: items, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes release of the reader's fixed borrowed-reference frame.
    pub(super) fn close_demand(borrow_copy: usize) -> RetirementDemand { RetirementDemand { copy_bytes: borrow_copy + std::mem::size_of::<usize>() + std::mem::size_of::<Phase>(), depth: 1, ..Default::default() } }
    /// 🛑️ Releases the reader's borrow at any stage without reading the remaining member bytes.
    pub(super) fn close(&mut self, borrow_copy: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase == Phase::Closed { return Err(invalid("member range is already closed")); }
        let demand = Self::close_demand(borrow_copy); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        paid(effect, 1, Default::default())?; self.offered = 0; self.phase = Phase::Closed;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

impl<'a> PackageMemberRange<'a> {
    /// 📐️ Quotes construction of a fixed reader frame and its stable borrow.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 🪪️ Creates a reader bound to exactly one immutable package.
    pub fn new(source: &'a PackageSnapshotInput, ordinal: usize, range: Range<usize>, maximum_span: usize) -> Result<Self, ValueError> {
        Ok(Self { source: Some(source), cursor: PackageMemberRangeCursor::new(ordinal, range, maximum_span)? })
    }

    fn original(&self) -> Result<&'a PackageSnapshotInput, ValueError> { self.source.ok_or_else(|| invalid("member range is closed")) }
    pub fn position(&self) -> usize { self.cursor.position() }
    pub fn is_done(&self) -> bool { self.cursor.is_done() }
    pub fn is_closed(&self) -> bool { self.cursor.is_closed() }
    pub fn next_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.is_done() || self.is_closed() { return Ok(None); }
        self.cursor.next_demand(self.original()?)
    }

    pub fn prepare(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = self.original()?;
        self.cursor.prepare(source, effect)
    }

    pub fn next_span(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, &'a [u8])>, ValueError> {
        let source = self.original()?;
        self.cursor.next_span_up_to(source, usize::MAX, effect)
    }

    pub fn consume_demand(&self, count: usize) -> Result<(RetirementDemand, u64), ValueError> {
        self.cursor.consume_demand(self.original()?, count)
    }

    pub fn consume(&mut self, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = self.original()?;
        self.cursor.consume(source, count, effect)
    }

    pub fn close_demand() -> RetirementDemand { PackageMemberRangeCursor::close_demand(std::mem::size_of::<Option<&PackageSnapshotInput>>()) }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let retired = self.cursor.close(std::mem::size_of::<Option<&PackageSnapshotInput>>(), effect)?;
        if retired.is_some() { self.source = None; }
        Ok(retired)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(any(test, feature = "testing"))]
#[path = "range-copy.rs"]
pub(super) mod copy;

#[cfg(any(test, feature = "testing"))]
#[path = "image-uri.rs"]
pub(super) mod image_uri;
