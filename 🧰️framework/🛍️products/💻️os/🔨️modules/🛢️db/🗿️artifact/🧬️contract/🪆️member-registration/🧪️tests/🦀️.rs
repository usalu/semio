//! ⚖️ The shared neutral event is structurally checked, never treated as authority.
use super::*;

#[test]
fn registration_requires_exact_generation_and_complete_bounded_edge() {
    let value: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let text = |key| value[key].as_str().unwrap();
    let checkpoint = CheckpointPublicationSnapshot {
        frontier: db_durability::Frontier { document: db_ids::ArtifactId("parent-1".into()), head_seq: 0, commit_seq: 0, chain_hash: [0; 32], epoch: 0 }, head_edit_id: None,
    };
    let edge = MemberRegistrationEdgeRef { tenant: text("tenant"), space: text("space"), parent: text("parent"), owner: text("owner"), slot: text("slot"), entry_id: text("entryId"), child_id: text("childId"), artifact_id: text("artifactId"), artifact_kind: value["childDialect"]["artifactKind"].as_str().unwrap(), standard: value["childDialect"]["standard"].as_str().unwrap(), subset: value["childDialect"]["subset"].as_str().unwrap(), membership_generation: value["membershipGeneration"].as_u64().unwrap() };
    let mut event = MemberRegistrationEventRef { kind: MemberRegistrationKind::Register, edge, catalog_generation: &[0xaa; 32], parent_checkpoint: &checkpoint, authority_generation: value["parentCheckpoint"]["authorityGeneration"].as_u64().unwrap(), actor: text("actor"), operation_id: text("operationId") };
    assert!(event.is_well_formed());
    let wire: serde_json::Value = serde_json::from_str(include_str!("wire.json")).unwrap();
    let frame = MemberRegistrationFrame::new(&event).unwrap();
    let actual: String = frame.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(actual, wire["hex"].as_str().unwrap());
    let decoded = MemberRegistrationWireRef::read(frame.as_bytes()).unwrap();
    assert_eq!(decoded.edge, edge);
    assert_eq!(decoded.kind, MemberRegistrationKind::Register);
    assert!(decoded.parent.matches(&checkpoint));
    assert_eq!(decoded.authority_generation, 5);
    assert!(MemberRegistrationWireRef::read(&frame.as_bytes()[..frame.as_bytes().len() - 1]).is_err());
    let mut trailing = frame.as_bytes().to_vec(); trailing.push(0);
    assert!(MemberRegistrationWireRef::read(&trailing).is_err());
    event.kind = MemberRegistrationKind::Retire;
    let retirement = MemberRegistrationFrame::new(&event).unwrap();
    assert_eq!(MemberRegistrationWireRef::read(retirement.as_bytes()).unwrap().kind, MemberRegistrationKind::Retire);
    assert!(edge.matches(&edge));
    let mut stale = edge; stale.membership_generation += 1;
    assert!(!edge.matches(&stale));
    let mut foreign = edge; foreign.tenant = "foreign";
    assert!(!edge.matches(&foreign));
    let mut invalid = edge; invalid.child_id = "";
    assert!(!invalid.is_well_formed());
}

#[test]
fn registration_frame_handles_maximum_bounded_fields() {
    let value = "x".repeat(MEMBER_EVENT_IDENTITY_MAX_BYTES);
    let checkpoint = CheckpointPublicationSnapshot { frontier: db_durability::Frontier { document: db_ids::ArtifactId(value.clone()), head_seq: 1, commit_seq: 1, chain_hash: [1; 32], epoch: 1 }, head_edit_id: Some(protocol::MutationId(value.clone())) };
    let edge = MemberRegistrationEdgeRef { tenant: &value, space: &value, parent: &value, owner: &value, slot: &value, entry_id: &value, child_id: &value, artifact_id: &value, artifact_kind: &value, standard: &value, subset: &value, membership_generation: 1 };
    let event = MemberRegistrationEventRef { kind: MemberRegistrationKind::Register, edge, catalog_generation: &[1; 32], parent_checkpoint: &checkpoint, authority_generation: 0, actor: &value, operation_id: &value };
    let frame = MemberRegistrationFrame::new(&event).unwrap();
    assert!(MemberRegistrationWireRef::read(frame.as_bytes()).is_ok());
}
