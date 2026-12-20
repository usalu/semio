use super::{read_roster_batches, RosterFlight};
use serde_json::Value;
use std::io::ErrorKind;
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Condvar, Mutex};
use std::time::{Duration, Instant};

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }
fn names(value: &Value) -> Vec<String> { serde_json::from_value(value.clone()).unwrap() }

#[test]
fn roster_merge_retains_selection_order_when_bounded_reads_complete_in_reverse() {
    let fixture = fixture();
    let mut origins = names(&fixture["origins"]);
    origins.sort_unstable();
    let first = names(&fixture["firstBatch"]);
    let completion = Mutex::new(Vec::new());
    let signal = Condvar::new();
    let result = read_roster_batches(&origins, fixture["parallelism"].as_u64().unwrap() as usize, &|| false, &|origin| {
        if origin == first[0].as_str() {
            let done = completion.lock().unwrap();
            let (mut done, timeout) = signal.wait_timeout_while(done, Duration::from_secs(2), |rows| rows.is_empty()).unwrap();
            assert!(!timeout.timed_out(), "second observation must be concurrent");
            done.push(origin.to_owned());
        } else if origin == first[1].as_str() {
            completion.lock().unwrap().push(origin.to_owned());
            signal.notify_all();
        }
        Ok(origin.to_owned())
    }).unwrap();
    assert_eq!(completion.into_inner().unwrap(), names(&fixture["reverseCompletion"]));
    assert_eq!(result, names(&fixture["sorted"]));
}

#[test]
fn deadline_during_the_first_batch_never_claims_a_new_origin_or_returns_partial_rows() {
    let fixture = fixture();
    let origins = names(&fixture["sorted"]);
    let first = names(&fixture["firstBatch"]);
    let started = Mutex::new(Vec::new());
    let signal = Condvar::new();
    let stop = AtomicBool::new(false);
    let stopped = || stop.load(Ordering::Acquire);
    let result = read_roster_batches(&origins, fixture["parallelism"].as_u64().unwrap() as usize, &stopped, &|origin| {
        let mut started = started.lock().unwrap();
        started.push(origin.to_owned());
        if origin == first[1].as_str() { signal.notify_all(); }
        if origin == first[0].as_str() {
            let (guard, timeout) = signal.wait_timeout_while(started, Duration::from_secs(2), |rows| !rows.contains(&first[1])).unwrap();
            assert!(!timeout.timed_out(), "both first-batch observations must have started");
            stop.store(true, Ordering::Release);
            drop(guard);
        }
        Ok(origin.to_owned())
    });
    let mut seen = started.into_inner().unwrap();
    seen.sort_unstable();
    assert_eq!(seen, first);
    assert_eq!(result.unwrap_err(), fixture["stopped"].as_str().unwrap());
}

#[test]
fn a_timed_out_waiter_does_not_replace_the_active_roster_owner() {
    let flight = RosterFlight::default();
    std::thread::scope(|scope| {
        let current = flight.acquire(Instant::now() + Duration::from_secs(2)).unwrap();
        let (release, held) = mpsc::channel();
        let owner = scope.spawn(move || {
            let _current = current;
            held.recv_timeout(Duration::from_secs(2)).unwrap();
        });
        assert!(matches!(flight.acquire(Instant::now()), Err(error) if error.kind() == ErrorKind::TimedOut));
        assert!(matches!(flight.acquire(Instant::now()), Err(error) if error.kind() == ErrorKind::TimedOut));
        release.send(()).unwrap();
        owner.join().unwrap();
    });
    assert!(flight.acquire(Instant::now() + Duration::from_secs(2)).is_ok());
}
