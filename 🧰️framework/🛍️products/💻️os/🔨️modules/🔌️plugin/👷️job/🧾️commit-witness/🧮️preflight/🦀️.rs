//! 🧮️ Paid source-bound witness page and digest preparation before group commit.
use crate::commit_witness_hash::WitnessHash;
use crate::commit_witness_delivery::{WitnessDeliveryCursor, WitnessNextPage, WitnessPageToken, WitnessTerminalOutcome};
use crate::commit_witness_quote::plan::{WitnessBytes, WitnessPagePlan};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand};

/// 🪪️ Owns exact page boundaries and the provisional hash for one frozen source.
pub struct WitnessPreflight { plan: WitnessPagePlan, hash: WitnessHash, operation: u64, generation: u64, force_unavailable: bool, delivery: Option<WitnessDeliveryCursor> }
impl WitnessPreflight {
    /// 🌱️ Binds both owners to the same frozen witness and immutable birth identity.
    pub fn new(source: &WitnessBytes, operation: u64, generation: u64, force_unavailable: bool) -> Option<Self> { Some(Self { plan: WitnessPagePlan::new(source, operation, generation)?, hash: WitnessHash::new(source)?, operation, generation, force_unavailable, delivery: None }) }
    /// 🚦️ Reports a complete bounded plan or explicit unavailable coverage.
    pub fn ready(&self) -> bool { self.force_unavailable || self.plan.unavailable() || (self.plan.pages().is_some() && self.hash.provisional_digest().is_some()) }
    /// 🛑️ Reports that no complete witness fits the fragment limit.
    pub fn unavailable(&self) -> bool { self.force_unavailable || self.plan.unavailable() }
    /// 🪟️ Lends only a full page plan.
    pub fn pages(&self) -> Option<&[u16]> { if self.unavailable() { None } else { self.plan.pages() } }
    /// 🔏️ Lends a provisional digest; the parent must separately prove commit.
    pub fn digest(&self) -> Option<[u8; 32]> { if self.ready() && !self.unavailable() { self.hash.provisional_digest() } else { None } }
    /// 🔤️ Lends the canonical provisional digest text.
    pub fn digest_hex(&self) -> Option<&str> { if self.ready() && !self.unavailable() { self.hash.provisional_hex() } else { None } }
    /// 🧱️ Advances one original bounded turn without replaying prior work.
    pub fn advance(&mut self, source: &WitnessBytes, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<RetainedCloneStep> {
        if self.ready() { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) }; }
        if self.plan.pages().is_none() && !self.plan.unavailable() { return self.plan.advance(source, grant, fuel); }
        self.hash.advance(source, grant, fuel)
    }
    /// 📏️ Quotes the original delivery cursor admission.
    pub fn delivery_birth_demands() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<WitnessDeliveryCursor>>(), depth: 1, ..Default::default() } }
    /// 📏️ Lends the original delivery admission quote.
    pub fn delivery_admission_demands(&self) -> RetirementDemand { Self::delivery_birth_demands() }
    /// ⛽️ Quotes one admission of already validated frozen boundaries.
    pub fn delivery_admission_work(&self) -> u64 { 1 }
    /// 🚦️ Reports whether a live delivery owner was admitted.
    pub fn delivery_started(&self) -> bool { self.delivery.is_some() }
    fn delivery_pages(&self) -> &[u16] { if self.unavailable() { self.plan.empty_pages() } else { self.plan.pages().unwrap_or_else(||self.plan.empty_pages()) } }
    /// 🎟️ Creates the exact operation-owned delivery cursor under an admitted inline-frame grant.
    pub fn begin_delivery(&mut self, receiver: u32, grant: RetainedCloneGrant) -> bool {
        if !self.ready() || self.delivery.is_some() { return false; }
        let copy = Self::delivery_birth_demands().copy_bytes;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy { return false; }
        let pages = self.delivery_pages();
        let cursor = WitnessDeliveryCursor::from_validated(receiver, self.operation, self.generation, pages);
        self.delivery = Some(cursor); true
    }
    /// 🔭️ Lends the next exact planned page.
    pub fn next_delivery(&self) -> Result<Option<WitnessNextPage>, semio_framework_value::ValueError> { match self.delivery.as_ref() { Some(owner) => owner.next(self.delivery_pages()), None => Ok(None) } }
    /// 📏️ Quotes exact token reservation.
    pub fn delivery_reservation_demands(&self) -> RetirementDemand { self.delivery.as_ref().map_or(Default::default(), |owner| owner.reservation_demands()) }
    /// 🎟️ Reserves the exact page token before the page is encoded.
    pub fn reserve_delivery(&mut self, token: WitnessPageToken, terminal: Option<WitnessTerminalOutcome>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, semio_framework_value::ValueError> {
        let pages = if self.force_unavailable || self.plan.unavailable() { self.plan.empty_pages() } else { self.plan.pages().unwrap_or_else(||self.plan.empty_pages()) };
        self.delivery.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("witness delivery has no original owner"))?.reserve(pages, token, terminal, grant)
    }
    /// ✅️ Records the exact authenticated page token only.
    pub fn acknowledge_delivery(&mut self, token: WitnessPageToken) -> bool { self.delivery.as_mut().is_some_and(|owner| owner.acknowledge(token)) }
    /// 📏️ Quotes exact receipt admission under the existing delivery owner.
    pub fn delivery_receipt_admission_demands(&self) -> RetirementDemand { self.delivery.as_ref().map_or(Default::default(), |owner| owner.receipt_admission_demands()) }
    /// 🎟️ Reserves the exact page and admission birth before its mounted ACK is applied.
    pub fn request_delivery_receipt(&mut self, token: WitnessPageToken, birth: u64, request_id: u64, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, semio_framework_value::ValueError> {
        self.delivery.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("witness delivery has no original owner"))?.request_receipt(token, birth, request_id, grant)
    }
    /// 🔎️ Borrows only an exact receipt and its settlement state.
    pub fn delivery_receipt_settled(&self, token: WitnessPageToken, birth: u64, request_id: u64) -> Option<bool> { self.delivery.as_ref()?.receipt_settled(token, birth, request_id) }
    /// 📏️ Quotes exact settled-receipt retirement.
    pub fn delivery_receipt_retirement_demands(&self) -> RetirementDemand { self.delivery.as_ref().map_or(Default::default(), |owner| owner.receipt_retirement_demands()) }
    /// ♻️ Releases one exact settled receipt under a funded grant.
    pub fn retire_delivery_receipt(&mut self, token: WitnessPageToken, birth: u64, request_id: u64, grant: RetainedCloneGrant) -> RetainedCloneStep {
        self.delivery.as_mut().map_or(RetainedCloneStep::Progress(Default::default()), |owner| owner.retire_receipt(token, birth, request_id, grant))
    }
    /// 🏁️ Lends the immutable terminal decision once reserved.
    pub fn delivery_terminal_decision(&self) -> Option<WitnessTerminalOutcome> { self.delivery.as_ref()?.terminal_decision() }
    /// 🧾️ Reports an acknowledgement awaiting paid settlement.
    pub fn delivery_ack_pending(&self) -> bool { self.delivery.as_ref().is_some_and(|owner| owner.acknowledgement_pending()) }
    /// 📏️ Quotes the acknowledged page settlement.
    pub fn delivery_settlement_demands(&self) -> RetirementDemand { self.delivery.as_ref().map_or(Default::default(), |owner| owner.settlement_demands()) }
    /// 🪜️ Advances only after the acknowledged backing has been retired.
    pub fn settle_delivery(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, semio_framework_value::ValueError> {
        let pages = if self.force_unavailable || self.plan.unavailable() { self.plan.empty_pages() } else { self.plan.pages().unwrap_or_else(||self.plan.empty_pages()) };
        self.delivery.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("witness delivery has no original owner"))?.settle(pages, grant)
    }
    /// 🛑️ Reports that the receiver has abandoned delivery.
    pub fn delivery_abandoned(&self) -> bool { self.delivery.as_ref().is_some_and(|owner| owner.terminal_is_empty()) }
    /// 📏️ Quotes invalidation of the exact delivery owner.
    pub fn delivery_abandon_demands(&self) -> RetirementDemand { self.delivery.as_ref().map_or(Default::default(), |owner| owner.retirement_demands()) }
    /// ♻️ Invalidates outstanding delivery ACK authority without discarding the committed bytes.
    pub fn abandon_delivery(&mut self, completed: bool, grant: RetainedCloneGrant) -> RetainedCloneStep { self.delivery.as_mut().map_or(RetainedCloneStep::Complete(Default::default()), |owner| owner.abandon(completed, grant)) }
    /// 📏️ Quotes the next abort or terminal retirement turn.
    pub fn retirement_demands(&self) -> RetirementDemand { if let Some(owner)=self.delivery.as_ref() { if owner.terminal_is_empty() { RetirementDemand { copy_bytes: std::mem::size_of::<Option<WitnessDeliveryCursor>>(), depth: 1, ..Default::default() } } else { owner.retirement_demands() } } else if !self.plan.terminal_is_empty() { self.plan.retirement_demands() } else { self.hash.retirement_demands() } }
    /// ♻️ Returns a bounded plan boundary or hash state.
    pub fn close_step(&mut self, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<RetainedCloneStep> { if let Some(owner)=self.delivery.as_mut() { if owner.terminal_is_empty() { let copy=std::mem::size_of::<Option<WitnessDeliveryCursor>>(); if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || fuel == 0 { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) }; } self.delivery=None; return RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })) }; } if fuel == 0 { return RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) }; } let step=owner.close_step(grant); return RetainedWorkOutcome { work: if step.progress().copied_items != 0 { 1 } else { 0 }, result: Ok(step) }; } if !self.plan.terminal_is_empty() { self.plan.close_step(grant, fuel) } else { self.hash.close_step(grant, fuel) } }
    /// 🏁️ Confirms the full original inline frame is retired.
    pub fn terminal_is_empty(&self) -> bool { self.delivery.is_none() && self.plan.terminal_is_empty() && self.hash.terminal_is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planned_fragment_and_terminal_keep_exact_owner_across_small_turns() {
        let source = WitnessBytes::try_from_slice(&[0, 9, 10, 99, 100, 255]).unwrap();
        let mut owner = WitnessPreflight::new(&source, 42, 9, false).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        for _ in 0..1024 { if owner.ready() { break; } assert!(owner.advance(&source, grant, 7).result.is_ok()); }
        assert_eq!(owner.pages(), Some(&[6][..]));
        assert_eq!(owner.digest_hex(), Some("ec1c0771686f073e5a17644ae0b37bf32dfc2af4730fa55455ef083a98ad49cb"));
        assert!(owner.begin_delivery(7, grant));
        let mut token = WitnessPageToken { receiver: 7, operation: 42, generation: 12, sequence: 0, attempt: 1 };
        assert_eq!(owner.next_delivery().unwrap(), Some(WitnessNextPage::Fragment { index: 0, offset: 0, length: 6 }));
        assert!(matches!(owner.reserve_delivery(token, None, grant).unwrap(), RetainedCloneStep::Complete(_)));
        assert!(!owner.acknowledge_delivery(WitnessPageToken { generation: 9, ..token }));
        assert!(owner.acknowledge_delivery(token));
        assert!(matches!(owner.settle_delivery(grant).unwrap(), RetainedCloneStep::Complete(_)));
        token.sequence += 1;
        assert_eq!(owner.next_delivery().unwrap(), Some(WitnessNextPage::Terminal));
        assert!(matches!(owner.reserve_delivery(token, Some(WitnessTerminalOutcome::Complete), grant).unwrap(), RetainedCloneStep::Complete(_)));
        assert!(owner.acknowledge_delivery(token));
        assert!(matches!(owner.settle_delivery(grant).unwrap(), RetainedCloneStep::Complete(_)));
        assert_eq!(owner.delivery_terminal_decision(), Some(WitnessTerminalOutcome::Complete));
        for _ in 0..1024 { if owner.terminal_is_empty() { break; } assert!(owner.close_step(grant, 4096).result.is_ok()); }
        assert!(owner.terminal_is_empty());
    }
    #[test]
    fn unavailable_uses_stable_empty_plan_and_closes_exact_ack() {
        let source = WitnessBytes::try_from_slice(&[1, 2, 3]).unwrap();
        let mut owner = WitnessPreflight::new(&source, 42, 9, true).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        assert!(owner.ready() && owner.unavailable());
        assert!(owner.begin_delivery(7, grant));
        assert_eq!(owner.next_delivery().unwrap(), Some(WitnessNextPage::Terminal));
        let token = WitnessPageToken { receiver: 7, operation: 42, generation: 12, sequence: 0, attempt: 1 };
        assert!(matches!(owner.reserve_delivery(token, Some(WitnessTerminalOutcome::Cancelled), grant).unwrap(), RetainedCloneStep::Complete(_)));
        assert!(owner.acknowledge_delivery(token));
        assert!(matches!(owner.settle_delivery(grant).unwrap(), RetainedCloneStep::Complete(_)));
        assert_eq!(owner.delivery_terminal_decision(), Some(WitnessTerminalOutcome::Cancelled));
        for _ in 0..1024 { if owner.terminal_is_empty() { break; } assert!(owner.close_step(grant, 4096).result.is_ok()); }
        assert!(owner.terminal_is_empty());
    }
}
