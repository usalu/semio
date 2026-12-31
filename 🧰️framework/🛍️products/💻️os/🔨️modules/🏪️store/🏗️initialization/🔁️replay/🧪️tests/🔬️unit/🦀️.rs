//! 🧪️ The replay initializer loads a document exactly as a whole load does, one bounded operation per turn, under any wallet at or above its step floor, and closes by exact retirement. Below that floor it yields without advancing, and the floor itself is pinned.

use semio_os_spr::{ActorId, MutationId};
use semio_os_store_space_schema::ArtifactEnvelope;
use semio_os_store_engine::lifted_store::ArtifactStore;
use semio_os_store_initialization_replay::initialization_authority::ArtifactStoreInitializationAuthority;
use semio_os_store_initialization_replay::{ArtifactStoreReplayInitializer, Phase, permits, artifact_store_replay_step_items_floor, ARTIFACT_STORE_REPLAY_STEP_FLOOR_REFUSAL};
use semio_framework_job::{Generation, JobOutcomeBorrow, OperationId, StepContext};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_os_store_testing_fixtures::demo::AddN; use semio_os_store_testing_fixtures::demo::DemoMutation; use semio_os_store_testing_fixtures::demo::SetN;
use semio_os_store_testing_fixtures::DemoSnapshot;
use semio_os_store_document::create_document_envelope;
use semio_os_store_engine_owners::fund_document_store_owners;
use semio_os_store_space::lifted_store::install_unscheduled_catalog;
use semio_os_store_engine_owners::member_producer::MemberStoreProducer;
use semio_os_store_text_io::text_format::{parse_document_pack, print_document_pack};
use semio_os_store_space_schema::{ArtifactCommand, SupersedeInput};


const SCHEMA: &str = "demo/v1";
const ACTOR: &str = "actor:replay";
const WIDE: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };

type Initializer = ArtifactStoreReplayInitializer<DemoSnapshot, DemoMutation, semio_os_store_testing_doubles::DemoDocumentStoreOwnerProducer>;
type Store = ArtifactStore<DemoSnapshot, DemoMutation>;

fn set(n: i32) -> DemoMutation {
    DemoMutation::SetN(SetN { n })
}

fn add(delta: i32) -> DemoMutation {
    DemoMutation::AddN(AddN { delta })
}

async fn open(envelope: ArtifactEnvelope<DemoSnapshot, DemoMutation>) -> Store {
    let mut store = Store::new::<semio_os_store_initialization_runtime::native_publication_producer::ArtifactSnapshotPublication>(envelope, ActorId(semio_os_spr::LOCAL_ACTOR_ID.into())).await.expect("the fixture history is valid");
    install_unscheduled_catalog(&mut store, fund_document_store_owners(semio_os_store_testing_doubles::DemoMemberStoreProducer::<DemoMutation>::new().member_store_owners_birth_demand().expect("the fixture catalog quotes its birth"), |grant|semio_os_store_testing_doubles::DemoMemberStoreProducer::<DemoMutation>::new().member_store_owners(grant))).expect("the fixture owners install");
    store
}

async fn author(store: &mut Store, command: ArtifactCommand<DemoMutation>) {
    semio_os_store_test_support::dispatch_test_command(store, command).await.expect("a clean command authors");
}

struct Source {
    pack: Vec<u8>,
    spr: Vec<u8>,
    operations: usize,
    expected: i32,
}

async fn source(name: &str, edits: usize, supersede: &[(usize, Option<i32>)]) -> Source {
    let mut store = open(create_document_envelope::<DemoSnapshot, DemoMutation>(SCHEMA, name, DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut operations = 0;
    let mut values: Vec<(bool, i32)> = Vec::new();
    for index in 0..edits {
        let (batch, entries): (Vec<DemoMutation>, Vec<(bool, i32)>) = if index == 0 { (vec![set(1)], vec![(true, 1)]) } else { (vec![add(index as i32), add(1)], vec![(false, index as i32), (false, 1)]) };
        operations += batch.len();
        values.extend(entries);
        author(&mut store, ArtifactCommand::Apply { mutations: batch, transaction: None }).await;
    }
    let ids: Vec<MutationId> = store.mutation_ops().expect("applied operations").into_iter().map(|operation| operation.mutation_id).collect();
    for (position, replacement) in supersede {
        let replacement_operation = replacement.map(|value| if values[*position].0 { set(value) } else { add(value) });
        values[*position] = match replacement {
            Some(value) => (values[*position].0, *value),
            None => (false, 0),
        };
        author(&mut store, ArtifactCommand::Supersede { scope: None, inputs: vec![SupersedeInput { target: ids[*position].clone(), replacement: replacement_operation }] }).await;
    }
    let expected = values.iter().fold(0, |state, (assign, value)| if *assign { *value } else { state + value });
    assert_eq!(store.snapshot_ref().n, Some(expected), "the source store itself folds the edited log");
    let files = print_document_pack(store.envelope()).await.expect("pack prints");
    retire_store(&mut store);
    Source { pack: files.pack, spr: files.spr, operations, expected }
}

async fn envelope(source: &Source) -> ArtifactEnvelope<DemoSnapshot, DemoMutation> {
    parse_document_pack::<DemoSnapshot, DemoMutation>(&source.pack, &source.spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("the pair parses").into_envelope()
}

fn initializer(envelope: ArtifactEnvelope<DemoSnapshot, DemoMutation>) -> Initializer {
    let mut initializer = Initializer::new(envelope, SCHEMA, OperationId(7), Generation(3), ActorId(ACTOR.into()));
    initializer.turns_per_step = 1;
    initializer
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Yield,
    Unaffordable,
    Complete,
    Cancelled,
    Fault,
}

struct Drive {
    turns: usize,
    accounted: usize,
    spent: RetainedCloneProgress,
}

/// 🔭️ The turns one probe grants a wallet to complete a replay; every funded wallet completes within a few hundred.
fn step_items_floor() -> usize {
    artifact_store_replay_step_items_floor()
}

const PROBE_TURNS: usize = 4096;

fn grant_with_items(items: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: items, ..WIDE }
}

fn accounted_turn(init: &Initializer) -> bool {
    matches!(init.phase, Phase::AdmitOwners | Phase::AdmitCatalog | Phase::RetireCancelled | Phase::RetireFault) && !init.index_open
        || init.runtime.as_ref().is_some_and(|runtime| runtime.close_active.is_some())
}

struct ReplayOriginal{caller:Option<semio_framework_job::OriginalJobFixtureCaller>,decoder:semio_framework_job::OriginalJobDecodeOwner}
impl ReplayOriginal{
 fn new()->Self{Self::with_identity(OperationId(7),Generation(3))}
 fn with_stock_items(items:usize)->Self{Self::with_stock(OperationId(7),Generation(3),items)}
 fn with_identity(operation:OperationId,generation:Generation)->Self{Self::with_stock(operation,generation,1<<24)}
 fn with_stock(operation:OperationId,generation:Generation,items:usize)->Self{Self::with_stock_on(operation,generation,items,||Some(1))}
 fn with_clock(clock:fn()->Option<u64>)->Self{Self::with_stock_on(OperationId(7),Generation(3),1<<24,clock)}
 fn with_stock_on(operation:OperationId,generation:Generation,items:usize,clock:fn()->Option<u64>)->Self{let stock=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};Self{caller:Some(semio_framework_job::OriginalJobFixtureCaller::admit(operation,generation,stock,clock,u64::MAX,1<<24)),decoder:semio_framework_job::OriginalJobDecodeOwner::empty()}}
 fn turn<T>(&mut self,grant:RetainedCloneGrant,advance:impl FnOnce(&mut StepContext<'_>)->Result<T,semio_framework_job::OriginalTurnFailure>)->Result<T,semio_framework_job::OriginalTurnFailure>{self.caller.as_mut().expect("replay retains its initiating source until close").turn_with_decoder(grant,&mut self.decoder,advance)}
 fn receipt(&self)->RetainedCloneProgress{self.caller.as_ref().unwrap().receipt()}
 fn finish(&mut self){while !self.decoder.terminal_is_empty(){self.caller.as_mut().unwrap().turn(WIDE,|cx|{self.decoder.close_on_source(cx)?;Ok(())}).unwrap();}self.caller.take().unwrap().retire(WIDE);}
}

fn turn(init:&mut Initializer,original:&mut ReplayOriginal,grant:RetainedCloneGrant) -> (Outcome, RetainedCloneProgress, bool) {
    let accounted = accounted_turn(init);
    let quote = init.runtime.as_ref().and_then(|runtime| runtime.close_active.as_ref()).map(|active| (active.next_demand(1 << 20), active.terminal_is_empty()));
    let shape = (init.envelope.is_some(), init.owners.is_some(), init.envelope_retirement.is_some(), init.runtime.is_some(), init.catalog.is_some(), init.actor.is_some(), init.actor_close.is_some(), init.active.is_some(), init.index_open, init.factory.is_some(), init.candidate.is_some());
    let before = (shape, init.phase, init.runtime.as_ref().is_some_and(|runtime| runtime.close_active.is_some()));
    let (outcome,heap)=original.turn(grant,|cx|Ok(semio_framework_trace::observe_heap_allocations_on_this_thread(||{
        match ArtifactStoreInitializationAuthority::step(init,cx).expect("a replay original turn never errs"){
            None=>Outcome::Unaffordable,
            Some(JobOutcomeBorrow::Yield{..})=>Outcome::Yield,
            Some(JobOutcomeBorrow::Complete{..})=>Outcome::Complete,
            Some(JobOutcomeBorrow::Cancelled{..})=>Outcome::Cancelled,
            Some(JobOutcomeBorrow::Fault{..})=>Outcome::Fault,
            Some(other)=>panic!("the replay initializer lends no {other:?}"),
        }
    }))).expect("same original replay admission");
    let ownership=original.receipt();
    let (served_items, served_copy_bytes, _) = semio_framework_job::original_receiving_service_scope_headroom();
    let served = RetainedCloneGrant { maximum_items: grant.maximum_items + served_items * usize::from(grant.maximum_items != 0), maximum_copy_bytes: grant.maximum_copy_bytes + served_copy_bytes * usize::from(grant.maximum_items != 0), ..grant };
    assert!(ownership.fits(served), "a turn never spends more than its wallet and the receiving service the caller funds beside it: {ownership:?} of {grant:?} in {before:?} -> {:?}", init.phase);
    if accounted {
        assert_eq!((heap.requested_bytes, heap.released_bytes), (ownership.retained_capacity_bytes, ownership.released_bytes), "funded turn allocations match the receipt: {before:?} quote {quote:?} -> {:?} receipt {ownership:?}", init.phase);
    }
    (outcome, ownership, accounted)
}

fn run_until(init: &mut Initializer, original:&mut ReplayOriginal, grant: RetainedCloneGrant, limit: usize, stop: impl Fn(&Initializer, usize) -> bool, terminal: Outcome) -> (Drive, Outcome) {
    let mut drive = Drive { turns: 0, accounted: 0, spent: RetainedCloneProgress::default() };
    let mut folded = ArtifactStoreInitializationAuthority::progress(init).0;
    let result = loop {
        assert!(drive.turns < limit, "the replay finishes within {limit} turns, stuck at {:?}", init.phase);
        if stop(init, drive.turns) {
            break (drive, Outcome::Yield);
        }
        let (outcome, ownership, accounted) = turn(init, original, grant);
        drive.turns += 1;
        drive.accounted += usize::from(accounted);
        drive.spent = drive.spent.checked_add(ownership).expect("cumulative receipts do not overflow");
        let progress = ArtifactStoreInitializationAuthority::progress(init);
        assert!(progress.0 >= folded && progress.0 <= folded + 1, "one turn folds at most one operation: {folded} -> {}", progress.0);
        folded = progress.0;
        if outcome == terminal {
            break (drive, outcome);
        }
        assert!(matches!(outcome, Outcome::Yield | Outcome::Unaffordable), "unexpected {outcome:?} before {terminal:?}");
    };
    result
}

fn retire_store(store: &mut Store) {
    for _ in 0..65_536 {
        let step = store.close_owned_step_cold(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 16, maximum_release_bytes: 1 << 16, maximum_depth: 64 }).expect("candidate store closes under owners");
        if matches!(step, RetainedCloneStep::Complete(_)) || store.close_owned_store_terminal_is_empty() {
            return;
        }
    }
    panic!("the candidate store did not close");
}

fn close_initializer(init: &mut Initializer,original:&mut ReplayOriginal) {
    for _ in 0..65_536 {
        if ArtifactStoreInitializationAuthority::terminal_is_empty(init) {
            original.finish();
            return;
        }
        let step = original.turn(WIDE,|cx|ArtifactStoreInitializationAuthority::close_step(init,cx)).expect("the initializer closes under its original wide loan");
        assert!(step.progress().fits(WIDE));
    }
    panic!("the initializer did not reach terminal-empty");
}

async fn load_whole(source: &Source) -> Store {
    open(envelope(source).await).await
}

#[test]
fn awaiting_envelope_quote_prices_the_initializer_frame() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️paid-replay.json")).unwrap();
    let quote = Initializer::awaiting_envelope_birth_demands();
    assert_eq!(quote.capacity_bytes, std::mem::size_of::<Initializer>());
    assert_eq!(quote.copy_bytes, std::mem::size_of::<Initializer>() + std::mem::size_of::<Option<ActorId>>());
    assert_eq!(quote.release_bytes, law["quote"]["releaseBytes"].as_u64().unwrap() as usize);
    assert_eq!(quote.depth, law["quote"]["depth"].as_u64().unwrap() as usize);
}

#[semio_framework_async_macros::async_test]
async fn paid_initializer_denial_preserves_the_original_actor_and_envelope() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️paid-replay.json")).unwrap();
    let source = source("paid-original-envelope", 1, &[]).await;
    let original_envelope = envelope(&source).await;
    let original_id = original_envelope.id.as_ptr();
    let mut actor = Some(ActorId(ACTOR.into()));
    let mut admission = semio_framework_job::OriginalConstructionAdmission::default();
    let mut failure = None;
    let mut output: Option<Box<Initializer>> = None;
    let mut original = ReplayOriginal::new();
    let denied = original.turn(grant_with_items(0), |cx| Initializer::admit_awaiting_envelope(&mut actor, SCHEMA, cx, &mut admission, &mut failure, &mut output)).unwrap();
    assert_eq!(law["deniedPreserves"].as_array().unwrap().len(), 2);
    assert!(!denied && actor.is_some() && output.is_none());
    let mut ready = false;
    for _ in 0..65_536 {
        if original.turn(WIDE, |cx| Initializer::admit_awaiting_envelope(&mut actor, SCHEMA, cx, &mut admission, &mut failure, &mut output)).unwrap() { ready = true; break; }
    }
    assert_eq!(law["acceptedTransfers"].as_array().unwrap().len(), 2);
    assert!(ready && actor.is_none() && failure.is_none() && admission.terminal_is_empty());
    let mut init = output.take().unwrap();
    assert!(init.is_awaiting_envelope());
    assert!(init.receive_original_envelope(original_envelope).is_ok());
    assert_eq!(init.envelope.as_ref().unwrap().id.as_ptr(), original_id);
    assert_eq!(init.actor.as_ref().unwrap().0.as_str(), ACTOR);
    close_initializer(&mut init, &mut original);
}

#[test]
fn archive_head_admission_preserves_denied_input_and_retires_before_envelope() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️paid-replay.json")).unwrap();
    let case = &law["head"];
    let mut original = ReplayOriginal::new();
    let mut init = Initializer::awaiting_envelope(SCHEMA, OperationId(7), Generation(3), ActorId(ACTOR.into()));
    let covered = case["coveredEdits"].as_u64().unwrap() as usize;
    let value = case["snapshotValue"].as_i64().unwrap() as i32;
    let mut snapshot = DemoSnapshot::default();
    snapshot.n = Some(value);
    let mut head = Some((covered, snapshot));
    let denied = grant_with_items(case["deniedItems"].as_u64().unwrap() as usize);
    assert!(!original.turn(denied, |cx| init.receive_original_head(&mut head, cx)).unwrap());
    assert_eq!(head.as_ref().map(|(count, snapshot)| (*count, snapshot.n)), Some((covered, Some(value))));
    assert!(init.is_awaiting_envelope());

    let floor = init.original_head_demand().unwrap();
    assert!(floor.maximum_capacity_bytes >= semio_framework_value::shared_retirement_allocation_bytes::<DemoSnapshot>());
    let mut settled = false;
    for _ in 0..65_536 {
        if original.turn(WIDE, |cx| init.receive_original_head(&mut head, cx)).unwrap() {
            settled = true;
            break;
        }
    }
    assert!(settled && head.is_none());
    assert!(init.is_awaiting_envelope());
    close_initializer(&mut init, &mut original);
}

#[semio_framework_async_macros::async_test]
async fn replay_equals_direct_application_under_every_funded_grant() {
    let source = source("replay-law", 6, &[(0, Some(10)), (2, None), (5, Some(4))]).await;
    let whole = load_whole(&source).await;
    assert_eq!(whole.snapshot_ref().n, Some(source.expected));
    let mut turns_by_grant = Vec::new();
    for items in [step_items_floor(), 2 * step_items_floor(), 1 << 20] {
        let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
        let (drive, outcome) = run_until(&mut init,&mut original, grant_with_items(items), 100_000, |_, _| false, Outcome::Complete);
        assert_eq!(outcome, Outcome::Complete);
        assert_eq!(ArtifactStoreInitializationAuthority::progress(&init), (source.operations as u64, source.operations as u64), "every applied operation folds exactly once");
        assert!(drive.turns >= source.operations * 2, "one operation per turn, never batched: {} turns for {} operations", drive.turns, source.operations);
        assert!(drive.accounted > source.operations, "the funded ownership turns were all observed against real allocations");
        assert!(drive.spent.copied_bytes > 0);
        let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("the replay yields its store");
        assert_eq!(candidate.snapshot_ref().n, Some(source.expected), "the replayed snapshot is the direct application of the effective log");
        assert_eq!(candidate.snapshot_ref(), whole.snapshot_ref());
        assert_eq!(candidate.applied_edit_ids().to_vec(), whole.applied_edit_ids().to_vec());
        assert_eq!(candidate.supersessions().keys().collect::<Vec<_>>(), whole.supersessions().keys().collect::<Vec<_>>(), "supersessions are honored");
        assert_eq!(candidate.mutation_outcomes().expect("replayed outcomes"), whole.mutation_outcomes().expect("whole outcomes"));
        assert_eq!(candidate.content_revision_now(), whole.content_revision_now(), "the replay names the revision a whole load names");
        assert_eq!(candidate.generation(), 4);
        assert!(ArtifactStoreInitializationAuthority::take_candidate(&mut init).is_none(), "the store is handed off once");
        retire_store(&mut candidate);
        drop(candidate);
        close_initializer(&mut init,&mut original);
        assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&init));
        turns_by_grant.push(drive.turns);
    }
    assert!(turns_by_grant[0] >= turns_by_grant[1] && turns_by_grant[1] >= turns_by_grant[2], "a smaller wallet never needs fewer turns: {turns_by_grant:?}");
    let mut whole = whole;
    retire_store(&mut whole);
}

#[semio_framework_async_macros::async_test]
async fn a_job_step_takes_many_turns_and_replays_the_same_store() {
    let source = source("replay-batch-law", 24, &[(0, Some(10)), (5, Some(4))]).await;
    let mut steps = Vec::new();
    for turns_per_step in [1, semio_os_store_initialization_replay::ARTIFACT_STORE_REPLAY_TURNS_PER_STEP] {
        let mut init = initializer(envelope(&source).await);
        init.turns_per_step = turns_per_step;
        let mut original = ReplayOriginal::new();
        let (mut count, mut spent) = (0usize, RetainedCloneProgress::default());
        loop {
            assert!(count < 100_000, "the replay finishes, stuck at {:?}", init.phase);
            let (outcome, ownership, _) = turn(&mut init, &mut original, WIDE);
            count += 1;
            spent = spent.checked_add(ownership).expect("cumulative receipts do not overflow");
            if outcome == Outcome::Complete {
                break;
            }
            assert!(matches!(outcome, Outcome::Yield | Outcome::Unaffordable), "unexpected {outcome:?}");
        }
        assert_eq!(ArtifactStoreInitializationAuthority::progress(&init), (source.operations as u64, source.operations as u64));
        let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("store");
        let replayed = (candidate.snapshot_ref().n, candidate.applied_edit_ids().to_vec(), candidate.content_revision_now());
        retire_store(&mut candidate);
        drop(candidate);
        close_initializer(&mut init, &mut original);
        steps.push((count, spent, replayed));
    }
    let (single, batched) = (&steps[0], &steps[1]);
    assert_eq!(batched.2, single.2, "the batched replay yields the same store");
    assert_eq!((batched.1.retained_capacity_bytes, batched.1.released_bytes), (single.1.retained_capacity_bytes, single.1.released_bytes), "the same allocations are charged");
    assert!(batched.1.copied_bytes <= single.1.copied_bytes && batched.1.copied_items <= single.1.copied_items, "batching charges no more: {:?} against {:?}", batched.1, single.1);
    assert!(batched.0 * 10 <= single.0, "{} job steps against {} single turns", batched.0, single.0);
}

static TICKING_CLOCK_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn ticking_clock() -> Option<u64> {
    Some(TICKING_CLOCK_US.fetch_add(100, std::sync::atomic::Ordering::SeqCst))
}

#[semio_framework_async_macros::async_test]
async fn a_job_step_ends_at_its_time_slice_and_every_step_shows_progress() {
    let source = source("replay-slice-law", 24, &[]).await;
    let mut init = initializer(envelope(&source).await);
    init.turns_per_step = semio_os_store_initialization_replay::ARTIFACT_STORE_REPLAY_TURNS_PER_STEP;
    let mut original = ReplayOriginal::with_clock(ticking_clock);
    let slice = semio_os_store_initialization_replay::ARTIFACT_STORE_REPLAY_STEP_SLICE_US;
    let (mut folded, mut most_folded, mut moving_steps) = (0, 0, 0);
    for step in 0.. {
        assert!(step < 100_000, "the replay finishes, stuck at {:?}", init.phase);
        let before = TICKING_CLOCK_US.load(std::sync::atomic::Ordering::SeqCst);
        let (outcome, _, _) = turn(&mut init, &mut original, WIDE);
        let elapsed = TICKING_CLOCK_US.load(std::sync::atomic::Ordering::SeqCst) - before;
        assert!(elapsed <= 2 * slice, "a step ends once its slice passed: {elapsed} us");
        let now = ArtifactStoreInitializationAuthority::progress(&init).0;
        most_folded = most_folded.max(now - folded);
        moving_steps += u64::from(now > folded);
        folded = now;
        if outcome == Outcome::Complete {
            break;
        }
    }
    assert_eq!(folded, source.operations as u64);
    assert!(most_folded < folded && moving_steps > 2, "progress moves step by step: {most_folded} of {folded} at once, {moving_steps} moving steps");
    let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("store");
    retire_store(&mut candidate);
    drop(candidate);
    close_initializer(&mut init, &mut original);
}

#[semio_framework_async_macros::async_test]
async fn supersession_replacement_and_withdrawal_are_folded_into_the_replay() {
    for (supersede, label) in [(vec![(1usize, Some(100))], "replace"), (vec![(1usize, None)], "withdraw"), (vec![(0, Some(7)), (1, Some(100)), (3, None)], "many")] {
        let source = source(label, 3, &supersede).await;
        let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
        let (_, outcome) = run_until(&mut init,&mut original, WIDE, 100_000, |_, _| false, Outcome::Complete);
        assert_eq!(outcome, Outcome::Complete);
        let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("store");
        assert_eq!(candidate.snapshot_ref().n, Some(source.expected), "{label}");
        assert_eq!(candidate.supersessions().len(), supersede.len(), "{label}");
        retire_store(&mut candidate);
        drop(candidate);
        close_initializer(&mut init,&mut original);
    }
}

#[semio_framework_async_macros::async_test]
async fn cancellation_at_every_turn_boundary_closes_with_exact_retirement() {
    let source = source("replay-cancel", 4, &[(1, Some(9))]).await;
    let mut full = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
    let (reference, _) = run_until(&mut full,&mut original, WIDE, 100_000, |_, _| false, Outcome::Complete);
    let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut full).expect("store");
    retire_store(&mut candidate);
    drop(candidate);
    close_initializer(&mut full,&mut original);
    let mut retired_turns = 0;
    let exhaustive = std::env::var("SEMIO_TEST_LEVEL").is_ok_and(|level| level == "long");
    let stride = if exhaustive { 1 } else { reference.turns.div_ceil(24).max(1) };
    let mut stops = 0;
    for stop in (0..reference.turns).step_by(stride) {
        stops += 1;
        let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
        let (_, reached) = run_until(&mut init,&mut original, WIDE, 100_000, |_, turns| turns == stop, Outcome::Complete);
        assert_eq!(reached, Outcome::Yield);
        ArtifactStoreInitializationAuthority::request_cancel(&mut init);
        let (drive, outcome) = run_until(&mut init,&mut original, WIDE, 100_000, |_, _| false, Outcome::Cancelled);
        retired_turns += drive.turns;
        assert_eq!(outcome, Outcome::Cancelled, "stop {stop}");
        assert!(ArtifactStoreInitializationAuthority::take_candidate(&mut init).is_none());
        assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&init), "stop {stop}: a cancelled replay retires every born owner before it reports Cancelled");
        close_initializer(&mut init,&mut original);
    }
    assert!(retired_turns > stops, "cancellation retired real owners across the sweep");
}

#[semio_framework_async_macros::async_test]
async fn cancellation_at_the_step_floor_wallet_makes_progress_and_closes() {
    let source = source("replay-cancel-floor", 3, &[]).await;
    let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
    let (_, reached) = run_until(&mut init,&mut original, grant_with_items(step_items_floor()), 100_000, |init, _| matches!(init.phase, Phase::Fold { mutation: 1, .. }), Outcome::Complete);
    assert_eq!(reached, Outcome::Yield);
    ArtifactStoreInitializationAuthority::request_cancel(&mut init);
    let (_, outcome) = run_until(&mut init,&mut original, grant_with_items(step_items_floor()), 100_000, |_, _| false, Outcome::Cancelled);
    assert_eq!(outcome, Outcome::Cancelled);
    assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&init));
    close_initializer(&mut init,&mut original);
}

/// 🔭️ Whether a replay completes under a wallet of `items` within the probe; every probe ends cancelled or retired and closed exactly.
async fn completes_under(source: &Source, items: usize) -> bool {
    let mut init = initializer(envelope(source).await);
    let mut original = ReplayOriginal::new();
    let mut complete = false;
    for _ in 0..PROBE_TURNS {
        let (outcome, _, _) = turn(&mut init, &mut original, grant_with_items(items));
        if outcome == Outcome::Complete {
            complete = true;
            break;
        }
        assert!(matches!(outcome, Outcome::Yield | Outcome::Unaffordable), "unexpected {outcome:?} under {items} items");
    }
    if complete {
        let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("the replay yields its store");
        retire_store(&mut candidate);
        drop(candidate);
    } else {
        ArtifactStoreInitializationAuthority::request_cancel(&mut init);
        let (_, outcome) = run_until(&mut init, &mut original, WIDE, 100_000, |_, _| false, Outcome::Cancelled);
        assert_eq!(outcome, Outcome::Cancelled);
    }
    close_initializer(&mut init, &mut original);
    complete
}

/// 🧱️ One indivisible replay step funds its settled construction in one turn, so a one-item wallet never advances past its first edit: the framework promises progress at the quoted floor, not under a single item.
#[semio_framework_async_macros::async_test]
async fn a_wallet_below_the_step_floor_yields_without_advancing_and_still_closes() {
    let source = source("replay-starved", 3, &[]).await;
    let mut init = initializer(envelope(&source).await);
    let mut original = ReplayOriginal::new();
    for _ in 0..256 {
        let (outcome, _, _) = turn(&mut init, &mut original, grant_with_items(1));
        assert!(matches!(outcome, Outcome::Yield | Outcome::Unaffordable), "a starved wallet only yields: {outcome:?}");
        assert!(matches!(init.phase, Phase::AwaitEnvelope | Phase::ValidateEnvelope | Phase::ValidateEdit { index: 0 }), "a starved wallet never advances past its first edit: {:?}", init.phase);
    }
    assert_eq!(ArtifactStoreInitializationAuthority::progress(&init).0, 0, "a starved wallet folds nothing");
    ArtifactStoreInitializationAuthority::request_cancel(&mut init);
    let (_, outcome) = run_until(&mut init, &mut original, grant_with_items(step_items_floor()), 100_000, |_, _| false, Outcome::Cancelled);
    assert_eq!(outcome, Outcome::Cancelled);
    close_initializer(&mut init, &mut original);
}

/// 📌️ The documented step floor is exactly the smallest wallet that replays a document to completion: one item fewer never completes, and neither does a single item.
#[semio_framework_async_macros::async_test]
async fn the_step_items_floor_is_exactly_the_minimum_wallet_that_completes() {
    let source = source("replay-floor", 3, &[(1, Some(9))]).await;
    for items in step_items_floor()..step_items_floor() + 4 {
        assert!(completes_under(&source, items).await, "{items} items fund the replay");
    }
    assert!(!completes_under(&source, step_items_floor() - 1).await, "one item below the documented floor never completes: the floor is stale");
    assert!(!completes_under(&source, 1).await, "a single-item wallet never funds a construction");
}

/// 🚧️ A host whose largest grant is below the step floor is refused at admission with a coded refusal that quotes the floor and the ceiling, instead of yielding forever; a ceiling at the floor is not refused.
#[semio_framework_async_macros::async_test]
async fn a_ceiling_below_the_step_floor_is_refused_at_admission_with_the_floor_quoted() {
    let floor = step_items_floor();
    let source = source("replay-ceiling", 3, &[]).await;
    let mut init = initializer(envelope(&source).await);
    let mut original = ReplayOriginal::with_stock_items(floor - 1);
    let mut refusal = None;
    for _ in 0..PROBE_TURNS {
        if let Err(error) = original.turn(grant_with_items(floor - 1), |cx| ArtifactStoreInitializationAuthority::step(&mut init, cx).map(|_| ())) {
            refusal = Some(format!("{error:?}"));
            break;
        }
    }
    let refusal = refusal.expect("a ceiling below the floor is refused, not yielded forever");
    assert!(refusal.contains(ARTIFACT_STORE_REPLAY_STEP_FLOOR_REFUSAL), "coded: {refusal}");
    assert!(refusal.contains(&format!("maximumItems floor {floor} above ceiling {}", floor - 1)), "the floor and the ceiling are quoted: {refusal}");
    std::mem::forget(original);
    std::mem::forget(init);
    let mut quoted = initializer(envelope(&source).await);
    let mut wide = ReplayOriginal::new();
    let (_, reached) = run_until(&mut quoted, &mut wide, WIDE, 100_000, |init, _| matches!(init.phase, Phase::ValidateEdit { index: 0 }), Outcome::Complete);
    assert_eq!(reached, Outcome::Yield);
    let quote = ArtifactStoreInitializationAuthority::next_step_floor(&quoted).expect("the first edit quotes its floor");
    assert_eq!(quote.maximum_items, floor, "the quote names the same floor");
    let physical = ArtifactStoreInitializationAuthority::next_step_demands(&quoted).expect("the first edit quotes its demand");
    assert_eq!((physical.copy_bytes, physical.capacity_bytes, physical.release_bytes, physical.depth), (quote.maximum_copy_bytes, quote.maximum_capacity_bytes, quote.maximum_release_bytes, quote.maximum_depth), "the physical quote is the floor's");
    ArtifactStoreInitializationAuthority::request_cancel(&mut quoted);
    let (_, outcome) = run_until(&mut quoted, &mut wide, WIDE, 100_000, |_, _| false, Outcome::Cancelled);
    assert_eq!(outcome, Outcome::Cancelled);
    close_initializer(&mut quoted, &mut wide);
}

/// 🪪️ Stepping on an original caller whose identity differs from the replacement's own identity is not stale.
#[semio_framework_async_macros::async_test]
async fn an_original_caller_with_a_foreign_identity_is_not_stale() {
    let source = source("replay-foreign-caller", 2, &[]).await;
    let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::with_identity(OperationId(9001),Generation(77));
    let (_, outcome) = run_until(&mut init,&mut original, WIDE, 100_000, |_, _| false, Outcome::Complete);
    assert_eq!(outcome, Outcome::Complete);
    close_initializer(&mut init,&mut original);
}

fn turn_with_current(init:&mut Initializer,original:&mut ReplayOriginal,current:semio_framework_job::ReplacementIdentity)->Outcome{
    original.turn(WIDE,|cx|Ok(cx.with_replacement_current(current,|cx|match ArtifactStoreInitializationAuthority::step(init,cx).expect("a replay original turn never errs"){
        None=>Outcome::Unaffordable,
        Some(JobOutcomeBorrow::Yield{..})=>Outcome::Yield,
        Some(JobOutcomeBorrow::Complete{..})=>Outcome::Complete,
        Some(JobOutcomeBorrow::Cancelled{..})=>Outcome::Cancelled,
        Some(JobOutcomeBorrow::Fault{..})=>Outcome::Fault,
        Some(other)=>panic!("the replay initializer lends no {other:?}"),
    }))).expect("same original replay admission")
}

async fn replay_under(name:&str,stored:semio_framework_job::ReplacementIdentity,current:semio_framework_job::ReplacementIdentity)->Outcome{
    let source = source(name, 2, &[]).await;
    let mut init = initializer(envelope(&source).await).with_replacement(Some(stored));
    let mut original=ReplayOriginal::with_identity(OperationId(9001),Generation(77));
    let mut outcome=Outcome::Yield;
    for _ in 0..100_000 {
        outcome=turn_with_current(&mut init,&mut original,current);
        if !matches!(outcome,Outcome::Yield|Outcome::Unaffordable){break}
    }
    if outcome==Outcome::Cancelled{assert!(ArtifactStoreInitializationAuthority::take_candidate(&mut init).is_none());assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&init));}
    else{drop(ArtifactStoreInitializationAuthority::take_candidate(&mut init).map(|mut candidate|retire_store(&mut candidate)));}
    close_initializer(&mut init,&mut original);
    outcome
}

/// ⚖️ Law (b): a replaced slot or an advanced artifact generation, judged by the shared predicate inside the initializer, is stale and ends Cancelled; the identical identity completes.
#[semio_framework_async_macros::async_test]
async fn a_replaced_slot_or_advanced_generation_is_stale_and_cancelled_while_the_current_identity_completes() {
    use semio_framework_job::ReplacementIdentity as Identity;
    let stored=Identity::new(5,OperationId(9),Generation(1));
    assert_eq!(replay_under("replay-current",stored,stored).await,Outcome::Complete);
    assert_eq!(replay_under("replay-replaced-slot",stored,Identity::new(6,OperationId(9),Generation(1))).await,Outcome::Cancelled);
    assert_eq!(replay_under("replay-replaced-operation",stored,Identity::new(5,OperationId(10),Generation(1))).await,Outcome::Cancelled);
    assert_eq!(replay_under("replay-advanced-generation",stored,Identity::new(5,OperationId(9),Generation(2))).await,Outcome::Cancelled);
}

#[semio_framework_async_macros::async_test]
async fn a_cancelled_step_context_cancels_the_replay() {
    let source = source("replay-token", 2, &[]).await;
    let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
    original.caller.as_ref().unwrap().cancel().cancel_now();
    let mut outcome = Outcome::Yield;
    for _ in 0..100_000 {
        let (current,_,_)=turn(&mut init,&mut original,WIDE);
        if current==Outcome::Cancelled{outcome=current;break}
    }
    assert_eq!(outcome, Outcome::Cancelled);
    assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&init));
    close_initializer(&mut init,&mut original);
}

#[semio_framework_async_macros::async_test]
async fn a_hostile_envelope_faults_and_closes_exactly() {
    let source = source("replay-fault", 2, &[]).await;
    let mut init = Initializer::new(envelope(&source).await, "demo/other", OperationId(7), Generation(3), ActorId(ACTOR.into()));
    let mut original=ReplayOriginal::new();
    let (_, outcome) = run_until(&mut init,&mut original, WIDE, 100_000, |_, _| false, Outcome::Fault);
    assert_eq!(outcome, Outcome::Fault);
    assert!(ArtifactStoreInitializationAuthority::take_candidate(&mut init).is_none());
    close_initializer(&mut init,&mut original);
    assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&init));
}

#[semio_framework_async_macros::async_test]
async fn the_initializer_drives_through_the_interactive_job_close_path() {
    let source = source("replay-job", 2, &[]).await;
    let mut init = initializer(envelope(&source).await);
    let mut original=ReplayOriginal::new();
    let (_, reached) = run_until(&mut init,&mut original, WIDE, 100_000, |_, turns| turns == 5, Outcome::Complete);
    assert_eq!(reached, Outcome::Yield);
    let demand = ArtifactStoreInitializationAuthority::retirement_demands(&init, WIDE.maximum_copy_bytes).expect("the next close action is quoted");
    assert!(permits(WIDE, demand));
    ArtifactStoreInitializationAuthority::begin_close(&mut init);
    close_initializer(&mut init,&mut original);
}
