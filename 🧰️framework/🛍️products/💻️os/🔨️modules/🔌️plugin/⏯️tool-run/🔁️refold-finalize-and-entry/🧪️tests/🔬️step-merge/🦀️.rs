//! 🪜️ Framework and native step identities share one displayed sequence.
use super::*;

#[test]
fn merged_steps_have_unique_sequence_keys() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪜️step-merge.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let ring = |key: &str, offset: u16| {
            let mut ring = ToolRunStepRing::new();
            for (index, value) in row[key].as_array().unwrap().iter().enumerate() {
                ring.push(ToolRunStep::new(value.as_u64().unwrap(), ToolRunStepKind::Info, 0, offset + index as u16));
            }
            ring
        };
        let mut native = ring("native", 0);
        let framework = ring("framework", 100);
        merge_framework_steps(&mut native, &framework);
        let actual: Vec<u64> = native.iter().map(|step| step.sequence).collect();
        let expected: Vec<u64> = row["expected"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
        assert_eq!(actual, expected);
        assert_eq!(actual.iter().collect::<std::collections::BTreeSet<_>>().len(), actual.len());
    }
}
