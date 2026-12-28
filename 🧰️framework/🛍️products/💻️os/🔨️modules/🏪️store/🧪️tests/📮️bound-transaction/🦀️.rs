//! 📮️ LAW: a bound document store records and announces a tool transaction's gesture exactly as it does a plain one.

use super::outbound_announcement_tests::drain_announced;
use super::*;

type DemoStore = ArtifactStore<DemoSnapshot, DemoMutation>;

async fn bound_store() -> (DemoStore, ChannelBackbone) {
    let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("envelope"), &semio_os_store_testing_doubles::DemoMemberStoreProducer::<DemoMutation>::new()).await;
    let mut owners = demo_closable_store_owners();
    owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(owners.operation_wire.with_original_wire_value_receiving());
    store.install_document_store_owners_exact(owners);
    store.closes_on_drop();
    let (channel, remote) = ChannelBackbone::pair("bound-transaction").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    drain_announced(&remote);
    (store, remote)
}

fn publish(store: &mut DemoStore, operation: u64, value: i32, transaction: Option<&str>, open: bool) {
    let mut receiving_fixture = FixtureStoreReceiving::new(physical_test_close_grant());
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let transaction = transaction.map(|id| protocol::TransactionRef { id: id.into(), tool: "demo#drag".into() });
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![DemoMutation::SetN(SetN { n: value })], Some(&factory), transaction)
        .unwrap_or_else(|rejected| panic!("outbound batch admission: {}", rejected.reason));
    publication.set_transaction_open(open);
    let grant = batch_turn_grant();
    let mut published = false;
    for _ in 0..1_048_576 {
        if let ArtifactStoreOneItemAdvance::Published(_, _) = receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)).expect("bounded batch step") {
            published = true;
            break;
        }
    }
    assert!(published, "the batch publishes");
    assert!(publication.acknowledge(), "a published batch acknowledges");
    close_batch(|close| {
        if publication.holds_store_custody() {
            return semio_os_store_testing_doubles::store::closed_with(close, |effect| {
                store.prepare_apply_batch_close(&mut publication, effect).map(|progress| semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)
            });
        }
        semio_os_store_testing_doubles::store::closed_with(close, |effect| publication.close_step(effect))
    });
    assert!(publication.terminal_is_empty(), "a closed publication keeps nothing");
    for _ in 0..1_048_576 {
        if semio_framework_value::testing::fx(physical_test_close_grant(), |effect| store.advance_original_outbound(effect)).expect("the queued announcement delivers").is_none() {
            return;
        }
    }
    panic!("the queued announcement never drains");
}

/// 🧭️ The applied ids the store's cursor and its history rows are read from.
fn cursor_ids(store: &DemoStore) -> Vec<String> {
    store.envelope().cursor.as_ref().expect("a live cursor").applied_edit_ids.iter().cloned().collect()
}

/// 🧾️ One committed gesture: one announcement, one history row, one generation, and undo restores.
async fn one_gesture(transaction: Option<&str>, stays_open_first: bool) {
    let shape = format!("transaction {transaction:?}, streamed {stays_open_first}");
    let (mut store, remote) = bound_store().await;
    let generation = store.generation_now();
    if stays_open_first {
        publish(&mut store, 1, 3, transaction, true);
        assert_eq!(drain_announced(&remote).0.len(), 0, "{shape}: an open transaction announces nothing");
    }
    publish(&mut store, 2, 7, transaction, false);
    assert_eq!(drain_announced(&remote).0.len(), if stays_open_first { 2 } else { 1 }, "{shape}: announcements");
    assert_eq!(store.applied_edit_ids().len(), 1, "{shape}: history rows");
    let edit = store.applied_edit_ids().last().cloned();
    assert_eq!(cursor_ids(&store), store.applied_edit_ids().iter().cloned().collect::<Vec<_>>(), "{shape}: cursor");
    assert_eq!(store.envelope().vcs.edits.iter().filter(|candidate| Some(&candidate.id) == edit.as_ref()).count(), 1, "{shape}: the row has its edit");
    assert!(store.open_transaction().is_none(), "{shape}: the transaction is closed");
    assert_eq!(store.generation_now(), generation + if stays_open_first { 2 } else { 1 }, "{shape}: generations");
    assert_eq!(store.snapshot_ref().n, Some(7), "{shape}: applied");
    if transaction.is_some() {
        publish(&mut store, 3, 11, Some("tx-second"), false);
        assert_eq!(drain_announced(&remote).0.len(), 1, "{shape}: the second transaction is announced");
        assert_eq!(store.applied_edit_ids().len(), 2, "{shape}: the second transaction adds its own row");
        assert_eq!(store.applied_edit_ids().first().cloned(), edit, "{shape}: the first transaction stays");
        assert_eq!(cursor_ids(&store).len(), 2, "{shape}: cursor holds both");
        assert_eq!(store.snapshot_ref().n, Some(11), "{shape}: the second applies on the first");
        test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.expect("undo of the second");
        assert_eq!(store.snapshot_ref().n, Some(7), "{shape}: undo keeps the first transaction");
    }
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.expect("undo");
    assert_eq!(store.snapshot_ref().n, Some(0), "{shape}: undo restores");
}

#[semio_framework_async_macros::async_test]
async fn a_plain_gesture_is_recorded_and_announced() {
    one_gesture(None, false).await;
}

#[semio_framework_async_macros::async_test]
async fn a_closed_transaction_gesture_is_recorded_and_announced() {
    one_gesture(Some("tx-first"), false).await;
}

#[semio_framework_async_macros::async_test]
async fn a_streamed_transaction_gesture_is_recorded_and_announced_when_it_closes() {
    one_gesture(Some("tx-first"), true).await;
}
