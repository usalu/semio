use semio_framework_test_fixtures::{fixture_path, fixture_text};
use serde_json::{from_value, Value};

fn pair(value: &Value) -> [f64; 2] {
    from_value(value.clone()).unwrap()
}

fn check(actual: Option<super::ImageFrame>, row: &Value) {
    let actual = actual.unwrap();
    let expected = &row["expected"];
    assert_eq!(actual.crop, from_value::<Option<[f64; 4]>>(expected["crop"].clone()).unwrap(), "{}", row["name"]);
    assert_eq!((actual.offset, actual.size), (pair(&expected["offset"]), pair(&expected["size"])), "{}", row["name"]);
}

#[test]
fn image_edits_match_shared_cases() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/✂️crop/🔣️.json")).unwrap();
    let rows = |key: &str| fixture[key].as_array().unwrap().clone();
    let crop = |row: &Value| from_value::<Option<[f64; 4]>>(row["crop"].clone()).unwrap();
    for row in rows("fill") {
        check(super::image_fill(pair(&row["asset"]), pair(&row["frame"])), &row);
    }
    for row in rows("fit") {
        check(super::image_fit(pair(&row["asset"]), pair(&row["frame"])), &row);
    }
    for row in rows("reset") {
        check(super::image_reset(pair(&row["asset"])), &row);
    }
    for row in rows("resize") {
        check(super::image_crop_resize(pair(&row["asset"]), crop(&row), pair(&row["frame"]), row["handle"].as_u64().unwrap() as usize, pair(&row["delta"])), &row);
    }
    for row in rows("pan") {
        check(super::image_crop_pan(pair(&row["asset"]), crop(&row), pair(&row["frame"]), pair(&row["delta"])), &row);
    }
    for row in rows("source") {
        assert_eq!(super::image_source_rectangle(pair(&row["asset"]), crop(&row), pair(&row["frame"])), Some(from_value(row["expected"].clone()).unwrap()));
    }
}
