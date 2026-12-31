use super::child_frontier_stale;

#[test]
fn child_dependent_command_rejects_stale_uncommitted_frontier() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("child-frontier.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let actual = child_frontier_stale(case["reads"].as_bool().unwrap(), case["committed"].as_bool().unwrap(), case["captured"].as_u64(), case["live"].as_u64().unwrap());
        assert_eq!(actual, case["stale"].as_bool().unwrap(), "{}", case["id"]);
    }
}
