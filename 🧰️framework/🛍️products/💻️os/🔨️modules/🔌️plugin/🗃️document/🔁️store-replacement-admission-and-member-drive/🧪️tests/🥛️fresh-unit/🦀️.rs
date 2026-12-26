//! 🥛️ A unit drives an opening member further only while its grant is nearly whole, so a phase that begins inside a step still finds its whole demand.
use super::*;

#[test]
fn another_step_needs_a_nearly_whole_grant() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🥛️fresh-unit/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    let grant = RetainedCloneGrant {
        maximum_items: number(&fixture["grant"]["items"]),
        maximum_copy_bytes: number(&fixture["grant"]["copyBytes"]),
        maximum_capacity_bytes: number(&fixture["grant"]["capacityBytes"]),
        maximum_release_bytes: number(&fixture["grant"]["releaseBytes"]),
        maximum_depth: 1,
    };
    for case in fixture["cases"].as_array().unwrap() {
        let spent = RetainedCloneProgress { copied_items: number(&case["spent"][0]), copied_bytes: number(&case["spent"][1]), retained_capacity_bytes: number(&case["spent"][2]), released_bytes: number(&case["spent"][3]) };
        assert_eq!(member_open_grant_fresh(spent, grant), case["fresh"].as_bool().unwrap(), "{}", case["name"]);
    }
}
