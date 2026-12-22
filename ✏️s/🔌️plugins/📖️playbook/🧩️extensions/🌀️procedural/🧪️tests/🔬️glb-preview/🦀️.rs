use super::select;

#[test]
fn selects_only_one_current_completed_preview() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧊️glb-preview/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let handles: Vec<(String, String)> = case["handles"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().into(), row[1].as_str().unwrap().into())).collect();
        assert_eq!(select(case["phase"].as_u64().unwrap() as u8, case["active"].as_str().unwrap(), case["key"].as_str().unwrap(), &handles), case["selected"].as_str());
    }
}
