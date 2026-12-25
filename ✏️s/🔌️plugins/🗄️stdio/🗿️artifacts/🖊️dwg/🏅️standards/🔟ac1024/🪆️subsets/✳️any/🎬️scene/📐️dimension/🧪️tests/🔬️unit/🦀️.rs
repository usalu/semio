use super::*;

#[test]
fn angle_decimals_come_from_the_dimension_style() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures");
    for case in fixtures["angles"].as_array().expect("cases") {
        let word = |key: &str| case[key].as_u64().expect(key) as u16;
        let mut record = DwgDimensionStyleTableRecord::default();
        (record.units.decimal_places, record.units.alternate_decimal_places) = (word("decimalPlaces"), word("angularPlaces"));
        let measure = Measure::Angle { vertex: [0.0; 3], first: [1.0, 0.0, 0.0], second: [1.0, 1.0, 0.0], arc: [2.0, 1.0, 0.0] };
        assert_eq!(picture(&measure, &Look::new(Some(&record)), [0.0, 0.0]).value, case["text"].as_str().expect("text"), "{case}");
    }
}
