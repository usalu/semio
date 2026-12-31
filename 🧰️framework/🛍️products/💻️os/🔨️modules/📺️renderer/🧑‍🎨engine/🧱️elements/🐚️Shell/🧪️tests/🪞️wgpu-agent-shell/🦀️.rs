//! 🪞️ The WGPU executor on a real `ShellState`, driven by the cases the React executor runs too.

use super::*;
use semio_os_shell::ShellCommand;

#[test]
fn agent_commands_move_the_wgpu_chrome_as_the_shared_cases_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../🖥️shell/🧪️tests/🧫️executor-cases/🔣️.json")).expect("the shared cases are JSON");
    let mut shell = ShellState::new(Vec::new(), String::new(), Locale::En, Terminology::Native);
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("case name");
        let command: ShellCommand = serde_json::from_value(case["command"].clone()).expect(name);
        let mut pointer_ctx = PointerCtx::of(&mut shell);
        let outcome = semio_framework_async::block_on(pointer_ctx.as_frame_pumps().execute_agent_shell_command(command));
        let fault = outcome.err().map(|fault| fault.split(':').next().unwrap_or_default().to_string());
        assert_eq!(fault.as_deref(), case["fault"].as_str(), "{name}");
        let observed = serde_json::to_value(pointer_ctx.as_frame_pumps().observed_shell_state()).expect("shell state serializes");
        for (pointer, expected) in case["expect"].as_object().into_iter().flatten() {
            assert_eq!(observed.pointer(pointer), Some(expected), "{name} {pointer}");
        }
    }
}

#[test]
fn editor_targets_require_their_live_owner_and_declared_arguments() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../../🏛️ShellHost/🪞️agent-shell-state/🧪️tests/editor-targets.json")).unwrap();
    let mut shell = semio_renderer_wgpu_fixtures::shell::split_pane_shell();
    for mut row in cases {
        let Some(id) = row["commandId"].as_str() else { continue };
        if !id.starts_with("os") { continue; }
        let allowed = row.as_object_mut().unwrap().remove("allowed").unwrap().as_bool().unwrap();
        let command = serde_json::from_value(row.clone()).unwrap();
        let mut ctx = PointerCtx::of(&mut shell);
        let outcome = semio_framework_async::block_on(ctx.as_frame_pumps().execute_agent_shell_command(command));
        assert_eq!(outcome.is_ok(), allowed, "{row}: {outcome:?}");
    }
    let valid = ShellCommand::SetActiveTool { tool_id: Some("paintBrush".into()) };
    let mut ctx = PointerCtx::of(&mut shell);
    let mut host = ctx.as_frame_pumps();
    semio_framework_async::block_on(host.execute_agent_shell_command(valid)).unwrap();
    let before = serde_json::to_value(host.observed_shell_state()).unwrap();
    for command in [
        ShellCommand::SetActiveTool { tool_id: Some("foreign".into()) },
        ShellCommand::SetActiveUtility { window_id: "missing".into(), utility_id: Some("pane.brush".into()) },
        ShellCommand::SetActiveUtility { window_id: "pane-top".into(), utility_id: Some("foreign".into()) },
        ShellCommand::SetActionPaneFolded { window_id: "missing".into(), folded: true },
        ShellCommand::SetActionPaneExpanded { window_id: "pane-top".into(), action_id: Some("foreign".into()) },
        ShellCommand::StageActionArg { window_id: "pane-top".into(), action_id: "foreign".into(), arg_id: "name".into(), value: serde_json::json!("A") },
    ] {
        let fault = semio_framework_async::block_on(host.execute_agent_shell_command(command)).unwrap_err();
        assert_eq!(fault, "shell.unknown-target");
        assert_eq!(serde_json::to_value(host.observed_shell_state()).unwrap(), before);
    }
}

#[test]
fn the_agent_tool_follows_app_focus_without_touching_the_primary_register() {
    let mut shell = semio_renderer_wgpu_fixtures::shell::split_pane_shell();
    let mut guest = shell.docs.session.as_ref().unwrap().clone();
    guest.instance_id += 1;
    guest.view_state.window_id = Some("pane-detached".into());
    guest.view_state.focused_window_id = Some("pane-detached".into());
    guest.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "pane-detached".into(), window_kind_id: "main".into() }];
    shell.plugins.space_mode = true;
    shell.docs.spawned_session = Some(guest);
    shell.windows.active_window_id = Some("pane-detached".into());
    let mut ctx = PointerCtx::of(&mut shell);
    let mut host = ctx.as_frame_pumps();
    semio_framework_async::block_on(host.execute_agent_shell_command(ShellCommand::SetActiveTool { tool_id: Some("paintBrush".into()) })).unwrap();
    assert_eq!(host.observed_shell_state().active_tool_id.as_deref(), Some("paintBrush"));
    assert_eq!(host.docs.session.as_ref().unwrap().view_state.active_tool_id, None);
    assert_eq!(host.docs.spawned_session.as_ref().unwrap().view_state.active_tool_id.as_deref(), Some("paintBrush"));
}

/// 🪟️ Focused input addresses follow the committed dock from initial mount to hosted retirement.
#[test]
fn mounted_input_owner_uses_concrete_dock_windows() {
    let mut shell = semio_renderer_wgpu_fixtures::shell::split_pane_shell();
    let primary_id = shell.docs.session.as_ref().unwrap().instance_id;
    assert_eq!(shell.dock.mounted_window(&shell.docs, &shell.plugins, "pane-top").map(|(owner, _)| owner.instance_id), Some(primary_id));
    assert_eq!(shell.dock.input_session(&shell.docs, None, &shell.plugins).map(|owner| owner.instance_id), Some(primary_id));
    assert_eq!(shell.dock.input_session(&shell.docs, Some("pane-top"), &shell.plugins).map(|owner| owner.instance_id), Some(primary_id));
    let mut guest = shell.docs.session.as_ref().unwrap().clone();
    guest.instance_id += 1;
    guest.view_state.window_id = Some("pane-detached".into());
    guest.view_state.focused_window_id = Some("pane-detached".into());
    guest.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "pane-detached".into(), window_kind_id: "main".into() }];
    let guest_id = guest.instance_id;
    shell.plugins.space_mode = true;
    shell.docs.replace_spawned_session(Some(guest));
    assert_eq!(shell.dock.mounted_window(&shell.docs, &shell.plugins, "pane-detached").map(|(owner, _)| owner.instance_id), Some(guest_id));
    assert!(shell.dock.mounted_window(&shell.docs, &shell.plugins, "spawned").is_none());
    shell.docs.spawned_session.as_mut().unwrap().view_state.window_instances.clear();
    assert!(shell.dock.mounted_window(&shell.docs, &shell.plugins, "pane-detached").is_none());
    assert!(shell.dock.input_session(&shell.docs, Some("pane-detached"), &shell.plugins).is_none());
    assert_eq!(shell.dock.mounted_window(&shell.docs, &shell.plugins, "pane-top").map(|(owner, _)| owner.instance_id), Some(primary_id));
}
