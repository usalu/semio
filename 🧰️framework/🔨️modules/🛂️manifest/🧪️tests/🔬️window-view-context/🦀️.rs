//! 🪟️ Host view projections isolate concrete windows, including windows of the same kind.

use crate::{resolved_host_context_tests::Retiring,ViewModel};

#[semio_framework_async_macros::async_test]
async fn window_view_context_uses_the_addressed_instance() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window-view-context/🔣️.json")).unwrap();
    let view = Retiring::new(serde_json::from_value::<ViewModel>(fixture["view"].clone()).unwrap());
    for key in ["locale", "terminology"] {
        let mut missing = fixture["view"].clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(serde_json::from_value::<ViewModel>(missing).map(Retiring::new).is_err());
    }
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["windowId"].as_str().unwrap();
        let projected = view.for_window_instance(id).map(Retiring::new);
        if case["absent"] == true {
            assert!(projected.is_none());
            continue;
        }
        let projected = projected.unwrap();
        assert_eq!(projected.window_id.as_deref(), Some(id));
        assert_eq!(projected.active_window_kind_id.as_deref(), Some("graph"));
        assert_eq!(projected.active_utility_id.as_deref(), case["activeUtilityId"].as_str());
        if view.active_utility_by_window_id.get(id) == Some(&None) {
            assert_eq!(projected.contextual_utility(), None);
        }
        let oracle = &fixture["view"]["activeUtilityByWindowId"][id];
        assert_eq!(serde_json::to_value(&projected.active_utility_id).unwrap(), *oracle);
        assert_eq!(projected.locale, view.locale);
        assert_eq!(projected.terminology, view.terminology);
        assert_eq!(projected.active_mode_id, view.active_mode_id);
    }
    assert_eq!(view.window_id.as_deref(), Some("left"));
    assert_eq!(view.active_utility_id.as_deref(), Some("pan"));
    let panel = Retiring::new(view.for_panel());
    assert!(panel.window_id.is_none());
    assert!(panel.active_window_kind_id.is_none());
    assert!(panel.active_utility_id.is_none());
    assert_eq!(panel.locale, view.locale);
    assert_eq!(panel.terminology, view.terminology);
    assert_eq!(panel.active_mode_id, view.active_mode_id);
    assert_eq!(panel.active_utility_by_window_id, view.active_utility_by_window_id);
    assert_eq!(panel.focused_window_id, view.focused_window_id, "fails-before: an app-level panel that authors per-window settings loses the pane the user is looking at and retunes the roster's first entry");
    let window_only = Retiring::new(view.for_window_instance("left").unwrap());
    assert_eq!(window_only.focused_window_id, view.focused_window_id, "a windowed projection carries the focused pane alongside its own render target");
    assert!(window_only.active_tool_id.is_none(), "fails-before: windowed dispatch without host overlay drops the armed tool");
    for case in fixture["hostArmed"].as_array().unwrap() {
        let host_tool = case["hostActiveToolId"].as_str();
        let window_id = case["windowId"].as_str();
        let projected = Retiring::new(view.for_host_armed_action(host_tool, window_id).unwrap());
        assert_eq!(projected.active_tool_id.as_deref(), case["activeToolId"].as_str());
        assert_eq!(projected.active_utility_id.as_deref(), case["activeUtilityId"].as_str());
    }
    for case in fixture["inputCases"].as_array().unwrap() {
        let projected = Retiring::new(view.for_host_armed_action(case["tool"].as_str(), case["windowId"].as_str()).unwrap());
        assert_eq!(projected.contextual_utility(), projected.active_utility_id.as_deref());
        assert_eq!(projected.window_input(), case["input"].as_str());
    }
    for row in fixture["panelFocus"].as_array().unwrap() {
        let focused = row["focusedWindowId"].as_str().unwrap();
        let raised = Retiring::new(ViewModel { focused_window_id: Some(focused.to_string()), ..view.clone() });
        let panel = Retiring::new(raised.for_panel());
        assert_eq!(panel.focused_window_id.as_deref(), row["keptFocusedWindowId"].as_str(), "panel focus row {}", row["id"]);
        assert_eq!(panel.window_instances, view.window_instances, "panel focus row {} must not touch the roster", row["id"]);
    }
}

/// 🧰️ Window utility lookup resolves roster identities and never borrows a sibling's overlay.
#[test]
fn window_utility_uses_exact_instance_ownership() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window-view-context/🔣️.json")).unwrap();
    for case in fixture["utilityCases"].as_array().unwrap() {
        let mut input = fixture["view"].clone();
        for (source, target) in [("currentWindowId", "windowId"), ("focusedWindowId", "focusedWindowId"), ("utilities", "activeUtilityByWindowId"), ("windows", "windowInstances")] {
            if let Some(value) = case.get(source) { input[target] = value.clone(); }
        }
        let view = Retiring::new(serde_json::from_value::<ViewModel>(input.clone()).unwrap());
        let owned = Retiring::new(semio_framework_pack_json::from_json_str::<ViewModel>(&input.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let actual = owned.window_utility(case["windowId"].as_str());
        assert_eq!(actual, case["activeUtilityId"].as_str(), "{case}");
        assert_eq!(actual, view.window_utility(case["windowId"].as_str()));
    }
}

/// 🛟️ A section's window reads return both exact map aliases even when a request exits early.
#[test]
fn scoped_window_section_returns_its_original_map_aliases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window-view-context/🔣️.json")).unwrap();
    let view = Retiring::new(serde_json::from_value::<ViewModel>(fixture["view"].clone()).unwrap());
    let utilities = view.active_utility_by_window_id.original_root_identity().unwrap();
    let trace = view.tool_run_trace_cursor_by_window_id.original_root_identity().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["windowId"].as_str().unwrap();
        let read = || {
            let projected = view.scope_window_instance(id)?;
            assert_eq!(projected.active_utility_by_window_id.original_root_identity(), Some(utilities));
            assert_eq!(projected.tool_run_trace_cursor_by_window_id.original_root_identity(), Some(trace));
            assert_eq!(projected.window_id.as_deref(), Some(id));
            assert_eq!(projected.focused_window_id, view.focused_window_id);
            assert_eq!(projected.active_utility_id.as_deref(), case["activeUtilityId"].as_str());
            if view.active_utility_by_window_id.get(id) == Some(&None) {
                return Some(None);
            }
            Some(projected.tool_run_trace_cursor_by_window_id.get(id).map(|cursor| cursor.run))
        };
        assert_eq!(read(), (case["absent"] != true).then(|| case["traceRun"].as_u64()));
        assert_eq!(view.active_utility_by_window_id.original_root_identity(), Some(utilities));
        assert_eq!(view.tool_run_trace_cursor_by_window_id.original_root_identity(), Some(trace));
        assert_eq!(view.window_id.as_deref(), Some("left"));
    }
}
