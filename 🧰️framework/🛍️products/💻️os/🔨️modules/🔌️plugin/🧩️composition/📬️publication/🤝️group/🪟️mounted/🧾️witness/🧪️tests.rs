use semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
#[path = "../🧪️tests/⏱️effect/🦀️.rs"]
mod effect_harness;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }
}
fn close(owner: &mut ProvisionalCommitWitness) {
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        let step = effect_harness::driven(grant(), |effect| owner.close_step(effect)).unwrap();
        assert!(step.progress().fits(grant()));
    }
    panic!("provisional witness did not retire");
}
#[test]
fn exact_record_is_hidden_until_commit_and_paid_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row = &fixture["row"];
    let mut owner = ProvisionalCommitWitness::new();
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant() };
    assert_eq!(owner.capture_step(row["document"].as_str().unwrap(), row["actor"].as_str().unwrap(), row["mutation"].as_str().unwrap(), denied).unwrap().progress(), Default::default());
    for _ in 0..100_000 {
        let step = owner.capture_step(row["document"].as_str().unwrap(), row["actor"].as_str().unwrap(), row["mutation"].as_str().unwrap(), grant()).unwrap();
        assert!(step.progress().fits(grant()));
        assert!(owner.committed_bytes().is_none());
        if matches!(step, RetainedCloneStep::Complete(_)) { break; }
    }
    assert_eq!(owner.extent().1, 1);
    assert!(!owner.ready_to_commit());
    for _ in 0..100_000 {
        if owner.ready_to_commit() { break; }
        let step = effect_harness::driven(grant(), |effect| owner.prepare_step(42, 17, effect)).unwrap();
        assert!(step.progress().fits(grant()));
        assert!(owner.committed_bytes().is_none());
    }
    assert!(owner.ready_to_commit());
    assert!(matches!(owner.commit_step(grant()), RetainedCloneStep::Complete(_)));
    let actual: Vec<u8> = owner.committed_bytes().unwrap().iter().collect();
    let expected: Vec<u8> = fixture["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    assert_eq!(actual, expected);
    assert_eq!(owner.committed_pages(), Some(&[expected.len() as u16][..]));
    let digest: String = owner.committed_digest().unwrap().iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(digest, fixture["sha256"].as_str().unwrap());
    close(&mut owner);
}
#[test]
fn abort_and_overflow_never_expose_partial_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut owner = ProvisionalCommitWitness::new();
    let text = "x".repeat(fixture["overlongDocumentBytes"].as_u64().unwrap() as usize);
    assert!(matches!(owner.capture_step(&text, "actor", "id", grant()).unwrap(), RetainedCloneStep::Complete(_)));
    assert!(owner.unavailable());
    assert!(owner.committed_bytes().is_none());
    for _ in 0..100_000 { if owner.ready_to_commit() { break; } effect_harness::driven(grant(), |effect| owner.prepare_step(42, 17, effect)).unwrap(); }
    assert!(owner.ready_to_commit());
    assert!(matches!(owner.commit_step(grant()), RetainedCloneStep::Complete(_)));
    assert!(owner.committed_bytes().is_none());
    close(&mut owner);
}
#[test]
fn group_commit_records_every_mutation_in_order_and_publishes_only_after_commit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let rows: Vec<Vec<String>> = fixture["rows"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|field| field.as_str().unwrap().to_owned()).collect()).collect();
    let mut owner = ProvisionalCommitWitness::new();
    for row in &rows {
        for _ in 0..100_000 {
            let step = owner.capture_step(&row[0], &row[1], &row[2], grant()).unwrap();
            assert!(owner.committed_bytes().is_none());
            if matches!(step, RetainedCloneStep::Complete(_)) { break; }
        }
    }
    assert_eq!(owner.extent(), (fixture["twoRowBytes"].as_u64().unwrap() as usize, rows.len() as u64));
    for _ in 0..100_000 { if owner.ready_to_commit() { break; } effect_harness::driven(grant(), |effect| owner.prepare_step(42, 17, effect)).unwrap(); }
    assert!(owner.committed_bytes().is_none());
    assert!(matches!(owner.commit_step(grant()), RetainedCloneStep::Complete(_)));
    let actual: Vec<u8> = owner.committed_bytes().unwrap().iter().collect();
    let expected: Vec<u8> = rows.iter().flat_map(|row| row.iter().flat_map(|field| (field.len() as u32).to_be_bytes().into_iter().chain(field.bytes()).collect::<Vec<u8>>())).collect();
    assert_eq!(actual, expected);
    let digest: String = owner.committed_digest().unwrap().iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(digest, fixture["twoRowSha256"].as_str().unwrap());
    close(&mut owner);
}
