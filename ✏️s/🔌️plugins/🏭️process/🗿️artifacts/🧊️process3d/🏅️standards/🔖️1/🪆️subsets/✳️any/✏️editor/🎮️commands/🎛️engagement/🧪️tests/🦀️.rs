use super::parse_engagement_command;

#[test]
fn localized_commands_match_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let input = case["input"].as_str().unwrap();
        let expected = case["command"].as_str().unwrap();
        assert_eq!(parse_engagement_command(input).unwrap_or(""), expected, "{input}");
    }
}
