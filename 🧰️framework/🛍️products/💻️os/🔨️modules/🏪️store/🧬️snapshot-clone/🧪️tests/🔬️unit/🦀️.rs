use super::*;
use semio_framework_pack_json::ArtifactCanonicalJsonNode;
use crate::effect_fixture::{invoked as fx,prime};
use semio_framework_value::testing::settled;

#[test]
fn snapshot_publication_original_build_frontiers_preserve_native_pointers_and_paid_cancellation(){
    prime();
    use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📦️assembly/🔣️.json")).unwrap();
    let frame_bytes=law["preparationTurnBytes"].as_u64().unwrap() as usize;
    let grant=ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:frame_bytes,maximum_capacity_bytes:frame_bytes,maximum_release_bytes:262144,maximum_depth:4096};
    let frontier=|owner:&RetainedClonePreparation<u64,BirthMutation,BirthEdit>| {
        owner.build_stage as usize + owner.assembly.as_ref().map_or(0, |assembly| {
            1 + usize::from(assembly.publication_post.is_some()) + usize::from(assembly.publication_inverse.is_some())
        })
    };
    for stop in 0..=law["originalFrontiers"].as_array().unwrap().len(){
        let authority=Arc::new(ArtifactStoreOneItemLiveAuthority::mint(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), [0;32], 0, 1, semio_os_spr::HybridLogicalTimestamp::new(1,0), "actor α\0😀".into(), None, None, None));
        let((mutation,inverse),initial)=observe(||(BirthMutation{text:"forward α\0😀".repeat(8192)},vec![BirthMutation{text:"first inverse".repeat(8192)},BirthMutation{text:"second inverse".repeat(8192)}]));
        let forward_pointer=mutation.text.as_ptr();let inverse_pointer=inverse[0].text.as_ptr();
        let((source,_,_),source_birth)=observe(||semio_framework_value::testing::admit_owned_source(mutation,ArcLease::new(Arc::clone(&authority))));
        let mut owner=RetainedClonePreparation::<u64,BirthMutation,BirthEdit>{pending_base:None,pending_base_close:None,pending_mutation_close:None,pending_mutation:None,pending_mutation_authority:None,pending_mutation_authority_close:None,edit:None,source:None,clone_cursor:None,clone_handoff:None,copied:Some(7),edit_cursor:None,foreign_step_presence:None,inverse:Some(inverse),assembly:None,build_stage:0,mutation:Some(source),authority:Some(Arc::clone(&authority)),mutation_retirement:None,snapshot_retirement:None,source_admission:None,source_projection:StagedProjection::default(),mutation_admission:None,mutation_projection:StagedProjection::default(),clone_reply:ReplyStash::default(),mutation_reply:ReplyStash::default(),copied_close:None,inverse_close:None,authority_close:None,factory_close:None,footprint:ArtifactStoreOneItemFootprint{retained_bytes:usize::MAX,work_items:2},retained_capacity_bytes:0,maximum_depth:4096,checkpoint:Default::default(),ownership:Default::default(),last_work:0,seal_base:Default::default(),phase:RetainedClonePreparationPhase::Build,cancelled:false,closing:false};
        let mut births=source_birth.requested_bytes;let mut releases=source_birth.released_bytes;
        for _ in 0..100000 {
            let current = frontier(&owner);
            if current == stop { break; }
            let assembly_birth = (owner.build_stage == 4 && owner.assembly.is_none())
                .then(frame_birth::<OriginalPublicationAssembly<u64, BirthMutation>>);
            let turn = assembly_birth.map_or(grant, |birth| {
                assert!(birth.fits(grant.retained_grant()));
                ArtifactStoreOneItemGrant {
                    maximum_copy_bytes: birth.copied_bytes,
                    maximum_capacity_bytes: birth.retained_capacity_bytes,
                    ..grant
                }
            });
            let denied = if assembly_birth.is_some() {
                ArtifactStoreOneItemGrant { maximum_capacity_bytes: turn.maximum_capacity_bytes - 1, ..turn }
            } else {
                ArtifactStoreOneItemGrant { maximum_copy_bytes:0, maximum_capacity_bytes:0, maximum_release_bytes:0, maximum_depth:0, ..turn }
            };
            let (advanced, heap) = observe(|| fx(denied.retained_grant(), |effect| owner.build_sealer(denied, effect)).unwrap());
            assert!(!advanced);
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            assert_eq!(frontier(&owner), current);
            let (advanced, heap) = observe(|| fx(turn.retained_grant(), |effect| owner.build_sealer(turn, effect)).unwrap());
            assert!(advanced);
            let receipt = owner.ownership;
            assert!(receipt.fits(turn.retained_grant()));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
            births += heap.requested_bytes;
            releases += heap.released_bytes;
            if let Some(source) = owner.mutation.as_ref() {
                if let Ok(original) = source.try_borrow() { assert_eq!(original.get().text.as_ptr(), forward_pointer); }
            }
            if let Some(original) = owner.pending_mutation.as_ref() { assert_eq!(original.text.as_ptr(), forward_pointer); }
            if let Some(assembly) = owner.assembly.as_ref() {
                if let Some(inverse) = assembly.publication_inverse.as_ref() { assert_eq!(inverse.remaining()[0].text.as_ptr(), inverse_pointer); }
                if let Some(post) = assembly.publication_post.as_ref() { assert_eq!(**post, 7); }
            }
        }
        assert_eq!(frontier(&owner), stop);
        owner.begin_close();
        for _ in 0..100000{if owner.terminal_is_empty(){break;}let(step,heap)=observe(||settled(fx(grant.retained_grant(),|e|owner.close_step(e))).result.unwrap());let receipt=step.progress();assert!(receipt.fits(grant.retained_grant()));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));births+=heap.requested_bytes;releases+=heap.released_bytes;}
        assert!(owner.terminal_is_empty());let(_,heap)=observe(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(releases,initial.requested_bytes+births);
    }
}

#[test]
fn snapshot_clone_does_not_refuse_a_spent_turn_remainder() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️lifecycle/🔣️.json")).unwrap();
    for row in fixture["cloneTurnAdmission"].as_array().unwrap() {
        let number = |key: &str| row[key].as_u64().unwrap() as usize;
        let remaining = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: number("remainingCopyBytes"), maximum_capacity_bytes: number("turnCapacityBytes"), maximum_depth: 64, ..Default::default() };
        let ceiling = RetainedCloneGrant { maximum_copy_bytes: number("turnCopyBytes"), ..remaining };
        let demand = RetirementDemand { copy_bytes: number("demandCopyBytes"), capacity_bytes: number("demandCapacityBytes"), depth: 2, ..Default::default() };
        let result = snapshot_clone_turn_admitted(remaining, demand, ceiling, || Ok(demand));
        let outcome = match result {
            Ok(true) => "admitted",
            Ok(false) => "blocked",
            Err(error) => {
                assert_eq!(error.kind, ValueRefusalKind::OwnershipLimit);
                assert!(error.message.starts_with(fixture["largeCapacity"]["expectedCode"].as_str().unwrap()));
                "refused"
            }
        };
        assert_eq!(outcome, row["outcome"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn lifecycle_fixture_is_schema_first() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️lifecycle/🔣️.json")).expect("retained clone preparation fixture");
    assert_eq!(fixture["cases"].as_array().expect("lifecycle cases").len(), 6);
    assert!(fixture["largeCapacity"]["stringByteLength"].as_u64().expect("large string byte length") > fixture["grant"]["maximumBytes"].as_u64().expect("per-turn byte grant"));
    assert_eq!(fixture["largeCapacity"]["expectedCode"], "retained-clone.step-grant-too-small");
    let maximum = fixture["grant"]["maximumBytes"].as_u64().unwrap() as usize;
    for grant in [RetainedCloneGrant::one_capacity_turn(maximum, 64), RetainedCloneGrant::one_payload_turn(maximum, 64), RetainedCloneGrant::one_release_turn(maximum, 64)] {
        assert_eq!(grant.maximum_capacity_bytes + grant.maximum_copy_bytes + grant.maximum_release_bytes, fixture["grant"]["combinedCapacityCopyAndReleaseMaximum"].as_u64().unwrap() as usize);
    }
}

#[test]
fn snapshot_clone_original_inline_custody_observes_exact_granted_birth_work_and_release() {
    prime();
    fn run<T: RetireOwned>(value: T) {
        let mut original = Some(value);
        let mut owner = None;
        let initial = pending::demands(&original, &owner, 0).unwrap();
        assert_eq!(initial.copy_bytes, size_of::<T>());
        let below = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: initial.copy_bytes.saturating_sub(1), maximum_depth: initial.depth, ..Default::default() };
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| fx(below, |e| pending::close(&mut original, &mut owner, e)).unwrap_or_else(|_| panic!("original inline close refused")).unwrap());
        assert_eq!(step.progress(), RetainedCloneProgress::default());
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert!(original.is_some());
        for _ in 0..100_000 {
            if original.is_none() && owner.is_none() {
                let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(owner.take()));
                assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
                return;
            }
            let (demand, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
                let body = pending::demands(&original, &owner, 0).unwrap().copy_bytes;
                pending::demands(&original, &owner, body).unwrap()
            });
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            assert!(demand.copy_bytes + demand.capacity_bytes + demand.release_bytes <= 4096);
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let (zero, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| fx(RetainedCloneGrant { maximum_items: 0, ..grant }, |e| pending::close(&mut original, &mut owner, e)).unwrap_or_else(|_| panic!("original inline close refused")).unwrap());
            assert_eq!(zero.progress(), RetainedCloneProgress::default());
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| fx(grant, |e| pending::close(&mut original, &mut owner, e)).unwrap_or_else(|_| panic!("original inline close refused")).unwrap());
            assert!(step.progress().fits(grant));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (step.progress().retained_capacity_bytes, step.progress().released_bytes));
            if grant.maximum_copy_bytes > 0 && grant.maximum_release_bytes == 0 { assert_eq!(heap.released_bytes, 0); }
        }
        panic!("snapshot clone original inline custody did not close under exact demands");
    }
    run(7u64);
    run("original\0Ä🧩".to_string());
    run((0..33).collect::<Vec<u32>>());
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct BirthEdit;
struct BirthCursor;
struct BirthMutation { pub text: String }
semio_framework_value::artifact_retire_struct!(BirthMutation { text });
impl ArtifactCanonicalJson for BirthMutation {}
impl ArtifactCanonicalJsonTree for BirthMutation {
    fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::Object(1))}
    fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{if ordinal==0{Ok(&self.text)}else{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original birth mutation has one field"))}}
    fn canonical_tree_key(&self,ordinal:usize)->Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>,ValueError>{if ordinal==0{Ok("text".into())}else{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original birth mutation has one key"))}}
}
static BIRTH_PREFLIGHT_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
impl RetainedCloneEdit<u64, BirthMutation> for BirthEdit {
    type Cursor = BirthCursor;
    fn preflight(&self, _: &BirthMutation, _: HistoryLane) -> Result<ArtifactStoreOneItemFootprint, &'static str> {
        BIRTH_PREFLIGHT_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(ArtifactStoreOneItemFootprint { work_items: 1, retained_bytes: 16384 })
    }
    fn begin_demand(&self) -> RetainedCloneBirthDemand { RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 } }
    fn snapshot_cursor_birth_demand(&self) -> RetainedCloneBirthDemand { self.begin_demand() }
    fn begin(&self, grant: RetainedCloneGrant) -> Result<(BirthCursor, RetainedCloneProgress), ValueError> { Ok((BirthCursor, self.begin_demand().admit(grant)?)) }
}
impl RetainedCloneEditCursor<u64, BirthMutation> for BirthCursor {
    fn next_work_demand(&self,_:RetainedCloneRef<'_,u64>,_:&u64,_:RetainedCloneRef<'_,BirthMutation>,_:usize)->Result<u64,ValueError>{unreachable!()}
    fn foreign_step_presence(&self)->bool{false}
    fn advance_demands(&self, _: RetainedCloneRef<'_, u64>, _: &u64, _: RetainedCloneRef<'_, BirthMutation>, _: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { unreachable!() }
    fn advance(&mut self, _: RetainedCloneRef<'_, u64>, _: &mut u64, _: RetainedCloneRef<'_, BirthMutation>, _: usize, _: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneEditStep, ValueError> { unreachable!() }
    fn take_inverse(&mut self) -> Option<Vec<BirthMutation>> { None }
    fn cancel(&mut self) {}
    fn begin_close(&mut self) -> bool { true }
    fn close_step(&mut self, _: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { Ok(RetainedCloneStep::Complete(Default::default())) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn terminal_is_empty(&self) -> bool { true }
}

#[test]
fn snapshot_clone_preparation_birth_returns_original_request_before_domain_work() {
    prime();
    use semio_framework_value_snapshot_read::SnapshotReadRegistryHandle;
use semio_os_store_one_item_publication::ArtifactStoreOneItemLiveAuthority;
    use semio_framework_trace::observe_heap_allocations_on_this_thread;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎟️preparation-birth/🔣️.json")).unwrap();
    BIRTH_PREFLIGHT_CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
    let factory = RetainedClonePreparationFactory::new(Arc::new(BirthEdit), Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<BirthMutation>::default()), Arc::new(semio_framework_value::factory::SharedValueRetirementFactory::<u64>::default()), 64).unwrap();
    let registry = SnapshotReadRegistryHandle::new();
    let root = Arc::new(7u64);
    let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("original registry admission"));
    let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint(semio_framework_job::OperationId(1), semio_framework_job::Generation(3), [0;32], 0, 1, semio_os_spr::HybridLogicalTimestamp::new(1, 0), "original actor".into(), None, None, None));
    let (mutation, original_heap) = observe_heap_allocations_on_this_thread(|| BirthMutation { text: "original α\0😀".into() });
    let mutation_pointer = mutation.text.as_ptr();
    let mut request = ArtifactStoreOneItemPreparationRequest { operation: semio_framework_job::OperationId(1), generation: semio_framework_job::Generation(3), base_revision: [0;32], lane: HistoryLane::Document, authority: Arc::clone(&authority), base: SnapshotRead::new(Arc::clone(&root), lease), mutation, mutation_retirement:Arc::clone(&factory.mutation_retirement),snapshot_retirement:Arc::clone(&factory.snapshot_retirement) };
    let (demand, heap) = observe_heap_allocations_on_this_thread(|| factory.begin_demand(&request.mutation, request.lane).unwrap());
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0,0));
    assert_eq!(demand.capacity_bytes, size_of::<RetainedClonePreparation<u64, BirthMutation, BirthEdit>>());
    let grant = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 3, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 97, maximum_depth: 7 };
    for currency in law["refusals"].as_array().unwrap() {
        let denied = match currency.as_str().unwrap() { "items" => ArtifactStoreOneItemGrant { maximum_items: 0, ..grant }, "capacity" => ArtifactStoreOneItemGrant { maximum_capacity_bytes: demand.capacity_bytes-1, ..grant }, "depth" => ArtifactStoreOneItemGrant { maximum_depth: 0, ..grant }, _ => unreachable!() };
        let (result, heap) = observe_heap_allocations_on_this_thread(|| factory.begin(request, denied));
        request = result.err().unwrap().1;
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0,0));
        assert_eq!(request.mutation.text.as_ptr(), mutation_pointer);
        assert!(std::ptr::eq(request.base.get(), root.as_ref()));
        assert!(Arc::ptr_eq(&request.authority, &authority));
        assert_eq!(BIRTH_PREFLIGHT_CALLS.load(std::sync::atomic::Ordering::Relaxed), law["preflight"]["afterRefusalCalls"].as_u64().unwrap() as usize);
    }
    let (result, heap) = observe_heap_allocations_on_this_thread(|| factory.begin(request, grant));
    let (mut owner, birth) = result.map_err(|(error,_)| error).unwrap();
    assert!(birth.fits(grant.retained_grant()));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (demand.capacity_bytes,0));
    assert_eq!(birth.retained_capacity_bytes, demand.capacity_bytes);
    assert_eq!((birth.copied_bytes, birth.released_bytes), (0,0));
    assert_eq!(BIRTH_PREFLIGHT_CALLS.load(std::sync::atomic::Ordering::Relaxed), law["preflight"]["afterBirthCalls"].as_u64().unwrap() as usize);
    owner.begin_close();
    let mut births = birth.retained_capacity_bytes;
    let mut released = 0;
    for _ in 0..10000 {
        if owner.terminal_is_empty() { break; }
        let copy = owner.next_close_copy_byte_demand().unwrap();
        let grant = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_close_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: owner.next_close_release_byte_demand().unwrap(), maximum_depth: owner.next_close_depth_demand().unwrap() };
        let (step, heap) = observe_heap_allocations_on_this_thread(|| settled(fx(grant.retained_grant(), |e| owner.close_step(e))).result.unwrap());
        assert!(step.progress().fits(grant.retained_grant()));
        assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));
        births += heap.requested_bytes;
        released += heap.released_bytes;
    }
    assert!(owner.terminal_is_empty());
    let frame_grant = RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: demand.capacity_bytes, maximum_depth: 1, ..Default::default() };
    let (_, heap) = observe_heap_allocations_on_this_thread(|| drop(owner));
    assert_eq!((heap.requested_bytes,heap.released_bytes),(0,frame_grant.maximum_release_bytes));
    released += heap.released_bytes;
    assert_eq!(released, original_heap.requested_bytes+births);
}

impl config_apply::ConfigApplyMutation<u64> for u64 {
    fn exchange(self, post: &mut u64) -> Result<Self, (ValueError, Self)> { Ok(std::mem::replace(post, self)) }
}

#[test]
fn fresh_config_cursor_first_close_fits_its_quoted_grant() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/config-first-close.json")).unwrap();
    let full = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let (mut cursor, _) = config_apply::ConfigApplyEdit::<u64, u64>::new().begin(full).unwrap();
    assert!(cursor.begin_close());
    for turn in 0..fixture["maximumTurns"].as_u64().unwrap() {
        if cursor.terminal_is_empty() { break; }
        let copy = cursor.next_close_copy_byte_demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: cursor.next_close_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: cursor.next_close_release_byte_demand().unwrap(), maximum_depth: cursor.next_close_depth_demand().unwrap() };
        let step = fx(grant, |effect| cursor.close_step(effect)).unwrap();
        assert!(step.progress().fits(grant));
        if turn == 0 { assert_eq!(step.progress().copied_items, fixture["firstCopiedItems"].as_u64().unwrap() as usize); }
    }
    assert!(cursor.terminal_is_empty());
}
