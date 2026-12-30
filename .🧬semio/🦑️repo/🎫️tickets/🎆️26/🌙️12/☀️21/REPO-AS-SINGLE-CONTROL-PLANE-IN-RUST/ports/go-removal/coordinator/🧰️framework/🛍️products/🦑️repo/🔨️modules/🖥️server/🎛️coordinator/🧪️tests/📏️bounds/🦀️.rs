//! 📏️ Bounds of the coordinator: payload, batch, depth and log limits, a bounded lock wait and the client deadline.

use super::*;
use std::time::Instant;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-{name}-{}", new_id()));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn input(id: &str, payload: &str) -> EventInput {
    EventInput { stream: "coordinator".to_string(), id: id.to_string(), generation: 1, kind: "test.recorded".to_string(), payload: serde_json::from_str(payload).expect("payload") }
}

#[test]
fn each_limit_admits_its_maximum_and_refuses_one_more() {
    let dir = scratch("bounds");
    let limits = StoreLimits { max_payload_bytes: 7, max_append_events: 2, max_json_depth: 2, ..StoreLimits::default() };
    let store = EventStore::open(dir.join("bounded.events"), limits).expect("open");
    store.append(0, &[input("maximum", r#"{"a":1}"#)]).expect("maximum payload");
    assert!(matches!(store.append(1, &[input("over", r#"{"a":10}"#)]), Err(StoreError::Limit(_))));
    assert!(matches!(store.append(1, &[input("one", "{}"), input("two", "{}"), input("three", "{}")]), Err(StoreError::Limit(_))));
    store.append(1, &[input("depth-maximum", "[[]]")]).expect("maximum depth");
    assert!(matches!(store.append(2, &[input("depth-over", "[[[]]]")]), Err(StoreError::Limit(_))));
    assert!(store.append(2, &[input("nul\u{0}id", "{}")]).is_err());
    let small = EventStore::open(dir.join("small.events"), StoreLimits { max_log_bytes: 1, ..StoreLimits::default() }).expect("open");
    assert!(matches!(small.append(0, &[input("large", "{}")]), Err(StoreError::Limit(_))));
    let replayed = EventStore::open(dir.join("bounded.events"), StoreLimits { max_replay_events: 1, ..StoreLimits::default() });
    assert!(matches!(replayed, Err(StoreError::Limit(_))));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_held_lock_ends_the_wait_and_the_store_recovers_afterwards() {
    let dir = scratch("lock-wait");
    let path = dir.join("coordinator.events");
    let limits = StoreLimits { lock_wait: Duration::from_millis(30), ..StoreLimits::default() };
    let store = EventStore::open(&path, limits).expect("open");
    let foreign = PathBuf::from(format!("{}.lock", path.display()));
    std::fs::write(&foreign, b"busy").expect("lock");
    let started = Instant::now();
    assert!(matches!(store.replay(), Err(StoreError::Unavailable(_))));
    assert!(started.elapsed() < Duration::from_secs(5));
    std::fs::remove_file(&foreign).expect("unlock");
    assert!(store.replay().expect("replay").is_empty());
    let guard = store.lock().expect("guard");
    assert!(matches!(store.replay(), Err(StoreError::Unavailable(_))));
    drop(guard);
    assert!(store.replay().is_ok());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn silent_clients_do_not_stop_the_coordinator() {
    let dir = scratch("deadline");
    let config = Config { address: "127.0.0.1:0".to_string(), database_path: dir.join("coordinator.events").display().to_string(), request_deadline: Duration::from_millis(200), ..Config::default() };
    let service = start(config).expect("start");
    let silent: Vec<TcpStream> = (0..8).map(|_| TcpStream::connect(&service.address).expect("connect")).collect();
    let mut stream = TcpStream::connect(&service.address).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(10))).expect("timeout");
    stream.write_all(b"GET /healthz HTTP/1.1\r\nHost: coordinator\r\n\r\n").expect("write");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("read");
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    drop(silent);
    service.stop();
    std::fs::remove_dir_all(&dir).ok();
}
