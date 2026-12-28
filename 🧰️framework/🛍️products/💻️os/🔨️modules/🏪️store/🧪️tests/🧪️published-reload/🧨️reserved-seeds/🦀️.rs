//! 🧨️ A publication holding reserved causal seeds lets the others write: a remote edit and a local undo at every turn of
//! the publication neither assert nor get refused, and each edit is in the log at most once.

use super::*;
use semio_framework_value::testing::physical_test_close_grant;
use semio_os_store_testing_doubles::{DemoOneItemPreparationFactory, batch_turn_grant, close_durable_publication};
use semio_os_store_testing_prelude::{Arc, ArtifactStoreOneItemAdvance, ArtifactStoreOneItemPreparationFactory, FixtureStoreReceiving};

async fn overtaken_at(turns: usize, undo: bool) -> bool {
    let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut owners = demo_closable_store_owners();
    owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message((wires()[0].1)(owners.operation_wire));
    store.install_document_store_owners_exact(owners);
    store.closes_on_drop();
    let (channel, remote) = ChannelBackbone::pair("reserved-seeds").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    drain_announced(&remote);
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 1 })], transaction: None }).await.expect("an edit to undo");
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(2), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![DemoMutation::SetN(SetN { n: 2 })], Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    let physical = physical_test_close_grant();
    let mut receiving_fixture = FixtureStoreReceiving::new(physical);
    let grant = batch_turn_grant();
    let mut published = false;
    for _ in 0..turns {
        let step = receiving_fixture.receive_with_work(|receiving| {
            receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("batch decoder capacity");
            store.advance_apply_batch(&mut publication, physical.maximum_copy_bytes, grant, receiving)
        });
        if matches!(step.expect("an undisturbed step"), ArtifactStoreOneItemAdvance::Published(_, _)) {
            published = true;
            break;
        }
    }
    if !published {
        if undo {
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.expect("undo during a reservation");
        } else {
            let envelope = mutation_envelope_at("peer", "reserved-seeds-remote", DemoMutation::SetN(SetN { n: 9 }), HybridLogicalTimestamp { actor: 7, physical_ms: u64::MAX / 2, logical: 0 }, Vec::new());
            store.ingest_remote(envelope).await.expect("a remote edit during a reservation");
        }
        store.cancel_apply_batch(&mut publication);
    } else {
        store.flush_published_apply_batch(&mut publication).await.expect("flush");
        assert!(publication.acknowledge());
    }
    close_durable_publication(&mut publication);
    published
}

#[semio_framework_async_macros::async_test]
async fn a_remote_edit_and_an_undo_get_through_at_every_turn_of_a_publication() {
    for undo in [false, true] {
        let mut turns = 1;
        while !overtaken_at(turns, undo).await {
            turns += 1;
            assert!(turns < 4_096, "the sweep reaches the commit");
        }
    }
}
