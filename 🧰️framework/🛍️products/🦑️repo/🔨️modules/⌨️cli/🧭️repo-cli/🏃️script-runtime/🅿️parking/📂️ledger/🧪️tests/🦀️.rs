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
fn a_failed_publication_cleans_only_its_own_stage() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️publication.json")).unwrap();
    let ticket = Ticket { pid: 3, start_ms: 1, session: "s.a".into(), arrived_ms: 9 };
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["fault"] != "none") {
        let fault = row["fault"].as_str().unwrap();
        let root = scratch(fault);
        let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
        let directory = root.join(PARKED);
        let target = directory.join(ticket.name());
        let staged = directory.join(format!(".{}.tmp", ticket.name()));
        match fault {
            "directory" => fs::write(&directory, "obstruction").unwrap(),
            "create" => { fs::create_dir(&directory).unwrap(); fs::write(&staged, "existing stage").unwrap(); }
            "rename" => fs::create_dir_all(&target).unwrap(),
            _ => panic!("unclassified fault: {fault}"),
        }
        assert!(ledger.park(&ticket).is_err());
        assert!(!target.is_file());
        match fault {
            "directory" => assert_eq!(fs::read_to_string(&directory).unwrap(), "obstruction"),
            "create" => assert_eq!(fs::read_to_string(&staged).unwrap(), "existing stage"),
            "rename" => { assert!(target.is_dir()); assert!(!staged.exists()); }
            _ => unreachable!(),
        }
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn the_queue_counts_only_waiters_whose_holder_and_requester_are_alive_and_reads_their_session() {
    let root = scratch("queue");
    waiter(&root, "1.json", serde_json::json!({"pid": 5, "startMs": 1, "session": "s.a"}));
    waiter(&root, "2.json", serde_json::json!({"pid": 999, "startMs": 1, "session": "s.a"}));
    waiter(&root, "3.json", serde_json::json!({"pid": 6, "startMs": 1, "requester": {"pid": 999, "startMs": 1}}));
    waiter(&root, "4.json", serde_json::json!({"pid": 7, "startMs": 1, "requester": {"pid": 8, "startMs": 1}}));
    fs::write(root.join("queue").join("5.json"), "{").unwrap();
    let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
    let ticket = Ticket { pid: 3, start_ms: 1, session: "s.a".into(), arrived_ms: 7 };
    assert_eq!(ledger.occupancy(&ticket, &|| false).unwrap(), Occupancy { queued: 2, mine: 1, ahead: 0 });
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_ticket_is_parked_counted_by_arrival_and_swept_when_its_owner_is_dead() {
    let root = scratch("tickets");
    let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
    let (late, early, dead) = (Ticket { pid: 3, start_ms: 1, session: "s.a".into(), arrived_ms: 9 }, Ticket { pid: 4, start_ms: 1, session: "s.a".into(), arrived_ms: 2 }, Ticket { pid: 999, start_ms: 1, session: "s.a".into(), arrived_ms: 1 });
    for ticket in [&late, &early, &dead] { ledger.park(ticket).unwrap(); }
    let ticket = Ticket { pid: 8, start_ms: 1, session: "s.a".into(), arrived_ms: 5 };
    assert_eq!(ledger.occupancy(&ticket, &|| false).unwrap(), Occupancy { queued: 0, mine: 2, ahead: 1 });
    assert!(!root.join("parked").join(dead.name()).exists(), "a dead owner's ticket is swept");
    ledger.unpark(&early);
    assert_eq!(ledger.occupancy(&ticket, &|| false).unwrap(), Occupancy { queued: 0, mine: 1, ahead: 0 });
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn streaming_scan_matches_bounded_occupancy_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️observation.json")).unwrap();
    let policy = &fixture["policy"];
    let integer = |row: &Value, key: &str| row[key].as_u64().unwrap();
    let limits = ScanLimits { entries: integer(policy,"maximumEntries") as usize, file_bytes: integer(policy,"maximumFileBytes") as usize };
    let wait = super::super::Limits { spawned: integer(policy,"spawned") as usize, per_session: integer(policy,"perSession") as usize, poll_milliseconds: 1 };
    let me = Ticket { pid: integer(&fixture["me"],"pid"), start_ms: 1, session: fixture["me"]["session"].as_str().unwrap().into(), arrived_ms: integer(&fixture["me"],"arrivedAtMs") };
    for row in fixture["cases"].as_array().unwrap() {
        let root = scratch(row["name"].as_str().unwrap());
        let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
        for (index, queued) in row["queued"].as_array().unwrap().iter().enumerate() {
            waiter(&root, &format!("{index}.json"), serde_json::json!({"pid":queued[1],"startMs":queued[2],"session":queued[0]}));
        }
        for parked in row["parked"].as_array().unwrap() {
            ledger.park(&Ticket { pid: parked[1].as_u64().unwrap(), start_ms: parked[2].as_u64().unwrap(),
                session: parked[0].as_str().unwrap().into(), arrived_ms: parked[3].as_u64().unwrap() }).unwrap();
        }
        let observed = ledger.observe(&me, &|| false, limits).unwrap();
        assert_eq!(serde_json::json!([observed.queued, observed.mine, observed.ahead]), row["counts"]);
        let outcome = match super::super::verdict(&observed, &wait) {
            super::super::Verdict::Go => "go",
            super::super::Verdict::Wait => "wait",
            super::super::Verdict::Refuse { .. } => "refuse",
        };
        assert_eq!(row["verdict"], outcome);
        fs::remove_dir_all(root).unwrap();
    }

    for row in fixture["faults"].as_array().unwrap() {
        let root = scratch(row["name"].as_str().unwrap());
        let ledger = Ledger { root: root.clone(), alive: &alive, parent: &|| 1, started_under: 1, announce: &|| {} };
        let queue = root.join("queue");
        match row["fixture"].as_str().unwrap() {
            "oversize" => fs::write(queue.join("big.json"), vec![b' '; limits.file_bytes + 1]).unwrap(),
            "entries" => for index in 0..=limits.entries { fs::write(queue.join(format!("{index}.tmp")), []).unwrap(); },
            "not-directory" => { fs::remove_dir(&queue).unwrap(); fs::write(&queue, b"obstruction").unwrap(); }
            "cancel" => fs::write(queue.join("cancel.json"), b"{}").unwrap(),
            fault => panic!("unknown fixture: {fault}"),
        }
        let observed = ledger.observe(&me, &|| row["fixture"] == "cancel", limits).unwrap_err();
        assert_eq!(row["error"], format!("{observed:?}"));
        if row["fixture"] == "oversize" { assert!(queue.join("big.json").is_file()); }
        fs::remove_dir_all(root).unwrap();
    }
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
