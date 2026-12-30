//! 🔬️ Unit tests of the Store that exercise the demo document through the public API of the Store crates.
//!
//! 🧭️ Moved from the former store unit test module (chunk 2 of the cut by subject).

use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;

fn ladder<E: Into<semio_framework_value::RetirementPollExit>>(grant: RetainedCloneGrant, operation: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, E>) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneStep, semio_framework_value::OriginalRetirementFailure> {
    envelope_close_turn(grant, |effect| { let result = operation(effect).map_err(Into::into); semio_framework_value::RetirementPollExit::settle(effect, result) })
}

fn exit_error(exit: semio_framework_value::RetirementPollExit) -> ValueError {
    match exit { semio_framework_value::RetirementPollExit::Failed(failure) => failure.primary().cloned().unwrap_or_else(|| ValueError::invariant("original abort failed without a primary cause")), semio_framework_value::RetirementPollExit::Pending(_) => ValueError::invariant("original abort turn stayed pending") }
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct ExactDemoInitialSnapshotRetirementFactory(#[factory_child] Arc<std::sync::atomic::AtomicUsize>);

impl ArtifactOwnedValueRetirementFactory<DemoSnapshot> for ExactDemoInitialSnapshotRetirementFactory {fn retire_owned_work_demand(&self,_:&DemoSnapshot)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
    fn retirement_birth_bytes(&self, _: &DemoSnapshot) -> usize { std::mem::size_of::<ExactDemoSnapshotRetirement>() }
    fn retire_owned_demands(&self, _: &DemoSnapshot) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_framework_value::RetirementDemand { capacity_bytes: std::mem::size_of::<ExactDemoSnapshotRetirement>(), depth: 1, ..Default::default() }) }
    fn retire_owned<'reply>(&self, value: &mut Option<DemoSnapshot>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
        semio_framework_value::factory_retire_framed(value, effect, reply, |original| ExactDemoSnapshotRetirement { owner: std::mem::ManuallyDrop::new(None),value: std::mem::ManuallyDrop::new(Some(original)),child: std::mem::ManuallyDrop::new(None),completed: std::mem::ManuallyDrop::new(Some(Arc::clone(&self.0))),completion_recorded: false })
    }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<DemoSnapshot>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}


#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct CountingOwnedPreparationFactory {
    #[factory_owned]
    inner: DemoOneItemPreparationFactory,
    #[factory_child]
    preflights: Arc<std::sync::atomic::AtomicUsize>,
}

impl ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation> for CountingOwnedPreparationFactory {
    fn begin_batch_digest(&self,edit:&mut Option<Box<Edit<DemoMutation>>>,grant:RetainedCloneGrant)->Result<Option<(Box<dyn ArtifactStoreBatchDigest<DemoMutation>>,RetainedCloneProgress)>,ValueError>{admit_artifact_batch_digest(edit,grant)}
    fn preflight(&self, mutation: &DemoMutation, lane: HistoryLane) -> Result<ArtifactStoreOneItemFootprint, String> {
        self.preflights.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.inner.preflight(mutation, lane)
    }
    fn begin_demand(&self, mutation: &DemoMutation, lane: HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, ValueError> { self.inner.begin_demand(mutation, lane) }
    fn begin_copy_byte_demand(&self,input:&DemoMutation,lane:HistoryLane)->Result<usize,semio_framework_value::ValueError>{self.inner.begin_copy_byte_demand(input, lane)}

    fn begin(&self, request: ArtifactStoreOneItemPreparationRequest<DemoSnapshot, DemoMutation, DemoMutation>, grant: ArtifactStoreOneItemGrant) -> Result<(Box<dyn ArtifactStoreOneItemPreparation<DemoSnapshot, DemoMutation>>, RetainedCloneProgress), (ValueError, ArtifactStoreOneItemPreparationRequest<DemoSnapshot, DemoMutation, DemoMutation>)> {
        let base = request.base.get() as *const DemoSnapshot;
        let authority = Arc::as_ptr(&request.authority);
        let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| self.inner.begin(request, grant));
        match &result {
            Ok((_, progress)) => { assert!(progress.fits(grant.retained_grant())); assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes)); }
            Err((_, original)) => { assert_eq!(original.base.get() as *const DemoSnapshot, base); assert_eq!(Arc::as_ptr(&original.authority), authority); assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0)); }
        }
        result
    }
}

#[semio_framework_async_macros::async_test]
async fn member_owned_batch_admission_defers_whole_source_census_and_retains_physical_backing() {
    let mut receiving_fixture=FixtureStoreReceiving::new(physical_test_close_grant());
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧩️composition/📨️emission/📦️owned/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for count in fixture["census"]["rowCounts"].as_array().unwrap() {
        let count = count.as_u64().unwrap() as usize;
        let preflights = Arc::new(AtomicUsize::new(0));
        let mut member = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "bounded-source", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
        let owners = complete_test_catalog(demo_base_store_owners().with_one_item_preparation(Arc::new(CountingOwnedPreparationFactory { inner: DemoOneItemPreparationFactory::admissible(), preflights: Arc::clone(&preflights) }),physical_test_close_grant()));
        member.install_document_store_owners_exact(owners).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
        let values = (0..count).map(|index| DemoMutation::SetN(SetN { n: fixture["values"][index % 3].as_i64().unwrap() as i32 })).collect::<Vec<_>>();
        let backing = values.capacity() * std::mem::size_of::<DemoMutation>();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let (mutations, _) = MemberStoreOwnedBatch::try_new(values, grant).unwrap_or_else(|_| panic!("exact funded source"));
        let mut request = MemberStoreOwnedBatchRequest { operation: semio_framework_job::OperationId(717), expected_generation: member.generation_now(), expected_revision: member.content_revision_now(), actor: fixture["metadata"]["actor"].as_str().unwrap().into(), group_id: None, transaction: None, mutations };
        let (mut publication,_) = member.begin_one_item_owned_publication(&mut request, ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4096, ..one_item_test_policy() }).expect("bounded source admission").expect("funded publication birth");
        assert_eq!(preflights.load(Ordering::SeqCst), 0, "admission cannot scan every source row before the first caller grant");
        assert_eq!(member.snapshot_ref().n, Some(0));
        assert!(matches!(receiving_fixture.receive_with_work(|receiving|member.prepare_one_item_publication(&mut *publication, 4096, ArtifactStoreOneItemGrant { maximum_items: 0, maximum_copy_bytes: 4096, ..one_item_test_policy() },receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Blocked));
        assert_eq!(preflights.load(Ordering::SeqCst), 0);
        for row in 0..count {
            let before = preflights.load(Ordering::SeqCst);
            assert!(matches!(receiving_fixture.receive_with_work(|receiving|member.prepare_one_item_publication(&mut *publication, 4096, ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4096, ..one_item_test_policy() },receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Progress(_, _)));
            assert_eq!(preflights.load(Ordering::SeqCst) - before, fixture["census"]["maximumPreflightsPerTurn"].as_u64().unwrap() as usize);
            assert_eq!(preflights.load(Ordering::SeqCst), row + 1);
            assert_eq!(member.snapshot_ref().n, Some(0));
        }
        assert!(matches!(receiving_fixture.receive_with_work(|receiving|member.prepare_one_item_publication(&mut *publication, 4096, ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4096, ..one_item_test_policy() },receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Progress(_, _)));
        assert_eq!(preflights.load(Ordering::SeqCst), count);
        publication.begin_close();
        assert!(!publication.terminal_is_empty());
        let mut released = 0;
        let close_grant = RetainedCloneGrant { maximum_release_bytes: fixture["census"]["maximumCloseBytes"].as_u64().unwrap() as usize, ..physical_test_close_grant() };
        for _ in 0..65_536 {
            if publication.terminal_is_empty() { break; }
            let demand = publication.retirement_demands(close_grant.maximum_copy_bytes).unwrap();
            assert!(demand.copy_bytes <= close_grant.maximum_copy_bytes && demand.capacity_bytes <= close_grant.maximum_capacity_bytes && demand.release_bytes <= close_grant.maximum_release_bytes && demand.depth <= close_grant.maximum_depth);
            if demand.release_bytes > 0 {
                let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| ladder(RetainedCloneGrant { maximum_release_bytes: demand.release_bytes - 1, ..close_grant }, |effect| publication.close_step(effect)).result.unwrap());
                assert_eq!(step.progress(), RetainedCloneProgress::default()); assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
                assert!(!publication.terminal_is_empty());
            }
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| ladder(close_grant, |effect| publication.close_step(effect)).result.unwrap());
            assert!(step.progress().fits(close_grant)); assert_eq!((heap.requested_bytes, heap.released_bytes), (step.progress().retained_capacity_bytes, step.progress().released_bytes));
            released += step.progress().released_bytes;
            if matches!(step, RetainedCloneStep::Complete(_)) { assert!(publication.terminal_is_empty()); }
        }
        assert!(publication.terminal_is_empty());
        assert!(released >= backing, "original source backing must be physically returned under a whole same-turn grant");
        for _ in 0..1024 { if request.mutations.terminal_is_empty() { break; } assert!(ladder(grant, |effect| request.mutations.close_granted(effect)).result.unwrap().progress().fits(grant)); }
        assert!(request.mutations.terminal_is_empty());
        for _ in 0..65_536 { if matches!(SpaceMember::close_owned_step_cold(&mut member, physical_test_close_grant()).unwrap(), RetainedCloneStep::Complete(_)) { break; } }
        assert!(SpaceMember::close_owned_terminal_is_empty(&member));
    }
}

#[test]
fn member_open_partial_parse_and_initialization_owners_retire_exactly() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Observed<T: semio_framework_value::retirement::RetireOwned> {
        inner: semio_framework_value::retirement::controlled::ControlledRetirement<T>,
        count: Arc<AtomicUsize>,
        counted: bool,
    }
    impl<T: semio_framework_value::retirement::RetireOwned> ErasedSnapshotRetirement for Observed<T> {
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.inner.next_demand(body) }
        fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
            let depth = self.next_depth_demand()?;
            if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if grant.maximum_depth < depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "observed original owner depth is not funded").into()); }
            let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - usize::from(!self.counted), ..grant };
            let step = semio_framework_value::RetirementPollExit::resume(self.inner.step(child.maximum_copy_bytes, &mut effect.nested(child)))?;
            if self.inner.terminal_is_empty() && !self.counted { self.count.fetch_add(1, Ordering::SeqCst); self.counted = true; }
            Ok(step)
        })(); semio_framework_value::RetirementPollExit::settle(effect, result) }
        fn terminal_is_empty(&self) -> bool { self.counted && self.inner.terminal_is_empty() }
        fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { self.inner.next_copy_byte_demand() }
        fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { self.inner.next_capacity_byte_demand(body) }
        fn next_release_byte_demand(&self) -> Result<usize, ValueError> { self.inner.next_release_byte_demand() }
        fn next_depth_demand(&self) -> Result<usize, ValueError> { self.inner.next_depth_demand()?.checked_add(usize::from(!self.counted)).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "observed original owner depth overflow")) }
    }
    #[derive(semio_framework_value::FactoryPayloadRetirement)]
    struct SnapshotFactory(#[factory_child] Arc<AtomicUsize>);
    impl ArtifactOwnedValueRetirementFactory<DemoSnapshot> for SnapshotFactory {fn retire_owned_work_demand(&self,_:&DemoSnapshot)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
        fn retirement_birth_bytes(&self, _: &DemoSnapshot) -> usize { std::mem::size_of::<Observed<DemoSnapshot>>() }
        fn retire_owned_demands(&self, _: &DemoSnapshot) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_framework_value::RetirementDemand { capacity_bytes: std::mem::size_of::<Observed<DemoSnapshot>>(), depth: 1, ..Default::default() }) }
        fn retire_owned<'reply>(&self, value: &mut Option<DemoSnapshot>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
            semio_framework_value::factory_retire_framed(value, effect, reply, |value| Observed { inner: semio_framework_value::retirement::controlled::ControlledRetirement::new(value).unwrap_or_else(|_| panic!("pure supported original observed owner")), count: self.0.clone(), counted: false })
        }
        fn recover_retire_owned<'reply>(&self, _: &mut Option<DemoSnapshot>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
    }
    #[derive(semio_framework_value::FactoryPayloadRetirement)]
    struct MutationFactory(#[factory_child] Arc<AtomicUsize>);
    impl ArtifactOwnedValueRetirementFactory<DemoMutation> for MutationFactory {fn retire_owned_work_demand(&self,_:&DemoMutation)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
        fn retirement_birth_bytes(&self, _: &DemoMutation) -> usize { std::mem::size_of::<Observed<DemoMutation>>() }
        fn retire_owned_demands(&self, _: &DemoMutation) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_framework_value::RetirementDemand { capacity_bytes: std::mem::size_of::<Observed<DemoMutation>>(), depth: 1, ..Default::default() }) }
        fn retire_owned<'reply>(&self, value: &mut Option<DemoMutation>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
            semio_framework_value::factory_retire_framed(value, effect, reply, |value| Observed { inner: semio_framework_value::retirement::controlled::ControlledRetirement::new(value).unwrap_or_else(|_| panic!("pure supported original observed owner")), count: self.0.clone(), counted: false })
        }
        fn recover_retire_owned<'reply>(&self, _: &mut Option<DemoMutation>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧩️composition/🚪️open/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["retention"].as_array().unwrap() {
        let snapshots = Arc::new(AtomicUsize::new(0));
        let mutations = Arc::new(AtomicUsize::new(0));
        let source_bytes = DocumentStoreOwners::<DemoSnapshot, DemoMutation>::source_birth_bytes::<DemoSnapshotRetirementFactory, SnapshotFactory, MutationFactory, ArtifactStoreCursorDisposer<DemoSnapshot, DemoMutation>>().unwrap();
        let (owners, progress) = DocumentStoreOwners::admit_source_constructor(RetainedCloneGrant { maximum_items: 1, maximum_capacity_bytes: source_bytes, maximum_depth: 1, ..Default::default() }, || (DemoSnapshotRetirementFactory, SnapshotFactory(snapshots.clone()), MutationFactory(mutations.clone()), ArtifactStoreCursorDisposer::new())).unwrap_or_else(|_| panic!("funded original observed catalog source"));
        assert_eq!(progress.retained_capacity_bytes, source_bytes);
        let mut pages = OwnedSchemaDecodePages::try_with_credits(OwnedSchemaDecodeCredits { maximum_pages: 1, maximum_bytes: 3 }).unwrap();
        pages.admit_page(OwnedSchemaDecodePage::try_from_slice(&[1, 97, 83]).unwrap()).unwrap();
        pages.seal().unwrap();
        let expected = semio_framework_artifact_reference::ArtifactRef { artifact_id: "member-retained".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.test.member".into(), standard: "1".into(), subset: "*".into() } };
        let request = MemberOpenRequest::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), 1000, expected, None, pages, ActorId(fixture["openedActor"].as_str().unwrap().into())).admit(1).unwrap_or_else(|_| panic!("admitted request fixture"));
        let mut retained = member_open::MemberStoreOpenRetained::new(request, owners);
        let stage = row["stage"].as_str().unwrap();
        if stage != "input" {
            let history = semio_os_spr::HistoryLog {
                doc_id: "member-retained".into(),
                schema: "demo/v1".into(),
                edits: [semio_os_spr::HistoryEdit {
                    line: None,
                    id: "raw-edit".into(),
                    actor: Some("raw-actor".into()),
                    started_at: "started".into(),
                    finished_at: Some("finished".into()),
                    verb: None,
                    ops: vec![semio_os_spr::OpPayload { text: None, binary: Some(vec![0xff; 129]) }].into(),
                    inverse: Default::default(),
                    meta: Some(vec![semio_os_spr::HistoryOpMeta {
                        dependencies: vec!["dependency".into()],
                        payload_hash: Some([3; 32]),
                        origin: semio_os_spr::MutationOrigin::Transaction { initiator: semio_os_spr::ForeignTarget { artifact_id: "initiator".into(), artifact_kind: "s.test.member".into(), dialect: Some("1/*".into()) } },
                        ..Default::default()
                    }].into()),
                    lane: None,
                }].into_iter().collect(),
                composition: Some(semio_os_spr::HistoryComposition { owner: Some(("parent".into(), "slot".into(), "member-retained".into())), dialect: Some(("s.test.member".into(), "1".into(), "*".into())) }),
                ..Default::default()
            };
            retained.stage_history(history).unwrap_or_else(|_| panic!("raw decoded model stays owned before typed hydration"));
            let packed = DemoSnapshot { n: Some(7) }.encode_pack();
            let initial = DemoSnapshot::decode_pack(&packed).unwrap();
            if matches!(stage, "envelope" | "initialization") {
                let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "member-retained", initial, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).into_owners();
                retained.stage_envelope(envelope).unwrap_or_else(|_| panic!("unique parsed owner slot"));
                if stage == "initialization" {
                    let current = DemoSnapshot::decode_pack(&packed).unwrap();
                    let runtime = ArtifactStoreInitializationRuntime::new("member-retained", "demo/v1", Arc::new(current), [7; 32], ActorId(fixture["openedActor"].as_str().unwrap().into()));
                    retained.stage_runtime(runtime).unwrap_or_else(|_| panic!("unique initialized owner slot"));
                }
            } else {
                retained.stage_initial(initial).unwrap_or_else(|_| panic!("unique typed snapshot slot"));
            }
        }
        if matches!(stage, "forward" | "inverse") {
            let encoded = DemoMutation::SetN(SetN { n: 7 }).encode_op().unwrap();
            let forwards = vec![DemoMutation::decode_op(&encoded).unwrap()];
            let inverse = if stage == "inverse" { vec![DemoMutation::decode_op(&encoded).unwrap()] } else { Vec::new() };
            retained
                .stage_edit(Edit {
                    line: None,
                    id: "pending-edit".into(),
                    actor: Some("actor".into()),
                    forwards,
                    inverse: inverse.into(),
                    mutation_meta: Vec::new(),
                    verb: None,
                    sequence_number: 1,
                    started_at: "now".into(),
                    finished_at: None,
                })
                .unwrap_or_else(|_| panic!("unique partial edit slot"));
            assert!(DemoMutation::decode_op(&[0xff]).is_err(), "next malformed operation must not consume the retained edit");
        }
        let before = retained.retained_typed_owners();
        if row["cancelled"].as_bool().unwrap() {
            let cancel = semio_framework_job::root_cancel_token();
            cancel.cancel_now();
            let mut sequence = 0;
            let mut original_retained_progress_7=semio_framework_value::RetainedCloneProgress::default();
        let cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, 999, schema_test_close_grant()), cancel, || Some(1), &mut sequence, &mut original_retained_progress_7);
            assert_eq!(retained.check_step_authority(&cx), Err(MemberOpenDiagnostic::Cancelled));
        } else {
            retained.reject(if stage == "initialization" { MemberOpenDiagnostic::Initialization } else { MemberOpenDiagnostic::Malformed });
        }
        assert_eq!(retained.retained_input_bytes(), 3);
        assert_eq!(retained.retained_typed_owners(), before);
        assert_eq!(envelope_close_turn(RetainedCloneGrant::default(), |effect| retained.close_step(0, effect)).result.unwrap().progress(), RetainedCloneProgress::default());
        assert_eq!(retained.retained_typed_owners(), before);
        assert_eq!((snapshots.load(Ordering::SeqCst), mutations.load(Ordering::SeqCst)), (0, 0));
        let demand_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🧵️job/🧪️tests/🧫️fixtures/📏️close-demand/🔣️.json")).unwrap();
        let admission = demand_fixture["admissionBytes"].as_u64().unwrap() as usize;
        let mut turns = 0;
        let mut released = 0;
        let mut demands = std::collections::BTreeSet::new();
        while !retained.terminal_is_empty() {
            let copy_bytes = retained.next_copy_byte_demand().unwrap();
            let demand = semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes: retained.next_capacity_byte_demand(copy_bytes).unwrap(), release_bytes: retained.next_release_byte_demand().unwrap(), depth: retained.next_depth_demand().unwrap() };
            assert_eq!(retained.next_release_byte_demand().unwrap(), demand.release_bytes, "inquiry must retain the current phase");
            let grant = RetainedCloneGrant { maximum_capacity_bytes: admission, maximum_release_bytes: admission, ..physical_test_close_grant() };
            assert!(demand.copy_bytes <= grant.maximum_copy_bytes && demand.capacity_bytes <= grant.maximum_capacity_bytes && demand.release_bytes <= grant.maximum_release_bytes && demand.depth <= grant.maximum_depth, "member-open actual frontier exceeds independently declared admission policy");
            demands.insert((demand.copy_bytes, demand.capacity_bytes, demand.release_bytes, demand.depth));
            assert_eq!({ let denied = RetainedCloneGrant { maximum_items: 0, ..grant }; envelope_close_turn(denied, |effect| retained.close_step(denied.maximum_copy_bytes, effect)).result.unwrap() }.progress(), RetainedCloneProgress::default());
            assert_eq!(retained.next_release_byte_demand().unwrap(), demand.release_bytes);
            let step = envelope_close_turn(grant, |effect| retained.close_step(grant.maximum_copy_bytes, effect)).result.unwrap();
            assert!(step.progress().fits(grant));
            released += step.progress().released_bytes;
            if matches!(step, RetainedCloneStep::Complete(_)) { assert!(retained.terminal_is_empty()); }
            turns += 1;
            assert!(turns < 10_000, "member-open exact caller grants must converge for {}: demands={demands:?}", row["id"]);
        }
        assert_eq!(snapshots.load(Ordering::SeqCst), row["snapshots"].as_u64().unwrap() as usize, "{}", row["id"]);
        assert_eq!(mutations.load(Ordering::SeqCst), row["mutations"].as_u64().unwrap() as usize, "{}", row["id"]);
    }
}


#[semio_framework_async_macros::async_test]
async fn retained_member_publication_rejects_wrong_owner_staleness_and_cancels_without_commit() {
    let mut receiving_fixture=FixtureStoreReceiving::new(physical_test_close_grant());
    let grant = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: PREPARATION_TURN_COPY_BYTES, ..one_item_test_policy() };
    let mut member = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "same-id", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut wrong = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "same-id", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    member.install_document_store_owners_exact(retained_demo_member_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    wrong.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    member.closes_on_drop();
    wrong.closes_on_drop();
    let request = |generation, revision| MemberStoreOneItemWireRequest {
        operation: semio_framework_job::OperationId(800),
        expected_generation: generation,
        expected_revision: revision,
        actor: "member-test".into(),
        group_id: Some("cancel-group".into()),
        wire: MemberStoreOneItemWire { schema: "demo.member.json-number".into(), bytes: b"123".to_vec() },
    };
    let missing = request(wrong.generation(), wrong.content_revision_now());
    let original = missing.wire.bytes.as_ptr();
    let rejected = wrong.begin_one_item_wire_publication(missing).err().expect("missing member factory fails closed");
    assert_eq!(rejected.mutations.first().expect("rejection returns its exact admitted owners").bytes.as_ptr(), original, "rejection returns the exact input owner");
    let mut stale = member.begin_one_item_wire_publication(request(member.generation(), member.content_revision_now())).unwrap_or_else(|_| panic!("owned wire admits"));
    assert!(receiving_fixture.receive_with_work(|receiving|wrong.advance_one_item_publication(&mut *stale, 4096, grant,receiving)).is_err(), "matching schema/id/revision cannot impersonate the exact store owner");
    assert_eq!(stale.progress().completed_bytes, 0);
    let mut replacement = member.begin_member_apply_batch(semio_framework_job::OperationId(801), member.generation(), member.content_revision_now(), "member-test".into(), vec![DemoMutation::SetN(SetN { n: 9 })]).unwrap();
    for _ in 0..262_144 {
        if matches!(receiving_fixture.receive_with_work(|receiving|member.advance_apply_batch(&mut replacement, 4096, grant,receiving)).unwrap(), ArtifactStoreOneItemAdvance::Published(_, _)) {
            break;
        }
    }
    assert!(replacement.acknowledge());
    close_durable_publication(&mut replacement);
    assert!(receiving_fixture.receive_with_work(|receiving|member.advance_one_item_publication(&mut *stale, 4096, grant,receiving)).is_err());
    close_erased_member_publication(&mut *stale, grant);
    for steps in [0, 1, 3, 5] {
        let before = member.one_item_publication_identity();
        let mut cancelled = member.begin_one_item_wire_publication(request(before.0, before.1)).unwrap_or_else(|_| panic!("cancel owner admits"));
        for _ in 0..steps {
            assert!(!matches!(receiving_fixture.receive_with_work(|receiving|member.advance_one_item_publication(&mut *cancelled, 4096, grant,receiving)).unwrap(), ArtifactStoreOneItemAdvance::Published(_, _)));
        }
        cancelled.begin_close();
        close_erased_member_publication(&mut *cancelled, grant);
        assert_eq!(member.one_item_publication_identity(), before);
        assert_eq!(member.snapshot().unwrap().n, Some(9));
    }
    close_demo_artifact_store(&mut member);
    close_demo_artifact_store(&mut wrong);
}

#[semio_framework_async_macros::async_test]
async fn retained_member_group_preparation_reserves_real_history_without_partial_visibility_and_aborts_stale_owners() {
    let mut receiving_fixture=FixtureStoreReceiving::new(physical_test_close_grant());
    let grant = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: PREPARATION_TURN_COPY_BYTES, ..one_item_test_policy() };
    let mut members = [
        ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "group-first", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await,
        ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "group-second", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await,
    ];
    for member in &mut members {
        member.install_document_store_owners_exact(retained_demo_member_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
        member.closes_on_drop();
    }
    let roots = [members[0].snapshot_root(), members[1].snapshot_root()];
    let before = [members[0].one_item_publication_identity(), members[1].one_item_publication_identity()];
    let mut publications = Vec::new();
    for (index, member) in members.iter().enumerate() {
        publications.push(
            member
                .begin_one_item_wire_publication(MemberStoreOneItemWireRequest {
                    operation: semio_framework_job::OperationId(900),
                    expected_generation: before[index].0,
                    expected_revision: before[index].1,
                    actor: "group-test".into(),
                    group_id: Some("reserved-group".into()),
                    wire: MemberStoreOneItemWire { schema: "demo.member.json-number".into(), bytes: if index == 0 { b"17".to_vec() } else { b"23".to_vec() } },
                })
                .unwrap_or_else(|_| panic!("group member wire admits")),
        );
    }
    for index in 0..members.len() {
        let mut reserved = false;
        for _ in 0..262_144 {
            let step = receiving_fixture.receive_with_work(|receiving|members[index].prepare_one_item_publication(&mut *publications[index], 4096, grant,receiving)).expect("one group preparation or reservation turn");
            for other in 0..members.len() {
                assert_eq!(members[other].one_item_publication_identity(), before[other]);
                assert!(members[other].envelope().vcs.edits.is_empty());
                assert!(members[other].applied_edit_ids().is_empty());
                assert_eq!(members[other].snapshot().unwrap().n, Some(0));
                assert!(Arc::ptr_eq(&roots[other], &members[other].snapshot_root()));
            }
            if matches!(step, ArtifactStoreOneItemPreparationStep::Prepared(_, _)) {
                reserved = true;
                break;
            }
        }
        assert!(reserved, "member must reach real history and retirement reservation under maximum grant");
        assert!(receiving_fixture.receive_with_work(|receiving|members[index].advance_one_item_publication(&mut *publications[index], 4096, grant,receiving)).is_err(), "ordinary publication cannot consume a group-reserved candidate");
    }
    let mut competing = members[0].begin_member_apply_batch(semio_framework_job::OperationId(901), before[0].0, before[0].1, "other-test".into(), vec![DemoMutation::SetN(SetN { n: 99 })]).unwrap();
    for _ in 0..262_144 {
        if competing.phase() == ArtifactStoreOneItemPublicationPhase::Publishing {
            break;
        }
        receiving_fixture.receive_with_work(|receiving|members[0].advance_apply_batch(&mut competing, 4096, grant,receiving)).unwrap();
    }
    assert!(receiving_fixture.receive_with_work(|receiving|members[0].advance_apply_batch(&mut competing, 4096, grant,receiving)).is_err(), "the real reserved edit slot excludes a competing append before any visible mutation");
    close_durable_publication(&mut competing);
    members[1].invalidate_after_external_resource_change().unwrap();
    assert!(receiving_fixture.receive_with_work(|receiving|members[1].prepare_one_item_publication(&mut *publications[1], 4096, grant,receiving)).is_err(), "freshness is revalidated even after reservation");
    assert!(receiving_fixture.retire(grant.retained_grant(),|original|pump_turn(grant.retained_grant(), |effect| members[1].abort_one_item_publication(&mut *publications[0], original, effect)).expect("abort turn admitted").map_err(exit_error)).is_err(), "only the exact member can release its reservation");
    for index in 0..members.len() {
        publications[index].begin_close();
        assert_eq!(ladder(grant.retained_grant(), |effect| publications[index].close_step(effect)).result.unwrap(), RetainedCloneStep::Progress(Default::default()), "generic close cannot silently abandon live member reservations");
        for _ in 0..65_536 {
            if matches!(receiving_fixture.retire(grant.retained_grant(),|original|pump_turn(grant.retained_grant(), |effect| members[index].abort_one_item_publication(&mut *publications[index], original, effect)).expect("abort turn admitted").map_err(exit_error)).unwrap(), RetainedCloneStep::Complete(_)) {
                break;
            }
        }
        assert!(publications[index].terminal_is_empty());
        assert_eq!(members[index].snapshot().unwrap().n, Some(0));
        assert!(members[index].envelope().vcs.edits.is_empty());
        let reservation = members[index].reserve_edit_history_slot().expect("aborted group returns the exact ledger reservation");
        assert!(members[index].log.envelope.vcs.edits.cancel_reservation(reservation.history).is_ok());
        members[index].owners.displaced_retirements.release_owner_slots(reservation.rejected_owner).unwrap();
    }
    drop(roots);
    for member in &mut members {
        close_demo_artifact_store(member);
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_member_common_root_copies_history_under_grant_and_publishes_three_lanes_once() {
    let mut receiving_fixture=FixtureStoreReceiving::new(physical_test_close_grant());
    const IDENTITY_CEILING: usize = 4096 * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
    test_support::with_original_identity(|identity| test_support::block_on_original_turn(async move {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧩️composition/📬️publication/🤝️group/🧪️tests/🧫️fixtures/📚️history-cases/🔣️.json")).unwrap();
    let grant = ArtifactStoreOneItemGrant { maximum_items: fixture["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: fixture["maximumBytes"].as_u64().unwrap() as usize, ..one_item_test_policy() };
    for row in fixture["cases"].as_array().unwrap() {
        for commit in [false, true] {
            let history = row["historyEntries"].as_u64().unwrap() as usize;
            let mut members = [
                ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "group-parent", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await,
                ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "group-child", DemoSnapshot { n: Some(10) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await,
                ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "group-existing", DemoSnapshot { n: Some(100) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await,
            ];
            for (lane, member) in members.iter_mut().enumerate() {
                member.install_document_store_owners_exact(retained_demo_member_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
                for entry in 1..=history {
                    member.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: [0, 10, 100][lane] + entry as i32 })], transaction: None }, identity).await.unwrap();
                }
            }
            let before = members.each_ref().map(|member| member.one_item_publication_identity());
            let roots = members.each_ref().map(|member| member.snapshot_root());
            let mut publications: Vec<Box<dyn ErasedMemberStoreOneItemPublication>> = members.iter().enumerate().map(|(lane, member)| {
                member.begin_one_item_wire_publication(MemberStoreOneItemWireRequest {
                    operation: semio_framework_job::OperationId(917), expected_generation: before[lane].0, expected_revision: before[lane].1, actor: "actor:common-root".into(), group_id: Some("7".repeat(64)),
                    wire: MemberStoreOneItemWire { schema: "demo.member.json-number".into(), bytes: row["after"][lane].as_i64().unwrap().to_string().into_bytes() },
                }).unwrap_or_else(|_| panic!("exact retained group input admits"))
            }).collect();
            for lane in 0..3 {
                let mut prepared = false;
                for _ in 0..262_144 {
                    if matches!(receiving_fixture.receive_with_work(|receiving|members[lane].prepare_one_item_publication(&mut *publications[lane], fixture["maximumBytes"].as_u64().unwrap()as usize, grant,receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Prepared(_, _)) { prepared = true; break; }
                }
                assert!(prepared);
            }
            let mut decision = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
            let visibility = decision.view();
            let mut turns = [0usize; 3];
            for lane in 0..3 {
                assert_eq!(members[lane].stage_one_item_publication(&mut *publications[lane], &visibility, ArtifactStoreOneItemGrant { maximum_items: 0, maximum_copy_bytes: 0, ..one_item_test_policy() }).unwrap(), ArtifactStoreOneItemPreparationStep::Blocked);
                let mut staged = false;
                let mut completed = publications[lane].progress().completed_items;
                for _ in 0..65_536 {
                    assert!(publications[lane].next_group_byte_demand() <= grant.maximum_copy_bytes);
                    let step = members[lane].stage_one_item_publication(&mut *publications[lane], &visibility, grant).unwrap();
                    turns[lane] += 1;
                    let checkpoint = publications[lane].progress();
                    assert!(checkpoint.completed_items >= completed);
                    completed = checkpoint.completed_items;
                    for other in 0..3 {
                        assert_eq!(members[other].one_item_publication_identity(), before[other]);
                        assert_eq!(members[other].snapshot().unwrap().n, Some(row["before"][other].as_i64().unwrap() as i32));
                        assert_eq!(members[other].applied_edit_ids().len(), history);
                        assert_eq!(members[other].envelope().vcs.edits.len(), history);
                        assert!(Arc::ptr_eq(&roots[other], &members[other].snapshot_root()));
                    }
                    if matches!(step, ArtifactStoreOneItemPreparationStep::Prepared(_, _)) { staged = true; break; }
                }
                assert!(staged);
                assert!(turns[lane] >= history.saturating_mul(3));
            }
            let mut prepared_reads = Vec::new();
            for lane in 0..3 {
                for denied in [ArtifactStoreOneItemGrant { maximum_items: 0, ..grant }, ArtifactStoreOneItemGrant { maximum_depth: ErasedSnapshotRead::prepared_read_demands().depth - 1, ..grant }] {
                    let (read, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| members[lane].snapshot_read_erased_for_publication(&mut *publications[lane], &visibility, denied).unwrap());
                    assert!(read.is_none()); assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0)); assert!(Arc::ptr_eq(&roots[lane], &members[lane].snapshot_root()));
                }
                assert!(members[(lane + 1) % 3].snapshot_read_erased_for_publication(&mut *publications[lane], &visibility, grant).is_err());
                let (prepared, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| members[lane].snapshot_read_erased_for_publication(&mut *publications[lane], &visibility, grant).unwrap().unwrap());
                let mut prepared = prepared;
                assert_eq!(prepared.3, RetainedCloneProgress { copied_items: 1, ..Default::default() }); assert_eq!((heap.requested_bytes, heap.released_bytes), (prepared.3.retained_capacity_bytes, prepared.3.released_bytes));
                assert_eq!(prepared.0, before[lane].0 + 1);
                assert_ne!(prepared.1, before[lane].1);
                assert_eq!(prepared.2.get::<DemoSnapshot>().unwrap().n, Some(row["after"][lane].as_i64().unwrap() as i32));
                let (projection,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||members[lane].child_restore_projection_for_read(&prepared.2));
                assert!(projection.unwrap().is_empty());
                assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
                assert!(members[(lane+1)%3].child_restore_projection_for_read(&prepared.2).is_err());
                assert_eq!(members[lane].one_item_publication_identity(), before[lane]);
                prepared_reads.push(prepared);
            }
            if commit {
                assert!(decision.commit());
                for lane in 0..3 {
                    assert_eq!(members[lane].snapshot().unwrap().n, Some(row["after"][lane].as_i64().unwrap() as i32));
                    assert_eq!(members[lane].one_item_publication_identity().0, before[lane].0 + 1);
                    assert_eq!(members[lane].envelope().vcs.edits.len(), history + 1);
                    assert_eq!(members[lane].applied_edit_ids().len(), history + 1);
                    assert_eq!(members[lane].one_item_publication_identity(), (prepared_reads[lane].0, prepared_reads[lane].1));
                }
                for lane in 0..3 {
                    let (adopted, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
                        for _ in 0..128 {
                            if matches!(members[lane].adopt_one_item_publication(&mut *publications[lane], &visibility, grant).unwrap(), ArtifactStoreOneItemPreparationStep::Prepared(_, _)) { return true; }
                        }
                        false
                    });
                    assert!(adopted);
                    assert_eq!(heap.requested_bytes, fixture["decisionRequestedBytes"].as_u64().unwrap() as usize);
                    assert_eq!(heap.released_bytes, fixture["decisionReleasedBytes"].as_u64().unwrap() as usize);
                    assert!(publications[lane].acknowledge());
                    close_erased_member_publication(&mut *publications[lane], grant);
                }
            } else {
                for lane in (0..3).rev() {
                    let (_, _, snapshot, receipt) = prepared_reads.pop().unwrap();
                    assert_eq!(receipt, RetainedCloneProgress { copied_items: 1, ..Default::default() });
                    let rejected = members[(lane + 1) % 3].return_prepared_snapshot_read_erased(&mut *publications[lane], &visibility, snapshot, grant).unwrap_err();
                    assert_eq!(rejected.1.get::<DemoSnapshot>().unwrap().n, Some(row["after"][lane].as_i64().unwrap() as i32));
                    let rejected = members[lane].return_prepared_snapshot_read_erased(&mut *publications[lane], &visibility, rejected.1, ArtifactStoreOneItemGrant { maximum_items: 0, ..grant }).unwrap_err();
                    assert_eq!(rejected.0.kind,semio_framework_value::ValueRefusalKind::WorkLimit);
                    let rejected = members[lane].return_prepared_snapshot_read_erased(&mut *publications[lane], &visibility, rejected.1, ArtifactStoreOneItemGrant { maximum_depth: 0, ..grant }).unwrap_err();
                    assert_eq!(rejected.0.kind,semio_framework_value::ValueRefusalKind::DepthLimit);
                    assert_eq!(rejected.1.get::<DemoSnapshot>().unwrap().n, Some(row["after"][lane].as_i64().unwrap() as i32));
                    assert_eq!(members[lane].one_item_publication_identity(), before[lane]);
                    let returned = members[lane].return_prepared_snapshot_read_erased(&mut *publications[lane], &visibility, rejected.1, ArtifactStoreOneItemGrant { maximum_release_bytes: ErasedSnapshotRead::LEASE_ALLOCATION_BYTES, ..grant }).unwrap_or_else(|_| panic!("funded exact private lease return"));
                    assert_eq!(returned, RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: ErasedSnapshotRead::LEASE_ALLOCATION_BYTES, ..Default::default() }));
                    let quote = members[lane].returned_snapshot_read_retirement_demand().unwrap();
                    let quoted = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: quote.copy_bytes, maximum_capacity_bytes: quote.capacity_bytes, maximum_release_bytes: quote.release_bytes, maximum_depth: quote.depth };
                    let (returned_retirement, _) = pump_turn(quoted, |effect| members[lane].take_returned_snapshot_read_retirement(effect)).expect("take turn admitted").unwrap();
                    assert!(returned_retirement.is_some(), "the quote of a returned read must fund its own admission: {quote:?}");
                    if let Some(mut retirement) = returned_retirement {
                        for _ in 0..4096 {
                            if retirement.terminal_is_empty() { break; }
                            let body = retirement.next_copy_byte_demand().unwrap();
                            let step_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: retirement.next_capacity_byte_demand(body).unwrap(), maximum_release_bytes: retirement.next_release_byte_demand().unwrap(), maximum_depth: retirement.next_depth_demand().unwrap() };
                            envelope_close_turn(step_grant, |effect| retirement.close_step(step_grant.maximum_copy_bytes, effect)).result.unwrap();
                        }
                        assert!(retirement.terminal_is_empty());
                    }
                    assert!(members[lane].snapshot_read_leases_terminal_is_empty());
                }
                assert!(decision.abort());
                for lane in 0..3 {
                    for _ in 0..65_536 {
                        if matches!(receiving_fixture.retire(grant.retained_grant(),|original|pump_turn(grant.retained_grant(), |effect| members[lane].abort_one_item_publication(&mut *publications[lane], original, effect)).expect("abort turn admitted").map_err(exit_error)).unwrap(), RetainedCloneStep::Complete(_)) { break; }
                    }
                    assert!(publications[lane].terminal_is_empty());
                    assert_eq!(members[lane].one_item_publication_identity(), before[lane]);
                    assert_eq!(members[lane].snapshot().unwrap().n, Some(row["before"][lane].as_i64().unwrap() as i32));
                }
            }
            drop(prepared_reads);
            drop(roots);
            drop(publications);
            for member in &mut members {
                let mut closed = false;
                for _ in 0..262_144 {
                    let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| member.close_owned_step_cold(grant.retained_grant()).unwrap());
                    assert!(step.progress().fits(grant.retained_grant())); assert_eq!((heap.requested_bytes, heap.released_bytes), (step.progress().retained_capacity_bytes, step.progress().released_bytes));
                    if matches!(step, RetainedCloneStep::Complete(_)) { closed = true; break; }
                }
                assert!(closed && member.close_owned_terminal_is_empty());
            }
        }
    }
    identity.encode(|control| { assert!(control.owned_bytes() <= IDENTITY_CEILING); Ok::<(), semio_framework_value::ValueError>(()) }).expect("same original cumulative identity observation");
    }));
}


#[test]
fn factory_preborn_tickets_retire_sole_snapshot_weak_without_losing_upgrade_witness() {
    use semio_framework_value::FactoryRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../../🔨️modules/🌱️value/♻️retirement/🏭️factory/🧪️tests/🧫️fixtures/🔣️.json"))).unwrap();
    let row = fixture["soleSnapshotWeak"].as_array().unwrap().iter().find(|row| row["pointerBytes"].as_u64().unwrap() as usize == std::mem::size_of::<usize>()).unwrap();
    assert_eq!(std::mem::size_of::<DemoSnapshot>(), row["snapshotBytes"].as_u64().unwrap() as usize);
    assert_eq!(demo_snapshot_frame_bytes(), row["frameBytes"].as_u64().unwrap() as usize);
    let grant=physical_test_close_grant();
    for live in [false, true] {
        let mut snapshot = Some(Arc::new(DemoSnapshot { n: Some(7) }));
        let witness = Arc::new(DemoPublishedRootWitness::new());
        witness.publish(snapshot.as_ref().unwrap());
        let upgraded = witness.lock().unwrap().as_ref().and_then(std::sync::Weak::upgrade).unwrap();
        assert!(Arc::ptr_eq(&upgraded, snapshot.as_ref().unwrap()));
        drop(upgraded);
        if !live {
            let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(snapshot.take()));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        }
        let birth = witness.factory_retirement_birth_bytes();
        let ((ticket,receipt), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| { let source: Arc<dyn FactoryRetirement> = witness.clone(); let (mut target, mut reply, mut attempted) = (None, None, None); pump_turn(grant, |effect| drop(source.prepare_factory_retirement(effect, semio_framework_value::FactoryProducerReply::borrow(&mut target, &mut reply, &mut attempted).unwrap()))).expect("funded witness birth turn admitted"); let receipt = reply.take().unwrap().result.unwrap_or_else(|error| panic!("funded witness birth refused: {error}")); let mut ticket = target.take().unwrap(); if source.transfer_factory_original(ticket.as_mut()).is_err() { panic!("original alias transfer refused"); } (ticket, receipt) });
        assert_eq!((heap.requested_bytes, heap.released_bytes), (birth, 0));assert_eq!(receipt.retained_capacity_bytes,birth);assert!(receipt.fits(grant));
        let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(witness));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        let mut slot = Some(ticket);
        let mut released = 0;
        for _ in 0..16 {
            let Some(owner) = slot.as_ref() else { break; };
            let demand=semio_framework_value::factory_ticket_demands(owner,grant.maximum_copy_bytes).unwrap();
            if demand.release_bytes!=0 {
                let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{ let denied=RetainedCloneGrant { maximum_release_bytes:demand.release_bytes-1,..grant }; envelope_close_turn(denied,|effect|semio_framework_value::close_factory_ticket(&mut slot,denied.maximum_copy_bytes,effect)) });
                assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
            }
            let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||envelope_close_turn(grant,|effect|semio_framework_value::close_factory_ticket(&mut slot,grant.maximum_copy_bytes,effect)).result.unwrap());
            assert!(step.progress().fits(grant));let physical=step.progress().released_bytes;
            assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,physical));
            released += physical;
        }
        assert!(slot.is_none());
        let witness_frame = std::alloc::Layout::new::<[usize; 2]>().extend(std::alloc::Layout::new::<DemoPublishedRootWitness>()).unwrap().0.pad_to_align().size();
        assert_eq!(released, witness_frame + birth + if live { 0 } else { demo_snapshot_frame_bytes() });
        if let Some(snapshot) = snapshot {
            let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(snapshot));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, demo_snapshot_frame_bytes()));
        }
    }
}


#[test]
fn member_demo_preparation_source_prices_original_issuer_frames_and_paid_terminal_closure() {
    let grant=physical_test_close_grant();
    let source_bytes=semio_framework_value::factory_arc_birth_bytes::<DemoOneItemPreparationFactory>()+semio_framework_value::factory_arc_birth_bytes::<DemoPublishedRootWitness>()+semio_framework_value::factory_arc_birth_bytes::<DemoSnapshotRetirementFactory>()+semio_framework_value::factory_arc_birth_bytes::<DemoMutationRetirementFactory>();
    let birth=semio_framework_value::retained_clone::RetainedCloneBirthDemand {capacity_bytes:source_bytes,depth:2}.admit(grant).expect("independent source policy admits all original factory frames before construction");
    let (factory,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||Arc::new(DemoOneItemPreparationFactory::admissible()));
    assert!(birth.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(source_bytes,0));
    let factory:Arc<dyn semio_framework_value::FactoryRetirement>=factory;let mut owner=semio_framework_value::FactoryAuthority::new(factory);let mut released=0;
    for _ in 0..128 {
        if owner.terminal_is_empty(){break;}
        let demand=owner.demands(grant.maximum_copy_bytes).unwrap();
        if demand.release_bytes!=0 {
            let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{ let denied=RetainedCloneGrant {maximum_release_bytes:demand.release_bytes-1,..grant}; envelope_close_turn(denied,|effect|owner.step(denied.maximum_copy_bytes,effect)).result.unwrap() });
            assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
        }
        let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||envelope_close_turn(grant,|effect|owner.step(grant.maximum_copy_bytes,effect)).result.unwrap());
        assert!(step.progress().fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));released+=step.progress().released_bytes;
    }
    assert!(owner.terminal_is_empty());assert!(released>=source_bytes);
}


#[semio_framework_async_macros::async_test]
async fn derived_child_reads_require_the_exact_store_frontier_and_genuine_operation_or_history_fold() {
    let mut receiving_fixture=FixtureStoreReceiving::new(physical_test_close_grant());
    const IDENTITY_CEILING: usize = 201 * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
    test_support::with_original_identity(|identity| test_support::block_on_original_turn(async move {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪆️derived-read/🔣️.json")).expect("closed language-neutral origin corpus");
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "derived-source", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    let mut foreign = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "derived-foreign", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    foreign.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    let base = store.derived_snapshot_head();
    let(snapshot_owner,supplier)=original_snapshot_ports_without_representation_bounds(&store);
    assert!(Arc::ptr_eq(base.snapshot_owner(),&snapshot_owner));assert!(Arc::ptr_eq(supplier.unwrap(),store.owned_snapshot_retirement_factory().unwrap()));drop(snapshot_owner);
    let operation = DemoMutation::SetN(SetN { n: 9 });
    let derived = store.derive_reference_provisional_snapshot(&base, &operation).expect("genuine source").expect("applicable operation");
    <DemoMutation as Mutation<DemoSnapshot>>::retire_cold(operation);
    assert_eq!(derived.snapshot().n, Some(9));
    assert_eq!(store.snapshot_ref().n, Some(0));
    assert!(foreign.snapshot_read_derived(&derived).is_err(), "same concrete type and event numbers do not grant another Store authority");
    let read = store.snapshot_read_derived(&derived).expect("exact Store source");
    let actual = read.get::<DemoSnapshot>().expect("complete concrete derived projection");
    assert!(std::ptr::eq(actual, derived.snapshot()));
    assert_eq!(actual.n, Some(9));
    let portable: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(derived.snapshot())).expect("own portable JSON output");
    assert_eq!(portable, fixture["derived"]);
    assert_eq!(portable, serde_json::to_value(derived.snapshot()).expect("independent complete Serde output"));
    drop(read);
    store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 6 })], transaction: None }, identity).await.expect("actual event publication");
    assert!(store.snapshot_read_derived(&derived).is_err(), "a prior derived source cannot be relabelled with the new frontier");
    drive_retirement_terminal(admit_demo_alias_retirement(&store,derived.into_snapshot_owner()));
    drive_retirement_terminal(admit_demo_alias_retirement(&store,base.into_snapshot_owner()));
    let mut replay = Some(store.begin_derived_report_replay(protocol::HistoryInputDrafts::new(), None).expect("genuine history replay"));
    let owner = replay.as_ref().expect("retained replay") as *const _;
    let plan = replay.as_ref().unwrap().plan.as_ref().unwrap() as *const _;
    let registry = replay.as_ref().unwrap().registry.identity();
    assert!(store.finish_derived_report_replay(&mut replay).is_err(), "unfinished admission retains its actual owner");
    assert_eq!(owner, replay.as_ref().expect("unfinished replay retained") as *const _);
    assert_eq!(plan, replay.as_ref().unwrap().plan.as_ref().unwrap() as *const _);
    assert_eq!(registry, replay.as_ref().unwrap().registry.identity());
    loop {
        let demand=replay.as_ref().unwrap().planning_retirement_demands(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES).unwrap();
        let grant=physical_test_close_grant();
        assert!(demand.copy_bytes<=grant.maximum_copy_bytes && demand.capacity_bytes<=grant.maximum_capacity_bytes && demand.release_bytes<=grant.maximum_release_bytes && demand.depth<=grant.maximum_depth);
        if matches!(receiving_fixture.receive_with_work(|receiving|store.step_derived_report_replay(replay.as_mut().expect("retained replay"), grant, receiving,64,&mut || false)).expect("own actual ledger"),ReplayStep::Finished(_)) {break;}
    }
    assert!(foreign.finish_derived_report_replay(&mut replay).is_err(), "foreign finishing cannot consume the source owner");
    assert_eq!(owner, replay.as_ref().expect("foreign-refused replay retained") as *const _);
    assert_eq!(registry, replay.as_ref().unwrap().registry.identity());
    assert_eq!(replay.as_ref().unwrap().replay.as_ref().unwrap().state.as_ref().unwrap().n, Some(6));
    let (result, head) = store.finish_derived_report_replay(&mut replay).expect("sealed completed replay");
    assert!(replay.is_none());
    let head = head.expect("complete actual history projection");
    assert_eq!(head.snapshot().n, Some(6));
    let portable: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(head.snapshot())).expect("own portable history JSON output");
    assert_eq!(portable, fixture["published"]);
    assert_eq!(portable, serde_json::to_value(head.snapshot()).expect("independent complete history Serde output"));
    assert!(Arc::ptr_eq(head.snapshot_owner(), result.state().expect("same replay result")));
    assert!(foreign.snapshot_read_derived(&head).is_err());
    let mut result = result;
    let state = result.take_state().expect("the replay result still aliases its reached projection");
    result.retire_unscheduled().expect("the inspected replay retires from its own quoted demands");
    drive_retirement_terminal(admit_demo_alias_retirement(&store,state));
    drive_retirement_terminal(admit_demo_alias_retirement(&store,head.into_snapshot_owner()));
    let mut stale = Some(store.begin_derived_report_replay(protocol::HistoryInputDrafts::new(), None).expect("second actual replay"));
    let owner = stale.as_ref().expect("retained stale replay") as *const _;
    let plan = stale.as_ref().unwrap().plan.as_ref().unwrap() as *const _;
    let registry = stale.as_ref().unwrap().registry.identity();
    store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 7 })], transaction: None }, identity).await.expect("new actual frontier");
    assert!(store.finish_derived_report_replay(&mut stale).is_err(), "stale admission cannot consume the actual replay owner");
    assert_eq!(owner, stale.as_ref().expect("stale replay retained") as *const _);
    assert_eq!(plan, stale.as_ref().unwrap().plan.as_ref().unwrap() as *const _);
    assert_eq!(registry, stale.as_ref().unwrap().registry.identity());
    assert!(stale.as_ref().unwrap().replay.is_none(), "stale planning never begins projection work");
    drop(stale);
    let checkpoint_case=&fixture["checkpointRead"];
    assert_eq!(store.snapshot_ref().n,checkpoint_case["checkpoint"]["n"].as_i64().map(|value|value as i32));
    store.dispatch(ArtifactCommand::CommitCheckpoint{message:None,authors:Vec::new()},identity).await.expect("actual selected checkpoint publication");
    let checkpoint_id=store.envelope().vcs.checkpoints[0].id.clone();
    store.dispatch(ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:checkpoint_case["live"]["n"].as_i64().unwrap()as i32})],transaction:None},identity).await.expect("distinct live frontier after checkpoint");
    let grant=physical_test_close_grant();
    let birth=semio_os_store_engine::lifted_store::ArtifactStore::<DemoSnapshot,DemoMutation>::derived_checkpoint_preview_admission_demands();
    let birth_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:birth.copy_bytes,maximum_capacity_bytes:birth.capacity_bytes,maximum_release_bytes:birth.release_bytes,maximum_depth:birth.depth};
    for denied in [RetainedCloneGrant{maximum_items:0,..birth_grant},RetainedCloneGrant{maximum_copy_bytes:birth.copy_bytes-1,..birth_grant},RetainedCloneGrant{maximum_depth:0,..birth_grant}]{assert!(store.begin_derived_checkpoint_preview(&checkpoint_id,denied).unwrap().is_none());}
    let(mut preview,birth_receipt)=store.begin_derived_checkpoint_preview(&checkpoint_id,birth_grant).expect("actual checkpoint source").expect("exact checkpoint source frame");
    assert_eq!(birth_receipt,semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:birth.copy_bytes,..Default::default()});
    assert!(store.finished_history_preview_read_demands(&preview).is_err(),"unfinished checkpoint cannot issue a read");
    for _ in 0..100_000{
        if preview.finished{break}
        receiving_fixture.receive_with_work(|receiving|store.step_derived_checkpoint_preview(&mut preview,&checkpoint_id,grant,receiving,&mut||false)).expect("fold exact checkpoint ledger");
    }
    assert!(preview.finished,"checkpoint source reaches its exact selected state");
    let selected=preview.state.as_ref().expect("finished selected checkpoint");
    let selected_pointer=Arc::as_ptr(selected);
    assert_eq!(selected.n,checkpoint_case["checkpoint"]["n"].as_i64().map(|value|value as i32));
    assert_eq!(store.snapshot_ref().n,checkpoint_case["live"]["n"].as_i64().map(|value|value as i32));
    assert_ne!(selected_pointer,store.snapshot_ref()as*const DemoSnapshot);
    let portable:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(selected.as_ref())).unwrap();
    assert_eq!(portable,checkpoint_case["checkpoint"]);
    assert_eq!(portable,serde_json::to_value(selected.as_ref()).expect("independent selected projection output"));
    let demand=store.finished_history_preview_read_demands(&preview).unwrap();
    let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let mut selected_read=None;
    for axis in checkpoint_case["underfundedAxes"].as_array().unwrap(){
        let mut denied=exact;
        match axis.as_str().unwrap(){"items"=>denied.maximum_items-=1,"copy"=>denied.maximum_copy_bytes-=1,"depth"=>denied.maximum_depth-=1,_=>panic!("unknown original read grant axis")}
        let frontier=(preview.cursor,preview.operation,preview.progress);
        let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||store.admit_finished_history_preview_read(&preview,&mut selected_read,denied).unwrap());
        assert_eq!(step.progress(),RetainedCloneProgress::default());
        assert!(selected_read.is_none());
        assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
        assert_eq!(frontier,(preview.cursor,preview.operation,preview.progress));
        assert_eq!(Arc::as_ptr(preview.state.as_ref().unwrap()),selected_pointer);
    }
    assert_eq!(foreign.admit_finished_history_preview_read(&preview,&mut selected_read,exact).is_ok(),checkpoint_case["admission"]["foreign"].as_bool().unwrap());
    assert!(selected_read.is_none());
    let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||store.admit_finished_history_preview_read(&preview,&mut selected_read,exact).unwrap());
    assert!(step.progress().fits(exact));
    assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    assert_eq!(selected_read.is_some(),checkpoint_case["admission"]["genuine"].as_bool().unwrap());
    let read=selected_read.as_ref().unwrap();
    assert_eq!(read.get()as*const DemoSnapshot,selected_pointer);
    assert_ne!(read.get()as*const DemoSnapshot,store.snapshot_ref()as*const DemoSnapshot);
    assert!(read.commit_authority_matches(preview.generation,preview.revision));
    store.dispatch(ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:checkpoint_case["next"]["n"].as_i64().unwrap()as i32})],transaction:None},identity).await.expect("actual next frontier revokes captured issuer");
    assert!(!selected_read.as_ref().unwrap().commit_authority_matches(preview.generation,preview.revision));
    let mut stale_read=None;
    assert!(store.finished_history_preview_read_demands(&preview).is_err());
    assert_eq!(store.admit_finished_history_preview_read(&preview,&mut stale_read,exact).is_ok(),checkpoint_case["admission"]["stale"].as_bool().unwrap());
    assert!(stale_read.is_none());
    assert_eq!(Arc::as_ptr(preview.state.as_ref().unwrap()),selected_pointer);
    let mut read_source={let read=selected_read.take().unwrap();let mut admission=read.source_admission().unwrap_or_else(|_|panic!("actual selected read close source"));for _ in 0..16{if admission.phase()=="ready"{break;}pump_turn(grant,|effect|admission.advance(effect)).expect("source stage turn admitted").result.expect("actual selected read close source stage");}let mut output=None;pump_turn(grant,|effect|admission.take_output(&mut output,effect)).expect("source publication turn admitted").result.expect("actual selected read close source publication");output.expect("actual selected read close source output")};
    while !read_source.terminal_is_empty(){envelope_close_turn(grant,|effect|read_source.close_step(grant.maximum_copy_bytes,effect)).result.expect("controlled original selected read return");}
    let mut preview=Some(preview);
    let mut preview_retirement=None;
    while preview.is_some(){
        if let Some((owner,progress))=receiving_fixture.receive(|native|native.with_effect(grant,64,|native,effect|native.with_retirement(grant,|original|store.retire_derived_history_preview_controlled(&mut preview,effect,original))).and_then(|done|done.unwrap_or(Ok(None)))).expect("actual preview input close"){
            assert!(progress.fits(grant));preview_retirement=Some(owner);
        }
    }
    while preview_retirement.is_some(){
        receiving_fixture.receive(|native|native.with_retirement(grant,|original|envelope_close_turn(grant,|effect|semio_framework_value::close_factory_ticket_controlled(&mut preview_retirement,grant.maximum_copy_bytes,effect,original)).result)).expect("actual selected snapshot and registry close");
    }

    close_demo_artifact_store(&mut store);
    close_demo_artifact_store(&mut foreign);
    identity.encode(|control| { assert!(control.owned_bytes() <= IDENTITY_CEILING); Ok::<(), semio_framework_value::ValueError>(()) }).expect("same original cumulative identity observation");
    }));
}

#[semio_framework_async_macros::async_test]
async fn apply_undo_redo_transfers_each_snapshot_root_to_one_exact_retirement_owner() {
    const IDENTITY_CEILING: usize = 201 * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
    test_support::with_original_identity(|identity| test_support::block_on_original_turn(async move {
    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let genesis = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "exact-tail-transfer", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(complete_test_catalog(DocumentStoreOwners::admit_source_constructor(physical_test_close_grant(), || (ExactDemoSnapshotRetirementFactory(Arc::clone(&completed)), ExactDemoInitialSnapshotRetirementFactory(Arc::clone(&genesis)), DemoMutationRetirementFactory, ArtifactStoreCursorDisposer::<DemoSnapshot, DemoMutation>::new())))).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 7 })], transaction: None }, identity).await.expect("apply");
    store.dispatch(ArtifactCommand::Undo, identity).await.expect("undo");
    store.dispatch(ArtifactCommand::Redo, identity).await.expect("redo");
    assert_eq!(store.snapshot_ref().n, Some(7));
    close_demo_artifact_store(&mut store);
    assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 2, "post-apply and post-redo allocations retire exactly once");
    assert_eq!(genesis.load(std::sync::atomic::Ordering::SeqCst), 1, "the retained pre-redo tail is the envelope's exact genesis allocation");
    identity.encode(|control| { assert!(control.owned_bytes() <= IDENTITY_CEILING); Ok::<(), semio_framework_value::ValueError>(()) }).expect("same original cumulative identity observation");
    }));
}

/// 🪪️ Drains one operation wire source through the production prepared-operation cursor into its exact bytes.
fn drain_operation_wire(source: prepared_operation_wire::ArtifactPreparedOperationSource<'_>) -> Vec<u8> {
    let mut cursor = prepared_operation_wire::ArtifactPreparedOperationCursor::default();
    let mut bytes = Vec::new();
    for _ in 0..1 << 20 {
        let mut span = [0u8; 64];
        let capacity = cursor.next_capacity_byte_demand().expect("operation wire capacity demand");
        let turn = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: capacity, maximum_release_bytes: 0, maximum_depth: canonical_edit::ARTIFACT_CANONICAL_JSON_DEPTH };
        let step = pump_turn(turn, |effect| cursor.advance(source, &mut span, effect)).expect("operation wire turn admitted").unwrap_or_else(|error| panic!("operation wire turn refused: {}", error.reason));
        bytes.extend_from_slice(&span[..step.written_bytes]);
        if step.complete { break; }
    }
    let demand = cursor.retirement_demands().expect("operation wire retirement demand");
    let closing = RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1), ..Default::default() };
    pump_turn(closing, |effect| cursor.close(effect)).expect("operation wire close turn admitted").expect("operation wire cursor closes");
    bytes
}

#[test]
fn the_canonical_operation_wire_of_every_demo_leaf_is_the_header_and_the_independent_serde_document() {
    let semantic = prepared_operation_wire::ArtifactOperationWire::<DemoMutation>::semantic::<DemoSnapshot>();
    let schemaless = prepared_operation_wire::ArtifactOperationWire::<DemoMutation>::canonical();
    for (mutation, kind) in [
        (DemoMutation::SetN(SetN { n: 7 }), "set-n"),
        (DemoMutation::AddN(AddN { delta: -3 }), "add-n"),
        (DemoMutation::DeleteN(DeleteN {}), "delete-n"),
        (DemoMutation::AssignN(AssignN { n: Some(2) }), "assign-n"),
        (DemoMutation::AssignN(AssignN { n: None }), "assign-n"),
    ] {
        let mut expected = b"op".to_vec();
        expected.extend_from_slice(&serde_json::to_vec(&mutation).expect("serde oracle"));
        assert_eq!(drain_operation_wire(semantic.source(&mutation).expect("a Tree mutation has a canonical wire")), expected, "{mutation:?}");
        assert_eq!(drain_operation_wire(schemaless.source(&mutation).expect("a Tree mutation has a canonical wire")), expected, "{mutation:?}");
        assert_eq!(semantic.schema(&mutation), Some(("n", kind)), "{mutation:?}");
        assert_eq!(schemaless.schema(&mutation), None);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_store_without_a_catalog_cannot_author_and_a_catalog_alone_gives_it_the_canonical_wire() {
    const IDENTITY_CEILING: usize = 201 * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
    test_support::with_original_identity(|identity| test_support::block_on_original_turn(async move {
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "catalog-wire", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    assert!(store.operation_wire().is_none(), "a bare store holds no wire");
    let refusal = store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 3 })], transaction: None }, identity).await.expect_err("a store that received neither a catalog nor a wire cannot author");
    assert!(format!("{refusal:?}").contains("authoring requires an installed canonical operation wire or an original domain codec"), "{refusal:?}");
    store.install_document_store_owners_exact(demo_base_store_owners()).unwrap_or_else(|(error, _)| panic!("funded base catalog install refused: {error}"));
    assert!(store.operation_wire().is_some(), "the catalog carries the canonical wire of its mutation vocabulary");
    store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 3 })], transaction: None }, identity).await.expect("a catalog store authors through the wire its catalog carried");
    let (forward_rows, _) = store.authored_edit_operation_bytes(identity).expect("rows author").expect("the applied edit has rows");
    let mut expected = b"op".to_vec();
    expected.extend_from_slice(&serde_json::to_vec(&DemoMutation::SetN(SetN { n: 3 })).expect("serde oracle"));
    assert_eq!(forward_rows, vec![expected]);
    close_demo_artifact_store(&mut store);
    }));
}

#[semio_framework_async_macros::async_test]
async fn a_store_with_no_preparation_factory_authors_apply_undo_redo_and_its_rows_through_its_installed_canonical_wire() {
    const IDENTITY_CEILING: usize = 201 * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
    test_support::with_original_identity(|identity| test_support::block_on_original_turn(async move {
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "canonical-wire", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_operation_wire(prepared_operation_wire::ArtifactOperationWire::semantic::<DemoSnapshot>());
    store.install_document_store_owners_exact(demo_base_store_owners()).unwrap_or_else(|(error, _)| panic!("funded base catalog install refused: {error}"));
    store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 7 })], transaction: None }, identity).await.expect("apply authors through the canonical wire");
    let (forward_wires, inverse_wires) = store.authored_edit_operation_bytes(identity).expect("rows author").expect("the applied edit has rows");
    let (forwards, inverses, meta) = store.edit_mutations().expect("the applied edit");
    let oracle = |rows: Vec<&DemoMutation>| rows.into_iter().map(|row| { let mut bytes = b"op".to_vec(); bytes.extend_from_slice(&serde_json::to_vec(row).expect("serde oracle")); bytes }).collect::<Vec<_>>();
    assert_eq!(forward_wires, oracle(forwards.iter().collect()));
    assert_eq!(inverse_wires, oracle((0..inverses.len()).map(|index| inverses.get(index).expect("inverse row")).collect()));
    assert_eq!(forward_wires.len(), 1);
    assert!(meta[0].payload_hash.is_some() && meta[0].mutation_id.is_some(), "the authored identity and payload hash are minted from the wire");
    store.dispatch(ArtifactCommand::Undo, identity).await.expect("undo");
    assert_eq!(store.snapshot_ref().n, Some(0));
    store.dispatch(ArtifactCommand::Redo, identity).await.expect("redo");
    assert_eq!(store.snapshot_ref().n, Some(7));
    close_demo_artifact_store(&mut store);
    }));
}

#[semio_framework_async_macros::async_test]
async fn store_close_waits_for_a_live_snapshot_read_then_retires_its_returned_owner() {
    const IDENTITY_CEILING: usize = 201 * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
    test_support::with_original_identity(|identity| test_support::block_on_original_turn(async move {
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "live-reader-close", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 9 })], transaction: None }, identity).await.expect("apply");
    let read = store.snapshot_read().expect("exact live snapshot read");
    let mut blocked = false;
    for _ in 0..4_096 {
        let grant = RetainedCloneGrant { maximum_copy_bytes: 512, ..physical_test_close_grant() };
        match SpaceMember::close_owned_step_cold(&mut store, grant).expect("store close advances to the reader boundary") {
            RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default() => { blocked = true; break; }
            RetainedCloneStep::Progress(progress) => assert!(progress.fits(grant)),
            RetainedCloneStep::Complete(_) => panic!("a live snapshot read must retain its exact root"),
        }
    }
    assert!(blocked, "store close observes the live reader before detaching its current root");
    drop(read);
    close_demo_artifact_store(&mut store);
    identity.encode(|control| { assert!(control.owned_bytes() <= IDENTITY_CEILING); Ok::<(), semio_framework_value::ValueError>(()) }).expect("same original cumulative identity observation");
    }));
}

#[test]
fn returned_snapshot_read_releases_an_alias_before_the_displaced_root_and_retires_a_unique_fallback() {
    use semio_framework_value::{factory::SharedOriginalStorage, native_decoding::OriginalEffectReply};
    let grant = physical_test_close_grant();
    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let canonical = SharedOriginalStorage::from_cold(DemoSnapshot { n: Some(1) });
    let factory = ExactDemoSnapshotRetirementFactory(Arc::clone(&completed));
    let mut original = Some(canonical.alias());
    let (mut displaced, progress) = envelope_close_turn(grant, |effect| semio_framework_value::factory_retire_snapshot(&factory, &mut original, effect)).result.expect("counted original cursor birth is funded");
    assert!(original.is_none());
    assert_eq!(progress.retained_capacity_bytes, std::mem::size_of::<ExactDemoSnapshotRetirement>());
    assert_eq!(close_granted(&mut *displaced, grant).progress(), RetainedCloneProgress::default());
    let admit = |original| {
        let mut original = Some(original);
        let mut issuer: Option<Arc<dyn ArtifactOwnedValueRetirementFactory<DemoSnapshot>>> = Some(Arc::new(DemoInitialSnapshotRetirementFactory));
        let (mut owner, mut answer) = (None, None);
        pump_turn(grant, |effect| {
            let reply = OriginalEffectReply::borrow(&mut answer).expect("vacant admission reply");
            let _ = ReturnedSnapshotReadRetirement::admit_original_into(&mut original, &mut issuer, &mut owner, effect, reply).expect("admit original returned read");
        }).expect("returned read admission effect");
        assert!(original.is_none() && issuer.is_none());
        assert_eq!(answer.expect("returned read admission receipt").unwrap().progress().retained_capacity_bytes, ReturnedSnapshotReadRetirement::<DemoSnapshot>::constructor_capacity_bytes());
        owner
    };
    let mut returned = admit(canonical);
    let close_returned = |returned: &mut Option<Box<dyn ErasedSnapshotRetirement>>| envelope_close_turn(grant, |effect| artifact_retirement_box_close_step(returned, grant.maximum_copy_bytes, effect)).result.expect("close returned read");
    let first = close_returned(&mut returned).progress();
    assert_eq!((first.copied_items, first.retained_capacity_bytes, first.released_bytes), (1, 0, 0));
    assert!(returned.as_ref().is_some_and(|owner| !owner.terminal_is_empty()), "original factory capability remains separately owned");
    for _ in 0..32 {
        if returned.is_none() { break; }
        let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| close_returned(&mut returned));
        let progress = step.progress();
        assert!(progress.fits(grant));
        assert_eq!((allocated, released), (progress.retained_capacity_bytes, progress.released_bytes));
    }
    assert!(returned.is_none());
    drive_retirement_terminal(displaced);
    assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 1);
    let unique = admit(SharedOriginalStorage::from_cold(DemoSnapshot { n: Some(2) }));
    drive_retirement_terminal(unique.expect("funded unique returned read"));
}


#[semio_framework_async_macros::async_test]
async fn store_close_releases_a_returned_read_before_its_displaced_root() {
    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let genesis = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "returned-before-displaced", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(fixture_authoring_catalog(physical_test_close_grant(), ExactDemoSnapshotRetirementFactory(Arc::clone(&completed)), ExactDemoInitialSnapshotRetirementFactory(Arc::clone(&genesis)), DemoMutationRetirementFactory)).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    let read = store.snapshot_read().expect("read captures the pre-edit root");
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 9 })], transaction: None }).await.expect("apply displaces the captured root");
    drop(read);
    close_demo_artifact_store(&mut store);
    assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 1, "the edited current root retires exactly once");
    assert_eq!(genesis.load(std::sync::atomic::Ordering::SeqCst), 1, "the displaced pre-edit root is the envelope's exact retained genesis allocation");
}

#[semio_framework_async_macros::async_test]
async fn member_archive_references_require_the_exact_current_store_read() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️archive-read-cases.json")).unwrap();
    let expected = |name: &str| fixture["cases"][name].as_bool().unwrap().then_some(1);
    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let genesis = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "archive-owner", DemoSnapshot { n: Some(fixture["before"]["value"].as_i64().unwrap() as i32) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(fixture_authoring_catalog(physical_test_close_grant(), ExactDemoSnapshotRetirementFactory(Arc::clone(&completed)), ExactDemoInitialSnapshotRetirementFactory(Arc::clone(&genesis)), DemoMutationRetirementFactory)).unwrap_or_else(|(error,_)|panic!("test catalog refused: {error}"));
    let mut sibling = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "archive-sibling", DemoSnapshot { n: Some(fixture["before"]["value"].as_i64().unwrap() as i32) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    sibling.install_document_store_owners_exact(fixture_authoring_catalog(physical_test_close_grant(), ExactDemoSnapshotRetirementFactory(Arc::clone(&completed)), ExactDemoInitialSnapshotRetirementFactory(Arc::clone(&genesis)), DemoMutationRetirementFactory)).unwrap_or_else(|(error,_)|panic!("sibling catalog refused: {error}"));
    let old = SpaceMember::snapshot_read_erased_now(&store).expect("current read");
    let mut output = [semio_os_spr::ByteReference { root: [0; 32], byte_size: 0 }];
    assert_eq!(SpaceMember::archive_byte_references_for_read(&store, &old, &mut output, &mut |_| true), expected("current"));
    assert_eq!(output[0], semio_os_spr::ByteReference { root: [fixture["before"]["rootByte"].as_u64().unwrap() as u8; 32], byte_size: fixture["before"]["extent"].as_u64().unwrap() });
    let attempts = std::cell::Cell::new(0);
    assert_eq!(SpaceMember::archive_byte_references_for_read(&sibling, &old, &mut output, &mut |_| { attempts.set(attempts.get()+1); true }), expected("foreign"));
    assert_eq!(attempts.get(), 0);
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: fixture["after"]["value"].as_i64().unwrap() as i32 })], transaction: None }).await.expect("replace snapshot");
    assert_eq!(SpaceMember::archive_byte_references_for_read(&store, &old, &mut output, &mut |_| { attempts.set(attempts.get()+1); true }), expected("stale"));
    assert_eq!(attempts.get(), 0);
    let fresh = SpaceMember::snapshot_read_erased_now(&store).expect("replacement read");
    assert_eq!(SpaceMember::archive_byte_references_for_read(&store, &fresh, &mut output, &mut |_| true), expected("fresh"));
    assert_eq!(output[0], semio_os_spr::ByteReference { root: [fixture["after"]["rootByte"].as_u64().unwrap() as u8; 32], byte_size: fixture["after"]["extent"].as_u64().unwrap() });
    assert_eq!(SpaceMember::archive_byte_references_for_read(&store, &fresh, &mut output, &mut |_| { store.revoke_snapshot_read_authority(); true }), expected("revokedDuringRead"));
    drop(old); drop(fresh);
    close_demo_artifact_store(&mut store); close_demo_artifact_store(&mut sibling);
}

#[semio_framework_async_macros::async_test]
async fn erased_member_snapshot_read_releases_its_alias_before_the_live_current_root() {
    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let genesis = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "erased-live-reader", DemoSnapshot { n: Some(3) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(fixture_authoring_catalog(physical_test_close_grant(), ExactDemoSnapshotRetirementFactory(Arc::clone(&completed)), ExactDemoInitialSnapshotRetirementFactory(Arc::clone(&genesis)), DemoMutationRetirementFactory)).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    let grant = physical_test_close_grant();
    let mut read = Some(SpaceMember::snapshot_read_erased_now(&store).expect("erased member read"));
    let (retirement, admission) = pump_turn(grant, |effect| SpaceMember::retire_snapshot_read_erased(&mut store, &mut read, effect)).expect("erased read receives its effect").expect("erased read admission is funded by its grant");
    assert!(read.is_none() && admission.fits(grant));
    let mut retirement = retirement;
    let step = envelope_close_turn(grant, |effect| artifact_retirement_box_close_step(&mut retirement, grant.maximum_copy_bytes, effect)).result.expect("erased read releases its alias");
    assert!(step.progress().fits(grant) && step.progress().copied_items == 1);
    let retirement = retirement.expect("actual factory capability remains separately owned after alias release");
    assert!(!retirement.terminal_is_empty());
    drive_retirement_terminal(retirement);
    close_demo_artifact_store(&mut store);
    assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 0, "the initial current alias owns no distinct snapshot allocation");
    assert_eq!(genesis.load(std::sync::atomic::Ordering::SeqCst), 1, "the envelope retires the exact initial allocation once");
}

#[semio_framework_async_macros::async_test]
async fn retained_genesis_aliases_retire_each_decoded_allocation_once() {
    let text = include_str!("../../🧫️fixtures/🌱️retained-genesis-aliases/🔣️.json");
    let fixture: serde_json::Value = serde_json::from_str(text).expect("independent fixture oracle");
    let neutral = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("first-party neutral fixture");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&semio_framework_pack_json::to_dsl_value(&neutral))).unwrap(), fixture);
    for case in fixture["cases"].as_array().unwrap() {
        let snapshots = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let genesis = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut store = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", case["name"].as_str().unwrap(), DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
        store.install_document_store_owners_exact(fixture_authoring_catalog(physical_test_close_grant(), ExactDemoSnapshotRetirementFactory(Arc::clone(&snapshots)), ExactDemoInitialSnapshotRetirementFactory(Arc::clone(&genesis)), DemoMutationRetirementFactory)).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
        let commands = case["commands"].as_array().unwrap();
        let mut tail = None;
        for (index, command) in commands.iter().enumerate() {
            if index + 1 == commands.len() && case["tailReader"].as_bool().unwrap_or(false) {
                tail = Some(store.snapshot_read().expect("registered external reader of the root the last edit displaces"));
            }
            let command = match command.as_str().unwrap() { "apply" => ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 7 })], transaction: None }, "applyNext" => ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 8 })], transaction: None }, "undo" => ArtifactCommand::Undo, "redo" => ArtifactCommand::Redo, other => panic!("unknown neutral command {other}") };
            test_support::dispatch_test_command(&mut store, command).await.expect("neutral command executes");
        }
        assert_eq!(serde_json::to_value(store.snapshot_ref()).unwrap(), case["final"]);
        let read = case["liveReader"].as_bool().unwrap_or(false).then(|| store.snapshot_read().expect("registered external reader"));
        if read.is_some() || tail.is_some() {
            let blocked = close_stalls_at_reader_boundary(&mut store);
            assert!(blocked);
            assert!(!SpaceMember::close_owned_terminal_is_empty(&store));
            assert_eq!(genesis.load(std::sync::atomic::Ordering::SeqCst), 0);
        }
        drop(read);
        drop(tail);
        close_demo_artifact_store(&mut store);
        assert_eq!(snapshots.load(std::sync::atomic::Ordering::SeqCst) as u64, case["snapshotRetirements"].as_u64().unwrap());
        assert_eq!(genesis.load(std::sync::atomic::Ordering::SeqCst) as u64, case["genesisRetirements"].as_u64().unwrap());
    }
}

/// 🚧️ Drives a store close under the authored physical policy until a funded turn reaches its live external reader boundary.
fn close_stalls_at_reader_boundary(store: &mut ArtifactStore<DemoSnapshot, DemoMutation>) -> bool {
    let copy = physical_test_close_grant().maximum_copy_bytes;
    for _ in 0..16_384 {
        store.close_owned_demands(copy).expect("current independent Store close frontier");
        let grant = physical_test_close_grant();
        match store.close_owned_step_cold(grant).expect("store close advances to the reader boundary") {
            RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default() => {  return true },
            RetainedCloneStep::Progress(progress) => assert!(progress.fits(grant)),
            RetainedCloneStep::Complete(_) => panic!("a live snapshot read must retain its exact root"),
        }
    }
    false
}


fn original_snapshot_ports_without_representation_bounds<P,M>(store:&semio_os_store_engine::lifted_store::ArtifactStore<P,M>)->(Arc<P>,Result<&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,ValueError>)
where P:Clone+ToValue+FromValue+Send+Sync+'static,M:semio_os_spr::StoreMutationFor<P>,
{(store.snapshot_owner(),store.owned_snapshot_retirement_factory())}
