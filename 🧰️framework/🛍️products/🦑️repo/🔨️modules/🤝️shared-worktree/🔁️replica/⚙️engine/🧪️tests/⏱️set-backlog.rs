//! ⏱️ Plays the set-backlog fixture against the Rust replica: a joiner reads a journal whose events are all members of marked change sets and follows it in bounded turns; the backlog must drain in at most `maxTurns` turns, no turn may exceed `maxTurnFactor` times its slice, a fresh set is committed through the ledger and a set older than the horizon is released without a commit, and the tree digest equals the one of the Python oracle.
//! @see ./🧫️fixtures/⏱️set-backlog.json
//! @see ./⏱️set-backlog.py
use semio_framework_hash::sha256_hex;
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::Settings;
use semio_framework_replica_engine_follow::Budget;
use semio_framework_replica_engine_refresh::follow::Follow;
use semio_framework_replica_engine_sets::ledger;
use semio_framework_replica_journal::{append::append_events, blob::blob_path, event::{Event, Head, Operation}, read::read_head, store::{segment_name, store_paths}};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, rc::Rc, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

fn temp(label: &str) -> PathBuf {
    let path = option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("set-backlog-{label}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn settings(who: &str, store: &Path) -> Settings {
    Settings { worktree: temp(who), store: store.to_owned(), origin: who.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill: None }
}

fn path_of(set: usize, member: usize, directories: usize) -> String { format!("s{}/set{set}/m{member}.txt", set % directories) }

fn content_of(set: usize, member: usize) -> String { format!("set {set} member {member}") }

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }

fn journal(store: &Path, fixture: &Value, age_seconds: u64) -> Vec<String> {
    let number = |key: &str| fixture[key].as_u64().unwrap() as usize;
    let (sets, members, directories, origin) = (number("sets"), number("members"), number("directories"), fixture["origin"].as_str().unwrap().to_owned());
    let base = now_ms() - age_seconds * 1000 - (sets * members) as u64;
    let (mut events, mut ids) = (Vec::new(), Vec::new());
    for set in 0..sets {
        for member in 0..members {
            let (text, index) = (content_of(set, member), (set * members + member) as u64);
            let sha = sha256_hex(text.as_bytes());
            let blob = blob_path(store, &sha).unwrap();
            fs::create_dir_all(blob.parent().unwrap()).unwrap();
            fs::write(&blob, &text).unwrap();
            events.push(Event { hlc: format!("{:013}-{:06}-{origin}", base + index, 0), path: path_of(set, member, directories), operation: Operation::Put { sha256: sha, bytes: text.len() as u64, executable: false }, base: None, kind: None });
            if member == 0 { ids.push(events.last().unwrap().hlc.clone()); }
        }
    }
    append_events(store, &origin, &events, &mut |_| {}, &|| false).unwrap();
    ids
}

fn mark(store: &Path, fixture: &Value, ids: &[String]) {
    let (members, origin) = (fixture["members"].as_u64().unwrap() as usize, fixture["origin"].as_str().unwrap());
    let segments = store_paths(store).origins.join(origin).join("segments");
    let (mut line_index, mut last) = (0usize, (0u64, 0u64));
    let mut names: Vec<_> = fs::read_dir(&segments).unwrap().map(|entry| entry.unwrap().path()).collect();
    names.sort();
    for (position, segment) in names.iter().enumerate() {
        let text = fs::read_to_string(segment).unwrap();
        let marked: String = text.lines().map(|line| { let id = &ids[line_index / members]; line_index += 1; format!("{},\"set\":{{\"id\":\"{id}\",\"size\":{members}}}}}\n", line.strip_suffix('}').unwrap()) }).collect();
        fs::write(segment, &marked).unwrap();
        last = (position as u64, marked.len() as u64);
    }
    let head = read_head(store, origin).unwrap().unwrap();
    assert_eq!(segment_name(head.segment), names[last.0 as usize].file_name().unwrap().to_string_lossy());
    fs::write(segments.parent().unwrap().join("head.json"), Head { bytes: last.1, ..head }.to_json()).unwrap();
}

#[test]
fn a_backlog_of_change_sets_drains_in_bounded_turns_and_an_aged_set_is_released_without_a_commit() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏱️set-backlog.json")).unwrap();
    let slice = Duration::from_millis(fixture["sliceMilliseconds"].as_u64().unwrap());
    let (directories, members) = (fixture["directories"].as_u64().unwrap() as usize, fixture["members"].as_u64().unwrap() as usize);
    let mut rows: Vec<(String, String)> = (0..fixture["sets"].as_u64().unwrap() as usize).flat_map(|set| (0..members).map(move |member| (path_of(set, member, directories), content_of(set, member)))).collect();
    rows.sort();
    let digest = sha256_hex(rows.iter().map(|(path, text)| format!("{path}\t{}\n", sha256_hex(text.as_bytes()))).collect::<String>().as_bytes());
    assert_eq!((rows.len() as u64, digest.as_str()), (fixture["expected"]["paths"].as_u64().unwrap(), fixture["expected"]["treeDigest"].as_str().unwrap()));
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let store = temp(&format!("store-{name}"));
        let ids = journal(&store, &fixture, case["ageSeconds"].as_u64().unwrap());
        mark(&store, &fixture, &ids);
        let mut joiner = Replica::open(settings("joiner", &store)).unwrap();
        let (mut turns, mut longest, mut idle) = (0u64, Duration::ZERO, 0u64);
        let started = Instant::now();
        loop {
            let (turn, room) = (Instant::now(), |_: u64| true);
            let followed = joiner.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(slice), stop: &|| false, room: &room }).unwrap();
            longest = longest.max(turn.elapsed());
            turns += 1;
            idle = if followed.applied == 0 && !followed.more { idle + 1 } else { 0 };
            if (joiner.queue.is_empty() && !followed.more) || idle >= 3 || turns > 400 { break; }
        }
        eprintln!("{name}: {turns} turns, longest {longest:?}, total {:?}", started.elapsed());
        assert!(joiner.queue.is_empty(), "{name}: {} paths still queued", joiner.queue.len());
        assert!(turns <= case["maxTurns"].as_u64().unwrap(), "{name}: {turns} turns");
        assert!(longest <= slice * fixture["maxTurnFactor"].as_u64().unwrap() as u32, "{name}: a turn took {longest:?}");
        let committed = ledger(&joiner.settings.worktree).iter().filter(|row| row["event"] == "set-applied").count();
        assert_eq!(committed > 0, case["committed"].as_bool().unwrap(), "{name}: {committed} sets committed");
        for (path, text) in rows.iter().step_by(37) { assert_eq!(&fs::read_to_string(joiner.settings.worktree.join(path)).unwrap(), text, "{name}: {path}"); }
        let mut found: Vec<(String, String)> = Vec::new();
        for (path, _) in &rows { found.push((path.clone(), fs::read_to_string(joiner.settings.worktree.join(path)).unwrap())); }
        assert_eq!(sha256_hex(found.iter().map(|(path, text)| format!("{path}\t{}\n", sha256_hex(text.as_bytes()))).collect::<String>().as_bytes()), digest, "{name}");
    }
}

#[test]
fn a_ready_change_set_commits_whatever_the_slice_and_the_ordinary_files_apply_in_the_same_turns() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏱️set-stall.json")).unwrap();
    let number = |key: &str| fixture[key].as_u64().unwrap() as usize;
    let (set_origin, plain_origin, members, size) = (fixture["setOrigin"].as_str().unwrap(), fixture["plainOrigin"].as_str().unwrap(), number("members"), number("memberBytes"));
    let store = temp("store-stall");
    let base = now_ms() - 5_000;
    let text_of = |member: usize| { let head = format!("member {member} "); format!("{head}{}", "z".repeat(size - head.len())) };
    let mut events = Vec::new();
    for member in 0..members {
        let (text, sha) = (text_of(member), sha256_hex(text_of(member).as_bytes()));
        let blob = blob_path(&store, &sha).unwrap();
        fs::create_dir_all(blob.parent().unwrap()).unwrap();
        fs::write(&blob, &text).unwrap();
        events.push(Event { hlc: format!("{:013}-{:06}-{set_origin}", base, member), path: format!("set/m{member}.txt"), operation: Operation::Put { sha256: sha, bytes: text.len() as u64, executable: false }, base: None, kind: None });
    }
    append_events(&store, set_origin, &events, &mut |_| {}, &|| false).unwrap();
    let id = events[0].hlc.clone();
    let segments = store_paths(&store).origins.join(set_origin).join("segments");
    let mut names: Vec<_> = fs::read_dir(&segments).unwrap().map(|entry| entry.unwrap().path()).collect();
    names.sort();
    let mut last = (0u64, 0u64);
    for (position, segment) in names.iter().enumerate() {
        let marked: String = fs::read_to_string(segment).unwrap().lines().map(|line| format!("{},\"set\":{{\"id\":\"{id}\",\"size\":{members}}}}}\n", line.strip_suffix('}').unwrap())).collect();
        fs::write(segment, &marked).unwrap();
        last = (position as u64, marked.len() as u64);
    }
    let head = read_head(&store, set_origin).unwrap().unwrap();
    fs::write(segments.parent().unwrap().join("head.json"), Head { bytes: last.1, ..head }.to_json()).unwrap();
    let plain: Vec<Event> = (0..number("plainPaths")).map(|index| { let text = format!("plain {index}"); let sha = sha256_hex(text.as_bytes()); let blob = blob_path(&store, &sha).unwrap(); fs::create_dir_all(blob.parent().unwrap()).unwrap(); fs::write(&blob, &text).unwrap(); Event { hlc: format!("{:013}-{:06}-{plain_origin}", base + 1, index), path: format!("plain/p{index}.txt"), operation: Operation::Put { sha256: sha, bytes: text.len() as u64, executable: false }, base: None, kind: None } }).collect();
    append_events(&store, plain_origin, &plain, &mut |_| {}, &|| false).unwrap();
    let mut joiner = Replica::open(settings("joiner", &store)).unwrap();
    let slice = Duration::from_millis(fixture["sliceMilliseconds"].as_u64().unwrap());
    let (mut turns, mut committed_at) = (0usize, None);
    while turns < number("maxTurns") {
        let room = |_: u64| true;
        let followed = joiner.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(slice), stop: &|| false, room: &room }).unwrap();
        turns += 1;
        if committed_at.is_none() && !ledger(&joiner.settings.worktree).is_empty() { committed_at = Some(turns); }
        if joiner.queue.is_empty() && !followed.more { break; }
    }
    assert!(committed_at.is_some_and(|turn| turn <= number("setTurns")), "the set committed at turn {committed_at:?}, not within {} turns", number("setTurns"));
    assert!(joiner.queue.is_empty(), "{} paths still queued after {turns} turns", joiner.queue.len());
    assert_eq!(ledger(&joiner.settings.worktree).iter().filter(|row| row["event"] == "set-applied").count(), 1);
    let mut rows: Vec<(String, String)> = (0..members).map(|member| (format!("set/m{member}.txt"), text_of(member))).chain((0..number("plainPaths")).map(|index| (format!("plain/p{index}.txt"), format!("plain {index}")))).collect();
    rows.sort();
    let found: Vec<(String, String)> = rows.iter().map(|(path, _)| (path.clone(), fs::read_to_string(joiner.settings.worktree.join(path)).unwrap_or_default())).collect();
    assert_eq!(found, rows);
    assert_eq!((rows.len() as u64, sha256_hex(found.iter().map(|(path, text)| format!("{path}\t{}\n", sha256_hex(text.as_bytes()))).collect::<String>().as_bytes())), (fixture["expected"]["paths"].as_u64().unwrap(), fixture["expected"]["treeDigest"].as_str().unwrap().to_owned()));
}
