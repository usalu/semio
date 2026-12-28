use super::*;
use serde_json::Value;

#[test]
fn previewed_strokes_match_the_neutral_stroke_elevations() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📐️edit-elevation/🧪️tests/🔣️.json")).unwrap();
    let count = |key: &str| fixture[key].as_u64().unwrap() as usize;
    let mut rows = vec![vec![fixture["initialHeightMillimetres"].as_i64().unwrap() as i32; count("columns")]; count("rows")];
    for seed in fixture["seed"].as_array().unwrap() {
        let [column, row, height] = serde_json::from_value::<[i32; 3]>(seed.clone()).unwrap();
        rows[row as usize][column as usize] = height;
    }
    let grid = TerrainElevationGrid { bounds: [0.0, 0.0, 1.0, 1.0], rows_millimetres: rows, missing_samples: None };
    for case in fixture["strokeEdits"].as_array().unwrap().iter().chain(fixture["terrainEdits"].as_array().unwrap()).filter(|case| case["command"]["seed"].is_null()) {
        let command = &case["command"];
        let samples: Vec<[u32; 2]> = serde_json::from_value(command["stroke"].clone()).unwrap();
        let preview = terrain_stroke_preview(&grid, command["operation"].as_str().unwrap(), command["radius"].as_u64().unwrap() as u32, command["value"].as_f64().unwrap(), &samples).unwrap();
        let changed = preview.heights.iter().zip(grid.rows_millimetres.iter().flatten()).filter(|(a, b)| a != b).count();
        assert_eq!(changed, case["changed"].as_u64().unwrap() as usize, "{command}");
        for sample in case["samples"].as_array().unwrap() {
            let [column, row, height] = serde_json::from_value::<[i32; 3]>(sample.clone()).unwrap();
            assert_eq!(preview.heights[row as usize * preview.width + column as usize], height, "{command}");
        }
    }
}
