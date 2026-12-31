use super::*;

#[test]
fn catalog_send_preserves_fifo_and_returns_refused_ownership() {
    let (mut sender, receiver) = artifact_mailbox_pair();
    sender.bind_catalog_generation(9);
    let root = std::env::temp_dir().join(format!("catalog-mailbox-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let source = semio_framework_blob_folder::OwnedBlobSource::create(&root).unwrap();
    let scope = CatalogSourceScope { document: "d".into(), generation: 9, plugin: "p".into(), instance: 1, pick: "s".into(), operation: 2, operation_generation: 3 };
    sender.send_catalog(CatalogMailboxMessage::Outcome { scope: scope.clone(), outcome: CatalogFileOutcome::Uncertain }).unwrap();
    assert!(matches!(receiver.try_recv_item(), Some(ArtifactMailboxItem::Catalog(CatalogMailboxMessage::Outcome { .. }))));
    receiver.close();
    let item = CatalogMailboxMessage::Backbone { scope, source: Some(source), allowed: Vec::new(), message: Vec::new() };
    let error = sender.send_catalog(item).unwrap_err();
    assert!(matches!(error.message, CatalogMailboxMessage::Backbone { source: Some(_), .. }));
    drop(error);
    let _ = std::fs::remove_dir_all(root);
}
