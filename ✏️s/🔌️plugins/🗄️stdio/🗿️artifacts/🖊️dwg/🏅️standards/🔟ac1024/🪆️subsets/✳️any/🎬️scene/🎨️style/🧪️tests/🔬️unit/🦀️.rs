use super::*;

#[test]
fn dash_patterns_follow_the_fixture() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures");
    for case in fixtures["dashPatterns"].as_array().expect("cases") {
        let numbers = |key: &str| case[key].as_array().expect(key).iter().map(|value| value.as_f64().expect("number")).collect::<Vec<_>>();
        assert_eq!(dash_pattern(numbers("dashes"), case["scale"].as_f64().expect("scale")), numbers("runs"), "{case}");
    }
}
