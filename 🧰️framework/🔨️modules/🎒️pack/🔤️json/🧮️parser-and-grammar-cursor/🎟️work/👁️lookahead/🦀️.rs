//! 👁️ Fixed, paid one-byte lookahead over an immutable JSON source.
use super::JsonReadSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use std::mem::size_of;

#[derive(Clone, Copy)]
enum Phase { Fresh, Ready(Option<u8>) }

struct PaidLookahead { source: usize, length: usize, offset: usize, phase: Phase }
struct LookaheadStep { byte: Option<u8>, progress: RetainedCloneProgress }
impl LookaheadStep {
    fn container(&self) -> bool { matches!(self.byte, Some(b'{' | b'[')) }
}
impl PaidLookahead {
    fn new<S: JsonReadSource + ?Sized>(source: &S, offset: usize) -> Result<Self, ValueError> {
        let length = source.byte_len();
        if offset > length { return Err(ValueError::invariant("lookahead offset is outside its source")); }
        Ok(Self { source: source as *const S as *const () as usize, length, offset, phase: Phase::Fresh })
    }
    fn ready(&self) -> bool { matches!(self.phase, Phase::Ready(_)) }
    fn validate<S: JsonReadSource + ?Sized>(&self, source: &S, offset: usize) -> Result<(), ValueError> {
        if self.source != source as *const S as *const () as usize || self.length != source.byte_len() || self.offset != offset { return Err(ValueError::invariant("lookahead source or offset changed")); }
        Ok(())
    }
    fn next_demand<S: JsonReadSource + ?Sized>(&self, source: &S, offset: usize) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        self.validate(source, offset)?;
        if self.ready() { return Ok(None); }
        let lookup = if offset == self.length { 0 } else { source.byte_work_demand(offset)? };
        if offset != self.length && lookup == 0 { return Err(ValueError::invariant("lookahead source quoted zero lookup work")); }
        let work = lookup.checked_add(1).ok_or_else(|| ValueError::invariant("lookahead work overflow"))?;
        Ok(Some((RetirementDemand { copy_bytes: size_of::<Phase>(), depth: 1, ..Default::default() }, work)))
    }
    fn peek<S: JsonReadSource + ?Sized>(&mut self, source: &S, offset: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<LookaheadStep>> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            self.validate(source, offset)?;
            if let Phase::Ready(byte) = self.phase { return Ok(Some(LookaheadStep { byte, progress: RetainedCloneProgress::default() })); }
            let (demand, work) = self.next_demand(source, offset)?.ok_or_else(|| ValueError::invariant("lookahead demand disappeared"))?;
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            let lookup = work - 1;
            if lookup != 0 && !effect.performed(lookup)? { return Err(ValueError::invariant("lookahead source lookup exceeded Work")); }
            let byte = if offset == self.length { None } else { Some(source.byte_at(offset).ok_or_else(|| ValueError::invariant("lookahead source byte disappeared"))?) };
            if !effect.performed(1)? { return Err(ValueError::invariant("lookahead state exceeded Work")); }
            self.phase = Phase::Ready(byte);
            Ok(Some(LookaheadStep { byte, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
