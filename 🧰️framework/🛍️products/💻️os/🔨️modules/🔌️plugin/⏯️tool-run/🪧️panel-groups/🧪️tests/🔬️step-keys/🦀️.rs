//! 🪪️ Stable step keys across separately advancing run sources.
use super::*;

#[test]
fn source_scoped_step_keys_remain_unique_and_stable() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️step-keys.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let ring = |key: &str| {
            let mut ring = ToolRunStepRing::new();
            for (index, value) in row[key].as_array().unwrap().iter().enumerate() {
                ring.push(ToolRunStep::new(value.as_u64().unwrap(), ToolRunStepKind::Info, 0, index as u16));
            }
            ring
        };
        let native = ring("native");
        let framework = ring("framework");
        let actual: Vec<String> = panel_step_rows(Some(&native), &framework).iter().map(|(source, step)| format!("{source}.{}", step.sequence)).collect();
        let expected: Vec<&str> = row["expected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        assert_eq!(actual, expected);
        for (source, step) in panel_step_rows(Some(&native), &framework) {
            assert_ne!(panel_step_key("framework.toolRun.1", 1, source, step.sequence), panel_step_key("framework.toolRun.1", 2, source, step.sequence));
        }
        assert_eq!(actual.iter().collect::<std::collections::BTreeSet<_>>().len(), actual.len());
    }
}
