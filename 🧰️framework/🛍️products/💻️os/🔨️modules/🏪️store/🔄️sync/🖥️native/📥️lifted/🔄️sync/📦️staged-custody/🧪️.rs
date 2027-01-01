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
    let binding = semio_framework_blob_folder::NativeBlobBinding { plugin_id: scope.plugin.clone(), app_id: "app".into(), instance_id: scope.instance, binding_generation: 19, actor_uri: "actor".into(), document_key: "document-key".into() };
    let mut registration = Some(semio_framework_blob_folder::register_owned_blob_source(binding.clone(), atomic_source.clone()).unwrap());
    assert_eq!(law["registration"]["unrootedJoin"], "refuse");
    assert!(!custody.attach_rooted_registration(&scope, &binding, &mut registration));
    assert!(registration.is_some());
    let mut foreign_binding = binding.clone(); foreign_binding.binding_generation += 1;
    assert_eq!(law["registration"]["foreignBinding"], "refuse");
    assert!(!custody.attach_existing_registration(&scope, &foreign_binding, &mut registration));
    for field in 0..4 {
        let mut wrong=binding.clone();
        match field { 0=>wrong.app_id.push('x'), 1=>wrong.actor_uri.push('x'), 2=>wrong.document_key.push('x'), _=>wrong.instance_id+=1 }
        assert!(!custody.attach_existing_registration(&scope, &wrong, &mut registration));
    }
    let foreign_source=OwnedBlobSource::create(&root).unwrap();
    let mut foreign_scope=scope.clone();foreign_scope.pick="foreign-source".into();
    custody.admit(foreign_scope.clone(),foreign_source,vec![reference.into()]).unwrap();
    assert!(!custody.attach_existing_registration(&foreign_scope, &binding, &mut registration));
    assert!(custody.cancel_unbound(&foreign_scope));
    assert!(registration.is_some());
    let mut preexisting_alias = scope.clone(); preexisting_alias.pick = "preexisting-alias".into();
    custody.admit(preexisting_alias.clone(), atomic_source.clone(), vec![reference.into()]).unwrap();
    assert!(!custody.attach_existing_registration(&scope, &binding, &mut registration));
    assert!(registration.is_some());
    assert!(custody.cancel_unbound(&preexisting_alias));
    assert!(custody.attach_existing_registration(&scope, &binding, &mut registration));
    assert!(registration.is_none());
    assert_eq!(law["registration"]["handback"], "sameGuard");
    assert!(!custody.return_existing_registration(&scope, &foreign_binding, &mut registration));
    assert!(registration.is_none());
    assert!(custody.return_existing_registration(&scope, &binding, &mut registration));
    assert!(registration.as_ref().unwrap().matches(&binding, &atomic_source));
    assert_eq!(semio_framework_blob_folder::capture_owned_blob_sources(&binding).source_count(), 1);
    assert!(custody.attach_existing_registration(&scope, &binding, &mut registration));
    assert!(registration.is_none());
    let captured = semio_framework_blob_folder::capture_owned_blob_sources(&binding);
    assert_eq!(captured.source_count(), 1);
    let mut alias = scope.clone(); alias.pick = "another-pick".into();
    assert_eq!(law["registration"]["aliasScope"], "refuse");
    assert!(custody.admit(alias, atomic_source.clone(), vec![reference.into()]).is_err());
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
    assert!(custody.return_existing_registration(&scope, &binding, &mut registration));
    assert_eq!(law["registration"]["rootedJoin"], "sameGuard");
    assert!(custody.attach_rooted_registration(&scope, &binding, &mut registration));
    assert!(registration.is_none());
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
    assert_eq!(law["registration"]["beforePersistence"], "retained");
    assert_eq!(semio_framework_blob_folder::capture_owned_blob_sources(&binding).source_count(), 1);
    assert!(custody.confirm_persisted(&scope, std::slice::from_ref(&envelope)));
    assert_eq!(law["registration"]["afterExactPersistence"], "revoked");
    assert!(semio_framework_blob_folder::capture_owned_blob_sources(&binding).is_empty());
    assert_eq!(law["registration"]["inFlightRead"], "retained");
    assert!(matches!(captured.read(&reference.root).unwrap(), semio_framework_blob_folder::BlobRead::Present(_)));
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
    assert!(!custody.settle(&scope, semio_os_store_sync::CatalogFileOutcome::Uncertain));
    assert!(custody.read(&address).is_some());
    let other = CatalogSourceScope { operation_generation: scope.operation_generation + 1, ..scope.clone() };
    assert!(!custody.settle(&other, semio_os_store_sync::CatalogFileOutcome::Drained));
    assert!(custody.read(&address).is_some());
    assert!(custody.settle(&scope, semio_os_store_sync::CatalogFileOutcome::Drained));
    assert!(custody.read(&address).is_none());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn exact_replay_preserves_secured_roots_and_refuses_another_scope() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️replay-laws.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-custody-replay-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let source = OwnedBlobSource::create(&root).unwrap();
    let bytes_a = law["firstBytes"].as_str().unwrap().as_bytes();
    let bytes_b = law["secondBytes"].as_str().unwrap().as_bytes();
    let a = semio_framework_replication_mutation::ByteReference { root: source.write(bytes_a).unwrap(), byte_size: bytes_a.len() as u64 };
    let b = semio_framework_replication_mutation::ByteReference { root: source.write(bytes_b).unwrap(), byte_size: bytes_b.len() as u64 };
    assert_eq!(a.root, *blake3::hash(bytes_a).as_bytes());
    assert_eq!(b.root, *blake3::hash(bytes_b).as_bytes());
    let scope = CatalogSourceScope { document: law["document"].as_str().unwrap().into(), generation: law["generation"].as_u64().unwrap(), pick: law["scopeA"].as_str().unwrap().into(), plugin: "p".into(), instance: 1, operation: 2, operation_generation: 3 };
    let mut other = scope.clone(); other.pick = law["scopeB"].as_str().unwrap().into();
    let mut custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
    custody.admit(scope.clone(), source.clone(), vec![a.into(), b.into()]).unwrap();
    custody.admit(other.clone(), source, vec![a.into(), b.into()]).unwrap();
    let payload = || semio_framework_value::paged::PagedBytes::try_from_slice(&[7]).unwrap();
    let envelope = semio_os_spr::MutationEnvelope {
        mutation_id: semio_os_spr::MutationId(law["mutation"].as_str().unwrap().into()),
        document_id: semio_os_spr::ArtifactId(scope.document.clone()),
        actor: semio_os_spr::ActorId("local".into()), dependencies: Vec::new(), observed: None, target: Vec::new(),
        diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId("test".into()), payload: payload() },
        inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId("test".into()), payload: payload() },
        timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 1, physical_ms: 1, logical: 0 }, transaction: None, verb: None, line: None,
        references: Some(StoredReference::line(&[a.into()]).unwrap()),
    };
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&envelope)), Some(true));
    let destination = BlobFolder::in_folder(&root.join("destination"));
    assert!(custody.secure(&scope, &destination, &[], &|| false, &mut |_| {}).unwrap());
    assert!(custody.pending_references().is_empty());
    let known = HashSet::from([envelope.mutation_id.0.clone()]);
    assert!(CatalogSourceCustody::has_known_operations(std::slice::from_ref(&envelope), &known));
    let mut unknown = envelope.clone(); unknown.mutation_id.0 = "unknown".into();
    assert!(!CatalogSourceCustody::has_known_operations(std::slice::from_ref(&unknown), &known));
    assert!(custody.pending_references().is_empty());
    assert_eq!(law["sameScope"], "idempotent");
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&envelope)), Some(true));
    assert_eq!(law["unchangedRoots"], "secured");
    assert!(custody.pending_references().is_empty());
    assert_eq!(law["otherScope"], "refuse");
    assert_eq!(custody.bind_envelopes(&other, std::slice::from_ref(&envelope)), None);
    assert!(custody.cancel_unbound(&other));
    let mut same_root = envelope.clone(); same_root.mutation_id.0 = "mutation-b".into();
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&same_root)), Some(true));
    assert!(custody.pending_references().is_empty());
    let mut extra_root = envelope.clone(); extra_root.mutation_id.0 = "mutation-c".into();
    extra_root.references = Some(StoredReference::line(&[b.into()]).unwrap());
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&extra_root)), Some(true));
    assert_eq!(law["addedRoot"], "unsecured");
    assert!(!custody.pending_references().is_empty());
    assert!(custody.secure(&scope, &destination, &[], &|| false, &mut |_| {}).unwrap());
    assert!(custody.accept(&scope));
    assert_eq!(law["acceptedRepeat"], "idempotent");
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&envelope)), Some(true));
    assert!(custody.pending_references().is_empty());
    let mut novel = envelope.clone(); novel.mutation_id.0 = "mutation-d".into();
    assert_eq!(custody.bind_envelopes(&scope, std::slice::from_ref(&novel)), None);
    assert!(custody.confirm_persisted(&scope, &[envelope, same_root, extra_root]));
    drop(custody);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn guarded_orphan_blocks_scope_retirement_but_the_same_guard_can_be_returned() {
    let law:serde_json::Value=serde_json::from_str(include_str!("🧫️laws.json")).unwrap();
    let root=std::env::temp_dir().join(format!("semio-custody-guard-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let source=OwnedBlobSource::create(&root).unwrap();
    let bytes=law["bytes"].as_str().unwrap().as_bytes();
    let file=semio_framework_replication_mutation::ByteReference{root:source.write(bytes).unwrap(),byte_size:bytes.len() as u64};
    let scope=CatalogSourceScope{document:law["scope"]["document"].as_str().unwrap().into(),generation:law["scope"]["generation"].as_u64().unwrap(),pick:law["scope"]["pick"].as_str().unwrap().into(),plugin:"p".into(),instance:1,operation:2,operation_generation:3};
    let binding=semio_framework_blob_folder::NativeBlobBinding{plugin_id:"p".into(),app_id:"app".into(),instance_id:1,binding_generation:19,actor_uri:"actor".into(),document_key:"key".into()};
    let mut registration=Some(semio_framework_blob_folder::register_owned_blob_source(binding.clone(),source.clone()).unwrap());
    let mut custody=CatalogSourceCustody::new(scope.document.clone(),scope.generation);
    custody.admit(scope.clone(),source.clone(),vec![file.into()]).unwrap();
    assert!(custody.attach_existing_registration(&scope,&binding,&mut registration));
    custody.quarantine(scope.clone(), source.clone());
    assert_eq!(law["registration"]["orphan"],"retained");
    assert!(!custody.cancel_unbound(&scope));
    assert_eq!(semio_framework_blob_folder::capture_owned_blob_sources(&binding).source_count(),1);
    assert!(custody.return_existing_registration(&scope,&binding,&mut registration));
    drop(custody);
    assert_eq!(semio_framework_blob_folder::capture_owned_blob_sources(&binding).source_count(),1);
    drop(registration);
    assert!(semio_framework_blob_folder::capture_owned_blob_sources(&binding).is_empty());
    drop(source);let _=std::fs::remove_dir_all(root);
}

#[test]
fn quarantined_owner_handback_requires_exact_scope_and_source_and_no_admitted_alias() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️orphan-handback.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-orphan-handback-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let source = OwnedBlobSource::create(&root).unwrap();
    let other_source = OwnedBlobSource::create(&root).unwrap();
    let bytes = law["bytes"].as_str().unwrap().as_bytes();
    let address = source.write(bytes).unwrap();
    assert_eq!(address, *blake3::hash(bytes).as_bytes());
    let scope = CatalogSourceScope { document: "document".into(), generation: 1, pick: "pick".into(), plugin: "plugin".into(), instance: 2, operation: 3, operation_generation: 4 };
    let mut stale = scope.clone(); stale.operation_generation += 1;
    let mut custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
    custody.quarantine(scope.clone(), source.clone());
    let mut output = None;
    assert!(!custody.return_quarantined(&stale, &source, &mut output));
    assert!(!custody.return_quarantined(&scope, &other_source, &mut output));
    let reference = semio_framework_replication_mutation::ByteReference { root: address, byte_size: bytes.len() as u64 };
    custody.admit(scope.clone(), source.clone(), vec![reference.into()]).unwrap();
    assert!(!custody.return_quarantined(&scope, &source, &mut output));
    assert!(custody.cancel_unbound(&scope));
    output = Some(other_source.clone());
    assert!(!custody.return_quarantined(&scope, &source, &mut output));
    output = None;
    assert!(custody.return_quarantined(&scope, &source, &mut output));
    assert!(output.as_ref().unwrap().same_source(&source));
    assert!(!custody.has_retained_sources());
    assert!(matches!(output.unwrap().read(&address).unwrap(), semio_framework_blob_folder::BlobRead::Present(actual) if actual == bytes));
    drop(source); drop(other_source); let _ = std::fs::remove_dir_all(root);
}
