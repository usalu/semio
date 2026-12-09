//! 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json` against the native verbs, the time vectors against the parser and the plan of `run`.

use semio_framework_repo_cli_replica_verbs::*;
use semio_framework_replica_conflict_verbs::{conflicts, relocate};
use semio_framework_replica_join_verbs::{adopt, seed_join};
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
fn every_row_of_the_classification_table_is_decided_as_declared() {
    for row in fixture()["classes"].as_array().unwrap() {
        let decided = adopt::decide_row(row);
        assert_eq!(decided["category"], row["category"], "{}", row["name"]);
        assert_eq!(decided["reason"], row["reason"], "{}", row["name"]);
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

#[test]
fn a_join_into_a_worktree_whose_shared_files_differ_from_the_store_is_refused_and_writes_nothing() {
    let (first, second, store) = (scratch("refuse-a"), scratch("refuse-b"), scratch("refuse-store"));
    fs::write(first.join("a.txt"), "one").unwrap();
    fs::write(second.join("a.txt"), "two").unwrap();
    let (place_first, place_second, place_store) = (first.to_string_lossy().into_owned(), second.to_string_lossy().into_owned(), store.to_string_lossy().into_owned());
    assert_eq!(invoke(seed_join::seed, &first, &["--worktree", &place_first, "--store", &place_store, "--group", "g1", "--origin", "a1", "--language", "en"]).0.unwrap(), 0);
    let (answer, notice) = invoke(seed_join::join, &second, &["--worktree", &place_second, "--store", &place_store, "--group", "g1", "--origin", "b1", "--language", "en"]);
    assert_eq!(answer.unwrap(), 1);
    assert!(notice.iter().any(|line| line.contains("The worktree holds 1 shared files that differ from the store, for example a.txt")), "{notice:?}");
    assert_eq!(fs::read_to_string(second.join("a.txt")).unwrap(), "two");
}

fn put(root: &Path, path: &str, text: &str) {
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, text).unwrap();
}

fn copy_tree(from: &Path, to: &Path) {
    for item in fs::read_dir(from).unwrap().flatten() {
        let name = item.file_name();
        if name == ".cache" { continue; }
        let target = to.join(&name);
        if item.file_type().unwrap().is_dir() { fs::create_dir_all(&target).unwrap(); copy_tree(&item.path(), &target); } else { fs::copy(item.path(), target).unwrap(); }
    }
}

fn git(root: &Path, args: &[&str]) {
    let done = std::process::Command::new("git").args(args).current_dir(root).env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@example.test").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@example.test").env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").output().unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

fn adopt_report(adopter: &Path) -> Value {
    let lost = adopter.join(".cache").join("f").join("lost");
    let file = fs::read_dir(&lost).unwrap().flatten().map(|item| item.path()).find(|path| path.extension().is_some_and(|extension| extension == "json")).expect("report");
    serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}

#[test]
fn an_existing_repository_is_adopted_by_content_with_the_fleet_winning_and_every_local_byte_kept() {
    let (first, adopter, store) = (scratch("adopt-a"), scratch("adopt-b"), scratch("adopt-store"));
    for (path, text) in [("a.txt", "alpha\n"), ("b.txt", "bravo\n"), ("d.txt", "delta\n"), ("e.txt", "echo\n"), ("h.txt", "hotel\n")] { put(&first, path, text); }
    let (place_first, place_adopter, place_store) = (first.to_string_lossy().into_owned(), adopter.to_string_lossy().into_owned(), store.to_string_lossy().into_owned());
    let seeding = ["--worktree", &place_first, "--store", &place_store, "--group", "g1", "--origin", "a1", "--language", "en"];
    assert_eq!(invoke(seed_join::seed, &first, &seeding).0.unwrap(), 0);
    copy_tree(&first, &adopter);
    put(&first, "b.txt", "bravo fleet\n");
    fs::remove_file(first.join("d.txt")).unwrap();
    fs::remove_file(first.join("e.txt")).unwrap();
    put(&first, "h.txt", "hotel fleet\n");
    put(&first, "k.txt", "kilo fleet\n");
    assert_eq!(invoke(seed_join::seed, &first, &seeding).0.unwrap(), 0);
    put(&adopter, "a.txt", "alpha local\n");
    put(&adopter, "e.txt", "echo local\n");
    put(&adopter, "h.txt", "hotel local\n");
    put(&adopter, "local-only.txt", "only\n");
    let joining = ["--worktree", &place_adopter, "--store", &place_store, "--group", "g1", "--origin", "b1", "--language", "en", "--adopt"];
    let (answer, notice) = invoke(seed_join::join, &adopter, &[&joining[..], &["--dry-run"]].concat());
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    assert!(notice.iter().any(|line| line.starts_with("Dry run finished")), "{notice:?}");
    assert!(!adopter.join(".cache").join("f").join("state.ckp").exists(), "a dry run writes no state");
    let (answer, notice) = invoke(seed_join::join, &adopter, &joining);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    let read = |path: &str| fs::read_to_string(adopter.join(path)).unwrap();
    assert_eq!((read("b.txt").as_str(), read("k.txt").as_str(), read("h.txt").as_str(), read("a.txt").as_str()), ("bravo fleet\n", "kilo fleet\n", "hotel fleet\n", "alpha\n"));
    assert!(!adopter.join("d.txt").exists() && !adopter.join("e.txt").exists());
    assert_eq!(read("local-only.txt"), "only\n");
    let report = adopt_report(&adopter);
    let mut schema: Value = serde_json::from_str(include_str!("../../../../../🤝️shared-worktree/🔁️replica/🧲️adopt/🧬️schema/🔣️.json")).unwrap();
    schema["$ref"] = json!("#/definitions/Report");
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap().validate_json(&report.to_string()).unwrap();
    let lost = |relative: &str| fs::read_to_string(adopter.join(".cache").join("f").join(relative)).unwrap();
    let stale = |path: &str| report["stale"].as_array().unwrap().iter().find(|item| item["path"] == path).unwrap_or_else(|| panic!("stale {path}: {report}")).clone();
    let conflict = |path: &str| report["conflicts"].as_array().unwrap().iter().find(|item| item["path"] == path).unwrap_or_else(|| panic!("conflict {path}: {report}")).clone();
    assert_eq!(stale("b.txt")["reason"], "journal");
    assert_eq!(lost(stale("b.txt")["lost"].as_str().unwrap()), "bravo\n");
    assert_eq!(stale("d.txt")["reason"], "journal");
    assert_eq!((conflict("e.txt")["reason"].as_str().unwrap(), lost(conflict("e.txt")["lost"].as_str().unwrap())), ("deleted-by-fleet", "echo local\n".to_owned()));
    assert_eq!((conflict("h.txt")["reason"].as_str().unwrap(), lost(conflict("h.txt")["lost"].as_str().unwrap())), ("no-base", "hotel local\n".to_owned()));
    assert_eq!(conflict("a.txt")["reason"], "no-base");
    assert_eq!(report["published"], json!(["local-only.txt"]));
    assert_eq!(report["pending"], json!([]));
    assert!(adopter.join(".cache").join("f").join("lost").join(format!("adopt-{}.md", report["stamp"].as_str().unwrap())).exists());
    let (answer, notice) = invoke(verify::run, &adopter, &["--worktree", &place_adopter, "--language", "en"]);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    let (answer, notice) = invoke(seed_join::join, &adopter, &joining);
    assert_eq!(answer.unwrap(), 1, "an adopted worktree is refused: {notice:?}");
    assert!(notice.iter().any(|line| line.contains("already has local replica state")), "{notice:?}");
}

#[test]
fn a_local_edit_on_a_fleet_version_that_did_not_move_since_the_repository_base_is_published_as_an_edit() {
    if std::process::Command::new("git").arg("--version").output().is_err() { return; }
    let (first, adopter, store) = (scratch("adopt-ga"), scratch("adopt-gb"), scratch("adopt-gstore"));
    git(&first, &["init", "-q", "-b", "main"]);
    for (path, text) in [("a.txt", "alpha\n"), ("b.txt", "bravo\n")] { put(&first, path, text); }
    git(&first, &["add", "-A"]);
    git(&first, &["commit", "-q", "-m", "initial"]);
    let (place_first, place_adopter, place_store) = (first.to_string_lossy().into_owned(), adopter.to_string_lossy().into_owned(), store.to_string_lossy().into_owned());
    let seeding = ["--worktree", &place_first, "--store", &place_store, "--group", "g1", "--origin", "a1", "--language", "en"];
    assert_eq!(invoke(seed_join::seed, &first, &seeding).0.unwrap(), 0);
    copy_tree(&first, &adopter);
    put(&first, "b.txt", "bravo fleet\n");
    git(&first, &["add", "-A"]);
    git(&first, &["commit", "-q", "-m", "fleet commit"]);
    assert_eq!(invoke(seed_join::seed, &first, &seeding).0.unwrap(), 0);
    put(&adopter, "a.txt", "alpha local\n");
    git(&adopter, &["add", "-A"]);
    git(&adopter, &["commit", "-q", "-m", "local commit"]);
    let joining = ["--worktree", &place_adopter, "--store", &place_store, "--group", "g1", "--origin", "b1", "--language", "en", "--adopt"];
    let (answer, notice) = invoke(seed_join::join, &adopter, &joining);
    assert_eq!(answer.unwrap(), 0, "{notice:?}");
    let report = adopt_report(&adopter);
    assert_eq!(report["edited"], json!(["a.txt"]), "{report}");
    assert_eq!(fs::read_to_string(adopter.join("a.txt")).unwrap(), "alpha local\n");
    assert_eq!(fs::read_to_string(adopter.join("b.txt")).unwrap(), "bravo fleet\n");
    assert_eq!(report["stale"].as_array().unwrap().iter().filter(|item| item["path"] == "b.txt").count(), 1, "{report}");
    assert_eq!(report["stale"][0]["reason"], "journal");
}
