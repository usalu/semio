//! 🔬 One collector per cache root: a second caller reports `Running`, the holder prunes the entry that lost an object, and the claim is free again afterwards.
use semio_framework_repo_cargo_gc_once::{collect_once, Ask, Once};
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_unit_hashes_policy::policy;
use semio_framework_repo_cas_reclaim::Store;
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-gc-once-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn ask<'a>(root: &'a Path, store: &'a Store, now: u64) -> Ask<'a> {
    Ask { u_root: root, capacity_bytes: 1 << 30, demand_bytes: 0, now_ms: now, workspace: None, mode: "off", store, cancelled: &|| false, progress: &|_, _, _| () }
}

fn claim_of(root: &Path) -> lanes::Claim {
    let locks = root.join(policy()["headroom"]["locksDirectory"].as_str().unwrap());
    lanes::try_claim(&locks, policy()["watch"]["collectorClaim"].as_str().unwrap(), None).expect("claim")
}

#[test]
fn a_second_collector_finds_the_claim_taken_and_reports_running() {
    let root = scratch("running").join("u");
    std::fs::create_dir_all(&root).unwrap();
    let store = Store::new(&scratch("running-store"));
    let held = claim_of(&root);
    assert!(matches!(collect_once(&ask(&root, &store, 1_000_000)), Once::Running));
    held.release();
    assert!(matches!(collect_once(&ask(&root, &store, 1_000_000)), Once::Done(_)));
    assert!(matches!(collect_once(&ask(&root, &store, 1_000_001)), Once::Done(_)), "the claim is released after a collection");
}

#[test]
fn the_holder_prunes_an_entry_that_lost_its_object() {
    let root = scratch("prune").join("u");
    let store = Store::new(&scratch("prune-store"));
    let directory = root.join("e").join("ab").join("unit");
    std::fs::create_dir_all(&directory).unwrap();
    let entry = directory.join("000000000000001-aaaaaa.json");
    std::fs::write(&entry, serde_json::json!({"createdMs": 1, "outputs": [{"sha256": "7".repeat(64)}]}).to_string()).unwrap();
    let Once::Done(done) = collect_once(&ask(&root, &store, 5_000_000_000)) else { panic!("collected") };
    assert_eq!(done.pruned.entries, 1);
    assert!(!entry.exists());
}
