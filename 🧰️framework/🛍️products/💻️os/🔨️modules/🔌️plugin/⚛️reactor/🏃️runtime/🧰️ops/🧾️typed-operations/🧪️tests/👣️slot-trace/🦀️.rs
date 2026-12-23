use super::TypedSlotTrace;

#[test]
fn slot_trace_matches_language_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️slot-trace/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let trace = TypedSlotTrace::new();
        for step in case["steps"].as_array().unwrap() {
            let live = step["live"].as_u64().unwrap();
            let diagnostics = step["diagnostics"].as_bool().unwrap();
            let emitted = (0..step["repeat"].as_u64().unwrap()).filter(|_| trace.observe(live, diagnostics).is_some()).count();
            assert_eq!(emitted as u64, step["emitted"].as_u64().unwrap(), "{}", case["name"]);
        }
    }
}
