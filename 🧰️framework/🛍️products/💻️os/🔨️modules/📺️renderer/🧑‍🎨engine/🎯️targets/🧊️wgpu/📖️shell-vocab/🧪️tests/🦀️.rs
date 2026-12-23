//! 📖️ Unit tests of shell-vocab; the work package moves the tests of its sources here.

#[test]
fn the_graph_evaluation_says_what_the_shared_cases_say_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️elements/🕸️NodeGraph/⏳️evaluation/🧫️fixtures/🔣️.json")).expect("shared evaluation cases");
    for case in fixture["cases"].as_array().expect("cases").iter().filter(|case| case["button"].is_string()) {
        let running = case["expected"]["phase"] == "running";
        let count = |key: &str| usize::try_from(case["expected"][key].as_u64().expect("count")).expect("count fits");
        let button = if running { "common.cancel" } else { "graph.evaluation.run" };
        for (is_de, expected) in [(false, case), (true, &case["de"])] {
            assert_eq!(super::graph_evaluation_text(running, count("done"), count("total"), is_de), expected["text"].as_str().expect("text"));
            assert_eq!(super::shell_chrome_string(button, is_de), expected["button"].as_str().expect("button"));
        }
    }
}
