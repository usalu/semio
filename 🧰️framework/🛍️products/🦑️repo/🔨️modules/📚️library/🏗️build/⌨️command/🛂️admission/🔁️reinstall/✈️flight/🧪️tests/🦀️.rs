//! 🔬 Concurrent stale callers of one machine install once and all observe that install's result; a failed install waits for a changed source snapshot.
use super::{compile_error_files, held, holder, last, proven, recent_edit, single_flight, snapshot, judge_holder, parse_cpu_time, subtree, subtree_cpu, tree_waits, HolderState, Progress};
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
    single_flight(directory, &|| Some(snapshot.to_owned()), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| false, &|| target.clone(), &|seconds| format!("timed out {seconds}"), &mut |_| {},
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
    let moved = single_flight(&directory, &|| panic!("a waiter never snapshots"), &Some("g1".to_owned()), &|| Some("g2".to_owned()), &|| false, &|| target.clone(), &|_| String::new(), &mut |_| {}, &mut |_| panic!("a waiter never installs"));
    assert_eq!(moved, Outcome::Installed(target.clone()));
    let left = single_flight(&directory, &|| panic!("a cancelled waiter never snapshots"), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| true, &|| target.clone(), &|_| String::new(), &mut |_| {}, &mut |_| panic!("a waiter never installs"));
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
        let outcome = single_flight(&directory, &snapshot, &baseline, &active, &cancelled, &target, &|_| String::new(), &mut |_| {},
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
    single_flight(directory, &|| Some("s".to_owned()), &Some("g1".to_owned()), &|| Some("g1".to_owned()), &|| false, &|| target.clone(), &|seconds| format!("timed out {seconds}"), &mut |_| {},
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
