/// 🔗️ Opening a ready task's URL from the keyboard, the overview and the context menu with shared vectors, and its localized, deduplicated and cancellable customization.

#[test]
fn open_ready_routes_keyboard_overview_and_context_menu_using_shared_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧫️fixtures/🌐️open/🔣️.json")).unwrap();
    for row in vectors["tasks"].as_array().unwrap() {
        let (mut dashboard, mut tui) = view();
        let status = serde_json::from_value(row["status"].clone()).unwrap();
        let mut task = session("ready-task", label("dev", "quiz", ""), status, None);
        task.pid = Some(42);
        task.started_ms = 100;
        task.ready_url = row["url"].as_str().map(str::to_string);
        dashboard.update_session(&mut tui, task);
        dashboard.focus_window(&mut tui, 1);
        press(&mut dashboard, &mut tui, &[ctrl('b'), key('u')]);
        let expected = if row["accepted"].as_bool().unwrap() { vec![Effect::OpenReady(dashboard_terminal::testing::ReadyRequest { session_id: "ready-task".into(), pid: Some(42), started_ms: 100, url: row["url"].as_str().unwrap().into() })] } else { vec![] };
        assert_eq!(dashboard.effects, expected, "keyboard: {row}");
        dashboard.effects.clear();
        dashboard.focus_window(&mut tui, 0);
        dashboard.refresh_panes(&mut tui);
        let ready_row = dashboard.windows[0].pane.rows.iter().position(|(_, action)| matches!(action, dashboard_terminal::testing::RowAction::OpenReady(_)));
        assert_eq!(ready_row.is_some(), row["accepted"].as_bool().unwrap());
        if let Some(url) = row["url"].as_str().filter(|url| !url.is_empty()) {
            let count = dashboard.windows[0].pane.rows.iter().filter(|(label, _)| label.contains(url)).count();
            assert_eq!(count, usize::from(ready_row.is_some()), "one visible ready address: {row}");
        }
        if let Some(selected) = ready_row { dashboard.windows[0].pane.selected = selected; dashboard.activate_row(&mut tui, 0); assert_eq!(dashboard.effects, expected, "overview: {row}"); }
        dashboard.effects.clear();
        dashboard.focus_window(&mut tui, 1);
        dashboard.frame(&mut tui);
        let rect = tui.scene.rect(dashboard.windows[1].list);
        press(&mut dashboard, &mut tui, &[pointer(MouseKind::Down(MouseButton::Right), Pos { x: rect.x + 2, y: rect.y + 2 })]);
        assert_eq!(dashboard.menu.as_ref().unwrap().actions.contains(&Some(Action::OpenReady)), row["accepted"].as_bool().unwrap());
        if !expected.is_empty() { press(&mut dashboard, &mut tui, &[named(Key::Down), named(Key::Down), named(Key::Enter)]); assert_eq!(dashboard.effects, expected, "context menu: {row}"); }
    }
}

#[test]
fn overview_keeps_the_same_task_when_its_ready_child_disappears() {
    use dashboard_terminal::testing::RowAction;
    let data: serde_json::Value = serde_json::from_str(include_str!("ready-selection.json")).unwrap();
    let action = |row: &serde_json::Value| {
        let id = row[1].as_str().unwrap().to_string();
        if row[0] == "open_ready" { RowAction::OpenReady(id) } else { RowAction::Session(id) }
    };
    for language in ["en", "de"] {
        for case in data["cases"].as_array().unwrap().iter().filter(|case| !case["expected"].is_null()) {
            let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some(language.into()), ..Default::default() });
            let selected = action(&case["selected"]);
            let selected_id = case["selected"][1].as_str().unwrap();
            let ready = "http://127.0.0.1:6061/";
            for (position, id) in ["api", "worker"].into_iter().enumerate() {
                let mut initial = session(id, label("dev", id, ""), SessionStatus::Running, None);
                initial.started_ms = 100 + position as u64;
                initial.pid = Some(42 + position as u32);
                if id == selected_id && case["selected"][0] == "open_ready" { initial.ready_url = Some(ready.into()); }
                dashboard.update_session(&mut tui, initial);
            }
            dashboard.focus_window(&mut tui, 0);
            if let Some(query) = case["query"].as_str() {
                press(&mut dashboard, &mut tui, &[ctrl('b'), key('i'), Event::Paste(query.into()), named(Key::Enter)]);
            }
            dashboard.windows[0].pane.selected = dashboard.windows[0].pane.rows.iter().position(|(_, candidate)| *candidate == selected).unwrap();
            for id in ["api", "worker"] {
                let mut update = dashboard.sessions[id].clone();
                update.ready_url = case["rows"].as_array().unwrap().iter()
                    .any(|row| row[0] == "open_ready" && row[1] == id).then(|| ready.to_string());
                dashboard.apply(&mut tui, Message::Control(ServerMsg::SessionChanged { session: Box::new(update) }));
            }
            assert_eq!(dashboard.windows[0].pane.current(), Some(&action(&case["expected"])), "{language} {}", case["name"]);
            dashboard.focus_window(&mut tui, 0);
            dashboard.link.online_for_test = true;
            dashboard.link.restoring = false;
            dashboard.perform(&mut tui, Action::StopTask);
            let targeted: Vec<_> = dashboard.link.outbox.iter().filter_map(|message| match message {
                ClientMsg::TaskAction { session_id, action: dashboard_wire::ipc::TaskAction::Stop, .. } => Some(session_id.as_str()),
                _ => None,
            }).collect();
            assert_eq!(targeted, [selected_id], "{language} {}", case["name"]);
        }
    }
}

#[test]
fn open_ready_customization_is_localized_deduplicated_and_cancellable() {
    let mut preferences = Preferences { language: Some("de".into()), ..Default::default() };
    preferences.apply(&Change::parse(r#"{"prefix":"ctrl+a","bindings":{"prefix.open-ready":["g"],"prefix.cancel-open-ready":["G"]}}"#).unwrap());
    let (mut dashboard, mut tui) = dashboard_with(preferences);
    let mut task = session("ready-task", label("dev", "quiz", ""), SessionStatus::Running, None);
    task.pid = Some(42);
    task.started_ms = 100;
    task.ready_url = Some("http://127.0.0.1:6061/".into());
    dashboard.update_session(&mut tui, task);
    dashboard.focus_window(&mut tui, 1);
    assert_eq!(dashboard.text().action("open-ready"), "Bereitschaftsadresse öffnen");
    assert!(dashboard.footer_hints(&tui).iter().any(|hint| hint.key == "Ctrl+A g" && hint.label == "Bereitschaftsadresse öffnen"));
    press(&mut dashboard, &mut tui, &[ctrl('a'), key('g'), ctrl('a'), key('g')]);
    assert_eq!(dashboard.effects, [Effect::OpenReady(dashboard_terminal::testing::ReadyRequest { session_id: "ready-task".into(), pid: Some(42), started_ms: 100, url: "http://127.0.0.1:6061/".into() })]);
    assert!(dashboard.notice.as_ref().unwrap().contains("Ctrl+A G"));
    press(&mut dashboard, &mut tui, &[ctrl('a'), key('G')]);
    assert!(dashboard.effects.is_empty());
    assert_eq!(dashboard.sessions["ready-task"].status, SessionStatus::Running);
    assert_eq!(dashboard.notice.as_deref(), Some("Öffnen abgebrochen; Aufgabe läuft weiter"));
}

#[test]
fn deferred_open_rejects_replaced_session() {
    let (mut dashboard, mut tui) = view();
    let mut task = session("ready-task", label("dev", "quiz", ""), SessionStatus::Running, None);
    task.pid = Some(42);
    task.started_ms = 100;
    task.ready_url = Some("http://127.0.0.1:6061/".into());
    dashboard.update_session(&mut tui, task);
    dashboard.request_open_ready("ready-task");
    let Effect::OpenReady(request) = dashboard.effects.pop().unwrap() else { panic!("expected a ready request") };
    let mut replacement = dashboard.sessions["ready-task"].clone();
    replacement.started_ms += 1;
    dashboard.update_session(&mut tui, replacement);
    dashboard.begin_open_ready(&request, |_, _| panic!("stale request must not launch"));
    assert!(dashboard.opening_url.is_none());
}
