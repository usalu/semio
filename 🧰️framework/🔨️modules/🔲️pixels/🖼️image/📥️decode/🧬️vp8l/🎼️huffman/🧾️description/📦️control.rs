//! 📦️ Detached paid control for the original paged Huffman description header.
use super::DescriptionError;
use super::super::{dispatch::{PagedPrefixDispatchCursor, PrefixDispatchState, PrefixKind}, normal::{NormalPreludeState, PagedNormalPreludeCursor}, simple::{PagedSimpleCodeCursor, SimpleCode, SimpleCodeState}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, paged::PagedBytes, retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

/// 🧾️ A bounded header result; table construction remains with the owning coordinator.
#[derive(Clone, Copy)]
pub(crate) enum ControlOutput { Simple { code: SimpleCode, next: usize }, Normal { lengths: [u8;19], max_tokens: usize, next: usize } }
enum Phase { DispatchStart, Dispatch(PrefixDispatchState), SimpleStart, Simple(SimpleCodeState), NormalStart, Normal(NormalPreludeState), Done }
/// 🧵️ Holds only phase snapshots; the containing owner retains the original paged source.
pub(crate) struct DescriptionControl { source_len: usize, end: usize, next: usize, alphabet: u16, phase: Phase, outcome: Option<Result<ControlOutput, DescriptionError>> }

impl DescriptionControl {
    /// 🎟️ Admits a bounded original source extent without taking its pages.
    pub(crate) fn admit<const N: usize>(source: &PagedBytes<N>, start: usize, end: usize, alphabet: u16, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, DescriptionError>, ValueError> {
        if cancelled { return Ok(Err(DescriptionError::Cancelled)); }
        if start > end || source.len().checked_mul(8).is_none_or(|bits| end > bits) || alphabet == 0 || usize::from(alphabet) > super::super::VP8L_MAX_SYMBOLS { return Ok(Err(DescriptionError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { source_len: source.len(), end, next: start, alphabet, phase: Phase::DispatchStart, outcome: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub(crate) fn outcome(&self) -> Option<Result<ControlOutput, DescriptionError>> { self.outcome }
    pub(crate) fn frontier(&self) -> usize { match &self.phase { Phase::Dispatch(s) => s.position_bits(), Phase::Simple(s) => s.position_bits(), Phase::Normal(s) => s.position_bits(), _ => self.next } }
    /// 📏️ Quotes the wrapper and exact next original-page child transition.
    pub(crate) fn demand<const N: usize>(&self, source: &PagedBytes<N>) -> Result<(RetirementDemand, u64, usize), ValueError> {
        if self.outcome.is_some() { return Ok((Default::default(), 0, 0)); }
        if source.len() != self.source_len { return Err(ValueError::invariant("VP8L description source changed")); }
        let (child, work) = match &self.phase {
            Phase::DispatchStart => (RetirementDemand { copy_bytes: size_of::<PagedPrefixDispatchCursor<'_, N>>(), depth: 1, ..Default::default() }, 1),
            Phase::SimpleStart => (RetirementDemand { copy_bytes: size_of::<PagedSimpleCodeCursor<'_, N>>(), depth: 1, ..Default::default() }, 1),
            Phase::NormalStart => (RetirementDemand { copy_bytes: size_of::<PagedNormalPreludeCursor<'_, N>>(), depth: 1, ..Default::default() }, 1),
            Phase::Dispatch(s) => { let child = PagedPrefixDispatchCursor::restore(source, *s); (child.demand()?, child.work_demand()?) },
            Phase::Simple(s) => { let child = PagedSimpleCodeCursor::restore(source, *s); (child.demand()?, child.work_demand()?) },
            Phase::Normal(s) => { let child = PagedNormalPreludeCursor::restore(source, *s); (child.demand()?, child.work_demand()?) },
            Phase::Done => return Ok((Default::default(), 0, 0)),
        };
        Ok((RetirementDemand { copy_bytes: child.copy_bytes.checked_add(size_of::<Self>()).ok_or_else(|| ValueError::invariant("VP8L description copy overflow"))?, depth: child.depth.max(1), ..child }, work.checked_add(1).ok_or_else(|| ValueError::invariant("VP8L description work overflow"))?, 2))
    }
    /// ▶️ Pays one child admission or parser turn before recording its detached snapshot.
    pub(crate) fn advance<const N: usize>(&mut self, source: &PagedBytes<N>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>, DescriptionError>, ValueError> {
        if cancelled { return Ok(Err(DescriptionError::Cancelled)); } if self.outcome.is_some() { return Ok(Ok(None)); }
        let (d, work, items) = self.demand(source)?; let grant = effect.grant();
        if grant.maximum_items < items || !retained_clone_grant_admits(grant, d) || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(Ok(None)); }
        let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<Self>(), ..grant };
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() }; let mut next = None; let mut outcome = None;
        macro_rules! paid { ($p:expr) => {{ let p = $p; if !p.fits(nested) { return Err(ValueError::invariant("VP8L description child exceeded grant").with_retained_progress(p)); } progress.copied_items += p.copied_items; progress.copied_bytes += p.copied_bytes; progress.retained_capacity_bytes += p.retained_capacity_bytes; progress.released_bytes += p.released_bytes; }} }
        match &mut self.phase {
            Phase::DispatchStart => match PagedPrefixDispatchCursor::admit(source,self.next,self.end,false,&mut effect.nested(nested))? { Ok(Some((c,p))) => { paid!(p); next=Some(Phase::Dispatch(c.snapshot())); }, Ok(None) => return Err(ValueError::invariant("funded VP8L dispatch admission stalled")), Err(e) => outcome=Some(Err(DescriptionError::Dispatch(e))) },
            Phase::Dispatch(s) => { let mut c=PagedPrefixDispatchCursor::restore(source,*s); match c.advance(false,&mut effect.nested(nested))? { Ok(Some(t)) => { paid!(t.progress); match t.outcome { Ok(v) => { self.next=v.next_bit; next=Some(if v.kind==PrefixKind::Simple { Phase::SimpleStart } else { Phase::NormalStart }); }, Err(e) => outcome=Some(Err(DescriptionError::Dispatch(e))) } }, Ok(None) => return Err(ValueError::invariant("funded VP8L dispatch stalled")), Err(e) => outcome=Some(Err(DescriptionError::Dispatch(e))) } },
            Phase::SimpleStart => match PagedSimpleCodeCursor::admit(source,self.next,self.end,self.alphabet,false,&mut effect.nested(nested))? { Ok(Some((c,p))) => { paid!(p); next=Some(Phase::Simple(c.snapshot())); }, Ok(None) => return Err(ValueError::invariant("funded VP8L simple admission stalled")), Err(e) => outcome=Some(Err(DescriptionError::Simple(e))) },
            Phase::Simple(s) => { let mut c=PagedSimpleCodeCursor::restore(source,*s); match c.advance(false,&mut effect.nested(nested))? { Ok(Some(t)) => { paid!(t.progress); if let Some(result)=t.outcome { outcome=Some(result.map(|code| ControlOutput::Simple { code, next:c.position_bits() }).map_err(DescriptionError::Simple)); } else { *s=c.snapshot(); } }, Ok(None) => return Err(ValueError::invariant("funded VP8L simple turn stalled")), Err(e) => outcome=Some(Err(DescriptionError::Simple(e))) } },
            Phase::NormalStart => match PagedNormalPreludeCursor::admit(source,self.next,self.end,self.alphabet,false,&mut effect.nested(nested))? { Ok(Some((c,p))) => { paid!(p); next=Some(Phase::Normal(c.snapshot())); }, Ok(None) => return Err(ValueError::invariant("funded VP8L normal admission stalled")), Err(e) => outcome=Some(Err(DescriptionError::Prelude(e))) },
            Phase::Normal(s) => { let mut c=PagedNormalPreludeCursor::restore(source,*s); match c.advance(false,&mut effect.nested(nested))? { Ok(Some(t)) => { paid!(t.progress); if let Some(result)=t.outcome { outcome=Some(match result { Ok(value) => Ok(ControlOutput::Normal { lengths:*c.meta_lengths().expect("completed normal prelude"), max_tokens:usize::from(value.max_symbol), next:value.end_bit }), Err(e) => Err(DescriptionError::Prelude(e)) }); } else { *s=c.snapshot(); } }, Ok(None) => return Err(ValueError::invariant("funded VP8L normal turn stalled")), Err(e) => outcome=Some(Err(DescriptionError::Prelude(e))) } },
            Phase::Done => return Err(ValueError::invariant("terminal VP8L description advanced")),
        }
        if let Some(phase)=next { self.phase=phase; } if let Some(result)=outcome { self.outcome=Some(result); self.phase=Phase::Done; }
        Ok(Ok(Some(progress)))
    }
}

#[cfg(test)]
#[path = "🧪️control.rs"]
mod tests;
