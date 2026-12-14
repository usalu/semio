//! 🧪️ Plays the shared drain vectors against the Rust drain, reads a real pack index like `git show-index`, and drains a scratch object directory.
//! @see ../../../🧪️tests/🧫️fixtures/🪨️loose-drain.json

use super::*;
use std::{collections::BTreeSet, process::Command};

fn vectors() -> Value { serde_json::from_str::<Value>(include_str!("../../../🧪️tests/🧫️fixtures/🪨️loose-drain.json")).unwrap() }

fn scratch(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("loose-drain-{label}-{}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(&path).unwrap();
    path
}

fn git(cwd: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).current_dir(cwd).env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@example.test").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@example.test").output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn every_shared_vector_gives_the_same_object_id_budget_witness_and_verdict() {
    let cases = vectors();
    let policy = loose_drain_policy();
    assert_eq!(policy.rate_per_minute + policy.burst, policy.window_bound);
    for row in cases["objectIds"].as_array().unwrap() { assert_eq!(loose_object_id(row["path"].as_str().unwrap()).as_deref(), row["oid"].as_str(), "{}", row["path"]); }
    for row in cases["budgets"].as_array().unwrap() {
        let mut budget = LooseDrainBudget::new(row["start"].as_u64().unwrap());
        for step in row["steps"].as_array().unwrap() {
            let (taken, next) = take_loose_drain(budget, step["now"].as_u64().unwrap(), step["wanted"].as_u64().unwrap(), &policy);
            assert_eq!(taken, step["taken"].as_u64().unwrap(), "{} at {}", row["id"], step["now"]);
            budget = next;
        }
    }
    for row in cases["witnesses"].as_array().unwrap() {
        let fact = |name: &str| row["facts"][name].as_bool().unwrap();
        let facts = LooseWitnessFacts { pack_put: fact("packPut"), idx_put: fact("idxPut"), keep_put: fact("keepPut"), pack_live: fact("packLive"), idx_live: fact("idxLive"), pack_complete: fact("packComplete"), retire_authorised: fact("retireAuthorised") };
        assert_eq!(loose_witness(&facts), row["witness"].as_bool().unwrap(), "{}", row["id"]);
    }
    for row in cases["localWitnesses"].as_array().unwrap() {
        let fact = |name: &str| row["facts"][name].as_bool().unwrap();
        let facts = LocalWitnessFacts { pack_on_disk: fact("packOnDisk"), idx_on_disk: fact("idxOnDisk"), keep_on_disk: fact("keepOnDisk"), fleet_holds: fact("fleetHolds"), retire_authorised: fact("retireAuthorised") };
        assert_eq!(local_witness(&facts), row["witness"].as_bool().unwrap(), "{}", row["id"]);
    }
    for row in cases["verdicts"].as_array().unwrap() {
        let facts = &row["facts"];
        let verdict = loose_verdict(facts["path"].as_str().unwrap(), facts["witnessed"].as_bool().unwrap(), facts["ageMilliseconds"].as_i64().unwrap(), facts["queued"].as_bool().unwrap(), &policy);
        assert_eq!(verdict.name(), row["verdict"].as_str().unwrap(), "{}", row["id"]);
    }
    for row in cases["publishVerdicts"].as_array().unwrap() {
        let facts = &row["facts"];
        assert_eq!(loose_publish_verdict(facts["path"].as_str().unwrap(), facts["held"].as_bool().unwrap()).name(), row["verdict"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn no_minute_unlinks_more_than_the_bound_under_any_cadence() {
    let policy = loose_drain_policy();
    let mut seed: u64 = 11;
    let mut next = || { seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407); seed >> 33 };
    for _ in 0..40 {
        let (mut budget, mut now, mut taken) = (LooseDrainBudget::new(0), 0u64, Vec::new());
        for _ in 0..600 {
            now = (now + next() % 40_000).saturating_sub(if next() % 20 == 0 { 20_000 } else { 0 });
            let (count, after) = take_loose_drain(budget, now, if next() % 5 == 0 { next() % 50 } else { 100_000 }, &policy);
            budget = after;
            taken.push((budget.at, count));
        }
        for (start, _) in &taken { assert!(taken.iter().filter(|(at, _)| at >= start && *at < start + policy.window_milliseconds).map(|(_, count)| count).sum::<u64>() <= policy.window_bound); }
    }
}

#[test]
fn the_index_reader_holds_exactly_the_ids_git_show_index_lists() {
    let root = scratch("index");
    if git(&root, &["init", "-q", "-b", "main"]).is_none() { return; }
    for index in 0..300 { fs::write(root.join(format!("f{index}.txt")), format!("file {index}\n")).unwrap(); }
    git(&root, &["add", "-A"]).unwrap();
    git(&root, &["commit", "-q", "-m", "many"]).unwrap();
    git(&root, &["repack", "-a", "-d", "-q"]).unwrap();
    let directory = root.join(".git").join("objects").join("pack");
    let stem = fs::read_dir(&directory).unwrap().filter_map(|entry| entry.ok()?.file_name().into_string().ok()).find(|name| name.ends_with(".idx")).unwrap().trim_end_matches(".idx").to_owned();
    let listed = Command::new("git").arg("show-index").stdin(fs::File::open(directory.join(format!("{stem}.idx"))).unwrap()).output().unwrap();
    let ids: BTreeSet<String> = String::from_utf8_lossy(&listed.stdout).lines().filter_map(|line| line.split_whitespace().nth(1).map(str::to_owned)).collect();
    assert!(ids.len() > 300);
    let mut witness = LooseWitness::default();
    witness.load(&root, &[stem.clone(), "pack-missing".to_owned()]);
    assert_eq!(witness.stems, vec![stem.clone()]);
    assert_eq!(witness.objects(), ids.len());
    for oid in &ids { assert!(witness.holds(oid), "{oid}"); }
    for index in 0..2000u32 {
        let oid = format!("{:08x}{:032x}", index, u128::from(index) * 0x9e37_79b9_7f4a_7c15);
        if !ids.contains(&oid) { assert!(!witness.holds(&oid)); }
    }
    assert!(!witness.holds(&"0".repeat(64)));
    witness.load(&root, &[]);
    assert_eq!(witness.objects(), 0);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_drain_step_unlinks_at_most_its_grant_and_only_witnessed_idle_objects() {
    let root = scratch("drain");
    if git(&root, &["init", "-q", "-b", "main"]).is_none() { return; }
    for index in 0..200 { fs::write(root.join(format!("f{index}.txt")), format!("object {index}\n")).unwrap(); }
    git(&root, &["add", "-A"]).unwrap();
    git(&root, &["commit", "-q", "-m", "objects"]).unwrap();
    let loose: Vec<String> = git(&root, &["rev-list", "--objects", "--all"]).unwrap().lines().filter_map(|line| line.split_whitespace().next().map(str::to_owned)).collect();
    git(&root, &["repack", "-a", "-q"]).unwrap();
    let packed = root.join(".git").join("objects").join("pack");
    let stem = fs::read_dir(&packed).unwrap().filter_map(|entry| entry.ok()?.file_name().into_string().ok()).find(|name| name.ends_with(".idx")).unwrap().trim_end_matches(".idx").to_owned();
    let present: Vec<String> = loose.iter().filter(|oid| root.join(".git/objects").join(&oid[..2]).join(&oid[2..]).exists()).cloned().collect();
    assert_eq!(present.len(), loose.len());
    let mut witness = LooseWitness::default();
    witness.load(&root, &[stem]);
    let policy = loose_drain_policy();
    let queued: BTreeSet<String> = present.iter().take(5).map(|oid| format!(".git/objects/{}/{}", &oid[..2], &oid[2..])).collect();
    let young = drain_loose_objects(&root, &witness, 1000, 0, std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64, &|path| queued.contains(path), &mut |_| {}, &policy);
    assert_eq!(young.drained, 0);
    let later = std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 + policy.minimum_age_milliseconds as u64 + 60_000;
    let (mut cursor, mut drained) = (0u8, Vec::new());
    for _ in 0..100 {
        let step = drain_loose_objects(&root, &witness, 17, cursor, later, &|path| queued.contains(path), &mut |path| drained.push(path.to_owned()), &policy);
        assert!(step.drained <= 17 && step.directories <= 256);
        cursor = step.cursor;
        if step.drained == 0 { break; }
    }
    assert_eq!(drained.len(), present.len() - queued.len());
    for path in &queued { assert!(root.join(path).exists()); }
    git(&root, &["fsck", "--full"]).unwrap();
    assert_eq!(drain_loose_objects(&root, &witness, 0, 9, later, &|_| false, &mut |_| {}, &policy).directories, 0);
    fs::remove_dir_all(&root).unwrap();
}
