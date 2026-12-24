use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/📏️measure/🧪️tests/🔣️.json")).unwrap()
}

fn grid(value: &Value) -> TerrainElevationGrid {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap()
}

fn point(value: &Value) -> TerrainMeasurePoint {
    serde_json::from_value(value.clone()).unwrap()
}

fn close(actual: f64, expected: f64, tolerance: f64, context: &str) {
    assert!((actual - expected).abs() <= tolerance, "{context}: {actual} != {expected}");
}

#[test]
fn sampled_elevations_match_the_shared_fixture_with_and_without_holes() {
    let fixture = fixture();
    for (surface, key) in [(grid(&fixture["grid"]), "elevation"), (grid(&fixture["holed"]), "holed")] {
        for row in fixture["elevations"].as_array().unwrap() {
            let Some(expected) = row.get(key) else { continue };
            let actual = terrain_elevation_at(&surface, point(&row["point"]));
            match expected.as_f64() {
                Some(expected) => close(actual.expect("covered point"), expected, 1e-6, &row.to_string()),
                None => assert_eq!(actual, None, "{row}"),
            }
        }
    }
}

#[test]
fn distances_match_the_vector_angle_on_the_mean_sphere() {
    let unit = |[longitude, latitude]: TerrainMeasurePoint| {
        let (longitude, latitude) = (longitude.to_radians(), latitude.to_radians());
        [latitude.cos() * longitude.cos(), latitude.cos() * longitude.sin(), latitude.sin()]
    };
    for row in fixture()["lines"].as_array().unwrap() {
        let (from, to) = (point(&row["from"]), point(&row["to"]));
        let (a, b) = (unit(from), unit(to));
        let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let angle = cross.iter().map(|value| value * value).sum::<f64>().sqrt().atan2(a[0] * b[0] + a[1] * b[1] + a[2] * b[2]);
        close(terrain_distance_metres(from, to), angle * EARTH_MEAN_RADIUS_METRES, 1e-6, &row.to_string());
    }
}

#[test]
fn a_profile_follows_the_surface() {
    let fixture = fixture();
    let surface = grid(&fixture["grid"]);
    for row in fixture["lines"].as_array().unwrap() {
        let (from, to) = (point(&row["from"]), point(&row["to"]));
        let result = terrain_measurement(&surface, from, to).unwrap();
        for step in 0..=40 {
            let fraction = f64::from(step) / 40.0;
            let at = [from[0] + (to[0] - from[0]) * fraction, from[1] + (to[1] - from[1]) * fraction];
            let expected = terrain_elevation_at(&surface, at).unwrap();
            close(terrain_profile_elevation(&result.profile, result.distance * fraction).unwrap(), expected, 1e-6, &format!("{row} {step}"));
        }
        close(result.ascent - result.descent, result.difference.unwrap(), 1e-6, &row.to_string());
    }
}

#[test]
fn a_crossing_reports_the_shared_values_and_holes_are_counted_not_bridged() {
    let fixture = fixture();
    let (from, to) = (point(&fixture["lines"][1]["from"]), point(&fixture["lines"][1]["to"]));
    let result = terrain_measurement(&grid(&fixture["grid"]), from, to).unwrap();
    let expected = &fixture["westToEast"];
    for (key, actual) in [("from", result.from), ("to", result.to), ("difference", result.difference), ("minimum", result.minimum), ("maximum", result.maximum), ("ascent", Some(result.ascent)), ("descent", Some(result.descent))] {
        close(actual.unwrap(), expected[key].as_f64().unwrap(), 1e-6, key);
    }
    let holed = grid(&fixture["holed"]);
    let through = terrain_measurement(&holed, from, to).unwrap();
    close(through.uncovered, through.distance, 1e-6, "uncovered");
    assert!(through.profile.is_empty() && through.minimum.is_none());
    let across = &fixture["acrossTheHole"];
    let around = terrain_measurement(&holed, point(&across["from"]), point(&across["to"])).unwrap();
    close(around.uncovered / around.distance, across["uncoveredShare"].as_f64().unwrap(), 1e-9, "share");
    assert_eq!([around.from, around.to], [across["start"].as_f64(), across["end"].as_f64()]);
}

#[test]
fn the_readout_speaks_the_shared_english_and_german_texts() {
    let fixture = fixture();
    let surface = grid(&fixture["grid"]);
    let (from, to) = (point(&fixture["lines"][1]["from"]), point(&fixture["lines"][1]["to"]));
    let result = terrain_measurement(&surface, from, to).unwrap();
    for locale in ["en", "de"] {
        let texts = &fixture["panel"][locale];
        let rows = terrain_measure_rows(&result, locale);
        assert_eq!(terrain_measure_point("A", from, terrain_elevation_at(&surface, from), locale), texts["point"].as_str().unwrap());
        assert_eq!(rows[0].0, texts["distance"].as_str().unwrap());
        assert_eq!(rows[1].1, texts["difference"].as_str().unwrap());
        assert_eq!(terrain_measure_word(TerrainMeasureWord::Clear, locale), texts["clear"].as_str().unwrap());
        assert_eq!(terrain_measure_word(TerrainMeasureWord::Second, locale), texts["prompt"].as_str().unwrap());
    }
}

#[test]
fn picks_alternate_between_both_ends() {
    let mut state = TerrainMeasureState::default();
    state.pick([1.0, 1.0]);
    state.pick([2.0, 2.0]);
    assert_eq!((state.from, state.to), (Some([1.0, 1.0]), Some([2.0, 2.0])));
    state.pick([3.0, 3.0]);
    assert_eq!((state.from, state.to), (Some([3.0, 3.0]), None));
    state.clear();
    assert_eq!(state, TerrainMeasureState::default());
}
