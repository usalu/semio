//! 🧪️ The shared seam-backing fixture.

use super::*;
use serde_json::Value;

fn loops(value: &Value) -> Vec<Vec<[f64; 2]>> {
    serde_json::from_value(value.clone()).expect("loops")
}

#[test]
fn match_shared_fixture_backings() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🫗️backing/🔣️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let fills: Vec<SeamFill> = case["fills"].as_array().expect("fills").iter().map(|fill| SeamFill { target: fill["target"].as_u64().expect("target") as usize, loops: loops(&fill["loops"]) }).collect();
        let seams = Seams::new(&fills);
        let across = case["acrossTargets"].as_bool().expect("flag");
        let actual: Vec<_> = (0..fills.len()).filter_map(|fill| seams.backing(fill, across).map(|loops| (fill, loops))).collect();
        let expected: Vec<_> = case["backings"].as_array().expect("backings").iter().map(|backing| (backing["fill"].as_u64().expect("fill") as usize, loops(&backing["loops"]))).collect();
        assert_eq!(actual, expected, "{}", case["id"]);
    }
}
