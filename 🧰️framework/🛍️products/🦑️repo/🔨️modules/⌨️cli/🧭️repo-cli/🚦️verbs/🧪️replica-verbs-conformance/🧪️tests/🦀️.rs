//! 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json` against the native verbs, the time vectors against the parser and the plan of `run`.

use semio_framework_repo_cli_replica_verbs::*;
use semio_framework_replica_conflict_verbs::{conflicts, relocate};
use semio_framework_replica_join_verbs::seed_join;
use semio_framework_replica_store_verbs::{fleet_compaction, store_operations};
use semio_framework_replica_verify_verbs::verify;
use std::path::PathBuf;
use semio_framework_replica_daemon::{Exit, Options};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn fixture() -> Value { serde_json::from_str(include_str!("../../🔁️replica-verbs/🧪️tests/🔣️.json")).expect("fixture") }

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-verbs-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn contained(expected: &Value, actual: &Value) -> bool {
    match (expected, actual) {
        (Value::Object(want), Value::Object(have)) => want.iter().all(|(key, value)| have.get(key).is_some_and(|found| contained(value, found))),
        (Value::Array(want), Value::Array(have)) => want.iter().all(|value| have.iter().any(|found| contained(value, found))),
        _ => expected == actual,
    }
}

#[test]
fn the_fixture_follows_its_schema() {
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/Fixture");
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap().validate_json(&include_str!("../../🔁️replica-verbs/🧪️tests/🔣️.json")).unwrap();
}

#[test]
fn every_case_of_the_fixture_answers_as_declared() {
    for case in fixture()["cases"].as_array().unwrap().iter().filter(|case| case["engines"].as_array().unwrap().iter().any(|engine| engine == "rust")) {
        let name = case["name"].as_str().unwrap();
        let worktree = scratch("case");
        let place = worktree.to_string_lossy().into_owned();
        for file in case["files"].as_array().unwrap() {
            let target = worktree.join(file["path"].as_str().unwrap());
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, file["text"].as_str().unwrap().replace("$worktree", &place)).unwrap();
        }
        let args: Vec<String> = case["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().replace("$worktree", &place)).collect();
        let environment = |key: &str| case["environment"][key].as_str().map(str::to_owned);
        let (mut out, mut notice) = (Vec::<String>::new(), Vec::<String>::new());
        let (mut write, mut say) = (|line: &str| out.push(line.to_owned()), |line: &str| notice.push(line.to_owned()));
        let mut context = Context { root: worktree.clone(), environment: &environment, cancelled: &|| false, write: &mut write, notice: &mut say };
        let answer = match args[0].as_str() { "confirm" => confirm::run(&mut context, &args[1..]), "undo" => undo::run(&mut context, &args[1..]), "status" => status::run(&mut context, &args[1..]), "run" => run::run(&mut context, &args[1..]), "conflicts" => conflicts::run(&mut context, &args[1..]), "snapshot" => store_operations::snapshot(&mut context, &args[1..]), "compact" => store_operations::compact(&mut context, &args[1..]), "compaction" => fleet_compaction::run(&mut context, &args[1..]), other => panic!("verb {other}") };
        let mut seen = notice.join("\n");
        let code = match answer {
            Ok(code) => { assert!(!case["thrown"].as_bool().unwrap_or(false), "{name}: must throw"); code }
            Err(message) => { assert!(case["thrown"].as_bool().unwrap_or(false), "{name}: threw {message}"); seen.push('\n'); seen.push_str(&message); case["exit"].as_i64().unwrap() as i32 }
        };
        assert_eq!(i64::from(code), case["exit"].as_i64().unwrap(), "{name}");
        for line in case["notice"].as_array().unwrap() { assert!(seen.contains(line.as_str().unwrap()), "{name}: {line} in {seen}"); }
        for want in case["out"].as_array().unwrap() {
            let found = out.iter().any(|line| match want { Value::String(text) => line.contains(text.as_str()), object => serde_json::from_str::<Value>(line).is_ok_and(|json| contained(object, &json)) });
            assert!(found, "{name}: {want} in {out:?}");
        }
        for after in case["after"].as_array().unwrap() {
            let file = worktree.join(after["path"].as_str().unwrap());
            if after["json"].is_null() { assert!(!file.exists(), "{name}: {file:?} must be absent"); continue; }
            let written: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap_or_else(|_| panic!("{name}: {file:?}"))).unwrap();
            assert!(contained(&after["json"], &written), "{name}: {written}");
        }
        let _ = fs::remove_dir_all(&worktree);
    }
}

#[test]
fn every_time_vector_reads_as_the_runtime_reads_it() {
    for row in fixture()["times"].as_array().unwrap() { assert_eq!(time::parse_time(row["text"].as_str().unwrap()), row["ms"].as_u64(), "{}", row["text"]); }
}

#[test]
fn the_status_report_follows_its_schema() {
    let worktree = scratch("status");
    fs::create_dir_all(worktree.join(".cache").join("f")).unwrap();
    fs::write(worktree.join(".cache/f/machine.json"), json!({"version": 1, "originId": "a", "groupId": "g1", "storeRoot": worktree.to_string_lossy()}).to_string()).unwrap();
    let mut lines = Vec::<String>::new();
    let mut write = |line: &str| lines.push(line.to_owned());
    let mut ignore = |_: &str| {};
    let mut context = Context { root: worktree.clone(), environment: &|_| None, cancelled: &|| false, write: &mut write, notice: &mut ignore };
    assert_eq!(status::run(&mut context, &["--json".to_owned()]).unwrap(), 0);
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/Status");
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap().validate_json(&lines[0]).unwrap();
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn run_starts_the_daemon_with_its_options_and_maps_how_it_ended() {
    let worktree = scratch("run");
    let place = worktree.to_string_lossy().into_owned();
    let arguments: Vec<String> = ["--worktree", &place, "--walk", "7", "--handover", "--language", "de"].iter().map(|word| (*word).to_owned()).collect();
    let notice = std::cell::RefCell::new(Vec::<String>::new());
    let out = std::cell::RefCell::new(Vec::<String>::new());
    let (mut write, mut say) = (|line: &str| out.borrow_mut().push(line.to_owned()), |line: &str| notice.borrow_mut().push(line.to_owned()));
    let mut context = Context { root: worktree.clone(), environment: &|_| None, cancelled: &|| false, write: &mut write, notice: &mut say };
    let asked = std::cell::RefCell::new(None);
    let outcome = |exit: Exit| { let asked = &asked; move |options: &Options, _: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)| { *asked.borrow_mut() = Some((options.walk_seconds, options.handover, options.worktree.clone())); emit(json!({"version": 1, "event": "blocked", "en": "Busy.", "de": "Belegt."})); Ok(exit) } };
    assert_eq!(run::run_with(&mut context, &arguments, &outcome(Exit::Busy)).unwrap(), 75);
    assert_eq!(run::run_with(&mut context, &arguments, &outcome(Exit::Restart)).unwrap(), 75);
    assert_eq!(*asked.borrow(), Some((Some(7), true, worktree.clone())));
    assert_eq!(run::run_with(&mut context, &arguments, &outcome(Exit::Stopped)).unwrap(), 0);
    assert_eq!(run::run_with(&mut context, &arguments, &outcome(Exit::Refused)).unwrap(), 1);
    assert_eq!(run::run_with(&mut context, &arguments, &outcome(Exit::Cancelled)).unwrap(), 130);
    assert!(notice.borrow().iter().all(|line| line == "Belegt."));
    assert!(out.borrow().iter().all(|line| line.contains("\"event\":\"blocked\"")));
    assert!(run::run_with(&mut context, &["--walk".to_owned(), "0".to_owned()], &outcome(Exit::Stopped)).is_err());
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn the_options_are_closed_per_verb() {
    assert!(parse("run", &["--json".to_owned()]).is_err());
    assert!(parse("run", &["--handover".to_owned()]).unwrap().flags.contains("--handover"));
    assert!(parse("status", &["--json".to_owned()]).unwrap().flags.contains("--json"));
    assert_eq!(parse("undo", &["--origin=a".to_owned(), "--since".to_owned(), "5".to_owned()]).unwrap().values["--origin"], "a");
    assert!(Path::new(&std::env::temp_dir()).exists());
}

fn invoke(handler: fn(&mut Context<'_>, &[String]) -> Result<i32, String>, root: &Path, args: &[&str]) -> (Result<i32, String>, Vec<String>) {
    let environment = |_: &str| None::<String>;
    let (mut out, mut notice) = (Vec::<String>::new(), Vec::<String>::new());
    let (mut write, mut say) = (|line: &str| out.push(line.to_owned()), |line: &str| notice.push(line.to_owned()));
    let mut context = Context { root: root.to_owned(), environment: &environment, cancelled: &|| false, write: &mut write, notice: &mut say };
    let words: Vec<String> = args.iter().map(|word| (*word).to_owned()).collect();
    let answer = handler(&mut context, &words);
    drop(context);
    (answer, notice)
}

#[test]
fn a_seeded_store_joins_into_an_empty_worktree_with_the_same_shared_files_and_snapshots_and_compacts() {
    let (first, second, store) = (scratch("seed-a"), scratch("seed-b"), scratch("seed-store"));
    for (path, text) in [("docs/x.txt", "alpha"), ("src/y.rs", "fn y() {}\n")] {
        let target = first.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    let (place_first, place_second, place_store) = (first.to_string_lossy().into_owned(), second.to_string_lossy().into_owned(), store.to_string_lossy().into_owned());
    let (answer, notice) = invoke(seed_join::seed, &first, &["--worktree", &place_first, "--store", &place_store, "--group", "g1", "--origin", "a1", "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert!(notice.iter().any(|line| line.starts_with("Seeded 2 files")), "{notice:?}");
    let machine: Value = serde_json::from_str(&fs::read_to_string(first.join(".cache").join("f").join("machine.json")).unwrap()).unwrap();
    assert_eq!(machine["originId"], "a1");
    assert_eq!(machine["key"].as_str().unwrap().len(), 32);
    let (answer, notice) = invoke(seed_join::join, &second, &["--worktree", &place_second, "--store", &place_store, "--group", "g1", "--origin", "b1", "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert_eq!(fs::read_to_string(second.join("docs").join("x.txt")).unwrap(), "alpha");
    assert_eq!(fs::read_to_string(second.join("src").join("y.rs")).unwrap(), "fn y() {}\n");
    let (answer, notice) = invoke(verify::run, &second, &["--worktree", &place_second, "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert!(notice.iter().any(|line| line.starts_with("No drift: 2 shared paths agree")), "{notice:?}");
    fs::write(second.join("docs").join("x.txt"), "changed").unwrap();
    fs::write(second.join("extra.txt"), "new").unwrap();
    fs::remove_file(second.join("src").join("y.rs")).unwrap();
    let (answer, notice) = invoke(verify::run, &second, &["--worktree", &place_second, "--language", "en"]);
    assert_eq!(answer.unwrap(), 1, "{notice:?}");
    for want in ["content differs: docs/x.txt", "extra locally: extra.txt", "missing locally: src/y.rs"] { assert!(notice.iter().any(|line| line.contains(want)), "{want} in {notice:?}"); }
    fs::write(second.join("docs").join("x.txt"), "alpha").unwrap();
    fs::remove_file(second.join("extra.txt")).unwrap();
    fs::write(second.join("src").join("y.rs"), "fn y() {}\n").unwrap();
    let (answer, notice) = invoke(store_operations::snapshot, &second, &["--worktree", &place_second, "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert!(notice.iter().any(|line| line.contains("Snapshot of 2 paths written")), "{notice:?}");
    let (answer, notice) = invoke(store_operations::compact, &second, &["--worktree", &place_second, "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert!(notice.iter().any(|line| line.starts_with("Compacted: 0 segments")), "{notice:?}");
}

fn put(root: &Path, path: &str, text: &str) {
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, text).unwrap();
}

fn kept(root: &Path, name: &str) -> Vec<String> {
    fn walk(directory: &Path, name: &str, found: &mut Vec<String>) {
        for item in fs::read_dir(directory).into_iter().flatten().flatten() {
            let path = item.path();
            if path.is_dir() { walk(&path, name, found); } else if item.file_name() == name { found.push(fs::read_to_string(&path).unwrap()); }
        }
    }
    let mut found = Vec::new();
    walk(&root.join(".cache").join("f").join("lost"), name, &mut found);
    found
}

#[test]
fn a_fresh_worktree_that_differs_from_the_store_joins_receive_only_and_keeps_every_local_byte_even_one_dated_in_the_future() {
    let (first, second, store) = (scratch("rebase-a"), scratch("rebase-b"), scratch("rebase-store"));
    put(&first, "a.txt", "one");
    put(&second, "a.txt", "two");
    put(&second, "c.txt", "only here");
    let future = std::time::SystemTime::now() + std::time::Duration::from_secs(30 * 86_400);
    fs::File::options().write(true).open(second.join("a.txt")).unwrap().set_modified(future).unwrap();
    let (place_first, place_second, place_store) = (first.to_string_lossy().into_owned(), second.to_string_lossy().into_owned(), store.to_string_lossy().into_owned());
    assert_eq!(invoke(seed_join::seed, &first, &["--worktree", &place_first, "--store", &place_store, "--group", "g1", "--origin", "a1", "--language", "en"]).0.unwrap(), 0);
    let (answer, notice) = invoke(seed_join::join, &second, &["--worktree", &place_second, "--store", &place_store, "--group", "g1", "--origin", "b1", "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert!(notice.iter().any(|line| line.contains("2 shared files that differ from the store") && line.contains("receive-only")), "{notice:?}");
    let marker: Value = serde_json::from_str(&fs::read_to_string(second.join(".cache").join("f").join("boot").join("rebaseline.json")).unwrap()).unwrap();
    assert!(marker["atMs"].as_u64().unwrap() > future.duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64, "the marker is stamped after the newest differing file: {marker}");
    assert_eq!(fs::read_to_string(second.join("a.txt")).unwrap(), "one");
    assert_eq!(kept(&second, "a.txt"), vec!["two".to_owned()]);
    assert_eq!(fs::read_to_string(second.join("c.txt")).unwrap(), "only here");
    assert!(fs::read_dir(store.join("v1").join("origins").join("b1")).into_iter().flatten().flatten().all(|item| !item.path().is_dir()), "the join publishes nothing");
}

#[test]
fn the_adoption_options_of_join_and_relocate_are_gone() {
    for flag in ["--adopt", "--dry-run", "--force"] { assert!(parse("join", &[flag.to_owned()]).is_err(), "join {flag}"); assert!(parse("relocate", &[flag.to_owned()]).is_err(), "relocate {flag}"); }
    assert!(parse("join", &["--sample".to_owned(), "5".to_owned()]).is_err());
}

#[test]
fn a_relocation_into_a_tree_that_differs_from_the_store_joins_it_receive_only_and_keeps_every_local_byte() {
    let (first, old, new, store) = (scratch("move-a"), scratch("move-old"), scratch("move-new"), scratch("move-store"));
    put(&first, "a.txt", "fleet");
    put(&new, "a.txt", "local");
    put(&new, "n.txt", "new here");
    let (place_first, place_old, place_new, place_store) = (first.to_string_lossy().into_owned(), old.to_string_lossy().into_owned(), new.to_string_lossy().into_owned(), store.to_string_lossy().into_owned());
    assert_eq!(invoke(seed_join::seed, &first, &["--worktree", &place_first, "--store", &place_store, "--group", "g1", "--origin", "a1", "--language", "en"]).0.unwrap(), 0);
    assert_eq!(invoke(seed_join::join, &old, &["--worktree", &place_old, "--store", &place_store, "--group", "g1", "--origin", "b1", "--language", "en"]).0.unwrap(), 0);
    for phase in ["prepare", "move"] {
        let (answer, notice) = invoke(relocate::relocate, &old, &["--worktree", &place_old, "--to", &place_new, "--phase", phase, "--language", "en"]);
        assert_eq!(answer.unwrap(), 0, "{phase}: {notice:?}");
    }
    let marker: Value = serde_json::from_str(&fs::read_to_string(new.join(".cache").join("f").join("relocate.json")).unwrap()).unwrap();
    assert_eq!(marker["step"], "joined");
    assert!(new.join(".cache").join("f").join("boot").join("rebaseline.json").exists(), "the new tree joins receive-only");
    assert_eq!(fs::read_to_string(new.join("a.txt")).unwrap(), "fleet");
    assert_eq!(kept(&new, "a.txt"), vec!["local".to_owned()]);
    assert_eq!(fs::read_to_string(new.join("n.txt")).unwrap(), "new here");
    assert_eq!(fs::read_to_string(old.join("a.txt")).unwrap(), "fleet", "the old tree is never touched");
}
