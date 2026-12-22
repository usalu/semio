//! 📦️ Paid paged RIFF, VP8L header and entropy-prelude composition.
use super::WebpPreludeError;
use crate::{Vp8lHeader, PagedVp8lHeaderCursor, container::PagedWebpLosslessCursor, transform_tag::{PagedTransformTagCursor, TransformKind, TransformTag}, entropy::prefix::PagedEntropyPrefixCursor};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, paged::PagedBytes};
use std::mem::size_of;

/// 🧾️ Describes the exact paged source extent and the absolute bit frontier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PagedWebpPrelude { pub header: Vp8lHeader, pub cache_bits: u8, pub subtract_green: bool, pub next_bit: usize, pub payload_start: usize, pub payload_end: usize }
/// 🧾️ Carries the actual mutation receipt for a single prelude turn.
pub struct PagedWebpPreludeTurn { pub progress: RetainedCloneProgress, pub outcome: Option<Result<PagedWebpPrelude, WebpPreludeError>> }
enum Phase<'a, const N: usize> { Container(PagedWebpLosslessCursor<'a, N>), HeaderStart, Header(PagedVp8lHeaderCursor<'a, N>), TagStart, Tag(PagedTransformTagCursor<'a, N>), PrefixStart, Prefix(PagedEntropyPrefixCursor<'a, N>), Done }
/// 🧵️ Holds one exact immutable source throughout all paid prelude phases.
pub struct PagedWebpPreludeJob<'a, const N: usize> { source: &'a PagedBytes<N>, maximum_pixels: u64, start: usize, end: usize, next: usize, seen: u8, header: Option<Vp8lHeader>, phase: Phase<'a, N>, outcome: Option<Result<PagedWebpPrelude, WebpPreludeError>>, last: RetainedCloneProgress }
#[derive(Clone, Copy)]
enum DetachedPhase { Container(crate::container::PagedContainerState), HeaderStart, Header(crate::PagedHeaderState), TagStart, Tag(crate::transform_tag::TransformTagState), PrefixStart, Prefix(crate::entropy::prefix::EntropyPrefixState), Done }
#[derive(Clone, Copy)]
struct DetachedState { maximum_pixels: u64, start: usize, end: usize, next: usize, seen: u8, header: Option<Vp8lHeader>, phase: DetachedPhase, outcome: Option<Result<PagedWebpPrelude, WebpPreludeError>>, last: RetainedCloneProgress }
impl DetachedState {
    fn capture<const N: usize>(job: &PagedWebpPreludeJob<'_, N>) -> Self {
        let phase = match &job.phase { Phase::Container(c) => DetachedPhase::Container(crate::container::PagedContainerState::capture(c)), Phase::HeaderStart => DetachedPhase::HeaderStart, Phase::Header(c) => DetachedPhase::Header(crate::PagedHeaderState::capture(c)), Phase::TagStart => DetachedPhase::TagStart, Phase::Tag(c) => DetachedPhase::Tag(crate::transform_tag::TransformTagState::capture_paged(c)), Phase::PrefixStart => DetachedPhase::PrefixStart, Phase::Prefix(c) => DetachedPhase::Prefix(crate::entropy::prefix::EntropyPrefixState::capture_paged(c)), Phase::Done => DetachedPhase::Done };
        Self { maximum_pixels: job.maximum_pixels, start: job.start, end: job.end, next: job.next, seen: job.seen, header: job.header, phase, outcome: job.outcome, last: job.last }
    }
    fn bind<const N: usize>(self, source: &PagedBytes<N>) -> PagedWebpPreludeJob<'_, N> {
        let phase = match self.phase { DetachedPhase::Container(s) => Phase::Container(s.bind(source)), DetachedPhase::HeaderStart => Phase::HeaderStart, DetachedPhase::Header(s) => Phase::Header(s.bind(source)), DetachedPhase::TagStart => Phase::TagStart, DetachedPhase::Tag(s) => Phase::Tag(s.bind_paged(source)), DetachedPhase::PrefixStart => Phase::PrefixStart, DetachedPhase::Prefix(s) => Phase::Prefix(s.bind_paged(source)), DetachedPhase::Done => Phase::Done };
        PagedWebpPreludeJob { source, maximum_pixels: self.maximum_pixels, start: self.start, end: self.end, next: self.next, seen: self.seen, header: self.header, phase, outcome: self.outcome, last: self.last }
    }
}
impl<'a, const N: usize> PagedWebpPreludeJob<'a, N> {
    /// 🎟️ Binds the exact source only after the wrapper and container admission are funded.
    pub fn admit(source: &'a PagedBytes<N>, maximum_pixels: u64, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, WebpPreludeError>, ValueError> {
        if cancelled { return Ok(Err(WebpPreludeError::Cancelled)); }
        let own = size_of::<Self>(); let child = size_of::<PagedWebpLosslessCursor<'a, N>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < own + child || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(1)? { return Ok(Ok(None)); }
        let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
        let (container, mut progress) = match PagedWebpLosslessCursor::admit(source, false, &mut effect.nested(nested))? { Ok(Some(value)) => value, Ok(None) => return Err(ValueError::invariant("funded paged WebP container admission stalled")), Err(error) => return Ok(Err(WebpPreludeError::Container(error))) };
        progress.copied_items += 1; progress.copied_bytes += own;
        Ok(Ok(Some((Self { source, maximum_pixels, start: 0, end: 0, next: 0, seen: 0, header: None, phase: Phase::Container(container), outcome: None, last: Default::default() }, progress))))
    }
    pub fn outcome(&self) -> Option<Result<PagedWebpPrelude, WebpPreludeError>> { self.outcome }
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { self.last }
    /// 📏️ Quotes the wrapper and exactly the next child transition.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.outcome.is_some() { return Ok(Default::default()); }
        let child = match &self.phase {
            Phase::Container(c) if c.outcome().is_none() => c.demand()?,
            Phase::HeaderStart => RetirementDemand { copy_bytes: size_of::<PagedVp8lHeaderCursor<'a, N>>(), depth: 1, ..Default::default() },
            Phase::Header(c) if c.outcome().is_none() => c.demand()?,
            Phase::TagStart => RetirementDemand { copy_bytes: size_of::<PagedTransformTagCursor<'a, N>>(), depth: 1, ..Default::default() },
            Phase::Tag(c) if c.outcome().is_none() => c.demand()?,
            Phase::PrefixStart => RetirementDemand { copy_bytes: size_of::<PagedEntropyPrefixCursor<'a, N>>(), depth: 1, ..Default::default() },
            Phase::Prefix(c) if c.outcome().is_none() => c.demand()?,
            _ => Default::default(),
        };
        Ok(RetirementDemand { copy_bytes: size_of::<Self>().checked_add(child.copy_bytes).ok_or_else(|| ValueError::invariant("paged WebP prelude quote overflow"))?, depth: child.depth.max(1), ..child })
    }
    /// ⛽️ Quotes the bounded wrapper and child work before advancing.
    pub fn work_demand(&self) -> u64 { match &self.phase { Phase::Container(c) if c.outcome().is_none() => c.work_demand().saturating_add(1), Phase::Header(c) if c.outcome().is_none() => c.work_demand().saturating_add(1), Phase::Tag(c) if c.outcome().is_none() => c.work_demand().saturating_add(1), Phase::Prefix(c) if c.outcome().is_none() => c.work_demand().saturating_add(1), Phase::HeaderStart | Phase::TagStart | Phase::PrefixStart => 2, Phase::Done => 0, _ => 1 } }
    /// 🔢️ Quotes the retained items for the next child or handoff.
    pub fn items_demand(&self) -> usize { match &self.phase { Phase::Container(c) if c.outcome().is_none() => 2, Phase::Header(c) if c.outcome().is_none() => 2, Phase::Tag(c) if c.outcome().is_none() => 2, Phase::Prefix(c) if c.outcome().is_none() => 2, Phase::HeaderStart | Phase::TagStart | Phase::PrefixStart => 2, Phase::Done => 0, _ => 1 } }
    /// ▶️ Advances one original child or pays one explicit handoff.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<PagedWebpPreludeTurn>, WebpPreludeError>, ValueError> {
        if cancelled { return Ok(Err(WebpPreludeError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let work = self.work_demand(); let grant = effect.grant();
        if grant.maximum_items < self.items_demand() || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(Ok(None)); }
        let own = size_of::<Self>(); let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
        self.last = RetainedCloneProgress { copied_items: 1, copied_bytes: own, ..Default::default() };
        let mut progress = self.last;
        let mut next_phase = None; let mut result = None;
        macro_rules! paid { ($p:expr) => {{ let p = $p; progress.copied_items += p.copied_items; progress.copied_bytes += p.copied_bytes; }} }
        match &mut self.phase {
            Phase::Container(child) => if let Some(outcome) = child.outcome() { match outcome { Ok((start, end)) => { self.start = start; self.end = end; next_phase = Some(Phase::HeaderStart); }, Err(e) => result = Some(Err(WebpPreludeError::Container(e))) } } else { match child.advance(false, &mut effect.nested(nested))? { Ok(Some(turn)) => paid!(turn.progress), Ok(None) => return Err(ValueError::invariant("funded paged WebP container turn stalled")), Err(e) => result = Some(Err(WebpPreludeError::Container(e))) } },
            Phase::HeaderStart => match PagedVp8lHeaderCursor::admit(self.source, self.start, self.maximum_pixels, false, &mut effect.nested(nested))? { Ok(Some((child, p))) => { paid!(p); next_phase = Some(Phase::Header(child)); }, Ok(None) => return Err(ValueError::invariant("funded paged VP8L header admission stalled")), Err(e) => result = Some(Err(WebpPreludeError::Header(e))) },
            Phase::Header(child) => if let Some(outcome) = child.outcome() { match outcome { Ok(header) => { self.header = Some(header); self.next = self.start.checked_mul(8).and_then(|n| n.checked_add(40)).ok_or_else(|| ValueError::invariant("paged VP8L header frontier overflow"))?; next_phase = Some(Phase::TagStart); }, Err(e) => result = Some(Err(WebpPreludeError::Header(e))) } } else { match child.advance(false, &mut effect.nested(nested))? { Ok(Some(turn)) => paid!(turn.progress), Ok(None) => return Err(ValueError::invariant("funded paged VP8L header turn stalled")), Err(e) => result = Some(Err(WebpPreludeError::Header(e))) } },
            Phase::TagStart => { let end = self.end.checked_mul(8).ok_or_else(|| ValueError::invariant("paged VP8L bit extent overflow"))?; match PagedTransformTagCursor::admit(self.source, self.next, end, self.seen, false, &mut effect.nested(nested))? { Ok(Some((child, p))) => { paid!(p); next_phase = Some(Phase::Tag(child)); }, Ok(None) => return Err(ValueError::invariant("funded paged VP8L tag admission stalled")), Err(e) => result = Some(Err(WebpPreludeError::Transform(e))) } },
            Phase::Tag(child) => if let Some(outcome) = child.outcome() { match outcome { Ok(TransformTag::End { next_bit, seen }) => { self.next = next_bit; self.seen = seen; next_phase = Some(Phase::PrefixStart); }, Ok(TransformTag::Transform { kind: TransformKind::SubtractGreen, next_bit, seen }) => { self.next = next_bit; self.seen = seen; next_phase = Some(Phase::TagStart); }, Ok(_) => result = Some(Err(WebpPreludeError::UnsupportedTransform)), Err(e) => result = Some(Err(WebpPreludeError::Transform(e))) } } else { match child.advance(false, &mut effect.nested(nested))? { Ok(Some(turn)) => paid!(turn.progress), Ok(None) => return Err(ValueError::invariant("funded paged VP8L tag turn stalled")), Err(e) => result = Some(Err(WebpPreludeError::Transform(e))) } },
            Phase::PrefixStart => { let end = self.end.checked_mul(8).ok_or_else(|| ValueError::invariant("paged VP8L bit extent overflow"))?; match PagedEntropyPrefixCursor::admit(self.source, self.next, end, false, &mut effect.nested(nested))? { Ok(Some((child, p))) => { paid!(p); next_phase = Some(Phase::Prefix(child)); }, Ok(None) => return Err(ValueError::invariant("funded paged VP8L entropy admission stalled")), Err(e) => result = Some(Err(WebpPreludeError::Entropy(e))) } },
            Phase::Prefix(child) => if let Some(outcome) = child.outcome() { match outcome { Ok(prefix) if !prefix.has_meta_image => result = Some(Ok(PagedWebpPrelude { header: self.header.expect("completed paged VP8L header"), cache_bits: prefix.cache_bits, subtract_green: self.seen & 4 != 0, next_bit: prefix.next_bit, payload_start: self.start, payload_end: self.end })), Ok(_) => result = Some(Err(WebpPreludeError::MetaGroups)), Err(e) => result = Some(Err(WebpPreludeError::Entropy(e))) } } else { match child.advance(false, &mut effect.nested(nested))? { Ok(Some(turn)) => paid!(turn.progress), Ok(None) => return Err(ValueError::invariant("funded paged VP8L entropy turn stalled")), Err(e) => result = Some(Err(WebpPreludeError::Entropy(e))) } },
            Phase::Done => return Err(ValueError::invariant("paged VP8L prelude already terminal")),
        }
        if let Some(phase) = next_phase { self.phase = phase; }
        if let Some(outcome) = result { self.outcome = Some(outcome); self.phase = Phase::Done; }
        self.last = progress;
        Ok(Ok(Some(PagedWebpPreludeTurn { progress, outcome: self.outcome })))
    }
}


use semio_framework_value::retirement::controlled::ControlledRetirement;
/// 🗃️ Owns the exact paged source and retains only detached parser state.
pub struct OwnedPagedWebpPrelude<const N: usize> { source: Option<ControlledRetirement<PagedBytes<N>>>, state: DetachedState, closing: bool }
impl<const N: usize> OwnedPagedWebpPrelude<N> {
    pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<PagedWebpPreludeJob<'_, N>>() + size_of::<PagedWebpLosslessCursor<'_, N>>(), depth: 1, ..Default::default() } }
    pub fn admit(input: &mut ControlledRetirement<PagedBytes<N>>, maximum_pixels: u64, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, WebpPreludeError>, ValueError> {
        if cancelled { return Ok(Err(WebpPreludeError::Cancelled)); }
        if maximum_pixels == 0 { return Ok(Err(WebpPreludeError::Header(crate::Vp8lHeaderError::PixelLimit))); }
        if !input.original_is_untouched() { return Ok(Err(WebpPreludeError::MissingSource)); }
        let d = Self::admission_demand(); let g = effect.grant();
        if g.maximum_items < 3 || g.maximum_copy_bytes < d.copy_bytes || g.maximum_depth < d.depth || effect.remaining_work_units()? < 3 || !effect.performed(1)? { return Ok(Ok(None)); }
        let nested = RetainedCloneGrant { maximum_items: g.maximum_items - 1, maximum_copy_bytes: g.maximum_copy_bytes - size_of::<Self>(), ..g };
        let (job, mut progress) = match PagedWebpPreludeJob::admit(input.original().ok_or_else(|| ValueError::invariant("paged source unavailable"))?, maximum_pixels, false, &mut effect.nested(nested))? { Ok(Some(v)) => v, _ => return Err(ValueError::invariant("funded paged prelude admission stalled")) };
        let state = DetachedState::capture(&job);
        let pages = input.take_original().ok_or_else(|| ValueError::invariant("paged donor changed"))?;
        progress.copied_items += 1; progress.copied_bytes += size_of::<Self>();
        Ok(Ok(Some((Self { source: Some(ControlledRetirement::retain(pages)), state, closing: false }, progress))))
    }
    pub fn outcome(&self) -> Option<Result<PagedWebpPrelude, WebpPreludeError>> { self.state.outcome }
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> { let source = self.source.as_ref().and_then(|s| s.original()).ok_or_else(|| ValueError::invariant("paged source unavailable"))?; let mut d = self.state.bind(source).demand()?; d.copy_bytes = d.copy_bytes.checked_add(2 * size_of::<DetachedState>()).ok_or_else(|| ValueError::invariant("paged prelude quote overflow"))?; Ok(d) }
    pub fn work_demand(&self) -> Result<u64, ValueError> { let source = self.source.as_ref().and_then(|s| s.original()).ok_or_else(|| ValueError::invariant("paged source unavailable"))?; Ok(self.state.bind(source).work_demand().saturating_add(1)) }
    pub fn items_demand(&self) -> Result<usize, ValueError> { let source = self.source.as_ref().and_then(|s| s.original()).ok_or_else(|| ValueError::invariant("paged source unavailable"))?; Ok(self.state.bind(source).items_demand().saturating_add(1)) }
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<PagedWebpPreludeTurn>, WebpPreludeError>, ValueError> {
        if cancelled || self.closing { return Ok(Err(WebpPreludeError::Cancelled)); } if self.outcome().is_some() { return Ok(Ok(None)); }
        let d = self.demand()?; let work = self.work_demand()?; let g = effect.grant(); let own = 2 * size_of::<DetachedState>();
        if work > 64 || g.maximum_items < self.items_demand()? || g.maximum_copy_bytes < d.copy_bytes || g.maximum_depth < d.depth || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(Ok(None)); }
        let source = self.source.as_ref().and_then(|s| s.original()).ok_or_else(|| ValueError::invariant("paged source unavailable"))?; let mut job = self.state.bind(source);
        let nested = RetainedCloneGrant { maximum_items: g.maximum_items - 1, maximum_copy_bytes: g.maximum_copy_bytes - own, ..g };
        let mut turn = match job.advance(false, &mut effect.nested(nested))? { Ok(Some(t)) => t, _ => return Err(ValueError::invariant("funded paged prelude turn stalled")) };
        self.state = DetachedState::capture(&job); turn.progress.copied_items += 1; turn.progress.copied_bytes += own; Ok(Ok(Some(turn)))
    }
    pub fn take_source(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ControlledRetirement<PagedBytes<N>>, RetainedCloneProgress)>, ValueError> {
        if self.closing || !matches!(self.outcome(), Some(Ok(_))) || self.source.as_ref().is_none_or(|s| !s.original_is_untouched()) { return Err(ValueError::invariant("paged source is not transferable")); }
        let bytes = 2 * size_of::<Option<ControlledRetirement<PagedBytes<N>>>>(); let g = effect.grant(); if g.maximum_items < 1 || g.maximum_copy_bytes < bytes || g.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((self.source.take().ok_or_else(|| ValueError::invariant("paged source disappeared"))?, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.source.as_ref().map_or(Ok(Default::default()), |s| s.next_demand(body)) }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Option<semio_framework_value::OriginalRetirementPoll> { self.closing = true; self.source.as_mut().map(|s| s.step(body, effect)) }
    pub fn terminal_is_empty(&self) -> bool { self.source.as_ref().is_none_or(|s| s.terminal_is_empty()) }
}
