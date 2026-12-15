//! 🗺️ Frozen witness page boundaries under bounded precommit turns.
use super::FragmentQuoteCursor;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::paged::PagedBytes;
use std::mem::size_of;

pub type WitnessBytes = PagedBytes<{ isize::MAX as usize }>;

/// 🧮️ Owns at most 256 exact page lengths without allocating.
pub struct WitnessPagePlan {
    source: usize, length: usize, offset: usize, operation: u64, generation: u64, pages: [u16; 256], count: u16, current: FragmentQuoteCursor, complete: bool, unavailable: bool, closing: bool, close_cursor: u16,
}
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "witness page plan source changed or lost its frozen page") }
impl WitnessPagePlan {
    /// 🌱️ Binds to the original immutable bytes and operation birth.
    pub fn new(source: &WitnessBytes, operation: u64, generation: u64) -> Option<Self> {
        (source.len() <= 1_024_000).then(|| Self { source: source as *const WitnessBytes as usize, length: source.len(), offset: 0, operation, generation, pages: [0; 256], count: 0, current: FragmentQuoteCursor::new(operation, generation, 0, 4096), complete: false, unavailable: false, closing: false, close_cursor: 0 })
    }
    /// 📏️ Quotes the fixed cursor update and the next bounded source window.
    pub fn demands(&self, body: usize) -> RetirementDemand {
        if self.complete || self.closing { return RetirementDemand::default(); }
        let scalar = size_of::<FragmentQuoteCursor>() + 2 * size_of::<usize>() + 2 * size_of::<u16>() + 2 * size_of::<bool>();
        let bytes = if self.current.is_full() || self.offset == self.length { 0 } else { (self.length - self.offset).min(64).min(body.saturating_sub(scalar)) };
        RetirementDemand { copy_bytes: scalar + bytes, depth: 1, ..Default::default() }
    }
    /// 🧱️ Examines at most 64 source bytes or freezes one full boundary per turn.
    pub fn advance(&mut self, source: &WitnessBytes, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<RetainedCloneStep> {
        let none = || RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) };
        if self.closing { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; }
        if self.source != source as *const WitnessBytes as usize || self.length != source.len() { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; }
        if self.complete { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) }; }
        let demand = self.demands(grant.maximum_copy_bytes);
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || fuel == 0 { return none(); }
        if self.current.is_full() || self.offset == self.length {
            if let Some(page) = self.current.quote() { self.pages[self.count as usize] = page.bytes as u16; self.count += 1; }
            if self.offset == self.length { self.complete = true; }
            else if self.count == 256 { self.unavailable = true; self.complete = true; }
            else { self.current = FragmentQuoteCursor::new(self.operation, self.generation, self.count as u8, 4096); }
            return RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) };
        }
        let Some(page) = source.retained_bytes().contiguous_at(self.offset) else { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; };
        let scalar = size_of::<FragmentQuoteCursor>() + 2 * size_of::<usize>() + 2 * size_of::<u16>() + 2 * size_of::<bool>();
        let allowed = page.len().min(self.length - self.offset).min(64).min(usize::try_from(fuel).unwrap_or(usize::MAX)).min(grant.maximum_copy_bytes.saturating_sub(scalar));
        if allowed == 0 { return none(); }
        let advance = self.current.advance(page[..allowed].iter().copied(), allowed);
        self.offset += advance.accepted;
        RetainedWorkOutcome { work: advance.examined as u128, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: scalar + advance.examined, ..Default::default() })) }
    }
    /// 🪟️ Lends exact lengths only after a fully covered plan has completed.
    pub fn pages(&self) -> Option<&[u16]> { (self.complete && !self.unavailable && !self.closing).then(|| &self.pages[..self.count as usize]) }
    /// 🪟️ Lends the stable empty plan used for unavailable coverage.
    pub(crate) fn empty_pages(&self) -> &[u16] { &self.pages[..0] }
    /// 🚫️ Distinguishes a completed overflow from an incomplete plan.
    pub fn unavailable(&self) -> bool { self.complete && self.unavailable && !self.closing }
    /// 📏️ Quotes the next inline plan retirement turn.
    pub fn retirement_demands(&self) -> RetirementDemand { if self.terminal_is_empty() { RetirementDemand::default() } else { RetirementDemand { copy_bytes: size_of::<u16>() * 2 + size_of::<bool>(), depth: 1, ..Default::default() } } }
    /// ♻️ Returns one bounded inline plan turn after delivery or abort.
    pub fn close_step(&mut self, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<RetainedCloneStep> {
        if self.terminal_is_empty() { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) }; }
        let copy = self.retirement_demands().copy_bytes;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || fuel == 0 { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) }; }
        self.closing = true;
        if self.close_cursor < self.count { self.pages[self.close_cursor as usize] = 0; self.close_cursor += 1; }
        RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })) }
    }
    /// 🏁️ Confirms every admitted boundary has been retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.close_cursor == self.count }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_boundaries_match_independent_fixture_at_small_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let case = &fixture["plans"][0];
        let input = vec![case["byte"].as_u64().unwrap() as u8; case["count"].as_u64().unwrap() as usize];
        let bytes = WitnessBytes::try_from_slice(&input).unwrap();
        let mut plan = WitnessPagePlan::new(&bytes, case["operationId"].as_str().unwrap().parse().unwrap(), case["generation"].as_str().unwrap().parse().unwrap()).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        assert_eq!(plan.advance(&bytes, grant, 0).work, 0);
        for _ in 0..10000 { if plan.pages().is_some() || plan.unavailable() { break; } assert!(plan.advance(&bytes, grant, 7).result.is_ok()); }
        let expected: Vec<u16> = case["pages"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u16).collect();
        assert_eq!(plan.pages(), Some(expected.as_slice()));
        let overflow = &fixture["overflow"];
        let large = WitnessBytes::try_from_slice(&vec![overflow["byte"].as_u64().unwrap() as u8; overflow["count"].as_u64().unwrap() as usize]).unwrap();
        let mut denied = WitnessPagePlan::new(&large, u64::MAX, u64::MAX).unwrap();
        for _ in 0..10000 { if denied.unavailable() { break; } assert!(denied.advance(&large, grant, 64).result.is_ok()); }
        assert_eq!(overflow["coverage"].as_str().unwrap(), "unavailable");
        assert!(denied.unavailable());
        assert!(denied.pages().is_none());
        assert_eq!(denied.offset, overflow["coveredBytes"].as_u64().unwrap() as usize);
        assert_eq!(denied.close_step(grant, 0).work, 0);
        while !denied.terminal_is_empty() { assert!(denied.close_step(grant, 1).result.is_ok()); }
        assert!(denied.pages().is_none());
    }
}
