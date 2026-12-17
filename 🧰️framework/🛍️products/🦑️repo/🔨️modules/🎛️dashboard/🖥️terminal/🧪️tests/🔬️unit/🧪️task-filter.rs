#[test]
fn retained_task_filter_reports_exact_ids_and_key_timings() {
    use dashboard_terminal::testing::RowAction;
    use std::time::Instant;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️task-filter.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let count = case["count"].as_u64().unwrap() as usize;
        let (mut dashboard, mut tui) = view();
        for index in 0..count {
            let id = format!("task-{index:05}");
            let status = if index % 2 == 0 { SessionStatus::Running } else { SessionStatus::Exited };
            dashboard.sessions.insert(id.clone(), session(&id, label("run", &format!("ärger-{index:05}"), ""), status, (index % 2 != 0).then_some(0)));
        }
        dashboard.frame(&mut tui);
        press(&mut dashboard, &mut tui, &[ctrl('b'), key('i')]);
        let queries = case["queries"].as_array().unwrap();
        let mut elapsed = Vec::new();
        for (index, query) in queries.iter().enumerate() {
            let text = query["text"].as_str().unwrap();
            let event = if index == 0 { Event::Paste(text.into()) } else { key(text.chars().last().unwrap()) };
            let now = Instant::now();
            press(&mut dashboard, &mut tui, &[event]);
            elapsed.push(now.elapsed().as_micros());
            let mut ids = dashboard.windows[0].pane.rows.iter().filter_map(|(_, action)| if let RowAction::Session(id) = action { Some(id.as_str()) } else { None }).collect::<Vec<_>>();
            ids.sort_unstable();
            let expected = query["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
            assert_eq!(ids, expected, "{count} tasks query {text}");
        }
        eprintln!("retained-task-filter count={count} microseconds={elapsed:?}");
    }
}

#[test]
fn task_status_filters_match_exact_lifecycle_in_both_languages() {
    use dashboard_terminal::testing::RowAction;
    use dashboard_wire::agent_jobs::{Job, Observed, POLICY};
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("🧫️task-status-filter.json")).unwrap();
    for language in ["en", "de"] {
        let (mut dashboard, mut tui) = small_view(language);
        for row in fixture["sessions"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            let status = serde_json::from_value(row["status"].clone()).unwrap();
            let mut task = session(id, label("run", id, ""), status, None);
            task.ready_url = row["readyUrl"].as_str().map(str::to_string)
                .or_else(|| (row["ready"] == true).then(|| "http://localhost:3000".to_owned()));
            if status == SessionStatus::Running {
                let expected = if row["ready"] == true { Status::Info } else { Status::Running };
                assert_eq!(Dashboard::status_of(&task), expected, "{language} {id}");
            }
            if let Some(worker) = row["worker"].as_str() {
                task.command.command_id = "tool:repo/fleet-test-worker".into();
                task.command.label.parameters = vec![
                    ("worker".into(), worker.into()),
                    ("file".into(), "fixture.test".into()),
                ];
            }
            dashboard.sessions.insert(id.into(), task);
        }
        let now = dashboard_wire::ipc::now_ms();
        let jobs = fixture["jobs"].as_array().unwrap().iter().map(|row| {
            let status = serde_json::from_value(row["status"].clone()).unwrap();
            let observed_ms = if row["stale"].as_bool() == Some(true) {
                now - POLICY.observation_stale_ms - 1
            } else { now };
            Observed {
                job: Job {
                    id: row["id"].as_str().unwrap().into(),
                    tool: "run-tests".into(),
                    agent: "fixture".into(),
                    sequence: 1,
                    updates: 0,
                    status,
                    exit_code: (status == dashboard_wire::agent_jobs::Status::Finished).then_some(0),
                },
                observed_ms,
            }
        }).collect();
        let workspace = dashboard.agent_scope.clone();
        dashboard.apply(&mut tui, Message::Control(ServerMsg::AgentJobs { workspace, jobs }));
        dashboard.frame(&mut tui);
        for case in fixture["queries"].as_array().unwrap() {
            let query = case["text"].as_str().unwrap();
            press(&mut dashboard, &mut tui, &[ctrl('b'), key('i'), Event::Paste(query.into())]);
            let mut ids = dashboard.windows[0].pane.rows.iter().filter_map(|(_, action)| match action {
                RowAction::Session(id) | RowAction::AgentJob(id) => Some(id.as_str()),
                _ => None,
            }).collect::<Vec<_>>();
            ids.sort_unstable();
            let expected = case["ids"].as_array().unwrap().iter()
                .map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
            assert_eq!(ids, expected, "{language} query {query}");
            press(&mut dashboard, &mut tui, &[named(Key::Esc)]);
        }
    }
}
