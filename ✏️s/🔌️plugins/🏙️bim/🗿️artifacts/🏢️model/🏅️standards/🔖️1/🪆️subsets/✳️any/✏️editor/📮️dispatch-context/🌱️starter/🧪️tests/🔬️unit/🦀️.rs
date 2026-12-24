//! 🧪️ An empty model gets exactly what the fixture lists, once, and applying it step by step yields the model the step writes on.

use super::*;

const FIXTURE: &str = include_str!("../🗂️fixtures/🔣️.json");

fn need_of(name: &str) -> Need {
    match name {
        "site" => Need::Site,
        "building" => Need::Building,
        "storey" => Need::Storey,
        _ => Need::Nothing,
    }
}

fn names(model: &ModelSnapshot) -> Vec<String> {
    let mut names: Vec<String> = model.sites.values().map(|row| row.name.clone()).collect();
    names.extend(model.buildings.values().map(|row| row.name.clone()));
    names.extend(model.storeys.values().map(|row| row.name.clone()));
    names.extend(model.views.values().map(|row| row.name.clone()));
    names.extend(model.materials.values().map(|row| row.name.clone()));
    names.extend(model.wall_types.values().map(|row| row.name.clone()));
    names
}

#[test]
fn an_empty_model_gets_what_the_step_needs() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let labels = if case["language"] == "de" { &BimLabels::NATIVE_DE } else { &BimLabels::NATIVE_EN };
        let need = need_of(case["need"].as_str().expect("need"));
        let empty = ModelSnapshot::default();
        let made = starter(&empty, need, case["family"].as_str(), Some(labels)).expect("made").expect("something lacks");
        assert_eq!(made.mutations.len() as u64, case["mutations"].as_u64().expect("count"), "{case}");
        let expected: Vec<&str> = case["names"].as_array().expect("names").iter().filter_map(serde_json::Value::as_str).collect();
        assert_eq!(names(&made.model), expected, "{case}");
        assert!(starter(&made.model, need, case["family"].as_str(), Some(labels)).expect("again").is_none(), "{case}");
    }
}
