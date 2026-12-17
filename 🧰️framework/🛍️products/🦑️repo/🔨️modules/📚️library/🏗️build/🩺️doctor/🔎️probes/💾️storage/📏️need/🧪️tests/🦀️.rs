//! 🧪️ The need of an image: the declared floor, the working set of the largest concurrent lanes with headroom, the elastic maximum and the lane files read from a real directory.

use super::*;

const GIB: u64 = 1073741824;

#[test]
fn the_working_set_of_the_largest_concurrent_lanes_raises_the_declared_need_up_to_the_maximum() {
    let lanes = [8 * GIB, 8 * GIB, 7 * GIB, 6 * GIB, 5 * GIB];
    assert_eq!(learned(24 * GIB, 40 * GIB, &lanes, 4, 25), 29 * GIB * 125 / 100, "4 lanes of 29 GiB with a quarter on top");
    assert_eq!(learned(24 * GIB, 32 * GIB, &[8 * GIB; 6], 4, 25), 32 * GIB, "never above the maximum");
    assert_eq!(learned(24 * GIB, 32 * GIB, &[8 * GIB, 6 * GIB], 4, 25), 24 * GIB, "never below the declared need");
    assert_eq!(learned(24 * GIB, 32 * GIB, &[], 4, 25), 24 * GIB);
}

#[test]
fn lane_sizes_come_from_the_lane_files_largest_first_and_skip_what_is_unreadable() {
    let root = std::env::temp_dir().join(format!("need-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (lane, content) in [("a", Some(r#"{"bytes":7}"#)), ("b", Some(r#"{"bytes":9}"#)), ("c", Some("{")), ("d", None)] {
        fs::create_dir_all(root.join(lane)).unwrap();
        if let Some(text) = content { fs::write(root.join(lane).join("lane.size"), text).unwrap(); }
    }
    assert_eq!(lane_sizes(&root, "lane.size"), vec![9, 7]);
    assert!(lane_sizes(&root.join("absent"), "lane.size").is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_rust_partition_needs_what_its_elastic_rule_declares_and_what_a_declared_partition_states_wins() {
    let none = std::env::temp_dir().join(format!("need-none-{}", std::process::id()));
    let rust = BUDGET.g("partitions").g("rust");
    assert_eq!(of("rust", rust, "darwin", &none), BUDGET.g("elastic").g("rust").g("needBytes").n() as u64);
    let stated = Json::obj().with("needBytes", Json::obj().with("darwin", Json::Float(5.0)));
    assert_eq!(of("rust", &stated, "darwin", &none), 5);
    assert_eq!(of("diagnostics", BUDGET.g("partitions").g("diagnostics"), "darwin", &none), 0);
}
