use super::*;

#[test]
fn custody_requires_scoped_admission_secure_and_persistence() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️laws.json")).unwrap();
    let scope = CatalogSourceScope { document: law["scope"]["document"].as_str().unwrap().into(), generation: law["scope"]["generation"].as_u64().unwrap(), pick: law["scope"]["pick"].as_str().unwrap().into(), plugin: "p".into(), instance: 1, operation: 2, operation_generation: 3 };
    let root = std::env::temp_dir().join(format!("semio-custody-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let source = semio_framework_blob_folder::OwnedBlobSource::create(&root).unwrap();
    let mut writer = semio_framework_replication_mutation::ByteTreeWriter::default();
    let mut write = |hash: [u8; 32], bytes: Vec<u8>| { assert_eq!(hash, *blake3::hash(&bytes).as_bytes()); assert_eq!(source.write(&bytes).unwrap(), hash); };
    writer.push(law["bytes"].as_str().unwrap().as_bytes(), &mut write).unwrap();
    let reference = writer.finish(&mut write).unwrap();
    let destination = semio_framework_blob_folder::BlobFolder::in_folder(&root.join("destination"));
    let atomic_source = source.clone();
    let mut custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
    custody.admit(scope.clone(), source, vec![reference.into()]).unwrap();
    let payload = || semio_framework_value::paged::PagedBytes::try_from_slice(&[7]).unwrap();
    let envelope = semio_os_spr::MutationEnvelope {
        mutation_id: semio_os_spr::MutationId(law["operation"].as_str().unwrap().into()),
        document_id: semio_os_spr::ArtifactId(scope.document.clone()),
        actor: semio_os_spr::ActorId("local".into()),
        dependencies: Vec::new(), observed: None, target: Vec::new(),
        diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId("test".into()), payload: payload() },
        inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId("test".into()), payload: payload() },
        timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 1, physical_ms: 1, logical: 0 },
        transaction: None, verb: None, line: None,
        references: Some(StoredReference::line(&[reference.into()]).unwrap()),
    };
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&envelope)), Some(true));
    let mut changed = envelope.clone();
    changed.references = None;
    let mut changed_payload = envelope.clone();
    changed_payload.diff.payload = semio_framework_value::paged::PagedBytes::try_from_slice(&[8]).unwrap();
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&changed_payload)), None);
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&changed)), None);
    assert!(!custody.cancel_unbound(&scope));
    assert!(custody.settle(&scope, semio_os_store_sync::CatalogFileOutcome::Failed));
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&envelope)));
    assert!(custody.secure(&scope, &destination, &[], &|| true, &mut |_| {}).is_err());
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&envelope)));
    custody.secure(&scope, &destination, &[], &|| false, &mut |_| {}).unwrap();
    assert!(!custody.confirm_persisted(&scope, &[]));
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&changed)));
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&changed_payload)));
    let mut changed_transaction = envelope.clone();
    changed_transaction.transaction = Some(semio_os_spr::TransactionRef { id: "another".into(), tool: "app#original-media".into() });
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&changed_transaction)));
    let mut changed_target = envelope.clone();
    changed_target.target.push("different".into());
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&changed_target)));
    let mut changed_observed = envelope.clone();
    changed_observed.observed = Some(semio_os_spr::MutationId("other".into()));
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&changed_observed)));
    let mut changed_inverse = envelope.clone();
    changed_inverse.inverse.payload = semio_framework_value::paged::PagedBytes::try_from_slice(&[9]).unwrap();
    assert!(!custody.confirm_persisted(&scope, std::slice::from_ref(&changed_inverse)));
    assert!(custody.confirm_persisted(&scope, std::slice::from_ref(&envelope)));
    let mut grouped = envelope.clone();
    grouped.transaction = Some(semio_os_spr::TransactionRef { id: "group".into(), tool: "app#original-media".into() });
    let mut grouped_custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
    grouped_custody.admit(scope.clone(), atomic_source, vec![reference.into()]).unwrap();
    assert_eq!(grouped_custody.bind_envelopes(&scope, std::slice::from_ref(&grouped)), Some(true));
    assert!(grouped_custody.settle(&scope, semio_os_store_sync::CatalogFileOutcome::Success));
    grouped_custody.secure(&scope, &destination, &[], &|| false, &mut |_| {}).unwrap();
    assert!(!grouped_custody.confirm_persisted(&scope, std::slice::from_ref(&grouped)));
    let mut reader = semio_framework_replication_mutation::ByteTreeReader::new(&reference).unwrap();
    while let Some(link) = reader.next() { reader.accept(&semio_framework_blob_folder::BlobFolder::read_content(&[&destination], &link.hash).unwrap()).unwrap(); }
    assert_eq!(reader.into_bytes().unwrap(), law["bytes"].as_str().unwrap().as_bytes());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn stale_scope_is_refused_and_unbound_source_can_be_cancelled() {
    let root = std::env::temp_dir().join(format!("semio-custody-scope-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let source = OwnedBlobSource::create(&root).unwrap();
    let address = source.write(b"scope").unwrap();
    let reference = semio_framework_replication_mutation::ByteReference { root: address, byte_size: 5 };
    let mut custody = CatalogSourceCustody::new("document".into(), 2);
    let stale = CatalogSourceScope { document: "document".into(), generation: 1, pick: "pick".into(), plugin: "p".into(), instance: 1, operation: 2, operation_generation: 3 };
    let source = custody.admit(stale, source, vec![reference.into()]).unwrap_err();
    let scope = CatalogSourceScope { document: "document".into(), generation: 2, pick: "pick".into(), plugin: "p".into(), instance: 1, operation: 2, operation_generation: 3 };
    custody.admit(scope.clone(), source, vec![reference.into()]).unwrap();
    assert!(!custody.accept(&scope));
    assert!(custody.cancel_unbound(&scope));
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(root);
}
