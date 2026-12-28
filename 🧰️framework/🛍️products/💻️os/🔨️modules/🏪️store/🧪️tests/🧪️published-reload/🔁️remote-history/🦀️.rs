//! 🔁️ Another replica's undo and redo arrive while a publication holds reserved causal seeds: neither asserts, both apply.

use super::*;
use semio_framework_value::testing::physical_test_close_grant;
use semio_os_store_testing_doubles::{DemoOneItemPreparationFactory, batch_turn_grant, close_durable_publication, drain_channel_for_test};
use semio_os_store_testing_prelude::{Arc, ArtifactStoreOneItemAdvance, ArtifactStoreOneItemPreparationFactory, BackboneMessage, ChannelBackboneRemote, FixtureStoreReceiving};

async fn replica(name: &str) -> (DemoStore, ChannelBackboneRemote) {
    let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut owners = demo_closable_store_owners();
    owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message((wires()[0].1)(owners.operation_wire));
    store.install_document_store_owners_exact(owners);
    store.closes_on_drop();
    let (channel, remote) = ChannelBackbone::pair(name).await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    let _ = drain_channel_for_test(&remote).expect("drain the attach announcement");
    (store, remote)
}

fn sent(remote: &ChannelBackboneRemote) -> Vec<semio_os_spr::MutationEnvelope> {
    drain_channel_for_test(remote)
        .expect("drain")
        .into_iter()
        .flat_map(|message| match message {
            BackboneMessage::Mutations { envelopes } => semio_os_spr::decode_envelopes(&envelopes).expect("announced envelopes decode"),
            _ => Vec::new(),
        })
        .collect()
}

async fn overtaken_at(turns: usize, redo: bool) -> bool {
    let (mut peer, peer_remote) = replica("remote-history-peer").await;
    let (mut store, _remote) = replica("remote-history-local").await;
    test_support::dispatch_test_command(&mut peer, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 5 })], transaction: None }).await.expect("the peer's edit");
    for envelope in sent(&peer_remote) {
        store.ingest_remote(envelope).await.expect("the peer's edit arrives");
    }
    test_support::dispatch_test_command(&mut peer, ArtifactCommand::Undo).await.expect("the peer undoes");
    let mut history = sent(&peer_remote);
    if redo {
        for envelope in std::mem::take(&mut history) {
            store.ingest_remote(envelope).await.expect("the undo arrives");
        }
        test_support::dispatch_test_command(&mut peer, ArtifactCommand::Redo).await.expect("the peer redoes");
        history = sent(&peer_remote);
    }
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(2), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![DemoMutation::AddN(AddN { delta: 1 })], Some(&factory), None)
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
    if published {
        store.flush_published_apply_batch(&mut publication).await.expect("flush");
        assert!(publication.acknowledge());
    } else {
        for envelope in history {
            store.ingest_remote(envelope).await.expect("a remote history step during a reservation");
        }
        assert_eq!(store.snapshot_ref().n, Some(if redo { 5 } else { 0 }));
        store.cancel_apply_batch(&mut publication);
    }
    close_durable_publication(&mut publication);
    published
}

#[semio_framework_async_macros::async_test]
async fn a_remote_undo_and_redo_get_through_at_every_turn_of_a_publication() {
    for redo in [false, true] {
        let mut turns = 1;
        while !overtaken_at(turns, redo).await {
            turns += 1;
            assert!(turns < 4_096, "the sweep reaches the commit");
        }
    }
}
