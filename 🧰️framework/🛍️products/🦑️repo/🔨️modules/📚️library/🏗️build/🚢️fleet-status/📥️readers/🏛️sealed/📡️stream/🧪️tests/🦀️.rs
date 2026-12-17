use super::*;
use std::{cell::Cell, time::Instant};

#[test]
fn owner_stop_or_deadline_reaches_the_worker_without_forwarding_late_rows() {
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let trigger = row["trigger"].as_str().unwrap();
        let complete = trigger == "complete";
        let owner_stop = Cell::new(row["before"].as_bool().unwrap());
        let elapsed = Cell::new(false);
        let end = Instant::now() + Duration::from_secs(2);
        let (reported, observed) = mpsc::channel();
        let mut rows = Vec::new();
        let outcome = observe(
            || if elapsed.get() { Duration::ZERO } else { end.saturating_duration_since(Instant::now()) },
            || owner_stop.get(),
            move |send, stop| {
                if send.send(json!({"type": "drift", "index": 0})).is_err() { return Ok(()); }
                if !complete {
                    while !stop.load(Ordering::Acquire) && Instant::now() < end {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
                let _ = reported.send(stop.load(Ordering::Acquire));
                let _ = send.send(json!({"type": "drift", "index": 1}));
                Ok(())
            },
            |message| {
                rows.push(message["index"].clone());
                if trigger == "cancel" { owner_stop.set(true); }
                if trigger == "deadline" { elapsed.set(true); }
            },
        ).unwrap();
        let name = row["name"].as_str().unwrap();
        assert_eq!(json!(rows), row["rows"], "{name}");
        let stopped = row["stopped"].as_bool().unwrap();
        assert_eq!(outcome == Outcome::Stopped, stopped, "{name}");
        if row["before"] == true {
            assert!(matches!(observed.try_recv(), Err(mpsc::TryRecvError::Disconnected)));
        } else {
            assert_eq!(observed.recv_timeout(Duration::from_secs(1)).unwrap(), stopped, "{name}");
        }
    }
}

#[test]
fn a_reader_failure_keeps_the_rows_it_already_reported() {
    let mut observed = Vec::new();
    let result = observe(|| Duration::from_secs(1), || false, |send, _| {
        send.send(json!({"type": "drift", "index": 0})).unwrap();
        Err("blocked receipt".into())
    }, |row| observed.push(row["index"].clone()));
    assert_eq!(result, Err("blocked receipt".into()));
    assert_eq!(observed, [json!(0)]);
}
