
#[test]
fn a_runner_refuses_an_unpublished_command() {
    let cases: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️runner.json")).expect("runner cases");
    for case in cases.as_array().expect("cases") {
        let words: Vec<String> = serde_json::from_value(case["words"].clone()).expect("words");
        assert_eq!(refused_inside_runner(&words, "/work").map(|(name, _)| name).as_deref(), case["refused"].as_str(), "{words:?}");
    }
}
