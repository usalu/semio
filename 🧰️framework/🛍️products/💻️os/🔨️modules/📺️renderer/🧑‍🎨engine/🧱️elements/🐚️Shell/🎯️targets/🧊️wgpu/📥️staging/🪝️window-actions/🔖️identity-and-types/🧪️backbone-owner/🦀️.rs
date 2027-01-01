use super::document_backbone_matches;

#[test]
fn routed_effect_keeps_the_exact_emitting_instance() {
    type Owner = (String, u32);
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case { owner: Option<Owner>, queued_generation: Option<u64>, allowed: bool }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Fixture { mounted: Owner, binding_generation: u64, cases: Vec<Case> }
    let fixture: Fixture = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (plugin, instance) = fixture.mounted;
    for case in fixture.cases {
        assert_eq!(document_backbone_matches(&plugin, instance, fixture.binding_generation, case.owner.as_ref(), case.queued_generation), case.allowed);
    }
}

#[test]
fn full_mailbox_returns_the_exact_backbone_bytes_for_fifo_retry() {
    use super::try_route_document_backbone;
    use store_sync::os_spr::OpBinary;
    use store_sync::os_store::backbone::BackboneMessage;
    use store_sync::sync::{ArtifactActorMsg, ARTIFACT_MAILBOX_ITEMS, artifact_mailbox_pair};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mailbox = &fixture["mailbox"];
    let (sender, receiver) = artifact_mailbox_pair();
    assert_eq!(ARTIFACT_MAILBOX_ITEMS as u64, mailbox["maximumItems"].as_u64().unwrap());
    for _ in 0..ARTIFACT_MAILBOX_ITEMS {
        sender.send(ArtifactActorMsg::LocalMutations { envelopes: Vec::new() }).unwrap();
    }
    let bytes = BackboneMessage::from_envelopes(&[]).encode_op().unwrap();
    let uri = "actor://current";
    let retry = try_route_document_backbone(uri, &sender, uri, bytes.clone()).unwrap().unwrap();
    assert_eq!(retry, bytes);
    assert!(matches!(receiver.try_recv(), Some(ArtifactActorMsg::LocalMutations { .. })));
    assert!(try_route_document_backbone(uri, &sender, uri, retry).unwrap().is_none());
    let mut delivered = 0;
    while let Some(message) = receiver.try_recv() {
        if let ArtifactActorMsg::DocumentBackbone { message } = message {
            assert_eq!(message, bytes);
            delivered += 1;
        }
    }
    assert_eq!(delivered, mailbox["deliveriesAfterRetry"].as_u64().unwrap());
}

#[test]
fn the_drain_control_reaches_only_its_exact_backbone_without_mutation_bytes() {
    use super::document_backbone_drain;
    use semio_framework::kernel::{BackboneEffectDisposition, BackboneEffectOrigin};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["drains"].as_array().unwrap() {
        let uri = row["uri"].as_str().unwrap();
        let payload = serde_json::from_value::<Vec<u8>>(row["payload"].clone()).unwrap();
        let origin = row["disposition"].as_str().map(|disposition| BackboneEffectOrigin {
            operation: 9, admission_generation: 20,
            disposition: if disposition == "drained" { BackboneEffectDisposition::Drained } else { BackboneEffectDisposition::Message },
        });
        let result = document_backbone_drain("actor://current", uri, &payload, origin.as_ref());
        match row["route"].as_str().unwrap() {
            "consume" => assert_eq!(result, Ok(true)),
            "forward" => assert_eq!(result, Ok(false)),
            "refuse" => assert!(result.is_err()),
            route => panic!("unknown route {route}"),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn catalog_source_follows_only_the_exact_mutation_and_survives_mailbox_backpressure() {
    use super::try_route_native_catalog_backbone;
    use semio_renderer_wgpu_shell_doc_open::NativeCatalogTransfer;
    use semio_renderer_wgpu_shell_surfaces::{NativeCatalogDocument, NativePickedCatalog};
    use store_sync::os_spr::OpBinary;
    use store_sync::os_store::backbone::BackboneMessage;
    use store_sync::sync::{ArtifactActorMsg, ArtifactMailboxItem, CatalogMailboxMessage, CatalogSourceScope, OwnedBlobSource, ByteReference, ARTIFACT_MAILBOX_ITEMS, artifact_mailbox_pair};
    let law: serde_json::Value = serde_json::from_str(include_str!("catalog-wire.json")).unwrap();
    let document = law["document"].as_str().unwrap();
    let binding = law["binding"].as_u64().unwrap();
    let actor = law["actor"].as_u64().unwrap();
    let operation = law["operation"].as_u64().unwrap();
    let generation = law["generation"].as_u64().unwrap();
    let destination = NativeCatalogDocument { document: document.into(), binding_generation: binding, actor_generation: actor };
    let scope = CatalogSourceScope {
        document: document.into(), generation: actor, plugin: "puzzle".into(), instance: 1,
        pick: "native-file".into(), operation, operation_generation: generation,
    };
    let parent = std::env::temp_dir().join(format!("semio-catalog-wire-{}", std::process::id()));
    let source = OwnedBlobSource::create(&parent).unwrap();
    let content = law["bytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let hash = source.write(&content).unwrap();
    let file = ByteReference { root: hash, byte_size: content.len() as u64 };
    let attachments = semio_renderer_wgpu_shell_surfaces::NativeCatalogAttachments { source, roots: vec![file] };
    let mut catalog = NativeCatalogTransfer::new(NativePickedCatalog { destination: destination.clone(), attachments });
    assert!(catalog.owns_document(&destination));
    assert!(!catalog.owns_document(&NativeCatalogDocument { binding_generation: binding + 1, ..destination }));
    let pick_law = &law["supersededPick"];
    let mut picks = semio_renderer_wgpu_shell_doc_open::PickSchedule::default();
    let owner = (scope.plugin.clone(), scope.instance);
    let older = picks.allocate(&owner, true).unwrap();
    assert_eq!(older, pick_law["older"].as_str().unwrap());
    assert!(picks.admit(&owner, &older));
    assert!(!catalog.requires_settlement());
    assert!(catalog.bind_operation(operation, generation));
    assert!(picks.track(&owner, operation, generation, &older, semio_renderer_wgpu_shell_doc_open::PickOperationStage::File));
    let newer = picks.allocate(&owner, true).unwrap();
    assert_eq!(newer, pick_law["newer"].as_str().unwrap());
    assert!(!picks.current(&owner, &older));
    assert_eq!(catalog.requires_settlement(), pick_law["boundWaitsForDrain"].as_bool().unwrap());
    let receipt = picks.complete(&owner, operation, generation, true).unwrap();
    assert!(!receipt.active);
    assert_eq!(receipt.sequence, older);
    let next = operation + 1;
    assert!(picks.admit(&owner, &newer));
    assert!(picks.track(&owner, next, generation, &newer, semio_renderer_wgpu_shell_doc_open::PickOperationStage::File));
    assert!(picks.pending(&owner, &older).is_none());
    assert_eq!(picks.pending(&owner, &newer), Some((next, generation, semio_renderer_wgpu_shell_doc_open::PickOperationStage::File)));
    assert!(!catalog.bind_operation(operation, generation + 1));
    let payload = BackboneMessage::from_envelopes(&[]).encode_op().unwrap();
    let (mut sender, receiver) = artifact_mailbox_pair();
    sender.bind_catalog_generation(actor);
    use store_sync::os_spr::atomic_group::AtomicBackbonePart;
    let encoded = law["atomicWireHex"].as_str().unwrap().as_bytes();
    let atomic = encoded.chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect::<Vec<_>>();
    let (part, section) = AtomicBackbonePart::parse(&atomic[7..]).unwrap();
    assert_eq!(part.key.extent as usize, content.len());
    assert_eq!(part.ordinal, 0);
    assert_eq!(section, content.as_slice());
    assert!(store_sync::os_store::backbone::atomic_transport::AtomicBackboneInbox::recognizes_hot(&atomic));
    assert!(try_route_native_catalog_backbone(&sender, None, scope.clone(), &mut catalog, atomic).is_err());
    assert!(!catalog.forwarded);
    let stale = CatalogSourceScope { operation_generation: generation + 1, ..scope.clone() };
    assert!(try_route_native_catalog_backbone(&sender, None, stale, &mut catalog, payload.clone()).is_err());
    assert!(receiver.try_recv_item().is_none());
    for _ in 0..ARTIFACT_MAILBOX_ITEMS {
        sender.send(ArtifactActorMsg::LocalMutations { envelopes: Vec::new() }).unwrap();
    }
    let retry = try_route_native_catalog_backbone(&sender, None, scope.clone(), &mut catalog, payload.clone()).unwrap().unwrap();
    assert_eq!(retry, payload);
    assert!(!catalog.forwarded);
    while receiver.try_recv_item().is_some() {}
    assert!(try_route_native_catalog_backbone(&sender, None, scope.clone(), &mut catalog, retry).unwrap().is_none());
    let Some(ArtifactMailboxItem::Catalog(CatalogMailboxMessage::Backbone { source: Some(source), allowed, message, scope: admitted })) = receiver.try_recv_item() else {
        panic!("one private copy must arrive with its canonical message");
    };
    assert_eq!(admitted, scope);
    assert_eq!(allowed, vec![file]);
    assert!(source.contains(&hash).unwrap());
    assert_eq!(message, payload);
    assert!(catalog.forwarded);
    assert!(try_route_native_catalog_backbone(&sender, None, scope.clone(), &mut catalog, payload.clone()).unwrap().is_none());
    let Some(ArtifactMailboxItem::Catalog(CatalogMailboxMessage::Backbone { source: None, allowed, .. })) = receiver.try_recv_item() else {
        panic!("subsequent mutations must not resend the private source");
    };
    assert!(allowed.is_empty());
    catalog.note_terminal(true);
    assert!(catalog.ready_outcome().is_none());
    catalog.drain();
    assert_eq!(catalog.ready_outcome(), Some((operation, generation, true)));
    assert!(try_route_native_catalog_backbone(&sender, None, scope, &mut catalog, payload).is_err());
    let destination = catalog.picked.destination.clone();
    let attachments = semio_renderer_wgpu_shell_surfaces::NativeCatalogAttachments { source, roots: vec![file] };
    let mut second = NativeCatalogTransfer::new(NativePickedCatalog { destination, attachments });
    assert!(second.bind_operation(operation + 1, generation));
    second.drain();
    assert!(second.ready_outcome().is_none());
    second.note_terminal(false);
    second.note_terminal(true);
    assert_eq!(second.ready_outcome(), Some((operation + 1, generation, false)));
    drop(second);
    drop(catalog);
    std::fs::remove_dir(&parent).unwrap();
}
