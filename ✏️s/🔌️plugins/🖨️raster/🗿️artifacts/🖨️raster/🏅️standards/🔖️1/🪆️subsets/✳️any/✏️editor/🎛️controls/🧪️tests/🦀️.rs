//! 🧪️ The language-neutral control laws of `🧫️fixtures/🔣️.json`.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn cases<'a>(fixture: &'a serde_json::Value, key: &str) -> &'a Vec<serde_json::Value> {
    fixture[key].as_array().expect("case list")
}

fn dsl(value: &serde_json::Value) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

fn numbers(value: &DslValue) -> String {
    match value.as_array() {
        Some(items) => format!("[{}]", items.iter().map(numbers).collect::<Vec<_>>().join(",")),
        None => value.as_f64().map_or_else(String::new, |number| number.to_string()),
    }
}

fn points(value: &serde_json::Value) -> Vec<[u8; 2]> {
    serde_json::from_value(value.clone()).expect("points")
}

#[test]
fn histograms_match_the_fixture_in_any_step_size() {
    for case in cases(&fixture(), "histograms") {
        let rgba: Vec<u8> = serde_json::from_value(case["rgba"].clone()).unwrap();
        let mut expected = [0_u64; 256];
        for (value, count) in case["bins"].as_object().unwrap() {
            expected[value.parse::<usize>().unwrap()] = count.as_u64().unwrap();
        }
        for budget in [1, 3, 1024] {
            let mut scan = HistogramScan::new(case["channel"].as_str().unwrap(), rgba.len() / 4);
            while !scan.step(&rgba, budget) {}
            assert_eq!(scan.bins, expected, "{}", case["name"]);
            assert_eq!(scan.sparkline(4), case["sparkline"].as_str().unwrap(), "{}", case["name"]);
        }
    }
}

#[test]
fn a_large_image_is_sampled_within_the_bound() {
    let rgba = vec![255_u8; 4 * (HISTOGRAM_SAMPLE_MAXIMUM * 2 + 1)];
    let mut scan = HistogramScan::new("red", rgba.len() / 4);
    while !scan.step(&rgba, 4096) {}
    assert!(scan.bins[255] <= HISTOGRAM_SAMPLE_MAXIMUM as u64);
}

#[test]
fn curve_points_are_added_and_removed_as_the_fixture_states() {
    let fixture = fixture();
    for case in cases(&fixture, "addedPoints") {
        let expected = (!case["expected"].is_null()).then(|| points(&case["expected"]));
        assert_eq!(with_added_point(&points(&case["points"])), expected);
    }
    for case in cases(&fixture, "removedPoints") {
        let expected = (!case["expected"].is_null()).then(|| points(&case["expected"]));
        assert_eq!(without_point(&points(&case["points"]), case["index"].as_u64().unwrap() as usize), expected);
    }
}

#[test]
fn list_entries_are_edited_as_the_fixture_states() {
    for case in cases(&fixture(), "edits") {
        let stated = (!case["stated"].is_null()).then(|| dsl(&case["stated"]));
        let edited = parameter_value(case["kind"].as_str().unwrap(), stated.as_ref(), case["path"].as_str().unwrap(), dsl(&case["value"]));
        assert_eq!(edited.as_ref().map(numbers), (!case["expected"].is_null()).then(|| numbers(&dsl(&case["expected"]))));
    }
}

#[test]
fn percentage_input_converts_to_normalized_parameter_values() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️fixtures/percentage-edits.json")).unwrap();
    for row in rows {
        let edited = parameter_value(row["kind"].as_str().unwrap(), None, row["path"].as_str().unwrap(), dsl(&row["value"]));
        assert_eq!(edited.as_ref().and_then(DslValue::as_f64), row["expected"].as_f64(), "{row}");
    }
}

#[test]
fn preview_proxies_match_the_fixture() {
    let fixture = fixture();
    for row in cases(&fixture, "previewFactors") {
        let [width, height, factor]: [u32; 3] = serde_json::from_value(row.clone()).unwrap();
        assert_eq!(preview_factor(width, height), factor, "{width}x{height}");
    }
    let case = &fixture["previewProxy"];
    let bytes = |key: &str| -> Vec<u8> { serde_json::from_value(case[key].clone()).unwrap() };
    let number = |key: &str| case[key].as_u64().unwrap() as u32;
    let (rgba, width, factor) = (bytes("rgba"), number("width"), number("factor"));
    let (proxy, columns, rows) = preview_proxy(&rgba, width, number("height"), factor);
    assert_eq!((columns, rows), (width.div_ceil(factor), number("height").div_ceil(factor)));
    assert_eq!(proxy, bytes("proxy"));
    assert_eq!(preview_compose(&rgba, width, &bytes("inverted"), factor, None), bytes("composed"));
    assert_eq!(preview_compose(&rgba, width, &bytes("inverted"), factor, Some(&bytes("coverage"))), bytes("clipped"));
}
