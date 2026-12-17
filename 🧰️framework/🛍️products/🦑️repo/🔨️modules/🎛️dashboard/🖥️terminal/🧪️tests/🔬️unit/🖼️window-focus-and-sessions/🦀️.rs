/// 🖼️ Windows, focus and sessions: tab titles, mouse operation, restored output, terminal sizes, shutdown, copy, repainting, context menus, compounds, daemon errors and replays.

#[test]
fn unchanged_task_rows_are_reused_and_session_updates_replace_them() {
    let (mut dashboard, mut tui) = view();
    let task = label("test", "retained-task", "");
    dashboard.update_session(&mut tui, session("archive", task.clone(), SessionStatus::Running, None));
    dashboard.frame(&mut tui);
    fn task_row(dashboard: &Dashboard) -> &str {
        dashboard.windows[0].pane.rows.iter().find(|(row, _)| row.contains("retained-task")).unwrap().0.as_str()
    }
    let before = task_row(&dashboard).as_ptr();
    dashboard.frame(&mut tui);
    assert_eq!(task_row(&dashboard).as_ptr(), before);
    dashboard.update_session(&mut tui, session("archive", task, SessionStatus::Exited, Some(19)));
    dashboard.frame(&mut tui);
    assert!(task_row(&dashboard).contains("19"));
}

#[test]
fn disconnected_agent_observation_is_stale_and_cannot_stop_a_local_session() {
    let (mut dashboard, mut tui) = view();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🌀️control-plane/🔣️.json")).unwrap();
    let value = fixture["valid"].as_array().unwrap().iter().find(|row| row["type"] == "observe_agent_job").unwrap();
    let ClientMsg::ObserveAgentJob { job, .. } = serde_json::from_value(value.clone()).unwrap() else { panic!("job vector required") };
    let workspace = dashboard.agent_scope.clone();
    let observed_ms = dashboard_wire::ipc::now_ms();
    dashboard.apply(&mut tui, Message::Control(ServerMsg::AgentJobs { workspace: workspace.clone(), jobs: vec![dashboard_wire::agent_jobs::Observed { job, observed_ms }] }));
    dashboard.frame(&mut tui);
    let agent = dashboard.windows[0].pane.rows.iter().position(|(text, _)| text.contains("fleet_run_test_file")).unwrap();
    dashboard.windows[0].pane.selected = agent;
    assert!(dashboard.selected_session_id(0).is_none());
    dashboard.perform(&mut tui, Action::StopTask);
    assert!(!dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Stop, .. } | ClientMsg::StopLaunch { .. })));
    dashboard.apply(&mut tui, Message::Disconnected("fixture connection".into()));
    dashboard.frame(&mut tui);
    assert!(dashboard.windows[0].pane.rows.iter().any(|(text, _)| text.contains("awaiting a fresh observation")));
    let other = if workspace == "0000000000000000" { "ffffffffffffffff" } else { "0000000000000000" };
    dashboard.apply(&mut tui, Message::Control(ServerMsg::AgentJobs { workspace: other.into(), jobs: Vec::new() }));
    dashboard.frame(&mut tui);
    assert!(dashboard.windows[0].pane.rows.iter().any(|(text, _)| text.contains("fleet_run_test_file")));
    dashboard.apply(&mut tui, Message::Control(ServerMsg::AgentJobs { workspace, jobs: Vec::new() }));
    dashboard.frame(&mut tui);
    assert!(!dashboard.windows[0].pane.rows.iter().any(|(text, _)| text.contains("fleet_run_test_file")));
}

#[test]
fn tabs_and_titles_come_from_the_task_label_with_status_as_a_glyph() {
  let (mut dashboard, mut tui) = view();
  dashboard.update_session(&mut tui, session("a", label("dev", "puzzle3d·react", "#sphere"), SessionStatus::Running, None));
  dashboard.update_session(&mut tui, session("b", label("test", "quiz", ""), SessionStatus::Exited, Some(0)));
  dashboard.update_session(&mut tui, session("c", label("test", "quiz", ""), SessionStatus::Exited, Some(3)));
  let all: Vec<String> = (0..dashboard.windows.len()).flat_map(|index| tabs(&dashboard, &mut tui, index).into_iter().take(1)).collect();
  let stack = tabs(&dashboard, &mut tui, 0);
  assert_eq!(stack.len(), 4, "{all:?}");
  assert_eq!(&stack[2..], ["test quiz", "test quiz ·2"]);
  assert_eq!(statuses(&dashboard, &mut tui, 0), [None, Some(Status::Running), Some(Status::Success), Some(Status::Failure)]);
  assert_eq!(stack[1], "dev puz…·react #sphere");
  assert!(!stack.iter().any(|tab| tab.contains("bun") || tab.contains("nx run")), "{stack:?}");
  dashboard.focus_window(&mut tui, 3);
  let title = dashboard.focus_title(&tui).expect("a focused task has a long title");
  assert!(title.contains("test") && title.contains("quiz") && title.contains("exit 3"), "{title}");
  dashboard.frame(&mut tui);
  assert!(tui.render_full().0.contains("exit 3"), "the long title of the focused task is in the footer");
}

#[test]
fn a_session_page_keeps_hidden_tasks_current_and_preserves_focus() {
  let (mut dashboard, mut tui) = view();
  let running = session("hidden", label("test", "hidden task", ""), SessionStatus::Running, None);
  dashboard.update_session(&mut tui, running.clone());
  assert!(!dashboard.close_window(&mut tui, 1));
  let focus = tui.focus();
  dashboard.apply(&mut tui, Message::Control(ServerMsg::Sessions { sessions: vec![
    SessionInfo { status: SessionStatus::Exited, code: Some(0), ..running },
    session("other", label("test", "visible task", ""), SessionStatus::Running, None),
  ], more: true }));
  assert_eq!(tui.focus(), focus);
  assert_eq!(dashboard.windows.len(), 2);
  assert_eq!(dashboard.windows[1].session().unwrap().session_id, "other");
  let NodeContent::Widget(WidgetState::List(list)) = &tui.scene.node(dashboard.windows[0].list).content else { panic!("overview list expected") };
  assert!(list.items.iter().any(|row| row.contains("hidden task") && row.contains("exited")));
}

#[test]
fn confirmation_is_operable_with_the_mouse() {
  let (mut dashboard, mut tui) = view();
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('n')]);
  press(&mut dashboard, &mut tui, &type_text("ticket.close"));
  press(&mut dashboard, &mut tui, &[named(Key::Enter), named(Key::PageDown), named(Key::Enter)]);
  let index = dashboard.focused_index(&tui);
  assert!(matches!(&dashboard.windows[index].body, Body::Launcher(launcher) if launcher.stage() == dashboard_launcher::Stage::Confirm));
  assert!(spawned(&dashboard).is_empty());
  tui.render();
  let rect = tui.scene.rect(dashboard.windows[index].list);
  let click = |row| Event::Mouse(MouseEvent { kind: MouseKind::Down(MouseButton::Left), pos: Pos { x: rect.x + 2, y: rect.y + row }, mods: 0, clicks: 1 });
  press(&mut dashboard, &mut tui, &[click(1)]);
  assert!(spawned(&dashboard).is_empty());
  let NodeContent::Widget(WidgetState::List(list)) = &tui.scene.node(dashboard.windows[index].list).content else { panic!("confirmation list expected") };
  assert_eq!(list.selected, 0);
  assert!(list.items[0].contains("[ Start ]"));
  press(&mut dashboard, &mut tui, &[click(0)]);
  assert_eq!(spawned(&dashboard).len(), 1);
}

#[test]
fn restored_process_output_and_exit_status_render_without_stealing_focus() {
  let (mut dashboard, mut tui) = view();
  let info = session("test", label("test", "quiz", ""), SessionStatus::Exited, Some(0));
  dashboard.update_session(&mut tui, info.clone());
  assert_eq!(dashboard.focused_index(&tui), 0);
  assert!(!dashboard.input_mode);
  let index = dashboard.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == "test")).unwrap();
  dashboard.feed(&mut tui, index, "test output");
  dashboard.focus_window(&mut tui, index);
  dashboard.frame(&mut tui);
  let rendered = tui.render_full().0;
  assert!(rendered.contains("exit 0"), "{rendered:?}");
  assert!(rendered.contains("test output"), "{rendered:?}");
  dashboard.close_window(&mut tui, index);
  dashboard.update_session(&mut tui, info.clone());
  assert_eq!(dashboard.windows.len(), 1);
  dashboard.hidden.clear();
  dashboard.update_session(&mut tui, info);
  assert_eq!(dashboard.windows.len(), 2);
}

#[test]
fn terminal_sizes_follow_their_widget_rectangles_through_every_layout_change() {
  let (mut dashboard, mut tui) = view();
  dashboard.update_session(&mut tui, session("task", label("test", "quiz", ""), SessionStatus::Running, None));
  dashboard.focus_window(&mut tui, 1);
  dashboard.frame(&mut tui);
  let resizes = |dashboard: &Dashboard| -> Vec<(u16, u16)> { dashboard.link.outbox.iter().filter_map(|message| if let ClientMsg::Resize { cols, rows, .. } = message { Some((*cols, *rows)) } else { None }).collect() };
  let first = *resizes(&dashboard).last().expect("the first frame tells the daemon the size");
  let rect = tui.scene.rect(dashboard.windows[1].list);
  assert_eq!((rect.width, rect.height), first);
  let size = match tui.scene.node_mut(dashboard.windows[1].list).widget() { Some(WidgetState::Terminal(terminal)) => terminal.screen.size, _ => panic!("terminal expected") };
  assert_eq!((size.width, size.height), first);
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('|')]);
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('[')]);
  let after_split = *resizes(&dashboard).last().unwrap();
  assert!(after_split.0 < first.0 || after_split.1 < first.1 || after_split == first, "{after_split:?} vs {first:?}");
  dashboard.handle(&mut tui, &Event::Resize(Size { width: 100, height: 30 }));
  dashboard.frame(&mut tui);
  let shrunk = *resizes(&dashboard).last().unwrap();
  assert!(shrunk.0 < first.0 && shrunk.1 < first.1, "{shrunk:?} vs {first:?}");
  let count = resizes(&dashboard).len();
  dashboard.frame(&mut tui);
  assert_eq!(resizes(&dashboard).len(), count, "an unchanged layout sends nothing");
}

#[test]
fn clicking_a_window_moves_the_keyboard_focus_there() {
  let (mut dashboard, mut tui) = view();
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('|')]);
  assert_eq!(dashboard.focused_index(&tui), 1);
  let rect = tui.scene.rect(dashboard.windows[0].list);
  let click = Event::Mouse(MouseEvent { kind: MouseKind::Down(MouseButton::Left), pos: Pos { x: rect.x + 1, y: rect.y }, mods: 0, clicks: 1 });
  press(&mut dashboard, &mut tui, &[click]);
  assert_eq!(dashboard.focused_index(&tui), 0);
}

#[test]
fn shutdown_waits_for_the_daemons_confirmation() {
  let (mut dashboard, mut tui) = view();
  assert_eq!(press(&mut dashboard, &mut tui, &[ctrl('b'), key('Q')]), Flow::Continue);
  assert!(dashboard.shutdown_since.is_some());
  assert!(dashboard.link.outbox.contains(&ClientMsg::Shutdown {}));
  assert!(dashboard.apply(&mut tui, Message::Control(ServerMsg::Shutdown {})), "the daemon's confirmation ends the view");
}

#[test]
fn selection_before_connection_retains_an_owned_cancellable_start() {
  let (mut dashboard, mut tui) = view();
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('n')]);
  press(&mut dashboard, &mut tui, &type_text("quiz build"));
  press(&mut dashboard, &mut tui, &[named(Key::Enter), named(Key::Enter)]);
  let pending = spawned(&dashboard);
  assert_eq!(pending.len(), 1);
  let session_id = pending[0].0.clone();
  assert_eq!(dashboard.sessions[&session_id].status, SessionStatus::Pending);
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('c')]);
  assert!(dashboard.link.pending.is_empty());
  assert_eq!(dashboard.sessions[&session_id].code, Some(130));
}

#[test]
fn cancelling_a_queued_start_settles_once_without_sending_stop_or_kill() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("queued-cancellation.json")).unwrap();
    for language in cases["languages"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        for case in cases["cases"].as_array().unwrap() {
            let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some(language.into()), ..Default::default() });
            let running = case["initial"] == "running";
            if running {
                dashboard.link.online_for_test = true;
                dashboard.link.restoring = false;
            }
            start_through_the_launcher(&mut dashboard, &mut tui, cases["command"].as_str().unwrap());
            let session_id = dashboard.sessions.keys().next().unwrap().clone();
            if running {
                let mut info = dashboard.sessions[&session_id].clone();
                info.status = SessionStatus::Running;
                info.started_ms = 10;
                info.pid = Some(42);
                info.incarnation = "instance-1-2-3".into();
                dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionChanged { session: Box::new(info) }));
            } else {
                assert_eq!(dashboard.link.pending.len(), 1);
            }
            dashboard.link.outbox.clear();
            let mut settled = None;
            for action in case["actions"].as_array().unwrap() {
                if action == "stop" {
                    press(&mut dashboard, &mut tui, &[ctrl('b'), key('c')]);
                } else {
                    dashboard.perform(&mut tui, Action::KillTask);
                }
                let session = &dashboard.sessions[&session_id];
                if case["settled"] == true {
                    assert_eq!((session.status, session.code), (SessionStatus::Exited, Some(130)));
                    let ended = session.ended_ms.expect("local cancellation has a settlement time");
                    assert_eq!(*settled.get_or_insert(ended), ended);
                } else {
                    assert_eq!(session.status, SessionStatus::Running);
                    assert!(session.ended_ms.is_none());
                }
            }
            if !running {
                assert!(dashboard.link.pending.is_empty());
                dashboard.link.online_for_test = true;
                dashboard.link.restoring = true;
                dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: None }));
            }
            let wire: Vec<_> = dashboard.link.outbox.iter().filter_map(|message| match message {
                ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Stop, .. } => Some("guarded_stop"),
                ClientMsg::StopLaunch { .. } => Some("stop_launch"),
                ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Kill, .. } => Some("kill"),
                ClientMsg::SpawnGroup { .. } => Some("spawn_group"),
                _ => None,
            }).collect();
            assert_eq!(serde_json::json!(wire), case["wire"], "{language} {}", case["name"]);
        }
    }
}

#[test]
fn reconnect_reconciles_only_a_complete_daemon_inventory_and_releases_start() {
    let data: serde_json::Value = serde_json::from_str(include_str!("reconnect-session-authority.json")).unwrap();
    let status = |value: &serde_json::Value| match value.as_str().unwrap() {
        "pending" => SessionStatus::Pending,
        "running" => SessionStatus::Running,
        "stopping" => SessionStatus::Stopping,
        "exited" => SessionStatus::Exited,
        "interrupted" => SessionStatus::Interrupted,
        name => panic!("{name}"),
    };
    let command = data["command"].as_str().unwrap();
    let log = data["log"].as_str().unwrap();
    for language in data["languages"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        for case in data["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let delivery = case["delivery"].as_str().unwrap();
            let mut observed = status(&case["status"]);
            let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some(language.into()), ..Default::default() });
            dashboard.link.online_for_test = delivery != "queued";
            dashboard.link.restoring = false;
            dashboard.apply(&mut tui, Message::Control(ServerMsg::LaunchEpoch { epoch: "launch-test".into() }));
            start_through_the_launcher(&mut dashboard, &mut tui, command);
            let session_id = dashboard.sessions.keys().next().unwrap().clone();
            let mut info = dashboard.sessions[&session_id].clone();
            if delivery == "observed" {
                info.status = observed;
                info.started_ms = 10;
                info.pid = Some(42);
                dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionChanged { session: Box::new(info.clone()) }));
            }
            dashboard.apply(&mut tui, Message::Output { session_id: session_id.clone(), data: log.as_bytes().to_vec() });
            let window = dashboard.windows.iter().position(|window| window.session().is_some_and(|session| session.session_id == session_id)).unwrap();
            let node = dashboard.terminal_node(window).unwrap();
            dashboard.apply(&mut tui, Message::Disconnected("test disconnect".into()));
            dashboard.link.online_for_test = true;
            dashboard.state = LinkState::Connected;
            if case["authoritative"] != false { dashboard.begin_session_attach(); }
            for page in case["pages"].as_array().unwrap() {
                let more = page["more"].as_bool().unwrap();
                let mut sessions = Vec::new();
                if page["observed"].is_string() {
                    observed = status(&page["observed"]);
                    info.status = observed;
                    sessions.push(info.clone());
                }
                dashboard.apply(&mut tui, Message::Control(ServerMsg::Sessions { sessions, more }));
                if more { assert_eq!(dashboard.sessions[&session_id].status, observed, "{language} {name}"); }
            }
            if case["interrupted"] == true {
                dashboard.apply(&mut tui, Message::Disconnected("test second disconnect".into()));
                dashboard.apply(&mut tui, Message::Control(ServerMsg::Sessions { sessions: Vec::new(), more: false }));
            }
            let expected = status(&case["expected"]);
            assert_eq!(dashboard.sessions[&session_id].status, expected, "{language} {name}");
            assert_eq!(dashboard.windows[window].session().unwrap().status, expected, "{language} {name}");
            assert!(matches!(&tui.scene.node(node).content, NodeContent::Widget(WidgetState::Terminal(terminal)) if !terminal.screen.find(log).is_empty()), "{language} {name}");
            if delivery == "queued" { assert_eq!(dashboard.link.pending.len(), 1); }
            if delivery == "unconfirmed" { assert!(dashboard.link.sent_starts.contains_key(&session_id)); }
            if case["relaunch"] == true {
                dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: None }));
                dashboard.link.outbox.clear();
                start_through_the_launcher(&mut dashboard, &mut tui, command);
                let launches: Vec<_> = dashboard.link.outbox.iter().filter_map(|message| match message {
                    ClientMsg::SpawnGroup { members, .. } => members.first().map(|member| member.session_id.as_str()),
                    _ => None,
                }).collect();
                assert_eq!(launches.len(), 1, "{language} {name}");
                assert_ne!(launches[0], session_id, "{language} {name}");
            }
        }
    }
}

#[test]
fn overview_waits_for_explicit_selection_after_the_selected_task_is_removed() {
    use dashboard_terminal::testing::RowAction;
    let data: serde_json::Value = serde_json::from_str(include_str!("removed-task-selection.json")).unwrap();
    for language in data["languages"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        for case in data["cases"].as_array().unwrap() {
            let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some(language.into()), ..Default::default() });
            let scenario = case["name"].as_str().unwrap();
            let ready = case["selected"][0] == "open_ready";
            let selected_id = case["selected"][1].as_str().unwrap();
            for (position, id) in ["api", "worker"].into_iter().enumerate() {
                let status = if id == "worker" || ready { SessionStatus::Running } else { SessionStatus::Exited };
                let mut info = session(id, label("dev", id, ""), status, None);
                info.started_ms = 100 + position as u64;
                info.pid = Some(42 + position as u32);
                if ready && id == selected_id { info.ready_url = Some("http://127.0.0.1:6061/".into()); }
                dashboard.update_session(&mut tui, info);
            }
            dashboard.focus_window(&mut tui, 0);
            if let Some(query) = case["filter"].as_str() {
                press(&mut dashboard, &mut tui, &[ctrl('b'), key('i'), Event::Paste(query.into()), named(Key::Enter)]);
            }
            let selected = if ready { RowAction::OpenReady(selected_id.into()) } else { RowAction::Session(selected_id.into()) };
            let position = |dashboard: &Dashboard, action: &RowAction| dashboard.windows[0].pane.rows.iter()
                .position(|(_, candidate)| candidate == action).unwrap();
            dashboard.windows[0].pane.selected = position(&dashboard, &selected);
            dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionRemoved { session_id: case["removed"].as_str().unwrap().into() }));
            dashboard.frame(&mut tui);
            assert_eq!(dashboard.selected_session_id(0), case["expected"].as_str(), "{language} {scenario}");
            dashboard.link.online_for_test = true;
            dashboard.link.restoring = false;
            if case["expected"].is_null() {
                let mut other = dashboard.sessions["worker"].clone();
                other.title = Some("still running".into());
                dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionChanged { session: Box::new(other) }));
                assert_eq!(dashboard.windows[0].pane.current(), Some(&RowAction::None));
                let (window_count, sent) = (dashboard.windows.len(), dashboard.link.outbox.len());
                let rect = tui.scene.rect(dashboard.windows[0].list);
                press(&mut dashboard, &mut tui, &[pointer(MouseKind::Down(MouseButton::Left), Pos { x: rect.x + 1, y: rect.y }), named(Key::Enter)]);
                dashboard.perform(&mut tui, Action::StopTask);
                dashboard.perform(&mut tui, Action::KillTask);
                assert_eq!(dashboard.windows.len(), window_count);
                assert_eq!(dashboard.link.outbox.len(), sent);
                assert!(dashboard.selected_session_id(0).is_none());
            }
            match case["navigate"].as_str() {
                Some("down") => { press(&mut dashboard, &mut tui, &[named(Key::Down)]); }
                Some("filter") => { press(&mut dashboard, &mut tui, &[ctrl('b'), key('i'), Event::Paste("bun".into()), named(Key::Enter)]); }
                Some("click") => {
                    let rect = tui.scene.rect(dashboard.windows[0].list);
                    let row = position(&dashboard, &RowAction::Session("worker".into())) - dashboard.windows[0].pane.offset;
                    press(&mut dashboard, &mut tui, &[pointer(MouseKind::Down(MouseButton::Left), Pos { x: rect.x + 1, y: rect.y + row as u16 })]);
                }
                _ => {}
            }
            if let Some(target) = case["expectedAfterNavigation"].as_str().or_else(|| case["expected"].as_str()) {
                assert_eq!(dashboard.selected_session_id(0), Some(target), "{language} {scenario}");
                dashboard.perform(&mut tui, Action::StopTask);
                assert!(dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::TaskAction { session_id, action: dashboard_wire::ipc::TaskAction::Stop, .. } if session_id == target)));
            }
        }
    }
}

#[test]
fn launch_delivery_matches_the_shared_cases() {
  let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧪️tests/🧫️fixtures/🌀️control-plane/📬️delivery.json")).unwrap();
  for case in fixture["starts"].as_array().unwrap() {
    let (mut dashboard, mut tui) = view();
    dashboard.link.online_for_test = !case["queued"].as_bool().unwrap();
    start_through_the_launcher(&mut dashboard, &mut tui, "quiz build");
    let id = dashboard.sessions.keys().next().unwrap().clone();
    let command = &dashboard.sessions[&id].command;
    assert_eq!(command.cmd, fixture["gate"]["program"].as_str().unwrap());
    assert_eq!(serde_json::to_value(&command.args[..2]).unwrap(), fixture["gate"]["arguments"]);
    assert_eq!(command.env.iter().any(|(name, value)| name == dashboard_registry::GRAPH_REUSE.0 && value == dashboard_registry::GRAPH_REUSE.1), fixture["gate"]["graphReuse"].as_bool().unwrap());
    match case["event"].as_str().unwrap() {
      "stop" => assert!(dashboard.cancel_pending_start(&mut tui, &id)),
      "error" => {
        let error = ServerMsg::error(dashboard_wire::ipc::code::INVALID, "fixture", Some(&id));
        dashboard.apply(&mut tui, Message::Control(error));
      }
      "session_changed" => {
        let mut info = dashboard.sessions[&id].clone();
        info.status = SessionStatus::Running;
        dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionChanged { session: Box::new(info) }));
        dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: None }));
      }
      "replay_complete" => {
        dashboard.link.restoring = true;
        dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: None }));
      }
      event => panic!("unexpected case: {event}"),
    }
    assert_eq!(serde_json::to_value(dashboard.sessions[&id].status).unwrap(), case["expected"], "{}", case["name"]);
  }
}

#[test]
fn a_missing_launch_replays_with_the_original_epoch_and_sequence() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧪️tests/🧫️fixtures/🌀️control-plane/📨️launch-recovery.json")).unwrap();
    for row in fixture["terminal"].as_array().unwrap() {
        let (mut dashboard, mut tui) = view();
        dashboard.link.online_for_test = true;
        dashboard.apply(&mut tui, Message::Control(serde_json::from_value(fixture["epochMessage"].clone()).unwrap()));
        start_through_the_launcher(&mut dashboard, &mut tui, "quiz build");
        let original = dashboard.link.outbox.iter().find(|message| matches!(message, ClientMsg::SpawnGroup { .. })).unwrap().clone();
        let ClientMsg::SpawnGroup { members, receipt, .. } = &original else { unreachable!() };
        let id = members[0].session_id.clone();
        assert_eq!(serde_json::to_value(receipt).unwrap(), fixture["receipt"]);
        dashboard.link.outbox.clear();
        dashboard.link.online_for_test = false;
        dashboard.apply(&mut tui, Message::Disconnected("fixture connection lost".into()));
        if row["withdraw"] == true {
            let index = dashboard.focused_index(&tui);
            dashboard.control_session(&mut tui, index, "stop-task");
        }
        dashboard.state = LinkState::Connected;
        dashboard.link.online_for_test = true;
        dashboard.link.restoring = true;
        dashboard.apply(&mut tui, Message::Control(serde_json::from_value(fixture["newEpoch"].clone()).unwrap()));
        if row["confirmed"] == true {
            let mut session = dashboard.sessions[&id].clone();
            session.status = SessionStatus::Running;
            dashboard.apply(&mut tui, Message::Control(ServerMsg::Sessions { sessions: vec![session], more: false }));
        }
        dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: Some(id.clone()) }));
        assert!(!dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::SpawnGroup { .. } | ClientMsg::StopLaunch { .. })));
        dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: None }));
        let actual: Vec<_> = dashboard.link.outbox.iter().filter(|message| matches!(message, ClientMsg::SpawnGroup { .. })).collect();
        assert_eq!(actual, if row["resend"] == true { vec![&original] } else { Vec::new() }, "{}", row["name"]);
        assert_eq!(serde_json::to_value(dashboard.sessions[&id].status).unwrap(), row["status"]);
        let stops: Vec<_> = dashboard.link.outbox.iter().filter(|message| matches!(message, ClientMsg::StopLaunch { .. })).collect();
        let expected_stop = ClientMsg::StopLaunch { session_id: id, receipt: receipt.clone().unwrap() };
        assert_eq!(stops, if row["stop"] == true { vec![&expected_stop] } else { Vec::new() }, "{}", row["name"]);
    }
}

#[test]
fn submitting_the_same_waiting_task_reuses_its_window() {
  for online in [false, true] {
    let (mut dashboard, mut tui) = view();
    dashboard.link.online_for_test = online;
    start_through_the_launcher(&mut dashboard, &mut tui, "quiz build");
    let id = dashboard.sessions.keys().next().unwrap().clone();
    start_through_the_launcher(&mut dashboard, &mut tui, "quiz build");
    assert_eq!(dashboard.sessions.len(), 1);
    assert_eq!(dashboard.selected_session_id(dashboard.focused_index(&tui)), Some(id.as_str()));
    assert_eq!(dashboard.link.pending.iter().chain(&dashboard.link.outbox).filter(|message| matches!(message, ClientMsg::SpawnGroup { .. })).count(), 1);
  }
}

#[test]
fn copying_a_selection_asks_the_terminal_to_copy() {
  let (mut dashboard, mut tui) = view();
  dashboard.update_session(&mut tui, session("task", label("test", "quiz", ""), SessionStatus::Running, None));
  dashboard.focus_window(&mut tui, 1);
  dashboard.frame(&mut tui);
  dashboard.feed(&mut tui, 1, "copy me");
  if let Some(WidgetState::Terminal(terminal)) = tui.scene.node_mut(dashboard.windows[1].list).widget() { terminal.select_all(); }
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('y')]);
  assert!(dashboard.effects.iter().any(|effect| matches!(effect, Effect::Copy(text) if text.contains("copy me"))), "{:?}", dashboard.effects);
}

#[test]
fn the_usage_text_is_generated_from_the_keymap_in_both_languages() {
  let english = dashboard_terminal::help_text(&Preferences { language: Some("en".into()), ..Default::default() });
  assert!(english.contains("split right") && english.contains("Ctrl+B"));
  let german = dashboard_terminal::help_text(&Preferences { language: Some("de".into()), ..Default::default() });
  assert!(german.contains("rechts teilen") && german.contains("Nach der Präfixtaste"));
  let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../⌨️usage/🧪️tests/🔣️.json")).unwrap();
  let expected = fixture["terminalHeader"].as_str().unwrap();
  assert_eq!(english.lines().next(), Some(expected));
  assert_eq!(german.lines().next(), Some(expected));
}

#[test]
fn repainting_is_incremental_and_follows_typing() {
  let (mut dashboard, mut tui) = view();
  assert!(!tui.render().0.is_empty(), "the first paint draws the screen");
  dashboard.frame(&mut tui);
  assert!(tui.render().0.is_empty(), "an unchanged screen paints nothing");
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('n')]);
  let _ = tui.render();
  press(&mut dashboard, &mut tui, &type_text("zq"));
  let patch = tui.render().0;
  assert!(patch.contains("zq") && patch.len() < 4000, "only the changed cells are emitted: {} bytes", patch.len());
}

#[test]
fn the_right_button_opens_a_context_menu_whose_rows_act_on_the_window() {
  let (mut dashboard, mut tui) = view();
  dashboard.update_session(&mut tui, session("task", label("test", "quiz", ""), SessionStatus::Running, None));
  dashboard.focus_window(&mut tui, 1);
  dashboard.frame(&mut tui);
  let rect = tui.scene.rect(dashboard.windows[1].list);
  let at = Pos { x: rect.x + 2, y: rect.y + 2 };
  press(&mut dashboard, &mut tui, &[Event::Mouse(MouseEvent { kind: MouseKind::Down(MouseButton::Right), pos: at, mods: 0, clicks: 1 })]);
  assert_eq!(tui.overlays().len(), 1);
  assert!(dashboard.menu.is_some());
  press(&mut dashboard, &mut tui, &[named(Key::Esc)]);
  assert!(tui.overlays().is_empty() && dashboard.menu.is_none());
  assert!(dashboard.input_mode);
  press(&mut dashboard, &mut tui, &[Event::Mouse(MouseEvent { kind: MouseKind::Down(MouseButton::Right), pos: at, mods: 0, clicks: 1 })]);
  press(&mut dashboard, &mut tui, &[named(Key::Down), named(Key::Enter)]);
  assert!(tui.overlays().is_empty());
  assert!(!dashboard.input_mode, "the second row toggles the terminal input");
}

#[test]
fn window_controls_are_named_in_the_language_of_the_dashboard_and_stay_quiet_when_unchanged() {
  let read = |dashboard: &Dashboard, tui: &mut Tui| match tui.scene.node_mut(dashboard.windows[0].chrome).chrome() { Some(ChromeState::Window(window)) => (window.labels.close.clone(), window.new_tab), _ => panic!("window expected") };
  let (dashboard, mut tui) = view();
  assert_eq!(read(&dashboard, &mut tui), ("Close tab".to_string(), true));
  let (dashboard, mut tui) = dashboard_with(Preferences { language: Some("de".into()), ..Default::default() });
  assert_eq!(read(&dashboard, &mut tui), ("Tab schließen".to_string(), true));
  let _ = tui.render();
  let mut dashboard = dashboard;
  dashboard.frame(&mut tui);
  assert!(tui.render().0.is_empty(), "a frame that changes nothing paints nothing");
}

#[test]
fn a_compound_opens_one_tab_per_member_each_with_its_own_task_label() {
  let (mut dashboard, mut tui) = view();
  start_through_the_launcher(&mut dashboard, &mut tui, "quiz-with-hub");
  let members = spawned(&dashboard);
  assert_eq!(members.iter().map(|(_, command)| command.label.subject.as_str()).collect::<Vec<_>>(), ["hub", "quiz"]);
  for (id, command) in members.iter().skip(1) {
    let mut info = session(id, command.label.clone(), SessionStatus::Running, None);
    info.command = command.clone();
    dashboard.update_session(&mut tui, info);
  }
  let stack = tabs(&dashboard, &mut tui, 0);
  assert_eq!(stack.len(), 3, "{stack:?}");
  assert!(stack.iter().any(|tab| tab.ends_with("dev hub")) && stack.iter().any(|tab| tab.ends_with("dev quiz")), "{stack:?}");
}

#[test]
fn daemon_errors_reach_the_user_in_their_language_and_never_the_terminal() {
  let (mut dashboard, mut tui) = view();
  dashboard.apply(&mut tui, Message::Control(ServerMsg::Error { message: "no such task".into(), code: Some(dashboard_wire::ipc::ErrorCode::UnknownSession), session_id: None }));
  assert_eq!(dashboard.notice.as_deref(), Some("that task no longer exists"));
  let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some("de".into()), ..Default::default() });
  dashboard.apply(&mut tui, Message::Control(ServerMsg::Error { message: "x".into(), code: Some(dashboard_wire::ipc::ErrorCode::NotRunning), session_id: None }));
  assert_eq!(dashboard.notice.as_deref(), Some("Diese Aufgabe läuft nicht"));
}

#[test]
fn a_refused_view_says_so_in_its_language_and_retries_instead_of_showing_an_empty_daemon() {
  let (mut dashboard, mut tui) = view();
  dashboard.apply(&mut tui, Message::Control(ServerMsg::Error { message: "16 views".into(), code: Some(dashboard_wire::ipc::ErrorCode::ViewLimit), session_id: None }));
  assert_eq!(dashboard.notice.as_deref(), Some("the daemon serves as many views as it allows; close another view and try again"));
  assert!(dashboard.link.connection.is_none() && matches!(dashboard.state, LinkState::Failed(_)), "the refused connection is dropped so that the retry loop runs");
  let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some("de".into()), ..Default::default() });
  dashboard.apply(&mut tui, Message::Control(ServerMsg::Error { message: "16".into(), code: Some(dashboard_wire::ipc::ErrorCode::ViewLimit), session_id: None }));
  assert!(dashboard.notice.as_deref().is_some_and(|text| text.contains("Ansichten")));
}

#[test]
fn history_for_one_task_does_not_queue_later_starts() {
  let vectors: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧪️tests/🧫️fixtures/🌀️control-plane/📬️delivery.json")).unwrap();
  let (mut dashboard, mut tui) = view();
  dashboard.link.online_for_test = true;
  dashboard.link.restoring = true;
  dashboard.restore_sessions();
  let archived = session("initial", label("test", "archived task", ""), SessionStatus::Exited, Some(0));
  dashboard.apply(&mut tui, Message::Control(ServerMsg::Sessions { sessions: vec![archived], more: false }));
  assert!(dashboard.sessions.contains_key("initial"));
  assert!(!dashboard.windows.iter().any(|window| window.session().is_some()));
  for row in vectors["taskReplay"].as_array().unwrap() {
    let message: ServerMsg = serde_json::from_value(row["message"].clone()).unwrap();
    dashboard.apply(&mut tui, Message::Control(message));
    assert_eq!(dashboard.link.restoring, row["blocksStart"].as_bool().unwrap(), "{row}");
  }
  assert!(dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::Attach { resume: None, .. })));
  dashboard.reveal_session(&mut tui, "initial");
  assert!(dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::Subscribe { session_id } if session_id == "initial")));
  start_through_the_launcher(&mut dashboard, &mut tui, "quiz build");
  assert!(dashboard.link.pending.is_empty());
  assert!(dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::SpawnGroup { .. })));
}

#[test]
fn a_replay_clears_only_the_terminal_it_replays() {
  let (mut dashboard, mut tui) = view();
  dashboard.update_session(&mut tui, session("a", label("test", "quiz", ""), SessionStatus::Running, None));
  dashboard.update_session(&mut tui, session("b", label("test", "hub", ""), SessionStatus::Running, None));
  dashboard.feed(&mut tui, 1, "alpha-output");
  dashboard.feed(&mut tui, 2, "beta-output");
  dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayStart { session_id: "a".into(), truncated: true }));
  let text = |dashboard: &Dashboard, tui: &mut Tui, index: usize| match tui.scene.node_mut(dashboard.windows[index].list).widget() { Some(WidgetState::Terminal(terminal)) => { terminal.select_all(); terminal.selected_text().unwrap_or_default() } _ => String::new() };
  assert!(!text(&dashboard, &mut tui, 1).contains("alpha-output"));
  assert!(text(&dashboard, &mut tui, 2).contains("beta-output"));
  assert!(!dashboard.link.restoring && dashboard.notice.is_some());
  dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: Some("a".into()) }));
  assert!(!dashboard.link.restoring);
}

#[test]
fn a_terminal_without_unicode_gets_ascii_status_glyphs() {
  let (mut dashboard, mut tui) = view();
  dashboard.apply_capabilities(&mut tui, false);
  dashboard.update_session(&mut tui, session("a", label("test", "quiz", ""), SessionStatus::Exited, Some(0)));
  assert_eq!(statuses(&dashboard, &mut tui, 0)[1], Some(Status::Success));
  assert_eq!(tui.theme.glyphs, semio_ui_tui_core::theme::GlyphSet::Ascii);
  assert_eq!(Status::Success.glyph(tui.theme.glyphs, 0), "+");
  assert_eq!(tui.width_mode(), semio_ui_tui_core::text::WidthMode::Scalar);
}

#[test]
fn the_search_action_starts_a_search_in_the_focused_terminal() {
  let (mut dashboard, mut tui) = view();
  dashboard.update_session(&mut tui, session("a", label("test", "quiz", ""), SessionStatus::Running, None));
  dashboard.focus_window(&mut tui, 1);
  dashboard.frame(&mut tui);
  press(&mut dashboard, &mut tui, &[ctrl('b'), key('/')]);
  let searching = match tui.scene.node_mut(dashboard.windows[1].list).widget() { Some(WidgetState::Terminal(terminal)) => terminal.search().is_some(), _ => false };
  assert!(searching);
  assert!(!dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::Input { .. })), "the search consumes the keys");
}

#[test]
fn stops_issued_offline_reconcile_the_exact_running_instance() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧪️tests/🧫️fixtures/🌀️control-plane/📬️delivery.json")).unwrap();
    let stops = &fixture["stops"];
    let command = &stops["message"];
    for case in stops["cases"].as_array().unwrap() {
        let (mut dashboard, mut tui) = view();
        let id = command["session_id"].as_str().unwrap().to_string();
        let pid = command["pid"].as_u64().unwrap() as u32;
        let started_ms = command["started_ms"].as_u64().unwrap();
        let original = SessionInfo { session_id: id.clone(), incarnation: "instance-1-2-3".into(), status: SessionStatus::Running, pid: Some(pid), started_ms, ..Default::default() };
        dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionChanged { session: Box::new(original.clone()) }));
        dashboard.reveal_session(&mut tui, &id);
        let index = dashboard.focused_index(&tui);
        let previously_sent = case["previouslySent"].as_bool().unwrap_or_default();
        if previously_sent {
            dashboard.link.online_for_test = true;
            dashboard.control_session(&mut tui, index, "stop-task");
            assert!(dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Stop, .. })));
            let unrelated = serde_json::from_value(stops["unrelatedError"].clone()).unwrap();
            dashboard.apply(&mut tui, Message::Control(unrelated));
            dashboard.link.outbox.clear();
            dashboard.link.online_for_test = false;
        }
        dashboard.apply(&mut tui, Message::Disconnected("fixture connection lost".into()));
        if !previously_sent {
            dashboard.control_session(&mut tui, index, "stop-task");
            assert_eq!(dashboard.notice.as_deref(), stops["waiting"]["en"].as_str());
        }
        assert!(!dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Stop, .. })));
        dashboard.link.online_for_test = true;
        dashboard.link.restoring = true;
        dashboard.state = LinkState::Connected;
        let replay = match case["replay"].as_str().unwrap() {
            "same" => vec![original.clone()],
            "replacement" => vec![SessionInfo { pid: Some(pid+1), incarnation: "instance-1-2-4".into(), ..original.clone() }],
            "stopping" => vec![SessionInfo { status: SessionStatus::Stopping, ..original.clone() }],
            "missing" => vec![],
            value => panic!("unexpected replay {value}"),
        };
        dashboard.apply(&mut tui, Message::Control(ServerMsg::Sessions { sessions: replay, more: false }));
        assert!(!dashboard.link.outbox.iter().any(|message| matches!(message, ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Stop, .. })));
        dashboard.apply(&mut tui, Message::Control(ServerMsg::ReplayComplete { session_id: None }));
        let sent: Vec<_> = dashboard.link.outbox.iter().filter(|message| matches!(message, ClientMsg::TaskAction { action: dashboard_wire::ipc::TaskAction::Stop, .. })).collect();
        assert_eq!(sent.len(), usize::from(case["sent"].as_bool().unwrap()), "{}", case["name"]);
        if let Some(ClientMsg::TaskAction { session_id, incarnation, .. }) = sent.first().copied() {
            assert_eq!(session_id, &id);
            assert_eq!(incarnation, &original.incarnation);
        }
    }
}

#[test]
fn elapsed_refresh_only_for_visible_running_tasks() {
    let (mut dashboard, mut tui) = view();
    let mut task = session("age", label("test", "age", ""), SessionStatus::Running, None);
    task.started_ms = dashboard_wire::ipc::now_ms().saturating_sub(5000);
    dashboard.update_session(&mut tui, task.clone());
    dashboard.frame(&mut tui);
    assert!(dashboard.tick_task_elapsed(&tui));
    assert!(tui.render_full().0.contains("process "));
    let (mut german, mut german_tui) = dashboard_with(Preferences { language: Some("de".into()), ..Default::default() });
    german.update_session(&mut german_tui, task.clone());
    german.frame(&mut german_tui);
    assert!(german_tui.render_full().0.contains("Prozess "));
    let list = dashboard.windows[0].list;
    tui.scene.node_mut(list).set_visible(false);
    assert!(!dashboard.tick_task_elapsed(&tui));
    tui.scene.node_mut(list).set_visible(true);
    task.status = SessionStatus::Exited;
    task.ended_ms = Some(task.started_ms + 5000);
    dashboard.update_session(&mut tui, task);
    dashboard.frame(&mut tui);
    assert!(!dashboard.tick_task_elapsed(&tui));
}
