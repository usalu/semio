use super::*;

/// 🧍️ A load whose turns only spend fuel faults at the ceiling; a moved cursor restarts the wait.
#[test]
fn a_load_that_only_burns_fuel_faults() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("idle watch cases");
    for run in law["runs"].as_array().unwrap() {
        let mut watch = LoadIdleWatch::default();
        for turn in run["turns"].as_array().unwrap() {
            let mut mark = [0; 10];
            mark[1] = turn["cursor"].as_u64().unwrap();
            assert_eq!(watch.observe(mark, turn["at"].as_u64().unwrap()), turn["faults"].as_bool().unwrap(), "{}", run["id"]);
        }
    }
}
