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
    let scratch = root("retirement-hold-process");
    let store = Store { root: scratch.path.join("store"), platform: Platform::host() };
    let id = expand("2");
    let generation = store.root.join(name("directory")).join(&id);
    fs::create_dir_all(generation.join("holds")).unwrap();
    let holder = generation.join("holds").join("other");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "retirement::tests::hold_peer", "--nocapture", "--test-threads=1"])
        .env("SEMIO_HOLD_PEER", &holder).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let mut reader = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    while !line.contains("held") { line.clear(); assert!(std::io::BufRead::read_line(&mut reader, &mut line).unwrap() > 0); }
    let later = SystemTime::now() + Duration::from_secs(100_000);
    assert_eq!(store.retire(later, &[], |_| Ok(())).unwrap().kept, vec![(id.clone(), Reason::InUse)]);
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(store.retire(later, &[], |_| Ok(())).unwrap().removed, vec![id]);
}

#[test]
fn hold_peer() {
    let Some(path) = std::env::var_os("SEMIO_HOLD_PEER") else { return };
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).unwrap();
    file.lock_shared().unwrap();
    println!("held");
    std::io::stdout().flush().unwrap();
    std::io::stdin().read_line(&mut String::new()).unwrap();
}
