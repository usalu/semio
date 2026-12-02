//! 🌱️ A private genesis read retains its untouched Store, exact member identity and original return authority.
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_os_store_testing_doubles::{batch_turn_grant, close_demo_artifact_store, demo_closable_store_owners, store::ArtifactStore};
use semio_os_store_testing_fixtures::{DemoSnapshot, demo::DemoMutation};
use semio_os_store_testing_prelude::{ArtifactEnvelope, OwnerRef, SpaceMember, create_document_envelope};
use semio_os_vcs::{ArtifactGroupVisibilityOwner, io::binary::genesis::ArtifactPackGenesisProducer};

#[semio_framework_async_macros::async_test]
async fn private_genesis_read_returns_only_to_its_original_untouched_store() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let text = |key| law[key].as_str().unwrap();
    let number = |key| law[key].as_u64().unwrap() as usize;
    let dialect = ArtifactDialect {
        artifact_kind: law["dialect"]["artifactKind"].as_str().unwrap().into(),
        standard: law["dialect"]["standard"].as_str().unwrap().into(),
        subset: law["dialect"]["subset"].as_str().unwrap().into(),
    };
    let expected = ArtifactRef { artifact_id: text("child").into(), dialect: dialect.clone() };
    let owner = OwnerRef {
        parent: ArtifactRef { artifact_id: text("parent").into(), dialect },
        slot: text("slot").into(), child_id: text("child").into(),
    };
    let key = (text("parent"), text("slot"), text("child"));
    let value = number("value") as i32;
    let make = || {
        let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", &expected.artifact_id, DemoSnapshot { n: Some(value) }, None, &ArtifactPackGenesisProducer);
        let mut original = envelope.into_owners();
        original.owner = Some(owner.clone());
        original.dialect = Some(expected.dialect.clone());
        ArtifactEnvelope::from_owners(original)
    };
    let mut store = ArtifactStore::bare(make()).await;
    let mut foreign = ArtifactStore::bare(make()).await;
    for member in [&mut store, &mut foreign] {
        member.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error, _)| panic!("original owner catalog: {error}"));
        member.closes_on_drop();
    }

    let mut visibility_owner = ArtifactGroupVisibilityOwner::new();
    let visibility = visibility_owner.view();
    let grant = batch_turn_grant();
    let unfunded = semio_os_store_testing_prelude::ArtifactStoreOneItemGrant { maximum_depth: 1, ..grant };
    assert!(matches!(store.snapshot_read_erased_for_genesis(&expected, (key.0, key.1, text("foreignChild")), &visibility, grant), Err(_)));
    assert!(store.snapshot_read_erased_for_genesis(&expected, key, &visibility, unfunded).unwrap().is_none());
    let (issued, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(||
        store.snapshot_read_erased_for_genesis(&expected, key, &visibility, grant).unwrap().expect("funded genesis read"));
    let (generation, revision, read, receipt) = issued;
    assert_eq!((generation as usize, revision), (number("generation"), store.content_revision_now()));
    assert_eq!(receipt.copied_items, number("issuedItems"));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (number("allocationBytes"), number("releaseBytes")));
    assert!(std::ptr::eq(read.get::<DemoSnapshot>().unwrap(), store.snapshot_ref()));
    assert_eq!(read.get::<DemoSnapshot>().unwrap().n, Some(value));
    let lease = read.lease_identity();

    assert!(visibility_owner.abort());
    assert!(matches!(store.snapshot_read_erased_for_genesis(&expected, key, &visibility, grant), Err(_)));
    let (_, read) = foreign.return_genesis_snapshot_read_erased(read, grant).err().expect("foreign Store must refuse");
    let (_, read) = store.return_genesis_snapshot_read_erased(read, unfunded).err().expect("unfunded return must refuse");
    assert_eq!(read.lease_identity(), lease);
    let (returned, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(||
        store.return_genesis_snapshot_read_erased(read, grant).unwrap_or_else(|(error, _)| panic!("funded original return: {error}")));
    assert_eq!(returned.progress().copied_items, number("issuedItems"));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (number("allocationBytes"), number("releaseBytes")));
    close_demo_artifact_store(&mut store);
    close_demo_artifact_store(&mut foreign);
}
