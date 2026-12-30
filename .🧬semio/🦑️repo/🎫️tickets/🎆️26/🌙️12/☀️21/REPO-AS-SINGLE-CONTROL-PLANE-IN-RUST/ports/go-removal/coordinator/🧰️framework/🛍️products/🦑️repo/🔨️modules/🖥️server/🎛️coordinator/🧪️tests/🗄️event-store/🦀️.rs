//! 🗄️ Event store of the coordinator: an empty log, concurrent writers and refused duplicates.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-{name}-{}", new_id()));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn input(id: &str, payload: serde_json::Value) -> EventInput {
    EventInput { stream: "coordinator".to_string(), id: id.to_string(), generation: 1, kind: "test.recorded".to_string(), payload }
}

#[test]
fn an_empty_log_replays_nothing_and_an_empty_append_writes_nothing() {
    let dir = scratch("empty");
    let store = EventStore::open(dir.join("coordinator.events"), StoreLimits::default()).expect("open");
    assert!(store.replay().expect("replay").is_empty());
    assert!(store.append(0, &[]).expect("append").events.is_empty());
    assert!(!store.path().exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn concurrent_writers_all_commit_in_one_sequence() {
    let dir = scratch("writers");
    let path = dir.join("coordinator.events");
    let writers: Vec<_> = (0..24)
        .map(|index| {
            let path = path.clone();
            std::thread::spawn(move || {
                let store = EventStore::open(&path, StoreLimits::default()).expect("open");
                let proposed = input(&format!("writer-{index:02}"), serde_json::json!({ "writer": index }));
                loop {
                    let expected = store.replay().expect("replay").len() as u64;
                    match store.append(expected, std::slice::from_ref(&proposed)) {
                        Ok(_) => break,
                        Err(StoreError::SequenceConflict(_)) => std::thread::yield_now(),
                        Err(failure) => panic!("{failure}"),
                    }
                }
            })
        })
        .collect();
    writers.into_iter().for_each(|writer| writer.join().expect("writer"));
    let events = EventStore::open(&path, StoreLimits::default()).expect("open").replay().expect("replay");
    assert_eq!(events.iter().map(|event| event.sequence).collect::<Vec<_>>(), (1..=24).collect::<Vec<u64>>());
    assert_eq!(events.iter().map(|event| event.id.clone()).collect::<std::collections::BTreeSet<_>>().len(), 24);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_conflict_a_changed_duplicate_and_a_mixed_batch_change_no_byte() {
    let dir = scratch("duplicates");
    let store = EventStore::open(dir.join("coordinator.events"), StoreLimits::default()).expect("open");
    let same = input("same", serde_json::json!({ "value": 1 }));
    store.append(0, std::slice::from_ref(&same)).expect("first");
    let before = std::fs::read(store.path()).expect("read");
    assert!(matches!(store.append(0, &[input("second", serde_json::json!({}))]), Err(StoreError::SequenceConflict(_))));
    let changed = input("same", serde_json::json!({ "value": 2 }));
    assert!(matches!(store.append(1, &[changed]), Err(StoreError::Duplicate(_))));
    assert!(matches!(store.append(1, &[same, input("new", serde_json::json!({}))]), Err(StoreError::Duplicate(_))));
    assert_eq!(std::fs::read(store.path()).expect("read"), before);
    std::fs::remove_dir_all(&dir).ok();
}
