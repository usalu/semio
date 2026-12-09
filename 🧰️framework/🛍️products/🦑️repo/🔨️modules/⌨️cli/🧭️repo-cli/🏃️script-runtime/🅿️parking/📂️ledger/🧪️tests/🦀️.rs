use super::*;
use std::fs;

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("parking-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("queue")).unwrap();
    root
}
fn waiter(root: &Path, name: &str, body: serde_json::Value) { fs::write(root.join("queue").join(name), body.to_string()).unwrap(); }
fn alive(pid: u64, _: u64) -> bool { pid != 999 }

#[test]
fn the_queue_counts_only_waiters_whose_holder_and_requester_are_alive_and_reads_their_session() {
    let root = scratch("queue");
    waiter(&root, "1.json", serde_json::json!({"pid": 5, "startMs": 1, "session": "s.a"}));
    waiter(&root, "2.json", serde_json::json!({"pid": 999, "startMs": 1, "session": "s.a"}));
    waiter(&root, "3.json", serde_json::json!({"pid": 6, "startMs": 1, "requester": {"pid": 999, "startMs": 1}}));
    waiter(&root, "4.json", serde_json::json!({"pid": 7, "startMs": 1, "requester": {"pid": 8, "startMs": 1}}));
    fs::write(root.join("queue").join("5.json"), "{").unwrap();
    let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
    assert_eq!(ledger.queued(), vec![Row { session: Some("s.a".into()) }, Row { session: None }]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_ticket_is_parked_listed_oldest_first_and_swept_when_its_owner_is_dead() {
    let root = scratch("tickets");
    let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
    let (late, early, dead) = (Ticket { pid: 3, start_ms: 1, session: "s.a".into(), arrived_ms: 9 }, Ticket { pid: 4, start_ms: 1, session: "s.a".into(), arrived_ms: 2 }, Ticket { pid: 999, start_ms: 1, session: "s.a".into(), arrived_ms: 1 });
    for ticket in [&late, &early, &dead] { ledger.park(ticket); }
    assert_eq!(ledger.parked(), vec![early.clone(), late.clone()]);
    assert!(!root.join("parked").join(dead.name()).exists(), "a dead owner's ticket is swept");
    ledger.unpark(&early);
    assert_eq!(ledger.parked(), vec![late]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_request_is_abandoned_exactly_when_the_process_that_started_it_is_gone() {
    let root = scratch("abandoned");
    let current = std::cell::Cell::new(10);
    let parent = || current.get();
    let ledger = Ledger { root: root.clone(), alive: &alive, parent: &parent, started_under: 10, announce: &|| {} };
    assert!(!ledger.abandoned());
    current.set(1);
    assert!(ledger.abandoned(), "the parent died and init adopted the process");
    fs::remove_dir_all(root).unwrap();
}
