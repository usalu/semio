//! 🎯️ Window-owned utility and app-wide tool gesture laws.

use semio_s_artifact_puzzle_2d_unit_tests as puzzle;
use puzzle::editor::puzzle2d::snapshot::puzzle2d_active_utility;
use puzzle::editor::puzzle2d::modes::edit::windows::overview::utilities::select as select_utility;
use semio_plugin::kernel::Effect;

/// 🎯️ A 2D window resolves its utility before an app-wide tool.
#[test]
fn gesture_scope_resolver_uses_addressed_utility() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/gesture-scope.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = row["window"].as_str().map(str::to_string);
        view.active_tool_id = row["tool"].as_str().map(str::to_string);
        for id in ["left", "right"] { view.active_utility_by_window_id.insert(id.into(), row[id].as_str().map(str::to_string)); }
        assert_eq!(puzzle2d_active_utility(Some(&view)), row["expected"].as_str().unwrap_or(select_utility::UTILITY_ID));
        std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    }
}

/// 🪟️ Escape clears one utility before disarming the app-wide Fill tool.
#[test]
fn gesture_scope_escape_clears_utility_before_fill() {
    use puzzle::editor::puzzle2d::testkit::{app, close_app, dispatch_in_view, window_view};
    let mut app = app();
    let window = "puzzle2d-abort-owner";
    let mut view = window_view(puzzle::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID, window);
    view.active_tool_id = Some("fill".into());
    view.active_utility_by_window_id.insert(window.into(), Some("brush".into()));
    view.active_utility_id = Some("brush".into());
    for requested_window in [Some(window), None] {
        let result = dispatch_in_view(&mut app, "engagementAbort", None, requested_window, view.clone()).unwrap();
        assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id, utility_id } if window_id == window && utility_id.is_empty())));
        assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })));
    }
    std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    let mut view = window_view(puzzle::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID, window);
    view.active_tool_id = Some("fill".into());
    view.active_utility_by_window_id.insert(window.into(), Some("fill".into()));
    view.active_utility_id = Some("fill".into());
    let collision = dispatch_in_view(&mut app, "engagementAbort", None, Some(window), view.clone()).unwrap();
    assert!(collision.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id, utility_id } if window_id == window && utility_id.is_empty())));
    assert!(!collision.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })));
    let repeat = dispatch_in_view(&mut app, "engagementRepeatLast", None, Some(window), view).unwrap();
    assert!(repeat.requested_effects.is_empty());
    let mut view = window_view(puzzle::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID, window);
    view.active_tool_id = Some("fill".into());
    let result = dispatch_in_view(&mut app, "engagementAbort", None, Some(window), view).unwrap();
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { tool_id } if tool_id.is_empty())));
    close_app(&mut app);
}
