//! 🧪️ Original one-item owners close under their selected finite Work.
use super::*;
use semio_framework_value::native_encoding::{OriginalSourceTurnIdentity, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient};

struct Work;
impl OriginalWorkRecipient for Work {
    type Context<'turn, 'source> = u64 where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &u64) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, _: &u64) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
    fn admits<'reply, 'turn, 'source>(&mut self, budget: &mut u64, quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= *budget))) }
    fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
}

#[test]
fn original_mutation_and_captured_factories_close_with_selected_work() {
    let mutations: Arc<dyn ArtifactOwnedValueRetirementFactory<String>> = Arc::new(semio_framework_value::OwnedValueRetirementFactory::<String>::default());
    let snapshots: Arc<dyn SnapshotRetirementFactory<String>> = Arc::new(semio_framework_value::SharedValueRetirementFactory::<String>::default());
    let mut owner = OneItemOwners::<String, String>::detached("original GIS mutation".into(), Arc::clone(&mutations), Arc::clone(&snapshots));
    owner.begin_close();
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeEncodeControl::new_retained(&mut observer);
    let mut work = OriginalWorkAuthority::new(Work);
    for _ in 0..1024 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.close_demands(4096).unwrap();
        let selected = owner.next_close_work(4096).unwrap();
        assert!(selected > 0);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        let mut denied = 0;
        assert!(work.with_loan(&mut denied, |loan| native.with_work_recipient(loan, |native| native.with_effect(grant, selected, |_, effect| owner.close_step(effect)))).unwrap().unwrap().is_none());
        assert!(!owner.terminal_is_empty());
        let mut budget = selected;
        let poll = work.with_loan(&mut budget, |loan| native.with_work_recipient(loan, |native| native.with_effect(grant, selected, |_, effect| owner.close_step(effect)))).unwrap().unwrap().unwrap();
        if let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll { assert!(turn.result.unwrap().progress().fits(grant)); }
    }
    assert!(owner.terminal_is_empty());
}
