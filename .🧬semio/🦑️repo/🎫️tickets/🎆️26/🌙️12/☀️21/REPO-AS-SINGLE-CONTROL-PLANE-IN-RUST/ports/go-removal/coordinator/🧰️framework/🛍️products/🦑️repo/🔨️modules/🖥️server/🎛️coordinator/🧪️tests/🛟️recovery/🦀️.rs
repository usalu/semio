//! 🛟️ Recovery of the coordinator log from what an interrupted or damaged disk leaves behind.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-{name}-{}", new_id()));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn input(id: &str) -> EventInput {
    EventInput { stream: "coordinator".to_string(), id: id.to_string(), generation: 1, kind: "test.recorded".to_string(), payload: serde_json::json!({ "id": id }) }
}

fn one_event(dir: &Path) -> (PathBuf, Vec<u8>) {
    let path = dir.join("coordinator.events");
    EventStore::open(&path, StoreLimits::default()).expect("open").append(0, &[input("valid")]).expect("append");
    let bytes = std::fs::read(&path).expect("read");
    (path, bytes)
}

#[test]
fn a_partial_tail_is_cut_back_to_the_last_valid_record() {
    let dir = scratch("tail");
    let (path, valid) = one_event(&dir);
    let mut torn = valid.clone();
    torn.extend_from_slice(br#"{"stream":"coordinator","sequence":2,"id":"partial""#);
    std::fs::write(&path, torn).expect("write");
    let events = EventStore::open(&path, StoreLimits::default()).expect("open").replay().expect("replay");
    assert_eq!(events.iter().map(|event| event.id.as_str()).collect::<Vec<_>>(), ["valid"]);
    assert_eq!(std::fs::read(&path).expect("read"), valid);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_damaged_record_is_refused_and_left_as_it_is() {
    let dir = scratch("damaged");
    let (path, valid) = one_event(&dir);
    let text = String::from_utf8(valid).expect("text");
    for damaged in ["{not-json}\n".to_string(), text.replace("\"checksum\":\"", "\"checksum\":\"0"), text.replace("\"sequence\":1", "\"sequence\":2")] {
        std::fs::write(&path, &damaged).expect("write");
        assert!(matches!(EventStore::open(&path, StoreLimits::default()), Err(StoreError::Corrupt(_))));
        assert_eq!(std::fs::read_to_string(&path).expect("read"), damaged);
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn an_invalid_stage_and_an_orphan_backup_fail_closed() {
    let dir = scratch("closed");
    let (path, valid) = one_event(&dir);
    let stage = PathBuf::from(format!("{}.stage", path.display()));
    std::fs::write(&stage, b"{}\n").expect("stage");
    assert!(matches!(EventStore::open(&path, StoreLimits::default()), Err(StoreError::Corrupt(_))));
    std::fs::remove_file(&stage).expect("remove");
    std::fs::write(format!("{}.backup", path.display()), valid).expect("backup");
    assert!(matches!(EventStore::open(&path, StoreLimits::default()), Err(StoreError::Corrupt(_))));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_cleanup_that_failed_is_reported_and_finished_by_the_next_open() {
    let dir = scratch("cleanup");
    let (path, _) = one_event(&dir);
    let committed = (1..=16).any(|mutation| {
        let store = EventStore::open(&path, StoreLimits::default()).expect("open");
        store.arm_fault(mutation);
        matches!(store.append(1, &[input("committed")]), Err(StoreError::PendingCleanup(_)))
    });
    assert!(committed, "no mutation left a cleanup pending");
    let reopened = EventStore::open(&path, StoreLimits::default()).expect("reopen");
    assert_eq!(reopened.recovery_status(), RecoveryStatus { recovered: true, action: "committed-cleanup".to_string() });
    assert_eq!(reopened.replay().expect("replay").len(), 2);
    std::fs::remove_dir_all(&dir).ok();
}
