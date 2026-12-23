//! 🏠️ LAW: an operation too large to be shared stays with its author and the port still takes it, while everything others can
//! receive still reaches them. TS twin: `👷️worker/📮️hub-outbox/🧪️tests/🏠️local-only/🟦️.test.ts`, same fixture.

use super::*;
use semio_os_spr::{decode_document_backbone_envelopes_exact, decode_envelopes, encode_envelopes, ActorId, ArtifactDiff, ArtifactId, HybridLogicalTimestamp, InverseMutation, MutationEnvelope, MutationId, SchemaId};

fn envelope(row: &serde_json::Value) -> MutationEnvelope {
    let payload = |bytes: usize| semio_framework_value::paged::PagedBytes::try_from_slice(&vec![7; bytes]).expect("payload pages");
    MutationEnvelope {
        mutation_id: MutationId(row["id"].as_str().expect("an id").into()),
        document_id: ArtifactId("document".into()),
        actor: ActorId("author".into()),
        dependencies: row["dependencies"].as_array().expect("dependencies").iter().map(|id| MutationId(id.as_str().expect("an id").into())).collect(),
        observed: None,
        target: Vec::new(),
        diff: ArtifactDiff { schema: SchemaId("fixture.schema".into()), payload: payload(row["payloadBytes"].as_u64().expect("a byte count") as usize) },
        inverse: InverseMutation { schema: SchemaId("fixture.schema".into()), payload: payload(0) },
        timestamp: HybridLogicalTimestamp { actor: 1, physical_ms: 1, logical: 0 },
        transaction: None,
        verb: None,
        line: None,
        references: None,
    }
}

#[test]
fn others_receive_every_edit_but_the_oversized_one() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️local-only-operation/🔣️.json")).expect("the fixture parses");
    assert_eq!(fixture["operationMaximumPayloadBytes"].as_u64(), Some(semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES as u64));
    let edits = fixture["edits"].as_array().expect("edits");
    let mut local_only = Vec::new();
    let mut received = Vec::new();
    for row in edits {
        let authored = envelope(row);
        let message = BackboneMessage::from_envelopes(std::slice::from_ref(&authored)).encode_op().expect("a backbone message");
        let admitted = decode_document_backbone_message_exact(&message).expect("the author's own port takes every edit");
        for shared in withhold_unshareable(&mut local_only, &admitted).iter() {
            let others = decode_document_backbone_envelopes_exact(&encode_envelopes(std::slice::from_ref(shared))).expect("what is sent passes the hub's limit");
            received.extend(others.into_iter().map(|envelope| envelope.mutation_id.0));
        }
        assert_eq!(decode_envelopes(&encode_envelopes(std::slice::from_ref(&authored))).expect("local codec"), vec![authored]);
    }
    let ids = |shared: bool| edits.iter().filter(|row| row["shared"].as_bool() == Some(shared)).map(|row| row["id"].as_str().expect("an id").to_string()).collect::<Vec<_>>();
    assert_eq!(received, ids(true));
    assert_eq!(local_only.iter().map(|envelope| envelope.mutation_id.0.clone()).collect::<Vec<_>>(), ids(false));
}

#[test]
fn a_batch_with_one_oversized_operation_is_kept_whole() {
    let batch = [envelope(&serde_json::json!({ "id": "batch-small", "dependencies": [], "payloadBytes": 1 })), envelope(&serde_json::json!({ "id": "batch-large", "dependencies": [], "payloadBytes": semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES + 1 }))];
    let mut local_only = Vec::new();
    assert!(withhold_unshareable_edit(&mut local_only, &batch).is_empty());
    assert_eq!(local_only, batch.to_vec());
}
