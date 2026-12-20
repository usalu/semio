//! 🧪️ Runs the authored in-memory roster and actual outer deadline with controlled physical reads.

mod roster {
    /* ROSTER_SOURCE */
}

mod store {
    use std::{io, sync::mpsc, time::{Duration, Instant}};
    /* STORE_SOURCE */
}

use roster::{read_roster_batches, ROSTER_FLIGHT};
use std::io::ErrorKind;
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/* SELECT_ORIGIN_SOURCE */

fn choose(
    mut names: Vec<String>, requested: Option<&str>, exact: Option<&str>, read: &(impl Fn(&str) -> Result<String, &'static str> + Sync),
) -> Result<Vec<String>, &'static str> {
    let stopped = || false;
    let row = |origin: &str| read(origin);
    /* SELECTION_SOURCE */
}

const ORIGINS: &[&str] = /* ORIGIN_VECTOR */;
const SORTED: &[&str] = /* SORTED_VECTOR */;
const FIRST: &[&str] = /* FIRST_BATCH_VECTOR */;
const REVERSE: &[&str] = /* REVERSE_VECTOR */;
const WIDTH: usize = /* WIDTH_VECTOR */;

fn reversed() {
    let names = ORIGINS.iter().map(|name| (*name).to_owned()).collect();
    let completion = Mutex::new(Vec::new());
    let signal = Condvar::new();
    let observed = choose(names, None, None, &|name| {
        if name == FIRST[0] {
            let done = completion.lock().unwrap();
            let (mut done, waited) = signal.wait_timeout_while(done, Duration::from_secs(2), |rows| rows.is_empty()).unwrap();
            assert!(!waited.timed_out());
            done.push(name.to_owned());
        } else if name == FIRST[1] {
            completion.lock().unwrap().push(name.to_owned());
            signal.notify_all();
        }
        Ok(name.to_owned())
    }).unwrap();
    assert_eq!(completion.into_inner().unwrap(), REVERSE);
    assert_eq!(observed, SORTED);
}

fn named() {
    let current = thread::current().id();
    let called = Mutex::new(Vec::new());
    let read = |name: &str| {
        assert_eq!(thread::current().id(), current);
        called.lock().unwrap().push(name.to_owned());
        Ok(name.to_owned())
    };
    let origins = || ORIGINS.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(choose(origins(), Some("g1-m22"), Some("g1-m22"), &read).unwrap(), ["g1-m22"]);
    assert_eq!(choose(origins(), Some("M03"), None, &read).unwrap(), ["g1-m03"]);
    let mut ambiguous: Vec<String> = origins();
    ambiguous.push("g2-m03".into());
    assert!(choose(ambiguous, Some("m03"), None, &read).unwrap().is_empty());
    assert_eq!(called.into_inner().unwrap(), ["g1-m22", "g1-m03"]);
}

fn timed_out() {
    let names: Vec<String> = SORTED.iter().map(|name| (*name).to_owned()).collect();
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let claims = Arc::new(Mutex::new(Vec::new()));
    let (progress, started) = mpsc::channel();
    let (done, settled) = mpsc::channel();
    let (held_gate, held_claims) = (gate.clone(), claims.clone());
    let waiting = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_millis(750);
        let flight = ROSTER_FLIGHT.acquire(deadline).unwrap();
        store::read_with_deadline(deadline.saturating_duration_since(Instant::now()), None, move || {
            let _flight = flight;
            let stopped = || Instant::now() >= deadline;
            let result = read_roster_batches(&names, WIDTH, &stopped, &|name| {
                held_claims.lock().unwrap().push(name.to_owned());
                progress.send(()).unwrap();
                let (ready, continued) = &*held_gate;
                let (released, expired) = continued.wait_timeout_while(ready.lock().unwrap(), Duration::from_secs(4), |release| !*release).unwrap();
                assert!(*released && !expired.timed_out());
                Ok(name.to_owned())
            });
            done.send(result).unwrap();
        })
    });
    for _ in FIRST { started.recv_timeout(Duration::from_secs(2)).unwrap(); }
    assert_eq!(waiting.join().unwrap().unwrap_err().kind(), ErrorKind::TimedOut);
    for _ in 0..2 {
        let next = ROSTER_FLIGHT.acquire(Instant::now() + Duration::from_millis(20));
        assert!(matches!(next, Err(error) if error.kind() == ErrorKind::TimedOut));
    }
    assert_eq!(claims.lock().unwrap().len(), WIDTH);
    assert!(matches!(settled.try_recv(), Err(mpsc::TryRecvError::Empty)));
    {
        let (ready, continued) = &*gate;
        *ready.lock().unwrap() = true;
        continued.notify_all();
    }
    assert_eq!(settled.recv_timeout(Duration::from_secs(2)).unwrap().unwrap_err(), "store-timeout");
    let mut observed = claims.lock().unwrap().clone();
    observed.sort_unstable();
    assert_eq!(observed, FIRST);
    assert!(ROSTER_FLIGHT.acquire(Instant::now() + Duration::from_secs(2)).is_ok());
}

fn main() {
    reversed();
    named();
    timed_out();
    println!("reverse completion merged in order; exact and unique named reads stayed on the calling thread; timed-out batch retained custody, joined, and claimed no new rows");
}
