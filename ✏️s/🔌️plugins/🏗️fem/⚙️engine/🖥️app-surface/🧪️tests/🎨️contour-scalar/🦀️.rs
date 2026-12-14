use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎨️contour-scalar/🔣️.json")).unwrap()
}

#[test]
fn contour_scalar_keys_map_to_the_engine_scalar_and_unit() {
    let fixture = fixture();
    let rows = fixture["scalars"].as_array().unwrap();
    assert_eq!(rows.len(), ContourScalar::ALL.len());
    for (row, scalar) in rows.iter().zip(ContourScalar::ALL) {
        let key = row["key"].as_str().unwrap();
        assert_eq!(ContourScalar::try_from(key), Ok(scalar), "{key}");
        assert_eq!(scalar.key(), key);
        assert_eq!(format!("{:?}", scalar.stress_scalar()), row["stressScalar"].as_str().unwrap(), "{key}");
        assert_eq!(scalar.unit(), row["unit"].as_str().unwrap(), "{key}");
    }
}

#[test]
fn contour_scalar_refuses_unknown_spellings() {
    for value in fixture()["invalid"].as_array().unwrap() {
        assert!(ContourScalar::try_from(value.as_str().unwrap()).is_err(), "{value}");
    }
}

#[test]
fn contour_scalar_json_schema_lists_exactly_the_wire_keys() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🎨️contour-scalar/🔣️.json")).unwrap();
    let listed: Vec<&str> = schema["enum"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    let keys: Vec<&str> = ContourScalar::ALL.iter().map(|scalar| scalar.key()).collect();
    assert_eq!(listed, keys);
    assert_eq!(ContourScalar::default(), ContourScalar::VonMises);
}
