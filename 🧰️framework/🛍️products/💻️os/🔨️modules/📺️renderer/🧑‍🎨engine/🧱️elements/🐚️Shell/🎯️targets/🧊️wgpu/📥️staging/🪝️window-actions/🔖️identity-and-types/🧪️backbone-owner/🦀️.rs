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
