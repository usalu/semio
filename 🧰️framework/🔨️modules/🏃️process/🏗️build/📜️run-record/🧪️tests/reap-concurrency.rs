use super::*;
use std::cell::Cell;
use std::sync::{mpsc, Barrier};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let output = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("ticket-owned test output"));
        let path = output.join(format!("reap-{}-{}", std::process::id(), now()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn record(&self, pid: u64, at: u64, state: &str) -> PathBuf {
        let name = format!("fixture-{pid:04}");
        let directory = self.0.join(&name);
        create_run_directory(&directory).unwrap();
        fs::write(directory.join(text(&policy()["outputFile"])), "fixture output\n").unwrap();
        write_record(&directory, &json!({"version":1,"id":name,"command":"fixture","pid":pid,"startedAtMs":at-1,"state":state})).unwrap();
        directory
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn stored(directory: &Path) -> Value {
    serde_json::from_slice(&fs::read(directory.join(text(&policy()["recordFile"]))).unwrap()).unwrap()
}

#[test]
fn parallel_openers_do_not_rescan_a_claimed_run_ledger() {
    let contract: Value = serde_json::from_str(include_str!("reap-concurrency.json")).unwrap();
    let running = number(&contract["runningRecords"]);
    let follower_count = number(&contract["followers"]) as usize;
    let expected = &contract["expected"];
    let at = now();
    let runs = Fixture::new();
    let (dead, uncertain, cancelled) = (runs.record(1, at, "running"), runs.record(2, at, "running"), runs.record(running + 1, at, "cancelled"));
    for pid in 3..=running { runs.record(pid, at, "running"); }
    let marker = runs.0.join(text(&policy()["reapMarkerFile"]));
    let state = |pid| match pid { 1 => Seen::Gone, 2 => Seen::Unknown, _ => Seen::Born(at - 10) };
    let owner_reads = AtomicUsize::new(0);
    let follower_reads = AtomicUsize::new(0);
    let owner_ms = Cell::new(0);
    let (held_tx, held_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let begin = Instant::now();
    let (followers, owner) = std::thread::scope(|scope| {
        let owned_root = &runs.0;
        let reads = &owner_reads;
        let owner = scope.spawn(move || reap_with(owned_root, false, &|pid| {
            if reads.fetch_add(1, Ordering::Relaxed) == 0 {
                held_tx.send(()).unwrap();
                release_rx.recv_timeout(Duration::from_secs(20)).unwrap();
            }
            state(pid)
        }, at, 0));
        held_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        let barrier = Barrier::new(follower_count);
        let (exited_tx, exited_rx) = mpsc::channel();
        std::thread::scope(|follow| {
            for _ in 0..follower_count {
                let barrier = &barrier;
                let reads = &follower_reads;
                let exited = exited_tx.clone();
                follow.spawn(move || {
                    barrier.wait();
                    let started = Instant::now();
                    let result = reap_with(owned_root, false, &|pid| {
                        reads.fetch_add(1, Ordering::Relaxed);
                        state(pid)
                    }, at, 0);
                    exited.send((result, started.elapsed().as_micros())).unwrap();
                });
            }
            drop(exited_tx);
            let followers = (0..follower_count).map(|_| exited_rx.recv_timeout(Duration::from_secs(10))).collect::<Result<Vec<_>, _>>();
            let _ = release_tx.send(());
            let owner = owner.join().unwrap();
            owner_ms.set(begin.elapsed().as_millis());
            (followers.unwrap(), owner)
        })
    });
    let count = follower_reads.load(Ordering::Relaxed);
    let rescued = owner.len() + followers.iter().map(|(result, _)| result.len()).sum::<usize>();
    println!("{}", json!({"runningRecords":running,"followers":follower_count,
        "ownerProcessReads":owner_reads.load(Ordering::Relaxed),"followerProcessReads":count,
        "followerMaxMicroseconds":followers.iter().map(|(_, time)| time).max(),
        "ownerElapsedMillisecondsIncludingQueuedFollowers":owner_ms.get(),"reportedAbandoned":rescued}));
    assert_eq!(count as u64, number(&expected["followerProcessReads"]));
    assert_eq!(owner_reads.load(Ordering::Relaxed) as u64, number(&expected["ownerReads"]));
    assert_eq!(owner.len() as u64, number(&expected["reaped"]));
    assert!(followers.iter().all(|(records, _)| records.is_empty()));
    assert_eq!(stored(&dead)["state"], "abandoned");
    assert_eq!(stored(&dead)["reason"], expected["reason"]);
    let log = fs::read_to_string(dead.join(text(&policy()["outputFile"]))).unwrap();
    assert_eq!(log.lines().count(), 3);
    assert_eq!(stored(&uncertain)["state"], expected["unknownState"]);
    assert_eq!(stored(&cancelled)["state"], expected["cancelledState"]);
    assert!(marker.is_file());
    assert!(reap_with(&runs.0, false, &|_| panic!("fresh sweep checked an owner"), now(), 0).is_empty());
}

#[test]
fn interrupted_sweep_leaves_recovery_available_before_the_throttle() {
    const INTERRUPTED: &str = "SEMIO_TEST_INTERRUPTED_RUN_REAPER";
    let at = now();
    if let Some(path) = std::env::var_os(INTERRUPTED) {
        let path = PathBuf::from(path).canonicalize().unwrap();
        let output = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").unwrap()).canonicalize().unwrap();
        assert_eq!(path.parent(), Some(output.as_path()));
        reap_with(&path, false, &|_| std::process::exit(86), at, 0);
        panic!("child never entered the claimed sweep");
    }
    let runs = Fixture::new();
    let dead = runs.record(1, at, "running");
    let marker = runs.0.join(text(&policy()["reapMarkerFile"]));
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "reap_tests::interrupted_sweep_leaves_recovery_available_before_the_throttle"])
        .env(INTERRUPTED, &runs.0).status().unwrap();
    assert_eq!(status.code(), Some(86));
    assert!(!marker.exists());
    assert_eq!(stored(&dead)["state"], "running");
    assert_eq!(reap_with(&runs.0, false, &|_| Seen::Gone, at, 0), vec!["fixture-0001"]);
    assert!(marker.is_file());
    let other = runs.record(2, at, "running");
    assert_eq!(reap_with(&runs.0, true, &|_| Seen::Gone, at, 0), vec!["fixture-0002"]);
    assert_eq!(stored(&other)["state"], "abandoned");
}
