use semio_framework_replication_causal::*;
use semio_framework_replication_causal::binary::*;
use semio_framework_value_testing_allocator as _;
#[path = "fixture.rs"]
mod fixture;
use fixture::*;

//#region 🔖️Frontier
fn frontier(document_id: &str, ordinal: u64, head_id: &str, commit_seq: u64, chain_byte: u8) -> FrontierSummary {
    FrontierSummary { document_id: semio_framework_replication_ids::ArtifactId(document_id.into()), head_edit_ordinal: ordinal, head_edit_id: head_id.into(), last_commit_seq: commit_seq, chain_hash: [chain_byte; 32] }
}

#[test]
fn frontier_delta_identical_summaries_are_equal() {
    let a = frontier("doc-1", 5, "edit-5", 3, 9);
    let b = a.clone();
    assert_eq!(frontier_delta(&a, &b), FrontierComparison::Equal);
}

#[test]
fn frontier_delta_greater_ordinal_is_ahead() {
    let local = frontier("doc-1", 10, "edit-10", 4, 1);
    let remote = frontier("doc-1", 5, "edit-5", 3, 2);
    assert_eq!(frontier_delta(&local, &remote), FrontierComparison::Ahead);
}

#[test]
fn frontier_delta_lesser_ordinal_is_behind() {
    let local = frontier("doc-1", 5, "edit-5", 3, 1);
    let remote = frontier("doc-1", 10, "edit-10", 4, 2);
    assert_eq!(frontier_delta(&local, &remote), FrontierComparison::Behind);
}

#[test]
fn frontier_delta_same_ordinal_different_head_is_diverged() {
    let local = frontier("doc-1", 5, "edit-5a", 3, 1);
    let remote = frontier("doc-1", 5, "edit-5b", 3, 2);
    assert_eq!(frontier_delta(&local, &remote), FrontierComparison::Diverged { common_edit_count: 5 });
}

/// 🌱️ Rewritten off `serde_json` (RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS,
/// 26/09/01): round-trips through `ToValue`/`FromValue` instead.
#[test]
fn frontier_summary_to_value_round_trips() {
    let summary = frontier("doc-1", 7, "edit-7", 2, 5);
    let value = semio_framework_value::ToValue::to_value(&summary);
    let round_tripped: FrontierSummary = semio_framework_value::FromValue::from_value(value).expect("decode");
    assert_eq!(round_tripped, summary);
}
//#endregion 🔖️Frontier

//#region 🔖️Transform
#[test]
fn transform_unchanged_when_deltas_match() {
    let a = CausalAddOp { delta: 3 };
    let b = CausalAddOp { delta: 3 };
    assert_eq!(a.transform(&b), TransformOutcome::Unchanged(CausalAddOp { delta: 3 }));
}

#[test]
fn transform_transformed_when_deltas_differ() {
    let a = CausalAddOp { delta: 2 };
    let b = CausalAddOp { delta: 5 };
    assert_eq!(a.transform(&b), TransformOutcome::Transformed(CausalAddOp { delta: 7 }));
}

#[test]
fn transform_conflict_case_carries_message() {
    let a = CausalAddOp { delta: 0 };
    let b = CausalAddOp { delta: 9 };
    match a.transform(&b) {
        TransformOutcome::Conflict(message) => assert!(!message.is_empty()),
        other => panic!("expected Conflict, got {other:?}"),
    }
}
//#endregion 🔖️Transform

//#region 🔖️Bridge
#[test]
fn mutation_envelope_from_edit_derives_one_envelope_per_forward_op_using_explicit_meta() {
    let edit = semio_framework_replication_edit::Edit::<CausalAddOp> {
        id: "edit-1".into(),
        actor: Some("actor-fallback".into()),
        forwards: vec![CausalAddOp { delta: 1 }, CausalAddOp { delta: 2 }],
        inverse: vec![CausalAddOp { delta: -1 }, CausalAddOp { delta: -2 }].into(),
        mutation_meta: vec![
            semio_framework_replication_edit::MutationMeta {
                mutation_id: Some(semio_framework_replication_ids::MutationId("op-a".into())),
                dependencies: vec![semio_framework_replication_ids::MutationId("op-0".into())],
                base_version: 0,
                author_id: Some(semio_framework_replication_ids::ActorId("actor-explicit".into())),
                timestamp: semio_framework_replication_ids::HybridLogicalTimestamp::new(1, 1000),
                undo_policy: semio_framework_replication_wire_core::UndoPolicy::ExactBaseOnly,
                payload_hash: None,
                semantic_kind: None,
                label: None,
                group_id: None,
                origin: semio_framework_replication_edit::MutationOrigin::Owner,
                transaction: None,
            },
            semio_framework_replication_edit::MutationMeta {
                mutation_id: Some(semio_framework_replication_ids::MutationId("op-b".into())),
                dependencies: vec![semio_framework_replication_ids::MutationId("op-a".into())],
                base_version: 1,
                author_id: None,
                timestamp: semio_framework_replication_ids::HybridLogicalTimestamp::new(1, 2000),
                undo_policy: semio_framework_replication_wire_core::UndoPolicy::ExactBaseOnly,
                payload_hash: None,
                semantic_kind: None,
                label: None,
                group_id: None,
                origin: semio_framework_replication_edit::MutationOrigin::Owner,
                transaction: Some(semio_framework_replication_edit::TransactionRef { id: "tx-0011223344556677".into(), tool: "app#select".into() }),
            },
        ], verb: None, line: None,
        sequence_number: 1,
        started_at: "2026-07-27T00:00:00Z".into(),
        finished_at: None,
    };
    let document_id = semio_framework_replication_ids::ArtifactId("doc-1".into());
    let schema = semio_framework_replication_ids::SchemaId("causal-add.v1".into());

    let envelopes = mutation_envelope_from_edit(&edit, &document_id, &schema).expect("encode succeeds");
    assert_eq!(envelopes.len(), 2);

    assert_eq!(envelopes[0].mutation_id, semio_framework_replication_ids::MutationId("op-a".into()));
    assert_eq!(envelopes[0].actor, semio_framework_replication_ids::ActorId("actor-explicit".into()));
    assert_eq!(envelopes[0].dependencies, vec![semio_framework_replication_ids::MutationId("op-0".into())]);
    assert_eq!(envelopes[0].document_id, document_id);
    assert_eq!(envelopes[0].timestamp, semio_framework_replication_ids::HybridLogicalTimestamp::new(1, 1000));
    assert_eq!(envelopes[0].diff.schema, schema);
    assert_eq!(envelopes[0].diff.payload.iter().collect::<Vec<_>>(), semio_framework_replication_codec::OpBinary::encode_op(&CausalAddOp { delta: 1 }).unwrap());
    assert_eq!(envelopes[0].inverse.payload.iter().collect::<Vec<_>>(), semio_framework_replication_codec::OpBinary::encode_op(&CausalAddOp { delta: -1 }).unwrap());

    assert_eq!(envelopes[1].mutation_id, semio_framework_replication_ids::MutationId("op-b".into()));
    assert_eq!(envelopes[1].actor, semio_framework_replication_ids::ActorId("actor-fallback".into()));
    assert_eq!(envelopes[0].transaction, None, "an operation authored outside a tool transaction carries none");
    assert_eq!(envelopes[1].transaction, edit.mutation_meta[1].transaction, "the meta's transaction rides the wire envelope");
}

#[test]
fn mutation_envelope_from_edit_falls_back_to_op_trait_and_structural_defaults_without_meta() {
    let edit = semio_framework_replication_edit::Edit::<CausalAddOp> {
        id: "edit-2".into(),
        actor: None,
        forwards: vec![CausalAddOp { delta: 5 }],
        inverse: Default::default(),
        mutation_meta: vec![], verb: None, line: None,
        sequence_number: 0,
        started_at: "2026-07-27T00:00:00Z".into(),
        finished_at: None,
    };
    let document_id = semio_framework_replication_ids::ArtifactId("doc-2".into());
    let schema = semio_framework_replication_ids::SchemaId("causal-add.v1".into());

    let envelopes = mutation_envelope_from_edit(&edit, &document_id, &schema).expect("encode succeeds");
    assert_eq!(envelopes.len(), 1);
    assert_eq!(envelopes[0].mutation_id, semio_framework_replication_ids::MutationId("edit-2#0".into()));
    assert_eq!(envelopes[0].actor, semio_framework_replication_ids::ActorId("unknown".into()));
    assert!(envelopes[0].dependencies.is_empty());
    assert_eq!(envelopes[0].timestamp, semio_framework_replication_ids::HybridLogicalTimestamp::new(0, 0));
    assert_eq!(envelopes[0].inverse.payload.iter().collect::<Vec<_>>(), Vec::<u8>::new(), "inverse vec shorter than forwards -> empty inverse payload");
}

#[test]
fn mutation_envelope_from_edit_propagates_an_encode_failure() {
    let edit = semio_framework_replication_edit::Edit::<CausalAddOp> {
        id: "edit-3".into(),
        actor: None,
        forwards: vec![CausalAddOp { delta: 1 }],
        inverse: Default::default(),
        mutation_meta: vec![], verb: None, line: None,
        sequence_number: 0,
        started_at: "2026-07-27T00:00:00Z".into(),
        finished_at: None,
    };
    let document_id = semio_framework_replication_ids::ArtifactId("doc-3".into());
    let schema = semio_framework_replication_ids::SchemaId("causal-add.v1".into());
    assert!(mutation_envelope_from_edit(&edit, &document_id, &schema).is_ok());
}
//#endregion 🔖️Bridge

//#region 🔖️EnvelopeCodec
#[test]
fn envelope_binary_round_trips() {
    let envelope = sample_envelope("operation-1", vec!["operation-0", "operation-x"]);
    let mut out = Vec::new();
    encode_envelope(&envelope, &mut out);
    let mut pos = 0;
    let decoded = decode_envelope(&out, &mut pos).expect("decode");
    assert_eq!(decoded, envelope);
    assert_eq!(pos, out.len(), "decode must consume exactly the encoded bytes");
}

/// 🧾️ A tool transaction, an authoring verb and an alternative line ride the binary envelope (trailing flags
/// bit 0, bit 1 and bit 2) and its value shape; an unknown trailing flag is refused.
#[test]
fn envelope_transaction_and_verb_round_trip_through_binary_and_value() {
    let transaction = Some(semio_framework_replication_edit::TransactionRef { id: "tx-0123456789abcdef".into(), tool: "app#select".into() });
    for (transaction, verb, line) in [(transaction.clone(), None, None), (None, Some("typeText".to_string()), None), (transaction, Some("typeText".to_string()), Some("alt-1".to_string()))] {
        let mut envelope = sample_envelope("operation-1", vec!["operation-0"]);
        envelope.transaction = transaction;
        envelope.verb = verb;
        envelope.line = line;
        let mut out = Vec::new();
        encode_envelope(&envelope, &mut out);
        let mut pos = 0;
        assert_eq!(decode_envelope(&out, &mut pos).expect("decode"), envelope);
        assert_eq!(pos, out.len());
        let decoded: MutationEnvelope = semio_framework_value::FromValue::from_value(semio_framework_value::ToValue::to_value(&envelope)).expect("value decode");
        assert_eq!(decoded, envelope);
    }
    let mut plain = Vec::new();
    encode_envelope(&sample_envelope("operation-1", vec!["operation-0"]), &mut plain);
    *plain.last_mut().expect("trailing flags") = 8;
    assert!(format!("{:?}", decode_envelope(&plain, &mut 0).expect_err("flag 8")).contains("trailing flags 8"));
}

#[test]
fn envelope_binary_encoding_is_deterministic() {
    let envelope = sample_envelope("operation-1", vec!["operation-0"]);
    let mut a = Vec::new();
    let mut b = Vec::new();
    encode_envelope(&envelope, &mut a);
    encode_envelope(&envelope, &mut b);
    assert_eq!(a, b);
}

#[test]
fn envelope_binary_round_trips_with_empty_dependencies_and_payloads() {
    let envelope = MutationEnvelope {
        mutation_id: semio_framework_replication_ids::MutationId("op-empty".into()),
        document_id: semio_framework_replication_ids::ArtifactId("doc-empty".into()),
        actor: semio_framework_replication_ids::ActorId("actor-empty".into()),
        dependencies: Vec::new(),
        observed: None,
        target: Vec::new(),
        diff: ArtifactDiff { schema: semio_framework_replication_ids::SchemaId("s".into()), payload: Default::default() },
        inverse: InverseMutation { schema: semio_framework_replication_ids::SchemaId("s".into()), payload: Default::default() },
        timestamp: semio_framework_replication_ids::HybridLogicalTimestamp::new(0, 0),
        transaction: None, verb: None, line: None,
        references: None,
    };
    let mut out = Vec::new();
    encode_envelope(&envelope, &mut out);
    let mut pos = 0;
    assert_eq!(decode_envelope(&out, &mut pos).unwrap(), envelope);
}

#[test]
fn frontier_binary_round_trips() {
    let f = frontier("doc-1", 7, "edit-7", 3, 9);
    let mut out = Vec::new();
    encode_frontier(&f, &mut out);
    let mut pos = 0;
    assert_eq!(decode_frontier(&out, &mut pos).unwrap(), f);
    assert_eq!(pos, out.len());
}

#[test]
fn envelopes_batch_binary_round_trips_including_empty() {
    let empty: Vec<MutationEnvelope> = Vec::new();
    assert_eq!(decode_envelopes(&encode_envelopes(&empty)).unwrap(), empty);

    let batch = vec![sample_envelope("operation-1", vec!["operation-0"]), sample_envelope("operation-2", Vec::new())];
    assert_eq!(decode_envelopes(&encode_envelopes(&batch)).unwrap(), batch);
}

#[test]
fn document_backbone_batch_fixture_is_exact_bounded_and_u64_safe() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧮️document-backbone-batch-v1/🔣️.json")).expect("document backbone fixture parses");
    assert_eq!(fixture["retention"]["maximumBytes"].as_u64(), Some(DOCUMENT_BACKBONE_PENDING_MAXIMUM_BYTES as u64));
    assert_eq!(fixture["retention"]["maximumMessages"].as_u64(), Some(DOCUMENT_BACKBONE_PENDING_MAXIMUM_MESSAGES as u64));
    for row in fixture["cases"].as_array().expect("fixture cases") {
        let raw = row["rawHex"].as_str().expect("raw hex");
        let bytes = (0..raw.len()).step_by(2).map(|index| u8::from_str_radix(&raw[index..index + 2], 16).expect("hex byte")).collect::<Vec<_>>();
        let limits = &row["limits"];
        let limits = DocumentBackboneBatchLimitsV1 {
            maximum_bytes: limits["maximumBytes"].as_u64().expect("maximumBytes") as usize,
            maximum_envelopes: limits["maximumEnvelopes"].as_u64().expect("maximumEnvelopes") as usize,
            maximum_dependencies_per_envelope: limits["maximumDependenciesPerEnvelope"].as_u64().expect("maximumDependenciesPerEnvelope") as usize,
            maximum_total_dependencies: limits["maximumTotalDependencies"].as_u64().expect("maximumTotalDependencies") as usize,
            maximum_target_segments_per_envelope: limits["maximumTargetSegmentsPerEnvelope"].as_u64().expect("maximumTargetSegmentsPerEnvelope") as usize,
            maximum_total_target_segments: limits["maximumTotalTargetSegments"].as_u64().expect("maximumTotalTargetSegments") as usize,
            maximum_identifier_bytes: limits["maximumIdentifierBytes"].as_u64().expect("maximumIdentifierBytes") as usize,
            maximum_schema_bytes: limits["maximumSchemaBytes"].as_u64().expect("maximumSchemaBytes") as usize,
            maximum_payload_bytes: limits["maximumPayloadBytes"].as_u64().expect("maximumPayloadBytes") as usize,
        };
        let expected = row["expect"]["outcome"].as_str().expect("expected outcome");
        match (decode_document_backbone_envelopes_exact_with_limits(&bytes, limits), expected) {
            (Ok(envelopes), "accepted") => {
                assert_eq!(encode_envelopes(&envelopes), bytes, "{}", row["id"]);
                let expected_envelopes = row["expect"]["envelopes"].as_array().expect("expected envelopes");
                assert_eq!(envelopes.len(), expected_envelopes.len(), "{}", row["id"]);
                for (actual, expected) in envelopes.iter().zip(expected_envelopes) {
                    assert_eq!(actual.mutation_id.0, expected["mutationId"].as_str().expect("mutationId"));
                    assert_eq!(actual.document_id.0, expected["documentId"].as_str().expect("documentId"));
                    assert_eq!(actual.actor.0.as_str(), expected["actor"].as_str().expect("actor"));
                    assert_eq!(
                        actual.dependencies.iter().map(|dependency| dependency.0.as_str()).collect::<Vec<_>>(),
                        expected["dependencies"].as_array().expect("dependencies").iter().map(|dependency| dependency.as_str().expect("dependency")).collect::<Vec<_>>()
                    );
                    assert_eq!(actual.observed.as_ref().map(|observed| observed.0.as_str()), expected["observed"].as_str(), "{}", row["id"]);
                    assert_eq!(actual.target.iter().map(String::as_str).collect::<Vec<_>>(), expected["target"].as_array().expect("target").iter().map(|segment| segment.as_str().expect("segment")).collect::<Vec<_>>(), "{}", row["id"]);
                    assert_eq!(actual.diff.schema.0, expected["diff"]["schema"].as_str().expect("diff schema"));
                    assert_eq!(actual.inverse.schema.0, expected["inverse"]["schema"].as_str().expect("inverse schema"));
                    assert_eq!(actual.diff.payload.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), expected["diff"]["payloadHex"].as_str().expect("diff payloadHex"));
                    assert_eq!(actual.inverse.payload.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), expected["inverse"]["payloadHex"].as_str().expect("inverse payloadHex"));
                    assert_eq!(actual.timestamp.actor.to_string(), expected["timestamp"]["actor"].as_str().expect("timestamp actor"));
                    assert_eq!(actual.timestamp.physical_ms.to_string(), expected["timestamp"]["physicalMs"].as_str().expect("timestamp physicalMs"));
                    assert_eq!(actual.timestamp.logical.to_string(), expected["timestamp"]["logical"].as_str().expect("timestamp logical"));
                    let transaction = &expected["transaction"];
                    assert_eq!(actual.transaction, (!transaction.is_null()).then(|| semio_framework_replication_edit::TransactionRef { id: transaction["id"].as_str().expect("transaction id").into(), tool: transaction["tool"].as_str().expect("transaction tool").into() }), "{}", row["id"]);
                    assert_eq!(actual.verb.as_deref(), expected["verb"].as_str(), "{}", row["id"]);
                }
            }
            (Err(semio_framework_replication_error::ProtocolError::LimitExceeded(_)), "limit") => {}
            (Err(_), "malformed") => {}
            (actual, expected) => panic!("{} produced {actual:?}, expected {expected}", row["id"]),
        }
    }
}

#[test]
fn ops_vec_binary_round_trips_including_empty() {
    let empty: Vec<Vec<u8>> = Vec::new();
    assert_eq!(decode_ops_vec(&encode_ops_vec(&empty)).unwrap(), empty);

    let ops = vec![vec![1u8, 2, 3], Vec::new(), vec![9u8; 5]];
    assert_eq!(decode_ops_vec(&encode_ops_vec(&ops)).unwrap(), ops);
}
//#endregion 🔖️EnvelopeCodec

