//! 📮️ Original Store delivery through an attached actor Port.
use backbone::atomic_transport::AtomicBackboneDelivery;
use backbone::original_outbox::{OriginalBackboneMessageBytes, OriginalBackboneOrigin};
use semio_framework_value::{AuthoringWallet, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress};
use semio_os_spr::atomic_group::{ATOMIC_BACKBONE_PART_BYTES, AtomicBackbonePart, PREPARED_ATOMIC_EDIT_TAG};
use semio_os_store_testing_doubles::{DemoMemberStoreProducer, store::{ArtifactStore, close_demo_artifact_store}};
use semio_os_store_testing_fixtures::{DemoSnapshot, demo::DemoMutation};
use semio_os_store_testing_prelude::{BackboneMessage, Backbones, backbone, create_document_envelope};

fn funded<R>(grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> (R, u128) {
    let work = 1 << 20;
    AuthoringWallet::new(grant, u128::from(work)).run_invoked(grant, work, |outer| {
        let mut effect = outer.reborrow(grant, work).unwrap();
        let output = run(&mut effect);
        (output, effect.performed_work())
    }).unwrap().unwrap().output
}

#[semio_framework_async_macros::async_test]
async fn original_bound_document_uses_actor_order_and_retires_between_messages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let field = |name: &str| fixture[name].as_u64().unwrap() as usize;
    let bytes = |name: &str| fixture[name].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let ordinary = bytes("ordinary");
    let trailing = bytes("trailing");
    let mut atomic = PREPARED_ATOMIC_EDIT_TAG.to_vec();
    atomic.resize(field("atomicPayloadBytes"), field("atomicPayloadByte") as u8);
    assert!(atomic.len() > ATOMIC_BACKBONE_PART_BYTES);
    let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "bound-outbound", DemoSnapshot { n: Some(1) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = ArtifactStore::new(envelope, &DemoMemberStoreProducer::<_>::new()).await;
    let uri = "actor://bound-outbound";
    let (channel, host) = backbone::ActorBackboneChannelOwner::pair_bound(uri, [1; 32]);
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(channel) }));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 32 };
    let origins: Vec<_> = fixture["origins"].as_array().unwrap().iter().map(|record| {
        if record.is_null() { OriginalBackboneOrigin::Unscoped } else {
            OriginalBackboneOrigin::Operation {
                operation: record["operation"].as_u64().unwrap(),
                admission_generation: record["admissionGeneration"].as_u64().unwrap(),
                binding: Some([1; 32]),
            }
        }
    }).collect();
    for (index, (payload, origin)) in [&ordinary, &atomic, &trailing].into_iter().zip(origins.iter().copied()).enumerate() {
        let outbox = &mut store.wire.original_outbox;
        for _ in 0..field("maximumTurns") {
            if outbox.can_append(grant).unwrap() { break; }
            funded(grant, |effect| outbox.reserve_step(effect).unwrap());
        }
        let mut owner = Some(OriginalBackboneMessageBytes::try_from_slice(payload).unwrap());
        assert!(outbox.append_reserved(&mut owner, origin, grant).unwrap().is_some());
        if index == 1 {
            let OriginalBackboneOrigin::Operation { operation, admission_generation, .. } = origin else { panic!("atomic source must be scoped") };
            let mut admitted = false;
            for _ in 0..field("maximumTurns") {
                let (step, _) = funded(grant, |effect| store.admit_original_backbone_drained(operation, admission_generation, [1; 32], effect).unwrap());
                if step.0 { admitted = true; break; }
            }
            assert!(admitted);
        }
    }
    let binding = [1; 32];
    let mut delivery: Option<AtomicBackboneDelivery> = None;
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    funded(denied, |effect| {
        assert_eq!(store.advance_bound_document_outbound(binding, &mut delivery, effect).unwrap(), Some(Default::default()));
    });
    assert!(delivery.is_none());
    for _ in 0..2 {
        funded(grant, |effect| store.advance_bound_document_outbound(binding, &mut delivery, effect).unwrap());
    }
    let (result, work) = funded(grant, |effect| store.advance_bound_document_outbound([2; 32], &mut delivery, effect));
    assert!(result.is_err());
    assert_eq!(work, 0);
    let cursor = delivery.as_mut().expect("actor wire is being built");
    assert!(!cursor.terminal_is_empty());
    assert!(host.take_outbound().unwrap().is_none());
    funded(grant, |effect| cursor.close(effect).unwrap());
    assert!(cursor.terminal_is_empty());
    delivery = None;
    assert!(host.take_outbound().unwrap().is_none());
    let mut messages = Vec::new();
    let mut wire_origins = Vec::new();
    for _ in 0..field("maximumTurns") {
        if !store.original_document_outbound_pending() { break; }
        let (receipt, work) = funded(grant, |effect| store.advance_bound_document_outbound(binding, &mut delivery, effect).unwrap());
        if let Some(receipt) = receipt {
            assert!(receipt.fits(grant));
            assert!(receipt == RetainedCloneProgress::default() || work != 0);
        }
        while let Some(wire) = host.take_outbound().unwrap() {
            wire_origins.push(wire.origin);
            if matches!(wire.origin, OriginalBackboneOrigin::Drained { .. }) { assert!(wire.bytes.is_empty()); continue; }
            let BackboneMessage::Mutations { envelopes } = backbone::decode_hot_backbone_message_exact(&wire.bytes).unwrap() else { panic!("the Port sends mutation bodies") };
            messages.push(envelopes.to_vec_owner());
        }
    }
    assert!(delivery.is_none());
    assert!(!store.original_document_outbound_pending());
    assert!(store.wire.original_outbox.terminal_is_empty());
    let [first, part_a, part_b, last] = messages.as_slice() else { panic!("expected four FIFO frames, got {}", messages.len()) };
    let OriginalBackboneOrigin::Operation { operation, admission_generation, .. } = origins[1] else { panic!("atomic source must be scoped") };
    assert_eq!(wire_origins, [origins[0], origins[1], origins[1], OriginalBackboneOrigin::Drained { operation, admission_generation, binding: [1; 32] }, origins[2]]);
    assert_eq!(first, &ordinary);
    assert_eq!(last, &trailing);
    let (part_a, payload_a) = AtomicBackbonePart::parse(part_a).unwrap();
    let (part_b, payload_b) = AtomicBackbonePart::parse(part_b).unwrap();
    assert_eq!(part_a.key, part_b.key);
    let digest = part_a.key.digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(Some(digest.as_str()), fixture["atomicSha256"].as_str());
    assert_eq!([part_a.ordinal, part_b.ordinal], [0, 1]);
    assert_eq!([payload_a, payload_b].concat(), atomic);
    host.begin_retire().unwrap();
    close_demo_artifact_store(&mut store);
    assert!(store.close_owned_terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn picker_fences_follow_all_authored_frames_and_cover_no_op() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔗️backbone/📤️original-outbox/🧬️drain-fence.json")).unwrap();
    let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "fence", DemoSnapshot { n: Some(1) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = ArtifactStore::new(envelope, &DemoMemberStoreProducer::<_>::new()).await;
    let uri = "actor://fence";
    let (channel, host) = backbone::ActorBackboneChannelOwner::pair_bound(uri, [1; 32]);
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(channel) }));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 32 };
    for case in fixture["cases"].as_array().unwrap() {
        let events = case["events"].as_array().unwrap();
        for row in events {
            let operation = row["operation"].as_u64().unwrap();
            let generation = row["generation"].as_u64().unwrap();
            if row["kind"] == "drained" {
                let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
                assert!(!funded(denied, |effect| store.admit_original_backbone_drained(operation, generation, [1; 32], effect).unwrap()).0.0);
                let mut admitted = false;
                for _ in 0..128 {
                    let (step, _) = funded(grant, |effect| store.admit_original_backbone_drained(operation, generation, [1; 32], effect).unwrap());
                    if step.0 { admitted = true; break; }
                }
                assert!(admitted);
            } else {
                let bytes: Vec<u8> = row["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
                let outbox = &mut store.wire.original_outbox;
                while !outbox.can_append(grant).unwrap() { funded(grant, |effect| outbox.reserve_step(effect).unwrap()); }
                let mut bytes = Some(OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap());
                assert!(outbox.append_reserved_operation(&mut bytes, operation, generation, Some([1; 32]), grant).unwrap().is_some());
            }
        }
        let mut delivery = None;
        let mut observed = Vec::new();
        for _ in 0..4096 {
            if !store.original_document_outbound_pending() { break; }
            funded(grant, |effect| store.advance_bound_document_outbound([1; 32], &mut delivery, effect).unwrap());
            while let Some(wire) = host.take_outbound().unwrap() { observed.push(wire); }
        }
        assert_eq!(observed.len(), events.len());
        for (wire, row) in observed.iter().zip(events) {
            let operation = row["operation"].as_u64().unwrap();
            let admission_generation = row["generation"].as_u64().unwrap();
            if row["kind"] == "drained" {
                assert_eq!(wire.origin, OriginalBackboneOrigin::Drained { operation, admission_generation, binding: [1; 32] });
                assert!(wire.bytes.is_empty());
            } else {
                assert_eq!(wire.origin, OriginalBackboneOrigin::Operation { operation, admission_generation, binding: Some([1; 32]) });
                let BackboneMessage::Mutations { envelopes } = backbone::decode_hot_backbone_message_exact(&wire.bytes).unwrap() else { panic!("expected authored body") };
                let bytes: Vec<u8> = row["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
                assert_eq!(envelopes.to_vec_owner(), bytes);
            }
        }
        assert!(delivery.is_none());
    }
    host.begin_retire().unwrap();
    close_demo_artifact_store(&mut store);
}

#[semio_framework_async_macros::async_test]
async fn authored_record_and_fence_never_cross_a_replaced_actor_binding() {
    let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "rotation", DemoSnapshot { n: Some(1) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = ArtifactStore::new(envelope, &DemoMemberStoreProducer::<_>::new()).await;
    let uri = "actor://same-uri";
    let old = [1; 32]; let replacement = [2; 32];
    let (old_channel, old_host) = backbone::ActorBackboneChannelOwner::pair_bound(uri, old);
    let (new_channel, new_host) = backbone::ActorBackboneChannelOwner::pair_bound(uri, replacement);
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(old_channel.clone()) }));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 32 };
    while !store.wire.original_outbox.can_append(grant).unwrap() { funded(grant, |effect| store.wire.original_outbox.reserve_step(effect).unwrap()); }
    let mut bytes = Some(OriginalBackboneMessageBytes::try_from_slice(&[7]).unwrap());
    store.wire.original_outbox.append_reserved_operation(&mut bytes, 5, 6, Some(old), grant).unwrap().unwrap();
    let mut fence = false;
    for _ in 0..128 { if funded(grant, |effect| store.admit_original_backbone_drained(5, 6, old, effect).unwrap()).0.0 { fence = true; break; } }
    assert!(fence);
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(new_channel) }));
    let mut delivery = None;
    let (step, work) = funded(grant, |effect| store.advance_bound_document_outbound(replacement, &mut delivery, effect));
    assert!(step.is_err()); assert_eq!(work, 0); assert!(new_host.take_outbound().unwrap().is_none());
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(old_channel.clone()) }));
    let mut observed = Vec::new();
    for _ in 0..4096 {
        if delivery.is_none() && store.wire.original_outbox.front_record().is_some_and(|record| matches!(record.origin(), OriginalBackboneOrigin::Drained { .. })) { break; }
        funded(grant, |effect| store.advance_bound_document_outbound(old, &mut delivery, effect).unwrap());
        while let Some(wire) = old_host.take_outbound().unwrap() { observed.push(wire); }
    }
    assert_eq!(observed.len(), 1);
    let (other_channel, other_host) = backbone::ActorBackboneChannelOwner::pair_bound(uri, replacement);
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(other_channel) }));
    let (step, work) = funded(grant, |effect| store.advance_bound_document_outbound(replacement, &mut delivery, effect));
    assert!(step.is_err()); assert_eq!(work, 0); assert!(other_host.take_outbound().unwrap().is_none());
    *store.wire.backbone = Some(Backbones::Port(backbone::PortBackbone { uri: uri.into(), channel: Some(old_channel) }));
    for _ in 0..4096 {
        if !store.original_document_outbound_pending() { break; }
        funded(grant, |effect| store.advance_bound_document_outbound(old, &mut delivery, effect).unwrap());
        while let Some(wire) = old_host.take_outbound().unwrap() { observed.push(wire); }
    }
    other_host.begin_retire().unwrap();
    assert_eq!(observed.len(), 2);
    assert_eq!(observed[0].origin, OriginalBackboneOrigin::Operation { operation: 5, admission_generation: 6, binding: Some(old) });
    assert_eq!(observed[1].origin, OriginalBackboneOrigin::Drained { operation: 5, admission_generation: 6, binding: old });
    assert!(observed[1].bytes.is_empty());
    old_host.begin_retire().unwrap(); new_host.begin_retire().unwrap();
    close_demo_artifact_store(&mut store);
}
