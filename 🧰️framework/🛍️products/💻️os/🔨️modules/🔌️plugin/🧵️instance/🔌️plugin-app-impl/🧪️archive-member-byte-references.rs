use super::*;

#[test]
fn v2_empty_roster_keeps_parent_and_refuses_bad_roots() {
    let byte = protocol::ByteReference { root: [1; 32], byte_size: 3 };
    let output = archive_member_reference_receipt(&[byte], &mut []).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["version"], 2);
    assert_eq!(value["references"].as_array().unwrap().len(), 1);
    assert_eq!(value["members"], serde_json::json!([]));
    let invalid = protocol::ByteReference { byte_size: 0, ..byte };
    assert!(archive_member_reference_receipt(&[invalid], &mut []).is_none());
}

#[test]
fn v2_sorts_owned_members_and_refuses_conflicting_roots() {
    let first = protocol::ByteReference { root: [1; 32], byte_size: 3 };
    let second = protocol::ByteReference { root: [2; 32], byte_size: 4 };
    let mut members = [
        ArchiveMemberReferences { reference: ["kit-2", "stdio.semio", "v1", "kit"], owner_parent: ["block", "block.3d", "1", "any"], slot: "catalog", child_id: "kit-2", references: vec![second] },
        ArchiveMemberReferences { reference: ["kit-1", "stdio.semio", "v1", "kit"], owner_parent: ["block", "block.3d", "1", "any"], slot: "catalog", child_id: "kit-1", references: vec![first] },
    ];
    let output = archive_member_reference_receipt(&[first], &mut members).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["members"][0]["ordinal"], 0);
    assert_eq!(value["members"][0]["reference"]["artifact_id"], "kit-1");
    assert_eq!(value["members"][1]["owner"]["child_id"], "kit-2");
    members[1].references[0].byte_size = 99;
    assert!(archive_member_reference_receipt(&[second], &mut members).is_none());
}


#[test]
fn canonical_undo_transition_fixture_refuses_other_content() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️archive-transition.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let hex = row["bytes"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
        assert_eq!(archive_safe_transition_payload(&bytes), row["valid"].as_bool().unwrap(), "{}", row["name"]);
    }
    assert!(!archive_safe_transition_payload(&vec![0u8; 4097]));
}

#[test]
fn undo_transition_accepts_fragmented_byte_sources() {
    struct Fragments(Vec<u8>);
    impl semio_framework_value::ByteReadSource for Fragments {
        fn byte_len(&self) -> usize { self.0.len() }
        fn byte_at(&self, index: usize) -> Option<u8> { self.0.get(index).copied() }
        fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize {
            match (self.0.get(offset), output.first_mut()) { (Some(byte), Some(out)) => { *out = *byte; 1 }, _ => 0 }
        }
    }
    assert!(archive_safe_transition_payload(&Fragments(vec![0, 1, 3, 0x61, 0x62, 0x63])));
}

#[test]
fn current_receipt_uses_only_admitted_snapshot_rows() {
    let path = "🧪️current-byte-references.json";
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️current-byte-references.json")).unwrap();
    let query: DslValue = semio_framework_pack_json::from_json_str(&fixture["query"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(current_byte_reference_query(&query));
    for query in fixture["invalidQueries"].as_array().unwrap() {
        let query: DslValue = semio_framework_pack_json::from_json_str(&query.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert!(!current_byte_reference_query(&query));
    }
    let answer = current_byte_reference_receipt([15; 32], u64::MAX, 17, |rows, admit| {
        assert!(admit(3));
        rows[..3].copy_from_slice(&[
            protocol::ByteReference { root: [2; 32], byte_size: 65537 },
            protocol::ByteReference { root: [1; 32], byte_size: 3 },
            protocol::ByteReference { root: [2; 32], byte_size: 65537 },
        ]);
        Some(3)
    }).unwrap();
    let actual: serde_json::Value = serde_json::from_slice(&answer).unwrap();
    assert_eq!(actual, fixture["receipt"], "{path}");
    assert!(current_byte_reference_receipt([15; 32], 0, 0, |_, _| None).is_none());
    assert!(current_byte_reference_receipt([15; 32], 0, 0, |_, admit| { assert!(!admit(10_000_001)); Some(0) }).is_none());
    assert!(current_byte_reference_receipt([15; 32], 0, 0, |rows, _| Some(rows.len() + 1)).is_none());
    assert!(current_byte_reference_receipt([15; 32], 0, 0, |rows, _| {
        rows[0] = protocol::ByteReference { root: [1; 32], byte_size: 3 };
        rows[1] = protocol::ByteReference { root: [1; 32], byte_size: 4 };
        Some(2)
    }).is_none());
}

#[test]
fn signed_query_proves_only_the_requested_extent_within_reply_budget() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️current-byte-references.json")).unwrap();
    assert_eq!(CURRENT_BYTE_REFERENCE_CAPABILITY, fixture["actorCapability"].as_str().unwrap());
    let classify = |payload: &[u8]| current_byte_reference_query_receipt([15; 32], u64::MAX, 17, payload, |rows, admit| {
        assert!(admit(3));
        rows[0] = protocol::ByteReference { root: [1; 32], byte_size: 3 };
        rows[1] = protocol::ByteReference { root: [2; 32], byte_size: 65537 };
        Some(2)
    });
    let receipt = classify(fixture["rootRequest"].as_str().unwrap().as_bytes()).unwrap();
    assert!(receipt.len() < 2048);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&receipt).unwrap(), fixture["rootReceipt"]);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&classify(fixture["identityRequest"].as_str().unwrap().as_bytes()).unwrap()).unwrap(), fixture["identityReceipt"]);
    let wrong_extent = format!("semio-blob:{}:65538b", "02".repeat(32));
    let wrong_root = format!("semio-blob:{}:65537b", "03".repeat(32));
    assert!(classify(wrong_extent.as_bytes()).is_none());
    assert!(classify(wrong_root.as_bytes()).is_none());
    assert!(classify(b"semio-blob:invalid").is_none());
    assert!(classify(b"").is_none());
}

#[test]
fn every_kind_of_history_transition_can_be_listed() {
    let id = protocol::ArtifactId("document".into());
    let actor = protocol::ActorId("actor".into());
    let at = protocol::HybridLogicalTimestamp::new(1, 1);
    let transitions = [
        protocol::HistoryTransition::Branch { alternative_id: "alternative".into(), name: "other".into(), checkpoint_id: "checkpoint".into() },
        protocol::HistoryTransition::Checkout { checkpoint_id: "checkpoint".into(), alternative_id: None },
        protocol::HistoryTransition::Supersede(protocol::TransitionSupersede { scope: None, inputs: Vec::new() }),
        protocol::HistoryTransition::Members { members: Vec::new() },
    ];
    let envelopes: Vec<_> = transitions.iter().map(|transition| protocol::history_transition_envelope(transition, &id, &actor, Vec::new(), at)).collect();
    assert!(archive_safe_transitions(envelopes.iter()), "a checkpoint line, a branch, a supersession or member events never make a document unlistable");
}

#[test]
fn a_stored_reference_line_contributes_its_byte_files() {
    let reference = protocol::ByteReference { root: [7; 32], byte_size: 12 };
    let line = protocol::StoredReference::line(&[reference.into()]).unwrap();
    let mut roots = std::collections::BTreeMap::new();
    archive_collect_line(&mut roots, &line).unwrap();
    assert_eq!(roots.get(&[7; 32]), Some(&12));
    assert!(archive_collect_line(&mut roots, "not a reference line").is_none());
}
