//! 🧪️ Harmonies against the shared cases.
use super::*;

#[test]
fn harmonies_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let rgb = |value: &serde_json::Value| {
        let [r, g, b, _] = semio_ui_contract_components::parse_ui_color_hex(value.as_str().unwrap()).unwrap();
        [r, g, b]
    };
    for row in fixture["cases"].as_array().unwrap() {
        let kind = [Harmony::Complementary, Harmony::Analogous, Harmony::Triadic, Harmony::SplitComplementary, Harmony::Tetradic, Harmony::Monochromatic]
            .into_iter()
            .find(|kind| format!("{kind:?}").eq_ignore_ascii_case(row["kind"].as_str().unwrap()))
            .unwrap();
        let model = if row["model"] == "hsl" { HueModel::Hsl } else { HueModel::Oklch };
        let colours = harmony(kind, model, rgb(&row["hex"]));
        assert_eq!(colours.len(), row["colours"].as_array().unwrap().len(), "{row}");
        for (index, colour) in colours.iter().enumerate() {
            assert_eq!(colour.in_gamut, row["inGamut"][index].as_bool().unwrap(), "{row}");
            for (actual, expected) in colour.rgb.iter().zip(rgb(&row["colours"][index])) {
                assert!((actual - expected).abs() * 255.0 <= 1.0, "{row} {index} {colours:?}");
            }
        }
    }
}
