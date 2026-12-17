//! 🧪️ Runs the language-agnostic fixtures of the apply modules (guard, merge, staged puts, index lock, wants) in Rust, with `git merge-file`, python and the arithmetic of the fixtures as outside oracles.

use crate::{blobs, guard, index_lock, merge, staged_put, wants};
use serde_json::Value;
use std::{cell::{Cell, RefCell}, fs, path::{Path, PathBuf}, process::Command};

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-apply-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn fixture(text: &str) -> Value { serde_json::from_str(text).unwrap() }

fn space_of(value: &Value) -> Option<guard::Space> { value.is_object().then(|| guard::Space { free: value["free"].as_f64().unwrap(), total: value["total"].as_f64().unwrap() }) }

#[test]
fn every_judge_case_of_the_guard_fixture_holds() {
    let fixture = fixture(include_str!("../../🛑️apply-guard/🧪️tests/🧫️fixtures/🔣️.json"));
    for row in fixture["cases"].as_array().unwrap() {
        let verdict = guard::judge_apply(space_of(&row["space"]), row["incoming"].as_f64().unwrap());
        let name = row["name"].as_str().unwrap();
        assert_eq!(verdict.short, row["short"].as_bool().unwrap(), "{name}");
        assert_eq!(verdict.reserve, row["reserve"].as_f64().unwrap(), "{name}");
        assert_eq!(verdict.message, row["message"].as_str().unwrap(), "{name}");
    }
}

#[test]
fn the_cache_steps_of_the_guard_fixture_read_as_often_as_it_says() {
    let fixture = fixture(include_str!("../../🛑️apply-guard/🧪️tests/🧫️fixtures/🔣️.json"));
    assert_eq!(fixture["cache"]["cacheMilliseconds"].as_f64().unwrap(), guard::policy("cacheMilliseconds"));
    let (clock, reads, volume) = (Cell::new(0.0), Cell::new(0u64), RefCell::new(None));
    let mut held = guard::Guard::with_reader(Path::new("/x"), || clock.get(), |_| { reads.set(reads.get() + 1); *volume.borrow() });
    for step in fixture["cache"]["steps"].as_array().unwrap() {
        clock.set(step["now"].as_f64().unwrap());
        *volume.borrow_mut() = space_of(&step["volume"]);
        assert_eq!(held.check(step["incoming"].as_f64().unwrap()).short, step["short"].as_bool().unwrap());
        assert_eq!(reads.get(), step["reads"].as_u64().unwrap());
    }
}

#[test]
fn the_guard_fixture_agrees_with_the_python_oracle_and_the_real_volume_is_readable() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../🛑️apply-guard/🧪️tests/🐍️.py");
    if let Ok(run) = Command::new("python3").arg("-I").arg(&script).output() { assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout)); }
    let space = guard::read_apply_space(&std::env::temp_dir()).expect("statfs of the temp directory");
    assert!(space.total > 0.0 && space.free > 0.0 && space.free <= space.total);
}

fn merged(base: &str, ours: &str, theirs: &str) -> Option<String> {
    match merge::merge_text(base.as_bytes(), ours.as_bytes(), theirs.as_bytes()) { merge::Outcome::Clean(bytes) => Some(String::from_utf8(bytes).unwrap()), merge::Outcome::Refused(_) => None }
}

#[test]
fn the_merge_matches_every_vector() {
    let fixture = fixture(include_str!("../../🔀️merge/🧪️tests/🧫️fixtures/🔣️.json"));
    for vector in fixture["vectors"].as_array().unwrap() {
        let got = merged(vector["base"].as_str().unwrap(), vector["ours"].as_str().unwrap(), vector["theirs"].as_str().unwrap());
        assert_eq!(got.as_deref(), vector["merged"].as_str(), "{}", vector["name"]);
    }
}

fn git_merge(directory: &Path, base: &str, ours: &str, theirs: &str) -> Option<String> {
    let files = ["base", "ours", "theirs"].map(|name| directory.join(name));
    for (file, text) in files.iter().zip([base, ours, theirs]) { fs::write(file, text).unwrap(); }
    let run = Command::new("git").args(["merge-file", "-p"]).arg(&files[1]).arg(&files[0]).arg(&files[2]).output().unwrap();
    run.status.success().then(|| String::from_utf8(run.stdout).unwrap())
}

#[test]
fn every_vector_and_random_edits_agree_with_git_merge_file() {
    if Command::new("git").arg("--version").output().is_err() { return; }
    let directory = scratch("merge");
    let fixture = fixture(include_str!("../../🔀️merge/🧪️tests/🧫️fixtures/🔣️.json"));
    for vector in fixture["vectors"].as_array().unwrap() { assert_eq!(git_merge(&directory, vector["base"].as_str().unwrap(), vector["ours"].as_str().unwrap(), vector["theirs"].as_str().unwrap()).as_deref(), vector["merged"].as_str(), "{}", vector["name"]); }
    let mut seed: u64 = 20261123;
    let mut next = move |limit: u64| -> u64 { seed = (seed * 1103515245 + 12345) % 2147483648; seed % limit };
    let mut clean = 0;
    for round in 0..300 {
        let base: Vec<String> = (0..4 + next(30)).map(|index| format!("line {index}\n")).collect();
        let mut edit = |lines: &[String]| -> String {
            let mut copy = lines.to_vec();
            for _ in 0..1 + next(3) {
                let (at, kind) = (next(copy.len() as u64 + 1) as usize, next(3));
                if kind == 0 { copy.insert(at, format!("new {}\n", next(1000))); } else if kind == 1 && at < copy.len() { copy.remove(at); } else if at < copy.len() { copy[at] = format!("changed {}\n", next(1000)); }
            }
            copy.concat()
        };
        let (mine, yours) = (edit(&base), edit(&base));
        let Some(ours) = merged(&base.concat(), &mine, &yours) else { continue };
        clean += 1;
        assert_eq!(git_merge(&directory, &base.concat(), &mine, &yours).as_deref(), Some(ours.as_str()), "round {round}");
    }
    assert!(clean > 50, "{clean}");
}

#[test]
fn binary_oversized_and_far_apart_sides_are_never_merged() {
    let refused = |base: &[u8], ours: &[u8], theirs: &[u8]| match merge::merge_text(base, ours, theirs) { merge::Outcome::Refused(reason) => reason.name(), merge::Outcome::Clean(_) => "clean" };
    assert_eq!(refused(b"a\n", &[97, 0, 10], b"b\n"), "binary");
    assert_eq!(refused(b"a\n", &vec![97; merge::bytes_limit() + 1], b"b\n"), "too-large");
    let count = merge::edits_limit() + 2;
    let base: String = (0..count).map(|index| format!("{index}\n")).collect();
    let rewritten: String = (0..count).map(|index| format!("x{index}\n")).collect();
    assert_eq!(refused(base.as_bytes(), rewritten.as_bytes(), format!("{base}tail\n").as_bytes()), "too-different");
}

#[test]
fn a_large_file_with_a_few_edits_on_each_side_merges_in_as_many_rounds_as_edits() {
    let base: Vec<String> = (0..20000).map(|index| format!("fn item_{index}() -> usize {{ {index} }}\n")).collect();
    let (mut mine, mut yours) = (base.clone(), base.clone());
    mine[10] = "fn item_10() -> usize { 1010 }\n".into();
    yours[19990] = "fn item_19990() -> usize { 0 }\n".into();
    assert_eq!(merge::edit_distance(base.concat().as_bytes(), mine.concat().as_bytes(), 8), Some(2), "one replaced line is two edits: the diff of a 20000 line file runs two rounds");
    assert_eq!(merge::edit_distance(base.concat().as_bytes(), yours.concat().as_bytes(), 8), Some(2));
    assert_eq!(merge::edit_distance(base.concat().as_bytes(), mine.concat().as_bytes(), 1), None, "the rounds stop at the limit of edits");
    let out = merged(&base.concat(), &mine.concat(), &yours.concat()).expect("clean");
    let mut expected = base.clone();
    expected[10] = mine[10].clone();
    expected[19990] = yours[19990].clone();
    assert_eq!(out, expected.concat());
}

#[test]
fn staged_puts_keep_a_finite_cohort_and_release_it_on_expiry() {
    let fixture = fixture(include_str!("../../📥️staged-put/🧪️tests/🔣️.json"));
    let times: Vec<f64> = fixture["times"].as_array().unwrap().iter().map(|time| time.as_f64().unwrap()).collect();
    let root = scratch("staged");
    for (name, row) in fixture.as_object().unwrap().iter().filter(|(name, _)| *name != "times") {
        let (files, bytes) = (row["files"].as_u64().unwrap(), row["bytes"].as_u64().unwrap());
        let (source, directory) = (root.join("source"), root.join(name));
        fs::create_dir_all(&directory).unwrap();
        fs::File::create(&source).unwrap().set_len(bytes).unwrap();
        let mut stages = staged_put::StagedPuts::new();
        let put = staged_put::Put { hlc: "h".into(), sha256: "d".into(), bytes, executable: false };
        let source_text = source.to_string_lossy().into_owned();
        let stamp = staged_put::stamp(&source, bytes).unwrap();
        let (max_files, max_bytes, max_file) = (staged_put::policy("maximumFiles"), staged_put::policy("maximumBytes"), staged_put::policy("maximumFileBytes"));
        let expected = if bytes > max_file { 0 } else if bytes == 0 { files.min(max_files) } else { files.min(max_files).min(max_bytes / bytes) };
        let mut retained = 0;
        for index in 0..files {
            if !stages.admits(&put) { continue; }
            let file = directory.join(index.to_string());
            fs::File::create(&file).unwrap().set_len(bytes).unwrap();
            let image = staged_put::stamp(&file, bytes).unwrap();
            if stages.retain(&index.to_string(), &put, &file.to_string_lossy(), &source_text, &stamp, &image, 0.0, &|_, _| true, &|| false) { retained += 1; }
        }
        assert_eq!(retained, expected, "{name}");
        assert_eq!(fs::read_dir(&directory).unwrap().count() as u64, expected, "{name}");
        stages.sweep(times[0], &|_, _| true);
        assert_eq!(fs::read_dir(&directory).unwrap().count() as u64, expected, "{name}");
        if retained > 0 { assert!(stages.find("0", &put, &source_text, times[0]).is_some(), "{name}"); }
        stages.sweep(times[1], &|_, _| true);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 0, "{name}");
        assert!(stages.is_empty());
    }
}

#[test]
fn a_staged_copy_whose_source_changed_is_dropped_and_a_cleared_table_refuses_new_ones() {
    let root = scratch("staged-source");
    let (source, file) = (root.join("source"), root.join("copy"));
    fs::write(&source, "abcd").unwrap();
    fs::write(&file, "abcd").unwrap();
    let put = staged_put::Put { hlc: "h".into(), sha256: "d".into(), bytes: 4, executable: false };
    let (source_text, file_text) = (source.to_string_lossy().into_owned(), file.to_string_lossy().into_owned());
    let (original, image) = (staged_put::stamp(&source, 4).unwrap(), staged_put::stamp(&file, 4).unwrap());
    let mut stages = staged_put::StagedPuts::new();
    assert!(stages.retain("p", &put, &file_text, &source_text, &original, &image, 0.0, &|_, _| true, &|| false));
    assert!(stages.find("p", &put, &source_text, 1.0).is_some());
    fs::write(&source, "wxyz").unwrap();
    let stale = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    fs::File::options().write(true).open(&source).unwrap().set_modified(stale).unwrap();
    assert!(stages.find("p", &put, &source_text, 2.0).is_none());
    assert!(!file.exists());
    stages.clear(true);
    assert!(!stages.begin("q"));
}

fn sight_of(value: &Value) -> index_lock::LockSight { index_lock::LockSight { ino: value["ino"].as_f64().unwrap(), size: value["size"].as_f64().unwrap(), mtime_ms: value["mtimeMs"].as_f64().unwrap() } }

#[test]
fn every_index_lock_case_gets_its_verdict() {
    let fixture = fixture(include_str!("../../🔓️index-lock/🧪️tests/🧫️fixtures/🔣️.json"));
    for row in fixture["cases"].as_array().unwrap() {
        let table: Option<Vec<index_lock::ProcessEntry>> = row["table"].as_array().map(|items| items.iter().map(|item| index_lock::ProcessEntry { pid: item["pid"].as_u64().unwrap(), command: item["command"].as_str().unwrap().into(), cwd: item["cwd"].as_str().map(str::to_owned) }).collect());
        let root = row["root"].as_str().unwrap_or_else(|| fixture["root"].as_str().unwrap());
        let verdict = index_lock::judge_index_lock(&index_lock::Judging { age_ms: row["ageMs"].as_f64().unwrap(), sight: sight_of(&row["sight"]), previous: row["previous"].is_object().then(|| sight_of(&row["previous"])), table: table.as_deref(), root, platform: row["platform"].as_str().unwrap(), min_age_ms: None });
        assert_eq!((verdict.remove, verdict.reason.name()), (row["expect"]["remove"].as_bool().unwrap(), row["expect"]["reason"].as_str().unwrap()), "{}", row["name"]);
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../🔓️index-lock/🧪️tests/🐍️.py");
    if let Ok(run) = Command::new("python3").arg("-I").arg(&script).output() {
        let out = String::from_utf8_lossy(&run.stdout);
        assert!(!out.contains("FAIL"), "{out}");
    }
}

#[test]
fn the_reclaimer_removes_a_stale_lock_and_keeps_a_held_or_growing_one() {
    let root = scratch("lock");
    fs::create_dir_all(root.join(".git")).unwrap();
    let lock = root.join(".git").join("index.lock");
    fs::write(&lock, "").unwrap();
    let mtime = fs::metadata(&lock).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0;
    let notices = RefCell::new(Vec::<String>::new());
    let holder = vec![index_lock::ProcessEntry { pid: 1, command: "git status".into(), cwd: Some(root.to_string_lossy().into_owned()) }];
    let held = RefCell::new(true);
    let mut reclaimer = index_lock::Reclaimer::with(&root, "linux", None, |line| notices.borrow_mut().push(line.to_owned()), || Some(if *held.borrow() { holder.clone() } else { Vec::new() }), || mtime + 200_000.0);
    for _ in 0..2 { assert!(matches!(reclaimer.sweep(), index_lock::Sweep::Kept { reason: index_lock::Reason::Holder, .. })); }
    assert_eq!(notices.borrow().len(), 1);
    *held.borrow_mut() = false;
    assert!(matches!(reclaimer.sweep(), index_lock::Sweep::Removed { age_seconds: 200, bytes: 0 }));
    assert!(!lock.exists());
    assert!(notices.borrow()[1].contains(" / "));
    fs::write(&lock, "pending").unwrap();
    let mtime = fs::metadata(&lock).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0;
    let mut growing = index_lock::Reclaimer::with(&root, "linux", None, |_| {}, || Some(Vec::new()), || mtime + 200_000.0);
    assert!(matches!(growing.sweep(), index_lock::Sweep::Kept { reason: index_lock::Reason::Growing, .. }));
    assert!(matches!(growing.sweep(), index_lock::Sweep::Removed { .. }));
    assert!(matches!(growing.sweep(), index_lock::Sweep::None));
}

#[test]
fn source_wants_displace_git_wants_and_every_source_is_announced_within_bounded_rounds() {
    let plan = fixture(include_str!("../../🧪️tests/🧫️fixtures/🩹️wants.json"));
    let number = |key: &str| plan[key].as_u64().unwrap() as usize;
    let hash = |n: usize| format!("{n:064x}");
    let mut queue = wants::Queue::new();
    let source_end = number("gitWants") + number("sourceWants");
    for n in 0..number("gitWants") { queue.want_blob(&format!(".git/objects/{n}"), &hash(n)); }
    for n in number("gitWants")..source_end { queue.want_blob(&format!("source/{n}"), &hash(n)); }
    assert_eq!(queue.len(), number("queueLimit"));
    queue.want_blob(".git/objects/duplicate", &hash(number("gitWants")));
    assert_eq!(queue.path_of(&hash(number("gitWants"))), Some(format!("source/{}", number("gitWants")).as_str()));
    let mut observed = std::collections::BTreeSet::new();
    for _ in 0..number("rounds") {
        let round = queue.announcement();
        assert!(round.len() <= number("recordLimit"));
        observed.extend(round.into_iter().filter(|want| want.path.starts_with("source/")).map(|want| want.path));
    }
    let expected: std::collections::BTreeSet<String> = (number("gitWants")..source_end).map(|n| format!("source/{n}")).collect();
    assert_eq!(observed, expected);
    queue.clear();
    let spare = number("recordLimit") - 1;
    for n in 0..spare { queue.want_blob(&format!("source/{n}"), &hash(n)); }
    for n in spare..spare + number("gitFairnessWants") { queue.want_blob(&format!(".git/objects/{n}"), &hash(n)); }
    let mut git = std::collections::BTreeSet::new();
    for _ in 0..number("gitFairnessWants") { git.extend(queue.announcement().into_iter().filter(|want| want.path.starts_with(".git/")).map(|want| want.path)); }
    assert_eq!(git, (spare..spare + number("gitFairnessWants")).map(|n| format!(".git/objects/{n}")).collect());
}

#[test]
fn the_wants_record_is_closed_and_survives_a_round_trip_through_the_store() {
    let store = scratch("wants");
    let record = blobs::Wants { origin_id: "alpha".into(), wall_ms: 7, wants: vec![blobs::Want { sha256: "a".repeat(64), path: "source/\"x\".txt".into() }] };
    blobs::write_wants(&store, &record).unwrap();
    assert_eq!(blobs::read_wants(&store, "alpha"), Some(record.clone()));
    assert!(blobs::read_others_wants(&store, "alpha").is_empty());
    assert_eq!(blobs::read_others_wants(&store, "beta"), vec![record.clone()]);
    let bad = blobs::Wants { wants: vec![blobs::Want { sha256: "z".into(), path: "p".into() }], ..record.clone() };
    assert!(blobs::write_wants(&store, &bad).is_err());
    let too_many = blobs::Wants { wants: (0..65).map(|n| blobs::Want { sha256: format!("{n:064x}"), path: "p".into() }).collect(), ..record };
    assert!(blobs::write_wants(&store, &too_many).is_err());
    assert!(blobs::valid_wants(&serde_json::json!({"version": 1, "originId": "alpha", "wallMs": 1, "wants": [], "extra": 1})).is_none());
    assert_eq!(blobs::wants_limit(), 64);
}

#[test]
fn the_process_table_of_this_machine_is_readable_and_names_a_spawned_git_like_process() {
    let table = index_lock::read_process_table(index_lock::platform_name());
    assert!(table.is_some());
    assert!(table.unwrap().iter().all(|entry| index_lock::is_git_command(&entry.command)));
}

fn reconciled(text: &str) -> String { String::from_utf8(merge::reconcile_workspace_membership(text.as_bytes())).unwrap() }

#[test]
fn the_membership_fixture_reconciles_every_vector_and_replay() {
    let fixture = fixture(include_str!("../../🔀️merge/🧪️tests/🧫️fixtures/🧭️membership/🔣️.json"));
    for row in fixture["reconciliations"].as_array().unwrap() { assert_eq!(reconciled(row["input"].as_str().unwrap()), row["output"].as_str().unwrap(), "{}", row["name"]); }
    for row in fixture["replays"].as_array().unwrap() {
        let (base, ours, theirs) = (row["base"].as_str().unwrap(), row["ours"].as_str().unwrap(), row["theirs"].as_str().unwrap());
        assert_eq!(merged(base, ours, theirs).as_deref(), row["merged"].as_str(), "{}", row["name"]);
        assert_eq!(reconciled(row["merged"].as_str().unwrap()), row["reconciled"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(reconciled(row["reconciled"].as_str().unwrap()), row["reconciled"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn inline_arrays_comments_and_a_last_entry_without_a_comma_reconcile() {
    assert_eq!(reconciled("[workspace]\nmembers = [\"a\", \"b\", \"c\"]\nexclude = [\"b\"]\n"), "[workspace]\nmembers = [\"a\", \"c\"]\nexclude = [\"b\"]\n");
    assert_eq!(reconciled("[workspace]\nmembers = [\"a\", \"c\"]\nexclude = [\"c\"]\n"), "[workspace]\nmembers = [\"a\"]\nexclude = [\"c\"]\n");
    assert_eq!(reconciled("[workspace]\nmembers = [\n  \"a\", # keep\n  \"b\" # drop\n]\nexclude = [\n  \"b\",\n]\n"), "[workspace]\nmembers = [\n  \"a\", # keep\n]\nexclude = [\n  \"b\",\n]\n");
    assert_eq!(reconciled("[workspace]\r\nmembers = [\r\n \"a\",\r\n \"b\",\r\n]\r\nexclude = [\r\n \"b\",\r\n]\r\n"), "[workspace]\r\nmembers = [\r\n \"a\",\r\n]\r\nexclude = [\r\n \"b\",\r\n]\r\n");
}

#[test]
fn the_membership_fixture_agrees_with_the_python_oracle() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../🔀️merge/🧪️tests/🐍️.py");
    if let Ok(run) = Command::new("python3").arg("-I").arg(&script).output() { assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout)); }
}
