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
