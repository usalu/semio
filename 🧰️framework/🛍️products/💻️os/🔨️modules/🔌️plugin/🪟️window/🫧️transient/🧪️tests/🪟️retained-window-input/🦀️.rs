//! 🧪️ Retained work reads the exact captured window transient generation.

use semio_framework_value::RetainedCloneStep;
use std::sync::Arc;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_window_transient::window_transient::{CapturedWindowMutationIssuer, ErasedWindowTransientPublication, ErasedWindowTransientStoreOwner, transfer_owners_birth_demands, TypedWindowTransientStoreOwner, WindowTransientAuthority, WindowTransientMutation, WindowTransientOwner, WindowTransientOwnerBundle, WindowTransientOwnerRegistry, WindowTransientSnapshot, WindowTransientStore};
use semio_framework::{Fault, ViewModel};
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin_window_config_registry::{WindowRegistry, fits};
use semio_os_kernel as store;
use semio_plugin_transient_publication::transient_publication::transient_store_disposer;
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value_testing_admission::{bank_run,EffectBank,Wallet};
fn bank()->EffectBank{EffectBank::new(Wallet::from_profile(&serde_json::json!({"items":1<<16,"copyBytes":1<<28,"capacityBytes":1<<28,"releaseBytes":1<<28,"depth":1<<16,"fuel":1<<20})))}
/// 🏦️ Runs one result-shaped owner turn under exactly `grant`, charging the work it performed.
fn funded<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,E>)->Result<T,E>{
    match bank_run(&mut bank(),grant,1<<16,|effect|{let before=effect.performed_work();let result=run(effect);let work=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work})}).0{RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>panic!("funded window turn stayed pending")}
}
/// 🏦️ Runs one poll-shaped owner turn under exactly `grant`.
fn polled<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<T,E>)->Result<T,E>{
    match bank_run(&mut bank(),grant,1<<16,run).0{RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>panic!("funded window turn stayed pending")}
}
/// 🏦️ Runs one owner turn as the original effect of a fresh original caller turn and returns its output with the whole heap of that turn, loan and effect machinery included; `None` means admission refused the turn before the owner ran.
macro_rules! observed{($grant:expr,|$effect:ident| $body:expr)=>{
    crate::window_mutation_tests::tests::original_step_turn_observed($grant,|$effect|{let before=$effect.performed_work();let out=$body;(out,RetainedCloneStep::Progress(Default::default()),$effect.performed_work()-before)})
}}
/// 🧵️ Runs one owner turn as the original effect of a fresh original caller turn quoted exactly `grant`, so its retirement fields carry their producer invocation; `None` means admission refused the turn before the owner ran.
fn original_turn<T>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->(T,u128))->Option<T>{
    crate::window_mutation_tests::tests::original_step_turn(grant,|effect|{let(value,work)=run(effect);(value,RetainedCloneStep::Progress(Default::default()),work)})
}
/// 🏦️ [`funded`] under an original caller turn.
fn funded_original<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,E>)->Result<T,E>{
    original_turn(grant,|effect|{let before=effect.performed_work();let result=run(effect);(result,effect.performed_work()-before)}).expect("the original turn admitted the quoted grant")
}
/// 🏦️ [`polled`] under an original caller turn.
fn polled_original<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<T,E>)->Result<T,E>{
    original_turn(grant,|effect|match run(effect){RetainedWorkPoll::Complete(turn)=>(turn.result,turn.work),RetainedWorkPoll::Pending{..}=>panic!("original window turn stayed pending")}).expect("the original turn admitted the quoted grant")
}
/// 🧵️ Advances one publication inside a native Store receiving turn of the original caller and pays its receipt.
fn advance_turn(registry:&mut WindowTransientOwnerRegistry,publication:&mut dyn ErasedWindowTransientPublication,grant:store::os_store::one_item::ArtifactStoreOneItemGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance,semio_plugin_ownership::bounded_ownership::PluginLifecyclePrimary>{
    use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance;
    let source_grant=cx.retained_grant();
    for _ in 0..4_096{
        semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(cx,semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(),source_grant).unwrap();
        let retained=cx.retained_grant();let mut scope=None;let mut out=None;
        if cx.with_native_receiving(&mut scope,|receiving,_|{out=Some(registry.advance(&mut *publication,grant,receiving));Ok(())}).expect("the fixture opens a native Store receiving turn"){
            let advance=out.expect("native Store step ran");
            let ownership=match &advance{Ok(ArtifactStoreOneItemAdvance::PreparationProgress(_,ownership))|Ok(ArtifactStoreOneItemAdvance::Published(_,ownership))=>*ownership,_=>Default::default()};
            cx.consume_receiving_retained(retained,ownership).expect("the fixture pays the Store receipt");
            return advance;
        }
    }
    panic!("the fixture never opened a native Store receiving turn")
}

fn original_transient_grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 } }

#[test]
fn window_config_paged_registry_actual_transient_partition_custody() {
    let fixture: serde_json::Value = serde_json::json!({"addresses": ["window/😀", "window/", "window/λ", "window/a"], "maximumPageBytes": 4096, "addressRepeat": 17, "owningCopies": 2});
    let copies = fixture["owningCopies"].as_u64().unwrap() as usize;
    let (mut registry, birth) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
        let mut registry = WindowTransientOwnerRegistry::for_document_generation(9);
        registry.register::<ReplacementWindow>().unwrap();
        for address in fixture["addresses"].as_array().unwrap() {
            for ordinal in 0..copies {
                let address = format!("{}/{ordinal:06}", address.as_str().unwrap().repeat(fixture["addressRepeat"].as_u64().unwrap() as usize));
                drop(registry.owners.get_mut(ReplacementWindow::WINDOW_KIND_ID).unwrap().as_mut().unwrap().capture(&address, 9).unwrap());
            }
        }
        registry
    });
    let mut allocated = birth.requested_bytes;
    let mut released = birth.released_bytes;
    let mut turns = 0;
    while !registry.terminal_is_empty() {
        let body = fixture["maximumPageBytes"].as_u64().unwrap() as usize;
        let demand = registry.retirement_demands(body).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(body), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let mut denied = vec![RetainedCloneGrant { maximum_items: 0, ..grant }];
        if demand.copy_bytes > 0 { denied.push(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }); }
        if demand.capacity_bytes > 0 { denied.push(RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant }); }
        if demand.release_bytes > 0 { denied.push(RetainedCloneGrant { maximum_release_bytes: demand.release_bytes - 1, ..grant }); }
        if demand.depth > 0 { denied.push(RetainedCloneGrant { maximum_depth: demand.depth - 1, ..grant }); }
        for denied in denied {
            let Some((step, heap)) = observed!(denied, |effect| registry.close_step(effect)) else { continue };
            assert_eq!(step.unwrap().progress(), Some(RetainedCloneProgress::default()));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        }
        let (step, heap) = observed!(grant, |effect| registry.close_step(effect)).expect("the quoted grant admits the close turn");
        let progress = step.unwrap().progress().unwrap();
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        allocated += heap.requested_bytes;
        released += heap.released_bytes;
        turns += 1;
        assert!(turns < 2_000_000);
    }
    assert_eq!(allocated, released);
    let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(registry));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, fixture["terminalDropBytes"].as_u64().unwrap() as usize));
}

#[test]
fn retained_window_input_preserves_owner_generation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️retained-window-input/🔣️.json")).unwrap();
    let mut identities = std::collections::BTreeSet::new();
    let mut digests = std::collections::BTreeSet::new();
    let mut owner = WindowTransientStore::<ReplacementWindow>::new(Default::default());
    let owners=ReplacementWindow::build_owners();let factory=owners.state_retirement.clone();
    for row in fixture["cases"].as_array().unwrap() {
        let snapshot = WindowTransientSnapshot {
            window_id: row["windowId"].as_str().unwrap().into(),
            window_kind_id: if row["windowKindId"] == "canvas" { "canvas" } else { "world" },
            generation: row["generation"].as_u64().unwrap(),
            document_generation: row["documentGeneration"].as_u64().unwrap(),
            mutation_issuer:CapturedWindowMutationIssuer::capture(owners.mutation_retirement.clone()),
            snapshot: owner.current_read_erased().unwrap(),
        };
        assert_eq!(snapshot.generation(), row["generation"].as_u64().unwrap());
        let digest = semio_plugin_job::test_window_transient_context_identity(Some(&snapshot));
        let duplicate=snapshot.try_duplicate().unwrap();
        assert_eq!(digest, semio_plugin_job::test_window_transient_context_identity(Some(&duplicate)));
        crate::window_mutation_tests::tests::close_with(duplicate,||{let demand=owner.maintenance_returned_reads_demands(4096).unwrap();polled_original(quoted(demand,1),|effect|owner.maintenance_returned_reads_step(&factory,effect)).unwrap();});
        assert_ne!(digest, semio_plugin_job::test_window_transient_context_identity(None));
        digests.insert(digest);
        identities.insert((snapshot.window_id().to_owned(), snapshot.window_kind_id().to_owned(), snapshot.generation(), snapshot.document_generation()));
        crate::window_mutation_tests::tests::close_with(snapshot,||{let demand=owner.maintenance_returned_reads_demands(4096).unwrap();polled_original(quoted(demand,1),|effect|owner.maintenance_returned_reads_step(&factory,effect)).unwrap();});
    }
    assert_eq!(identities.len(), fixture["expectedUniqueOwners"].as_u64().unwrap() as usize);
    assert_eq!(digests.len(), identities.len());
    let mut disposer = transient_store_disposer::<_, semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::PublicationTransientMutation>(ReplacementWindow::build_owners().state_retirement);
    for _ in 0..128 {
        if matches!(disposer.close_step_cold(&mut owner, original_transient_grant()).unwrap(), PluginLifecycleStep::Complete(_)) {
            break;
        }
    }
    assert!(disposer.terminal_is_empty(&owner));
}

struct ReplacementWindow;

impl WindowTransientOwner for ReplacementWindow {
    fn owners_birth_demands()->RetirementDemand{transfer_owners_birth_demands::<Self::State,Self::Mutation>()}
    const WINDOW_KIND_ID: &'static str = "canvas";
    type State = semio_plugin_testing_fixtures_publication::publication_fixture::transient::PublicationTransient;
    type Mutation = semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::PublicationTransientMutation;

    fn build_owners() -> WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        semio_plugin_testing_fixtures_publication::window_transient_owners::owners()
    }
}

struct SameKindDifferentWindow;

impl WindowTransientOwner for SameKindDifferentWindow {
    const WINDOW_KIND_ID: &'static str = ReplacementWindow::WINDOW_KIND_ID;
    type State = <ReplacementWindow as WindowTransientOwner>::State;
    type Mutation = <ReplacementWindow as WindowTransientOwner>::Mutation;
    fn owners_birth_demands() -> RetirementDemand { ReplacementWindow::owners_birth_demands() }
    fn build_owners() -> WindowTransientOwnerBundle<Self::State, Self::Mutation> { ReplacementWindow::build_owners() }
}

fn retained_window_input_replacement_rejects_old_authority_and_publication_body(cx: &mut semio_framework_job::StepContext<'_>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️retained-window-input/🔣️.json")).unwrap();
    let expected = &fixture["documentReplacement"];
    let borrow = &fixture["borrowCommitted"];
    let document_generation = borrow["documentGeneration"].as_u64().unwrap();
    let wrong_generation = borrow["wrongDocumentGeneration"].as_u64().unwrap();
    let mut old = WindowTransientOwnerRegistry::default();
    assert!(old.borrow_committed::<ReplacementWindow>("canvas-left", document_generation).is_none());
    old.register::<ReplacementWindow>().unwrap();
    assert!(old.borrow_committed::<ReplacementWindow>("canvas-left", document_generation).is_none());
    assert!(old.borrow_committed::<ReplacementWindow>("canvas-left", wrong_generation).is_none());
    let view = |id: &str| ViewModel {
        window_id: Some(id.into()),
        window_instances: ["canvas-left", "canvas-right"].map(|id| semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: "canvas".into() }).into(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let mutation = |id: &str, revision| WindowTransientMutation::of::<ReplacementWindow>(id, semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::change_publication_transient::ChangePublicationTransient { revision }.into());
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };
    for (id, revision) in expected["before"].as_object().unwrap() {
        let authority = old.capture(Some(&view(id))).unwrap().unwrap();
        let mut publication = old.begin(semio_framework_job::OperationId(1), &authority, mutation(id, revision.as_u64().unwrap())).unwrap();
        for _ in 0..1024 {
            if matches!(advance_turn(&mut old, publication.as_mut(), grant, cx).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
                assert!(publication.acknowledge());
                break;
            }
        }
        publication.begin_close();
        for _ in 0..1024 {
            if matches!(polled_original(grant.retained_grant(),|effect|publication.close_step(grant.retained_grant().maximum_copy_bytes,effect)).unwrap(), RetainedCloneStep::Complete(_)) {
                break;
            }
        }
        assert!(publication.terminal_is_empty());
        let observed=old.capture(Some(&view(id))).unwrap().unwrap();
        let ((generation, borrowed), allocation) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| old.borrow_committed::<ReplacementWindow>(id, document_generation).unwrap());
        assert_eq!(allocation.requested_bytes, borrow["requestedBytes"].as_u64().unwrap() as usize);
        assert_eq!(generation, observed.generation);
        assert_eq!(borrowed.revision, revision.as_u64().unwrap());
        assert!(old.borrow_committed::<ReplacementWindow>(id, wrong_generation).is_none());
        assert_eq!(old.borrow_committed::<SameKindDifferentWindow>(id, document_generation).is_none(), borrow["sameKindDifferentOwnerReturnsNone"].as_bool().unwrap());
        assert!(old.borrow_committed::<ReplacementWindow>(borrow["missingWindow"].as_str().unwrap(), document_generation).is_none());
        assert_eq!(observed.snapshot.get::<ReplacementWindow>().unwrap().revision, revision.as_u64().unwrap()); crate::window_mutation_tests::tests::close_with(observed,||{let demand=old.maintenance_demands(4096).unwrap();funded_original(quoted(demand,1),|effect|old.maintenance_step(effect)).unwrap();}); crate::window_mutation_tests::tests::close_with(authority,||{let demand=old.maintenance_demands(4096).unwrap();funded_original(quoted(demand,1),|effect|old.maintenance_step(effect)).unwrap();});
    }
    for (id, revision) in expected["before"].as_object().unwrap() {
        assert_eq!(old.borrow_committed::<ReplacementWindow>(id, document_generation).unwrap().1.revision, revision.as_u64().unwrap());
    }
    let authority = old.capture(Some(&view("canvas-left"))).unwrap().unwrap();
    let mut pending = old.begin(semio_framework_job::OperationId(2), &authority, mutation("canvas-left", 9)).unwrap();
    let mut replacement = WindowTransientOwnerRegistry::for_document_generation(expected["documentGeneration"].as_u64().unwrap());
    replacement.register::<ReplacementWindow>().unwrap();
    let rejected=replacement.begin(semio_framework_job::OperationId(3),&authority,mutation("canvas-left",9)).err().unwrap(); assert!(!expected["oldPublicationAccepted"].as_bool().unwrap()); crate::window_mutation_tests::tests::close_original(rejected.mutation);
    assert!(advance_turn(&mut replacement, pending.as_mut(), grant, cx).is_err());
    for _ in 0..1024 {
        if matches!(polled_original(grant.retained_grant(),|effect|pending.close_step(grant.retained_grant().maximum_copy_bytes,effect)).unwrap(), RetainedCloneStep::Complete(_)) {
            break;
        }
    }
    assert!(pending.terminal_is_empty());
    let actual: serde_json::Map<String, serde_json::Value> = expected["after"]
        .as_object()
        .unwrap()
        .keys()
        .map(|id| {
            let snapshot = replacement.capture(Some(&view(id))).unwrap().unwrap().snapshot;
            assert_eq!(snapshot.document_generation(), 1);
            let result=(id.clone(),serde_json::json!(snapshot.get::<ReplacementWindow>().unwrap().revision)); crate::window_mutation_tests::tests::close_with(snapshot,||{let demand=replacement.maintenance_demands(4096).unwrap();funded_original(quoted(demand,1),|effect|replacement.maintenance_step(effect)).unwrap();}); result
        })
        .collect();
    assert_eq!(serde_json::Value::Object(actual), expected["after"]);
    crate::window_mutation_tests::tests::close_with(authority,||{let demand=old.maintenance_demands(4096).unwrap();funded_original(quoted(demand,1),|effect|old.maintenance_step(effect)).unwrap();});
    for registry in [&mut old, &mut replacement] {
        assert_eq!(funded(RetainedCloneGrant { maximum_items: 0, ..original_transient_grant() },|effect|registry.close_step(effect)).unwrap(), PluginLifecycleStep::Progress(Default::default()));
        assert!(!registry.terminal_is_empty());
        for _ in 0..2048 {
            if matches!(funded_original(original_transient_grant(),|effect|registry.close_step(effect)).unwrap(), PluginLifecycleStep::Complete(_)) {
                break;
            }
        }
        assert!(registry.terminal_is_empty());
    }
}

#[doc(hidden)]
pub fn quoted(demand:RetirementDemand,items:usize)->RetainedCloneGrant {
    RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:demand.copy_bytes.max(4096),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1)}
}

struct PausedPartitionDisposer {
    pub paused: Arc<std::sync::atomic::AtomicBool>,
    pub inner: Option<Box<dyn ArtifactOwnedDisposer<WindowTransientStore<ReplacementWindow>>>>,
}

impl ArtifactOwnedDisposer<WindowTransientStore<ReplacementWindow>> for PausedPartitionDisposer {
    fn close_step(&mut self, owner: &mut WindowTransientStore<ReplacementWindow>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault> {
        if self.paused.load(std::sync::atomic::Ordering::Acquire) {
            return Ok(PluginLifecycleStep::AwaitingInput { reason: "original paused transient disposer" });
        }
        let Some(inner) = self.inner.as_mut() else {
            return Ok(PluginLifecycleStep::Progress(Default::default()));
        };
        if inner.terminal_is_empty(owner) {
            let released_bytes = inner.terminal_frame_release_bytes().ok_or_else(|| Fault::from("inner transient disposer has no original physical frame authority"))?;
            self.inner = None;
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }));
        }
        inner.close_step(owner, effect)
    }

    fn retirement_demands(&self, owner: &WindowTransientStore<ReplacementWindow>, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.inner.as_ref() {
            None => Ok(Default::default()),
            Some(inner) if inner.terminal_is_empty(owner) => Ok(RetirementDemand { release_bytes: inner.terminal_frame_release_bytes().unwrap_or_default(), depth: 1, ..Default::default() }),
            Some(inner) => inner.retirement_demands(owner, body),
        }
    }

    fn terminal_is_empty(&self, _: &WindowTransientStore<ReplacementWindow>) -> bool {
        self.inner.is_none() && !self.paused.load(std::sync::atomic::Ordering::Acquire)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.inner.is_none().then_some(std::mem::size_of::<Self>())
    }
}
#[test]
fn retained_window_input_retirement_reaches_later_partitions_and_kinds() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️retained-window-input/🔣️.json")).unwrap();
    let fairness = &fixture["retirementFairness"];
    let paused = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut owner = TypedWindowTransientStoreOwner::<ReplacementWindow>::laws_born(ReplacementWindow::build_owners());
    for id in fairness["owners"].as_array().unwrap() {
        owner.laws_open_partition(id.as_str().unwrap());
    }
    owner.laws_install_partition_disposer("first", Box::new(PausedPartitionDisposer { paused: paused.clone(), inner: Some(transient_store_disposer(ReplacementWindow::build_owners().state_retirement)) }));
    assert_eq!(funded(RetainedCloneGrant { maximum_items: 0, ..original_transient_grant() },|effect|owner.close_step(effect)).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    assert_eq!(owner.partition_close_cursor, 0);
    for _ in 0..65_536 {
        funded_original(original_transient_grant(),|effect|owner.close_step(effect)).unwrap();
        if owner.laws_partitions_with_disposer().len() == 1 { break; }
    }
    assert_eq!(serde_json::to_value(owner.laws_partitions_with_disposer()).unwrap(), fairness["expectedSurvivors"]);
    let mut registry = WindowTransientOwnerRegistry::default();
    registry.owners.insert("first", Some(Box::new(owner)));
    registry.owners.insert("second", Some(Box::new(TypedWindowTransientStoreOwner::<ReplacementWindow>::laws_born(ReplacementWindow::build_owners()))));
    registry.owner_open = 2;
    assert_eq!(funded(RetainedCloneGrant { maximum_items: 0, ..original_transient_grant() },|effect|registry.close_step(effect)).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    assert_eq!(registry.owners.len(), 2);
    for _ in 0..65_536 {
        funded_original(original_transient_grant(),|effect|registry.close_step(effect)).unwrap();
        if registry.owner_open == 1 { break; }
    }
    assert_eq!(serde_json::to_value(registry.owners.iter().filter(|(_, owner)| owner.is_some()).map(|(key, _)| key).collect::<Vec<_>>()).unwrap(), fairness["expectedSurvivors"]);
    paused.store(false, std::sync::atomic::Ordering::Release);
    for _ in 0..65_536 {
        if matches!(funded_original(original_transient_grant(),|effect|registry.close_step(effect)).unwrap(), PluginLifecycleStep::Complete(_)) {
            break;
        }
    }
    assert!(registry.terminal_is_empty());
}

fn retained_window_input_refresh_admits_live_generation_after_a_committed_write_body(cx: &mut semio_framework_job::StepContext<'_>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️retained-window-input/🔣️.json")).unwrap();
    let expected = &fixture["liveWriteGeneration"];
    let mut registry = WindowTransientOwnerRegistry::default();
    registry.register::<ReplacementWindow>().unwrap();
    let view = ViewModel {
        window_id: Some("canvas-left".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "canvas-left".into(), window_kind_id: "canvas".into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let mutation = |revision| WindowTransientMutation::of::<ReplacementWindow>("canvas-left", semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::change_publication_transient::ChangePublicationTransient { revision }.into());
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };
    let publish = |registry: &mut WindowTransientOwnerRegistry, authority: &WindowTransientAuthority, revision: u64, cx: &mut semio_framework_job::StepContext<'_>| {
        let mut publication = registry.begin(semio_framework_job::OperationId(1), authority, mutation(revision)).unwrap();
        for _ in 0..1024 {
            if matches!(advance_turn(registry, publication.as_mut(), grant, cx).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
                assert!(publication.acknowledge());
                break;
            }
        }
        publication.begin_close();
        for _ in 0..1024 {
            if matches!(polled_original(grant.retained_grant(),|effect|publication.close_step(grant.retained_grant().maximum_copy_bytes,effect)).unwrap(), RetainedCloneStep::Complete(_)) {
                break;
            }
        }
        assert!(publication.terminal_is_empty());
    };
    let captured = registry.capture(Some(&view)).unwrap().unwrap();
    publish(&mut registry, &captured, expected["firstRevision"].as_u64().unwrap(), cx);
    let rejected=registry.begin(semio_framework_job::OperationId(2),&captured,mutation(expected["staleRevision"].as_u64().unwrap())).err().unwrap(); assert!(!expected["staleBeginAccepted"].as_bool().unwrap()); crate::window_mutation_tests::tests::close_original(rejected.mutation);
    let captured_generation=captured.generation; let mut live=captured; for _ in 0..1024 {let demand=registry.refresh_demands(&live,4096).unwrap();if matches!(funded_original(quoted(demand,1),|effect|registry.refresh(&mut live,effect)).unwrap(),semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Ready(_)){break;}} assert_ne!(live.generation,captured_generation);
    assert!(expected["refreshedBeginAccepted"].as_bool().unwrap());
    publish(&mut registry, &live, expected["liveRevision"].as_u64().unwrap(), cx);
    crate::window_mutation_tests::tests::close_with(live,||{let demand=registry.maintenance_demands(4096).unwrap();funded_original(quoted(demand,1),|effect|registry.maintenance_step(effect)).unwrap();});
    for _ in 0..2048 {
        if matches!(funded_original(original_transient_grant(),|effect|registry.close_step(effect)).unwrap(), PluginLifecycleStep::Complete(_)) {
            break;
        }
    }
    assert!(registry.terminal_is_empty());
}

/// ⏭️ A write that lands between the turns of one authority refresh never costs the refreshed write: the authority is
/// taken from the root as it is in the turn that hands it over.
fn a_write_between_refresh_turns_keeps_the_refreshed_write_body(cx: &mut semio_framework_job::StepContext<'_>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️retained-window-input/🔣️.json")).unwrap();
    let expected = &fixture["liveWriteGeneration"];
    let mut registry = WindowTransientOwnerRegistry::default();
    registry.register::<ReplacementWindow>().unwrap();
    let view = ViewModel {
        window_id: Some("canvas-left".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "canvas-left".into(), window_kind_id: "canvas".into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let mutation = |revision| WindowTransientMutation::of::<ReplacementWindow>("canvas-left", semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::change_publication_transient::ChangePublicationTransient { revision }.into());
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };
    let publish = |registry: &mut WindowTransientOwnerRegistry, authority: &WindowTransientAuthority, revision: u64, cx: &mut semio_framework_job::StepContext<'_>| {
        let mut publication = registry.begin(semio_framework_job::OperationId(1), authority, mutation(revision)).unwrap();
        for _ in 0..1024 {
            if matches!(advance_turn(registry, publication.as_mut(), grant, cx).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
                assert!(publication.acknowledge());
                break;
            }
        }
        publication.begin_close();
        for _ in 0..1024 {
            if matches!(polled_original(grant.retained_grant(),|effect|publication.close_step(grant.retained_grant().maximum_copy_bytes,effect)).unwrap(), RetainedCloneStep::Complete(_)) {
                break;
            }
        }
        assert!(publication.terminal_is_empty());
    };
    let mut live = registry.capture(Some(&view)).unwrap().unwrap();
    let demand=registry.refresh_demands(&live,4096).unwrap();
    funded_original(quoted(demand,1),|effect|registry.refresh(&mut live,effect)).unwrap();
    let other = registry.capture(Some(&view)).unwrap().unwrap();
    publish(&mut registry, &other, expected["firstRevision"].as_u64().unwrap(), cx);
    for _ in 0..1024 {let demand=registry.refresh_demands(&live,4096).unwrap();if matches!(funded_original(quoted(demand,1),|effect|registry.refresh(&mut live,effect)).unwrap(),semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Ready(_)){break;}}
    assert!(!registry.overtaken(&live), "the refreshed authority is the root as it is now");
    publish(&mut registry, &live, expected["liveRevision"].as_u64().unwrap(), cx);
    assert!(registry.overtaken(&live), "its own write moves the root past it");
    for authority in [other, live] {
        crate::window_mutation_tests::tests::close_with(authority,||{let demand=registry.maintenance_demands(4096).unwrap();funded_original(quoted(demand,1),|effect|registry.maintenance_step(effect)).unwrap();});
    }
    for _ in 0..2048 {
        if matches!(funded_original(original_transient_grant(),|effect|registry.close_step(effect)).unwrap(), PluginLifecycleStep::Complete(_)) {
            break;
        }
    }
    assert!(registry.terminal_is_empty());
}

#[test]
fn a_write_between_refresh_turns_keeps_the_refreshed_write() {
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");
    let mut context = caller.context();
    a_write_between_refresh_turns_keeps_the_refreshed_write_body(&mut context);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("original caller paid terminal retirement");
}

#[test]
fn retained_window_input_replacement_rejects_old_authority_and_publication() {
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");
    let mut context = caller.context();
    retained_window_input_replacement_rejects_old_authority_and_publication_body(&mut context);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("original caller paid terminal retirement");
}

#[test]
fn retained_window_input_refresh_admits_live_generation_after_a_committed_write() {
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");
    let mut context = caller.context();
    retained_window_input_refresh_admits_live_generation_after_a_committed_write_body(&mut context);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("original caller paid terminal retirement");
}

#[test]
fn render_target_captures_only_the_declared_attached_window() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("render-target.json")).unwrap();
    let mut registry = WindowTransientOwnerRegistry::default();
    registry.register::<ReplacementWindow>().unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        for (id, kind) in [("left", "canvas"), ("right", "canvas"), ("side", "panel"), ("other", "unknown")] {
            view.window_instances.push(semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() });
        }
        view.window_id = row["source"].as_str().map(str::to_string);
        view.active_utility_id = Some("stale".into());
        view.active_utility_by_window_id.insert("right".into(), None);
        let target = row["target"].as_str().map(|id| (id, row["kind"].as_str().unwrap()));
        let own = registry.capture(Some(&view)).unwrap();
        if row["source"] == "left" && row["target"] == "right" {
            assert_eq!(own.as_ref().map(|value| value.snapshot.window_id()), Some("left"));
        }
        match registry.capture_for_render(&view, target) {
            Ok(capture) => {
                assert!(row["error"].is_null());
                assert_eq!(capture.as_ref().map(|value| value.snapshot.window_id()), row["captured"].as_str());
                if row["source"] == "left" && row["target"] == "right" {
                    let history = semio_plugin_decl_views::history_view::HistoryView::empty();
                    let doc = semio_plugin_decl_views::ArtifactView::new(&(), &history).with_linked_window_transient(capture.as_ref().map(|value| &value.snapshot));
                    assert_eq!(doc.linked_window_transient().map(|value| value.window_id()), Some("right"));
                    assert_eq!(own.as_ref().map(|value| value.snapshot.window_id()), Some("left"));
                }
            }
            Err(fault) => {
                assert!(row["captured"].is_null());
                assert_eq!(Some(fault.code.0.as_str()), row["error"].as_str());
            }
        }
        assert_eq!(view.window_id.as_deref(), row["source"].as_str());
        assert_eq!(view.active_utility_by_window_id.get("right"), Some(&None));
        std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    }
    for _ in 0..65_536 {
        if registry.terminal_is_empty() { break; }
        funded_original(original_transient_grant(), |effect| registry.close_step(effect)).unwrap();
    }
    assert!(registry.terminal_is_empty());
}
