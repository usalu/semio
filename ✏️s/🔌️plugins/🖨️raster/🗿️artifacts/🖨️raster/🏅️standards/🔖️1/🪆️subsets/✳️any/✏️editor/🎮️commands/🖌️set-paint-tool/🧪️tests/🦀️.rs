//! 🧪️ The dithering and magic eraser selects send `on` and `off`; both and booleans set them, and the previous setting restores them.
use super::*;

#[test]
fn the_switch_selects_set_and_restore_their_settings() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let config = RasterConfig::default();
    let settings: [(&str, fn(&RasterPaintTools) -> bool); 2] = [("gradientDither", |tools| tools.gradient_dither), ("magicContiguous", |tools| tools.magic_contiguous)];
    for (name, read) in settings {
        for row in fixture["cases"].as_array().expect("cases") {
            let value = semio_framework_value::DslValue::from(row["value"].clone());
            let staged = stage(&SetPaintTool { name: name.into(), value }, &config);
            assert_eq!(staged.as_ref().map(read), row["expected"].as_bool(), "{name} {}", row["value"]);
            if let Some(tools) = staged {
                let changed = RasterConfig { paint_tools: tools, ..Default::default() };
                let previous = semio_framework_value::DslValue::from(serde_json::Value::Bool(read(&config.paint_tools)));
                let restored = stage(&SetPaintTool { name: name.into(), value: previous }, &changed).expect("the previous setting is valid");
                assert_eq!(restored, config.paint_tools);
            }
        }
    }
}

#[test]
fn the_wand_toggle_stages_contiguity_and_refuses_another_value() {
    let config = crate::config::RasterConfig::default();
    let set = |value: semio_framework_value::DslValue| super::stage(&super::SetPaintTool { name: "magicContiguous".into(), value }, &config);
    assert!(config.paint_tools.magic_contiguous);
    assert!(!set(semio_framework_value::DslValue::Bool(false)).expect("a switch").magic_contiguous);
    assert!(set(semio_framework_value::DslValue::String("no".into())).is_none());
    assert!(super::stage(&super::SetPaintTool { name: "sampleAllLayers".into(), value: semio_framework_value::DslValue::Bool(true) }, &config).expect("a switch").sample_all_layers);
}

#[test]
fn the_eyedropper_takes_a_switch_and_one_of_three_sample_sizes() {
    let config = crate::config::RasterConfig::default();
    let stage = |name: &str, value| super::stage(&super::SetPaintTool { name: name.into(), value }, &config);
    assert!(stage("eyedropperSampleAll", semio_framework_value::DslValue::Bool(true)).expect("a switch").eyedropper_sample_all);
    assert_eq!(stage("eyedropperSampleSize", semio_framework_value::DslValue::String("5".into())).expect("a size").eyedropper_sample_size, 5);
    assert!(stage("eyedropperSampleSize", semio_framework_value::DslValue::String("4".into())).is_none());
}
