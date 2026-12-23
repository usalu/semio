use semio_framework_test_fixtures::{fixture_path, fixture_text};
use serde_json::{from_value, Value};

#[test]
fn guides_match_shared_cases() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/📏️guides/🔣️.json")).unwrap();
    let rows = |key: &str| fixture[key].as_array().unwrap().clone();
    let guides: Vec<super::GuideLine> = rows("guides").iter().map(|row| super::GuideLine { axis: row["axis"].as_u64().unwrap() as usize, position: row["position"].as_f64().unwrap(), locked: row["locked"].as_bool().unwrap() }).collect();
    for row in rows("position") {
        assert_eq!(super::guide_position(row["axis"].as_u64().unwrap() as usize, from_value(row["world"].clone()).unwrap(), row["whole"].as_bool().unwrap()), row["expected"].as_f64());
    }
    for row in rows("hit") {
        assert_eq!(super::guide_hit(&guides, from_value(row["point"].clone()).unwrap(), row["zoom"].as_f64().unwrap()), from_value::<Option<usize>>(row["expected"].clone()).unwrap(), "{}", row["name"]);
    }
    let index = super::guide_snap_index(&guides, from_value(fixture["lines"]["region"].clone()).unwrap());
    let anchors: [Vec<f64>; 2] = from_value(fixture["snap"]["anchors"].clone()).unwrap();
    let snap = index.snap_moving([&anchors[0], &anchors[1]], None, None, fixture["snap"]["tolerance"].as_f64().unwrap(), fixture["snap"]["zoom"].as_f64().unwrap());
    assert_eq!(snap.delta, from_value::<[f64; 2]>(fixture["snap"]["delta"].clone()).unwrap());
}
