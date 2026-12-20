//! 🧪 Retirement against the neutral cases that a TypeScript oracle replays independently.

use super::*;
use super::super::tests::root;

fn expand(token: &str) -> String { token.repeat(64) }

fn set_age(path: &Path, seconds: u64, now: SystemTime) {
    let file = OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(now - Duration::from_secs(seconds)).unwrap();
}

fn fixture() -> Value { serde_json::from_str(include_str!("../../../🧫️fixtures/🧹️retirement.json")).unwrap() }

#[test]
fn retirement_matches_the_neutral_cases() {
    let now = SystemTime::now();
    for case in fixture()["cases"].as_array().unwrap() {
        let scratch = root("retirement");
        let store = Store { root: scratch.path.join("store"), platform: Platform::host() };
        let generations = store.root.join(name("directory"));
        fs::create_dir_all(&generations).unwrap();
        let mut running = Vec::new();
        for row in case["generations"].as_array().unwrap() {
            let id = expand(row["id"].as_str().unwrap());
            fs::create_dir(generations.join(&id)).unwrap();
            let receipt = generations.join(&id).join(name("receipt"));
            fs::write(&receipt, "{}").unwrap();
            set_age(&receipt, row["ageSeconds"].as_u64().unwrap(), now);
            fs::write(generations.join(&id).join("repo"), "x").unwrap();
        }
        for token in case["running"].as_array().unwrap() { running.push(generations.join(expand(token.as_str().unwrap())).join("repo")); }
        for (key, token) in case["records"].as_object().unwrap() {
            fs::write(store.root.join(name(key)), json!({"version": 1, "generation": expand(token.as_str().unwrap())}).to_string()).unwrap();
        }
        let outcome = store.retire(now, &running, |_| Ok(())).unwrap();
        let expected = &case["expect"];
        let removed: Vec<String> = expected["removed"].as_array().unwrap().iter().map(|token| expand(token.as_str().unwrap())).collect();
        assert_eq!(outcome.removed, removed, "{}", case["name"]);
        let kept: Vec<(String, String)> = outcome.kept.iter().map(|(id, reason)| (id.clone(), reason.name())).collect();
        let mut wanted: Vec<(String, String)> = expected["kept"].as_object().unwrap().iter().map(|(token, reason)| (expand(token), reason.as_str().unwrap().to_owned())).collect();
        wanted.sort();
        assert_eq!(kept, wanted, "{}", case["name"]);
        for id in &removed { assert!(!generations.join(id).exists(), "{}", case["name"]); }
        for (id, _) in &kept { assert!(generations.join(id).exists(), "{}", case["name"]); }
    }
}

#[test]
fn an_unreadable_record_retires_nothing() {
    let scratch = root("retirement-unreadable");
    let store = Store { root: scratch.path.join("store"), platform: Platform::host() };
    let old = store.root.join(name("directory")).join(expand("1"));
    fs::create_dir_all(&old).unwrap();
    fs::write(store.root.join(name("nativeDispatch")), "not json").unwrap();
    assert!(store.retire(SystemTime::now() + Duration::from_secs(100_000), &[], |_| Ok(())).is_err());
    assert!(old.exists());
}

#[test]
fn a_digestless_record_retires_nothing() {
    let scratch = root("retirement-digestless");
    let store = Store { root: scratch.path.join("store"), platform: Platform::host() };
    let old = store.root.join(name("directory")).join(expand("1"));
    fs::create_dir_all(&old).unwrap();
    fs::write(store.root.join(name("pointer")), json!({"version": 1, "generation": "short"}).to_string()).unwrap();
    assert!(store.retire(SystemTime::now() + Duration::from_secs(100_000), &[], |_| Ok(())).is_err());
    assert!(old.exists());
}

#[test]
fn the_live_process_list_names_this_test_binary() {
    let own = std::env::current_exe().unwrap().canonicalize().unwrap();
    assert!(running_executables().unwrap().iter().any(|path| path.canonicalize().is_ok_and(|resolved| resolved == own)));
}

#[cfg(target_os = "macos")]
#[test]
fn running_executables_contains_this_process_without_truncation() {
    let executable = std::env::current_exe().unwrap();
    assert_eq!(process_executable(std::process::id() as i32).unwrap(), executable);
}

#[test]
fn a_generation_a_live_process_holds_is_never_retired_and_a_dead_holder_releases_it() {
    let scratch = root("retirement-hold");
    let store = Store { root: scratch.path.join("store"), platform: Platform::host() };
    let id = expand("1");
    let generation = store.root.join(name("directory")).join(&id);
    fs::create_dir_all(&generation).unwrap();
    fs::write(generation.join("repo"), "x").unwrap();
    let later = SystemTime::now() + Duration::from_secs(100_000);
    let hold = store.hold(&id).unwrap();
    let outcome = store.retire(later, &[], |_| Ok(())).unwrap();
    assert_eq!((outcome.removed.len(), outcome.kept), (0, vec![(id.clone(), Reason::InUse)]));
    assert!(generation.join("repo").exists());
    drop(hold);
    let outcome = store.retire(later, &[], |_| Ok(())).unwrap();
    assert_eq!(outcome.removed, vec![id]);
    assert!(!generation.exists());
}

#[test]
fn a_hold_of_another_process_blocks_retirement_until_that_process_ends() {
    use std::{io::BufRead, process::{Child, Command, Stdio}, sync::mpsc};

    struct Peer(Child);
    impl Drop for Peer {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let fixture = fixture();
    let case = &fixture["sharedHold"];
    let scratch = root("retirement-hold-process");
    let store = Store { root: scratch.path.join("store"), platform: Platform::host() };
    let id = expand(case["generation"].as_str().unwrap());
    let generation = store.root.join(name("directory")).join(&id);
    fs::create_dir_all(&generation).unwrap();
    let parent = store.hold(&id).unwrap();
    let publication = store.lock_publication(File::try_lock_shared, &mut |_| Ok(())).unwrap();

    let mut peer = Peer(Command::new(std::env::current_exe().unwrap()).args(["--exact", "retirement::tests::hold_peer", "--nocapture", "--test-threads=1"])
        .env("SEMIO_INSTALL_HOLD_TEST_ROOT", &store.root).env("SEMIO_INSTALL_HOLD_TEST_GENERATION", &id)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap());
    let output = peer.0.stdout.take().unwrap();
    let (begin, ready) = mpsc::sync_channel(0);
    let read = std::thread::spawn(move || {
        let started = std::io::BufReader::new(output).lines().map_while(Result::ok).any(|line| line.contains("held"));
        let _ = begin.send(started);
    });
    let started = ready.recv_timeout(Duration::from_secs(10)) == Ok(true);
    drop(ready);
    assert!(started, "peer generation hold did not start");
    read.join().unwrap();
    drop(publication);

    let later = SystemTime::now() + Duration::from_secs(100_000);
    let markers = || fs::read_dir(hold_directory(&generation)).unwrap().map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
    let common = std::ffi::OsStr::new(case["marker"].as_str().unwrap());
    assert_eq!(markers(), [common.to_os_string()]);
    assert_eq!(store.retire(later, &[], |_| Ok(())).unwrap().kept, vec![(id.clone(), Reason::InUse)]);
    drop(parent);
    assert_eq!(markers(), [common.to_os_string()]);
    assert_eq!(store.retire(later, &[], |_| Ok(())).unwrap().kept, vec![(id.clone(), Reason::InUse)]);
    drop(peer);
    assert_eq!(store.retire(later, &[], |_| Ok(())).unwrap().removed, vec![id]);
    assert!(!generation.exists());
}

#[test]
fn hold_peer() {
    let Some(path) = std::env::var_os("SEMIO_INSTALL_HOLD_TEST_ROOT") else { return };
    let id = std::env::var("SEMIO_INSTALL_HOLD_TEST_GENERATION").unwrap();
    let store = Store::open(Path::new(&path), Platform::host()).unwrap();
    let _hold = store.hold(&id).unwrap();
    println!("held");
    std::io::stdout().flush().unwrap();
    std::io::stdin().read_line(&mut String::new()).unwrap();
}
