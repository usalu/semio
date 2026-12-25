//! 🧱️ LAW: a document the store let the author edit opens again (`🧫️fixtures/🧫️history-id-limit`, independent twin `🟦️.ts`).

use super::*;

/// 🗃️ The corpus case of `name` as the store holds it after its gestures.
async fn edited(name: &str) -> (DemoStore, usize) {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️history-id-limit/🔣️.json")).expect("history id limit corpus");
    let row = corpus["cases"].as_array().expect("cases").iter().find(|row| row["name"] == name).expect("named case").clone();
    let mut store = empty().await;
    let (channel, remote) = ChannelBackbone::pair("history-id-limit").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    drain_announced(&remote);
    let (mut operation, mut next_value) = (0u64, 0i32);
    for gesture in row["gestures"].as_array().expect("gestures") {
        for _ in 0..gesture[1].as_u64().expect("times") {
            operation += 1;
            publish_queued_gesture(&mut store, operation, gesture[0].as_u64().expect("operations") as usize, &mut next_value);
            drain_announced(&remote);
        }
    }
    (store, operation as usize)
}

/// 🫙️ A demo store with an empty history.
async fn empty() -> DemoStore {
    let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut owners = demo_closable_store_owners();
    owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(owners.operation_wire.with_original_pack_value_receiving());
    store.install_document_store_owners_exact(owners);
    store.closes_on_drop();
    store
}

/// 📮️ Saves the case as pack and history and opens the pair in a fresh store.
async fn saves_and_opens(name: &str) {
    let (store, edits) = edited(name).await;
    assert_eq!(store.envelope().vcs.edits.len(), edits, "{name}: every gesture is one edit");
    let files = print_document_pack(store.envelope()).await.unwrap_or_else(|error| panic!("{name}: the document does not save: {error:?}"));
    let parsed = parse_document_pack::<DemoSnapshot, DemoMutation>(&files.pack, &files.spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap_or_else(|error| panic!("{name}: the saved document does not parse: {error:?}"));
    let mut reopened = empty().await;
    reopened.reset(parsed.into_envelope()).await.unwrap_or_else(|error| panic!("{name}: the saved document does not open: {error:?}"));
    assert_eq!(reopened.snapshot_ref().n, store.snapshot_ref().n, "{name}: the reopened document is the saved one");
}

#[semio_framework_async_macros::async_test]
async fn single_below() { saves_and_opens("single below").await; }

#[semio_framework_async_macros::async_test]
async fn single_at() { saves_and_opens("single at").await; }

#[semio_framework_async_macros::async_test]
#[should_panic(expected = "original causal seed capacity is exhausted")]
async fn single_above_is_refused_while_editing() { edited("single above").await; }

#[semio_framework_async_macros::async_test]
async fn pairs_below() { saves_and_opens("pairs below").await; }

#[semio_framework_async_macros::async_test]
async fn pairs_at() { saves_and_opens("pairs at").await; }

#[semio_framework_async_macros::async_test]
async fn pairs_above() { saves_and_opens("pairs above").await; }

#[semio_framework_async_macros::async_test]
async fn pairs_full_while_editing() { saves_and_opens("pairs full while editing").await; }
