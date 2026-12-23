//! 🧪️ The dithering select sends `on` and `off`; both and booleans set it, and the previous setting restores it.
use super::*;

#[test]
fn the_dithering_select_sets_and_restores_the_setting() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let config = RasterConfig::default();
    for row in fixture["cases"].as_array().expect("cases") {
        let value = semio_framework_value::DslValue::from(row["value"].clone());
        let staged = stage(&SetPaintTool { name: "gradientDither".into(), value }, &config);
        assert_eq!(staged.as_ref().map(|tools| tools.gradient_dither), row["expected"].as_bool(), "{}", row["value"]);
        if let Some(tools) = staged {
            let changed = RasterConfig { paint_tools: tools, ..Default::default() };
            let previous = semio_framework_value::DslValue::from(serde_json::Value::Bool(config.paint_tools.gradient_dither));
            let restored = stage(&SetPaintTool { name: "gradientDither".into(), value: previous }, &changed).expect("the previous setting is valid");
            assert_eq!(restored, config.paint_tools);
        }
    }
}
