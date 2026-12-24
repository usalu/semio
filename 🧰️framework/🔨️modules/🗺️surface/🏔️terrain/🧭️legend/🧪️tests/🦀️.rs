use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️legend/🧪️tests/🔣️.json")).unwrap()
}

#[test]
fn every_mode_reads_its_values_in_words_and_numbers_in_the_chosen_language() {
    let fixture = fixture();
    let ramp = fixture["scene"]["colorRamp"].as_str().unwrap();
    let range: [f64; 2] = serde_json::from_value(fixture["scene"]["elevationRange"].clone()).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let legend = terrain_legend(row["mode"].as_str().unwrap(), ramp, Some(range), TerrainSun::default(), row["locale"].as_str().unwrap());
        assert_eq!(legend.title, row["title"].as_str().unwrap(), "{row}");
        assert_eq!(legend.entries.len() as u64, row["entries"].as_u64().unwrap(), "{row}");
        assert_eq!(legend.entries.first().unwrap().text, row["first"].as_str().unwrap(), "{row}");
        assert_eq!(legend.entries.last().unwrap().text, row["last"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn elevation_swatches_interpolate_the_grayscale_ramp_linearly() {
    let legend = terrain_legend("elevation", "grayscale", Some([100.0, 300.0]), TerrainSun::default(), "en");
    let colours: Vec<_> = legend.entries.iter().map(|entry| entry.colour).collect();
    assert_eq!(colours, [0, 64, 128, 191, 255].map(|shade| [shade; 3]));
}

#[test]
fn numbers_group_and_separate_like_their_language() {
    assert_eq!(terrain_number(1234.55, 0, 1, "de"), "1.234,6");
    assert_eq!(terrain_number(-1_000_000.0, 1, 1, "en"), "-1,000,000.0");
    assert_eq!(terrain_number(-0.01, 0, 1, "en"), "0");
}
