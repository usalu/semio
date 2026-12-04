//! 🧪 Exercises the actual authored-owner cursor under original Source and Work.
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, native_decoding::{OriginalEffectAuthority, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete}, retained_clone::{OriginalSourceTurnIdentity, RetainedCloneGrant, RetainedCloneRef, RetainedCloneSource}};
use semio_framework_value_clone_source_testing::{FixtureCloseStep, FixtureSourceBirth};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners, OpcTargetMode, diff::{OpcDiff, OpcOwnerInsertion, OpcOwnerRow, OpcOwnersDelta}};
use semio_s_artifact_stdio_zip_opc_owner_retained::{relationship_owner_clone_stage::OwnerCloneStage, relationship_owner_preflight::OpcRelationshipOwnerPreflight};

struct Context<'a> {
    diff: RetainedCloneRef<'a, OpcDiff>,
    before: RetainedCloneRef<'a, OpcRelationshipOwners>,
    scan: &'a OpcRelationshipOwnerPreflight,
    turn: OriginalSourceTurnIdentity,
    closing: bool,
}
struct Producer { stage: OwnerCloneStage }
impl OriginalEffectProducer for Producer {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'turn, 'source> = Context<'turn> where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &Self::Context<'turn, 'source>) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, context: &Self::Context<'turn, 'source>) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { Some(context.turn) }
    fn receive<'reply, 'turn, 'source>(&mut self, context: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn {
        if context.closing { self.stage.close_into(None, 4096, effect, reply, false) }
        else { self.stage.advance_into(context.scan, context.diff, context.before, 4096, 4096, effect, reply, false) }
    }
    fn recover<'reply, 'turn, 'source>(&mut self, context: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn {
        if context.closing { self.stage.close_into(None, 4096, effect, reply, true) }
        else { self.stage.advance_into(context.scan, context.diff, context.before, 4096, 4096, effect, reply, true) }
    }
}

fn grant(demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
}

#[test]
fn original_owner_clone_keeps_real_source_and_reply_custody() {
    let projection = semio_s_artifact_stdio_zip_opc_owner_retained::relationship_owner_authored::authored_owner_quote::<OpcDiff>().unwrap().0;
    let birth = semio_s_artifact_stdio_zip_opc_owner_retained::relationship_owner_clone::OpcAuthoredOwnerClone::birth_demand();
    let retirement = semio_s_artifact_stdio_zip_opc_owner_retained::relationship_owner_clone::OpcAuthoredOwnerClone::retire_demand();
    assert!(std::mem::size_of::<Option<OwnerCloneStage>>() <= 4096);
    assert!(projection.copy_bytes + birth.copy_bytes <= 4096);
    assert!(retirement.copy_bytes <= 4096);
    let owner = OpcOwnerRow { owner: "owner".into(), relationships: vec![OpcRelationship { id: "rId1".into(), rel_type: "urn:test".into(), target: "target".into(), target_mode: OpcTargetMode::Internal }] };
    let mut delta = OpcOwnersDelta::default();
    delta.inserted.push(OpcOwnerInsertion { index: 0, row: owner });
    let diff = OpcDiff { relationships: Some(delta), ..Default::default() };
    let mut source = RetainedCloneSource::<OpcDiff>::from_owner(diff);
    let mut before = RetainedCloneSource::<OpcRelationshipOwners>::from_owner(OpcRelationshipOwners::new());
    let mut scan = None;
    for _ in 0..4096 {
        if scan.as_ref().is_some_and(OpcRelationshipOwnerPreflight::ready) { break; }
        source.with_bank(|original, bank| {
            let demand = scan.as_ref().map_or_else(OpcRelationshipOwnerPreflight::birth_demand, |s| s.quote(32).0);
            let work = scan.as_ref().map_or(1, |s| s.quote(32).1);
            let issued = grant(demand);
            let ((poll, _), heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| bank.run_with_source(issued, work, |effect, _| {
                let start = effect.performed_work();
                let result = if let Some(scan) = &mut scan {
                    scan.advance(original, before.borrow(), 32, effect).result
                } else {
                    let result = OpcRelationshipOwnerPreflight::begin(original, before.borrow(), effect).result;
                    result.map(|value| {
                        scan = value;
                        RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
                    })
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - start })
            }));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("preflight pending"); };
            let step = turn.result.unwrap();
            assert_ne!(bank.take_admitted(), Some(false));
            bank.post(step.progress(), issued, heap);
        }).unwrap();
    }
    let scan = scan.expect("preflight admitted");
    assert!(scan.ready());
    let mut authority = OriginalEffectAuthority::new(Producer { stage: OwnerCloneStage::new(0) });
    let mut closing = false;
    let mut action = None;
    let mut answer = None;
    let mut pending_heap = (0usize, 0usize);
    for _ in 0..10000 {
        if !closing && authority.inspect(|producer| producer.stage.ready()) {
            assert!(authority.inspect(|producer| producer.stage.staged_row().is_some_and(|row| {
                row.owner == "owner" && row.relationships.len() == 1 && row.relationships[0].id == "rId1"
                    && row.relationships[0].rel_type == "urn:test" && row.relationships[0].target == "target"
                    && row.relationships[0].target_mode == OpcTargetMode::Internal
            })));
            closing = true;
        }
        if closing && authority.inspect(|producer| producer.stage.empty()) { break; }
        assert!(!closing || !authority.inspect(|producer| producer.stage.requires_original_control()), "native original close loan required");
        let (demand, work) = if closing { authority.inspect(|producer| producer.stage.close_quote(4096)).unwrap() }
            else { authority.inspect(|producer| producer.stage.quote(source.borrow(), 4096, 4096)).unwrap() };
        let issued = grant(demand);
        source.with_bank(|original, bank| {
            let ((poll, _), heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| bank.run_with_source(issued, work, |effect, witness| {
                let start = effect.performed_work();
                let mut context = Context { diff: original, before: before.borrow(), scan: &scan, turn: witness.identity(), closing };
                let done = authority.drive(&mut context, effect, &mut action).unwrap();
                let work = effect.performed_work() - start;
                if done { RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok::<_, ValueError>(()), work }) } else { RetainedWorkPoll::Pending { work } }
            }));
            pending_heap.0 = pending_heap.0.checked_add(heap.0).unwrap();
            pending_heap.1 = pending_heap.1.checked_add(heap.1).unwrap();
            if let RetainedWorkPoll::Complete(turn) = poll {
                turn.result.unwrap();
                assert!(action.as_mut().unwrap().transfer_reply(&mut answer).unwrap());
                authority.finish(&mut action).unwrap();
                let step = answer.take().unwrap().unwrap();
                assert_ne!(bank.take_admitted(), Some(false));
                bank.post(step.progress(), issued, pending_heap);
                pending_heap = (0, 0);
            }
        }).unwrap();
    }
    assert!(closing && authority.inspect(|producer| producer.stage.empty()));
    drop(authority.into_producer().ok().expect("authority idle"));
    for _ in 0..10000 {
        if source.terminal_is_empty() { break; }
        assert!(!matches!(source.close_once().unwrap(), FixtureCloseStep::Denied | FixtureCloseStep::Blocked));
    }
    assert!(source.terminal_is_empty());
    for _ in 0..10000 {
        if before.terminal_is_empty() { break; }
        assert!(!matches!(before.close_once().unwrap(), FixtureCloseStep::Denied | FixtureCloseStep::Blocked));
    }
    assert!(before.terminal_is_empty());
}
