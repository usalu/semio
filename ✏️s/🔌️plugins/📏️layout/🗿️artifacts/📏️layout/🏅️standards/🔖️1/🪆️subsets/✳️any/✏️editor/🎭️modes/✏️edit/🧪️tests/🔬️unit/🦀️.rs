#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint, preview};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::*;

#[semio_framework_async_macros::async_test]
async fn the_default_layout_lists_both_edit_windows() {
    let json = serde_json::to_string(&layout()).expect("layout json");
    assert!(json.contains(semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT) && json.contains(semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW), "layout must reference both window kinds: {json}");
}

#[test]
fn edit_mode_exposes_its_tools_as_app_tools() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/tools.json")).unwrap();
    let rows = fixture["tools"].as_array().unwrap();
    let ids: Vec<_> = rows.iter().map(|row| row["id"].as_str().unwrap()).collect();
    assert_eq!(definition().tools.iter().map(|tool| tool.as_str()).collect::<Vec<_>>(), ids);
    let definitions = [tools::select::definition(), tools::transform::definition()].into_iter().chain(tools::draw::definitions());
    for (row, tool) in rows.iter().zip(definitions) {
        assert_eq!(row["id"].as_str(), Some(tool.id.as_str()));
        assert_eq!(row["keys"].as_str(), tool.keys.as_deref());
        assert_eq!(row["scope"], "app");
    }
    let utilities = blueprint::definition().utilities;
    for excluded in fixture["blueprintUtilityExcludes"].as_array().unwrap() {
        assert!(!utilities.iter().any(|utility| utility.as_str() == excluded.as_str().unwrap()));
    }
}
