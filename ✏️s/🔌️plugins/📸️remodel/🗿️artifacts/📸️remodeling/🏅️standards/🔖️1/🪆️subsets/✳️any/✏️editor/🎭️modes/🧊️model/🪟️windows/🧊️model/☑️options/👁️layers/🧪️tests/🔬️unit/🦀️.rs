use super::*;
use crate::editor::remodeling::modes::model::windows::model::config::RemodelingModelWindowConfig;

#[semio_framework_async_macros::async_test]
async fn every_layer_gets_its_own_toggle_and_a_default_open_group() {
    let config = RemodelingModelWindowConfig::default();
    let labels = <RemodelingLabels as semio_ui_locale::AppLabels>::labels(semio_ui_locale::Locale::from_language_tag("en-US").expect("declared fixture locale"), semio_ui_locale::Terminology::Native);
    let WindowMeasure::Group { children, default_open, .. } = measure(&config.layers, false, labels) else { panic!("expected a Group measure") };
    assert_eq!(children.len(), 7);
    assert!(children.iter().any(|child| matches!(child, WindowMeasure::Toggle { id, .. } if id == "remodeling-measure-layer-photos")));
    assert_eq!(default_open, Some(true));
}

#[semio_framework_async_macros::async_test]
async fn photo_and_camera_choices_are_independent() {
    let labels = <RemodelingLabels as semio_ui_locale::AppLabels>::labels(semio_ui_locale::Locale::from_language_tag("en-US").expect("locale"), semio_ui_locale::Terminology::Native);
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    for case in cases.as_array().expect("cases") {
        let mut config = RemodelingModelWindowConfig::default();
        config.layers.cameras = case["cameras"].as_bool();
        config.layers.photos = case["photos"].as_bool();
        let WindowMeasure::Group { children, .. } = measure(&config.layers, false, labels) else { panic!("group") };
        for name in ["cameras", "photos"] {
            let id = format!("remodeling-measure-layer-{name}");
            let pressed = children.iter().find_map(|child| match child { WindowMeasure::Toggle { id: actual, pressed, .. } if actual == &id => Some(*pressed), _ => None }).expect("toggle");
            assert_eq!(Some(pressed), case[name].as_bool());
        }
    }
}
