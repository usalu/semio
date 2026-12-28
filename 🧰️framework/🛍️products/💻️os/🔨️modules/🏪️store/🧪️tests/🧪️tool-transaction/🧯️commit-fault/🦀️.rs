//! 🧯️ A commit refused for any reason leaves the document, the log and the generation as they were; it never leaves an edit
//! visible while the publication counts as unpublished. The refusal is injected at every step of the displaced queue's
//! headroom, which every retained replacement of a commit draws from.
use super::*;
use semio_framework_value::testing::physical_test_close_grant;
use semio_os_store_testing_doubles::{DemoOneItemPreparationFactory, batch_turn_grant, close_durable_publication};
use semio_os_store_testing_prelude::{Arc, ArtifactStoreOneItemAdvance, ArtifactStoreOneItemPreparationFactory, FixtureStoreReceiving};

const DISPLACED_CAPACITY: usize = 1_024;

fn observed(store: &ArtifactStore<DemoSnapshot, DemoMutation>) -> (u64, [u8; 32], usize) {
    (store.generation_now(), store.content_revision_now(), store.envelope().vcs.edits.iter().map(|edit| edit.forwards.len()).sum())
}

async fn refused_or_complete(headroom: usize, appending: bool) {
    let (mut store, _remote) = attached_store(Some(0)).await;
    let reference = transaction("commit-fault");
    let gesture = appending.then_some(&reference);
    if appending {
        publish_batch(&mut store, 1, vec![set(1)], gesture, true).await;
    }
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(2), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![set(2)], Some(&factory), gesture.cloned())
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    let physical = physical_test_close_grant();
    let mut receiving_fixture = FixtureStoreReceiving::new(physical);
    let grant = batch_turn_grant();
    let before = observed(&store);
    let mut reservation = None;
    let mut published = false;
    for _ in 0..1_048_576 {
        if reservation.is_none() && format!("{:?}", publication.phase()) == "Publishing" {
            let free = DISPLACED_CAPACITY - store.owners.displaced_retirements.owners.len();
            reservation = Some(store.owners.displaced_retirements.reserve_owner_slots(free - headroom).expect("saturate the displaced queue"));
        }
        let step = receiving_fixture.receive_with_work(|receiving| {
            receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("batch decoder capacity");
            store.advance_apply_batch(&mut publication, physical.maximum_copy_bytes, grant, receiving)
        });
        match step {
            Ok(ArtifactStoreOneItemAdvance::Published(_, _)) => { published = true; break; }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let after = observed(&store);
    if published {
        assert!(after.2 == before.2 + 1 && after.0 > before.0, "headroom {headroom}: published means visible and counted: {before:?} {after:?}");
        assert!(publication.acknowledge(), "headroom {headroom}: a published batch is acknowledged");
    } else {
        assert_eq!(after, before, "headroom {headroom}: a refused commit changes nothing");
        store.cancel_apply_batch(&mut publication);
    }
    if let Some(reservation) = reservation {
        store.owners.displaced_retirements.release_owner_slots(reservation).expect("return the injected pressure");
    }
    close_durable_publication(&mut publication);
}

#[semio_framework_async_macros::async_test]
async fn a_commit_refused_at_any_headroom_leaves_nothing_behind() {
    for headroom in 0..=32 {
        refused_or_complete(headroom, false).await;
        refused_or_complete(headroom, true).await;
    }
}
