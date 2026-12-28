//! 🧩️ One working copy per edit: a batch whose items take over the staged post keeps every refusal whole.
use super::*;
use semio_framework_value::testing::physical_test_close_grant;
use semio_os_store_testing_doubles::{batch_turn_grant, close_durable_publication};
use semio_os_store_testing_prelude::{Arc, ArtifactStoreOneItemAdvance, ArtifactStoreOneItemPreparationFactory, FixtureStoreReceiving};

#[derive(Debug, PartialEq)]
struct Standing {
    document: Option<i32>,
    generation: u64,
    revision: [u8; 32],
    forwards: usize,
    document_holders: usize,
    lease_holders: usize,
    displaced: usize,
}

async fn standing(store: &mut ArtifactStore<DemoSnapshot, DemoMutation>) -> Standing {
    store.pump().await.expect("maintenance returns released owners");
    Standing {
        document: store.snapshot().expect("snapshot").n,
        generation: store.generation_now(),
        revision: store.content_revision_now(),
        forwards: store.envelope().vcs.edits.iter().map(|edit| edit.forwards.len()).sum(),
        document_holders: Arc::strong_count(&store.live.current),
        lease_holders: store.owners.snapshot_read_leases.strong_count(),
        displaced: store.owners.displaced_retirements.owners.len(),
    }
}

/// 📬️ Drives one cold-family batch to publication or refusal and closes it; `true` when it published.
async fn drive(store: &mut ArtifactStore<DemoSnapshot, DemoMutation>, operation: u64, mutations: Vec<DemoMutation>) -> bool {
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = cold_mutation_apply_preparation_factory::<DemoSnapshot, DemoMutation>();
    assert!(factory.adopts_staged(&mutations[0]), "the cold family takes over the staged post");
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations, Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    let physical = physical_test_close_grant();
    let mut receiving_fixture = FixtureStoreReceiving::new(physical);
    let grant = batch_turn_grant();
    let mut published = None;
    for _ in 0..1_048_576 {
        let step = receiving_fixture.receive_with_work(|receiving| {
            receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("batch decoder capacity");
            store.advance_apply_batch(&mut publication, physical.maximum_copy_bytes, grant, receiving)
        });
        match step.expect("bounded batch step") {
            ArtifactStoreOneItemAdvance::Published(_, _) => { published = Some(true); break; }
            ArtifactStoreOneItemAdvance::PreparationRefused => { published = Some(false); break; }
            _ => {}
        }
    }
    let published = published.expect("the batch ends");
    if published {
        store.flush_published_apply_batch(&mut publication).await.expect("flush the published gesture");
        assert!(publication.acknowledge(), "a published batch is acknowledged");
    } else {
        store.cancel_apply_batch(&mut publication);
    }
    close_durable_publication(&mut publication);
    published
}

fn gesture(third: DemoMutation) -> Vec<DemoMutation> {
    vec![set(2), add(3), third, set(8), add(1)]
}

#[semio_framework_async_macros::async_test]
async fn a_refused_third_item_leaves_the_document_and_every_owner_as_before() {
    let (mut store, _remote) = attached_store(Some(1)).await;
    let before = standing(&mut store).await;
    let refused = vec![set(2), DemoMutation::DeleteN(DeleteN {}), set(7), set(8), add(1)];
    assert!(!drive(&mut store, 1, refused).await, "setting a deleted number is refused");
    assert_eq!(standing(&mut store).await, before);
}

#[semio_framework_async_macros::async_test]
async fn an_admitted_batch_of_five_equals_five_single_applications() {
    let (mut batched, _batched_remote) = attached_store(Some(1)).await;
    assert!(drive(&mut batched, 1, gesture(add(5))).await);
    let (mut single, _single_remote) = attached_store(Some(1)).await;
    for (operation, mutation) in gesture(add(5)).into_iter().enumerate() {
        assert!(drive(&mut single, operation as u64 + 1, vec![mutation]).await);
    }
    assert_eq!(standing(&mut batched).await.document, standing(&mut single).await.document);
    assert_eq!(standing(&mut batched).await.document, Some(9));
    assert_eq!(standing(&mut batched).await.forwards, 5);
}

/// 🧷️ Everything a refused or cancelled edit must leave alone.
#[derive(Debug, PartialEq)]
struct Untouched {
    standing: Standing,
    edits: usize,
    stored: (Vec<u8>, Vec<u8>),
}

async fn untouched(store: &mut ArtifactStore<DemoSnapshot, DemoMutation>) -> Untouched {
    let standing = standing(store).await;
    let files = print_document_pack(store.envelope()).await.expect("pack prints");
    Untouched { standing, edits: store.envelope().vcs.edits.len(), stored: (files.pack, files.spr) }
}

/// ✂️ Starts an edit, advances it `turns` turns and cancels it before it publishes.
async fn cancel_after(store: &mut ArtifactStore<DemoSnapshot, DemoMutation>, operation: u64, mutations: Vec<DemoMutation>, turns: usize) {
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = cold_mutation_apply_preparation_factory::<DemoSnapshot, DemoMutation>();
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations, Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    let physical = physical_test_close_grant();
    let mut receiving_fixture = FixtureStoreReceiving::new(physical);
    let grant = batch_turn_grant();
    for _ in 0..turns {
        let step = receiving_fixture.receive_with_work(|receiving| {
            receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("batch decoder capacity");
            store.advance_apply_batch(&mut publication, physical.maximum_copy_bytes, grant, receiving)
        });
        assert!(!matches!(step.expect("bounded batch step"), ArtifactStoreOneItemAdvance::Published(_, _)), "cancelled too late");
    }
    store.cancel_apply_batch(&mut publication);
    close_durable_publication(&mut publication);
}

#[semio_framework_async_macros::async_test]
async fn a_refusal_or_a_cancel_at_any_place_leaves_everything_as_before_and_the_next_edit_works() {
    for size in [1usize, 2, 100, 1_000] {
        let mut places = vec![0, size / 2, size - 1];
        places.dedup();
        for at in places {
            let (mut store, remote) = attached_store(if at == 0 { None } else { Some(1) }).await;
            let before = untouched(&mut store).await;
            let mut mutations: Vec<DemoMutation> = (0..size).map(|_| set(2)).collect();
            if at > 0 {
                mutations[at - 1] = DemoMutation::DeleteN(DeleteN {});
            }
            assert!(!drive(&mut store, 1, mutations).await, "{size} operations, refused at {at}");
            assert_eq!(untouched(&mut store).await, before, "{size} operations, refused at {at}");
            assert!(announced_operations(&remote).is_empty(), "{size} operations, refused at {at}");
            assert!(drive(&mut store, 2, vec![DemoMutation::AssignN(AssignN { n: Some(5) })]).await);
            assert_eq!(standing(&mut store).await.document, Some(5));
        }

        let (mut store, remote) = attached_store(Some(1)).await;
        let before = untouched(&mut store).await;
        cancel_after(&mut store, 1, (0..size).map(|_| set(2)).collect(), size).await;
        assert_eq!(untouched(&mut store).await, before, "{size} operations, cancelled");
        assert!(announced_operations(&remote).is_empty(), "{size} operations, cancelled");

        store.limit_history_identities(0);
        let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = cold_mutation_apply_preparation_factory::<DemoSnapshot, DemoMutation>();
        let refused = store.begin_outbound_apply_batch(semio_framework_job::OperationId(2), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), (0..size).map(|_| set(2)).collect(), Some(&factory), None);
        let Err(rejected) = refused else { panic!("{size} operations fit a history without room") };
        assert!(rejected.reason.contains("full"), "{}", rejected.reason);
        drop(rejected);
        assert_eq!(untouched(&mut store).await, before, "{size} operations, no history room");
        store.limit_history_identities(usize::MAX);
        assert!(drive(&mut store, 3, vec![set(7)]).await);
        assert_eq!(standing(&mut store).await.document, Some(7));
    }
}

/// 🧷️ Law: only an artifact that declares that a refusal leaves its value unchanged is written in place; any other one gets a copy.
#[test]
fn an_artifact_without_the_declaration_still_gets_the_copy() {
    use semio_os_store_testing_prelude::replay::ColdFoldProjection;
    let mut declared = Arc::new(DemoSnapshot { n: Some(1) });
    let address = Arc::as_ptr(&declared);
    declared.fold_operation(&set(2), 0);
    assert_eq!((declared.n, Arc::as_ptr(&declared) == address), (Some(2), true), "declared: replayed in place");
    let mut other = Arc::new(DemoSnapshot { n: Some(1) });
    let address = Arc::as_ptr(&other);
    other.fold_operation(&LossyMutation::SetN(LossySetN { n: 2 }), 0);
    assert_ne!(Arc::as_ptr(&other), address, "not declared: replayed onto a copy");
    let factory = cold_mutation_apply_preparation_factory::<DemoSnapshot, LossyMutation>();
    assert!(!factory.adopts_staged(&LossyMutation::SetN(LossySetN { n: 2 })), "not declared: no item takes over the staged post");
}
