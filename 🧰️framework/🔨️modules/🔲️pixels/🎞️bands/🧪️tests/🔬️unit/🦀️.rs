//! 🧪️ Band schedules and shape rows against the cases the TypeScript twin reads.
use super::*;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value) -> i64 {
    value.as_i64().unwrap()
}

#[test]
fn a_canvas_is_covered_once_in_order() {
    for row in corpus()["bands"].as_array().unwrap() {
        let (height, expected) = (number(&row["height"]) as u32, row["bands"].as_array().unwrap());
        assert_eq!(band_count(height) as usize, expected.len());
        for (index, pair) in expected.iter().enumerate() {
            assert_eq!(band(height, index as u32), Some(Band { top: number(&pair[0]) as u32, rows: number(&pair[1]) as u32 }));
        }
        assert_eq!(band(height, expected.len() as u32), None);
    }
}

#[test]
fn a_band_needs_the_rows_of_a_shape_within_its_margin() {
    for row in corpus()["rows"].as_array().unwrap() {
        let held = Band { top: number(&row["band"][0]) as u32, rows: number(&row["band"][1]) as u32 };
        let expected = (!row["rows"].is_null()).then(|| (number(&row["rows"][0]) as u32, number(&row["rows"][1]) as u32));
        assert_eq!(shape_rows(number(&row["top"]), number(&row["bottom"]), held, number(&row["margin"]) as u32), expected, "{row}");
    }
}
