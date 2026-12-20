//! 🔬 Concurrent stale callers of one machine install once and all observe that install's result; a failed install waits for a changed source snapshot.
use super::{compile_errors, flux_cause, flux_number, flux_text, refusal, Presence, compile_error_files, held, holder, last, proven, recent_edit, single_flight, snapshot, judge_holder, parse_cpu_time, subtree, subtree_cpu, tree_waits, HolderState, Progress};
use super::super::Outcome;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-flight-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn call(directory: &Path, snapshot: &str, installs: &AtomicUsize, result: Result<(), &str>) -> Outcome {
    let target = PathBuf::from("/store/g/new/repo");
    single_flight(directory, &|| Some(snapshot.to_owned()), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| false, &|| target.clone(), &|seconds| format!("timed out {seconds}"), &|_| Presence::Alive, &mut |_| {},
        &mut |_| { installs.fetch_add(1, Ordering::SeqCst); std::thread::sleep(Duration::from_millis(400)); match result { Ok(()) => Outcome::Installed(PathBuf::from("/store/g/new/repo")), Err(output) => Outcome::Failed(output.to_owned()) } })
}

fn together(directory: &Path, snapshot: &str, installs: &AtomicUsize, result: Result<(), &'static str>, callers: usize) -> Vec<Outcome> {
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..callers).map(|_| scope.spawn(|| call(directory, snapshot, installs, result))).collect();
        all.into_iter().map(|handle| handle.join().unwrap()).collect()
    })
}

#[test]
fn many_concurrent_stale_callers_run_exactly_one_install_and_all_observe_its_success() {
    let directory = scratch("ok");
    let installs = AtomicUsize::new(0);
    let outcomes = together(&directory, "s1", &installs, Ok(()), 12);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert!(outcomes.iter().all(|outcome| *outcome == Outcome::Installed(PathBuf::from("/store/g/new/repo"))));
}

#[test]
fn a_failed_install_is_observed_by_every_caller_and_not_retried_while_the_snapshot_is_unchanged() {
    let directory = scratch("failed");
    let installs = AtomicUsize::new(0);
    let outcomes = together(&directory, "s1", &installs, Err("crate size gate"), 8);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert!(outcomes.iter().all(|outcome| *outcome == Outcome::Failed("crate size gate".to_owned())));
    assert_eq!(call(&directory, "s1", &installs, Ok(())), Outcome::Failed("crate size gate".to_owned()));
    assert_eq!(installs.load(Ordering::SeqCst), 1, "the next caller on the same snapshot does not install");
    assert_eq!(call(&directory, "s2", &installs, Ok(())), Outcome::Installed(PathBuf::from("/store/g/new/repo")));
    assert_eq!(installs.load(Ordering::SeqCst), 2, "a changed snapshot installs again");
}

#[test]
fn a_waiter_on_newer_sources_runs_its_own_install_after_the_holder_failed_on_older_ones() {
    let directory = scratch("newer");
    let installs = AtomicUsize::new(0);
    let target = PathBuf::from("/store/g/new/repo");
    let (older, newer) = std::thread::scope(|scope| {
        let first = scope.spawn(|| call(&directory, "old", &installs, Err("background failed")));
        std::thread::sleep(Duration::from_millis(100));
        let second = scope.spawn(|| call(&directory, "new", &installs, Ok(())));
        (first.join().unwrap(), second.join().unwrap())
    });
    assert_eq!(older, Outcome::Failed("background failed".to_owned()));
    assert_eq!(newer, Outcome::Installed(target));
    assert_eq!(installs.load(Ordering::SeqCst), 2, "the failure of the older snapshot is not inherited");
}

#[test]
fn a_waiter_follows_a_generation_that_another_process_activated_and_a_cancelled_waiter_leaves() {
    let directory = scratch("waiter");
    let holder = super::open(&directory).unwrap();
    holder.try_lock().unwrap();
    let target = PathBuf::from("/store/g/other/repo");
    let moved = single_flight(&directory, &|| panic!("a waiter never snapshots"), &Some("g1".to_owned()), &|| Some("g2".to_owned()), &|| false, &|| target.clone(), &|_| String::new(), &|_| Presence::Alive, &mut |_| {}, &mut |_| panic!("a waiter never installs"));
    assert_eq!(moved, Outcome::Installed(target.clone()));
    let left = single_flight(&directory, &|| panic!("a cancelled waiter never snapshots"), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| true, &|| target.clone(), &|_| String::new(), &|_| Presence::Alive, &mut |_| {}, &mut |_| panic!("a waiter never installs"));
    assert_eq!(left, Outcome::Cancelled);
}

#[test]
fn only_the_live_install_owner_plans_and_cancellation_does_not_settle_the_flight() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("planning.json")).unwrap();
    for row in vectors.as_array().unwrap() {
        let directory = scratch(row["case"].as_str().unwrap());
        let foreign = if row["held"] == true {
            let file = super::open(&directory).unwrap();
            file.try_lock().unwrap();
            Some(file)
        } else { None };
        if row["settled"] == true {
            super::write_record(&directory, &super::Record { snapshot: "settled".to_owned(), ok: true, at_ms: super::now_ms() + 60_000, output: String::new() });
        }
        let snapshots = std::cell::Cell::new(0);
        let installs = std::cell::Cell::new(0);
        let snapshot = || {
            snapshots.set(snapshots.get() + 1);
            assert!(held(&directory));
            assert_eq!(holder(&directory).unwrap().pid, u64::from(std::process::id()));
            (row["cancel"] != "snapshot").then(|| "sources".to_owned())
        };
        let baseline = Some("g1".to_owned());
        let active = || Some(if foreign.is_some() { "g2" } else { "g1" }.to_owned());
        let cancelled = || row["cancel"] == "before";
        let target = || PathBuf::from("installed-repo");
        let outcome = single_flight(&directory, &snapshot, &baseline, &active, &cancelled, &target, &|_| String::new(), &|_| Presence::Alive, &mut |_| {},
            &mut |_| { installs.set(installs.get() + 1); Outcome::Installed(target()) });
        assert_eq!(Some(snapshots.get()), row["snapshots"].as_u64());
        assert_eq!(Some(installs.get()), row["installs"].as_u64());
        if row["outcome"] == "cancelled" {
            assert_eq!(outcome, Outcome::Cancelled);
            assert!(last(&directory).is_none());
            assert!(holder(&directory).is_none());
        } else {
            assert_eq!(outcome, Outcome::Installed(target()));
        }
        drop(foreign);
        std::fs::remove_dir_all(&directory).unwrap();
    }
}

#[test]
fn directory_entries_also_consume_the_snapshot_budget() {
    let root = scratch("snapshot-directory-budget");
    std::fs::create_dir(root.join("a")).unwrap();
    std::fs::create_dir(root.join("b")).unwrap();
    let mut budget = super::Discovery { entries: 2, ..super::Discovery::new() };
    assert_eq!(super::snapshot_with_budget(&root, 1, &mut budget, &|| false).as_deref(), Some("unbounded:1"));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_snapshot_follows_the_sources_and_ignores_build_output() {
    let root = scratch("snapshot");
    for (path, body) in [("a/one.rs", "1"), ("target/debug/out", "x"), (".git/HEAD", "h"), ("node_modules/m/x", "m")] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, body).unwrap();
    }
    let before = snapshot(&root, 1, &|| false);
    std::fs::write(root.join("target/debug/out"), "changed output").unwrap();
    std::fs::write(root.join(".git/HEAD"), "changed head").unwrap();
    assert_eq!(snapshot(&root, 2, &|| false), before);
    std::fs::write(root.join("a/one.rs"), "12").unwrap();
    assert_ne!(snapshot(&root, 3, &|| false), before);
}

#[test]
fn the_snapshot_skip_lists_equal_the_scheduler_policy_they_mirror() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../../🗓️scheduler/🧬️schema/🔣️.json")).unwrap();
    let mine = &super::POLICY;
    let scheduler = serde_json::to_value(&schema).unwrap();
    let skips = find(&scheduler, "fingerprintSkips").unwrap();
    assert_eq!(&mine["snapshotSkips"], skips);
    assert_eq!(&mine["snapshotSkipPrefixes"], find(&scheduler, "fingerprintSkipPrefixes").unwrap());
    assert_eq!(&mine["snapshotMaximumEntries"], find(&scheduler, "fingerprintEntries").unwrap());
}

fn find<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    match value {
        serde_json::Value::Object(map) => map.get(key).filter(|found| found.is_array() || found.is_number()).or_else(|| map.values().find_map(|inner| find(inner, key))),
        serde_json::Value::Array(rows) => rows.iter().find_map(|inner| find(inner, key)),
        _ => None,
    }
}

fn fly(directory: &Path, check: &mut dyn FnMut(&str)) -> Outcome {
    let target = PathBuf::from("/store/g/new/repo");
    single_flight(directory, &|| Some("s".to_owned()), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| false, &|| target.clone(), &|seconds| format!("timed out {seconds}"), &|_| Presence::Alive, &mut |_| {},
        &mut |nonce| { check(nonce); Outcome::Installed(PathBuf::from("/store/g/new/repo")) })
}

#[test]
fn the_real_child_of_the_live_holder_is_exempt() {
    let directory = scratch("proof-child");
    fly(&directory, &mut |nonce| {
        let record = holder(&directory).expect("the holder writes its pid and nonce while it holds the lock");
        assert_eq!(record.pid, u64::from(std::process::id()));
        assert_eq!(record.nonce, nonce);
        assert!(proven(&directory, nonce, &|pid| pid == record.pid), "the child descends from the holder and carries its nonce");
    });
}

#[test]
fn a_sibling_with_a_copied_marker_queues() {
    let directory = scratch("proof-sibling");
    fly(&directory, &mut |nonce| assert!(!proven(&directory, nonce, &|_| false), "the copied nonce is right but the holder is no ancestor of the sibling"));
}

#[test]
fn a_marker_inherited_from_a_dead_holder_queues() {
    let directory = scratch("proof-dead");
    let mut kept = String::new();
    fly(&directory, &mut |nonce| kept = nonce.to_owned());
    assert!(holder(&directory).is_none(), "a finished holder leaves no record");
    assert!(!proven(&directory, &kept, &|_| true), "even an ancestor claim cannot revive a marker without a live holder");
}

#[test]
fn a_wrong_nonce_of_the_live_holder_queues() {
    let directory = scratch("proof-wrong");
    fly(&directory, &mut |_| assert!(!proven(&directory, "forged", &|_| true)));
}

#[test]
fn the_flight_is_held_only_while_a_caller_installs_and_the_last_record_names_its_snapshot() {
    let directory = scratch("held");
    assert!(!held(&directory) && last(&directory).is_none());
    let installs = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let flight = scope.spawn(|| call(&directory, "s1", &installs, Err("boom")));
        std::thread::sleep(Duration::from_millis(150));
        assert!(held(&directory), "the lock is held while the install runs");
        flight.join().unwrap();
    });
    assert!(!held(&directory));
    let record = last(&directory).expect("a record");
    assert_eq!((record.snapshot.as_str(), record.ok), ("s1", false));
}

#[test]
fn a_closure_edited_within_the_window_is_not_quiet_until_the_edit_ages_out_and_build_output_never_counts() {
    let root = scratch("quiet");
    let file = root.join("source.rs");
    std::fs::write(&file, "fn main() {}").unwrap();
    std::fs::create_dir_all(root.join("target")).unwrap();
    std::fs::write(root.join("target").join("fresh.o"), "x").unwrap();
    let scopes = vec![root.clone()];
    let now = super::now_ms();
    assert_eq!(recent_edit(&scopes, now, 180_000, &|| false), Some(file.clone()));
    assert_eq!(recent_edit(&scopes, now + 181_000, 180_000, &|| false), None);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(recent_edit(&scopes, now, 180_000, &|| false), None, "build output is skipped");
    let outside = scratch("quiet-outside");
    std::fs::write(outside.join("other.rs"), "x").unwrap();
    assert_eq!(recent_edit(&scopes, now, 180_000, &|| false), None, "an edit outside the scopes does not matter");
}

#[test]
fn the_closure_follows_path_dependencies_to_their_module_directories() {
    let root = scratch("closure");
    let (cli, dependency) = (root.join("cli").join("📦️packages").join("rust"), root.join("dep").join("📦️packages").join("rust"));
    std::fs::create_dir_all(&cli).unwrap();
    std::fs::create_dir_all(&dependency).unwrap();
    std::fs::write(dependency.join("Cargo.toml"), "[package]\nname = \"dep\"\n").unwrap();
    std::fs::write(cli.join("Cargo.toml"), "[dependencies]\ndep = { path = \"../../../dep/📦️packages/rust\" }\n").unwrap();
    let scopes = super::closure_of(&cli.join("Cargo.toml"), &mut super::Discovery::new(), &|| false).unwrap();
    let names: Vec<String> = scopes.iter().map(|path| path.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert!(names.contains(&"cli".to_owned()) && names.contains(&"dep".to_owned()), "{names:?}");
}

#[test]
fn compile_errors_name_their_files_and_ignore_the_summary_and_warnings() {
    let output = "warning: unused\n  --> a/warn.rs:1:1\nerror[E0425]: cannot find value\n  --> b/one.rs:206:35\n   |\nerror[E0061]: arguments\n --> c/two.rs:2:1\nerror[E0425]: again\n  --> b/one.rs:9:9\nerror: could not compile `x`\n";
    assert_eq!(compile_error_files(output), vec!["b/one.rs".to_owned(), "c/two.rs".to_owned()]);
}

/// Replays the incident of run 20261212T201846064Z-32285-r36t0m: after "published to the fleet" the tree held a 0 % bun and an idle growth holder while heartbeats were printed every few seconds; the CPU of the tree stood still.
fn replay(samples: &[(u64, u64)], step: u64) -> Progress {
    let mut progress = Progress::begin(samples[0].0, samples[0].1);
    for (now, cpu) in &samples[1..] { progress = progress.observe(*now, *cpu, step); }
    progress
}

#[test]
fn heartbeats_are_not_progress_but_a_running_compiler_is() {
    let (stall, step) = (300u64, 2000u64);
    let idle: Vec<(u64, u64)> = (0..=240).map(|tick| (tick * 5_000, 612_000 + tick)).collect();
    let stuck = replay(&idle, step);
    assert_eq!(stuck.since_ms, 0);
    assert!(stuck.stalled(1_200_000, stall));
    assert!(!stuck.stalled(299_999, stall));
    let linking: Vec<(u64, u64)> = (0..=240).map(|tick| (tick * 5_000, 612_000 + tick * 4_000)).collect();
    let working = replay(&linking, step);
    assert_eq!(working.since_ms, 1_200_000);
    assert!(!working.stalled(1_200_000 + 299_000, stall));
    let paused: Vec<(u64, u64)> = (0..=100).map(|tick| (tick * 5_000, if tick < 40 { 612_000 + tick * 4_000 } else { 612_000 + 40 * 4_000 + tick })).collect();
    assert!(replay(&paused, step).stalled(500_000, stall));
}

#[test]
fn only_a_fresh_record_without_progress_names_the_holder_and_a_queued_one_is_not_called_stuck() {
    let stuck = Progress { since_ms: 0, cpu_ms: 1 };
    assert_eq!(judge_holder(Some((stuck, 400_000, false)), 400_000, 300, 5), HolderState::Stalled);
    assert_eq!(judge_holder(Some((stuck, 390_000, false)), 400_000, 300, 5), HolderState::Stalled);
    assert_eq!(judge_holder(Some((stuck, 100_000, false)), 400_000, 300, 5), HolderState::Quiet);
    assert_eq!(judge_holder(Some((Progress { since_ms: 200_000, cpu_ms: 1 }, 400_000, false)), 400_000, 300, 5), HolderState::Quiet);
    assert_eq!(judge_holder(None, 400_000, 300, 5), HolderState::Quiet);
    assert_eq!(judge_holder(Some((stuck, 400_000, true)), 400_000, 300, 5), HolderState::Queued);
    assert_eq!(judge_holder(Some((stuck, 100_000, true)), 400_000, 300, 5), HolderState::Quiet);
}

#[test]
fn an_install_whose_tree_stands_in_the_capacity_queue_waits_for_capacity() {
    let rows = [(1, 0, 0), (10, 1, 0), (11, 10, 0), (12, 11, 0), (20, 1, 0)];
    let tree = subtree(&rows, 10);
    assert_eq!(tree, vec![10, 11, 12]);
    assert!(tree_waits(&[12], &tree));
    assert!(tree_waits(&[99, 11], &tree));
    assert!(!tree_waits(&[20, 1], &tree));
    assert!(!tree_waits(&[], &tree));
}

#[test]
fn the_cpu_of_a_process_tree_counts_its_descendants_only() {
    let rows = [(1, 0, 100), (10, 1, 5_000), (11, 10, 7_000), (12, 11, 300), (20, 1, 9_999), (13, 12, 1)];
    assert_eq!(subtree_cpu(&rows, 10), 5_000 + 7_000 + 300 + 1);
    assert_eq!(subtree_cpu(&rows, 20), 9_999);
    assert_eq!(subtree_cpu(&rows, 99), 0);
    assert_eq!(parse_cpu_time("0:05.44"), Some(5_440));
    assert_eq!(parse_cpu_time("10:12.35"), Some(612_350));
    assert_eq!(parse_cpu_time("01:35:44"), Some(5_744_000));
    assert_eq!(parse_cpu_time("2-00:00:01"), Some(172_801_000));
    assert_eq!(parse_cpu_time("x"), None);
}

#[test]
fn the_refusal_cases_of_the_vectors_name_the_holder_or_keep_waiting() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
    for case in vector["refusalCases"].as_array().unwrap() {
        let holder = case["holder"].as_u64().map(|pid| super::Holder { pid, nonce: "n".to_owned() });
        let presence = match case["presence"].as_str().unwrap() { "ancestor" => Presence::Ancestor, "gone" => Presence::Gone, _ => Presence::Alive };
        let progress = case["idleSeconds"].as_u64().map(|idle| (Progress { since_ms: 10_000_000 - idle * 1000, cpu_ms: 1 }, 10_000_000, case["queued"].as_bool().unwrap_or(false)));
        let said = refusal(holder, &|_| presence, progress, 10_000_000);
        match case["refuses"].as_str() {
            None => assert!(said.is_none(), "{}", case["name"]),
            Some(kind) => {
                let said = said.unwrap_or_else(|| panic!("{}", case["name"]));
                assert!(said.contains(&format!("process {}", case["holder"])) && said.contains(" / "), "{}: typed, bilingual, names the holder", case["name"]);
                assert!(said.contains(kind), "{}: {said}", case["name"]);
            }
        }
    }
}

#[test]
fn a_waiter_that_is_a_descendant_of_the_holder_is_refused_at_once_instead_of_waiting() {
    let directory = scratch("ancestor");
    fly(&directory, &mut |_| {
        let target = PathBuf::from("/store/g/other/repo");
        let said = single_flight(&directory, &|| panic!("a refused waiter never snapshots"), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| false, &|| target.clone(), &|_| String::new(), &|_| Presence::Ancestor, &mut |_| {}, &mut |_| panic!("a refused waiter never installs"));
        let Outcome::Refused(text) = said else { panic!("{said:?}") };
        assert!(text.contains(&format!("process {}", std::process::id())));
    });
}

#[test]
fn the_flight_is_released_and_its_record_cleared_even_when_the_install_panics() {
    let directory = scratch("panic");
    let crashed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fly(&directory, &mut |_| panic!("the install crashed"))));
    assert!(crashed.is_err());
    assert!(!held(&directory), "the lock is free after the crash");
    assert!(holder(&directory).is_none(), "the holder record is cleared after the crash");
}

fn aged(path: &Path, age_ms: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
    std::fs::File::options().write(true).open(path).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_millis(age_ms)).unwrap();
}

const ERROR: &str = "error[E0433]: failed to resolve: could not find `delivery` in `owned_growth`\n  --> scheduler/lib.rs:10:5\nerror: could not compile `x`\n";

#[test]
fn source_in_flux_reuses_the_policy_of_the_readiness_loop_and_its_rustc_rules() {
    let policy: serde_json::Value = serde_json::from_str(super::FLUX_TEXT).unwrap();
    let rules = &policy["definitions"]["Policy"]["const"]["rules"];
    assert_eq!(rules[0]["pattern"], "^\\s*error\\[(E\\d{4})\\]");
    assert_eq!(rules[1]["pattern"], "^\\s*--> (.+?):\\d+:\\d+\\s*$");
    assert_eq!((flux_number("recentMilliseconds"), flux_number("settleMilliseconds")), (600000, 20000));
    assert!(flux_text("flux").contains("{file}") && flux_text("flux").contains(" / "));
    assert_eq!(compile_errors(ERROR), vec![("E0433".to_owned(), "scheduler/lib.rs".to_owned())]);
}

#[test]
fn a_compile_error_in_a_recently_changed_file_is_source_in_flux_and_an_old_one_is_a_real_failure() {
    let root = scratch("flux-recent");
    let now = super::now_ms();
    aged(&root.join("scheduler/lib.rs"), 120_000);
    let cause = flux_cause(ERROR, &root, now, now, None).expect("recent file");
    assert_eq!((cause.code.as_str(), cause.file.as_str(), cause.moved, cause.changing), ("E0433", "scheduler/lib.rs", false, false));
    aged(&root.join("scheduler/lib.rs"), 3_600_000);
    assert_eq!(flux_cause(ERROR, &root, now, now, None), None);
}

#[test]
fn a_file_changed_after_the_capture_is_in_flux_however_old_its_neighbours_are() {
    let root = scratch("flux-moved");
    let now = super::now_ms();
    aged(&root.join("scheduler/lib.rs"), 3_600_000);
    let fixed = root.join("growth/lib.rs");
    aged(&fixed, 5_000);
    let cause = flux_cause(ERROR, &root, now - 60_000, now, Some(&fixed)).expect("tree moved");
    assert!(cause.moved && cause.changing && cause.file.contains("scheduler/lib.rs") && cause.file.contains("growth/lib.rs"), "{cause:?}");
    aged(&root.join("scheduler/lib.rs"), 5_000);
    let cited = flux_cause(ERROR, &root, now - 60_000, now, None).expect("cited file moved");
    assert!(cited.moved && cited.changing);
}

#[test]
fn ignored_segments_and_files_without_a_compile_error_are_never_in_flux() {
    let root = scratch("flux-ignored");
    let now = super::now_ms();
    aged(&root.join("node_modules/x/lib.rs"), 1_000);
    let output = "error[E0432]: unresolved\n  --> node_modules/x/lib.rs:1:1\n";
    assert_eq!(flux_cause(output, &root, now - 60_000, now, None), None);
    assert_eq!(flux_cause("error: linker failed\n", &root, now - 60_000, now, Some(&root.join("a.rs"))), None);
}

#[test]
fn faults_of_a_half_applied_replica_are_named_like_the_readiness_loop_names_them() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌬️source-in-flux/🧪️vectors.json")).unwrap();
    let mut checked = 0;
    for row in vectors["faults"].as_array().unwrap() {
        let wanted: Vec<(String, String)> = row["want"].as_array().unwrap().iter().filter(|fault| fault["replica"] == true).map(|fault| (fault["code"].as_str().unwrap().to_owned(), fault["file"].as_str().unwrap().to_owned())).collect();
        let lines: Vec<String> = row["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect();
        if row["root"] != "/Users/ueli/Documents/semio" || wanted.is_empty() { continue; }
        assert_eq!(compile_errors(&lines.join("\n")), wanted, "{}", row["name"]);
        checked += 1;
    }
    assert!(checked >= 6, "{checked}");
}

#[test]
fn a_module_without_its_file_a_member_without_its_manifest_and_generated_input_are_in_flux_while_their_directory_changes() {
    let root = scratch("flux-replica");
    let now = super::now_ms();
    let module = "Rust source crate/lib.rs: module fresh has no single matching file";
    aged(&root.join("crate/lib.rs"), 3_600_000);
    aged(&root.join("crate/other.rs"), 3_600_000);
    std::fs::File::open(root.join("crate")).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_millis(3_600_000)).unwrap();
    std::fs::File::open(&root).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_millis(3_600_000)).unwrap();
    assert_eq!(flux_cause(module, &root, now, now, None), None, "an old directory is a real fault");
    std::fs::File::open(root.join("crate")).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_millis(5_000)).unwrap();
    let cause = flux_cause(module, &root, now, now, None).expect("module file still arriving");
    assert_eq!((cause.code.as_str(), cause.file.as_str(), cause.changing), ("rust-module", "crate/lib.rs", true));
    let member = "error: failed to load manifest for workspace member `/home/u/.l/3f08/c/e2904ebb35a6/crates/new`\nCaused by:\n  failed to read `/home/u/.l/3f08/c/e2904ebb35a6/crates/new/Cargo.toml`\n";
    assert_eq!(compile_errors(member), vec![("workspace-member".to_owned(), "crates/new/Cargo.toml".to_owned())]);
    aged(&root.join("crates/old.txt"), 3_600_000);
    std::fs::File::open(root.join("crates")).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_millis(3_000)).unwrap();
    assert!(flux_cause(member, &root, now, now, None).expect("member directory changed").changing);
    let generated = "Frozen release Cargo preflight failed: refused process.source.generated-needs-compiler {\"file\":\"crate/lib.rs\"}";
    assert_eq!(compile_errors(generated), vec![("generated-input".to_owned(), "crate/lib.rs".to_owned())]);
    assert!(flux_cause(generated, &root, now, now, None).is_some());
}

#[cfg(unix)]
#[test]
fn cancelling_live_install_settles_without_retry_or_publication() {
    use std::{cell::Cell, os::unix::fs::PermissionsExt};
    let directory = scratch("live-cancel");
    let script = directory.join("repo");
    let started = directory.join("started");
    let after_wait = directory.join("after-wait");
    std::fs::write(&script, "#!/bin/sh\ntrap 'exit 0' INT TERM\nprintf x >> \"$1/started\"\nsleep 2\nprintf x > \"$1/after-wait\"\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let cancelled = || started.is_file();
    let published = Cell::new(false);
    let found = || { published.set(true); PathBuf::from("unexpected-generation") };
    let args = [directory.to_string_lossy().into_owned()];
    let log = super::super::Arc::new(super::super::Mutex::new(None));
    let outcome = single_flight(&directory, &|| Some("live-cancel".to_owned()), &None, &|| None, &cancelled, &found,
        &|_| String::new(), &|_| Presence::Alive, &mut |_| {}, &mut |nonce| {
            super::super::install_with_recapture(&directory, &script, &args, nonce, &|_| {}, &found, &cancelled, Some(&log), &directory)
        });
    let count = std::fs::read_to_string(&started).unwrap();
    let completed = after_wait.exists();
    let record = last(&directory).is_some();
    let progress = directory.join(super::text("progressFile")).exists();
    let locked = held(&directory);
    std::fs::remove_dir_all(&directory).unwrap();
    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(count, "x");
    assert!(!completed && !published.get());
    assert!(!record && !progress && !locked);
}
