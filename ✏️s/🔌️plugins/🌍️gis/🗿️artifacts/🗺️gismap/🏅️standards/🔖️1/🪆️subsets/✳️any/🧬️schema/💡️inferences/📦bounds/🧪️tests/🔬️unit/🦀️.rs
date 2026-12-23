use crate::GisMapSnapshot;
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::standards::v1::subsets::any::schema::inferences::bounds::*;
use crate::MapFeature;
use semio_framework_test_fixtures::fixture_text;

fn dsl_of(value: serde_json::Value) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::from(value)
}

#[semio_framework_async_macros::async_test]
async fn empty_snapshot_has_no_bounds() {
    assert!(gis_map_bounds(&GisMapSnapshot::default()).is_none());
}

#[semio_framework_async_macros::async_test]
async fn positions_routes_and_regions_all_contribute_points() {
    let snapshot = GisMapSnapshot {
        positions: vec![MapFeature { id: "p1".into(), data: dsl_of(serde_json::json!({ "id": "p1", "lon": -0.1427, "lat": 51.5142 })) }],
        routes: vec![MapFeature { id: "r1".into(), data: dsl_of(serde_json::json!({ "id": "r1", "points": [[1.0, 2.0], [3.0, 4.0]] })) }],
        regions: vec![MapFeature { id: "g1".into(), data: dsl_of(serde_json::json!({ "id": "g1", "ring": [[0.0, 0.0], [1.0, 1.0], [1.0, 0.0]] })) }],
        ..Default::default()
    };
    let bounds = gis_map_bounds(&snapshot).expect("features bound");
    assert_eq!(bounds, GisMapBounds { lon_min: -0.1427, lon_max: 3.0, lat_min: 0.0, lat_max: 51.5142 });
}

#[semio_framework_async_macros::async_test]
async fn bounds_match_the_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/📦️bounds/🔣️.json")).expect("bounds fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let features = |collection: &str| case["snapshot"][collection].as_array().into_iter().flatten().map(|row| MapFeature { id: row["id"].as_str().expect("id").into(), data: semio_framework_value::DslValue::from(&row["data"]) }).collect::<Vec<_>>();
        let snapshot = GisMapSnapshot { positions: features("positions"), routes: features("routes"), regions: features("regions"), ..Default::default() };
        let expected = case["expected"].as_object().map(|row| GisMapBounds { lon_min: row["lonMin"].as_f64().expect("lonMin"), lon_max: row["lonMax"].as_f64().expect("lonMax"), lat_min: row["latMin"].as_f64().expect("latMin"), lat_max: row["latMax"].as_f64().expect("latMax") });
        assert_eq!(gis_map_bounds(&snapshot), expected, "{}", case["name"]);
    }
}
