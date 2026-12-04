//! ⚖️ The neutral corpus names every exact frontier and member-identity distinction.
use super::*;
use serde_json::Value;

fn text<'a>(value: &'a Value, key: &str) -> &'a str { value[key].as_str().unwrap() }
fn snapshot(value: &Value) -> CheckpointPublicationSnapshot {
    let mut hash = [0; 32];
    let encoded = text(value, "chain");
    for (index, byte) in hash.iter_mut().enumerate() { *byte = u8::from_str_radix(&encoded[index * 2..index * 2 + 2], 16).unwrap(); }
    CheckpointPublicationSnapshot {
        frontier: db_durability::Frontier { document: db_ids::ArtifactId(text(value, "document").into()), head_seq: value["head"].as_u64().unwrap(), commit_seq: value["commit"].as_u64().unwrap(), chain_hash: hash, epoch: value["epoch"].as_u64().unwrap() },
        head_edit_id: value["edit"].as_str().map(|value| protocol::MutationId(value.into())),
    }
}
fn identity(value: &Value) -> MemberEventIdentityRef<'_> {
    MemberEventIdentityRef { space: text(value, "space"), parent: text(value, "parent"), owner: text(value, "owner"), slot: text(value, "slot"), child_id: text(value, "child"), artifact_id: text(value, "artifact"), artifact_kind: text(value, "kind"), standard: text(value, "standard"), subset: text(value, "subset"), actor: text(value, "actor"), mutation: text(value, "mutation") }
}
#[test]
fn member_event_admission_matches_complete_neutral_identity_and_frontier() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut expected = fixture["baselines"][text(case, "base")].clone();
        let mut actual = expected.clone();
        let area = text(case, "area"); let field = text(case, "field");
        actual[area][field] = case["value"].clone();
        if case["both"].as_bool().unwrap() { expected[area][field] = case["value"].clone(); }
        let expected_snapshot = snapshot(&expected["frontier"]);
        let actual_snapshot = snapshot(&actual["frontier"]);
        let admission = MemberEventAdmissionRef { parent: &expected_snapshot, identity: identity(&expected["identity"]) };
        assert_eq!(admission.matches(&actual_snapshot, identity(&actual["identity"])), case["accept"].as_bool().unwrap(), "{}", text(case, "id"));
    }
}

#[test]
fn member_event_header_matches_neutral_wire_and_refuses_unadmitted_inputs() {
    let input: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let wire: Value = serde_json::from_str(include_str!("../🗜️codec/🔣️.json")).unwrap();
    for case in wire["cases"].as_array().unwrap() {
        let base = &input["baselines"][text(case, "baseline")];
        let parent = snapshot(&base["frontier"]);
        let id = identity(&base["identity"]);
        let header = MemberEventHeader::new(&parent, id, 3, 3).unwrap();
        let expected = text(case, "header");
        let actual: String = header.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(actual, expected);
        assert!(matches!(MemberEventHeader::new(&parent, id, 3, 2), Err(MemberEventWireError::InvalidPayload)));
        assert!(matches!(MemberEventHeader::new(&parent, id, 0, 3), Err(MemberEventWireError::InvalidPayload)));
        let mut foreign = id; foreign.child_id = "";
        assert!(matches!(MemberEventHeader::new(&parent, foreign, 3, 3), Err(MemberEventWireError::InvalidIdentity)));
        let mut stale = parent.clone(); stale.head_edit_id = None;
        if parent.head_edit_id.is_some() { assert!(matches!(MemberEventHeader::new(&stale, id, 3, 3), Err(MemberEventWireError::InvalidParent))); }
    }
}

#[test]
fn member_event_header_fits_all_maximum_bounded_fields() {
    let input: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let base = &input["baselines"]["edited"];
    let mut parent = snapshot(&base["frontier"]);
    let value = "x".repeat(MEMBER_EVENT_IDENTITY_MAX_BYTES);
    parent.frontier.document.0 = value.clone();
    parent.head_edit_id = Some(protocol::MutationId(value.clone()));
    let id = MemberEventIdentityRef { space: &value, parent: &value, owner: &value, slot: &value, child_id: &value, artifact_id: &value, artifact_kind: &value, standard: &value, subset: &value, actor: &value, mutation: &value };
    let header = MemberEventHeader::new(&parent, id, 1, 1).unwrap();
    assert_eq!(header.as_bytes().len(), 3435);
}

fn wire_hex(value: &str) -> Vec<u8> { value.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect() }

#[test]
fn member_event_reader_lends_only_exact_canonical_neutral_frames() {
    let input: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../🗜️codec/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let base = &input["baselines"][text(case, "baseline")];
        let parent = snapshot(&base["frontier"]);
        let mut frame = wire_hex(text(case, "header"));
        let header_len = frame.len();
        frame.extend(wire_hex(text(case, "payload")));
        let view = MemberEventWireRef::read(&frame, 3).unwrap();
        assert!(view.parent.matches(&parent));
        assert_eq!(view.identity, identity(&base["identity"]));
        assert_eq!(view.payload_offset, header_len);
        assert_eq!(view.payload, &[0, 0xc3, 0xff]);
        assert_eq!(view.payload.as_ptr(), frame[header_len..].as_ptr());
        let mut stale = parent.clone(); stale.frontier.epoch += 1;
        assert!(!view.parent.matches(&stale));
        assert!(MemberEventWireRef::read(&frame, 2).is_err());
        for end in 0..frame.len() { assert!(MemberEventWireRef::read(&frame[..end], 3).is_err(), "truncated at {end}"); }
        let mut altered = frame.clone(); altered.push(0);
        assert!(MemberEventWireRef::read(&altered, 3).is_err());
        altered = frame.clone(); altered[18] ^= 1;
        assert!(MemberEventWireRef::read(&altered, 3).is_err());
        altered = frame.clone(); altered[22] = 0xff;
        assert!(MemberEventWireRef::read(&altered, 3).is_err());
        altered = frame.clone(); altered[20] = 1; altered[21] = 1;
        assert!(MemberEventWireRef::read(&altered, 3).is_err());
        let tag = 20 + 2 + parent.frontier.document.0.len() + 8 + 8 + 32 + 8;
        altered = frame.clone(); altered[tag] = 2;
        assert!(MemberEventWireRef::read(&altered, 3).is_err());
        if parent.head_edit_id.is_none() {
            altered = frame.clone(); altered[tag - 8 - 1] = 1;
            assert!(MemberEventWireRef::read(&altered, 3).is_err());
        }
    }
}

#[test]
fn member_event_paid_ingress_retains_custody_and_roundtrips_neutral_frame() {
    use std::{sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};
    let input: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../🗜️codec/🔣️.json")).unwrap();
    let recovery: Value = serde_json::from_str(include_str!("../🗜️codec/🔐️recovery.json")).unwrap();
    let credit = db_io_core::DbIoCredit { pages: 0, bytes: 0, items: 0, controls: 1 };
    let operation = db_io_core::db_io_operation_reserve(credit).unwrap();
    let cancelled = Arc::new(AtomicBool::new(false));
    let mut control = db_wal_log::WalCursorControl::new(cancelled.clone(), Instant::now() + Duration::from_secs(30), 100).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let base = &input["baselines"][text(case, "baseline")];
        let parent = snapshot(&base["frontier"]);
        let identity = identity(&base["identity"]);
        let payload = wire_hex(text(case, "payload"));
        let header = MemberEventHeader::new(&parent, identity, payload.len(), payload.len()).unwrap();
        assert!(MemberEventWalIngress::new(operation, &header, &payload[..2], 4096, &control).is_err());
        let mut refused = MemberEventWalIngress::new(operation, &header, &payload, 4096, &control).unwrap();
        cancelled.store(true, Ordering::Release);
        assert!(refused.close_step(&mut control).is_err());
        cancelled.store(false, Ordering::Release);
        while refused.close_step(&mut control).unwrap() {}
        let mut ingress = MemberEventWalIngress::new(operation, &header, &payload, 4096, &control).unwrap();
        assert!(ingress.advance(&mut control).unwrap().is_none());
        cancelled.store(true, Ordering::Release);
        assert!(ingress.advance(&mut control).is_err());
        cancelled.store(false, Ordering::Release);
        let mut owner = loop { if let Some(owner) = ingress.advance(&mut control).unwrap() { break owner } };
        {
            let mut fragments = owner.fragments();
            let frame = fragments.next().unwrap();
            let view = MemberEventWireRef::read(frame, payload.len()).unwrap();
            assert!(view.parent.matches(&parent));
            assert_eq!(view.identity, identity);
            assert_eq!(view.payload, payload);
            assert!(fragments.next().is_none());
        }
        assert_eq!(if crate::durable_group_recovery::is_valid_member_wal_event(&owner, &mut control).unwrap() { "member-gated" } else { "fixed-three-validation" }, text(&recovery, "valid"));
        {
            let mut reader = MemberEventWalReader::new(&owner);
            assert!(reader.view(payload.len()).is_err());
            cancelled.store(true, Ordering::Release);
            assert!(reader.advance(&mut control).is_err());
            cancelled.store(false, Ordering::Release);
            while !reader.advance(&mut control).unwrap() {}
            let view = reader.view(payload.len()).unwrap();
            assert!(view.parent.matches(&parent));
            assert_eq!(view.identity, identity);
            assert_eq!(view.payload_offset, header.as_bytes().len());
            assert_eq!(view.payload_len, payload.len());
            assert!(reader.view(payload.len() - 1).is_err());
        }
        while { control.grant().unwrap(); owner.close_step().unwrap().is_some() } {}
        assert!(owner.terminal_is_empty());
        assert!(!ingress.close_step(&mut control).unwrap());
    }
    let base = &input["baselines"]["edited"];
    let parent = snapshot(&base["frontier"]);
    let id = identity(&base["identity"]);
    let payload = vec![0x5a; db_io_core::DB_IO_PAGE_BYTES + 1];
    let header = MemberEventHeader::new(&parent, id, payload.len(), payload.len()).unwrap();
    control.replenish(Instant::now() + Duration::from_secs(30), 1).unwrap();
    let mut ingress = MemberEventWalIngress::new(operation, &header, &payload, header.as_bytes().len() + payload.len(), &control).unwrap();
    assert!(ingress.advance(&mut control).unwrap().is_none());
    assert!(ingress.advance(&mut control).is_err());
    control.replenish(Instant::now() + Duration::from_secs(30), 100).unwrap();
    let mut owner = loop { if let Some(owner) = ingress.advance(&mut control).unwrap() { break owner } };
    let mut offset = 0;
    for fragment in owner.fragments() {
        for byte in fragment {
            let expected = if offset < header.as_bytes().len() { header.as_bytes()[offset] } else { payload[offset - header.as_bytes().len()] };
            assert_eq!(*byte, expected);
            offset += 1;
        }
    }
    assert_eq!(offset, header.as_bytes().len() + payload.len());
    {
        let mut reader = MemberEventWalReader::new(&owner);
        while !reader.advance(&mut control).unwrap() {}
        let view = reader.view(payload.len()).unwrap();
        assert!(view.parent.matches(&parent));
        assert_eq!(view.identity, id);
        assert_eq!(view.payload_offset, header.as_bytes().len());
        assert_eq!(view.payload_len, payload.len());
    }
    while { control.grant().unwrap(); owner.close_step().unwrap().is_some() } {}
    let mut invalid = db_wal_log::WalBytesPairIngress::new(operation, header.as_bytes(), &payload[..payload.len() - 1], header.as_bytes().len() + payload.len(), &control).unwrap();
    let mut bad_owner = loop { if let Some(owner) = invalid.advance(&mut control).unwrap() { break owner } };
    assert_eq!(if crate::durable_group_recovery::is_valid_member_wal_event(&bad_owner, &mut control).is_err() { "refused" } else { "member-gated" }, text(&recovery, "truncated"));
    {
        let mut reader = MemberEventWalReader::new(&bad_owner);
        while !reader.advance(&mut control).unwrap() {}
        assert!(reader.view(payload.len()).is_err());
    }
    while { control.grant().unwrap(); bad_owner.close_step().unwrap().is_some() } {}
    let mut unknown_header = header.as_bytes().to_vec();
    unknown_header[18] ^= 1;
    let mut unknown = db_wal_log::WalBytesPairIngress::new(operation, &unknown_header, &payload, unknown_header.len() + payload.len(), &control).unwrap();
    let mut unknown_owner = loop { if let Some(owner) = unknown.advance(&mut control).unwrap() { break owner } };
    assert_eq!(if crate::durable_group_recovery::is_valid_member_wal_event(&unknown_owner, &mut control).unwrap() { "member-gated" } else { "fixed-three-validation" }, text(&recovery, "unknown"));
    let mut unknown_frame = unknown_header;
    unknown_frame.extend_from_slice(&payload);
    assert!(crate::store::durable_group::DurableOwnedGroupJournalRecordV1::admit_canonical(unknown_frame).is_err());
    while { control.grant().unwrap(); unknown_owner.close_step().unwrap().is_some() } {}
    let padding = vec![0; db_io_core::DB_IO_PAGE_BYTES - 10];
    let mut frame = header.as_bytes().to_vec();
    frame.extend_from_slice(&payload);
    let mut ranged = db_wal_log::WalBytesPairIngress::new(operation, &padding, &frame, padding.len() + frame.len(), &control).unwrap();
    let mut ranged_owner = loop { if let Some(owner) = ranged.advance(&mut control).unwrap() { break owner } };
    ranged_owner.pages.advance(padding.len()).unwrap();
    {
        let mut reader = MemberEventWalReader::new(&ranged_owner);
        assert!(!reader.advance(&mut control).unwrap());
        while !reader.advance(&mut control).unwrap() {}
        let view = reader.view(payload.len()).unwrap();
        assert!(view.parent.matches(&parent));
        assert_eq!(view.identity, id);
        assert_eq!(view.payload_offset, header.as_bytes().len());
        assert_eq!(view.payload_len, payload.len());
    }
    while { control.grant().unwrap(); ranged_owner.close_step().unwrap().is_some() } {}
    db_io_core::db_io_operation_return(operation, credit).unwrap();
}
