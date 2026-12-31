use super::*;

#[test]
fn a_mesh_file_is_read_in_the_unit_it_states_or_in_the_customary_one() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("unit vector");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let imported = import_file(name, case["text"].as_str().expect("text").as_bytes()).expect("imports");
        let unit = imported.unit.expect("unit");
        assert_eq!((unit.symbol, unit.stated), (case["unit"].as_str().expect("unit"), case["stated"].as_bool().expect("stated")), "{name}");
        assert_eq!(model_size(&imported.scene), case["size"].as_str().expect("size"), "{name}");
    }
}
