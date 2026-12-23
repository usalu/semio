use super::*;
use geo::{ChamberlainDuquetteArea, Haversine, Length, LineString, Polygon};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("geometry fixture")
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance * expected.abs().max(1.0)
}

fn coordinates(value: &Value) -> Vec<(f64, f64)> {
    value.as_array().expect("coordinates").iter().map(|pair| (pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap())).collect()
}

#[test]
fn feature_measures_match_the_neutral_fixture() {
    let fixture = fixture();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    for case in fixture["features"].as_array().unwrap() {
        let measures = feature_measures(case["collection"].as_str().unwrap(), &DslValue::from(&case["data"]));
        assert_eq!(measures.vertices as u64, case["vertices"].as_u64().unwrap(), "{}", case["id"]);
        assert!(close(measures.length_metres, case["lengthMetres"].as_f64().unwrap(), tolerance), "{}: {}", case["id"], measures.length_metres);
        assert!(close(measures.area_square_metres, case["areaSquareMetres"].as_f64().unwrap(), tolerance), "{}: {}", case["id"], measures.area_square_metres);
    }
}

#[test]
fn route_length_and_region_area_agree_with_the_geo_library() {
    for case in fixture()["features"].as_array().unwrap() {
        let measures = feature_measures(case["collection"].as_str().unwrap(), &DslValue::from(&case["data"]));
        match case["collection"].as_str().unwrap() {
            "routes" => {
                let expected = Haversine.length(&LineString::from(coordinates(&case["data"]["points"])));
                assert!(close(measures.length_metres, expected, 1e-9), "{} against geo {expected}", measures.length_metres);
            }
            "regions" => {
                let holes = case["data"]["holes"].as_array().unwrap().iter().map(|hole| LineString::from(coordinates(hole))).collect();
                let expected = Polygon::new(LineString::from(coordinates(&case["data"]["ring"])), holes).chamberlain_duquette_unsigned_area();
                assert!(close(measures.area_square_metres, expected, 1e-9), "{} against geo {expected}", measures.area_square_metres);
            }
            _ => {}
        }
    }
}

#[test]
fn measures_are_written_with_the_locale_decimal_separator() {
    let fixture = fixture();
    for case in fixture["lengthTexts"].as_array().unwrap() {
        for (language, decimal) in [("en", "."), ("de", ",")] {
            assert_eq!(format_length(case["metres"].as_f64().unwrap(), decimal), case[language].as_str().unwrap());
        }
    }
    for case in fixture["areaTexts"].as_array().unwrap() {
        for (language, decimal) in [("en", "."), ("de", ",")] {
            assert_eq!(format_area(case["squareMetres"].as_f64().unwrap(), decimal), case[language].as_str().unwrap());
        }
    }
}

#[test]
fn document_bounds_take_the_short_way_over_the_antimeridian() {
    let case = &fixture()["antimeridianBounds"];
    let route = MapFeature { id: "route".into(), data: DslValue::from(&serde_json::json!({ "points": case["points"] })) };
    let document = GisMapSnapshot { routes: vec![route].into(), ..Default::default() };
    let bounds = document_measures(&document).bounds.expect("bounds");
    for (actual, key) in [(bounds.lon_min, "lonMin"), (bounds.lat_min, "latMin"), (bounds.lon_max, "lonMax"), (bounds.lat_max, "latMax")] {
        assert_eq!(Some(actual), case[key].as_f64(), "{key}");
    }
}
