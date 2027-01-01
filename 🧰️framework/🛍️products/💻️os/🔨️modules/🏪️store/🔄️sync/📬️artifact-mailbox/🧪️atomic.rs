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

#[test]
fn command_only_receive_keeps_the_atomic_frame_and_private_source() {
    use semio_framework_blob_folder::{BlobRead, OwnedBlobSource};
    use semio_framework_replication_mutation::ByteReference;
    use semio_os_store_sync::CatalogSourceScope;
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🍩️bin-3/catalog-fifo.json")).unwrap();
    let expected:Vec<u8>=law["sourceBytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
    let root=std::env::temp_dir().join(format!("atomic-fifo-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let source=OwnedBlobSource::create(&root).unwrap();let address=source.write(&expected).unwrap();assert_eq!(address,*blake3::hash(&expected).as_bytes());
    let (mut sender,receiver)=artifact_mailbox_pair();sender.bind_catalog_generation(9);receiver.enable_atomic_test();
    let mut item=frame(port("a"),0);
    item.catalog=Some(std::sync::Arc::new(CatalogSourceScope{document:"a".into(),generation:9,plugin:"plugin".into(),instance:1,pick:"pick".into(),operation:2,operation_generation:3}));
    item.allowed=vec![ByteReference{root:address,byte_size:expected.len() as u64}];item.source=Some(source);
    let pointer=item.message.as_ptr();sender.send_atomic(item).unwrap();
    assert!(receiver.try_recv().is_none());
    let Some(ArtifactMailboxItem::Atomic(item))=receiver.try_recv_item() else{panic!("exact atomic FIFO owner")};
    assert_eq!(item.message.as_ptr(),pointer);
    assert_eq!(item.allowed.len(),1);
    assert!(matches!(item.source.as_ref().unwrap().read(&address).unwrap(),BlobRead::Present(bytes) if bytes==expected));
    drop(item);let _=std::fs::remove_dir_all(root);
}

#[test]
fn managed_atomic_mailbox_requires_the_exact_live_mounted_port() {
    use semio_os_store_sync::{native_artifact_mailbox_pair, ArtifactDocumentKey};

    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️mount-authority.json")).unwrap();
    let document = law["document"].as_str().unwrap();
    let actor_generation = law["actorGeneration"].as_u64().unwrap();
    let (sender, receiver, mount) = native_artifact_mailbox_pair(ArtifactDocumentKey::local(document), actor_generation);
    let mut claimed = port(document);
    let claimed_fields = std::sync::Arc::make_mut(&mut claimed);
    claimed_fields.actor_uri = format!("actor://{document}");
    claimed_fields.document_key = ArtifactDocumentKey::local(document).binding_key();
    assert!(!sender.atomic_available());
    receiver.enable_atomic_test();
    assert!(!sender.atomic_available());
    assert_eq!(sender.send_atomic(frame(claimed.clone(), 0)).unwrap_err().reason, AtomicFrameSendRefusal::Stale);

    let exact = mount.seal((*claimed).clone()).unwrap();
    assert!(sender.atomic_available());
    assert_eq!(sender.send_atomic(frame(claimed, 0)).unwrap_err().reason, AtomicFrameSendRefusal::Stale);
    let (other, other_receiver, other_mount) = native_artifact_mailbox_pair(ArtifactDocumentKey::local(document), actor_generation);
    other_receiver.enable_atomic_test();
    let other_port = other_mount.seal((*exact).clone()).unwrap();
    assert_eq!(sender.send_atomic(frame(other_port, 0)).unwrap_err().reason, AtomicFrameSendRefusal::Stale);
    assert_eq!(other.send_atomic(frame(exact.clone(), 0)).unwrap_err().reason, AtomicFrameSendRefusal::Stale);
    sender.send_atomic(frame(exact.clone(), 0)).unwrap();
    assert!(matches!(receiver.try_recv_item(), Some(ArtifactMailboxItem::Atomic(frame)) if std::sync::Arc::ptr_eq(&frame.port, &exact)));
    let outcome = || {
        use semio_os_store_sync::{CatalogFileOutcome, CatalogMailboxMessage, CatalogSourceScope};
        let scope = CatalogSourceScope { document: document.into(), generation: actor_generation,
            plugin: exact.plugin.clone(), instance: exact.instance, pick: "pick".into(), operation: 2, operation_generation: 3 };
        CatalogMailboxMessage::Outcome { scope, outcome: CatalogFileOutcome::Drained }
    };
    assert!(!sender.send_catalog(None, outcome()).unwrap_err().retryable);
    let copied = std::sync::Arc::new((*exact).clone());
    assert!(!sender.send_catalog(Some(&copied), outcome()).unwrap_err().retryable);
    sender.send_catalog(Some(&exact), outcome()).unwrap();
    assert!(matches!(receiver.try_recv_item(), Some(ArtifactMailboxItem::Catalog(_))));
    assert!(!receiver.close_handle().matches_closed_mount(&exact));
    receiver.close();
    assert!(receiver.close_handle().matches_closed_mount(&exact));
    assert!(!receiver.close_handle().matches_closed_mount(&copied));
    assert!(!sender.atomic_available());

    let (_, receiver, mount) = native_artifact_mailbox_pair(ArtifactDocumentKey::local(document), actor_generation);
    receiver.close();
    assert!(mount.seal((*exact).clone()).is_none());

    let (_sender, _receiver, mount) = native_artifact_mailbox_pair(ArtifactDocumentKey::local(document), actor_generation);
    let wrong = (*port(law["otherDocument"].as_str().unwrap())).clone();
    assert!(mount.seal(wrong).is_none());
}

#[test]
fn closing_mailbox_hands_back_atomic_frame_with_the_same_private_owner() {
    use semio_framework_blob_folder::{BlobRead,OwnedBlobSource};
    use semio_framework_replication_mutation::ByteReference;
    use semio_os_store_sync::CatalogSourceScope;
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🍩️bin-3/catalog-fifo.json")).unwrap();
    let expected:Vec<u8>=law["sourceBytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
    let root=std::env::temp_dir().join(format!("atomic-close-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let source=OwnedBlobSource::create(&root).unwrap();let address=source.write(&expected).unwrap();assert_eq!(address,*blake3::hash(&expected).as_bytes());
    let (mut sender,receiver)=artifact_mailbox_pair();sender.bind_catalog_generation(9);receiver.enable_atomic_test();
    let mut item=frame(port("a"),0);
    item.catalog=Some(std::sync::Arc::new(CatalogSourceScope{document:"a".into(),generation:9,plugin:"plugin".into(),instance:1,pick:"pick".into(),operation:2,operation_generation:3}));
    item.allowed=vec![ByteReference{root:address,byte_size:expected.len() as u64}];item.source=Some(source);
    let pointer=item.message.as_ptr();sender.send_atomic(item).unwrap();
    let close=receiver.close_handle();close.close();assert!(!close.close_one());
    let mut returned=None;assert!(close.take_retained_item(&mut returned));
    let Some(ArtifactMailboxItem::Atomic(item))=returned else{panic!("exact atomic handback")};
    assert_eq!(item.message.as_ptr(),pointer);assert_eq!(item.allowed.len(),1);
    assert!(matches!(item.source.as_ref().unwrap().read(&address).unwrap(),BlobRead::Present(bytes) if bytes==expected));
    assert!(!close.close_one());drop(item);let _=std::fs::remove_dir_all(root);
}
