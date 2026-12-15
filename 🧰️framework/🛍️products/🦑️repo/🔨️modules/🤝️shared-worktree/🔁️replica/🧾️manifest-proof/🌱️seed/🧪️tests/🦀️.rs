//! 🧪️ The seed reads the newest snapshot on a thread of its own: its progress is seen from the first row on and a reader that hangs ends the seed as failed instead of keeping the replica in it for hours.
//! @see ../🦀️.rs

use semio_framework_replica_journal::{event::{Entry, Operation}, snapshot::{Manifest, Newest}};
use semio_framework_replica_manifest_proof::seed::{start_with, Seed};
use std::{sync::mpsc::channel, time::{Duration, Instant}};

fn entry(index: usize) -> Entry { Entry { hlc: format!("{:013}-000000-a1", 1_000_000 + index), operation: Operation::Put { sha256: "a".repeat(64), bytes: 1, executable: false } } }

fn drained(seed: &mut Seed, within: Duration) -> bool {
    let started = Instant::now();
    while started.elapsed() < within { if seed.drain(Duration::from_millis(20), &mut |_, _| {}) { return true; } }
    false
}

#[test]
fn the_progress_counts_the_rows_the_reader_parsed_long_before_a_batch_is_taken_over() {
    let (hold, wait) = channel::<()>();
    let (sent, seen) = channel::<()>();
    let mut seed = start_with("test", Duration::from_secs(30), move |reading| {
        let mut manifest = reading.channel();
        for index in 0..10 { manifest.set(&format!("file-{index}"), entry(index)); }
        sent.send(()).unwrap();
        let _ = wait.recv_timeout(Duration::from_secs(20));
        Ok(Some(Newest { hlc: "1000000000000-000000-a1".to_owned(), manifest, cursors: Default::default() }))
    });
    seen.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(!seed.drain(Duration::from_millis(10), &mut |_, _| {}));
    assert_eq!(seed.rows, 0, "no batch of 4096 rows was handed over yet");
    assert_eq!(seed.progress(), 10, "the rows the reader parsed show as progress at once");
    drop(hold);
    assert!(drained(&mut seed, Duration::from_secs(10)));
    assert_eq!((seed.rows, seed.progress(), seed.failure.is_none()), (10, 10, true));
}

#[test]
fn a_reader_that_shows_no_sign_of_life_ends_the_seed_as_failed() {
    let (hold, wait) = channel::<()>();
    let mut seed = start_with("test", Duration::from_millis(300), move |_| { let _ = wait.recv_timeout(Duration::from_secs(20)); Ok(None) });
    assert!(!seed.drain(Duration::from_millis(10), &mut |_, _| {}), "a fresh reader gets its time");
    assert!(drained(&mut seed, Duration::from_secs(10)), "the hung reader must not hold the seed for ever");
    assert!(seed.failure.as_deref().is_some_and(|text| text.contains("no sign of life")), "{:?}", seed.failure);
    assert!(!seed.absent);
    drop(hold);
}

#[test]
fn a_reader_that_polls_for_cancellation_is_alive_however_slow_it_is() {
    let mut seed = start_with("test", Duration::from_millis(400), move |reading| {
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(1500) { if reading.stopped() { return Ok(None); } std::thread::sleep(Duration::from_millis(50)); }
        Ok(None)
    });
    assert!(drained(&mut seed, Duration::from_secs(10)));
    assert!(seed.failure.is_none() && seed.absent, "{:?}", seed.failure);
}
