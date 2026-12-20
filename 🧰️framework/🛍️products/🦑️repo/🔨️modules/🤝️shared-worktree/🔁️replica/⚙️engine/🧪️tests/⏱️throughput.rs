//! ⏱️ Plays the apply-throughput fixture against the Rust replica: a joiner reads a synthetic journal of `events` events (a third of them superseded), applies the newest event of every path in bounded turns and must reach `floorEventsPerSecond`; the Python oracle and the TypeScript twin derive the same tree digest from the same generator.
//! @see ./🧫️fixtures/⏱️apply-throughput.json
//! @see ./⏱️apply-throughput.py
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::Settings;
use semio_framework_replica_engine_refresh::follow::Follow;
use semio_framework_replica_engine_follow::Budget;
use semio_framework_replica_journal::{append::append_events, blob::blob_path, event::{Event, Operation}};
use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::{collections::HashMap, fs, path::{Path, PathBuf}, rc::Rc, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

fn temp(label: &str) -> PathBuf {
    let path = option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("throughput-{label}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn settings(who: &str, store: &Path) -> Settings {
    Settings { worktree: temp(who), store: store.to_owned(), origin: who.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill: None }
}

fn path_of(p: usize, directories: usize) -> String { format!("d{}/e{}/f{p}.txt", p % directories, p % 7) }

fn content_of(i: usize) -> String { format!("content {i} {}", "x".repeat(i % 50)) }

#[test]
fn a_joiner_applies_a_hundred_thousand_events_above_the_declared_floor() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏱️apply-throughput.json")).unwrap();
    let number = |key: &str| fixture[key].as_u64().unwrap() as usize;
    let (events, directories, origin) = (number("events"), number("directories"), fixture["origin"].as_str().unwrap().to_owned());
    let unique = events * (100 - number("supersededPercent")) / 100;
    let store = temp("store");
    let (mut last, mut previous): (HashMap<usize, usize>, HashMap<usize, String>) = (HashMap::new(), HashMap::new());
    let mut journal = Vec::with_capacity(events);
    let base = 1_797_000_000_000u64;
    for i in 0..events {
        let p = i % unique;
        let sha = sha256_hex(content_of(i).as_bytes());
        journal.push(Event { hlc: format!("{:013}-{:06}-{origin}", base + i as u64 / 1000, i % 1000), path: path_of(p, directories), operation: Operation::Put { sha256: sha.clone(), bytes: content_of(i).len() as u64, executable: false }, base: previous.insert(p, sha), kind: None });
        last.insert(p, i);
    }
    for (p, i) in &last {
        let blob = blob_path(&store, &sha256_hex(content_of(*i).as_bytes())).unwrap();
        fs::create_dir_all(blob.parent().unwrap()).unwrap();
        fs::write(&blob, content_of(*i)).unwrap();
        let _ = p;
    }
    for chunk in journal.chunks(5000) { append_events(&store, &origin, chunk, &mut |_| {}, &|| false).unwrap(); }
    let mut joiner = Replica::open(settings("joiner", &store)).unwrap();
    let started = Instant::now();
    let slice = Duration::from_millis(fixture["sliceMilliseconds"].as_u64().unwrap());
    let (mut turns, mut idle) = (0u64, 0u64);
    loop {
        let room = |_: u64| true;
        let followed = joiner.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(slice), stop: &|| false, room: &room }).unwrap();
        turns += 1;
        idle = if followed.applied == 0 && !followed.more { idle + 1 } else { 0 };
        if (joiner.queue.is_empty() && !followed.more) || idle >= 3 { break; }
    }
    let rate = events as f64 / started.elapsed().as_secs_f64();
    eprintln!("applied {} paths of {events} events in {:?} over {turns} turns: {rate:.0} events/s", unique - joiner.queue.len(), started.elapsed());
    assert!(joiner.queue.is_empty(), "{} paths still queued", joiner.queue.len());
    assert!(rate >= fixture["floorEventsPerSecond"].as_f64().unwrap(), "{rate:.0} events/s below the declared floor");
    let mut rows: Vec<(String, String)> = last.iter().map(|(p, i)| (path_of(*p, directories), content_of(*i))).collect();
    rows.sort();
    let digest = sha256_hex(rows.iter().map(|(path, text)| format!("{path}\t{}\n", sha256_hex(text.as_bytes()))).collect::<String>().as_bytes());
    assert_eq!(digest, fixture["expected"]["treeDigest"].as_str().unwrap());
    for (path, text) in rows.iter().step_by(997) { assert_eq!(&fs::read_to_string(joiner.settings.worktree.join(path)).unwrap(), text); }
    assert_eq!(fixture["expected"]["uniquePaths"].as_u64().unwrap() as usize, unique);
}
