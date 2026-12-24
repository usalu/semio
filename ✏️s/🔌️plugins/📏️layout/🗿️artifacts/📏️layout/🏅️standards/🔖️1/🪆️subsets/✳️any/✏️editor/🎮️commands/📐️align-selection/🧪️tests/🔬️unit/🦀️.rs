//! 🧪️ The shared alignment and distribution cases, which `🔮️oracle.mjs` answers independently over three.js.

use super::*;
use crate::selection_scope::tests::{applied, document, rect};

#[test]
fn every_case_matches_the_recorded_geometry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let rows = case["frames"].as_array().unwrap();
        let start = document(number(&fixture["page"]["w"]), number(&fixture["page"]["h"]), |_, layer| {
            rows.iter().enumerate().map(|(at, row)| rect(&format!("f{at}"), layer, std::array::from_fn(|k| number(&row["at"][k])), row["locked"] == true, row["hidden"] == true)).collect()
        });
        let selected: Vec<String> = (0..rows.len()).map(|at| format!("f{at}")).collect();
        let operation = case["operation"].as_str().unwrap();
        let arranged = if AXES.iter().any(|row| row.0 == operation) { distribute(&DistributeSelection { axis: operation.into() }, &start, &selected) } else { align(&AlignSelection { edge: operation.into() }, &start, &selected) }.expect(name);
        let result = applied(&start, &arranged.mutations);
        for (frame, expected) in result.pages[0].frames.iter().zip(case["expected"].as_array().unwrap()) {
            let bounds = frame.bounds();
            assert!((bounds.x - number(&expected[0])).abs() < 1e-6 && (bounds.y - number(&expected[1])).abs() < 1e-6, "{name} {}: ({}, {}) != {expected}", frame.id(), bounds.x, bounds.y);
        }
    }
}
