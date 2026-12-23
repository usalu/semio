use super::*;

#[semio_framework_async_macros::async_test]
async fn the_default_layout_lists_both_edit_windows() {
    let json = semio_framework_pack_json::to_json_string(&layout());
    assert!(json.contains(crate::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE) && json.contains(crate::modes::edit::windows::navigator::RASTER_PLAY_WINDOW_NAVIGATOR), "layout must reference both window kinds: {json}");
}

#[semio_framework_async_macros::async_test]
async fn edit_mode_exposes_app_tools() {
    let fixture = include_str!("../🧫️fixtures/tools.json");
    let expected: Vec<String> = semio_framework_pack_json::from_json_str(fixture, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let oracle: Vec<String> = serde_json::from_str(fixture).unwrap();
    assert_eq!(expected, oracle);
    let mode = definition();
    let actual: Vec<_> = mode.tools.iter().map(|tool| tool.as_str()).collect();
    assert_eq!(actual, expected.iter().map(String::as_str).collect::<Vec<_>>());
}

#[semio_framework_async_macros::async_test]
async fn shared_paint_settings_follow_the_app_tools() {
    let fixture = include_str!("../🧫️fixtures/tool-options.json");
    let contract: Vec<(String, Vec<String>)> = semio_framework_pack_json::from_json_str(
        fixture, semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap();
    let oracle: Vec<(String, Vec<String>)> = serde_json::from_str(fixture).unwrap();
    assert_eq!(contract, oracle);
    let config = crate::config::RasterConfig { paint_target: "mask".into(), mask_value: 96, ..Default::default() };
    let labels = &crate::terminology::RasterPlayLabels::NATIVE_DE;
    for (tool, expected) in contract {
        let options = super::tools::measures(&tool, &config, labels);
        let mut actions = Vec::new();
        for group in options {
            let semio_plugin::WindowMeasure::Group { children, active_utility_id, .. } = group else { panic!("tool group") };
            assert!(active_utility_id.is_none());
            let mut pending = std::collections::VecDeque::from(children);
            while let Some(child) = pending.pop_front() {
                match child {
                    semio_plugin::WindowMeasure::Slider { on_change, .. } |
                    semio_plugin::WindowMeasure::Select { on_change, .. } |
                    semio_plugin::WindowMeasure::Toggle { on_change, .. } => actions.push(on_change.action),
                    semio_plugin::WindowMeasure::Group { children, .. } => children.into_iter().rev().for_each(|nested| pending.push_front(nested)),
                    _ => panic!("tool option"),
                }
            }
        }
        assert_eq!(actions, expected, "{tool}");
    }
}
