use super::*;
use serde_json::Value;

fn source(value: &Value) -> ElevationSource {
    ElevationSource {
        bounds: serde_json::from_value(value["bounds"].clone()).unwrap(),
        rows_millimetres: serde_json::from_value(value["rowsMillimetres"].clone()).unwrap(),
        missing_samples: value["missingSamples"].as_str().map(str::to_owned),
    }
}

fn edit(case: &Value) -> ElevationEdit {
    let number = |key: &str| case[key].as_u64().unwrap_or(0) as u32;
    let mode = match case["operation"].as_str().unwrap() {
        "set-sample" => ElevationEditMode::SetSample,
        "raise-lower" => ElevationEditMode::RaiseLower,
        "flatten" => ElevationEditMode::Flatten,
        "smooth" => ElevationEditMode::Smooth,
        "offset" => ElevationEditMode::Offset,
        "fill-missing" => ElevationEditMode::FillMissing,
        "level" => ElevationEditMode::Level,
        other => panic!("unknown operation {other}"),
    };
    ElevationEdit { mode, column: number("column"), row: number("row"), radius: number("radius"), value: case["value"].as_i64().unwrap_or(1) as i32 }
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn footprint_edits_keep_every_pinned_sample() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let input = source(&fixture["sources"][case["source"].as_str().unwrap()]);
        let result = match case["stroke"].as_array() {
            Some(stroke) => edit(case).apply_stroke(&input, &serde_json::from_value::<Vec<[u32; 2]>>(stroke.clone().into()).unwrap()),
            None => edit(case).apply(&input),
        }
        .unwrap();
        let rows: Vec<Vec<i32>> = serde_json::from_value(case["expected"]["rowsMillimetres"].clone()).unwrap();
        assert_eq!(result.rows_millimetres, rows, "{case}");
        assert_eq!(result.missing_samples.as_deref(), case["expected"]["missingSamples"].as_str(), "{case}");
    }
}

#[test]
fn levelling_refuses_a_missing_anchor_sample() {
    let fixture = fixture();
    let input = source(&fixture["sources"]["masked"]);
    let edit = ElevationEdit { mode: ElevationEditMode::Level, column: 0, row: 0, radius: 2, value: 0 };
    assert!(edit.apply(&input).is_err());
    assert!(edit.apply_stroke(&input, &[[0, 0], [2, 0]]).is_err());
}

#[test]
fn stroke_work_counts_one_copy_and_each_stamp_footprint() {
    let fixture = fixture();
    let input = source(&fixture["sources"]["complete"]);
    for case in fixture["work"].as_array().unwrap() {
        let samples: Vec<[u32; 2]> = serde_json::from_value(case["stroke"].clone()).unwrap();
        let mut edit = edit(case);
        [edit.column, edit.row] = samples[0];
        let work = edit.stroke_work(&input, &samples).unwrap();
        assert_eq!(work, case["units"].as_u64().unwrap(), "{case}");
        assert!(work < MAX_STROKE_WORK);
    }
}

#[test]
fn elevation_grids_are_accepted_up_to_the_shared_side_and_refused_past_it() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📏️grid-limit/🔣️.json")).unwrap();
    assert_eq!(fixture["maximumSide"].as_u64().unwrap() as usize, crate::schema::snapshot::ELEVATION_MAX_SIDE);
    let bounds: [f64; 4] = serde_json::from_value(fixture["bounds"].clone()).unwrap();
    let source = |widths: Vec<usize>| ElevationSource { bounds, rows_millimetres: widths.into_iter().map(|width| vec![125; width]).collect(), missing_samples: None };
    for case in fixture["shapes"].as_array().unwrap() {
        let [columns, rows] = ["columns", "rows"].map(|key| case[key].as_u64().unwrap() as usize);
        let source = source(vec![columns; rows]);
        let accepted = case["accepted"].as_bool().unwrap();
        assert_eq!(source.is_valid(), accepted, "{case}");
        assert_eq!(source.grid().is_valid(), accepted, "{case}");
    }
    for widths in fixture["raggedRowWidths"].as_array().unwrap() {
        assert!(!source(serde_json::from_value(widths.clone()).unwrap()).is_valid());
    }
}
