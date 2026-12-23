//! 🧪️ Ratios, verdicts and lightness fixes against the shared cases.
use super::*;

#[test]
fn contrast_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let rgb = |value: &serde_json::Value| {
        let [r, g, b, _] = semio_ui_contract_components::parse_ui_color_hex(value.as_str().unwrap()).unwrap();
        [r, g, b]
    };
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let foreground = |row: &serde_json::Value| {
        let [r, g, b] = rgb(&row["foreground"]);
        [r, g, b, number(&row["alpha"])]
    };
    for row in fixture["pairs"].as_array().unwrap() {
        let ratio = contrast_ratio(foreground(row), rgb(&row["background"]));
        assert!((ratio - number(&row["ratio"])).abs() <= if number(&row["alpha"]) < 1.0 { 0.05 } else { 0.01 }, "{row} {ratio}");
    }
    for row in fixture["verdicts"].as_array().unwrap() {
        let flag = |name: &str| row[name].as_bool().unwrap();
        let expected = ContrastVerdicts { aa_normal: flag("aaNormal"), aa_large: flag("aaLarge"), aa_graphics: flag("aaGraphics"), aaa_normal: flag("aaaNormal"), aaa_large: flag("aaaLarge") };
        assert_eq!(contrast_verdicts(number(&row["ratio"])), expected, "{row}");
    }
    for row in fixture["grey"].as_array().unwrap() {
        let fix = nearest_lightness(foreground(row), rgb(&row["background"]), number(&row["wanted"]));
        match row["fix"].as_str() {
            Some(_) => assert_eq!(fix.unwrap().rgb.map(|value| (value * 255.0).round()), rgb(&row["fix"]).map(|value| (value * 255.0).round()), "{row}"),
            None => assert_eq!(fix, None, "{row}"),
        }
    }
    for row in fixture["chromatic"].as_array().unwrap() {
        let fix = nearest_lightness(foreground(row), rgb(&row["background"]), number(&row["wanted"])).unwrap();
        assert!(contrast_ratio([fix.rgb[0], fix.rgb[1], fix.rgb[2], 1.0], rgb(&row["background"])) >= number(&row["wanted"]), "{row}");
    }
}
