use super::*;

#[test]
fn dwg_window_scope_resolves_the_addressed_canvas_utility() {
    let rows = semio_framework_pack_json::parse(include_str!("scope.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        for (id, kind) in [("left", WINDOW_KIND_ID), ("right", WINDOW_KIND_ID), ("side", "dwg-layers")] {
            view.window_instances.push(semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() });
        }
        view.window_id = row.get("window").and_then(|v| v.as_str()).map(str::to_string);
        view.focused_window_id = row.get("focused").and_then(|v| v.as_str()).map(str::to_string);
        view.active_utility_id = row.get("projected").and_then(|v| v.as_str()).map(str::to_string);
        view.active_tool_id = row.get("tool").and_then(|v| v.as_str()).map(str::to_string);
        for id in ["left", "right"] {
            if let Some(value) = row.get("selection").and_then(|v| v.get(id)) {
                view.active_utility_by_window_id.insert(id.into(), value.as_str().map(str::to_string));
            }
        }
        assert_eq!(canvas_window(&view), row.get("canvas").and_then(|v| v.as_str()));
        assert_eq!(active_gesture(&view).as_deref(), row.get("utility").and_then(|v| v.as_str()));
        let command = semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(DwgEditorCommand { action: "canvasPointerDown".into(), payload: "{}".into() });
        let target = <crate::editor::dwg_ac1024::DwgAc1024Editor as semio_plugin::ArtifactEditor>::retained_window_transient_target(&command, Some(&view)).unwrap();
        assert_eq!(target, row.get("canvas").and_then(|v| v.as_str()).map(|id| (id, WINDOW_KIND_ID)));
        type Editor = crate::editor::dwg_ac1024::DwgAc1024Editor;
        type App = semio_plugin::EditorApp<Editor>;
        for body in ["dwg-layers", "dwg-properties", "dwg-drawing"] {
            let expected = row.get("canvas").and_then(|v| v.as_str()).map(|id| (id, WINDOW_KIND_ID));
            assert_eq!(<Editor as semio_plugin::ArtifactEditor>::render_window_transient_target(body, &view), expected);
            assert_eq!(<App as semio_plugin::ArtifactApp>::render_window_transient_target(body, &view), expected);
        }
        assert_eq!(<App as semio_plugin::ArtifactApp>::render_window_transient_target(WINDOW_KIND_ID, &view), None);
        std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    }
}

#[test]
fn dwg_window_scope_preserves_sibling_gestures_across_alternating_actions() {
    let rows = semio_framework_pack_json::parse(include_str!("sessions.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let snapshot = semio_s_artifact_stdio_dwg_examples::examples::demo::snapshot();
    let mut states = std::collections::BTreeMap::<String, String>::new();
    for row in rows.as_array().unwrap() {
        let id = row.get("window").and_then(|v| v.as_str()).unwrap();
        let tool = row.get("tool").and_then(|v| v.as_str()).unwrap();
        let action = row.get("action").and_then(|v| v.as_str()).unwrap();
        let payload = semio_framework_pack_json::to_string(row.get("args").unwrap());
        let command = DwgEditorCommand { action: action.into(), payload };
        let mut session = DwgSession::decode(states.get(id).map_or("", String::as_str));
        run(&snapshot, &[], &mut session, Some(tool), &command).unwrap();
        states.insert(id.into(), session.encode());
        for (window, field) in [("left", "leftPress"), ("right", "rightPress")] {
            let actual = DwgSession::decode(states.get(window).map_or("", String::as_str));
            assert_eq!(actual.press.is_some(), row.get(field).and_then(|v| v.as_bool()).unwrap());
        }
    }
}

#[test]
fn dwg_window_scope_catalog_and_effects_follow_their_owners() {
    let rows = semio_framework_pack_json::parse(include_str!("catalog.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let expected = |name| rows.get(name).unwrap().as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!(utilities().iter().map(|utility| utility.id.as_str()).collect::<Vec<_>>(), expected("utilities"));
    assert_eq!(tools().iter().map(|tool| tool.id.as_str()).collect::<Vec<_>>(), expected("tools"));
    let manifest = crate::editor::dwg_ac1024::create_dwg_ac1024_editor();
    let mode = manifest.modes.iter().find(|mode| mode.id == "edit").unwrap();
    assert_eq!(mode.tools.iter().map(|tool| tool.as_str()).collect::<Vec<_>>(), expected("tools"));
    assert_eq!(manifest.tools.iter().map(|tool| tool.id.as_str()).collect::<Vec<_>>(), expected("tools"));
    let canvas = manifest.window_kinds.iter().find(|window| window.id == WINDOW_KIND_ID).unwrap();
    assert_eq!(canvas.utilities.iter().map(|utility| utility.as_str()).collect::<Vec<_>>(), expected("utilities"));
    assert!(canvas.initial_utility_id.is_none());
    for id in expected("utilities") {
        let id = *interaction::TOOLS.iter().find(|candidate| **candidate == id).unwrap();
        let outcome = DwgOutcome { requests: vec![DwgHostRequest::ArmTool(id)], ..DwgOutcome::default() };
        let emit = emission(outcome, Some("left"), |mutation| mutation);
        assert!(matches!(emit.effects.as_slice(), [Effect::SetActiveUtility { window_id, utility_id }] if window_id == "left" && utility_id == id));
    }
    for id in expected("tools") {
        let id = *interaction::TOOLS.iter().find(|candidate| **candidate == id).unwrap();
        let outcome = DwgOutcome { requests: vec![DwgHostRequest::ArmTool(id)], ..DwgOutcome::default() };
        let emit = emission(outcome, Some("right"), |mutation| mutation);
        assert!(matches!(emit.effects.as_slice(), [Effect::SetActiveTool { tool_id }, Effect::SetActiveUtility { window_id, utility_id }] if tool_id == id && window_id == "right" && utility_id.is_empty()));
    }
}

#[test]
fn dwg_window_scope_registry_rejects_foreign_and_unowned_targets() {
    let mut registry = semio_plugin::WindowTransientOwnerRegistry::default();
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_instances.push(semio_plugin::ViewWindowInstance { id: "side".into(), window_kind_id: "dwg-layers".into() });
    view.window_instances.push(semio_plugin::ViewWindowInstance { id: "canvas".into(), window_kind_id: WINDOW_KIND_ID.into() });
    view.window_id = Some("side".into());
    for (id, kind, expected) in [("outside", WINDOW_KIND_ID, "window-transient.render-target"), ("canvas", "foreign", "window-transient.render-kind"), ("canvas", WINDOW_KIND_ID, "window-transient.render-owner")] {
        let error = registry.capture_for_render(&view, Some((id, kind))).err().map(|fault| fault.code.0);
        assert_eq!(error.as_deref(), Some(expected));
    }
    assert!(registry.capture_for_render(&view, None).unwrap().is_none());
}

/// 🪟️ Each command's declared session lane belongs to its addressed canvas.
#[test]
fn dwg_commands_publish_the_canvas_session_to_the_window_lane() {
    for contract in PUBLICATION_CONTRACTS {
        assert!(contract.lanes.contains(&ArtifactToolPublicationLane::WindowTransient), "{}", contract.tool_id);
        assert!(!contract.lanes.contains(&ArtifactToolPublicationLane::Transient), "{}", contract.tool_id);
    }
    let rows = semio_framework_pack_json::parse(include_str!("lanes.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.as_array().unwrap() {
        let id = row.get("id").and_then(|value| value.as_str()).unwrap();
        let contract = PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == id).unwrap();
        assert_eq!(contract.lanes.contains(&ArtifactToolPublicationLane::Artifact), row.get("artifact").and_then(|value| value.as_bool()).unwrap(), "{id}");
    }
}
