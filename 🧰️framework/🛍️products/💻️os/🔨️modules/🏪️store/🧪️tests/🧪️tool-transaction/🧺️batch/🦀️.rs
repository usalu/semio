//! 📬️ Drives a batched gesture through its original Store publication.
use semio_framework_value::testing::physical_test_close_grant;
use semio_os_store_testing_doubles::{DemoOneItemPreparationFactory, batch_turn_grant, close_durable_publication, drain_channel_for_test};
use semio_os_store_testing_fixtures::{DemoSnapshot, demo::DemoMutation};
use semio_os_store_testing_prelude::{Arc, ArtifactStore, ArtifactStoreOneItemAdvance, ArtifactStoreOneItemPreparationFactory, BackboneMessage, ChannelBackboneRemote, FixtureStoreReceiving};

/// 📨️ Drains the operation announcements, keeping history transitions out of the gesture count.
pub(super) fn announced_operations(remote: &ChannelBackboneRemote) -> Vec<semio_os_spr::MutationEnvelope> {
    drain_channel_for_test(remote)
        .expect("drain")
        .into_iter()
        .flat_map(|message| match message {
            BackboneMessage::Mutations { envelopes } => semio_os_spr::decode_envelopes(&envelopes).expect("announced envelopes decode"),
            _ => Vec::new(),
        })
        .filter(|envelope| !semio_os_spr::is_history_transition(envelope))
        .collect()
}

pub(super) async fn publish_batch(store: &mut ArtifactStore<DemoSnapshot, DemoMutation>, operation: u64, mutations: Vec<DemoMutation>, reference: Option<&semio_os_spr::TransactionRef>, open: bool) {
    let physical = physical_test_close_grant();
    let mut receiving_fixture = FixtureStoreReceiving::new(physical);
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations, Some(&factory), reference.cloned())
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    publication.set_transaction_open(open);
    let grant = batch_turn_grant();
    let published = (0..1_048_576).any(|_| {
        let phase = publication.phase();
        let step = receiving_fixture.receive_with_work(|receiving| {
            receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("batch decoder capacity");
            store.advance_apply_batch(&mut publication, physical.maximum_copy_bytes, grant, receiving)
        });
        match step.expect("bounded batch step") {
            ArtifactStoreOneItemAdvance::Published(_, _) => true,
            ArtifactStoreOneItemAdvance::PreparationRefused | ArtifactStoreOneItemAdvance::Complete => {
                panic!("batch {operation} refused from {phase:?}: {:?}", publication.fault());
            }
            _ => false,
        }
    });
    assert!(published, "batch {operation} stalled before publication at {:?}: {:?}", publication.phase(), publication.progress());
    store.flush_published_apply_batch(&mut publication).await.expect("flush the published gesture");
    assert!(publication.acknowledge(), "batch {operation} did not acknowledge at {:?}", publication.phase());
    close_durable_publication(&mut publication);
}
