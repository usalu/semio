//! ⚖️ The candidate preflight binds metadata but does not issue authority.
use super::*;

#[test]
fn group_preflight_refuses_foreign_source_and_incomplete_bodies() {
    let checkpoint = crate::CheckpointPublicationSnapshot { frontier: db_durability::Frontier { document: db_ids::ArtifactId("parent-1".into()), head_seq: 0, commit_seq: 0, chain_hash: [0; 32], epoch: 0 }, head_edit_id: None };
    let edge = crate::MemberRegistrationEdgeRef { tenant: "tenant-1", space: "space-1", parent: "parent-1", owner: "", slot: "pages", entry_id: "page-1", child_id: "child-1", artifact_id: "drawing-1", artifact_kind: "s.draw.drawing", standard: "1", subset: "*", membership_generation: 1 };
    let registration = crate::MemberRegistrationEventRef { kind: crate::MemberRegistrationKind::Register, edge, catalog_generation: &[0xaa;32], parent_checkpoint: &checkpoint, authority_generation: 5, actor: "actor-1", operation_id: "operation-1" };
    let source = MemberGenesisSourceRef { parent: "parent-1", actor: "actor-1", operation_id: "operation-1", generation: 5, pack_sha256: &[0xdd;32], spr_sha256: &[0xee;32] };
    let mut group = MemberGenesisGroupRef { registration: &registration, source, parent_pack_sha256: &[0xdd;32], parent_spr_sha256: &[0xee;32], parent_outcome: MemberGenesisBodyRef { sha256: &[0xbb;32], length: 100 }, child_genesis: MemberGenesisBodyRef { sha256: &[0xcc;32], length: 100 } };
    assert!(group.is_well_formed());
    group.source.actor = "foreign"; assert!(!group.is_well_formed()); group.source.actor = "actor-1";
    group.source.generation = 6; assert!(!group.is_well_formed()); group.source.generation = 5;
    group.source.spr_sha256 = &[0xff;32]; assert!(!group.is_well_formed()); group.source.spr_sha256 = &[0xee;32];
    group.child_genesis.length = 0; assert!(!group.is_well_formed());
}
