//! 🪪️ One case for each of three faults: a committed event missing from the projection, a live store lock taken over and a ticket record outside its schema.

use super::*;

const SCHEMA: &str = include_str!("../../🧬️schema/🔣️.json");
const PLAN: &str = include_str!("../🧫️fixtures/💥️filesystem-fault-recovery/💥️fault-plan.json");

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-{name}-{}", new_id()));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn ticket(id: &str) -> Ticket {
    Ticket { id: id.to_string(), status: "open".to_string(), title: id.to_string(), ..Ticket::default() }
}

#[test]
fn a_committed_event_with_pending_cleanup_shows_in_the_projection() {
    let mut seen = 0;
    for mutation in 1..=16 {
        let dir = scratch("pending");
        let repository = Repository::open(dir.join("repository.events")).expect("open");
        repository.record_ticket(&ticket("prior")).expect("prior");
        repository.store.arm_fault(mutation);
        let outcome = repository.record_ticket(&ticket("committed"));
        repository.store.arm_fault(0);
        if matches!(outcome, Err(StoreError::PendingCleanup(_))) {
            seen += 1;
            assert!(repository.project_ticket("committed").is_ok(), "mutation {mutation}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }
    assert!(seen > 0, "no mutation left a cleanup pending");
}

#[test]
fn a_held_lock_is_renewed_and_an_abandoned_one_is_taken_over() {
    let dir = scratch("heartbeat");
    let path = dir.join("coordinator.events");
    let limits = StoreLimits { lock_heartbeat: std::time::Duration::from_millis(10), lock_stale: std::time::Duration::from_millis(200), ..StoreLimits::default() };
    let store = EventStore::open(&path, limits).expect("open");
    let lock = PathBuf::from(format!("{}.lock", path.display()));
    let guard = store.lock().expect("guard");
    let taken = std::fs::metadata(&lock).expect("lock").modified().expect("time");
    std::thread::sleep(std::time::Duration::from_millis(400));
    let renewed = std::fs::metadata(&lock).expect("lock").modified().expect("time");
    assert!(renewed > taken);
    assert!(renewed.elapsed().expect("age") < limits.lock_stale);
    drop(guard);
    assert!(!lock.exists());
    std::fs::write(&lock, b"abandoned").expect("lock");
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(store.replay().is_ok());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_ticket_record_has_exactly_the_members_of_its_schema() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let record = Ticket::default().to_value();
    let mut written: Vec<&str> = record.as_object().expect("record").keys().map(String::as_str).collect();
    let mut declared: Vec<&str> = schema["$defs"]["Ticket"]["required"].as_array().expect("required").iter().filter_map(Value::as_str).collect();
    written.sort_unstable();
    declared.sort_unstable();
    assert_eq!(written, declared);
}

#[test]
fn measure_the_fault_table() {
    let plan: Value = serde_json::from_str(PLAN).expect("plan");
    let input = |key: &str| {
        let value = &plan[key];
        let text = |name: &str| value[name].as_str().expect("member").to_string();
        EventInput { stream: text("stream"), id: text("id"), generation: value["generation"].as_u64().expect("generation"), kind: text("type"), payload: value["payload"].clone() }
    };
    for index in plan["failAt"].as_array().expect("indices").iter().filter_map(Value::as_u64) {
        let dir = scratch("measure");
        let path = dir.join("fault.jsonl");
        let store = EventStore::open(&path, StoreLimits::default()).expect("open");
        store.append(0, &[input("seed")]).expect("seed");
        let before = std::fs::read(&path).expect("read");
        store.arm_fault(index as usize);
        let attempted = store.append(1, &[input("second")]);
        store.arm_fault(0);
        let outcome = match &attempted {
            Ok(_) => "appended",
            Err(StoreError::PendingCleanup(_)) => "pending",
            Err(_) => "refused",
        };
        let unchanged = std::fs::read(&path).expect("read") == before;
        let replay = EventStore::open(&path, StoreLimits::default()).expect("reopen").replay().expect("replay").len();
        println!("FAULT failAt={index} outcome={outcome} unchanged={unchanged} replay={replay}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
