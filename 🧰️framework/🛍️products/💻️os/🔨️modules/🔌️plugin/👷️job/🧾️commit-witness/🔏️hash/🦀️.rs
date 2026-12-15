//! 🔏️ Bounded incremental hashing of frozen provisional witness bytes.
use semio_framework_hash::Sha256;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::paged::PagedBytes;
use std::mem::size_of;

pub type WitnessBytes = PagedBytes<{ isize::MAX as usize }>;

/// 🪪️ Retains only a hasher and the exact frozen source position.
pub struct WitnessHash { source: usize, length: usize, offset: usize, hash: Option<Sha256>, digest: Option<[u8; 32]>, hex: [u8; 64], hex_offset: usize, closed: bool }
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "witness hash source changed or lost its frozen page") }
impl WitnessHash {
    /// 🌱️ Binds to an immutable complete source before its group decision.
    pub fn new(source: &WitnessBytes) -> Option<Self> {
        (source.len() <= 1_024_000).then(|| Self { source: source as *const WitnessBytes as usize, length: source.len(), offset: 0, hash: Some(Sha256::new()), digest: None, hex: [0; 64], hex_offset: 0, closed: false })
    }
    /// 📏️ Quotes the next bounded source or finalization turn.
    pub fn demands(&self, body: usize) -> RetirementDemand {
        if self.closed || self.hex_offset == 64 { return RetirementDemand::default(); }
        let copy_bytes = if self.digest.is_some() { (64 - self.hex_offset).min(body.saturating_sub(size_of::<usize>())) + size_of::<usize>() } else if self.offset < self.length { (self.length - self.offset).min(64).min(body.saturating_sub(size_of::<usize>())) + size_of::<usize>() } else { size_of::<Sha256>() + size_of::<Option<Sha256>>() + size_of::<Option<[u8; 32]>>() };
        RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
    }
    /// 🧮️ Reports computational work for the quoted turn.
    pub fn work_demand(&self, body: usize) -> u64 { if self.closed || self.hex_offset == 64 { 0 } else if self.digest.is_some() { (64 - self.hex_offset).min(body.saturating_sub(size_of::<usize>())) as u64 } else if self.offset < self.length { (self.length - self.offset).min(64).min(body.saturating_sub(size_of::<usize>())) as u64 } else { 2 } }
    /// 🧱️ Advances only under the original byte, depth, item and work grants.
    pub fn advance(&mut self, source: &WitnessBytes, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<RetainedCloneStep> {
        let none = || RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) };
        if self.closed { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; }
        if self.source != source as *const WitnessBytes as usize || self.length != source.len() { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; }
        if self.hex_offset == 64 { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) }; }
        let body = if self.offset < self.length || self.digest.is_some() { grant.maximum_copy_bytes.min(usize::try_from(fuel).unwrap_or(usize::MAX).saturating_add(size_of::<usize>())) } else { grant.maximum_copy_bytes };
        let demand = self.demands(body);
        let work = self.work_demand(body);
        if work == 0 { return none(); }
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || fuel < work { return none(); }
        if let Some(digest) = self.digest.as_ref() {
            let count = work as usize;
            for index in self.hex_offset..self.hex_offset + count { let byte = digest[index / 2]; let nibble = if index % 2 == 0 { byte >> 4 } else { byte & 15 }; self.hex[index] = b"0123456789abcdef"[usize::from(nibble)]; }
            self.hex_offset += count;
            return RetainedWorkOutcome { work: u128::from(work), result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: count + size_of::<usize>(), ..Default::default() })) };
        }
        if self.offset < self.length {
            let Some(page) = source.retained_bytes().contiguous_at(self.offset) else { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; };
            let count = page.len().min(self.length - self.offset).min(work as usize);
            if count == 0 { return RetainedWorkOutcome { work: 0, result: Err(invalid()) }; }
            self.hash.as_mut().expect("unfinalized hash").update(&page[..count]);
            self.offset += count;
            return RetainedWorkOutcome { work: count as u128, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: count + size_of::<usize>(), ..Default::default() })) };
        }
        self.digest = Some(self.hash.take().expect("unfinalized hash").finalize());
        RetainedWorkOutcome { work: u128::from(work), result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
    }
    /// 🪟️ Lends only a completed provisional digest; publication still requires commit.
    pub fn provisional_digest(&self) -> Option<[u8; 32]> { if self.closed || self.hex_offset != 64 { None } else { self.digest } }
    /// 🔤️ Lends the bounded canonical digest text.
    pub fn provisional_hex(&self) -> Option<&str> { self.provisional_digest()?; Some(std::str::from_utf8(&self.hex).expect("hex digits are UTF-8")) }
    /// 📏️ Quotes the inline hash retirement turn.
    pub fn retirement_demands(&self) -> RetirementDemand { if self.closed { RetirementDemand::default() } else { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } } }
    /// ♻️ Returns the inline hash state only under its exact paid close grant.
    pub fn close_step(&mut self, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<RetainedCloneStep> {
        if self.closed { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) }; }
        let copy = self.retirement_demands().copy_bytes;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || fuel == 0 { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) }; }
        self.hash = None; self.digest = None; self.hex = [0; 64]; self.hex_offset = 0; self.source = 0; self.length = 0; self.offset = 0; self.closed = true;
        RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })) }
    }
    /// 🏁️ Confirms the inline hash state has been explicitly retired.
    pub fn terminal_is_empty(&self) -> bool { self.closed }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_hash_matches_independent_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let input: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
            let bytes = WitnessBytes::try_from_slice(&input).unwrap();
            let mut hash = WitnessHash::new(&bytes).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
            assert_eq!(hash.advance(&bytes, grant, 0).work, 0);
            while hash.provisional_digest().is_none() { assert!(hash.advance(&bytes, grant, 4096).result.is_ok()); }
            let text: String = hash.provisional_digest().unwrap().iter().map(|byte| format!("{byte:02x}")).collect();
            assert_eq!(text, case["sha256"].as_str().unwrap());
            assert_eq!(hash.provisional_hex(), case["sha256"].as_str());
            assert_eq!(hash.close_step(grant, 0).work, 0);
            assert!(!hash.terminal_is_empty());
            assert!(hash.close_step(grant, 1).result.is_ok());
            assert!(hash.terminal_is_empty());
        }
    }
}
