use semio_os_store_sync::{artifact_mailbox_pair, ArtifactActorMsg, ArtifactMailboxItem, AtomicMailboxFrame, ARTIFACT_MAILBOX_ITEMS};
use semio_os_store_backbone::atomic_transport::{AtomicFrameSendRefusal, AtomicPortScope};
use semio_os_spr::atomic_group::{AtomicBackboneKey, AtomicBackbonePart};

fn frame(port: std::sync::Arc<AtomicPortScope>, ordinal: u16) -> AtomicMailboxFrame {
    let key = AtomicBackboneKey { digest: [3; 32], extent: 65537 };
    let part = AtomicBackbonePart { key, ordinal };
    let length = if ordinal == 0 { 65536 } else { 1 };
    let mut body = part.encode_header().unwrap().to_vec();
    body.resize(body.len() + length, 7);
    let mut message = vec![1, 1, 0, 1, 0, 8];
    let mut n = body.len();
    while n >= 128 { message.push((n as u8 & 127) | 128); n >>= 7; }
    message.push(n as u8);
    message.extend_from_slice(&body);
    AtomicMailboxFrame { port, catalog: None, source: None, allowed: Vec::new(), message }
}

fn port(name: &str) -> std::sync::Arc<AtomicPortScope> {
    std::sync::Arc::new(AtomicPortScope { document: name.into(), actor_generation: 9, plugin: "plugin".into(), app: "app".into(), instance: 1, actor_uri: "actor".into(), document_key: "document".into(), binding_generation: 10 })
}

#[test]
fn unavailable_capacity_scope_and_order_preserve_exact_original() {
    let (mut sender, receiver) = artifact_mailbox_pair();
    sender.bind_catalog_generation(9);
    let original = frame(port("a"), 0);
    let bytes = original.message.clone();
    let error = sender.send_atomic(original).unwrap_err();
    assert_eq!(error.reason, AtomicFrameSendRefusal::Busy);
    assert_eq!(error.frame.message, bytes);
    let mut stale = frame(port("a"), 0);
    std::sync::Arc::make_mut(&mut stale.port).actor_generation = 10;
    assert_eq!(sender.send_atomic(stale).unwrap_err().reason, AtomicFrameSendRefusal::Stale);
    receiver.enable_atomic_test();
    for _ in 0..ARTIFACT_MAILBOX_ITEMS { sender.send(ArtifactActorMsg::Detach).unwrap(); }
    let error = sender.send_atomic(error.frame).unwrap_err();
    assert_eq!(error.reason, AtomicFrameSendRefusal::Full);
    assert_eq!(error.frame.message, bytes);
    for _ in 0..ARTIFACT_MAILBOX_ITEMS { assert!(matches!(receiver.try_recv_item(), Some(ArtifactMailboxItem::Command(_)))); }
    sender.send_atomic(error.frame).unwrap();
    let mut replacement = frame(port("a"), 0);
    std::sync::Arc::make_mut(&mut replacement.port).actor_uri = "new-actor".into();
    assert_eq!(sender.send_atomic(replacement).unwrap_err().reason, AtomicFrameSendRefusal::Busy);
    let error = sender.send_atomic(frame(port("b"), 0)).unwrap_err();
    assert_eq!(error.reason, AtomicFrameSendRefusal::Busy);
    let error = sender.send_atomic(frame(port("a"), 0)).unwrap_err();
    assert_eq!(error.reason, AtomicFrameSendRefusal::Invalid);
    assert!(matches!(receiver.try_recv_item(), Some(ArtifactMailboxItem::Atomic(_))));
    sender.send_atomic(frame(port("a"), 1)).unwrap();
    assert!(matches!(receiver.try_recv_item(), Some(ArtifactMailboxItem::Atomic(_))));
}

#[test]
fn refused_catalog_frame_keeps_private_source_and_allowed_roots() {
    use semio_framework_blob_folder::{BlobRead, OwnedBlobSource};
    use semio_framework_replication_mutation::ByteReference;
    use semio_os_store_sync::CatalogSourceScope;
    let (mut sender, _receiver) = artifact_mailbox_pair(); sender.bind_catalog_generation(9);
    let root = std::env::temp_dir().join(format!("atomic-catalog-mailbox-{}", std::process::id()));
    let source = OwnedBlobSource::create(&root).unwrap(); let address = source.write(b"mesh").unwrap();
    let mut item = frame(port("a"), 0);
    item.catalog = Some(std::sync::Arc::new(CatalogSourceScope { document: "a".into(), generation: 9, plugin: "plugin".into(), instance: 1, pick: "pick".into(), operation: 2, operation_generation: 3 }));
    item.allowed = vec![ByteReference { root: address, byte_size: 4 }]; item.source = Some(source);
    let refused = sender.send_atomic(item).unwrap_err(); assert_eq!(refused.reason, AtomicFrameSendRefusal::Busy);
    assert_eq!(refused.frame.allowed.len(), 1);
    assert!(matches!(refused.frame.source.as_ref().unwrap().read(&address).unwrap(), BlobRead::Present(bytes) if bytes == b"mesh"));
    drop(refused); let _ = std::fs::remove_dir_all(root);
}
