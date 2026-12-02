//! 📋️ Exercises successive streamed appends at a real inverse page boundary.
use semio_framework_value_native_owned::list::PagedList;
use semio_os_spr::TransactionRef;
use semio_os_store_testing_doubles::{close_demo_artifact_store, demo_closable_store_owners, drain_channel_for_test, store::ArtifactStore};
use semio_os_store_testing_fixtures::{DemoSnapshot, demo::{AddN, DemoMutation}};
use semio_os_store_testing_prelude::{Backbones, ChannelBackbone, create_document_envelope};
use semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;

#[path = "../../../../../🧪️tests/🧪️tool-transaction/🧺️batch/🦀️.rs"]
mod batch;

#[semio_framework_async_macros::async_test]
async fn streamed_inverse_pages_accept_another_tick_and_commit() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧪️tool-transaction/inverse-page.json")).expect("inverse page law");
    let natural = |key| law[key].as_u64().expect("law natural number") as usize;
    let initial = law["initial"].as_i64().expect("law initial value") as i32;
    let ticks = |index: usize| law["ticks"][index].as_array().expect("law deltas").iter().map(|delta| DemoMutation::AddN(AddN { delta: delta.as_i64().expect("law delta") as i32 })).collect();
    let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(initial) }, None, &ArtifactPackGenesisProducer);
    let mut store = ArtifactStore::bare(envelope).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error, _)| panic!("test store owner catalog: {error}"));
    store.closes_on_drop();
    let (channel, remote) = ChannelBackbone::pair("inverse-page").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach test backbone");
    let _ = drain_channel_for_test(&remote).expect("drain the attach announcement");
    let reference = TransactionRef { id: "tx-inverse-page".into(), tool: "demo#import".into() };
    batch::publish_batch(&mut store, 1, ticks(0), Some(&reference), true).await;
    let edit_id = store.open_transaction().expect("open transaction").edit_id.clone();
    {
        let parts = store.parts();
        let edit = parts.log.envelope.vcs.edits.iter_mut().find(|edit| edit.id == edit_id).expect("open edit");
        let mut inverse = PagedList::with_page_items(natural("pageItems"));
        assert_eq!(edit.inverse.len(), 1);
        inverse.try_push(edit.inverse.pop().expect("first inverse")).expect("first slot on a two-item page");
        assert_eq!(inverse.capacity(), natural("pageItems"));
        *edit.inverse = inverse;
    }
    batch::publish_batch(&mut store, 2, ticks(1), Some(&reference), true).await;
    assert_eq!(store.open_transaction().expect("still open").edit_id, edit_id);
    let edit = store.envelope().vcs.edits.iter().find(|edit| edit.id == edit_id).expect("streamed edit");
    assert_eq!((edit.inverse.len(), edit.inverse.capacity()), (natural("streamedInverseCount"), natural("streamedInverseCapacity")));
    assert!(batch::announced_operations(&remote).is_empty());
    batch::publish_batch(&mut store, 3, ticks(2), Some(&reference), false).await;
    assert!(store.open_transaction().is_none());
    assert_eq!(store.snapshot_ref().n, Some(natural("finalSnapshot") as i32));
    assert_eq!(store.envelope().vcs.edits.len(), 1);
    let edit = &store.envelope().vcs.edits[0];
    assert_eq!(edit.id, edit_id);
    let final_count = natural("finalInverseCount");
    assert_eq!((edit.forwards.len(), edit.inverse.len()), (final_count, final_count));
    assert!(edit.finished_at.is_some());
    let announced = batch::announced_operations(&remote);
    assert_eq!(announced.len(), final_count);
    assert!(announced.iter().all(|envelope| envelope.transaction.as_ref() == Some(&reference)));
    close_demo_artifact_store(&mut store);
}
