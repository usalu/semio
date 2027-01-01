/// 🎯️ Focus window of kind: the one `focusWindow` verb opens a closed window, raises an open one, moves the keyboard focus into it and announces it in the interface language; a kind the app never declared is refused and announced.

fn focus_window_shell() -> semio_renderer_wgpu_shell_state::ShellState {
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️focus-window-of-kind/🔣️.json")).unwrap();
    let mut shell = host_test_shell();
    let prototype = shell.docs.session.as_ref().unwrap().app.window_kinds.first().clone();
    let kinds = law["windowKinds"].as_array().unwrap().iter().map(|row| {
        let mut kind = prototype.clone();
        kind.id = row["id"].as_str().unwrap().into();
        kind.label = LocalizedLabel::native(row["label"]["en"].as_str().unwrap(), row["label"]["de"].as_str().unwrap());
        kind
    });
    shell.docs.session.as_mut().unwrap().app.window_kinds = WindowKinds::try_from(kinds.collect::<Vec<_>>()).unwrap();
    let open = law["initiallyOpen"][0].as_str().unwrap().to_string();
    let initial = WindowLayout { root: semio_renderer_wgpu_dock::dock_node_to_layout_root(&semio_renderer_wgpu_dock::DockNode::Stack { windows: vec![semio_renderer_wgpu_dock::DockStackTab::new(open.clone())], active: open.clone() }) };
    shell.docs.session.as_mut().unwrap().app.default_layout = Some(initial.clone());
    shell.dock.layout_override = Some(initial);
    shell.windows.active_window_id = Some(open);
    SessionCtx::of(&mut shell).sync_dock();
    shell
}

fn focus_window_action(kind: &str) -> ActionDescriptor {
    ActionDescriptor { controller_id: "framework".into(), action: semio_framework::FOCUS_WINDOW_ACTION_ID.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "windowKindId": kind }) }
}

fn mounted(shell: &semio_renderer_wgpu_shell_state::ShellState) -> Vec<String> {
    shell.dock.dock.window_instances().into_iter().map(|(id, _)| id).collect()
}

/// 🧭️ A hosted focus request cannot select or open a primary window of the same kind.
#[test]
fn owned_focus_uses_the_mounted_hosted_pane() {
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️focus-window-of-kind/🔣️.json")).unwrap();
    let fixture = &law["hosted"];
    let mut shell = focus_window_shell();
    install_device_layouts(&mut shell, &law, true);
    let mut hosted = shell.docs.session.clone().unwrap();
    hosted.instance_id += 1;
    let pane = fixture["pane"].as_str().unwrap();
    hosted.view_state.window_id = Some(pane.into());
    hosted.view_state.focused_window_id = Some(pane.into());
    hosted.view_state.window_instances = vec![semio_framework::ViewWindowInstance {
        id: pane.into(), window_kind_id: fixture["kind"].as_str().unwrap().into(),
    }];
    let owner = (hosted.plugin_id.clone(), hosted.instance_id);
    let controller = hosted.app.controller_id.clone();
    shell.docs.replace_spawned_session(Some(hosted));
    shell.plugins.space_mode = true;
    let focus = |shell: &mut semio_renderer_wgpu_shell_state::ShellState, kind: &str, fallback: Option<&str>| {
        let args = semio_renderer_wgpu_host_base::action_args_json!({ "windowKindId": kind, "fallbackWindowKindId": fallback });
        let action = ActionDescriptor { controller_id: controller.clone(), action: semio_framework::FOCUS_WINDOW_ACTION_ID.into(), args };
        semio_framework_async::block_on(ActionsCtx::of(shell).dispatch_action_for_owner(action, Some(owner.clone())))
    };
    for row in fixture["cases"].as_array().unwrap() {
        present_as(&mut shell, row["device"].as_str().unwrap());
        shell.windows.active_window_id = Some("a".into());
        shell.chrome.chrome_build.transient_notice = None;
        let target = row["target"].as_str();
        let opened = row["opened"].as_bool().unwrap();
        let result = focus(&mut shell, row["requested"].as_str().unwrap(), row["fallback"].as_str());
        assert_eq!(result.is_ok(), target.is_some(), "{row}");
        SessionCtx::of(&mut shell).sync_dock();
        assert_eq!(shell.windows.active_window_id.as_deref(), Some(if target.is_some() && !opened { pane } else { "a" }), "{row}");
        assert_eq!(shell.chrome.transient_notice().and_then(|notice| notice.code.as_deref()), row["notice"].as_str(), "{row}");
        let workspace = shell.dock.hosted_workspace.as_mut().unwrap();
        let candidate = workspace.pending.take();
        assert_eq!(candidate.is_some(), opened, "{row}");
        if let Some(candidate) = candidate {
            assert_eq!(candidate.active_window_id.as_deref().and_then(|id| candidate.window_kind_id(id)), target, "{row}");
        }
        workspace.pending_authored_ids = None;
        assert_eq!(mounted(&shell), ["a"]);
    }
    present_as(&mut shell, "desktop");
    focus(&mut shell, "a", None).unwrap();
    shell.docs.spawned_session.as_mut().unwrap().view_state.window_instances.clear();
    SessionCtx::of(&mut shell).sync_dock();
    assert_eq!(shell.windows.active_window_id.as_deref(), Some(pane));
    assert!(shell.docs.input_session(Some(pane), &shell.plugins).is_none());
}

#[test]
fn palette_and_menu_window_rows_keep_their_declaring_program() {
    let mut shell = focus_window_shell();
    let mut hosted = shell.docs.session.clone().unwrap();
    hosted.instance_id += 1;
    hosted.view_state.window_id = Some("hosted-pane".into());
    hosted.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "hosted-pane".into(), window_kind_id: "a".into() }];
    shell.docs.replace_spawned_session(Some(hosted));
    shell.windows.active_window_id = Some("hosted-pane".into());
    let index = SessionCtx::of(&mut shell).filtered_search_items().iter().position(|row| row.id == "window.b").unwrap();
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).activate_search_item(index)).is_ok());
    assert!(shell.dock.hosted_workspace.as_ref().is_some_and(|workspace| workspace.pending.is_some()));
    shell.dock.hosted_workspace.as_mut().unwrap().pending = None;
    assert_eq!(mounted(&shell), ["a"]);
    let window = shell.dock.menu_window(&shell.docs, &shell.windows, &shell.plugins, None);
    let menu = shell.docs.menu_bar_menus(window, &shell.chrome, &shell.plugins, &shell.prefs);
    let row = menu.into_iter().flat_map(|group| group.sections).flatten().find(|row| row.item.id == "window.a").unwrap();
    let descriptor = row.item.dispatch_action.unwrap();
    shell.windows.active_window_id = Some("a".into());
    semio_framework_async::block_on(PointerCtx::of(&mut shell).activate_menu_descriptor(descriptor.clone())).unwrap();
    assert_eq!(shell.windows.active_window_id.as_deref(), Some("hosted-pane"));
    shell.docs.replace_spawned_session(None);
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).activate_menu_descriptor(descriptor)).is_err());
    assert_eq!(mounted(&shell), ["a"]);
}

#[test]
fn opening_a_window_matches_the_shared_layout_shares() {
    use semio_ui_layout::layout::{Axis, WindowLayoutNode as Node};
    use ui_contract::window_layout_ops::{collect_window_ids, open_window_to_right};
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️focus-window-of-kind/🔣️.json")).unwrap();
    let window = |id: &str| Node::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None };
    let layout = |rows: &Value| {
        let mut children: Vec<Node> = rows.as_array().unwrap().iter().map(|row| {
            let id = row[0].as_str().unwrap();
            Node::Stack { size: row[1].as_f64(), children: vec![window(id)], active_window_id: Some(id.into()) }
        }).collect();
        match children.len() {
            0 => Node::Stack { size: None, children, active_window_id: None },
            1 => children.remove(0),
            _ => Node::Split { axis: Axis::Horizontal, size: None, children },
        }
    };
    for row in law["openingShares"].as_array().unwrap() {
        let result = open_window_to_right(layout(&row["current"]), &window(row["window"].as_str().unwrap()), Some(&layout(&row["declared"])));
        let panes = match &result { Node::Split { children, .. } => children.as_slice(), _ => std::slice::from_ref(&result) };
        let shares: Vec<Value> = panes.iter().map(|pane| {
            let size = match pane { Node::Stack { size, .. } | Node::Split { size, .. } => size.unwrap_or(1.0), _ => 1.0 };
            serde_json::json!([collect_window_ids(pane)[0], (size * 10_000.0).round() / 10_000.0])
        }).collect();
        assert_eq!(shares.as_slice(), row["expected"].as_array().unwrap().as_slice(), "{}", row["name"]);
    }
}

#[test]
fn a_deferred_close_cannot_retire_a_reopened_window() {
    let mut shell = focus_window_shell();
    let initial = SessionCtx::of(&mut shell).capture_dock_window_close("a", "ui.window.close").unwrap();
    assert!(SessionCtx::of(&mut shell).dock_window_retirement_event(&initial).is_some());
    shell.windows.window_control_mounts.retire("a");
    shell.windows.window_control_mounts.admit("a");
    assert!(SessionCtx::of(&mut shell).dock_window_retirement_event(&initial).is_none());
    let current = SessionCtx::of(&mut shell).capture_dock_window_close("a", "ui.window.close").unwrap();
    assert!(SessionCtx::of(&mut shell).dock_window_retirement_event(&current).is_some());
    assert!(shell.settle.reserve_window_close(initial));
    assert!(shell.settle.reserve_window_close(current));
    assert_eq!(shell.settle.deferred_window_closes.len(), 2);
}

#[test]
fn live_view_roster_tracks_only_open_windows_and_normalizes_stale_focus() {
    let mut shell = focus_window_shell();
    let view = |shell: &mut semio_renderer_wgpu_shell_state::ShellState| {
        let session = shell.docs.session.as_ref().unwrap().clone();
        SessionCtx::of(shell).live_view_state(&session)
    };
    let first = view(&mut shell);
    assert_eq!(first.window_instances.iter().map(|instance| instance.id.as_str()).collect::<Vec<_>>(), ["a"]);
    shell.windows.active_window_id = Some("b".into());
    let stale = view(&mut shell);
    assert_eq!(stale.focused_window_id.as_deref(), Some("a"));
    shell.dock.focus_window_of_kind(&shell.docs, "b", &mut shell.windows, &mut shell.settle).unwrap();
    let opened = view(&mut shell);
    assert_eq!(opened.window_instances.iter().map(|instance| instance.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(opened.focused_window_id.as_deref(), Some("b"));
    assert!(SessionCtx::of(&mut shell).close_dock_window("b"));
    let closed = view(&mut shell);
    assert_eq!(closed.window_instances.iter().map(|instance| instance.id.as_str()).collect::<Vec<_>>(), ["a"]);
    assert_eq!(closed.focused_window_id.as_deref(), Some("a"));
    assert!(shell.windows.window_topology_refresh_owed);
    assert!(shell.settle.owed_refresh_scope.wants_window_body("any-body"));
}

#[test]
fn declared_command_context_preserves_the_origin_and_rejects_closed_windows() {
    let mut shell = focus_window_shell();
    shell.dock.focus_window_of_kind(&shell.docs, "b", &mut shell.windows, &mut shell.settle).unwrap();
    let session = shell.docs.session.as_ref().unwrap().clone();
    let action = ActionDescriptor { controller_id: session.app.controller_id.clone(), action: "recenterComposite".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "windowId": "a" }) };
    let (view, arguments) = ActionsCtx::of(&mut shell).command_action_context(&session, &action).unwrap();
    assert_eq!(view.window_id.as_deref(), Some("a"));
    assert_eq!(view.active_window_kind_id.as_deref(), Some("a"));
    assert_eq!(view.focused_window_id.as_deref(), Some("b"));
    assert_eq!(view.window_instances.iter().map(|instance| instance.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(arguments.get("windowId").and_then(|value| value.as_str()), Some("a"));
    assert!(SessionCtx::of(&mut shell).close_dock_window("a"));
    assert!(ActionsCtx::of(&mut shell).command_action_context(&session, &action).is_err());
}

#[test]
fn focusing_a_closed_window_kind_opens_it_and_an_open_one_is_only_raised() {
    use semio_renderer_wgpu_shell_dock::WindowKindFocus;
    let mut shell = focus_window_shell();
    assert_eq!(mounted(&shell), ["a"]);
    let opened = shell.dock.focus_window_of_kind(&shell.docs, "b", &mut shell.windows, &mut shell.settle);
    assert_eq!(opened, Ok(WindowKindFocus::Opened { window_id: "b".into() }));
    assert_eq!(mounted(&shell).len(), 2);
    assert_eq!(shell.windows.active_window_id.as_deref(), Some("b"));
    assert_eq!(shell.dock.dock.active_window_id.as_deref(), Some("b"));
    assert!(shell.dock.layout_override.is_some(), "an opened window is remembered in the layout");
    shell.windows.active_window_id = Some("a".into());
    shell.dock.dock.sync_active_window("a");
    let raised = shell.dock.focus_window_of_kind(&shell.docs, "b", &mut shell.windows, &mut shell.settle);
    assert_eq!(raised, Ok(WindowKindFocus::Raised { window_id: "b".into() }));
    assert_eq!(mounted(&shell).len(), 2, "raising never opens a second instance");
    assert_eq!(shell.windows.active_window_id.as_deref(), Some("b"));
    assert_eq!(shell.dock.dock.active_window_id.as_deref(), Some("b"));
    let refused = shell.dock.focus_window_of_kind(&shell.docs, "undeclared", &mut shell.windows, &mut shell.settle);
    assert!(refused.is_err_and(|reason| reason.contains("not declared")));
    assert_eq!(shell.windows.active_window_id.as_deref(), Some("b"), "a refusal leaves the focus where it was");
}

#[test]
fn the_focus_window_action_moves_the_keyboard_ring_into_the_window_and_announces_it_in_both_languages() {
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️focus-window-of-kind/🔣️.json")).unwrap();
    assert_eq!(law["action"], semio_framework::FOCUS_WINDOW_ACTION_ID);
    assert_eq!(law["argument"], semio_framework::FOCUS_WINDOW_ARG_KIND);
    let dispatch = |shell: &mut semio_renderer_wgpu_shell_state::ShellState, kind: &str| semio_framework_async::block_on(semio_renderer_wgpu_shell_actions::ActionsCtx::of(shell).dispatch_action(focus_window_action(kind)));
    let expected = |locale: &str, outcome: &str| law["announcements"].as_array().unwrap().iter().find(|row| row["locale"] == locale && row["outcome"] == outcome).unwrap().clone();
    for locale in ["en", "de"] {
        let mut shell = focus_window_shell();
        shell.prefs.locale_id = locale.into();
        shell.input.accessibility_focused_control_id = Some("shell.search.toggle".into());
        dispatch(&mut shell, "b").expect("a declared kind is focused");
        assert_eq!(shell.input.accessibility_focused_control_id, None, "{locale}: no chrome control keeps the keyboard focus");
        assert_eq!(shell.windows.active_window_id.as_deref(), Some("b"));
        let row = expected(locale, "opened");
        let notice = shell.chrome.transient_notice().expect("the focus is announced");
        assert_eq!((notice.message.as_str(), notice.code.as_deref()), (row["message"].as_str().unwrap(), row["code"].as_str()), "{locale}");
        assert!(matches!(notice.severity, semio_framework::Severity::Info), "{locale}: a focus is a polite status");
        shell.windows.active_window_id = Some("a".into());
        dispatch(&mut shell, "b").expect("an open window is raised");
        assert_eq!(shell.chrome.transient_notice().map(|notice| notice.message.as_str()), expected(locale, "raised")["message"].as_str(), "{locale}");
        let mut closed = focus_window_shell();
        closed.prefs.locale_id = locale.into();
        closed.docs.session.as_mut().unwrap().app.window_kinds = WindowKinds::try_from(vec![closed.docs.session.as_ref().unwrap().app.window_kinds.first().clone()]).unwrap();
        assert!(dispatch(&mut closed, "b").is_err(), "{locale}: an undeclared kind is refused");
        let row = expected(locale, "refused");
        let notice = closed.chrome.transient_notice().expect("the refusal is announced");
        assert_eq!((notice.message.as_str(), notice.code.as_deref()), (row["message"].as_str().unwrap(), row["code"].as_str()), "{locale}");
        assert!(matches!(notice.severity, semio_framework::Severity::Warning), "{locale}");
    }
    for key in ["window.focus.raised", "window.focus.opened", "window.focus.refused"] {
        for german in [false, true] {
            assert!(shell_chrome_string(key, german).contains("{name}"), "{key} is a template in both languages");
        }
    }
}

fn install_device_layouts(shell: &mut semio_renderer_wgpu_shell_state::ShellState, law: &Value, with_device_layouts: bool) {
    let layouts = law["deviceLayouts"].as_array().unwrap().iter().filter(|_| with_device_layouts).map(|row| {
        let kinds: Vec<String> = row["kinds"].as_array().unwrap().iter().map(|kind| kind.as_str().unwrap().to_string()).collect();
        let id = row["id"].as_str().unwrap();
        semio_ui_declaration::layout::create_named_layout(id, semio_ui_locale::LocalizedLabel::data(id), semio_ui_declaration::layout::create_stack_layout(&kinds, None), "builtin", None, None)
    });
    shell.docs.session.as_mut().unwrap().app.named_layouts = layouts.collect();
}

fn present_as(shell: &mut semio_renderer_wgpu_shell_state::ShellState, device: &str) {
    shell.chrome.screen_w = if device == "mobile" { 375.0 } else { 1280.0 };
    shell.chrome.chrome_build.preferences.ui_layout = if device == "tablet" { "tablet".to_string() } else { "desktop".to_string() };
}

#[test]
fn a_window_kind_missing_from_the_device_layout_maps_to_its_stand_in_or_is_refused_like_the_language_agnostic_rows() {
    use semio_renderer_wgpu_shell_dock::{FocusDevice, resolve_device_window_kind};
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️focus-window-of-kind/🔣️.json")).unwrap();
    for row in law["deviceRows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let device = FocusDevice::parse(row["device"].as_str().unwrap()).unwrap();
        let mut shell = focus_window_shell();
        install_device_layouts(&mut shell, &law, row["withoutDeviceLayouts"] != true);
        let requested = row["requested"].as_str().unwrap();
        let fallback = row["fallback"].as_str();
        let layouts = &shell.docs.session.as_ref().unwrap().app.named_layouts;
        let available = semio_renderer_wgpu_shell_dock::device_layout_window_kinds(layouts, device);
        assert_eq!(resolve_device_window_kind(available.as_deref(), requested, fallback).as_deref(), row["target"].as_str(), "{id}: the pure resolver agrees");
    }
}

#[test]
fn the_focus_window_action_lands_on_the_device_stand_in_and_announces_an_unavailable_kind_in_both_languages() {
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️focus-window-of-kind/🔣️.json")).unwrap();
    let dispatch = |shell: &mut semio_renderer_wgpu_shell_state::ShellState, kind: &str, fallback: Option<&str>| {
        let args = match fallback {
            Some(stand_in) => semio_renderer_wgpu_host_base::action_args_json!({ "windowKindId": kind, "fallbackWindowKindId": stand_in }),
            None => semio_renderer_wgpu_host_base::action_args_json!({ "windowKindId": kind }),
        };
        let action = ActionDescriptor { controller_id: "framework".into(), action: semio_framework::FOCUS_WINDOW_ACTION_ID.into(), args };
        semio_framework_async::block_on(semio_renderer_wgpu_shell_actions::ActionsCtx::of(shell).dispatch_action(action))
    };
    assert_eq!(law["fallbackArgument"], semio_framework::FOCUS_WINDOW_ARG_FALLBACK);
    for row in law["unavailable"].as_array().unwrap() {
        let (locale, device) = (row["locale"].as_str().unwrap(), row["device"].as_str().unwrap());
        let mut shell = focus_window_shell();
        install_device_layouts(&mut shell, &law, true);
        present_as(&mut shell, device);
        shell.prefs.locale_id = locale.into();
        assert!(dispatch(&mut shell, row["kind"].as_str().unwrap(), None).is_err(), "{locale} {device}: no stand-in, no window");
        let notice = shell.chrome.transient_notice().expect("the refusal is announced");
        assert_eq!((notice.message.as_str(), notice.code.as_deref()), (row["message"].as_str().unwrap(), row["code"].as_str()), "{locale} {device}");
        assert!(matches!(notice.severity, semio_framework::Severity::Warning));
        assert_eq!(mounted(&shell), ["a"], "{locale} {device}: a refused focus opens nothing");
    }
    for device in ["mobile", "tablet"] {
        let mut shell = focus_window_shell();
        install_device_layouts(&mut shell, &law, true);
        present_as(&mut shell, device);
        dispatch(&mut shell, "a", Some("c")).expect("the stand-in is focused");
        assert_eq!(shell.windows.active_window_id.as_deref(), Some("c"), "{device}");
        assert!(mounted(&shell).contains(&"c".to_string()) && !mounted(&shell).iter().any(|id| id == "b"), "{device}: only the stand-in opens");
    }
    let mut desktop = focus_window_shell();
    install_device_layouts(&mut desktop, &law, true);
    present_as(&mut desktop, "desktop");
    dispatch(&mut desktop, "a", Some("c")).expect("the desktop layout holds the requested kind");
    assert_eq!(desktop.windows.active_window_id.as_deref(), Some("a"));
}
