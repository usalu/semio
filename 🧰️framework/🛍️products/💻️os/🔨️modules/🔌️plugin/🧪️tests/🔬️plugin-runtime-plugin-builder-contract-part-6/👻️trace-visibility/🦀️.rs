/// ⚖️ LAW: a run's trace is drawn as the shared tool-run cases say.
#[test]
fn a_tool_run_trace_is_drawn_as_the_shared_cases_say() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/⏯️tool-run/🧪️tests/🧫️fixtures/👻️trace-visibility.json")).expect("trace visibility cases");
    for row in law["cases"].as_array().expect("cases") {
        let state = semio_framework_tool_run::ToolRunState::parse(row["state"].as_str().expect("state")).expect("a lifecycle state");
        let shown = semio_framework_tool_run::tool_run_shows_trace(state, row["mutating"].as_bool().expect("mutating"), row["published"].as_bool().expect("published"));
        assert_eq!(shown, row["shown"].as_bool().expect("shown"), "{row}");
    }
}
