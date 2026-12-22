//! ⚖️ Law driver: runs any one-item preparation factory through the real canonical sealer to `Prepared` and closes it under exact quoted grants.
//!
//! Allocation receipts are checked against the allocator witness, so call it from test binaries that install `semio_framework_trace::HeapWitness`.
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_os_store_one_item::{ArtifactStoreOneItemGrant, ArtifactStoreOneItemPreparationStep};
use semio_os_store_one_item_publication::{ArtifactStoreOneItemLiveAuthority, ArtifactStoreOneItemPreparationFactory, ArtifactStoreOneItemPreparationRequest};
use semio_os_store_command::HistoryLane;
use semio_framework_value_snapshot_read::{SnapshotRead, SnapshotReadRegistryHandle};
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_value::factory::{OwnedValueRetirementFactory, SharedValueRetirementFactory};
use semio_framework_value::retirement::RetireOwned;
use std::sync::Arc;
use semio_framework_value::{RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;

/// ⚖️ What a lawful preparation published: the post snapshot, the ordered inverse rows and the cumulative physical cost.
pub struct OneItemPreparationLaw<P, M> {
    pub post: Arc<P>,
    pub inverse: Vec<M>,
    pub turns: usize,
    pub close_turns: usize,
    pub retained_capacity_bytes: usize,
    pub peak_live_capacity_bytes: usize,
}

/// 🪪️ Issues a real preparation request while lending the test an alias of the exact original snapshot for ownership observations.
pub fn one_item_preparation_law_request<P, M>(snapshot: P, mutation: M) -> (Arc<P>, ArtifactStoreOneItemPreparationRequest<P, M, M>)
where
    P: RetireOwned + Send + Sync + 'static,
    M: RetireOwned + Send + Sync + 'static,
{
    let registry = SnapshotReadRegistryHandle::new();
    let root = Arc::new(snapshot);
    let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("law registry admission"));
    let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), [0; 32], 0, 1, semio_os_spr::HybridLogicalTimestamp::new(1, 0), "law-actor".into(), None, None, None));
    let request = ArtifactStoreOneItemPreparationRequest {
        operation: semio_framework_job::OperationId(1),
        generation: semio_framework_job::Generation(1),
        base_revision: [0; 32],
        lane: HistoryLane::Document,
        authority,
        base: SnapshotRead::new(Arc::clone(&root), lease),
        mutation,
        mutation_retirement: Arc::new(OwnedValueRetirementFactory::<M>::default()),
        snapshot_retirement: Arc::new(SharedValueRetirementFactory::<P>::default()),
    };
    (root, request)
}

/// 🎟️ The production interactive receiving floor: a scope needs setup items, control items and its quantum, so a step grant alone never opens one.
const RECEIVING_FLOOR:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096};

/// 🪙️ Lends the receiving scope its production floor beneath the step's own grant, which still quotes the step itself.
fn receiving_turn(step:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:step.maximum_items.max(RECEIVING_FLOOR.maximum_items),maximum_copy_bytes:step.maximum_copy_bytes.max(RECEIVING_FLOOR.maximum_copy_bytes),maximum_capacity_bytes:step.maximum_capacity_bytes.max(RECEIVING_FLOOR.maximum_capacity_bytes),maximum_release_bytes:step.maximum_release_bytes.max(RECEIVING_FLOOR.maximum_release_bytes),maximum_depth:step.maximum_depth.max(RECEIVING_FLOOR.maximum_depth)}}

/// ⚖️ Drives `mutation` over `snapshot` to `Prepared`, then closes the preparation with quoted grants only, asserting every receipt fits its grant and equals the observed allocation.
pub fn drive_one_item_preparation_law<P, M>(factory: &Arc<dyn ArtifactStoreOneItemPreparationFactory<P, M>>, snapshot: P, mutation: M, body:usize, grant: ArtifactStoreOneItemGrant) -> OneItemPreparationLaw<P, M>
where
    P: RetireOwned + Send + Sync + 'static,
    M: RetireOwned + ArtifactCanonicalJsonTree + Clone + Send + Sync + 'static,
{
    let (_root, request) = one_item_preparation_law_request(snapshot, mutation);
    let footprint = factory.preflight(&request.mutation, request.lane).unwrap_or_else(|error| panic!("law preflight refused: {error}"));
    assert!(footprint.is_admissible(), "law footprint {footprint:?} is not admissible");
    let (mut owner, birth) = match factory.begin(request, grant) {
        Ok(begun) => begun,
        Err((error, _)) => panic!("law preparation refused its birth: {error}"),
    };
    assert!(birth.fits(grant.retained_grant()));
    let (mut retained, mut idle, mut turns) = (birth.retained_capacity_bytes, 0usize, 0usize);
    let (mut live, mut peak) = (birth.retained_capacity_bytes, birth.retained_capacity_bytes);
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1),Generation(1),RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096},||Some(1),u64::MAX,1<<20);
    let mut decoder=OriginalJobDecodeOwner::empty();
    let prepared = loop {
        turns += 1;
        let mut out=None;let mut advanced=None;
        caller.turn_with_decoder(receiving_turn(grant.retained_grant()),&mut decoder,|cx|{cx.with_native_receiving(&mut out,|control,_|{advanced=Some(owner.advance(body,grant,control));Ok(())})?;Ok(())}).unwrap_or_else(|error| panic!("law preparation failed at turn {turns}: {error:?}"));
        let step=match advanced{Some(Ok(step))=>step,Some(Err(_))=>panic!("law preparation refused at turn {turns}"),None=>ArtifactStoreOneItemPreparationStep::Blocked};
        match step {
            ArtifactStoreOneItemPreparationStep::Prepared(_, progress) => {
                assert!(progress.fits(grant.retained_grant()));
                retained += progress.retained_capacity_bytes;
                live += progress.retained_capacity_bytes;
                peak = peak.max(live);
                break owner.take_prepared().expect("a prepared step owns its prepared edit");
            }
            ArtifactStoreOneItemPreparationStep::Progress(_, progress) => {
                assert!(progress.fits(grant.retained_grant()), "law receipt {progress:?} exceeds {grant:?}");
                retained += progress.retained_capacity_bytes;
                live += progress.retained_capacity_bytes;
                peak = peak.max(live);
                live = live.saturating_sub(progress.released_bytes);
                idle = 0;
            }
            ArtifactStoreOneItemPreparationStep::Blocked => {
                idle += 1;
                assert!(idle < 64, "law preparation stalled under {grant:?}");
            }
        }
    };
    let report = OneItemPreparationLaw { post: Arc::clone(&prepared.post_snapshot()), inverse: prepared.edit().inverse.iter().cloned().collect(), turns, close_turns: 0, retained_capacity_bytes: retained, peak_live_capacity_bytes: peak };
    drop(prepared);
    owner.begin_close();
    let mut report = report;
    for close_turns in 0..100_000 {
        if owner.terminal_is_empty() {
            assert_eq!(observe(|| drop(owner)).1.requested_bytes, 0);
            let retirement = receiving_turn(Default::default());
            for _ in 0..4096 {
                if decoder.terminal_is_empty() { break }
                caller.turn(retirement, |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).unwrap_or_else(|error| panic!("law decoder retirement failed: {error:?}"));
            }
            assert!(decoder.terminal_is_empty(), "law decoder did not return its Source alias");
            drop(decoder);
            caller.retire(retirement);
            report.close_turns = close_turns;
            return report;
        }
        if owner.has_pending_receiving_recovery() {
            let demand = owner.pending_receiving_demand().unwrap_or_default();
            let step = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            let mut out = None;
            let mut recovered = None;
            let (_, heap) = observe(|| caller.turn_with_decoder(receiving_turn(step), &mut decoder, |cx| {
                cx.with_native_receiving(&mut out, |control, _| {
                    recovered = Some(control.with_retirement(step, |original| Ok::<_, ValueError>(owner.finish_receiving_recovery(body, original)))?);
                    Ok(())
                })?;
                Ok(())
            }).unwrap_or_else(|error| panic!("law close receiving failed: {error:?}")));
            let receipt = caller.receipt();
            assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes), "law recovery accounting disagrees with its whole-turn receipt");
            if let Some(turn) = recovered { turn.result.unwrap_or_else(|error| panic!("law close recovery refused: {error:?}")); }
            continue;
        }
        let copy = owner.next_close_copy_byte_demand().unwrap();
        let quote = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_close_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: owner.next_close_release_byte_demand().unwrap(), maximum_depth: owner.next_close_depth_demand().unwrap() };
        let (step, heap) = observe(|| {
            let mut closed = None;
            caller.retirement_turn_with_decoder(quote.retained_grant(), &mut decoder, |cx| {
                let grant = cx.retained_grant();
                let Some((poll, performed)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|control| control.with_original_close(|original| Ok::<_, ValueError>(owner.close_original_step(original, effect)))) )? else { return Ok(false) };
                let poll = poll?;
                let step = match poll { RetainedWorkPoll::Complete(turn) => turn.result.map_err(|failure| failure.into_value_error())?, RetainedWorkPoll::Pending { .. } => RetainedCloneStep::Progress(Default::default()) };
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                cx.consume_retained(step.progress())?;
                closed = Some(step);
                Ok(true)
            }).unwrap_or_else(|error| panic!("law close failed: {error:?}"));
            closed.expect("law close step")
        });
        assert!(step.progress().fits(quote.retained_grant()), "law close receipt {:?} exceeds its quote {quote:?}", step.progress());
        let turn = caller.receipt();
        assert_eq!((heap.requested_bytes, heap.released_bytes), (turn.retained_capacity_bytes, turn.released_bytes), "law close accounting disagrees with the receipt of its whole turn");
        assert!(turn.retained_capacity_bytes >= step.progress().retained_capacity_bytes && turn.released_bytes >= step.progress().released_bytes, "law close turn receipt {turn:?} omits its step {:?}", step.progress());
    }
    panic!("law preparation did not close under its quoted grants");
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
