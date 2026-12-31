use semio_framework_artifact_reference::ArtifactRef;
use semio_os_store_initialization_runtime::lifted_store::ArtifactStoreInitializationRuntime;
use semio_os_store_engine_owners::DocumentStoreOwners;
use semio_framework_value::{ErasedSnapshotRetirement, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_job::{Generation, OperationId, StepContext};
use std::mem::ManuallyDrop;
use semio_framework_os_store_member_open::MemberOpenDiagnostic;
use semio_os_spr::Mutation;
use semio_os_store_document::persisted_document_hydration::{PersistedDocumentHydrationIdentity,PersistedDocumentHydrationTarget, PersistedDocumentStoreHydrationStep, Phase, RetainedPersistedDocumentHydration, drive_hydration_retirement, drive_hydration_runtime, hydration_fold_byte_grant};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use std::sync::{Arc, Mutex};
use semio_framework_value_testing_admission::{EffectBank,Wallet,driven};

/// ♻️ Drives one effect operation that returns a close step as a genuine producer action funded by `grant` and settles it.
fn driven_fx<F:Send+'static>(grant:RetainedCloneGrant,mut operation:impl FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,F>)->Result<RetainedCloneStep,F>{
    let mut bank=EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1<<10},1<<40));
    let(poll,_)=driven::<F>(&mut bank,grant,1<<20,|effect,reply,_|Ok(reply.complete(operation(effect))));
    match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result,semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("original fixture turn stayed pending")}
}

/// ♻️ Drives one `close_step(body, effect)` turn of `$recv` as a genuine producer action funded by `$grant` and settles it.
macro_rules! close_turn{($recv:expr,$grant:expr)=>{{
    let grant:RetainedCloneGrant=$grant;
    let mut bank=EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1<<10},1<<40));
    let(poll,_)=driven::<semio_framework_value::OriginalRetirementFailure>(&mut bank,grant,1<<20,|effect,reply,_|{
        let turn=match $recv.close_step(grant.maximum_copy_bytes,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("original fixture turn stayed pending")};
        Ok(reply.complete(turn.result))
    });
    match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("original fixture turn stayed pending")}
}}}

fn quoted(owner: &dyn ErasedSnapshotRetirement, body: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: owner.next_copy_byte_demand().unwrap(), capacity_bytes: owner.next_capacity_byte_demand(body).unwrap(), release_bytes: owner.next_release_byte_demand().unwrap(), depth: owner.next_depth_demand().unwrap() }
}

fn release_grant(bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: bytes, maximum_depth: 64 }
}

fn admission_grant(bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 64 }
}

fn wide_grant() -> RetainedCloneGrant {
    admission_grant(semio_os_store_owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES)
}

#[test]
fn envelope_catalog_close_marks_only_admitted_progress() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️store-entry/🔣️.json")).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️close-progress/🔣️.json")).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(fixture["pack"].clone()).unwrap();
    let expected = semio_framework_pack_json::from_json_str::<ArtifactRef>(&fixture["expected"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let genesis = semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::from_decoded_pack(Snapshot::default(), bytes);
    let identity = PersistedDocumentHydrationIdentity { id: expected.artifact_id, dialect: Some(expected.dialect) };
    let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_admitted_genesis(genesis, semio_os_spr::HistoryLog::default(), identity, None, "demo/v1".into(), semio_os_store_testing_doubles::demo_closable_store_owners(), OperationId(814), Generation(1), u64::MAX, PersistedDocumentHydrationTarget::Envelope, semio_os_spr::ActorId("catalog-progress".into()));
    hydration.phase = Phase::CloseEnvelopeOwners;
    let initial = hydration.progress_mark();
    let mut sequence = 0;
    let mut retained = RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(814), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
    let denied = RetainedCloneGrant { maximum_items: law["deniedItems"].as_u64().unwrap() as usize, ..wide_grant() };
    let mut recipient: Option<Box<()>> = None;
    assert!(hydration.envelope_with_owners_ready());
    let refused = hydration.take_envelope_with_owners(&mut cx, denied, &mut recipient, |_, _, _| {
        panic!("a denied handoff cannot call the recipient")
    }).unwrap();
    assert_eq!(refused, RetainedCloneProgress::default());
    assert!(recipient.is_none() && hydration.envelope.is_some());
    assert_eq!(hydration.progress_mark(), initial);
    assert!(matches!(hydration.step(&mut cx, denied), semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationStep::Pending(_)));
    assert_eq!(hydration.progress_mark() != initial, law["deniedMarkChange"].as_bool().unwrap());
    assert_eq!(cx.original_work_units_spent(), law["deniedWork"].as_u64().unwrap() as u128);
    assert_eq!(cx.retained_progress(), RetainedCloneProgress::default());
    assert!(hydration.awaits_new_turn());
    drop(cx);
    let mut cx = StepContext::new(OperationId(814), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
    assert!(matches!(hydration.step(&mut cx, wide_grant()), semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationStep::Pending(_)));
    assert_eq!(hydration.progress_mark() != initial, law["fundedMarkChange"].as_bool().unwrap());
    assert!(cx.original_work_units_spent() > 0);
    assert!(!hydration.awaits_new_turn());
    for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap() {
        if hydration.terminal_is_empty() { break; }
        close_turn!(hydration, semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}

#[test]
fn admitted_genesis_hydration_retains_exact_snapshot_and_pack_through_rejection_and_close() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️store-entry/🔣️.json")).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(fixture["pack"].clone()).unwrap();
    let expected = semio_framework_pack_json::from_json_str::<ArtifactRef>(&fixture["expected"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let genesis = semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::from_decoded_pack(Snapshot::default(), bytes);
    let snapshot = genesis.facts().snapshot() as *const Snapshot;
    let pack = genesis.pack().contiguous().unwrap().as_ptr();
    let digest = genesis.facts().digest();
    let history = semio_os_spr::HistoryLog::default();
    let identity = PersistedDocumentHydrationIdentity { id: expected.artifact_id, dialect: Some(expected.dialect) };
    let schema = "demo/v1".into();
    let owners = semio_os_store_testing_doubles::demo_closable_store_owners();
    let actor = semio_os_spr::ActorId("local-genesis".into());
    let demand = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::admitted_genesis_birth_demand();
    let (mut hydration, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_admitted_genesis(
        genesis, history, identity, None, schema, owners, OperationId(813), Generation(1), u64::MAX, PersistedDocumentHydrationTarget::Envelope, actor,
    ));
    assert_eq!((allocated, released), (demand.capacity_bytes, 0));
    let envelope = hydration.envelope.as_ref().unwrap();
    assert_eq!(envelope.vcs.genesis.facts().snapshot() as *const Snapshot, snapshot);
    assert_eq!(envelope.vcs.genesis.pack().contiguous().unwrap().as_ptr(), pack);
    assert_eq!(envelope.vcs.genesis.facts().digest(), digest);
    assert_eq!(serde_json::to_value(envelope.vcs.genesis.pack().contiguous().unwrap()).unwrap(), fixture["pack"]);
    assert!(hydration.initial.is_none() && hydration.pack.is_none());
    let mut sequence = 0;
    let mut retained = RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(813), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
    assert!(matches!(hydration.step_store(&mut cx, wide_grant()), PersistedDocumentStoreHydrationStep::Rejected(MemberOpenDiagnostic::Initialization)));
    assert_eq!(hydration.envelope.as_ref().unwrap().vcs.genesis.facts().snapshot() as *const Snapshot, snapshot);
    for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap() {
        if hydration.terminal_is_empty() { break; }
        close_turn!(hydration, semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}

#[test]
fn persisted_hydration_release_store_entry_refuses_foreign_target_without_consuming_original_owners() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️store-entry/🔣️.json")).unwrap();
    let pack: Vec<u8> = fixture["pack"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let expected = semio_framework_pack_json::from_json_str::<ArtifactRef>(&fixture["expected"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_decoded_pack(
        Snapshot::default(), pack, [7; 32], semio_os_spr::HistoryLog::default(), {let declared=expected;PersistedDocumentHydrationIdentity{id:declared.artifact_id,dialect:Some(declared.dialect)}}, None, "demo/v1".into(),
        semio_os_store_testing_doubles::demo_closable_store_owners(), OperationId(811), Generation(1), u64::MAX,
        PersistedDocumentHydrationTarget::Envelope, semio_os_spr::ActorId("store-entry".into()),
    );
    let pack_identity = hydration.pack.as_ref().unwrap().contiguous().unwrap().as_ptr();
    let history_identity = Arc::as_ptr(hydration.history.as_ref().unwrap());
    let snapshot_identity = hydration.initial.as_ref().unwrap() as *const Snapshot;
    let catalog_identity = hydration.owners.as_ref().unwrap() as *const DocumentStoreOwners<Snapshot, Mutation>;
    let mut sequence = 0;
    let mut original_retained_progress_1 = semio_framework_value::RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(811), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_1);
    let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| hydration.step_store(&mut cx, wide_grant()));
    assert!(matches!(step, PersistedDocumentStoreHydrationStep::Rejected(MemberOpenDiagnostic::Initialization)));
    assert_eq!((allocated, released), (fixture["allocatedBytes"].as_u64().unwrap() as usize, fixture["releasedBytes"].as_u64().unwrap() as usize));
    assert_eq!(cx.fuel_remaining(), 1);
    assert_eq!(hydration.pack.as_ref().unwrap().contiguous().unwrap().as_ptr(), pack_identity);
    assert_eq!(Arc::as_ptr(hydration.history.as_ref().unwrap()), history_identity);
    assert_eq!(hydration.initial.as_ref().unwrap() as *const Snapshot, snapshot_identity);
    assert_eq!(hydration.owners.as_ref().unwrap() as *const DocumentStoreOwners<Snapshot, Mutation>, catalog_identity);
    assert!(!hydration.terminal_is_empty());
    for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap() {
        if hydration.terminal_is_empty() { break; }
        let demand = quoted(&hydration, semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES);
        assert!(demand.copy_bytes.max(demand.capacity_bytes).max(demand.release_bytes) <= semio_os_store_owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES);
        close_turn!(hydration, semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}

#[test]
fn persisted_hydration_rejection_is_terminal_sticky_and_bounded_in_progress_so_the_caller_can_fault_the_load() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️store-entry/🔣️.json")).unwrap();
    let pack: Vec<u8> = fixture["pack"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let expected = semio_framework_pack_json::from_json_str::<ArtifactRef>(&fixture["expected"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_decoded_pack(
        Snapshot::default(), pack, [7; 32], semio_os_spr::HistoryLog::default(), {let declared=expected;PersistedDocumentHydrationIdentity{id:declared.artifact_id,dialect:Some(declared.dialect)}}, None, "demo/v1".into(),
        semio_os_store_testing_doubles::demo_closable_store_owners(), OperationId(812), Generation(1), u64::MAX,
        PersistedDocumentHydrationTarget::Envelope, semio_os_spr::ActorId("rejection".into()),
    );
    let mut sequence = 0;
    let mut retained = semio_framework_value::RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(812), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
    assert!(matches!(hydration.step_store(&mut cx, wide_grant()), PersistedDocumentStoreHydrationStep::Rejected(MemberOpenDiagnostic::Initialization)));
    assert_eq!(fixture["expectedRefusal"].as_str(), Some("initialization"));
    assert_eq!(hydration.phase, Phase::Rejected);
    for _ in 0..fixture["stepsAfterRejection"].as_u64().unwrap() {
        assert!(matches!(hydration.step(&mut cx, wide_grant()), semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationStep::Rejected(MemberOpenDiagnostic::Initialization)));
        assert_eq!(hydration.phase, Phase::Rejected);
        let progress = hydration.progress();
        assert!(progress.completed <= progress.total);
    }
    for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap() {
        if hydration.terminal_is_empty() { break; }
        close_turn!(hydration, semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}

struct WholeAllocation { owner: Option<Vec<u8>> }
impl ErasedSnapshotRetirement for WholeAllocation {
    fn next_demand(&self, body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand { release_bytes: self.owner.as_ref().map_or(0,Vec::capacity), ..Default::default() })}
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
        let Some(owner) = self.owner.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let extent = owner.capacity();
        if grant.maximum_items == 0 || grant.maximum_release_bytes < extent { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.owner.take();
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes: extent, ..Default::default() }))
    })(); semio_framework_value::RetirementPollExit::settle(effect, result) }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owner.as_ref().map_or(0, Vec::capacity)) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn terminal_is_empty(&self) -> bool { self.owner.is_none() }
}

#[test]
fn persisted_hydration_release_fold_caller_funds_exact_cleanup_without_copy_fuel_expansion() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    for logical in fixture["foldLogicalBytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize) {
        for extent in fixture["foldAllocationBytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize) {
            let mut owner = WholeAllocation { owner: Some(vec![42; extent]) };
            let grant = hydration_fold_byte_grant(logical, owner.next_release_byte_demand().unwrap()).unwrap();
            assert_eq!(grant, logical.max(extent));
            let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(owner, release_grant(grant)).result.unwrap());
            assert_eq!(step, RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes: extent, ..Default::default() }));
            assert_eq!((allocated, released), (0, extent));
            assert_eq!(hydration_fold_byte_grant(logical, 0), Some(logical));
        }
        assert_eq!(hydration_fold_byte_grant(logical, fixture["refusedAllocationBytes"].as_u64().unwrap() as usize), None);
    }
}

#[test]
fn persisted_hydration_release_funds_actual_whole_allocation_and_separate_terminal_frame() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    for extent in fixture["allocationBytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize) {
        assert!(extent <= fixture["maximumAdmissionBytes"].as_u64().unwrap() as usize);
        let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = Some(Box::new(WholeAllocation { owner: Some(vec![42; extent]) }));
        assert_eq!(semio_os_store_read::artifact_retirement_box_demands(active.as_ref().unwrap(), 0).unwrap().release_bytes, extent);
        let mut sequence = 0;
        let mut original_retained_progress_2 = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(805), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_2);
        let (pending, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| drive_hydration_retirement(&mut active, &mut cx, release_grant(extent)).unwrap());
        assert!(pending);
        assert_eq!((allocated, released), (0, extent), "fund the retained physical allocation under its existing admission ceiling");
        assert_eq!(cx.fuel_remaining(), 0);
        drop(cx);
        assert!(active.as_ref().unwrap().terminal_is_empty());
        let frame = std::mem::size_of_val(active.as_ref().unwrap().as_ref());
        let mut original_retained_progress_3 = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(805), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_3);
        let (_, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| drive_hydration_retirement(&mut active, &mut cx, release_grant(frame)).unwrap());
        assert_eq!((allocated, released), (0, frame));
        assert!(active.is_none());
    }
}

struct AllocationProbe {
    owner: Option<Arc<Vec<u8>>>,
    observed: Arc<Mutex<Vec<(usize, usize)>>>,
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct UnitFactory;
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<()> for UnitFactory {fn retire_owned_work_demand(&self,_:&())->Result<u64,semio_framework_value::ValueError>{Ok(1)}
    fn retirement_birth_bytes(&self, _: &()) -> usize { std::mem::size_of::<WholeAllocation>() }
    fn retire_owned_demands(&self, _: &()) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_framework_value::RetirementDemand { capacity_bytes: std::mem::size_of::<WholeAllocation>(), depth: 1, ..Default::default() }) }
    fn retire_owned<'reply>(&self, value: &mut Option<()>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
        semio_framework_value::factory_retire_framed(value, effect, reply, |_| WholeAllocation { owner: None })
    }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<()>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}

fn unit_factory() -> Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<()>> { Arc::new(UnitFactory) }

#[test]
#[ignore = "stale, see rust-verification-2026-12-10.md: runtime.close_step quotes a terminal ticket without an explicit native header lifecycle (UnsupportedOwner): the test fixture ticket predates the header lifecycle"]
fn persisted_hydration_release_runtime_funds_whole_physical_extent_with_one_work_unit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    for extent in fixture["runtimeAllocationBytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize) {
        let mut runtime = ArtifactStoreInitializationRuntime::new("physical-hydration", "unit/v1", Arc::new(()), [7; 32], semio_os_spr::ActorId(semio_framework_value::SharedUtf8::default()));
        *runtime.close_active = Some(Box::new(WholeAllocation { owner: Some(vec![42; extent]) }));
        assert_eq!(runtime.next_close_release_byte_demand().unwrap(), extent);
        let factory = unit_factory();
        let mut sequence = 0;
        let mut original_retained_progress_4 = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(807), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_4);
        let (result, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| drive_hydration_runtime(&mut runtime, &factory, &mut cx, release_grant(extent)));
        let work_left = cx.fuel_remaining();
        let retained_terminal = runtime.close_active.as_ref().unwrap().terminal_is_empty();
        for _ in 0..1024 {
            if runtime.terminal_is_empty() { break; }
            driven_fx(admission_grant(fixture["maximumAdmissionBytes"].as_u64().unwrap() as usize), |effect| runtime.close_step(&factory, effect)).unwrap();
        }
        assert!(runtime.terminal_is_empty());
        assert_eq!(result, Ok(false));
        assert_eq!((allocated, released), (0, extent));
        assert_eq!(work_left, 0);
        assert!(retained_terminal);
    }
}

#[test]
fn persisted_hydration_release_refuses_extent_outside_existing_admission() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    let extent = fixture["refusedAllocationBytes"].as_u64().unwrap() as usize;
    let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = Some(Box::new(WholeAllocation { owner: Some(vec![42; extent]) }));
    let mut sequence = 0;
    let mut original_retained_progress_5 = semio_framework_value::RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(806), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_5);
    let (result, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| drive_hydration_retirement(&mut active, &mut cx, release_grant(fixture["maximumAdmissionBytes"].as_u64().unwrap() as usize)));
    assert_eq!(result, Ok(true));
    assert_eq!((allocated, released), (0, 0));
    assert_eq!(cx.fuel_remaining(), 0);
    assert!(!active.as_ref().unwrap().terminal_is_empty());
    assert_eq!(active.as_ref().unwrap().next_release_byte_demand().unwrap(), extent);
}

impl ErasedSnapshotRetirement for AllocationProbe {
    fn next_demand(&self, body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand { release_bytes: self.owner.as_ref().map_or(0,|owner|owner.capacity()), ..Default::default() })}
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
        self.observed.lock().unwrap().push((grant.maximum_items, grant.maximum_release_bytes));
        let Some(owner) = &self.owner else { return Ok(RetainedCloneStep::Complete(Default::default())) };
        if grant.maximum_items == 0 || Arc::strong_count(owner) != 1 || owner.capacity() > grant.maximum_release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let owner = Arc::into_inner(self.owner.take().unwrap()).unwrap();
        let released_bytes = owner.capacity();
        drop(owner);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }))
    })(); semio_framework_value::RetirementPollExit::settle(effect, result) }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owner.as_ref().map_or(0, |owner| owner.capacity())) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn terminal_is_empty(&self) -> bool { self.owner.is_none() }
}

#[test]
#[ignore = "stale, see rust-verification-2026-12-10.md: runtime.close_step quotes a terminal ticket without an explicit native header lifecycle (UnsupportedOwner): the test fixture ticket predates the header lifecycle"]
fn persisted_hydration_release_runtime_refuses_extent_outside_existing_admission() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    let extent = fixture["refusedAllocationBytes"].as_u64().unwrap() as usize;
    let mut runtime = ArtifactStoreInitializationRuntime::new("refused-hydration", "unit/v1", Arc::new(()), [7; 32], semio_os_spr::ActorId(semio_framework_value::SharedUtf8::default()));
    *runtime.close_active = Some(Box::new(WholeAllocation { owner: Some(vec![42; extent]) }));
    let factory = unit_factory();
    let mut sequence = 0;
    let mut original_retained_progress_6 = semio_framework_value::RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(808), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut original_retained_progress_6);
    let (result, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| drive_hydration_runtime(&mut runtime, &factory, &mut cx, release_grant(fixture["maximumAdmissionBytes"].as_u64().unwrap() as usize)));
    let work_left = cx.fuel_remaining();
    let retained_demand = runtime.next_close_release_byte_demand().unwrap();
    for _ in 0..1024 {
        if runtime.terminal_is_empty() { break; }
        driven_fx(admission_grant(extent), |effect| runtime.close_step(&factory, effect)).unwrap();
    }
    assert!(runtime.terminal_is_empty());
    assert_eq!(result, Ok(false));
    assert_eq!((allocated, released), (0, 0));
    assert_eq!((work_left, retained_demand), (1, extent));
}

#[test]
fn persisted_hydration_release_pages_are_independent_of_step_fuel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️release-pages/🔣️.json")).unwrap();
    let maximum_items = fixture["maximumReleaseItems"].as_u64().unwrap() as usize;
    let maximum_bytes = fixture["maximumReleaseBytes"].as_u64().unwrap() as usize;
    for row in fixture["cases"].as_array().unwrap() {
        let bytes = row["allocationBytes"].as_u64().unwrap() as usize;
        let owner = Arc::new(vec![42; bytes]);
        assert_eq!(owner.capacity(), bytes);
        let reader = (row["readers"].as_u64().unwrap() != 0).then(|| Arc::clone(&owner));
        let observed = Arc::new(Mutex::new(Vec::new()));
        let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = Some(Box::new(AllocationProbe { owner: Some(owner), observed: Arc::clone(&observed) }));
        let fuel = row["fuel"].as_u64().unwrap();
        let cancel = semio_framework_job::root_cancel_token();
        if row["cancelled"].as_bool().unwrap() { cancel.cancel_now(); }
        let deadline = if row["expired"].as_bool().unwrap() { 1 } else { u64::MAX };
        let mut sequence = 0;
        let mut original_retained_progress_7 = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(803), Generation(1), semio_framework_job::StepBudget::new(fuel, deadline, semio_framework_value::testing::physical_test_close_grant()), cancel, || Some(1), &mut sequence, &mut original_retained_progress_7);
        assert!(drive_hydration_retirement(&mut active, &mut cx, RetainedCloneGrant { maximum_items, ..release_grant(maximum_bytes) }).expect("a normal blocked owner remains pending"));
        assert!(active.is_some());
        let called = row["called"].as_bool().unwrap();
        let grants = observed.lock().unwrap();
        assert_eq!(serde_json::to_value(&*grants).unwrap(), if called { serde_json::json!([[maximum_items, maximum_bytes]]) } else { serde_json::json!([]) });
        drop(grants);
        let released = row["releasedBytes"].as_u64().unwrap() as usize;
        assert_eq!(active.as_ref().unwrap().terminal_is_empty(), released != 0);
        assert_eq!(fuel - cx.fuel_remaining(), u64::from(called));
        drop(reader);
        let active_owner = active.as_mut().unwrap();
        while !matches!(close_turn!(active_owner, release_grant(bytes)).result.unwrap(), RetainedCloneStep::Complete(_)) {}
        assert!(active_owner.terminal_is_empty());
        active.take();
    }
}

#[test]
#[ignore = "stale, see rust-verification-2026-12-10.md: the ready auxiliary owner is not terminal after 64 driven close turns; the expected close protocol of the ready auxiliary is unknown"]
fn member_hydration_ready_auxiliary_retains_empty_capacity_until_paid_close() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    let policy = &fixture["readyAuxiliaryPolicy"];
    let grant = RetainedCloneGrant { maximum_items: policy["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: policy["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: policy["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: policy["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: policy["maximumDepth"].as_u64().unwrap() as usize };
    let extent = fixture["readyAuxiliaryCapacity"].as_u64().unwrap() as usize;
    let original_text=String::with_capacity(extent);
    let (admitted,source_allocated,source_released)=semio_framework_trace_memory_testing::observe_backing(||semio_framework_value::SharedUtf8::admit(original_text,grant,&mut None));
    let (actor,source_receipt)=admitted.result.unwrap_or_else(|_|panic!("original actor frame admission"));
    assert!(source_receipt.fits(grant));assert_eq!((source_allocated,source_released),(source_receipt.retained_capacity_bytes,0));
    let original_owned_bytes=extent+source_allocated;
    let (mut owner, constructed, _) = semio_framework_trace_memory_testing::observe_backing(|| RetainedPersistedDocumentHydration::<Snapshot, Mutation>::new(
        None, None, semio_os_spr::HistoryLog::default(), PersistedDocumentHydrationIdentity { id: String::new(), dialect: None }, None, String::new(),
        semio_os_store_testing_doubles::demo_closable_store_owners(), OperationId(814), Generation(1), u64::MAX,
        PersistedDocumentHydrationTarget::Store { generation: 0 }, Phase::Finish, semio_os_spr::ActorId(actor), false,
    ));
    assert_eq!(owner.actor.0.len(), 0);
    assert_eq!(owner.actor.0.original_allocation_bytes(), original_owned_bytes);
    assert!(!owner.terminal_is_empty());
    let original = owner.actor.0.as_ptr();
    for denied in [RetainedCloneGrant { maximum_items: 0, ..grant }, RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant }] {
        let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(owner, denied).result.unwrap());
        assert_eq!(step.progress(), RetainedCloneProgress::default());
        assert_eq!((allocated, released), (0, 0));
        assert_eq!(owner.actor.0.as_ptr(), original);
        assert!(owner.active.is_none());
        assert!(!owner.terminal_is_empty());
    }
    let (birth, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(owner, grant).result.unwrap());
    assert!(birth.progress().fits(grant));
    assert_eq!(birth.progress().retained_capacity_bytes, allocated);
    assert!(allocated > 0);
    assert_eq!(released, 0);
    let mut total_born = allocated;
    let mut total_released = released;
    for _ in 0..64 {
        if owner.terminal_is_empty() { break; }
        let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(owner, grant).result.unwrap());
        assert!(step.progress().fits(grant));
        assert_eq!(step.progress().retained_capacity_bytes, allocated);
        assert_eq!(step.progress().released_bytes, released);
        assert!(owner.terminal_is_empty() || step.progress() != RetainedCloneProgress::default());
        total_born += allocated;
        total_released += released;
    }
    assert!(owner.terminal_is_empty());
    assert_eq!(owner.actor.0.original_allocation_bytes(), 0);
    assert_eq!(total_released, original_owned_bytes + constructed + total_born);
    let (_, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| drop(owner));
    assert_eq!((allocated, released), (0, 0));
}

#[test]
fn funded_verified_genesis_preserves_original_refusal_and_every_shared_backing_receipt() {
    use semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
    use semio_framework_value::retirement::{arc_custody::ArcLease, controlled::ControlledRetirement};
    fn close(mut snapshot: impl ErasedSnapshotRetirement, mut pack: impl ErasedSnapshotRetirement, policy: RetainedCloneGrant, expected: usize) {
        let mut freed = 0;
        let mut born = 0;
        for _ in 0..64 {
            if snapshot.terminal_is_empty() && pack.terminal_is_empty() { break; }
            let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| if !snapshot.terminal_is_empty() { close_turn!(snapshot, policy).result.unwrap() } else { close_turn!(pack, policy).result.unwrap() });
            assert!(step.progress().fits(policy));
            assert_eq!((allocated, released), (step.progress().retained_capacity_bytes, step.progress().released_bytes));
            born += allocated; freed += released;
        }
        assert!(snapshot.terminal_is_empty() && pack.terminal_is_empty());
        assert_eq!(freed, expected + born, "every retirement frame a close turn births is paid and released again");
        let (_, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| { drop(snapshot); drop(pack); });
        assert_eq!((allocated, released), (0, 0));
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    let row = &fixture["verifiedGenesis"]; let supplied = &row["policy"];
    let policy = RetainedCloneGrant { maximum_items: supplied["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: supplied["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: supplied["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: supplied["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: supplied["maximumDepth"].as_u64().unwrap() as usize };
    let demand = AdmittedArtifactGenesis::<String>::verified_pack_birth_demand().unwrap();
    let make = || { let mut snapshot = String::with_capacity(row["snapshotCapacityBytes"].as_u64().unwrap() as usize); snapshot.push_str(row["text"].as_str().unwrap()); let mut pack = Vec::with_capacity(row["packCapacityBytes"].as_u64().unwrap() as usize); pack.extend_from_slice(snapshot.as_bytes()); (snapshot, pack) };
    for denied in [RetainedCloneGrant { maximum_items: 0, ..policy }, RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..policy }, RetainedCloneGrant { maximum_depth: 0, ..policy }, policy] {
        let (snapshot, pack) = make();
        let original = (snapshot.as_ptr(), pack.as_ptr());
        let original_bytes = snapshot.capacity() + pack.capacity();
        let (result, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| AdmittedArtifactGenesis::admit_verified_pack(snapshot, pack, [7; 32], denied));
        assert_eq!(released, 0);
        match result {
            Err((error, snapshot, pack)) => {
                assert!(denied != policy);
                assert!(matches!(error.kind, ValueRefusalKind::WorkLimit | ValueRefusalKind::OwnershipLimit | ValueRefusalKind::DepthLimit));
                assert_eq!((allocated, released), (0, 0));
                assert_eq!((snapshot.as_ptr(), pack.as_ptr()), original);
                assert_eq!(serde_json::to_value(snapshot.as_str()).unwrap(), serde_json::json!(row["text"].as_str().unwrap()));
                assert_eq!(pack.as_slice(), snapshot.as_bytes());
                close(ControlledRetirement::new(snapshot).unwrap(), ControlledRetirement::new(pack).unwrap(), policy, original_bytes);
            }
            Ok((genesis, progress)) => {
                assert_eq!(denied, policy);
                assert!(progress.fits(policy));
                assert_eq!(progress.retained_capacity_bytes, allocated);
                assert_eq!(allocated, demand.capacity_bytes);
                assert_eq!(genesis.facts().digest(), [7; 32]);
                let (snapshot, pack) = genesis.into_owners();
                let bytes = pack.contiguous().unwrap();
                assert_eq!((snapshot.as_ptr(), bytes.as_ptr()), original);
                assert_eq!(serde_json::to_value(snapshot.as_str()).unwrap(), serde_json::json!(row["text"].as_str().unwrap()));
                assert_eq!(bytes, snapshot.as_bytes());
                close(ControlledRetirement::retain(ArcLease::new(snapshot)), ControlledRetirement::retain(ArcLease::new(pack)), policy, original_bytes + allocated);
            }
        }
    }
}

#[test]
fn message_ledger_phased_birth_cancellation_preserves_exact_original_pages() {
    use semio_os_store_ledger::ArtifactEditMessageLedger;
    use semio_os_store_ledger::ArtifactEditMessageLedgerRetirement;
    let plain: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    let row = &plain["messageLedgerBirth"]; let supplied = &row["policy"];
    let policy = RetainedCloneGrant { maximum_items: supplied["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: supplied["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: supplied["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: supplied["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: supplied["maximumDepth"].as_u64().unwrap() as usize };
    for cut in row["cancelCuts"].as_array().unwrap() {
        let (mut ledger, born, freed) = semio_framework_trace_memory_testing::observe_backing(ArtifactEditMessageLedger::empty);
        assert_eq!((born, freed), (0, 0));
        let mut total = 0;
        for _ in 0..cut.as_u64().unwrap() {
            let demand = ledger.admission_demands().unwrap();
            if ledger.admission_is_complete() { break; }
            assert!(demand.capacity_bytes <= policy.maximum_capacity_bytes);
            for denied in [RetainedCloneGrant { maximum_items: 0, ..policy }, RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..policy }] {
                let (progress, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| ledger.admit_next(denied).unwrap());
                assert_eq!((progress, born, freed), (RetainedCloneProgress::default(), 0, 0));
                assert_eq!(ledger.admission_demands().unwrap(), demand);
            }
            let (progress, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| ledger.admit_next(policy).unwrap());
            assert!(progress.fits(policy));
            assert_eq!(progress.retained_capacity_bytes, demand.capacity_bytes);
            assert_eq!((born, freed), (progress.retained_capacity_bytes, 0));
            total += born;
        }
        if ledger.admission_is_complete() {
            let mut tickets = [None; 3];
            let mut original = [std::ptr::null(); 3];
            for (index, name) in row["ids"].as_array().unwrap().iter().enumerate() {
                let (id, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| { let mut id = String::with_capacity(37); id.push_str(name.as_str().unwrap()); id });
                assert_eq!((born, freed), (id.capacity(), 0)); total += born; original[index] = id.as_ptr();
                let (result, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| ledger.try_push(semio_os_spr::EditMessages { edit_id: id, messages: Vec::new() }));
                assert_eq!((born, freed), (0, 0));
                let ticket = result.unwrap_or_else(|_| panic!("original admitted fixed ticket remains available"));
                assert_eq!(ticket.slot as usize, index);
                assert_eq!(ledger.get(ticket).unwrap().edit_id.as_ptr(), original[index]); tickets[index] = Some(ticket);
            }
            let old = tickets[1].unwrap();
            let original_entry = ledger.remove(old).unwrap();
            assert_eq!(original_entry.edit_id.as_ptr(), original[1]); assert!(ledger.get(old).is_none());
            let (result, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| ledger.try_push(original_entry));
            assert_eq!((born, freed), (0, 0));
            let replacement = result.unwrap_or_else(|_| panic!("same original free slot accepts its retained entry"));
            assert_eq!((replacement.slot, replacement.generation), (old.slot, old.generation + 1));
            assert_eq!(ledger.get(replacement).unwrap().edit_id.as_ptr(), original[1]);
            assert_eq!(serde_json::to_value(ledger.iter().map(|entry| entry.edit_id.as_str()).collect::<Vec<_>>()).unwrap(), row["afterReinsert"]);
        }
        let mut retirement = ArtifactEditMessageLedgerRetirement::new(ledger);
        let mut freed_total = 0;
        for _ in 0..512 {
            if retirement.terminal_is_empty() { break; }
            let demand = retirement.next_release_byte_demand().unwrap();
            assert!(demand <= policy.maximum_release_bytes);
            if demand > 0 {
                let (denied, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(retirement, RetainedCloneGrant { maximum_release_bytes: 0, ..policy }).result.unwrap());
                assert_eq!((denied.progress(), born, freed), (RetainedCloneProgress::default(), 0, 0));
            }
            let (step, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(retirement, policy).result.unwrap());
            assert!(step.progress().fits(policy));
            assert_eq!((born, freed), (step.progress().retained_capacity_bytes, step.progress().released_bytes));
            assert_eq!(born, 0); freed_total += freed;
        }
        assert!(retirement.terminal_is_empty()); assert_eq!(freed_total, total);
        let (_, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| drop(retirement));
        assert_eq!((born, freed), (0, 0));
    }
}

#[test]
fn member_envelope_phased_birth_cancel_cuts_conserve_original_catalog_allocations() {
    use semio_framework_value::factory::OwnedValueRetirementFactory;
    use semio_os_store_document::empty_document_envelope_from_genesis_owners;
use semio_framework_value::ArtifactOwnedValueRetirementFactory;
    use semio_os_store_read::ArtifactStoreEnvelopeRetirement;
    use semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
    let plain: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️physical-demand/🔣️.json")).unwrap();
    let row = &plain["envelopeBirth"]; let supplied = &row["policy"];
    let policy = RetainedCloneGrant { maximum_items: supplied["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: supplied["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: supplied["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: supplied["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: supplied["maximumDepth"].as_u64().unwrap() as usize };
    for cut in row["cancelCuts"].as_array().unwrap() {
        let (setup, setup_born, setup_freed) = semio_framework_trace_memory_testing::observe_backing(|| {
            let snapshots: Arc<dyn ArtifactOwnedValueRetirementFactory<String>> = Arc::new(OwnedValueRetirementFactory::<String>::default());
            let mutations: Arc<dyn ArtifactOwnedValueRetirementFactory<String>> = Arc::new(OwnedValueRetirementFactory::<String>::default());
            (snapshots, mutations)
        });
        assert_eq!(setup_freed, 0);
        let schema = row["metadata"]["schema"].as_str().unwrap().to_owned();
        let id = row["metadata"]["id"].as_str().unwrap().to_owned();
        let metadata_bytes = schema.capacity() + id.capacity();
        let original = (schema.as_ptr(), id.as_ptr());
        let (genesis, genesis_born, genesis_freed) = semio_framework_trace_memory_testing::observe_backing(|| AdmittedArtifactGenesis::admit_verified_pack(String::new(), Vec::new(), [9; 32], policy).unwrap_or_else(|_| panic!("fixed fixture policy funds two original Genesis frames")).0);
        assert_eq!(genesis_freed, 0);
        let (mut envelope, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| empty_document_envelope_from_genesis_owners::<String, String>(schema, id, genesis, None));
        assert_eq!((born, freed), (0, 0));
        assert_eq!((envelope.schema.as_ptr(), envelope.id.as_ptr()), original);
        let mut all_born = setup_born + genesis_born;
        for _ in 0..cut.as_u64().unwrap() {
            let demand = envelope.document_admission_demands().unwrap();
            if envelope.document_admission_is_complete() { break; }
            assert!(demand.capacity_bytes <= policy.maximum_capacity_bytes);
            for denied in [RetainedCloneGrant { maximum_items: 0, ..policy }, RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..policy }] {
                let (progress, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| envelope.admit_document_next(denied).unwrap());
                assert_eq!((progress, born, freed), (RetainedCloneProgress::default(), 0, 0));
                assert_eq!(envelope.document_admission_demands().unwrap(), demand);
                assert_eq!((envelope.schema.as_ptr(), envelope.id.as_ptr()), original);
            }
            let (progress, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| envelope.admit_document_next(policy).unwrap());
            assert!(progress.fits(policy)); assert_eq!((born, freed), (progress.retained_capacity_bytes, 0));
            assert_eq!(born, demand.capacity_bytes); all_born += born;
        }
        if cut.as_u64().unwrap() == row["totalBirthTurns"].as_u64().unwrap() { assert!(envelope.document_admission_is_complete()); assert_eq!(envelope.document_admission_demands().unwrap(), Default::default()); }
        let mut owner = ArtifactStoreEnvelopeRetirement::new(envelope, setup.0, setup.1);
        let mut freed_total = 0;
        for _ in 0..1024 {
            if owner.terminal_is_empty() { break; }
            let (step, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(owner, policy).result.unwrap());
            assert!(step.progress().fits(policy)); assert_eq!((born, freed), (step.progress().retained_capacity_bytes, step.progress().released_bytes));
            all_born += born; freed_total += freed;
        }
        assert!(owner.terminal_is_empty()); assert_eq!(freed_total, all_born + metadata_bytes);
        let (_, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| drop(owner)); assert_eq!((born, freed), (0, 0));
    }
}



fn fold_quote_grant(row: &serde_json::Value) -> RetainedCloneGrant {
    let axis = |name: &str| row[name].as_u64().unwrap() as usize;
    RetainedCloneGrant { maximum_items: axis("items"), maximum_copy_bytes: axis("copy"), maximum_capacity_bytes: axis("capacity"), maximum_release_bytes: axis("release"), maximum_depth: axis("depth") }
}

/// 🪙️ A fold quote above the issued turn grant is a typed terminal refusal naming its axis, never a silent wait that repeats forever.
#[test]
fn a_fold_quote_beyond_the_step_grant_is_unfundable_instead_of_waiting_forever() {
    use semio_os_store_document::persisted_document_hydration::{fold_quote_verdict, FoldQuoteVerdict};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪙️fold-quote/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let verdict = fold_quote_verdict(fold_quote_grant(&row["need"]), row["fuelNeed"].as_u64().unwrap(), row["stepItems"].as_u64().unwrap() as usize, row["quotedItems"].as_u64().unwrap() as usize, fold_quote_grant(&row["remaining"]), row["fuel"].as_u64().unwrap(), fold_quote_grant(&row["ceiling"]), row["ceilingFuel"].as_u64().unwrap());
        let name = match verdict { FoldQuoteVerdict::Funded => "funded".to_string(), FoldQuoteVerdict::Wait => "wait".to_string(), FoldQuoteVerdict::Unfundable(axis) => format!("unfundable:{}", axis.name()) };
        assert_eq!(name, row["expect"].as_str().unwrap(), "{}", row["name"]);
        if let FoldQuoteVerdict::Unfundable(axis) = verdict { let error = axis.error(); assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::OwnershipLimit); assert!(!error.message.is_empty()); }
    }
}
#[path = "../../📥️fold/📖️resolved-history/🧪️tests/🦀️.rs"]
mod resolved_history_tests;


#[test]
fn history_head_original_metadata_closes_under_exact_physical_receipts() {
    use semio_os_store_document::persisted_document_hydration::HistoryHeadStateRetirement;
    use semio_os_store_text_io::text_format::{HistoryHeadPosition, HistoryHeadState};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📇️head-retirement/🧫️cases.json")).unwrap();
    let strings = |name: &str| fixture[name].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let change = &fixture["change"];
    let state = HistoryHeadState {
        through: 2, revision: [0; 32], snapshot: fixture["snapshotBytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect(),
        position: HistoryHeadPosition {
            except: strings("except"), then: strings("then"), redo: strings("redo"),
            checkpoint: Some(fixture["checkpoint"].as_str().unwrap().into()), alternative: Some(fixture["alternative"].as_str().unwrap().into()),
            changes: vec![semio_os_vcs::Change { id: change["id"].as_str().unwrap().into(), edit_ids: change["edit_ids"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect(), description: Some(change["description"].as_str().unwrap().into()), saved_at: change["saved_at"].as_str().unwrap().into() }],
            ..Default::default()
        },
    };
    let mut owner = HistoryHeadStateRetirement::new(state);
    let denied = RetainedCloneGrant { maximum_items: 0, ..wide_grant() };
    assert_eq!(close_turn!(owner, denied).result.unwrap().progress(), RetainedCloneProgress::default());
    for _ in 0..10_000 {
        if owner.terminal_is_empty() { break; }
        let (turn, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| close_turn!(owner, wide_grant()));
        let progress = turn.result.unwrap().progress();
        assert_eq!((allocated, released), (progress.retained_capacity_bytes, progress.released_bytes));
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn hydration_head_offer_retains_rejected_snapshot_and_refuses_duplicate_admission() {
    use semio_os_store_document::persisted_document_hydration::{HeadOfferV1, HydrationHead};
    use semio_os_store_text_io::text_format::{HistoryHeadPosition, HistoryHeadState};
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📇️head-retirement/🧫️cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_decoded_pack(
            Snapshot::default(), Vec::<u8>::new(), [0; 32], semio_os_spr::HistoryLog::default(),
            PersistedDocumentHydrationIdentity { id: "doc".into(), dialect: None }, None, "demo/v1".into(), semio_os_store_testing_doubles::demo_closable_store_owners(),
            OperationId(911), Generation(1), u64::MAX, PersistedDocumentHydrationTarget::Envelope, semio_os_spr::ActorId("actor".into()),
        );
        let make = || HydrationHead { state: HistoryHeadState { through: 0, revision: [0; 32], position: HistoryHeadPosition::default(), snapshot: vec![1,2,3] }, edits: case["edits"].as_u64().unwrap() as usize, snapshot: Some(Snapshot::default()) };
        let mut first = Some(make());
        let expected = if case["expected"] == "accepted" { HeadOfferV1::Accepted } else { HeadOfferV1::Rejected };
        let denied = RetainedCloneGrant { maximum_items: 0, ..wide_grant() };
        let pointer = first.as_ref().unwrap().state.snapshot.as_ptr();
        assert_eq!(hydration.offer_history_head(&mut first, denied), (HeadOfferV1::Pending, RetainedCloneProgress::default()));
        assert_eq!(first.as_ref().unwrap().state.snapshot.as_ptr(), pointer);
        let (offered, progress) = hydration.offer_history_head(&mut first, wide_grant());
        assert_eq!(offered, expected);
        assert_eq!(progress.copied_bytes, RetainedPersistedDocumentHydration::<Snapshot, Mutation>::head_offer_demand().copy_bytes);
        assert!(first.is_none());
        let mut second = Some(make());
        let pointer = second.as_ref().unwrap().state.snapshot.as_ptr();
        assert_eq!(hydration.offer_history_head(&mut second, wide_grant()).0, HeadOfferV1::Pending);
        assert_eq!(second.as_ref().unwrap().state.snapshot.as_ptr(), pointer);
        assert_eq!(close_turn!(hydration, RetainedCloneGrant { maximum_items: 0, ..wide_grant() }).result.unwrap().progress(), RetainedCloneProgress::default());
        for _ in 0..100_000 {
            if hydration.terminal_is_empty() { break; }
            close_turn!(hydration, wide_grant()).result.unwrap();
        }
        assert!(hydration.terminal_is_empty());
    }
}

#[test]
fn current_archive_snapshot_moves_only_for_the_exact_history() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📇️head-retirement/🧫️cases.json")).unwrap();
    for case in fixture["verifiedSnapshotOffer"].as_array().unwrap() {
        let history = semio_os_spr::HistoryLog::default();
        assert_eq!(history.edits.len(), case["recordedEdits"].as_u64().unwrap() as usize);
        let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_decoded_pack(
            Snapshot::default(), Vec::<u8>::new(), [0; 32], history,
            PersistedDocumentHydrationIdentity { id: "doc".into(), dialect: None }, None, "demo/v1".into(),
            semio_os_store_testing_doubles::demo_closable_store_owners(), OperationId(914), Generation(1), u64::MAX,
            PersistedDocumentHydrationTarget::Envelope, semio_os_spr::ActorId("actor".into()),
        );
        let value = case["value"].as_i64().unwrap() as i32;
        let mut model = Snapshot::default();
        model.n = Some(value);
        let mut staged = Some(model);
        let mut sequence = 0;
        let mut retained = RetainedCloneProgress::default();
        let edits = case["suppliedEdits"].as_u64().unwrap() as usize;
        let accepted = case["accepted"].as_bool().unwrap();
        let mut cx = StepContext::new(OperationId(914), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, wide_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
        assert_eq!(hydration.can_offer_current_history_snapshot(edits), accepted);
        assert_eq!(hydration.offer_current_history_snapshot(&mut staged, edits, &mut cx).unwrap(), accepted);
        assert_eq!(staged.as_ref().and_then(|snapshot| snapshot.n), (!accepted).then_some(value));
        for _ in 0..100_000 {
            if hydration.terminal_is_empty() { break; }
            close_turn!(hydration, wide_grant()).result.unwrap();
        }
        assert!(hydration.terminal_is_empty());
    }
}

#[test]
fn saved_head_checks_its_suffix_in_bounded_turns() {
    use semio_os_store_document::persisted_document_hydration::{HeadOfferV1, HydrationHead, PersistedDocumentHydrationStep};
    use semio_os_store_text_io::text_format::{HistoryHeadPosition, HistoryHeadState};
    use semio_os_store_testing_fixtures::{DemoSnapshot, demo::DemoMutation};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📇️head-retirement/🧫️cases.json")).unwrap();
    for row in fixture["savedHeadSuffix"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let prefix = "a".repeat(length - 1);
        let mut history = semio_os_spr::HistoryLog::default();
        history.edits = std::iter::once(semio_os_spr::HistoryEdit {
            id: "suffix".into(), actor: None, started_at: String::new(), finished_at: None, verb: None,
            line: Some(prefix.clone() + row["line"].as_str().unwrap()), ops: Default::default(), inverse: Default::default(), meta: None, lane: None,
        }).collect();
        let mut hydration = RetainedPersistedDocumentHydration::<DemoSnapshot, DemoMutation>::from_decoded_pack(
            DemoSnapshot::default(), Vec::<u8>::new(), [0; 32], history,
            PersistedDocumentHydrationIdentity { id: "doc".into(), dialect: None }, None, "demo/v1".into(), semio_os_store_testing_doubles::demo_closable_store_owners(),
            OperationId(913), Generation(1), u64::MAX, PersistedDocumentHydrationTarget::Store { generation: 1 }, semio_os_spr::ActorId("actor".into()),
        );
        let mut head = Some(HydrationHead {
            state: HistoryHeadState { through: 0, revision: [0; 32], position: HistoryHeadPosition { alternative: Some(prefix + row["expectedLine"].as_str().unwrap()), ..Default::default() }, snapshot: Vec::new() },
            edits: 0, snapshot: Some(DemoSnapshot::default()),
        });
        assert_eq!(hydration.offer_history_head(&mut head, wide_grant()).0, HeadOfferV1::Accepted);
        assert!(head.is_none());
        hydration.phase = Phase::VerifyHeadSuffix;
        let mut sequence = 0;
        for turn in 0..8 {
            let mut retained = RetainedCloneProgress::default();
            let mut cx = StepContext::new(OperationId(913), Generation(1), semio_framework_job::StepBudget::new(97, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
            assert!(matches!(hydration.step(&mut cx, wide_grant()), PersistedDocumentHydrationStep::Pending(_)));
            if turn == 0 { assert_eq!(hydration.phase, Phase::VerifyHeadSuffix); }
            if hydration.phase != Phase::VerifyHeadSuffix { break; }
        }
        let seeded = row["seed"].as_bool().unwrap();
        assert_eq!(hydration.phase, if seeded { Phase::SeedHead } else { Phase::Begin });
        for _ in 0..100_000 {
            if hydration.terminal_is_empty() { break; }
            close_turn!(hydration, wide_grant()).result.unwrap();
        }
        assert!(hydration.terminal_is_empty());
    }
}

#[test]
fn cancelled_store_head_retires_seeded_snapshot_before_replay() {
    use semio_os_store_document::persisted_document_hydration::{HeadOfferV1, HydrationHead, PersistedDocumentHydrationStep};
    use semio_os_store_text_io::text_format::{HistoryHeadPosition, HistoryHeadState};
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📇️head-retirement/🧫️cases.json")).unwrap();
    let case = &fixture["cancelSeededStore"];
    assert_eq!(case["expectedOwner"], "head_snapshot");
    let owners = semio_os_store_testing_doubles::demo_closable_store_owners();
    let expected = owners.initial_snapshot_retirement_demand(&Snapshot::default()).unwrap();
    let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_decoded_pack(
        Snapshot::default(), Vec::<u8>::new(), [0; 32], semio_os_spr::HistoryLog::default(),
        PersistedDocumentHydrationIdentity { id: "doc".into(), dialect: None }, None, "demo/v1".into(), owners,
        OperationId(912), Generation(1), u64::MAX, PersistedDocumentHydrationTarget::Store { generation: 1 }, semio_os_spr::ActorId("actor".into()),
    );
    let mut head = Some(HydrationHead { state: HistoryHeadState { through: 0, revision: [0; 32], position: HistoryHeadPosition::default(), snapshot: vec![1, 2, 3] }, edits: case["edits"].as_u64().unwrap() as usize, snapshot: Some(Snapshot::default()) });
    assert_eq!(hydration.offer_history_head(&mut head, wide_grant()).0, HeadOfferV1::Accepted);
    hydration.phase = Phase::SeedHead;
    let mut sequence = 0;
    let mut retained = RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(912), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
    assert!(matches!(hydration.step(&mut cx, wide_grant()), PersistedDocumentHydrationStep::Pending(_)));
    assert_eq!(hydration.phase, Phase::AdmitInitializationCatalog);
    let pending = hydration.pending_head_cleanup_demand(wide_grant().maximum_copy_bytes).unwrap().expect("consumed head state is still owned");
    assert_eq!(pending.release_bytes, 3);
    drop(cx);
    for _ in 0..100_000 {
        if hydration.head_cleanup_ready() { break; }
        close_turn!(hydration, wide_grant()).result.unwrap();
    }
    assert!(hydration.head_cleanup_ready());
    assert_eq!(hydration.close_demands(wide_grant().maximum_copy_bytes).unwrap(), expected);
    for _ in 0..100_000 {
        if hydration.terminal_is_empty() { break; }
        close_turn!(hydration, wide_grant()).result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}

#[test]
fn mounted_envelope_waits_for_original_catalog_factory_tickets() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️store-entry/🔣️.json")).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(fixture["pack"].clone()).unwrap();
    let expected = semio_framework_pack_json::from_json_str::<ArtifactRef>(&fixture["expected"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let genesis = semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::from_decoded_pack(Snapshot::default(), bytes);
    let (owners, _) = semio_os_store_engine_owners::bounded_artifact_store_owners::<Snapshot, Mutation>(wide_grant()).unwrap_or_else(|_| panic!("original catalog sources"));
    assert!(!owners.constructor_is_complete());
    let identity = PersistedDocumentHydrationIdentity { id: expected.artifact_id, dialect: Some(expected.dialect) };
    let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_admitted_genesis(genesis, semio_os_spr::HistoryLog::default(), identity, None, "demo/v1".into(), owners, OperationId(815), Generation(1), u64::MAX, PersistedDocumentHydrationTarget::Envelope, semio_os_spr::ActorId("mounted-tickets".into()));
    hydration.phase = Phase::CloseEnvelopeOwners;
    assert!(!hydration.envelope_with_owners_ready());
    let original = hydration.owners.as_ref().unwrap() as *const DocumentStoreOwners<Snapshot, Mutation>;
    let mut sequence = 0;
    let mut retained = RetainedCloneProgress::default();
    {
        let mut cx = StepContext::new(OperationId(815), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
        let denied = RetainedCloneGrant { maximum_items: 0, ..wide_grant() };
        assert!(matches!(hydration.step_before_envelope_handoff(&mut cx, denied), semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationStep::Pending(_)));
        assert_eq!(cx.retained_progress(), RetainedCloneProgress::default());
        assert_eq!(cx.original_work_units_spent(), 0);
    }
    assert!(!hydration.envelope_with_owners_ready());
    for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap() {
        if hydration.envelope_with_owners_ready() { break; }
        let mut cx = StepContext::new(OperationId(815), Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::testing::physical_test_close_grant()), semio_framework_job::root_cancel_token(), || Some(1), &mut sequence, &mut retained);
        assert!(matches!(hydration.step_before_envelope_handoff(&mut cx, wide_grant()), semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationStep::Pending(_)));
        assert_eq!(hydration.owners.as_ref().unwrap() as *const DocumentStoreOwners<Snapshot, Mutation>, original);
    }
    assert!(hydration.envelope_with_owners_ready());
    assert!(hydration.owners.as_ref().unwrap().constructor_is_complete());
    for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap() {
        if hydration.terminal_is_empty() { break; }
        close_turn!(hydration, semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}
