//! 🧪️ The props reader against the shared fixture.

use super::*;

#[test]
fn the_reader_accepts_exactly_the_valid_props_of_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture");
    let valid = fixture["props"]["valid"].as_object().expect("props");
    let props = plot_props(&serde_json::Value::Object(valid.clone()).to_string()).expect("valid props");
    assert_eq!(props.points, [[0.0, 0.0], [255.0, 255.0]]);
    assert_eq!(props.name(&props.points, 1), "Punkt 2 von 2: Eingang 255, Ausgang 255");
    for change in fixture["props"]["invalid"].as_array().expect("cases") {
        let mut broken = valid.clone();
        broken.extend(change.as_object().expect("change").clone());
        assert_eq!(plot_props(&serde_json::Value::Object(broken).to_string()), None, "{change}");
    }
}
