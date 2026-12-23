/// 🔌️ Item port laws: the evaluator and the connect rules read the same rows.

#[test]
fn item_ports_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔌️item-ports.json")).unwrap();
    let types = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for row in fixture["rows"].as_array().unwrap() {
        let output = ChannelSpec::requires("out", &["law.source"]).with_value_types(&types(&row["source"]));
        let input = ChannelSpec::requires("a", &["law.target"]).with_value_types(&types(&row["target"]));
        assert_eq!(Registry::channel_compatible(&output, &input), row["compatible"].as_bool().unwrap(), "{row}");
        if types(&row["source"]) == ["list"] {
            assert_eq!(input.maps_lists(), row["laced"].as_bool().unwrap(), "{row}");
        }
        output.retire_cold();
        input.retire_cold();
    }
}
