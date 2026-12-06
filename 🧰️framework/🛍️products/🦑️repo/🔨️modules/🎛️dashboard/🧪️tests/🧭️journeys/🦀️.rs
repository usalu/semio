//! 🧭️ Pseudo-terminal journeys of the semio dashboard (feature: ./🥒️.feature, scenarios tagged @pty).
//! The binary is the real `semio`; `portable-pty` is the terminal driver and `vt100` the screen model, so
//! every assertion reads what a person would read on the screen.

use semio_framework_test_fixtures::repo_root;

#[path = "🧰️steps/🦀️.rs"]
mod steps;
#[path = "🖥️terminal/🦀️.rs"]
mod terminal;
#[path = "🏗️workspace/🦀️.rs"]
mod workspace;
#[cfg(unix)]
#[path = "📡️relay/🦀️.rs"]
mod relay;

use std::time::Duration;
use steps::{SLOW, assert_repaint_consistent, command_id, open, parse_load_average, restore, scaled, shows_end, start, tasks, time_scale, wait_task};
use workspace::Workspace;

fn wait_json(path: &std::path::Path, what: &str) -> serde_json::Value {
    let deadline = std::time::Instant::now() + SLOW;
    loop {
        if let Ok(bytes) = std::fs::read(path) { if let Ok(value) = serde_json::from_slice(&bytes) { return value; } }
        assert!(std::time::Instant::now() < deadline, "no {what} at {}", path.display());
        std::thread::sleep(Duration::from_millis(40));
    }
}

fn on_screen(text: &str) -> String {
    let fixture = workspace::journey_fixture();
    let widths: serde_json::Value = serde_json::from_slice(&std::fs::read(repo_root!().join(fixture["widthProbe"]["fixture"].as_str().unwrap())).unwrap()).unwrap();
    widths["cases"].as_array().unwrap().iter().filter(|case| case["text"] != case["scalarText"]).fold(text.to_string(), |shown, case| shown.replace(case["text"].as_str().unwrap(), case["scalarText"].as_str().unwrap()))
}

fn process_alive(pid: u64) -> bool {
    let pid = pid.to_string();
    if cfg!(windows) {
        std::process::Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH"]).output().is_ok_and(|answer| String::from_utf8_lossy(&answer.stdout).split_whitespace().any(|word| word == pid))
    } else { std::process::Command::new("kill").args(["-0", &pid]).output().is_ok_and(|answer| answer.status.success()) }
}

fn tab_chip(text: &str, label: &str, right: bool, bottom: bool) -> Option<(usize, usize, Vec<String>)> {
    let rows: Vec<Vec<char>> = text.lines().map(|line| line.chars().collect()).collect();
    for (y, row) in rows.iter().enumerate() {
        let line: String = row.iter().collect();
        for (byte, _) in line.match_indices(label) {
            let first = line[..byte].chars().count();
            if (first > 60) != right || (y > 17) != bottom || y == 0 || y + 1 >= rows.len() { continue; }
            let x = row[..first].iter().rposition(|character| matches!(character, '┃' | '│' | '║' | '|'))?;
            let end = first + label.chars().count();
            let last = end + row[end..].iter().position(|character| matches!(character, '┃' | '│' | '║' | '|'))?;
            if rows[y - 1..=y + 1].iter().any(|row| row.len() <= last) { continue; }
            return Some((x, y - 1, rows[y - 1..=y + 1].iter().map(|row| row[x..=last].iter().collect()).collect()));
        }
    }
    None
}

fn vertical_frame_edges(screen: &str) -> Vec<usize> {
    screen.lines().nth(16).unwrap_or_default().chars().enumerate()
        .filter_map(|(column, ch)| matches!(ch, '┃' | '│' | '║' | '|').then_some(column)).collect()
}

fn same_tab_chip(actual: &(usize, usize, Vec<String>), expected: &(usize, usize, Vec<String>)) -> bool {
    actual.0 == expected.0 && actual.1 == expected.1 && actual.2[1] == expected.2[1]
}

#[test]
fn a_selected_overview_task_can_be_stopped_in_both_languages() {
    stop_selected_overview_task(false, false);
}

#[test]
fn a_failed_task_can_be_restarted_with_its_visible_overview_shortcut() {
    let fixture = workspace::journey_fixture();
    let monitoring = &fixture["taskMonitoring"];
    let restart = &monitoring["restartTask"];
    let command = restart["commandId"].as_str().unwrap();
    let name = restart["taskName"].as_str().unwrap();
    let key = restart["key"].as_str().unwrap();
    let receipt = restart["receipt"].as_str().unwrap();
    let code = restart["exitCode"].as_i64().unwrap();
    let binding = serde_json::json!({"prefix.restart-task": [key]}).to_string();
    for locale in ["en", "de"] {
        let form = &fixture["localizedForm"]["labels"][locale];
        let labels = &monitoring["labels"][locale];
        let ws = Workspace::new("restart from tasks");
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale, "--bindings", &binding], &ws.root, &ws.env(), steps::ROWS, 80);
        term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        let start = form["start"].as_str().unwrap();
        let screen = term.wait_until("failed task form or output", SLOW, |screen| screen.contains(receipt) || screen.contains(start)).unwrap();
        if !screen.contains(receipt) { term.send(terminal::ENTER); }
        term.wait_for(receipt, SLOW).unwrap();
        let first = wait_task(&ws, "failed check", |task| command_id(task) == command && task["code"] == code);
        let session = first["session"].as_str().unwrap();
        term.leader("h");
        let ended = labels["exited"].as_str().unwrap();
        term.wait_until("failed overview row", SLOW, |screen| screen.lines().any(|line| line.contains(name) && line.contains(ended))).unwrap();
        term.send(b"\x1b[F");
        let hint = restart["hints"][locale].as_str().unwrap();
        term.wait_for(hint, scaled(Duration::from_millis(monitoring["deadlineMilliseconds"].as_u64().unwrap()))).unwrap();
        let started = std::time::Instant::now();
        term.leader(key);
        let retried = wait_task(&ws, "same failed check after restart", |task| {
            task["session"] == session && task["code"] == code && task["startedMs"].as_u64() > first["endedMs"].as_u64()
        });
        assert_eq!(tasks(&ws).into_iter().filter(|task| command_id(task) == command).collect::<Vec<_>>(), vec![retried]);
        assert_eq!(ws.ok(&["logs", session]).lines().filter(|line| line.trim() == receipt).count(), 2);
        term.wait_for(hint, SLOW).unwrap();
        term.send(terminal::ENTER);
        term.wait_until("both attempts in the task output", SLOW, |screen| screen.matches(receipt).count() == 2).unwrap();
        term.checkpoint(&format!("overview-restart-{locale}"));
        eprintln!("{locale} overview restart to exact repeated receipt {:?}", started.elapsed());
        ws.assert_paths();
    }
}

#[test]
fn noisy_task_output_keeps_keyboard_navigation_and_stop_responsive() {
    let fixture = workspace::journey_fixture();
    let noisy = &fixture["noisyOutput"];
    let command = noisy["command"].as_str().unwrap();
    let marker = noisy["marker"].as_str().unwrap();
    let receipt = noisy["receipt"].as_str().unwrap();
    for locale in ["en", "de"] {
        let form = &fixture["localizedForm"]["labels"][locale];
        let labels = &fixture["taskMonitoring"]["labels"][locale];
        let caption = noisy["tool"]["id"].as_str().unwrap();
        let ws = Workspace::with_fixture_tool("continuous output keyboard access", "noisyOutput");
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &ws.env(), steps::ROWS, 80);
        term.wait_for(form["newTask"].as_str().unwrap(),SLOW).unwrap();
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(),SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(),SLOW).unwrap();
        term.send(terminal::ENTER);
        let form_start = form["start"].as_str().unwrap();
        let screen = term.wait_until("noisy output form or fixture marker",SLOW,|screen| screen.contains(marker)||screen.contains(form_start)).unwrap();
        if !screen.contains(marker){term.send(terminal::ENTER);}
        term.wait_for(marker,SLOW).unwrap();
        let live = wait_task(&ws,"output producer admitted",|task| command_id(task)==command&&task["status"]=="running");
        let session = live["session"].as_str().unwrap();
        std::fs::write(ws.root.join("start-noise"), b"").unwrap();
        let deadline = std::time::Instant::now()+SLOW;
        while !ws.root.join("noise-started").exists() {
            assert!(std::time::Instant::now()<deadline,"no live output start");
            std::thread::sleep(Duration::from_millis(2));
        }
        term.wait_for("0123456789abcdef",SLOW).unwrap();
        let started = std::time::Instant::now();
        term.leader("h");
        let running = labels["running"].as_str().unwrap();
        term.wait_until("overview receives the navigation key under output load",SLOW,|screen| screen.lines().any(|line| line.contains(caption)&&line.contains(running))).unwrap();
        let navigation = started.elapsed();
        eprintln!("{locale} noisy output navigation {navigation:?}");
        assert!(navigation < scaled(Duration::from_millis(noisy["maximumNavigationMilliseconds"].as_u64().unwrap())), "{locale} navigation took {navigation:?}");
        term.send(b"\x1b[F");
        let started=std::time::Instant::now();
        term.leader("c");
        let stopped=wait_task(&ws,"original noisy task stopped",|task| task["session"]==session&&task["code"]==130);
        let stop=started.elapsed();
        assert!(stop < scaled(Duration::from_millis(noisy["maximumStopMilliseconds"].as_u64().unwrap())), "{locale} stop took {stop:?}");
        assert_eq!(stopped["startedMs"],live["startedMs"]);
        assert_eq!(std::fs::read_to_string(ws.root.join("noise-stop")).unwrap().trim(),receipt);
        eprintln!("{locale} noisy output navigation {navigation:?}, exact cancellation {stop:?}");
        term.checkpoint(&format!("bounded-noisy-output-{locale}"));
    }
}

#[cfg(unix)]
#[test]
fn a_selected_overview_task_can_be_stopped_during_disconnection() {
    stop_selected_overview_task(true, false);
}

#[test]
fn a_second_dashboard_can_stop_only_the_selected_task_group() {
    let fixture = workspace::journey_fixture();
    let monitoring = &fixture["taskMonitoring"];
    let flow = &monitoring["stopGroup"];
    let members: Vec<_> = flow["members"].as_array().unwrap().iter().map(|member| member.as_str().unwrap()).collect();
    let outside = flow["outside"].as_str().unwrap();
    let name = flow["selectedName"].as_str().unwrap();
    let selected = members.iter().copied().find(|command| command.rsplit('/').next() == Some(name)).unwrap();
    let filter = fixture["listFilter"]["key"].as_str().unwrap();
    let deadline = scaled(Duration::from_millis(monitoring["deadlineMilliseconds"].as_u64().unwrap()));
    for (locale, key_field) in [("en", "key"), ("de", "alternateKey")] {
        let key = flow[key_field].as_str().unwrap();
        let ws = Workspace::new("stop selected group");
        ws.ok(&["run", outside, "--detach"]);
        let separate = wait_task(&ws, "independent task", |task| command_id(task) == outside && task["status"] == "running");
        let mut bindings = serde_json::json!({"prefix.filter-rows": [filter]});
        if key_field == "alternateKey" { bindings["prefix.stop-group"] = serde_json::json!([key]); }
        let bindings = bindings.to_string();
        let open_view = || terminal::Terminal::spawn(&workspace::binary(), &["--language", locale, "--bindings", &bindings], &ws.root, &ws.env(), steps::ROWS, 80);
        let form = &fixture["localizedForm"]["labels"][locale];
        let labels = &monitoring["labels"][locale];
        let mut first = open_view();
        first.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        first.leader("n");
        first.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        first.type_text(flow["commandId"].as_str().unwrap());
        first.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        first.send(terminal::ENTER);
        let start = form["start"].as_str().unwrap();
        let marker = flow["marker"].as_str().unwrap();
        let screen = first.wait_until("group launch form or output", SLOW, |screen| screen.contains(marker) || screen.contains(start)).unwrap();
        if !screen.contains(marker) { first.send(terminal::ENTER); }
        first.wait_for(marker, SLOW).unwrap();
        let initial: Vec<_> = members.iter().map(|command| wait_task(&ws, "running group member", |task| command_id(task) == *command && task["status"] == "running")).collect();
        let group = initial[0]["group"].as_str().unwrap();
        assert!(initial.iter().all(|member| member["group"] == group));
        first.leader("h");
        let mut second = open_view();
        second.wait_for(name, SLOW).unwrap();
        second.leader("h");
        second.leader(filter);
        second.wait_for(fixture["listFilter"]["placeholders"][locale]["tasks"].as_str().unwrap(), SLOW).unwrap();
        second.type_text(name);
        second.send(terminal::ENTER);
        let hint = flow["hints"][locale].as_str().unwrap().replace("{key}", key);
        second.wait_for(&hint, deadline).unwrap();
        let stop = std::time::Instant::now();
        second.leader(key);
        let exited = labels["exited"].as_str().unwrap();
        second.wait_until("selected group member exited", deadline, |screen| screen.lines().any(|line| line.contains(name) && line.contains(exited))).unwrap();
        first.wait_until("first view sees every member exit", deadline, |screen| members.iter().all(|command| {
            let member = command.rsplit('/').next().unwrap();
            screen.lines().any(|line| line.contains(member) && line.contains(exited))
        })).unwrap();
        let elapsed = stop.elapsed();
        for member in &initial {
            let ended = wait_task(&ws, "same group member exited", |task| task["session"] == member["session"] && task["status"] == "exited");
            assert_eq!(ended["startedMs"], member["startedMs"]);
        }
        assert_eq!(wait_task(&ws, "unrelated task keeps running", |task| task["session"] == separate["session"] && task["status"] == "running")["pid"], separate["pid"]);
        second.leader("r");
        let restarted = wait_task(&ws, "selected member restarts independently", |task| command_id(task) == selected && task["status"] == "running");
        assert!(restarted["group"].is_null());
        assert!(initial.iter().any(|member| member["session"] == restarted["session"]));
        second.checkpoint(&format!("overview-stop-group-{locale}"));
        eprintln!("{locale} group stop to both views {elapsed:?}");
        ws.assert_paths();
    }
}

#[cfg(unix)]
#[test]
fn a_launch_stranded_before_the_daemon_reaches_the_same_task_after_reconnect() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["taskMonitoring"];
    let delivery: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌀️control-plane/📬️delivery.json")).unwrap();
    let launch: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌀️control-plane/📨️launch-recovery.json")).unwrap();
    let command = flow["commandId"].as_str().unwrap();
    let marker = flow["marker"].as_str().unwrap();
    for (locale, withdrawn, admitted) in [("en", false, false), ("de", false, false), ("en", true, false), ("de", true, false), ("en", true, true), ("de", true, true)] {
        let labels = &flow["labels"][locale];
        let form = &fixture["localizedForm"]["labels"][locale];
        let ws = Workspace::new("recover one launch");
        let relay = relay::Relay::start(&ws);
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
        let connected = format!(" · {}", delivery["stops"]["connected"][locale].as_str().unwrap());
        term.wait_for(&connected, SLOW).unwrap();
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        relay.break_next_start(&ws.root, admitted);
        term.send(terminal::ENTER);
        if term.wait_for(form["start"].as_str().unwrap(), Duration::from_millis(300)).is_ok() { term.send(terminal::ENTER); }
        let dropped = relay.dropped_start(&ws.root);
        assert_eq!(dropped["receipt"]["sequence"], 1);
        assert!(dropped["receipt"]["epoch"].is_string());
        let id = dropped["members"][0]["session_id"].as_str().unwrap();
        term.wait_until("offline launch", SLOW, |screen| !screen.contains(&connected)).unwrap();
        assert!(!term.text().contains(marker));
        if withdrawn {
            term.leader("c");
            let queued = launch["stopQueued"][locale].as_str().unwrap();
            let withdrawn_notice = launch["withdrawn"][locale].as_str().unwrap();
            term.wait_until("offline Stop requested", SLOW, |screen| screen.contains(queued) || screen.contains(withdrawn_notice)).unwrap();
            let displayed_queued = term.text().contains(queued);
            let resumed = std::time::Instant::now();
            relay.resume(&ws.root);
            term.wait_for(&connected, SLOW).unwrap();
            term.leader("h");
            let name = flow["taskName"].as_str().unwrap();
            let exited = labels["exited"].as_str().unwrap();
            term.wait_until("withdrawn launch settled", SLOW, |screen| screen.lines().any(|line| line.contains(name) && line.contains(exited))).unwrap();
            if admitted {
                let receipt = wait_task(&ws, "admitted launch stopped", |task| task["session"] == id && task["status"] == "exited");
                assert_eq!(receipt["code"], 130);
                assert!(receipt["startedMs"].as_u64().unwrap() > 0);
                assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == command).count(), 1);
                assert!(displayed_queued);
                eprintln!("{locale} admitted but unacknowledged launch stopped after {:?}", resumed.elapsed());
            } else {
                assert!(!tasks(&ws).iter().any(|task| command_id(task) == command));
            }
            term.checkpoint(&format!("launch-withdrawn-{locale}"));
            continue;
        }
        let resumed = std::time::Instant::now();
        relay.resume(&ws.root);
        term.wait_for(marker, SLOW).unwrap();
        let running = wait_task(&ws, "recovered running task", |task| task["session"] == id && task["status"] == "running");
        assert_eq!(command_id(&running), command);
        assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == command).count(), 1);
        term.checkpoint(&format!("launch-reconnect-{locale}"));
        eprintln!("{locale} recovered launch to output {:?}", resumed.elapsed());
    }
}

fn stop_selected_overview_task(disconnect: bool, filtered: bool) {
    let fixture = workspace::journey_fixture();
    let delivery: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌀️control-plane/📬️delivery.json")).unwrap();
    let flow = &fixture["taskMonitoring"];
    let command = flow["commandId"].as_str().unwrap();
    let marker = flow["marker"].as_str().unwrap();
    let name = flow["taskName"].as_str().unwrap();
    let deadline = scaled(Duration::from_millis(flow["deadlineMilliseconds"].as_u64().unwrap()));
    for locale in ["en", "de"] {
        let labels = &flow["labels"][locale];
        let label = |key: &str| labels[key].as_str().unwrap();
        let form = &fixture["localizedForm"]["labels"][locale];
        let ws = Workspace::new("overview stop");
        #[cfg(unix)]
        let relay = disconnect.then(|| relay::Relay::start(&ws));
        let filters = &fixture["listFilter"];
        let decoy = filters["decoyTask"].as_str().unwrap();
        if filtered { ws.ok(&["run", decoy, "--detach"]); }
        let bindings = serde_json::json!({"prefix.filter-rows": [filters["key"].as_str().unwrap()]}).to_string();
        let opened = std::time::Instant::now();
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale, "--bindings", &bindings], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
        term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        let first_frame = opened.elapsed();
        term.leader("n");
        term.wait_for(label("launcher"), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(label("matched"), SLOW).unwrap();
        let started_at = std::time::Instant::now();
        term.send(terminal::ENTER);
        let start = form["start"].as_str().unwrap();
        let screen = term.wait_until("task form or output", SLOW, |screen| screen.contains(marker) || screen.contains(start)).unwrap();
        if !screen.contains(marker) { term.send(terminal::ENTER); }
        term.wait_for(marker, SLOW).unwrap();
        let ready = started_at.elapsed();
        term.type_text(flow["input"].as_str().unwrap());
        term.send(terminal::ENTER);
        term.wait_for(flow["echo"].as_str().unwrap(), SLOW).unwrap();
        let task = wait_task(&ws, "overview task running", |task| command_id(task) == command && task["status"] == "running");
        term.leader("h");
        let row_has = |screen: &str, status: &str| screen.lines().any(|line| line.contains(name) && line.contains(status));
        term.wait_until("running overview row", SLOW, |screen| row_has(screen, label("running"))).unwrap();
        if filtered {
            let typed = std::time::Instant::now();
            term.leader(filters["key"].as_str().unwrap());
            term.wait_for(filters["placeholders"][locale]["tasks"].as_str().unwrap(), SLOW).unwrap();
            term.type_text(&format!("{} {name}", label("running")));
            term.send(terminal::ENTER);
            term.wait_until("filter selects the matching task", deadline, |screen| row_has(screen, label("running")) && !screen.lines().any(|line| line.contains("ticker") && line.contains(label("running")))).unwrap();
            eprintln!("{locale} selected task filter {:?}", typed.elapsed());
        } else { term.send(b"\x1b[F"); }
        term.wait_for(label("stopHint"), SLOW).unwrap();
        #[cfg(unix)]
        if let Some(relay) = &relay {
            let connected = format!(" · {}", delivery["stops"]["connected"][locale].as_str().unwrap());
            term.wait_for(&connected, SLOW).unwrap();
            relay.pause(&ws.root);
            term.wait_until("offline task overview", SLOW, |screen| !screen.contains(&connected)).unwrap();
        }
        let stop = std::time::Instant::now();
        term.leader("c");
        if disconnect {
            term.wait_for(delivery["stops"]["waiting"][locale].as_str().unwrap(), SLOW).unwrap();
            assert!(process_alive(task["pid"].as_u64().unwrap()));
            #[cfg(unix)]
            relay.as_ref().unwrap().resume(&ws.root);
        }
        if filtered {
            term.wait_for(if locale == "de" { "Keine Treffer" } else { "No matches" }, deadline).unwrap();
            term.send(terminal::ESCAPE);
        }
        term.wait_until("stopped overview row", deadline, |screen| row_has(screen, label("exited")))
            .unwrap_or_else(|screen| panic!("{locale}: selected task was still running after {:?}\n{screen}", stop.elapsed()));
        eprintln!("{locale} first frame {first_frame:?}, launch to process output {ready:?}, overview stop to exited {:?}", stop.elapsed());
        let ended = wait_task(&ws, "overview task exited", |ended| ended["session"] == task["session"] && ended["status"] == "exited");
        assert_eq!(command_id(&ended), command);
        if filtered { assert!(tasks(&ws).iter().any(|task| command_id(task) == decoy && task["status"] == "running")); }
        term.checkpoint(&format!("overview-stop-{disconnect}-{locale}"));
        ws.assert_paths();
    }
}

#[test]
fn the_fleet_shows_live_detail_and_store_loss_in_both_languages() { watch_fleet(false); }

#[test]
fn a_custom_filter_selects_the_right_task_and_fleet_origin_in_both_languages() {
    stop_selected_overview_task(false, true);
    watch_fleet(true);
}

#[test]
fn a_full_retained_history_reopens_and_filters_from_the_keyboard() {
    let fixture = workspace::journey_fixture();
    let history = &fixture["retainedSessions"];
    let id = history["idPrefix"].as_str().unwrap();
    let title = history["titlePrefix"].as_str().unwrap();
    let count = history["count"].as_u64().unwrap();
    let index = history["matchingIndex"].as_u64().unwrap();
    let budget = scaled(Duration::from_millis(history["interactionMilliseconds"].as_u64().unwrap()));
    for language in ["en", "de"] {
        let ws = Workspace::with_fixture_tool("history", "terminalReceipt");
        let labels = &history["languages"][language];
        let journal = ws.root.join(".🧬semio/🦑️repo/⚡️cache/🎛️dashboard");
        let logs = journal.join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        let log_bytes = history["archiveBytes"].as_u64().unwrap() as usize;
        let archive_label = history["archiveMarker"].as_str().unwrap();
        let mut events = String::new();
        for item in 0..count {
            let event = serde_json::json!({"type":"session_changed","session":{
                "session_id":format!("{id}{item:03}"),"command":{"cmd":format!("{title}{item:03}"),"args":[],"cwd":ws.root,"env":[],"cols":80,"rows":24},
                "status":"exited","pid":null,"code":0,"started_ms":1000+item,"ended_ms":2000+item
            }});
            events.push_str(&event.to_string());
            events.push('\n');
            let suffix = format!("\r\n{archive_label}-{item:03}\r\n");
            let mut output = vec![b'x'; log_bytes - suffix.len()];
            output.extend_from_slice(suffix.as_bytes());
            let hash = history["archivePathHashes"][item as usize].as_str().unwrap();
            std::fs::write(logs.join(format!("{id}{item:03}-{hash}.0.log")), output).unwrap();
        }
        std::fs::write(journal.join("events.jsonl"), events).unwrap();
        let mut environment = ws.env();
        environment.retain(|(key, _)| key != "SEMIO_LANGUAGE");
        environment.push(("SEMIO_LANGUAGE".into(), language.into()));
        let start = std::time::Instant::now();
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &[], &ws.root, &environment, steps::ROWS, steps::COLS);
        term.wait_for(labels["first"].as_str().unwrap(), budget).unwrap();
        let first = start.elapsed();
        eprintln!("{language} first frame {first:?}");
        term.leader("h");
        term.leader("i");
        term.wait_for(labels["filter"].as_str().unwrap(), budget.saturating_sub(start.elapsed())).unwrap();
        term.type_text(&format!("{id}{index:03}"));
        term.send(terminal::ENTER);
        let row = format!("{title}{index:03}");
        term.wait_until("selected retained session", budget.saturating_sub(start.elapsed()), |screen| screen.lines().any(|line| line.contains(&row) && line.contains(labels["exited"].as_str().unwrap()))).unwrap();
        let filtered = start.elapsed();
        eprintln!("{language} filtered {filtered:?}");
        term.send(terminal::ENTER);
        let receipt = format!("{archive_label}-{index:03}");
        term.wait_for(&receipt, SLOW).unwrap();
        eprintln!("{language} {count} retained tasks and {} MiB logs, first frame {first:?}, filtered in {filtered:?}, selected receipt in {:?}", count as usize * log_bytes / (1024 * 1024), start.elapsed());
        assert_eq!(tasks(&ws).len(), count as usize);
        let receipt_flow = &fixture["terminalReceipt"];
        let command = receipt_flow["commandId"].as_str().unwrap();
        let marker = receipt_flow["marker"].as_str().unwrap();
        let launch = std::time::Instant::now();
        term.leader("n");
        term.wait_for(fixture["taskMonitoring"]["labels"][language]["launcher"].as_str().unwrap(), budget).unwrap();
        term.type_text(command);
        term.wait_for(fixture["taskMonitoring"]["labels"][language]["matched"].as_str().unwrap(), budget).unwrap();
        term.send(terminal::ENTER);
        let start = fixture["localizedForm"]["labels"][language]["start"].as_str().unwrap();
        let screen = term.wait_until("task registered or start form", budget, |screen| screen.contains(marker) || screen.contains(start)).unwrap();
        if !screen.contains(marker) { term.send(terminal::ENTER); }
        term.wait_for(marker, SLOW).unwrap();
        eprintln!("{language} new task ready after {:?}", launch.elapsed());
        let running = wait_task(&ws, "new task beside history", |task| command_id(task) == command && task["status"] == "running");
        let cancellation = std::time::Instant::now();
        term.leader("c");
        let ended = wait_task(&ws, "the exact new task stopped", |task| task["session"] == running["session"] && task["status"] == "exited");
        assert_eq!(ended["code"], 23);
        assert_eq!(ended["startedMs"], running["startedMs"]);
        assert!(ws.ok(&["logs", &format!("{id}{index:03}")]).contains(&receipt));
        eprintln!("{language} exact new task stopped after {:?}", cancellation.elapsed());
    }
}

fn watch_fleet(filtered: bool) {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["taskMonitoring"];
    let origin = flow["origin"].as_str().unwrap();
    let observation: serde_json::Value = serde_json::from_str(include_str!("../../📊️fleet/🧪️tests/🧫️fixtures/observation.json")).unwrap();
    for locale in ["en", "de"] {
        let labels = &flow["labels"][locale];
        let label = |key: &str| labels[key].as_str().unwrap();
        let overview = fixture["localizedForm"]["labels"][locale]["newTask"].as_str().unwrap();
        let ws = Workspace::new("fleet watch");
        let store = ws.root.join("s");
        let directory = store.join("v1/origins").join(origin);
        std::fs::create_dir_all(&directory).unwrap();
        let updated = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        std::fs::write(directory.join("ready.json"), serde_json::to_vec(&serde_json::json!({"state":"ready","ready":true,"updatedMs":updated,"platform":"linux"})).unwrap()).unwrap();
        let filters = &fixture["listFilter"];
        let decoy = filters["decoyOrigin"].as_str().unwrap();
        let total = if filtered { filters["decoyOrigins"].as_u64().unwrap() + 1 } else { 1 };
        for entry in 1..total { std::fs::create_dir_all(store.join("v1/origins").join(format!("{decoy}-{entry:03}"))).unwrap(); }
        let bindings = serde_json::json!({"prefix.filter-rows": [filters["key"].as_str().unwrap()]}).to_string();
        let mut environment = ws.env();
        environment.push(("SEMIO_FLEET_STORE_ROOT".into(), store.display().to_string()));
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale, "--bindings", &bindings], &ws.root, &environment, steps::ROWS, steps::COLS);
        term.wait_for(overview, SLOW).unwrap();
        let split = std::env::var_os("SEMIO_TEST_FLEET_SEPARATE_DAEMON").is_some();
        let build_skew = observation["daemonSkewLabels"][locale].as_str().unwrap();
        term.wait_until("fleet keyboard hint or known mixed-build connection", SLOW, |screen|
            screen.contains(label("fleetHint")) || (split && screen.contains(build_skew))).unwrap();
        let ready = label("ready").replace("1/1", &format!("1/{total}"));
        let live = |screen: &str| screen.contains(label("fleet")) && screen.contains(&ready) && screen.contains(origin);
        let opened = std::time::Instant::now();
        term.leader("W");
        term.wait_until("live fleet summary", SLOW, |screen| if filtered { screen.contains(&ready) && screen.contains(decoy) } else { live(screen) }).unwrap();
        let overview_ready = opened.elapsed();
        let origin_title = format!("{origin} ·");
        let detail_state = format!("· {}", label("detailState"));
        let detail = std::time::Instant::now();
        if filtered {
            term.leader(filters["key"].as_str().unwrap());
            term.wait_for(filters["placeholders"][locale]["fleet"].as_str().unwrap(), SLOW).unwrap();
            term.type_text(filters["originQuery"].as_str().unwrap());
            term.send(terminal::ENTER);
            term.wait_until("fleet filter keeps the total and matches the origin", SLOW, |screen| live(screen) && !screen.contains(decoy)).unwrap();
            eprintln!("{locale} selected fleet filter {:?}", detail.elapsed());
            term.send(terminal::ENTER);
        } else { term.send(b"\x1b[F\r"); }
        term.wait_until("fresh origin detail", SLOW, |screen| screen.lines().any(|line| line.contains(&origin_title) && line.contains(&detail_state))).unwrap();
        let detail_ready = detail.elapsed();
        term.checkpoint(&format!("fleet-detail-{locale}"));
        term.send(terminal::ESCAPE);
        term.wait_for(label("fleet"), SLOW).unwrap();
        if filtered {
            term.wait_until("filtered fleet restored", SLOW, |screen| live(screen) && !screen.contains(decoy)).unwrap();
            term.send(terminal::ENTER);
            term.wait_until("selected origin restored", SLOW, |screen| screen.contains(&origin_title) && screen.contains(&detail_state)).unwrap();
            term.send(terminal::ESCAPE);
            term.wait_for(label("fleet"), SLOW).unwrap();
        }
        let saved = ws.root.join(".cache/f/dashboard-observations/overview.json");
        let writing = std::time::Instant::now();
        while !saved.is_file() && writing.elapsed() < SLOW { std::thread::sleep(Duration::from_millis(10)); }
        assert!(saved.is_file(), "{saved:?}");
        let label = observation["cachedLabels"][locale].as_str().unwrap();
        if !filtered {
            let ready_file = directory.join("ready.json");
            let published = std::fs::read(&ready_file).unwrap();
            let peer = directory.with_file_name("healthy-peer");
            std::fs::create_dir(&peer).unwrap();
            std::fs::write(peer.join("ready.json"), &published).unwrap();
            let interrupted = std::time::Instant::now();
            std::fs::write(&ready_file, observation["interruption"]["malformed"].as_str().unwrap()).unwrap();
            term.wait_until("existing view marks retained readiness stale during a torn read", SLOW, |screen| screen.contains(label) && screen.contains(origin)).unwrap();
            let stale_painted = interrupted.elapsed();
            std::fs::remove_dir_all(peer).unwrap();
            std::fs::write(ready_file, published).unwrap();
            term.wait_until("the same view recovers readiness after publication", SLOW, |screen| live(screen) && !screen.contains(label)).unwrap();
            eprintln!("{locale} torn readiness publication shown as saved after {stale_painted:?}, recovered after {:?}", interrupted.elapsed());
        }
        drop(term);
        let offline = ws.root.join("s-offline");
        std::fs::rename(&store, &offline).unwrap();
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale, "--bindings", &bindings], &ws.root, &environment, steps::ROWS, steps::COLS);
        term.wait_for(overview, SLOW).unwrap();
        let reopened = std::time::Instant::now();
        term.leader("W");
        term.wait_until("saved fleet shows its age and retained rows", SLOW, |screen| screen.contains(label) && screen.contains(if filtered { decoy } else { origin })).unwrap();
        let last_painted = reopened.elapsed();
        if filtered {
            term.leader(filters["key"].as_str().unwrap());
            term.wait_for(filters["placeholders"][locale]["fleet"].as_str().unwrap(),SLOW).unwrap();
            term.type_text(filters["originQuery"].as_str().unwrap());
            term.send(terminal::ENTER);
            term.wait_until("saved fleet still supports origin filtering",SLOW, |screen| screen.contains(label) && screen.contains(origin) && !screen.contains(decoy)).unwrap();
        }
        term.checkpoint(&format!("fleet-unavailable-{locale}"));
        term.leader("h");
        term.wait_for(overview, SLOW).unwrap();
        let restored = std::time::Instant::now();
        std::fs::rename(offline, store).unwrap();
        term.leader("W");
        term.wait_until("fleet recovers after the store comes back", SLOW, |screen| screen.contains(&ready) && screen.contains(origin) && !screen.contains(label)).unwrap();
        eprintln!("{locale} live fleet {overview_ready:?}, detail {detail_ready:?}, saved first paint {last_painted:?}, live recovery {:?}", restored.elapsed());
        ws.assert_paths();
    }
}

#[test]
fn fleet_detail_tracks_readiness_failures_and_live_stage_outcomes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📊️fleet/🧪️tests/🧫️fixtures/readiness.json")).unwrap();
    let origin = fixture["status"]["origin"].as_str().unwrap();
    let baseline = fixture["nowMs"].as_i64().unwrap();
    let journey = workspace::journey_fixture();
    for locale in ["en", "de"] {
        let labels = &fixture["labels"][locale];
        let ws = Workspace::new("fleet worker journal");
        let store = ws.root.join("s");
        let directory = store.join("v1/origins").join(origin);
        std::fs::create_dir_all(&directory).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        let move_time = |row: &mut serde_json::Value, key: &str| row[key] = (row[key].as_i64().unwrap() - baseline + now).into();
        let mut status = fixture["status"].clone();
        for key in ["startedMs", "updatedMs", "nextAttemptMs"] { move_time(&mut status,key); }
        std::fs::write(directory.join("ready.json"),status.to_string()).unwrap();
        let mut journal = fixture["timings"].clone();
        move_time(&mut journal,"updatedMs");
        let move_run = |run: &mut serde_json::Value| for key in ["startedMs","endedMs"] { move_time(run,key); };
        for run in journal["runs"].as_array_mut().unwrap() { move_run(run); }
        let timing_file = directory.join("ready-timings.json");
        std::fs::write(&timing_file,journal.to_string()).unwrap();
        let mut environment = ws.env();
        environment.push(("SEMIO_FLEET_STORE_ROOT".into(),store.display().to_string()));
        let mut term = terminal::Terminal::spawn(&workspace::binary(),&["--language",locale],&ws.root,&environment,steps::ROWS,steps::COLS);
        let overview = journey["localizedForm"]["labels"][locale]["newTask"].as_str().unwrap();
        term.wait_for(overview,SLOW).unwrap();
        let started = std::time::Instant::now();
        term.leader("W");
        term.wait_for(origin,SLOW).unwrap();
        term.send(b"\x1b[F\r");
        term.wait_for(labels["refusal"].as_str().unwrap(),SLOW).unwrap();
        let tail = labels["refusalTail"].as_str().unwrap();
        term.wait_until("wrapped refusal ends with its remedy",SLOW,|screen| {
            screen.lines().map(|line| line.trim_matches(|cell: char| cell=='┃' || cell.is_whitespace()))
                .collect::<Vec<_>>().join(" ").contains(tail)
        }).unwrap();
        term.wait_for(labels["initial"].as_str().unwrap(),SLOW).unwrap();
        let first = started.elapsed();
        let mut next = fixture["nextRun"].clone();
        move_run(&mut next);
        journal["runs"].as_array_mut().unwrap().push(next);
        let changed = std::time::Instant::now();
        std::fs::write(&timing_file,journal.to_string()).unwrap();
        term.wait_for(labels["after"].as_str().unwrap(),SLOW).unwrap();
        let refreshed = changed.elapsed();
        term.send(terminal::ESCAPE);
        term.leader("h");
        term.wait_for(overview,SLOW).unwrap();
        eprintln!("{locale} worker diagnostic {first:?}, journal event {refreshed:?}, returned to tasks");
        ws.assert_paths();
    }
}

#[test]
fn a_draft_starts_and_is_discarded_after_visible_confirmation() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["domainLifecycle"];
    let draft = &flow["draft"];
    let ws = Workspace::new("draft-human-flow");
    let directory = ws.root.join(draft["directory"].as_str().unwrap());
    let mut term = open(&ws);
    domain_form(&mut term, draft["startId"].as_str().unwrap(), "Draft Title");
    term.type_text(draft["title"].as_str().unwrap());
    term.send(b"\x1b[B\x1b[B\x1b[B\r");
    term.wait_for(flow["confirmation"].as_str().unwrap(), SLOW).unwrap();
    assert!(!directory.exists());
    assert!(tasks(&ws).is_empty());
    term.checkpoint("draft-confirmation");
    term.send(terminal::ESCAPE);
    term.wait_until("returning to the draft form", SLOW, |text| text.contains("Draft Title") && !text.contains(flow["confirmation"].as_str().unwrap())).unwrap();
    assert!(!directory.exists());
    term.send(terminal::ENTER);
    term.wait_for(flow["confirmation"].as_str().unwrap(), SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for(draft["startLine"].as_str().unwrap(), SLOW).unwrap();
    let started = wait_task(&ws, "draft created", |task| command_id(task) == draft["startId"].as_str().unwrap() && task["status"] == "exited");
    assert_eq!(started["code"], 0);
    assert!(directory.is_dir());
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 0);
    term.checkpoint("draft-created");
    domain_form(&mut term, draft["discardId"].as_str().unwrap(), "Draft Identifier");
    term.type_text(draft["slug"].as_str().unwrap());
    term.send(b"\x1b[B\x1b[B\x1b[B\r");
    term.wait_for(flow["confirmation"].as_str().unwrap(), SLOW).unwrap();
    assert!(directory.is_dir());
    term.send(terminal::ENTER);
    term.wait_for(draft["discardLine"].as_str().unwrap(), SLOW).unwrap();
    let discarded = wait_task(&ws, "draft discarded", |task| command_id(task) == draft["discardId"].as_str().unwrap() && task["status"] == "exited");
    assert_eq!(discarded["code"], 0);
    assert!(!directory.exists());
    assert_eq!(tasks(&ws).len(), 2);
    term.checkpoint("draft-discarded");
    ws.assert_paths();
}

fn domain_form(term: &mut terminal::Terminal, command: &str, label: &str) {
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text(command);
    term.wait_for("1 of", SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for(label, SLOW).unwrap();
    assert!(term.text().contains(command));
}

fn read_ticket_open_event(listener: &std::net::TcpListener) -> serde_json::Value {
    use std::io::{BufRead, Read, Write};
    let deadline = std::time::Instant::now() + SLOW;
    let mut socket = loop {
        match listener.accept() {
            Ok((socket, _)) => break socket,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(std::time::Instant::now() < deadline, "the ticket writer emitted no coordinator event");
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("private coordinator listener: {error}"),
        }
    };
    socket.set_nonblocking(false).unwrap();
    socket.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut reader = std::io::BufReader::new(&mut socket);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim_end(), "POST /api/v1/events HTTP/1.1");
    let mut size = None;
    loop {
        line.clear();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        if line == "\r\n" { break; }
        if let Some(value) = line.strip_prefix("Content-Length: ") { size = Some(value.trim().parse::<usize>().unwrap()); }
    }
    let mut body = vec![0; size.filter(|size| *size <= 16_384).expect("bounded event body")];
    reader.read_exact(&mut body).unwrap();
    socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[test]
fn two_dashboard_clients_open_the_first_ticket_without_overwriting() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["newTicket"];
    let ws = Workspace::new("first-ticket");
    let meta = ws.root.join(".🧬semio/🦑️repo");
    let goal_id = flow["goal"].as_str().unwrap();
    let goals = meta.join("🎯️goals");
    for id in [goal_id.split('/').next().unwrap(), goal_id] {
        let folder = goals.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("🎯️goal.json"), br#"{"title":"Dashboard Creation","status":"open"}"#).unwrap();
    }
    let tickets = meta.join("🎫️tickets");
    assert!(!tickets.exists());
    let command = flow["commandId"].as_str().unwrap();
    let coordinator = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    coordinator.set_nonblocking(true).unwrap();
    let address = coordinator.local_addr().unwrap().to_string();
    let open_view = |locale: &str| {
        let mut env = ws.env();
        env.push(("COMPOSE_SERVER_ADDR".into(), address.clone()));
        env.push(("COMPOSE_SERVER_TOKEN".into(), String::new()));
        terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &env, steps::ROWS, steps::COLS)
    };
    let mut english = open_view("en");
    let mut german = open_view("de");
    let ready = std::time::Instant::now();
    for (locale, term) in [("en", &mut english), ("de", &mut german)] {
        let labels = &fixture["taskMonitoring"]["labels"][locale];
        let form = &fixture["localizedForm"]["labels"][locale];
        let row = &flow["launches"][locale];
        term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), Duration::from_secs(8)).unwrap_or_else(|screen| panic!("the empty dashboard offered no ticket creation: {screen}"));
        term.send(terminal::ENTER);
        term.wait_for(row["titleLabel"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(flow["title"].as_str().unwrap());
        term.send(b"\x1b[B");
        term.type_text(goal_id);
        term.send(b"\x1b[B");
        term.type_text(row["prompt"].as_str().unwrap());
        term.send(b"\x1b[B");
        for _ in 0..row["clientSteps"].as_u64().unwrap() { term.send(b"\x1b[C"); }
        term.wait_for(row["client"].as_str().unwrap(), SLOW).unwrap();
        term.send(b"\x1b[B\x1b[B\x1b[B\r");
        let confirmation = row["confirmation"].as_str().unwrap();
        term.wait_for(confirmation, SLOW).unwrap();
        term.send(terminal::ESCAPE);
        term.wait_until("escape returns to the unsent ticket form", SLOW, |screen|
            screen.contains(row["titleLabel"].as_str().unwrap()) && screen.contains(flow["title"].as_str().unwrap()) && !screen.contains(confirmation)).unwrap();
        assert!(!tickets.exists());
        assert!(tasks(&ws).is_empty());
        assert_eq!(coordinator.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        term.send(terminal::ENTER);
        term.wait_for(confirmation, SLOW).unwrap();
    }
    eprintln!("two first-ticket launch forms ready after {:?}", ready.elapsed());
    assert!(tasks(&ws).is_empty());
    let confirmed = std::time::Instant::now();
    english.send(terminal::ENTER);
    german.send(terminal::ENTER);
    let envelope = read_ticket_open_event(&coordinator);
    let deadline = std::time::Instant::now() + SLOW;
    let (created, refused) = loop {
        let launches: Vec<_> = tasks(&ws).into_iter().filter(|task| command_id(task) == command && task["status"] == "exited").collect();
        if launches.len() == 2 {
            let created = launches.iter().find(|task| task["code"] == 0).expect("one ticket creation succeeded");
            let refused = launches.iter().find(|task| task["code"] == 1).expect("the competing launch failed");
            break (created.clone(), refused.clone());
        }
        assert!(std::time::Instant::now() < deadline, "both supervised opens did not finish: {launches:?}");
        std::thread::sleep(Duration::from_millis(40));
    };
    eprintln!("two confirmed ticket opens settled after {:?}", confirmed.elapsed());
    assert_ne!(created["session"], refused["session"]);
    assert_eq!(coordinator.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    let directories = |path: &std::path::Path| std::fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).collect::<Vec<_>>();
    let folders: Vec<_> = directories(&tickets).iter().flat_map(|year| directories(year)).flat_map(|month| directories(&month)).flat_map(|day| directories(&day)).collect();
    assert_eq!(folders.len(), 1);
    let folder = &folders[0];
    assert_eq!(folder.file_name().unwrap(), flow["slug"].as_str().unwrap());
    let document = wait_json(&folder.join("🎫️ticket.json"), "first canonical ticket document");
    assert_eq!(document["status"], "open");
    assert_eq!(document["title"], flow["title"]);
    assert_eq!(document["goal"], flow["goal"]);
    assert_eq!(document["emoji"], flow["emoji"]);
    assert_eq!(std::fs::read(folder.join("📌️important/📝️.md")).unwrap(), b"");
    let interactions = document["interactions"].as_array().unwrap();
    assert_eq!(interactions.len(), 1);
    let event = &interactions[0];
    assert_eq!(event["kind"], "ticket.open");
    assert_eq!(envelope["kind"], "ticket.open.ended");
    assert_eq!(envelope["source"], "repo-cli");
    for (name, value) in [("title", &document["title"]), ("goal", &document["goal"]), ("slug", &flow["slug"]), ("prompt", &event["prompt"]), ("client", &event["client"]), ("author", &event["author"])] { assert_eq!(&envelope["payload"][name], value, "{name}"); }
    assert!(event["date"].as_str().is_some_and(|date| !date.is_empty()));
    assert!(event["system"].as_str().is_some_and(|system| matches!(system, "mac" | "linux" | "windows")));
    let (language, winner, loser) = if event["client"] == flow["launches"]["en"]["client"] { ("en", &mut english, &mut german) } else { ("de", &mut german, &mut english) };
    assert_eq!(event["client"], flow["launches"][language]["client"]);
    assert_eq!(event["prompt"], flow["launches"][language]["prompt"]);
    winner.wait_for(flow["launches"][language]["opened"].as_str().unwrap(), SLOW).unwrap();
    loser.wait_for("ticket folder already exists", SLOW).unwrap();
    loser.leader("n");
    loser.type_text(&format!("ticket.show: {}", flow["slug"].as_str().unwrap()));
    loser.wait_until("the other client sees the opened ticket", SLOW, |screen| screen.contains("ticket.show:") && screen.contains(flow["slug"].as_str().unwrap()) && screen.lines().any(|line| line.contains("repo:ticket.show:"))).unwrap();
    ws.assert_paths();
}

#[test]
fn a_new_ticket_task_becomes_launchable_in_the_running_dashboard() {
    let fixture = workspace::journey_fixture();
    let ticket = &fixture["ticketTask"];
    let flow = &fixture["taskMonitoring"];
    let command = ticket["commandId"].as_str().unwrap();
    for language in ["en", "de"] {
        let ws = Workspace::new("live-ticket-task");
        let folder = ws.root.join(ticket["folder"].as_str().unwrap());
        std::fs::create_dir_all(folder.parent().unwrap()).unwrap();
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", language], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
        let labels = &flow["labels"][language];
        let form = &fixture["localizedForm"]["labels"][language];
        term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        let cache = ws.root.join(".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/commands.json");
        assert_eq!(wait_json(&cache, "initial command inventory")["complete"], true);
        std::fs::create_dir(&folder).unwrap();
        let mut document = fixture["domainLifecycle"]["reopen"]["document"].clone();
        document["title"] = ticket["title"].clone();
        document["status"] = "open".into();
        document["interactions"].as_array_mut().unwrap().truncate(1);
        let state = folder.join("🎫️ticket.json");
        std::fs::write(&state, serde_json::to_vec(&document).unwrap()).unwrap();
        let mut declaration = ticket["declaration"].clone();
        declaration["tools"][0]["command"][1] = workspace::fixture_script().display().to_string().into();
        std::fs::write(folder.join("🎮️commands.json"), serde_json::to_vec(&declaration).unwrap()).unwrap();
        let discovering = std::time::Instant::now();
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), Duration::from_secs(8)).unwrap_or_else(|screen| panic!("the new ticket did not reach the running launcher: {screen}"));
        eprintln!("{language} ticket discovered and selected {:?}", discovering.elapsed());
        term.send(terminal::ENTER);
        let marker = flow["marker"].as_str().unwrap();
        let start = form["start"].as_str().unwrap();
        let screen = term.wait_until("ticket launch form or output", SLOW, |screen| screen.contains(marker) || screen.contains(start)).unwrap();
        if !screen.contains(marker) { term.send(terminal::ENTER); }
        term.wait_for(marker, SLOW).unwrap();
        let task = wait_task(&ws, "ticket task running", |task| command_id(task) == command && task["status"] == "running");
        term.type_text(flow["input"].as_str().unwrap());
        term.send(terminal::ENTER);
        term.wait_for(flow["echo"].as_str().unwrap(), SLOW).unwrap();
        term.leader("c");
        let session = &task["session"];
        assert!(session.is_string());
        wait_task(&ws, "ticket task exited", |found| &found["session"] == session && found["status"] == "exited");
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(start, SLOW).unwrap();
        document["status"] = "closed".into();
        std::fs::write(&state, serde_json::to_vec(&document).unwrap()).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(ticket["changed"][language].as_str().unwrap(), SLOW).unwrap();
        term.wait_for(ticket["noMatch"][language].as_str().unwrap(), SLOW).unwrap();
        let deadline = std::time::Instant::now() + SLOW;
        while !wait_json(&cache, "command inventory")["tickets"].as_array().unwrap().iter().any(|entry| entry["facts"]["id"] == ticket["ticketId"] && entry["facts"]["open"] == false) {
            assert!(std::time::Instant::now() < deadline, "the inventory did not see the ticket close");
            std::thread::sleep(Duration::from_millis(40));
        }
        assert!(!ws.ok(&["commands", "--json"]).contains(command));
        let history = tasks(&ws);
        assert_eq!(history.iter().filter(|found| command_id(found) == command).count(), 1);
        assert!(history.iter().any(|found| &found["session"] == session && found["status"] == "exited"));
        term.leader("d");
        assert_eq!(term.exit_code(SLOW), Some(0));
        ws.assert_paths();
    }
}

#[test]
fn a_closed_ticket_reopens_with_the_required_durable_human_prompt() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["domainLifecycle"];
    let reopen = &flow["reopen"];
    let ws = Workspace::new("ticket-reopen-human-flow");
    let document = ws.root.join(reopen["documentPath"].as_str().unwrap());
    let important = ws.root.join(reopen["importantPath"].as_str().unwrap());
    std::fs::create_dir_all(document.parent().unwrap()).unwrap();
    let original = serde_json::to_vec_pretty(&reopen["document"]).unwrap();
    std::fs::write(&document, &original).unwrap();
    let mut term = open(&ws);
    domain_form(&mut term, reopen["commandId"].as_str().unwrap(), "Reason to Reopen");
    term.send(b"\x1b[B\x1b[B\x1b[B\r");
    term.wait_for("required", SLOW).unwrap();
    assert!(tasks(&ws).is_empty());
    assert_eq!(std::fs::read(&document).unwrap(), original);
    assert!(!important.exists());
    term.send(b"\x1b[A\x1b[A\x1b[A");
    term.type_text(reopen["prompt"].as_str().unwrap());
    term.send(b"\x1b[B\x1b[B\x1b[B\r");
    term.wait_for(flow["confirmation"].as_str().unwrap(), SLOW).unwrap();
    assert_eq!(std::fs::read(&document).unwrap(), original);
    assert!(!important.exists());
    term.checkpoint("ticket-reopen-confirmation");
    term.send(terminal::ENTER);
    term.wait_for(reopen["expectedLine"].as_str().unwrap(), SLOW).unwrap();
    let task = wait_task(&ws, "ticket reopened", |task| command_id(task) == reopen["commandId"].as_str().unwrap() && task["status"] == "exited");
    assert_eq!(task["code"], 0);
    let actual: serde_json::Value = serde_json::from_slice(&std::fs::read(&document).unwrap()).unwrap();
    assert_eq!(actual["status"], "open");
    let history = actual["interactions"].as_array().expect("durable ticket interaction history");
    let previous = reopen["document"]["interactions"].as_array().unwrap();
    assert_eq!(history.len(), previous.len() + 1);
    for (actual, expected) in history.iter().zip(previous) { for (key, value) in expected.as_object().unwrap() { assert_eq!(&actual[key], value); } }
    assert_eq!(history.last().unwrap()["kind"], "ticket.reopen");
    assert_eq!(history.last().unwrap()["prompt"], reopen["prompt"]);
    assert_eq!(history.last().unwrap()["client"], "claude-code");
    assert!(history.last().unwrap()["date"].as_str().is_some_and(|date| !date.is_empty()));
    assert_eq!(std::fs::read(&important).unwrap(), b"");
    assert_eq!(tasks(&ws).len(), 1);
    term.checkpoint("ticket-reopened");
    ws.assert_paths();
}

#[test]
fn a_workspace_terminal_streams_shell_input_and_exits_inside_the_dashboard() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["workspaceTerminal"];
    let input = &flow["input"][if cfg!(windows) { "windows" } else { "unix" }];
    let ws = Workspace::with_terminal_tool("supervised workspace terminal");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text(flow["commandId"].as_str().unwrap());
    term.wait_for("1 of", SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for("[ Start ]", SLOW).unwrap();
    term.checkpoint("workspace-terminal-form");
    let form = term.wait_for("Directory: .", SLOW).unwrap();
    assert!(form.contains(&format!("Shell: ‹{}›", flow[if cfg!(windows) { "windowsShell" } else { "unixShell" }].as_str().unwrap())));
    for _ in 0..4 { term.send(b"\x1b[B"); }
    term.send(terminal::ENTER);
    term.wait_for("Running developer command: terminal", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    term.type_text(input[0].as_str().unwrap());
    term.send(terminal::ENTER);
    term.wait_until("the exact shell output row", SLOW, |screen| screen.lines().any(|line| line.trim_matches(|character| matches!(character, '┃' | '│' | '║' | '|' | ' ')) == flow["expectedLine"].as_str().unwrap())).unwrap();
    term.type_text(input[1].as_str().unwrap());
    term.send(terminal::ENTER);
    let task = wait_task(&ws, "workspace terminal exited", |task| command_id(task) == flow["commandId"].as_str().unwrap() && task["status"] == "exited");
    assert_eq!(task["code"], 0);
    term.wait_until("the terminal exit on screen", SLOW, shows_end).unwrap();
    let log = ws.ok(&["logs", task["session"].as_str().unwrap()]);
    let received = wait_json(&ws.terminal_receipt_path(), "the production terminal receiver's exact arguments and root");
    assert_eq!(received["args"], flow["expectedArguments"][if cfg!(windows) { "windows" } else { "unix" }]);
    assert_eq!(std::path::Path::new(received["root"].as_str().unwrap()).canonicalize().unwrap(), ws.root);
    let raw = ws.ok(&["logs", task["session"].as_str().unwrap(), "--raw"]);
    let after = raw.split_once(&format!("\n{}", flow["expectedLine"].as_str().unwrap())).expect("the actual shell emitted the probe at the start of a raw terminal line").1;
    assert!(after.starts_with('\r') || after.starts_with('\n') || after.starts_with("\x1b["), "the shell receipt has unexpected trailing text: {log}");
    assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == flow["commandId"].as_str().unwrap()).count(), 1);
    term.checkpoint("workspace-terminal");
    ws.assert_paths();
}

#[test]
fn a_localized_form_submits_choices_flags_quoted_arguments_and_environment() {
    for (locale, other) in [("en", "de"), ("de", "en")] { submit_localized_form(locale, other); }
}

fn submit_localized_form(locale: &str, other: &str) {
    let fixture = workspace::journey_fixture();
    let form = &fixture["localizedForm"];
    let labels = &form["labels"][locale];
    let ws = Workspace::with_form_tool("localized configured form");
    let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
    term.wait_for(labels["newTask"].as_str().unwrap(), SLOW).unwrap();
    term.leader("n");
    term.wait_for(labels["commands"].as_str().unwrap(), SLOW).unwrap();
    term.type_text(form["commandId"].as_str().unwrap());
    term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for(labels["required"].as_str().unwrap(), SLOW).unwrap();
    term.type_text(form["input"]["message"].as_str().unwrap());
    term.send(b"\x1b[B\x1b[C");
    term.wait_for(&format!("{}: ‹beta›", labels["flavor"].as_str().unwrap()), SLOW).unwrap();
    term.send(b"\x1b[B ");
    term.wait_for(&format!("[x] {}", labels["enabled"].as_str().unwrap()), SLOW).unwrap();
    term.send(b"\x1b[B");
    term.type_text(form["input"]["extraArguments"].as_str().unwrap());
    term.wait_for(form["input"]["extraArguments"].as_str().unwrap(), SLOW).unwrap();
    term.send(b"\x1b[B");
    term.type_text(form["input"]["extraEnvironment"].as_str().unwrap());
    term.wait_for(form["input"]["extraEnvironment"].as_str().unwrap(), SLOW).unwrap();
    term.send(b"\x1b[B");
    let screen = term.wait_for(labels["start"].as_str().unwrap(), SLOW).unwrap();
    assert!(screen.contains(labels["extraArguments"].as_str().unwrap()) && screen.contains(labels["extraEnvironment"].as_str().unwrap()));
    for key in ["title", "description", "message", "flavor", "enabled"] { assert!(screen.contains(labels[key].as_str().unwrap()), "missing localized {key}: {screen}"); }
    for key in ["required", "extraArguments", "title", "description", "message", "flavor", "enabled"] {
        assert!(!screen.contains(form["labels"][other][key].as_str().unwrap()), "{other} {key} leaked into {locale} form: {screen}");
    }
    term.checkpoint(&format!("form-before-start-{locale}"));
    term.send(terminal::ENTER);
    term.wait_for("CONFIGURED", SLOW).unwrap();
    let task = wait_task(&ws, "configured form exited", |task| command_id(task) == form["commandId"].as_str().unwrap() && task["status"] == "exited");
    let logs = ws.ok(&["logs", task["session"].as_str().unwrap()]);
    let actual: serde_json::Value = serde_json::from_str(logs.lines().find_map(|line| line.strip_prefix("CONFIGURED ")).expect("configured receipt").trim()).unwrap();
    assert_eq!(actual, form["expected"]);
    assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == form["commandId"].as_str().unwrap()).count(), 1);
    term.checkpoint(&format!("form-received-{locale}"));
    ws.assert_paths();
}

#[test]
fn a_person_can_launch_an_exact_repository_test_file_from_the_keyboard() {
    let fixture = workspace::journey_fixture();
    let route = &fixture["testFileLaunch"];
    for locale in ["en", "de"] {
        let wording = &route["cases"][locale];
        let labels = &fixture["localizedForm"]["labels"][locale];
        let workspace = Workspace::with_test_file_tool();
        let command = route["commandId"].as_str().unwrap();
        let marker = route["marker"].as_str().unwrap();
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &workspace.root, &workspace.env(), steps::ROWS, steps::COLS);
        term.wait_for(labels["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("n");
        term.wait_for(labels["commands"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(wording["file"].as_str().unwrap(), SLOW).unwrap();
        term.wait_for(wording["title"].as_str().unwrap(), SLOW).unwrap();
        if wording["mode"] == "preview" {
            term.send(b"\x1b[A\x1b[C\x1b[B");
            term.wait_for("preview", SLOW).unwrap();
        }
        term.type_text(route["path"].as_str().unwrap());
        term.send(b"\x1b[B\x1b[B\x1b[B");
        term.wait_for(labels["start"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(marker, SLOW).unwrap();
        let session = wait_task(&workspace, "exact test file task exited", |task| command_id(task) == command && task["status"] == "exited");
        assert_eq!(session["code"], 0);
        let logs = workspace.ok(&["logs", session["session"].as_str().unwrap()]);
        let actual: serde_json::Value = serde_json::from_str(logs.lines().find_map(|line| line.strip_prefix(marker)).unwrap().trim()).unwrap();
        assert_eq!(actual, wording["argv"]);
        workspace.assert_paths();
    }
}

#[test]
fn a_person_can_preview_a_file_through_the_actual_native_repo_gate() {
    let fixture = workspace::journey_fixture();
    let route = &fixture["testFileLaunch"];
    let command = route["commandId"].as_str().unwrap();
    let path = route["path"].as_str().unwrap();
    for locale in ["en", "de"] {
        let labels = &fixture["localizedForm"]["labels"][locale];
        let wording = &route["cases"][locale];
        let (workspace, environment) = Workspace::native_test_file(path);
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &workspace.root, &environment, steps::ROWS, steps::COLS);
        term.wait_for(labels["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("n");
        term.wait_for(labels["commands"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(wording["file"].as_str().unwrap(), SLOW).unwrap();
        term.send(b"\x1b[A\x1b[C\x1b[B");
        term.wait_for("preview", SLOW).unwrap();
        term.type_text(path);
        term.send(b"\x1b[B\x1b[B\x1b[B");
        term.wait_for(labels["start"].as_str().unwrap(), SLOW).unwrap();
        let launched = std::time::Instant::now();
        term.send(terminal::ENTER);
        term.wait_for("go-test", SLOW).unwrap();
        let visible = launched.elapsed();
        let task = wait_task(&workspace, "native test file preview exited", |task| command_id(task) == command && task["status"] == "exited");
        assert_eq!(task["code"], 0);
        let logs = workspace.ok(&["logs", task["session"].as_str().unwrap()]);
        assert!(logs.contains(route["previewReceipt"][locale].as_str().unwrap()), "{logs}");
        assert!(logs.contains(route["previewReceipt"]["nativeHandler"].as_str().unwrap()), "{logs}");
        eprintln!("{locale} native Test File preview to visible plan {visible:?}, terminal receipt {:?}", launched.elapsed());
        workspace.assert_paths();
    }
}

#[test]
fn an_agent_test_is_visible_read_only_after_dashboard_reattachment() {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Child, Command, Stdio};
    struct Server(Child);
    impl Drop for Server {
        fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); }
    }
    let fixture = workspace::journey_fixture();
    let activity = &fixture["agentActivity"];
    let file = fixture["testFileLaunch"]["path"].as_str().unwrap();
    let tool = activity["tool"].as_str().unwrap();
    let agent = activity["agent"].as_str().unwrap();
    for locale in ["en", "de"] {
      for route in activity["routes"].as_array().unwrap() {
        let (ws, mut env) = Workspace::native_test_file(file);
        env.push(("SEMIO_AGENT_SESSION_DIRECTORY".into(), ws.root.join("agents").display().to_string()));
        env.push(("SEMIO_AGENT_SESSION".into(), String::new()));
        #[cfg(unix)]
        let relay = (locale == "en").then(|| relay::Relay::start(&ws));
        let repo = std::env::var_os("SEMIO_TOOL_REPO").expect("owning Repo binary");
        let labels = &activity["locales"][locale];
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &env, steps::ROWS, 148);
        term.wait_until("attached Tasks", SLOW, |screen| if locale == "de" { screen.contains(" · verbunden") } else { steps::connected(screen) }).unwrap();
        let args: Vec<_> = route["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().replace("{root}", &ws.root.to_string_lossy())).collect();
        let mut server = Server(Command::new(repo).args(&args)
            .current_dir(&ws.root).envs(env.clone()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap());
        let mut input = server.0.stdin.take().unwrap();
        let output = server.0.stdout.take().unwrap();
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if let Ok(value) = serde_json::from_str::<Value>(&line) { if send.send(value).is_err() { break; } }
            }
        });
        let mut write = |message: Value| { writeln!(input, "{message}").unwrap(); input.flush().unwrap(); };
        let reply = |id| {
            let deadline = std::time::Instant::now() + SLOW;
            loop {
                let frame = receive.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())).unwrap();
                if frame["id"] == id { return frame; }
            }
        };
        write(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"external-observer-journey","version":"1"}}}));
        assert!(reply(1)["result"]["serverInfo"].is_object());
        write(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        let began = std::time::Instant::now();
        write(json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":tool,"arguments":{"files":[file],"dry_run":true,"language":locale,"agent":agent}}}));
        let result = reply(2);
        assert!(result["result"]["structuredContent"]["ok"] == true, "{result}");
        assert!(result.to_string().contains(activity["planMarker"].as_str().unwrap()), "{result}");
        let visible = |screen: &str| screen.contains(labels["title"].as_str().unwrap()) && screen.lines().any(|line| {
            line.contains(tool) && line.contains(agent) && line.contains(labels["exit"].as_str().unwrap())
        });
        term.wait_until("observed agent result distinct from local tasks", SLOW, visible).unwrap();
        eprintln!("{locale} agent test request to visible MCP receipt {:?}", began.elapsed());
        assert!(tasks(&ws).is_empty());
        #[cfg(unix)]
        if let Some(relay) = &relay {
            relay.pause(&ws.root);
            term.wait_until("retained receipt while disconnected", SLOW, |screen| visible(screen) && !steps::connected(screen)).unwrap();
            term.leader("?");
            term.wait_for("keyboard help", SLOW).unwrap();
            relay.resume(&ws.root);
            term.leader("h");
            term.wait_until("reconnected agent activity", SLOW, |screen| visible(screen) && steps::connected(screen)).unwrap();
        }
        term.send(b"\x1b[F");
        term.leader("c");
        term.send(terminal::ENTER);
        term.wait_for(labels["controls"].as_str().unwrap(), SLOW).unwrap();
        term.leader("d");
        assert_eq!(term.exit_code(SLOW), Some(0));
        drop(term);
        let reopened = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &env, steps::ROWS, 148);
        reopened.wait_until("the same observed job after reattachment", SLOW, visible).unwrap();
        assert!(tasks(&ws).is_empty());
      }
    }
}

#[test]
fn the_selected_fleet_worker_is_prefilled_and_receives_the_exact_test_path() {
    let fixture = workspace::journey_fixture();
    let route = &fixture["workerTest"];
    let remote = &fixture["testFileLaunch"]["fleet"];
    let origin = route["origin"].as_str().unwrap();
    let ready_marker = remote["readyMarker"].as_str().unwrap();
    let stop_marker = remote["stopMarker"].as_str().unwrap();
    for locale in ["en", "de"] {
        let labels = &route["form"][locale];
        let workspace = Workspace::worker_test_tool();
        let store = workspace.root.join("s");
        let worker = store.join("v1/origins").join(origin);
        std::fs::create_dir_all(&worker).unwrap();
        std::fs::create_dir(worker.with_file_name(route["decoy"].as_str().unwrap())).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        std::fs::write(worker.join("ready.json"), serde_json::json!({"state":"ready","ready":true,"updatedMs":now,"platform":"linux"}).to_string()).unwrap();
        let mut environment = workspace.env();
        environment.push(("SEMIO_FLEET_STORE_ROOT".into(), store.display().to_string()));
        environment.push(("JOURNEY_TEST_WORKER".into(), origin.into()));
        let key = route["keys"][locale].as_str().unwrap();
        let bindings = serde_json::json!({"prefix.test-on-worker": [key]}).to_string();
        let args = if locale == "de" { vec!["--language", locale, "--bindings", &bindings] } else { vec!["--language", locale] };
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &args, &workspace.root, &environment, steps::ROWS, 180);
        term.wait_for(fixture["localizedForm"]["labels"][locale]["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("W");
        term.wait_for(origin, SLOW).unwrap();
        term.leader("i");
        term.wait_for(fixture["listFilter"]["placeholders"][locale]["fleet"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(origin);
        term.send(terminal::ENTER);
        term.wait_until("selected origin and worker-test shortcut", SLOW, |screen| screen.contains(origin) && screen.contains(&format!("Ctrl+B {key}"))).unwrap();
        let open = std::time::Instant::now();
        term.leader(key);
        term.wait_until("worker test form and prefilled worker", SLOW, |screen| {
            screen.contains(labels["worker"].as_str().unwrap()) && screen.contains(labels["file"].as_str().unwrap()) && screen.contains(origin)
        }).unwrap();
        let opening = open.elapsed();
        term.paste(route["testPath"].as_str().unwrap());
        term.send(b"\x1b[B\x1b[B\x1b[B");
        let launch = std::time::Instant::now();
        term.send(terminal::ENTER);
        term.wait_for(&format!("[{origin}] {ready_marker}"), SLOW).unwrap();
        let started = launch.elapsed();
        let running = wait_task(&workspace, "named worker test running", |task| command_id(task).ends_with("/fleet-test-worker") && task["status"] == "running");
        term.leader("W");
        term.wait_for(origin, SLOW).unwrap();
        term.leader("h");
        term.send(b"\x1b[F");
        term.wait_for(fixture["taskMonitoring"]["labels"][locale]["stopHint"].as_str().unwrap(), SLOW).unwrap();
        let stop = std::time::Instant::now();
        term.leader("c");
        let receipt = wait_task(&workspace, "named worker test stopped", |task| task["session"] == running["session"] && task["status"] == "exited");
        assert_eq!(receipt["code"], remote["stopCode"]);
        assert_eq!(receipt["startedMs"], running["startedMs"]);
        let logs = workspace.ok(&["logs", receipt["session"].as_str().unwrap()]);
        let argv_log = fixture["testFileLaunch"]["marker"].as_str().unwrap();
        let argv: serde_json::Value = serde_json::from_str(logs.lines().find_map(|line| line.strip_prefix(argv_log)).unwrap().trim()).unwrap();
        assert_eq!(argv, route["argv"]);
        assert!(logs.lines().any(|line| line.trim() == format!("[{origin}] {stop_marker}")));
        eprintln!("{locale} worker form {opening:?}, launch to process output {started:?}, stop receipt {:?}", stop.elapsed());
    }
}

#[test]
fn concurrent_tests_on_different_workers_are_distinguishable_in_tasks() {
    let fixture = workspace::journey_fixture();
    let route = &fixture["workerTest"];
    let remote = &fixture["testFileLaunch"]["fleet"];
    let monitoring = &route["monitoring"];
    let origins = [route["origin"].as_str().unwrap(), route["decoy"].as_str().unwrap()];
    let file = monitoring["file"].as_str().unwrap();
    let query = monitoring["query"].as_str().unwrap();
    for locale in ["en", "de"] {
        let workspace = Workspace::worker_test_tool();
        let store = workspace.root.join("s");
        let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        for origin in origins {
            let folder = store.join("v1/origins").join(origin);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("ready.json"), serde_json::json!({"state":"ready","ready":true,"updatedMs":timestamp,"platform":"linux"}).to_string()).unwrap();
        }
        let mut env = workspace.env();
        env.push(("SEMIO_FLEET_STORE_ROOT".into(), store.display().to_string()));
        let launch = |origin: &str| {
            let previous: Vec<_> = tasks(&workspace).into_iter().map(|task| task["session"].clone()).collect();
            let mut environment = env.clone();
            environment.push(("JOURNEY_TEST_WORKER".into(), origin.to_owned()));
            let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &workspace.root, &environment, steps::ROWS, 180);
            term.wait_for(fixture["localizedForm"]["labels"][locale]["newTask"].as_str().unwrap(), SLOW).unwrap();
            term.leader("W");
            term.wait_for(origin, SLOW).unwrap();
            term.leader("i");
            term.wait_for(fixture["listFilter"]["placeholders"][locale]["fleet"].as_str().unwrap(), SLOW).unwrap();
            term.type_text(origin);
            term.send(terminal::ENTER);
            term.wait_until("selected worker", SLOW, |screen| screen.contains(origin) && screen.contains("Ctrl+B Y")).unwrap();
            term.leader("Y");
            term.wait_for(route["form"][locale]["file"].as_str().unwrap(), SLOW).unwrap();
            term.paste(file);
            term.send(b"\x1b[B\x1b[B\x1b[B");
            term.send(terminal::ENTER);
            term.wait_for(&format!("[{origin}] {}", remote["readyMarker"].as_str().unwrap()), SLOW).unwrap();
            let session = wait_task(&workspace, "new named worker session", |task| !previous.contains(&task["session"]) && command_id(task).ends_with("/fleet-test-worker") && task["status"] == "running");
            (term, session)
        };
        let (first, untouched) = launch(origins[0]);
        let (mut second, selected) = launch(origins[1]);
        let label = monitoring["requestedWorker"][locale].as_str().unwrap();
        let prefix = |origin| format!("{label} {origin}");
        let row = |screen: &str, origin| screen.lines().any(|line| line.contains(&prefix(origin)) && line.contains(file));
        second.leader("h");
        second.wait_until("distinct requested workers in Tasks", SLOW, |screen| origins.iter().all(|origin| row(screen, *origin))).unwrap();
        let began = std::time::Instant::now();
        second.leader("i");
        second.wait_for(fixture["listFilter"]["placeholders"][locale]["tasks"].as_str().unwrap(), SLOW).unwrap();
        second.type_text(query);
        second.send(terminal::ENTER);
        second.wait_until("only the requested worker matches", SLOW, |screen| row(screen, origins[1]) && !row(screen, origins[0])).unwrap();
        let filtered = began.elapsed();
        second.leader("c");
        let receipt = wait_task(&workspace, "only the requested task stopped", |task| task["session"] == selected["session"] && task["status"] == "exited");
        assert_eq!(receipt["startedMs"], selected["startedMs"]);
        assert_eq!(receipt["code"], remote["stopCode"]);
        assert!(tasks(&workspace).iter().any(|task| task["session"] == untouched["session"] && task["status"] == "running"));
        let argv_log = fixture["testFileLaunch"]["marker"].as_str().unwrap();
        for (task, origin) in [(&untouched, origins[0]), (&receipt, origins[1])] {
            let logs = workspace.ok(&["logs", task["session"].as_str().unwrap()]);
            let argv: Vec<String> = serde_json::from_str(logs.lines().find_map(|line| line.strip_prefix(argv_log)).unwrap().trim()).unwrap();
            assert_eq!(argv, ["fleet", "run", &format!("--on={origin}"), "test-file", "--", file]);
        }
        second.leader("d");
        assert_eq!(second.exit_code(SLOW), Some(0));
        drop(second);
        let reopened = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &workspace.root, &env, steps::ROWS, 180);
        let ended = fixture["retainedSessions"]["languages"][locale]["exited"].as_str().unwrap();
        reopened.wait_until("the scoped exit remains visible on reattachment", SLOW, |screen| {
            screen.lines().any(|line| line.contains(&prefix(origins[1])) && line.contains(file) && line.contains(ended))
        }).unwrap();
        eprintln!("{locale} requested worker filter to visible exact task {filtered:?}");
        drop(first);
    }
}

#[test]
fn a_person_can_launch_monitor_and_cancel_one_fleet_test_from_the_keyboard() {
    let fixture = workspace::journey_fixture();
    let route = &fixture["testFileLaunch"];
    let remote = &route["fleet"];
    let origin = remote["origin"].as_str().unwrap();
    let ready_marker = remote["readyMarker"].as_str().unwrap();
    let stop_marker = remote["stopMarker"].as_str().unwrap();
    let command = route["commandId"].as_str().unwrap();
    let observation: serde_json::Value = serde_json::from_str(include_str!("../../📊️fleet/🧪️tests/🧫️fixtures/observation.json")).unwrap();
    let decoy = fixture["listFilter"]["decoyOrigin"].as_str().unwrap();
    for locale in ["en", "de"] {
        let form = &fixture["localizedForm"]["labels"][locale];
        let labels = &fixture["taskMonitoring"]["labels"][locale];
        let workspace = Workspace::with_test_file_tool();
        let store = workspace.root.join("s");
        let worker = store.join("v1/origins").join(origin);
        std::fs::create_dir_all(&worker).unwrap();
        std::fs::create_dir(worker.with_file_name(decoy)).unwrap();
        let updated = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        std::fs::write(worker.join("ready.json"), serde_json::json!({"state":"ready","ready":true,"updatedMs":updated,"platform":"linux"}).to_string()).unwrap();
        let mut environment = workspace.env();
        environment.push(("SEMIO_FLEET_STORE_ROOT".into(), store.display().to_string()));
        environment.push(("JOURNEY_TEST_WORKER".into(), origin.into()));
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &workspace.root, &environment, steps::ROWS, steps::COLS);
        term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("n");
        term.wait_for(form["commands"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(form["matched"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(route["cases"][locale]["file"].as_str().unwrap(), SLOW).unwrap();
        term.send(b"\x1b[A\x1b[C\x1b[C\x1b[B");
        term.wait_for("‹fleet›", SLOW).unwrap();
        term.type_text(route["path"].as_str().unwrap());
        term.send(b"\x1b[B\x1b[B\x1b[B");
        term.wait_for(form["start"].as_str().unwrap(), SLOW).unwrap();
        let started = std::time::Instant::now();
        term.send(terminal::ENTER);
        term.wait_for(&format!("[{origin}] {ready_marker}"), SLOW).unwrap();
        let started_time = started.elapsed();
        let running = wait_task(&workspace, "fleet test running", |task| command_id(task) == command && task["status"] == "running");
        term.leader("W");
        let ready = labels["ready"].as_str().unwrap().replace("1/1", "1/2");
        term.wait_until("fleet worker and readiness source", SLOW, |screen| screen.contains(origin) && screen.contains(decoy) && screen.contains(&ready)).unwrap();
        term.leader("i");
        term.wait_for(fixture["listFilter"]["placeholders"][locale]["fleet"].as_str().unwrap(),SLOW).unwrap();
        term.type_text(origin);
        term.send(terminal::ENTER);
        term.wait_until("filter isolates reported worker", SLOW, |screen| screen.contains(origin) && screen.contains(&ready) && !screen.contains(decoy)).unwrap();
        term.send(terminal::ENTER);
        term.wait_for(&format!("{origin} ·"), SLOW).unwrap();
        term.send(terminal::ESCAPE);
        term.wait_for(&ready,SLOW).unwrap();
        let saved = workspace.root.join(".cache/f/dashboard-observations/overview.json");
        let saving = std::time::Instant::now();
        while !saved.is_file() && saving.elapsed() < SLOW { std::thread::sleep(Duration::from_millis(10)); }
        assert!(saved.is_file());
        std::fs::rename(&store, workspace.root.join("s-offline")).unwrap();
        let stale=observation["cachedLabels"][locale].as_str().unwrap();
        term.wait_until("reported worker remains visible with saved evidence", SLOW, |screen| screen.contains(origin) && screen.contains(stale) && !screen.contains(decoy)).unwrap();
        assert_eq!(tasks(&workspace).into_iter().find(|task| task["session"] == running["session"]).unwrap()["status"], "running");
        term.leader("h");
        term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.send(b"\x1b[F");
        term.wait_for(labels["stopHint"].as_str().unwrap(), SLOW).unwrap();
        let stopped = std::time::Instant::now();
        term.leader("c");
        let exited = wait_task(&workspace, "exact fleet test stopped", |task| task["session"] == running["session"] && task["status"] == "exited");
        assert_eq!(exited["code"], remote["stopCode"]);
        assert_eq!(exited["startedMs"], running["startedMs"]);
        let logs = workspace.ok(&["logs", exited["session"].as_str().unwrap()]);
        let argv_log = route["marker"].as_str().unwrap();
        let argv: serde_json::Value = serde_json::from_str(logs.lines().find_map(|line| line.strip_prefix(argv_log)).unwrap().trim()).unwrap();
        assert_eq!(argv, remote["argv"]);
        assert!(logs.lines().any(|line| line.trim() == format!("[{origin}] {stop_marker}")));
        assert_eq!(tasks(&workspace).into_iter().filter(|task| command_id(task) == command).count(), 1);
        workspace.assert_paths();
        eprintln!("{locale} fleet test reached output in {started_time:?}, same task stopped in {:?}", stopped.elapsed());
    }
}

#[test]
fn settings_changes_persist_when_the_view_is_reopened() {
    let ws = Workspace::new("persisted settings");
    let fixture = workspace::journey_fixture();
    let mut term = open(&ws);
    term.leader("p");
    term.wait_for("Language: en", SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for("Sprache: de", SLOW).unwrap();
    term.wait_for("Einstellungen gespeichert", SLOW).unwrap();
    term.send(b"\x1b[B");
    term.send(terminal::ENTER);
    term.wait_for("Darstellung: light", SLOW).unwrap();
    let journal = std::fs::read_to_string(ws.preference_path()).unwrap();
    let events: Vec<serde_json::Value> = journal.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let changes: Vec<serde_json::Value> = events.iter().map(|event| event["change"].clone()).collect();
    assert_eq!(serde_json::Value::Array(changes), fixture["preferences"]["events"]);
    assert!(events.iter().enumerate().all(|(index, event)| event["version"] == 1 && event["revision"] == index + 1));
    term.checkpoint("preferences-saved");
    term.leader("d");
    assert_eq!(term.exit_code(SLOW), Some(0));
    let mut env = ws.env();
    env.iter_mut().find(|(key, _)| key == "SEMIO_LANGUAGE").unwrap().1.clear();
    let mut reopened = terminal::Terminal::spawn(&workspace::binary(), &[], &ws.root, &env, steps::ROWS, steps::COLS);
    reopened.wait_for("Neue Aufgabe", SLOW).unwrap();
    reopened.leader("p");
    reopened.wait_for("Sprache: de", SLOW).unwrap();
    reopened.wait_for("Darstellung: light", SLOW).unwrap();
    assert_eq!(std::fs::read_to_string(ws.preference_path()).unwrap(), journal);
    reopened.checkpoint("preferences-reopened");
    ws.assert_paths();
}

#[test]
fn a_ready_server_opens_its_address_restarts_and_stops_from_the_view() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["readyLifecycle"];
    let ws = Workspace::new("ready lifecycle");
    let mut env = ws.env();
    env.push(("SEMIO_DASHBOARD_URL_OPENER".into(), serde_json::to_string(&["bun".to_string(), workspace::fixture_script().display().to_string(), "open-url".to_string()]).unwrap()));
    env.push(("JOURNEY_OPEN_RECORD".into(), ws.opened_url_path().display().to_string()));
    let mut term = terminal::Terminal::spawn(&workspace::binary(), &[], &ws.root, &env, steps::ROWS, steps::COLS);
    term.wait_for("New task", SLOW).unwrap();
    start(&mut term, "serve-a", "journey server listening");
    let before = wait_task(&ws, "ready server", |task| command_id(task) == flow["commandId"].as_str().unwrap() && task["readyUrl"].is_string());
    let url = format!("http://127.0.0.1:{}{}", ws.port_a, flow["path"].as_str().unwrap());
    assert_eq!(before["readyUrl"], url);
    term.leader("h");
    term.wait_for(&url, SLOW).unwrap();
    term.send(b"\x1b[F");
    term.leader(flow["openPrefix"].as_str().unwrap());
    assert_eq!(wait_json(&ws.opened_url_path(), "opened URL"), serde_json::json!({ "url": url }));
    term.wait_for(flow["openComplete"].as_str().unwrap(), SLOW).unwrap();
    term.checkpoint("ready-opened");
    term.send(b"\x1b[A");
    term.send(terminal::ENTER);
    term.wait_for("journey server listening", SLOW).unwrap();
    term.leader("d");
    assert_eq!(term.exit_code(SLOW), Some(0));
    std::fs::remove_file(ws.opened_url_path()).unwrap();
    env.push(("JOURNEY_OPEN_DELAY".into(), "10000".into()));
    let bindings = serde_json::json!({ "prefix.open-ready": [flow["remappedOpenPrefix"].as_str().unwrap()], "prefix.cancel-open-ready": [flow["remappedCancelPrefix"].as_str().unwrap()] }).to_string();
    term = terminal::Terminal::spawn(&workspace::binary(), &["--bindings", &bindings], &ws.root, &env, steps::ROWS, steps::COLS);
    term.wait_for("New task", SLOW).unwrap();
    restore(&mut term, "journey server listening");
    term.leader(flow["remappedOpenPrefix"].as_str().unwrap());
    let opener = wait_json(&ws.opened_url_path(), "slow opener process");
    assert_eq!(opener["url"], url);
    let pid = opener["pid"].as_u64().unwrap();
    assert!(process_alive(pid));
    term.leader(flow["remappedCancelPrefix"].as_str().unwrap());
    term.wait_for(flow["openCancelled"].as_str().unwrap(), SLOW).unwrap();
    let cancel_deadline = std::time::Instant::now() + SLOW;
    while process_alive(pid) {
        assert!(std::time::Instant::now() < cancel_deadline, "cancelled opener {pid} still exists");
        std::thread::sleep(Duration::from_millis(50));
    }
    let retained = wait_task(&ws, "server survived opener cancellation", |task| command_id(task) == flow["commandId"].as_str().unwrap() && task["status"] == "running");
    assert_eq!(retained["pid"], before["pid"]);
    term.checkpoint("ready-cancelled");
    term.leader(flow["restartPrefix"].as_str().unwrap());
    let after = wait_task(&ws, "restarted ready server", |task| command_id(task) == flow["commandId"].as_str().unwrap() && task["pid"].is_number() && task["pid"] != before["pid"] && task["readyUrl"] == url);
    assert_eq!(before["session"], after["session"]);
    assert_ne!(before["pid"], after["pid"]);
    assert_eq!(Workspace::get(ws.port_a, flow["path"].as_str().unwrap()).unwrap(), (200, flow["response"].as_str().unwrap().to_string()));
    assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == flow["commandId"].as_str().unwrap()).count(), 1);
    term.leader(flow["stopPrefix"].as_str().unwrap());
    wait_task(&ws, "server stopped by UI", |task| command_id(task) == flow["commandId"].as_str().unwrap() && task["status"] == "exited");
    term.wait_until("the stopped server on screen", SLOW, shows_end).unwrap();
    let deadline = std::time::Instant::now() + SLOW;
    while Workspace::get(ws.port_a, flow["path"].as_str().unwrap()).is_ok() {
        assert!(std::time::Instant::now() < deadline, "stopped server still accepts connections");
        std::thread::sleep(Duration::from_millis(50));
    }
    term.checkpoint("ready-stopped");
    ws.assert_paths();
}

#[test]
fn a_read_only_repository_action_runs_from_the_launcher() {
    let fixture = workspace::journey_fixture();
    let flow = &fixture["repository"];
    let ws = Workspace::new("read only repository action");
    let path = ws.root.join(".🧬semio/🦑️repo/🎯️goals").join(flow["goalId"].as_str().unwrap()).join("🎯️goal.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let bytes = serde_json::to_vec_pretty(&flow["document"]).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text(flow["commandId"].as_str().unwrap());
    term.wait_for("1 of", SLOW).unwrap();
    term.send(terminal::ENTER);
    let form = term.wait_for("[ Start ]", SLOW).unwrap();
    term.checkpoint("repository-form");
    assert!(form.contains("repo:goals.list"));
    term.send(terminal::ENTER);
    term.wait_for(flow["expectedLine"].as_str().unwrap(), SLOW).unwrap();
    let task = wait_task(&ws, "repository action completed", |task| command_id(task) == flow["commandId"].as_str().unwrap() && task["status"] == "exited");
    assert_eq!(task["code"], 0);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let log = ws.ok(&["logs", task["session"].as_str().unwrap()]);
    assert!(log.lines().any(|line| line.trim_end() == flow["expectedLine"].as_str().unwrap()));
    term.checkpoint("repository-action");
    ws.assert_paths();
}

#[test]
fn tabs_occupy_every_corner_and_own_fullscreen_and_close_controls() {
    let fixture = workspace::journey_fixture();
    let preview = &fixture["tabPreview"];
    let ws = Workspace::new("corner-tab-controls");
    let mut term = open(&ws);
    let command_body = |text: &str| text.lines().any(|line| {
        let mut words = line.trim_start_matches(|c| matches!(c, '┃' | '│' | '║' | '|' | ' ')).split_whitespace();
        words.next().is_some_and(|word| word.parse::<usize>().is_ok()) && words.next() == Some("commands")
    });
    term.leader("n");
    term.wait_until("the command launcher body", SLOW, command_body).unwrap();
    let locate = |term: &terminal::Terminal, label: &str, glyph: Option<char>| -> (usize, usize) {
        let rows = term.rows();
        let row = rows.iter().position(|line| line.contains(label)).unwrap();
        let chars: Vec<char> = rows[row].chars().collect();
        let title = rows[row].split_once(label).unwrap().0.chars().count();
        let column = glyph.map_or(title + 1, |glyph| title + chars[title..].iter().position(|c| *c == glyph).unwrap());
        (column + 1, row + 1)
    };
    for drop in preview["corners"].as_array().unwrap() {
        let (x, y, right, bottom, label) = (drop["x"].as_u64().unwrap(), drop["y"].as_u64().unwrap(), drop["right"].as_bool().unwrap(), drop["bottom"].as_bool().unwrap(), drop["label"].as_str().unwrap());
        let (column, row) = locate(&term, "Commands", None);
        term.send(format!("\x1b[<0;{column};{row}M\x1b[<32;{x};{y}M").as_bytes());
        let proposed = term.wait_until("the exact proposed destination tab", SLOW, |text| text.contains(&format!("tab at {label}")) && tab_chip(text, preview["label"].as_str().unwrap(), right, bottom).is_some()).unwrap();
        let chip = tab_chip(&proposed, preview["label"].as_str().unwrap(), right, bottom).unwrap();
        assert_eq!(chip.2.len(), preview["rows"].as_u64().unwrap() as usize);
        for control in preview["controls"].as_array().unwrap() { assert!(chip.2[1].contains(control.as_str().unwrap()), "missing preview control: {proposed}"); }
        term.send(format!("\x1b[<0;{x};{y}m").as_bytes());
        term.wait_until("the committed corner tab agrees with its preview", SLOW, |text| {
            !text.contains("Esc cancels") && tab_chip(text, preview["label"].as_str().unwrap(), right, bottom).is_some_and(|actual| same_tab_chip(&actual, &chip))
        }).unwrap();
    }
    let (x, y) = locate(&term, "Tasks", None);
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    let (x, y) = locate(&term, "Commands", Some('⤢'));
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    term.wait_for("⤡", SLOW).unwrap();
    term.wait_until("the command launcher body", SLOW, command_body).unwrap();
    let (x, y) = locate(&term, "Tasks", None);
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    term.wait_until("overview active inside the fullscreen group", SLOW, |text| text.contains("⤡") && !command_body(text)).unwrap();
    let (x, y) = locate(&term, "Commands", None);
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    term.wait_until("the command launcher body", SLOW, command_body).unwrap();
    assert!(term.text().contains("⤡"));
    let (x, y) = locate(&term, "Commands", Some('⤡'));
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    term.wait_for("⤢", SLOW).unwrap();
    let (x, y) = locate(&term, "Tasks", None);
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    let (x, y) = locate(&term, "Commands", Some('✕'));
    term.send(format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    term.wait_until("only the neighbouring overview remains", SLOW, |text| text.contains("Tasks") && !text.contains("Commands") && !command_body(text)).unwrap();
    assert_repaint_consistent(&mut term, &["connect", "running", "◐", "◑", "◒", "◓"]);
}

#[test]
fn tabs_dock_with_a_preview_and_escape_cancels_the_drag() {
    let fixture = workspace::journey_fixture();
    let preview = &fixture["tabPreview"];
    let ws = Workspace::new("window-docking");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(250));
    let rows = term.rows();
    let row = rows.iter().position(|line| line.contains("Tasks") && line.contains("Commands")).expect("both tab chips are visible");
    let column = rows[row].split_once("Commands").unwrap().0.chars().count() + 2;
    let (drop_x, drop_y) = (preview["split"]["x"].as_u64().unwrap(), preview["split"]["y"].as_u64().unwrap());
    let held = format!("\x1b[<0;{column};{}M\x1b[<32;{drop_x};{drop_y}M", row + 1);
    term.send(held.as_bytes());
    let proposed = term.wait_until("the proposed right split tab", SLOW, |text| text.contains(preview["split"]["label"].as_str().unwrap()) && tab_chip(text, preview["label"].as_str().unwrap(), true, false).is_some()).unwrap();
    let chip = tab_chip(&proposed, preview["label"].as_str().unwrap(), true, false).unwrap();
    for control in preview["controls"].as_array().unwrap() { assert!(chip.2[1].contains(control.as_str().unwrap()), "missing split preview control: {proposed}"); }
    term.send(b"\x1b");
    term.send(format!("\x1b[<0;{drop_x};{drop_y}m").as_bytes());
    std::thread::sleep(Duration::from_millis(250));
    assert!(term.rows().iter().any(|line| line.contains("Tasks") && line.contains("Commands")), "Escape committed a split: {}", term.text());
    assert!(tab_chip(&term.text(), preview["label"].as_str().unwrap(), true, false).is_none(), "Escape retained the proposed tab: {}", term.text());
    term.send(held.as_bytes());
    term.wait_until("the right split tab preview", SLOW, |text| tab_chip(text, preview["label"].as_str().unwrap(), true, false).as_ref() == Some(&chip)).unwrap();
    term.send(format!("\x1b[<0;{drop_x};{drop_y}m").as_bytes());
    let split = term.wait_until("two independently tiled windows", SLOW, |screen| !screen.contains("Esc cancels") && vertical_frame_edges(screen).len() == 3).unwrap();
    let committed = tab_chip(&split, preview["label"].as_str().unwrap(), true, false).unwrap();
    assert!(same_tab_chip(&committed, &chip), "{committed:?} differs from {chip:?}");
    let divider = vertical_frame_edges(&split)[1];
    term.send(format!("\x1b[<0;{};17M", divider + 1).as_bytes());
    for delta in [3, 7, 5] {
        term.send(format!("\x1b[<32;{};17M", divider + delta + 1).as_bytes());
        term.wait_until("the divider following its held pointer", SLOW, |screen| vertical_frame_edges(screen).get(1) == Some(&(divider + delta))).unwrap();
    }
    term.send(format!("\x1b[<0;{};17m", divider + 6).as_bytes());
    assert_repaint_consistent(&mut term, &["connect", "running", "◐", "◑", "◒", "◓"]);
}

#[test]
fn a_live_server_moves_between_split_axes_and_tabs_without_restarting() {
    let ws = Workspace::new("live-window-docking");
    let mut term = open(&ws);
    start(&mut term, "serve-a", "journey server listening");
    let before = wait_task(&ws, "the live server", |task| command_id(task) == "tool:journey-fixture/serve-a");
    assert!(before["pid"].is_number());
    let hold = |term: &mut terminal::Terminal, x: usize, y: usize| {
        let rows = term.rows();
        let row = rows.iter().position(|line| line.contains("serve-a")).unwrap();
        let column = rows[row].split_once("serve-a").unwrap().0.chars().count() + 2;
        term.send(format!("\x1b[<0;{column};{}M\x1b[<32;{x};{y}M", row + 1).as_bytes());
    };
    hold(&mut term, 118, 17);
    term.wait_for("split right", SLOW).unwrap();
    term.send(b"\x1b[<0;118;17m");
    term.wait_until("the server beside the task overview", SLOW, |screen| screen.lines().any(|line| line.contains("Tasks") && line.contains("serve-a")) && vertical_frame_edges(screen).len() == 3).unwrap();
    hold(&mut term, 30, 5);
    term.wait_for("split above", SLOW).unwrap();
    term.send(b"\x1b[<0;30;5m");
    term.wait_until("the server above the task overview", SLOW, |text| {
        let lines: Vec<_> = text.lines().collect();
        match (lines.iter().position(|line| line.contains("serve-a")), lines.iter().position(|line| line.contains("Tasks"))) { (Some(server), Some(overview)) => server < overview, _ => false }
    }).unwrap();
    let rows = term.rows();
    let target_row = rows.iter().position(|line| line.contains("Tasks")).unwrap();
    let target_x = rows[target_row].split_once("Tasks").unwrap().0.chars().count() + 2;
    let target_y = target_row + 1;
    hold(&mut term, target_x, target_y);
    term.wait_for("tab at top left", SLOW).unwrap();
    term.send(format!("\x1b[<0;{target_x};{target_y}m").as_bytes());
    term.wait_until("the server rejoined as a tab", SLOW, |text| text.lines().any(|line| line.contains("Tasks") && line.contains("serve-a"))).unwrap();
    let after = wait_task(&ws, "the same live server", |task| command_id(task) == "tool:journey-fixture/serve-a");
    assert_eq!(before["session"], after["session"]);
    assert_eq!(before["pid"], after["pid"]);
    assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == "tool:journey-fixture/serve-a").count(), 1);
    assert!(ws.ok(&["logs", after["session"].as_str().unwrap()]).contains("journey server listening"));
    assert_repaint_consistent(&mut term, &["connect", "running", "◐", "◑", "◒", "◓"]);
}

#[test]
#[cfg(windows)]
fn the_terminal_driver_reports_physical_emoji_widths() {
    let ws = Workspace::new("physical-width-probe");
    let receipt = ws.root.join("width.json");
    let mut environment = ws.env();
    environment.push(("JOURNEY_WIDTH_RECORD".into(), receipt.display().to_string()));
    let script = workspace::fixture_script();
    let mut term = terminal::Terminal::spawn(&workspace::which("bun"), &[script.to_str().unwrap(), "width-probe"], &ws.root, &environment, 20, 240);
    let fixture = workspace::journey_fixture();
    let mut measurements = Vec::new();
    let repository = repo_root!();
    let widths: serde_json::Value = serde_json::from_slice(&std::fs::read(repository.join(fixture["widthProbe"]["fixture"].as_str().unwrap())).unwrap()).unwrap();
    for sample in widths["cases"].as_array().unwrap() {
        for model in ["scalar", "cluster"] {
            let text = sample[if model == "scalar" { "scalarText" } else { "text" }].as_str().unwrap();
            let deadline = std::time::Instant::now() + SLOW;
            let native = loop {
                if let Ok(bytes) = std::fs::read(&receipt) {
                    if let Ok(records) = serde_json::from_slice::<Vec<serde_json::Value>>(&bytes) {
                        if records.len() == measurements.len() + 1 { break records.last().unwrap().clone(); }
                    }
                }
                assert!(std::time::Instant::now() < deadline, "physical cursor receipt missing: {}", String::from_utf8_lossy(&term.raw_bytes()));
                std::thread::sleep(Duration::from_millis(10));
            };
            term.wait_for(text, SLOW).unwrap();
            let (_, (row, column)) = term.cursor();
            assert_eq!(native["id"], sample["id"]);
            assert_eq!(native["model"], model);
            assert_eq!(native["columns"], 240);
            assert_eq!(native["y"], 0);
            assert_eq!(row, 0);
            assert_eq!(native["x"], sample[if model == "scalar" { "windowsScalarCells" } else { "windowsClusterCells" }]);
            assert_eq!(u64::from(column), native["x"].as_u64().unwrap());
            let mut measured = native;
            measured["vt100X"] = column.into();
            measurements.push(measured);
            term.send(terminal::ENTER);
        }
    }
    term.wait_for("WIDTH-PROBE-DONE", SLOW).unwrap();
    if let Some(directory) = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR") { std::fs::write(std::path::Path::new(&directory).join("physical-cursor-measurements.json"), serde_json::to_vec_pretty(&measurements).unwrap()).unwrap(); }
    term.checkpoint("physical-cursor");
    ws.assert_paths();
}

#[test]
fn the_terminal_driver_preserves_committed_unicode_text() {
    let ws = Workspace::new("unicode-probe");
    let mut term = terminal::Terminal::spawn(&workspace::which("bun"), &["-e", "process.stdin.setRawMode(true);process.stdin.on('data',data=>process.stdout.write(data));console.log('ready');"], &ws.root, &ws.env(), 20, 120);
    term.wait_for("ready", SLOW).unwrap();
    let repository = repo_root!();
    let vectors: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(repository.join("🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🧫️fixtures/⌨️input-decoding/🔣️.json")).unwrap()).unwrap();
    for vector in vectors["consoleCommits"].as_array().unwrap() {
        let text = vector["text"].as_str().unwrap();
        term.type_text(text);
        term.wait_for(text, Duration::from_secs(3)).unwrap();
    }
}

#[test]
fn launcher_text_editing_follows_the_visible_hardware_cursor() {
    let ws = Workspace::new("text-caret");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text("tool:journey-fixture/text");
    term.wait_for("1 of", SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for("required", SLOW).unwrap();
    term.type_text("A界e\u{301}");
    term.wait_for("A界e\u{301}", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(250));
    let (shown, end) = term.cursor();
    term.checkpoint("text-caret");
    assert!(shown, "a text editor must show its hardware cursor: {}", term.text());
    let row = &term.rows()[usize::from(end.0)];
    let (prefix, _) = row.split_once("A界e\u{301}").expect("the visible input row contains the typed text");
    let repository = repo_root!();
    let fixture = workspace::journey_fixture();
    let widths: serde_json::Value = serde_json::from_slice(&std::fs::read(repository.join(fixture["widthProbe"]["fixture"].as_str().unwrap())).unwrap()).unwrap();
    let combining = widths["cases"].as_array().unwrap().iter().find(|sample| sample["id"] == "combining").unwrap();
    let combining_cells = combining[if cfg!(windows) { "windowsScalarCells" } else { "scalarCells" }].as_u64().unwrap() as u16;
    let start_column = prefix.chars().count() as u16;
    assert_eq!(end.1, start_column + 3 + combining_cells, "the hardware caret follows the independently measured text columns: row {row:?} caret {end:?} combining cells {combining_cells}");
    term.send(b"\x1b[D");
    term.wait_until("the caret crossing one combining cluster", Duration::from_millis(1500), |_| term.cursor() == (true, (end.0, start_column + 3))).unwrap();
    let (shown, left) = term.cursor();
    assert!(shown);
    assert_eq!(left, (end.0, start_column + 3), "left crosses one complete combining cluster");
    term.type_text("x");
    term.wait_for("A界xe\u{301}", SLOW).unwrap();
    term.send(b"\x7f\x1b[3~\x1b[H\x1b[200~Z\nQ\x1b[201~");
    term.wait_for("Z QA界", SLOW).unwrap();
    term.wait_until("the pasted caret", Duration::from_millis(1500), |_| term.cursor() == (true, (end.0, start_column + 3))).unwrap();
    let (shown, pasted) = term.cursor();
    assert!(shown);
    assert_eq!(pasted, (end.0, start_column + 3), "the three pasted columns precede the remaining A界");
    let (column, row) = (start_column + 1, end.0 + 1);
    term.send(format!("\x1b[<0;{column};{row}M\x1b[<0;{column};{row}m").as_bytes());
    std::thread::sleep(Duration::from_millis(250));
    term.type_text("!");
    term.wait_for("!Z QA界", SLOW).unwrap();
    term.send(b"\x1b[6~");
    term.wait_until("a start row without a text caret", Duration::from_millis(1500), |_| !term.cursor().0).unwrap();
    assert!(!term.cursor().0, "the start row owns no text cursor");
    term.send(terminal::ENTER);
    term.wait_for("ENV mark=!Z QA界", SLOW).unwrap();
    let task = wait_task(&ws, "edited text task", |task| command_id(task) == "tool:journey-fixture/text");
    let logs = ws.ok(&["logs", task["session"].as_str().unwrap()]);
    assert!(logs.contains("ENV mark=!Z QA界"), "the process received another value: {logs}");
}

#[test]
fn a_task_speaks_the_language_the_command_line_speaks() {
    let ws = Workspace::new("task-language-cli");
    for language in ["de", "en"] {
        let output = ws.ok(&["run", "tool:journey-fixture/env", "--language", language]);
        assert!(output.contains(&format!("lang={language}")), "the task did not speak {language}: {output}");
    }
}

#[test]
fn a_task_speaks_the_language_the_dashboard_speaks() {
    let ws = Workspace::new("task-language-view");
    for (language, search, confirm, marker) in [("de", "tool:journey-fixture/env", "Befehle", "lang=de"), ("en", "tool:journey-fixture/env", "commands", "lang=en")] {
        let mut env = ws.env();
        env.retain(|(key, _)| key != "SEMIO_LANGUAGE");
        env.push(("SEMIO_LANGUAGE".into(), language.into()));
        let mut term = terminal::Terminal::spawn(&workspace::binary(), &[], &ws.root, &env, steps::ROWS, steps::COLS);
        term.wait_for(if language == "de" { "Neue Aufgabe" } else { "New task" }, SLOW).unwrap_or_else(|screen| panic!("{language}: no first frame: {screen}"));
        term.leader("n");
        term.wait_for(confirm, SLOW).unwrap_or_else(|screen| panic!("{language}: no launcher: {screen}"));
        term.type_text(search);
        std::thread::sleep(Duration::from_millis(1200));
        term.send(terminal::ENTER);
        std::thread::sleep(Duration::from_millis(600));
        if term.text().contains("[ Start ]") || term.text().contains("[ Starten ]") { term.send(terminal::ENTER); }
        term.wait_for(marker, SLOW).unwrap_or_else(|screen| panic!("{language}: the task did not speak {language}: {screen}"));
        term.leader("d");
        assert_eq!(term.exit_code(SLOW), Some(0));
    }
}

#[test]
fn a_configured_command_starts_with_one_click() {
    let ws = Workspace::new("single-click-start");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text("tool:journey-fixture/text");
    term.wait_for("1 of", SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for("required", SLOW).unwrap();
    term.type_text("SINGLE-CLICK");
    term.wait_for("SINGLE-CLICK", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(250));
    let row = term.rows().iter().position(|line| line.contains("[ Start ]")).unwrap() + 1;
    term.send(format!("\x1b[<0;4;{row}M\x1b[<0;4;{row}m").as_bytes());
    term.wait_for("ENV mark=SINGLE-CLICK", SLOW).unwrap();
    let started: Vec<_> = tasks(&ws).into_iter().filter(|task| command_id(task) == "tool:journey-fixture/text").collect();
    assert_eq!(started.len(), 1);
}

#[test]
fn a_task_is_started_from_the_launcher_receives_typed_words_and_shows_its_exit() {
    let ws = Workspace::new("words");
    let mut term = open(&ws);
    start(&mut term, "words", "WORDS-READY");
    let screen = term.text();
    assert!(screen.contains("words"), "the window or tab is not titled after the task:\n{screen}");
    assert!(!screen.contains("start one with New task"), "stale text of the previous view is still painted:\n{screen}");
    term.type_text("hello world");
    term.send(terminal::ENTER);
    term.wait_for("ECHO:hello world", SLOW).unwrap_or_else(|screen| panic!("the typed words never reached the task (terminal input should be active after a start): {screen}"));
    let started = wait_task(&ws, "words running", |task| command_id(task) == "tool:journey-fixture/words" && task["status"] == "running");
    assert!(started["pid"].is_number(), "the daemon reports no process id: {started}");
    term.leader("c");
    term.wait_until("the ended task", SLOW, shows_end).unwrap_or_else(|screen| panic!("Ctrl+B c did not end the task on screen: {screen}"));
    let ended = wait_task(&ws, "words exited", |task| command_id(task) == "tool:journey-fixture/words" && task["status"] == "exited");
    assert!(ended["endedMs"].is_number(), "no end time: {ended}");
}

#[test]
fn a_finished_task_shows_its_exit_code() {
    let ws = Workspace::new("exit");
    let mut term = open(&ws);
    start(&mut term, "fail", "EXITING with 3");
    let ended = wait_task(&ws, "fail exited", |task| command_id(task) == "tool:journey-fixture/fail" && task["status"] == "exited");
    assert_eq!(ended["code"], 3, "the daemon records another exit code: {ended}");
    term.wait_until("the exit code 3 next to an exit word", SLOW, |text| text.lines().any(|line| line.to_lowercase().contains("exit") && line.contains('3') && !line.contains("EXITING with 3"))).unwrap_or_else(|screen| panic!("{screen}"));
}

#[test]
fn resizing_the_terminal_reflows_the_view_and_informs_the_task() {
    let ws = Workspace::new("resize");
    let mut term = open(&ws);
    start(&mut term, "resize", "SIZE ");
    let size_of = |text: &str| -> Option<(u16, u16)> {
        text.lines().rev().find_map(|line| {
            let rest = line.split("SIZE ").nth(1)?;
            let (cols, rows) = rest.trim().split(|c: char| !c.is_ascii_digit() && c != 'x').next()?.split_once('x')?;
            Some((cols.parse().ok()?, rows.parse().ok()?))
        })
    };
    let (cols, rows) = size_of(&term.text()).expect("the task printed its size");
    assert!(cols <= steps::COLS && rows <= steps::ROWS && cols >= 40 && rows >= 8, "the task starts with an implausible size {cols}x{rows} in a {}x{} terminal", steps::COLS, steps::ROWS);
    term.resize(26, 90);
    let screen = term.wait_until("the task seeing a narrower terminal", SLOW, |text| size_of(text).is_some_and(|(width, _)| width < cols)).unwrap_or_else(|screen| panic!("the task was never told about the new size: {screen}"));
    let (narrow, short) = size_of(&screen).unwrap();
    assert!(narrow <= 90 && short <= 26, "the task size {narrow}x{short} exceeds the 90x26 terminal");
    assert_eq!(term.size(), (26, 90));
    let widest = term.rows().iter().map(|row| row.trim_end().chars().count()).max().unwrap_or(0);
    assert!(widest <= 90, "a row of the screen is wider than the terminal: {widest}");
}

#[test]
fn detaching_leaves_the_task_running_and_attaching_restores_its_output() {
    let ws = Workspace::new("detach");
    let mut term = open(&ws);
    start(&mut term, "ticker", "TICKER-START");
    let before = wait_task(&ws, "ticker running", |task| command_id(task) == "tool:journey-fixture/ticker" && task["status"] == "running");
    std::thread::sleep(Duration::from_millis(1500));
    term.leader("d");
    assert_eq!(term.exit_code(SLOW), Some(0), "Ctrl+B d did not end the view cleanly:\n{}", term.text());
    drop(term);
    let during = wait_task(&ws, "ticker still running", |task| command_id(task) == "tool:journey-fixture/ticker" && task["status"] == "running");
    assert_eq!(during["pid"], before["pid"], "the task was restarted by the detach");
    let mut again = open(&ws);
    let screen = restore(&mut again, "TICK ");
    assert!(screen.contains("TICK "), "the replay shows no later output:\n{screen}");
}

#[test]
fn a_cancelled_task_replays_its_exact_terminal_receipt_after_reattaching() {
    let fixture = workspace::journey_fixture();
    let contract = &fixture["terminalReceipt"];
    let command = contract["commandId"].as_str().unwrap();
    let marker = contract["marker"].as_str().unwrap();
    let code: i64 = contract["tool"]["command"][3].as_str().unwrap().parse().unwrap();
    for locale in ["en", "de"] {
        let ws = Workspace::with_fixture_tool("task receipt", "terminalReceipt");
        let labels = &fixture["taskMonitoring"]["labels"][locale];
        let form = &fixture["localizedForm"]["labels"][locale];
        let case = &contract["cases"][locale];
        let open_view = || {
            let term = terminal::Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
            term.wait_for(form["newTask"].as_str().unwrap(), SLOW).unwrap();
            term
        };
        let mut term = open_view();
        term.leader("n");
        term.wait_for(labels["launcher"].as_str().unwrap(), SLOW).unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        term.send(terminal::ENTER);
        let start = form["start"].as_str().unwrap();
        let screen = term.wait_until("receipt task or its form", SLOW, |screen| screen.contains(marker) || screen.contains(start)).unwrap();
        if !screen.contains(marker) { term.send(terminal::ENTER); }
        term.wait_for(marker, SLOW).unwrap();
        let task = wait_task(&ws, "receipt task running", |task| command_id(task) == command && task["status"] == "running");
        let session = task["session"].as_str().unwrap();
        term.type_text(case["input"].as_str().unwrap());
        term.send(terminal::ENTER);
        term.wait_for(case["echo"].as_str().unwrap(), SLOW).unwrap();
        let stopped = std::time::Instant::now();
        term.leader("c");
        let receipt = case["receipt"].as_str().unwrap();
        let exit = case["exit"].as_str().unwrap();
        let has_receipt = |screen: &str| screen.lines().any(|line| line.trim_end_matches([' ', '┃', '│']).contains(receipt)) && screen.contains(exit);
        term.wait_until("terminal receipt and exit code", SLOW, has_receipt).unwrap();
        let stop_elapsed = stopped.elapsed();
        let ended = wait_task(&ws, "receipt task exited", |ended| ended["session"] == session && ended["status"] == "exited");
        assert_eq!(ended["code"], code);
        assert_eq!(ended["startedMs"], task["startedMs"]);
        assert!(ended["endedMs"].as_u64().unwrap() >= task["startedMs"].as_u64().unwrap());
        term.leader("d");
        assert_eq!(term.exit_code(SLOW), Some(0));
        drop(term);
        let assert_recorded = || {
            assert!(ws.ok(&["logs", session]).lines().any(|line| line.trim() == receipt));
            assert_eq!(tasks(&ws).into_iter().filter(|row| command_id(row) == command).collect::<Vec<_>>(), vec![ended.clone()]);
        };
        let reattach = || {
            let attaching = std::time::Instant::now();
            let mut view = open_view();
            view.leader("s");
            view.wait_until("replayed terminal receipt and exit code", SLOW, has_receipt).unwrap();
            (view, attaching.elapsed())
        };
        let (mut restored, attach_elapsed) = reattach();
        assert_recorded();
        restored.leader("d");
        assert_eq!(restored.exit_code(SLOW), Some(0));
        drop(restored);
        ws.ok(&["daemon", "stop"]);
        assert_recorded();
        let (restored, restart_elapsed) = reattach();
        assert_recorded();
        restored.checkpoint(&format!("cancelled-receipt-{locale}"));
        ws.assert_paths();
        eprintln!("{locale} selected task cancellation receipt {stop_elapsed:?}, fresh reattachment {attach_elapsed:?}, restarted daemon {restart_elapsed:?}");
    }
}

#[test]
fn two_views_of_one_workspace_show_the_same_tasks() {
    let ws = Workspace::new("two-views");
    let mut first = open(&ws);
    start(&mut first, "words", "WORDS-READY");
    first.type_text("from the first view");
    first.send(terminal::ENTER);
    first.wait_for("ECHO:from the first view", SLOW).unwrap_or_else(|screen| panic!("{screen}"));
    let mut second = open(&ws);
    let screen = restore(&mut second, "WORDS-READY");
    assert!(screen.contains("ECHO:from the first view"), "the second view lacks the output typed in the first:\n{screen}");
    assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == "tool:journey-fixture/words").count(), 1, "a second view started a second process");
    second.type_text("from the second view");
    second.send(terminal::ENTER);
    first.wait_for("ECHO:from the second view", SLOW).unwrap_or_else(|screen| panic!("input typed in the second view never reached the shared task: {screen}"));
}

#[test]
fn a_task_started_from_the_dashboard_is_listed_by_the_command_line() {
    let ws = Workspace::new("listed");
    let mut term = open(&ws);
    start(&mut term, "ticker", "TICKER-START");
    let listed = wait_task(&ws, "ticker running", |task| command_id(task) == "tool:journey-fixture/ticker" && task["status"] == "running");
    assert!(listed["pid"].is_number() && listed["startedMs"].is_number(), "{listed}");
    let text = ws.ok(&["tasks"]);
    assert!(text.contains("running") && text.contains("ticker"), "{text}");
    ws.ok(&["stop", listed["session"].as_str().expect("session id")]);
    term.wait_until("the stop shown in the view", SLOW, shows_end).unwrap_or_else(|screen| panic!("a stop from the command line is not shown in the view: {screen}"));
}

#[test]
fn the_incremental_screen_equals_a_full_repaint() {
    let ws = Workspace::new("repaint");
    let mut term = open(&ws);
    start(&mut term, "words", "WORDS-READY");
    assert_repaint_consistent(&mut term, &["connect", "running", "◐", "◑", "◒", "◓"]);
}

#[test]
fn fixture_resize_task_reports_a_plain_pseudo_terminal_resize() {
    let ws = Workspace::new("fixture-resize");
    let bun = workspace::which("bun");
    let script = workspace::fixture_script().display().to_string();
    let mut term = terminal::Terminal::spawn(&bun, &[&script, "resize"], &ws.root, &ws.env(), 20, 70);
    term.wait_for("SIZE 70x20", SLOW).unwrap_or_else(|screen| panic!("{screen}"));
    term.resize(25, 90);
    term.wait_for("SIZE 90x25", SLOW).unwrap_or_else(|screen| panic!("the fixture task does not notice a resize of a plain pseudo-terminal: {screen}"));
}

#[test]
fn a_reattached_view_replays_a_gapless_run_of_the_task_output() {
    let ws = Workspace::new("replay-gapless");
    ws.ok(&["run", "tool:journey-fixture/ticker", "--detach"]);
    wait_task(&ws, "ticker running", |task| command_id(task) == "tool:journey-fixture/ticker" && task["status"] == "running");
    std::thread::sleep(Duration::from_secs(12));
    let mut view = open(&ws);
    view.leader("s");
    std::thread::sleep(Duration::from_millis(500));
    view.send(b"\t");
    let screen = view.wait_for("TICK ", SLOW).unwrap_or_else(|screen| panic!("no replay after Ctrl+B s and Tab: {screen}"));
    std::thread::sleep(Duration::from_millis(600));
    let screen = view.text().max(screen);
    let numbers: Vec<u32> = screen.lines().filter_map(|line| line.trim_matches(|c: char| c == '\u{2503}' || c == ' ').strip_prefix("TICK ")?.split(' ').next()?.parse().ok()).collect();
    assert!(numbers.len() >= 5 && numbers.windows(2).all(|pair| pair[1] == pair[0] + 1), "the replay is not a gapless run of ticks: {numbers:?}\n{screen}");
}

#[test]
fn rendered_form_text_remains_inside_its_window() {
    let ws = Workspace::new("form-borders");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text("tool:journey-fixture/text");
    term.wait_for("1 of", SLOW).unwrap();
    term.send(terminal::ENTER);
    term.wait_for("required", SLOW).unwrap();
    term.type_text("BORDER-CHECK");
    term.wait_for("BORDER-CHECK", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let rows = term.rows();
    let first = rows.iter().position(|row| row.contains("Commands") && row.contains('✕')).unwrap() + 1;
    let last = rows.iter().rposition(|row| row.starts_with('┻')).unwrap();
    assert!(last > first);
    for (row, text) in rows.iter().enumerate().take(last).skip(first) {
        assert!(text.starts_with('┃') && text.trim_end().ends_with('┃'), "form row {row} escaped its window: {text:?}\n{}", term.text());
    }
}
#[test]
fn a_control_space_prefix_arms_the_next_key() {
    let ws = Workspace::new("control-space");
    let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--prefix", "ctrl+space"], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
    term.wait_for("New task", SLOW).unwrap();
    term.send(&[0]);
    term.wait_for("waiting for the next key", SLOW).unwrap_or_else(|screen| panic!("control-space did not arm the prefix: {screen}"));
    term.type_text("n");
    term.wait_for("commands", SLOW).unwrap();
}
#[test]
fn hover_and_selection_are_visible_and_select_the_clicked_command() {
    let ws = Workspace::new("pointer-selection");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text("tool:journey-fixture/");
    term.wait_for("serve-a", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let row = term.rows().iter().position(|row| row.contains("serve-a")).unwrap() as u16;
    let before = term.attributes(row, steps::COLS);
    term.send(format!("\x1b[<35;8;{}M", row + 1).as_bytes());
    term.wait_until("visible hover attributes", Duration::from_millis(1500), |_| term.attributes(row, steps::COLS) != before).unwrap();
    let hovered = term.attributes(row, steps::COLS);
    assert_ne!(hovered, before, "hover has no independently visible attributes:\n{}", term.text());
    term.send(format!("\x1b[<0;8;{}M\x1b[<0;8;{}m", row + 1, row + 1).as_bytes());
    term.wait_until("visible selection attributes", Duration::from_millis(1500), |_| term.attributes(row, steps::COLS) != hovered).unwrap();
    let selected = term.attributes(row, steps::COLS);
    assert_ne!(selected, hovered, "selection has no independently visible attributes:\n{}", term.text());
    assert!(tasks(&ws).is_empty(), "selecting a command must not start it");
    term.send(terminal::ENTER);
    std::thread::sleep(Duration::from_millis(600));
    if term.text().contains("[ Start ]") { term.send(terminal::ENTER); }
    term.wait_for("journey server listening", SLOW).unwrap();
    assert_eq!(tasks(&ws).iter().filter(|task| command_id(task) == "tool:journey-fixture/serve-a").count(), 1);
}
#[test]
fn the_launcher_uses_all_available_window_space() {
    let ws = Workspace::new("launcher-space");
    let mut term = open(&ws);
    term.leader("n");
    term.wait_for("commands", SLOW).unwrap();
    term.type_text("tool:journey-fixture/");
    term.wait_for("13 of", SLOW).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let leaves = term.rows().iter().filter(|row| row.contains("tool:journey-fixture/") && !row.contains("┃/")).count();
    assert_eq!(leaves, 13, "hidden form reserved launcher space:\n{}", term.text());
}

fn wait_document_bytes(path: &std::path::Path, expected: &str) {
    let deadline = std::time::Instant::now() + SLOW;
    loop {
        if std::fs::read(path).ok().as_deref() == Some(expected.as_bytes()) { return; }
        assert!(std::time::Instant::now() < deadline, "document did not become exact expected bytes: {}", path.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn browse_document(term: &mut terminal::Terminal, directory: &str, file: &str, files_key: &str, initial: &str) {
    term.leader(files_key);
    term.wait_for(&format!("{directory}/"), SLOW).unwrap();
    term.type_text(directory); term.send(terminal::ENTER);
    term.wait_for(file, SLOW).unwrap();
    term.type_text(file); term.send(terminal::ENTER);
    term.wait_for(initial, SLOW).unwrap();
}

#[test]
fn native_files_browse_edit_unicode_save_reopen_conflict_and_discard_without_an_external_editor() {
    let fixture = workspace::journey_fixture(); let vector = &fixture["nativeEditor"];
    let ws = Workspace::new("native-source-editor");
    let directory = vector["directory"].as_str().unwrap(); let file = vector["file"].as_str().unwrap();
    let path = ws.root.join(directory).join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, vector["initial"].as_str().unwrap()).unwrap();
    let mut term = open(&ws);
    browse_document(&mut term, directory, file, "F", "base");
    term.send(b"\x1b[1;5F");
    term.type_text(vector["input"].as_str().unwrap());
    term.send(b"\x1b[D\x7f"); term.type_text("中"); term.send(terminal::ENTER);
    let dirty = vector["labels"]["en"]["dirty"].as_str().unwrap(); let glyphs = on_screen("👩‍💻");
    let screen = term.wait_until("the dirty editor with every typed glyph", SLOW, |text| text.contains(dirty) && text.contains("中") && text.contains(&glyphs)).unwrap();
    term.checkpoint("native-editor-unicode-screen");
    assert!(screen.contains("中") && screen.contains(&on_screen("👩‍💻")), "the dirty editor shows the typed Unicode as its scalar width model draws it:\n{screen}");
    assert!(term.cursor().0, "native document caret must be visible");
    term.checkpoint("native-editor-unicode-dirty");
    term.leader("S"); wait_document_bytes(&path, vector["saved"].as_str().unwrap());
    term.wait_until("native save settlement", SLOW, |text| text.contains("saved") && !text.contains("unsaved")).unwrap();
    term.leader("R"); term.wait_for("File loaded", SLOW).unwrap();
    std::fs::write(&path, vector["foreign"].as_str().unwrap()).unwrap();
    term.send(b"\x01");
    term.send(format!("\x1b[200~{}\x1b[201~", vector["local"].as_str().unwrap()).as_bytes());
    term.leader("S");
    term.wait_for(vector["labels"]["en"]["conflict"].as_str().unwrap(), SLOW).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), vector["foreign"].as_str().unwrap());
    assert!(term.text().contains("local alternative"));
    term.leader("x");
    term.wait_for(vector["labels"]["en"]["discard"].as_str().unwrap(), SLOW).unwrap();
    assert!(term.text().contains("local alternative"));
    term.checkpoint("native-editor-conflict-retained");
    term.leader("D"); term.wait_for(file, SLOW).unwrap();
    term.type_text(file); term.send(terminal::ENTER);
    term.wait_for("foreign writer", SLOW).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), vector["foreign"].as_str().unwrap());
    term.checkpoint("native-editor-foreign-reopened");
    term.leader("d"); assert_eq!(term.exit_code(SLOW), Some(0));
    ws.assert_paths();
}

#[test]
fn german_native_files_use_customized_controls_and_retain_unsaved_changes_on_close() {
    let fixture = workspace::journey_fixture(); let vector = &fixture["nativeEditor"];
    let ws = Workspace::new("German-native-editor");
    let directory = vector["directory"].as_str().unwrap(); let file = vector["file"].as_str().unwrap();
    let path = ws.root.join(directory).join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(&path, vector["initial"].as_str().unwrap()).unwrap();
    let bindings = serde_json::json!({"prefix.show-files":["b"],"prefix.save-document":["w"]}).to_string();
    let mut term = terminal::Terminal::spawn(&workspace::binary(), &["--language", "de", "--bindings", &bindings], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
    term.wait_for("Neue Aufgabe", SLOW).unwrap();
    browse_document(&mut term, directory, file, "b", "base");
    term.send(b"\x1b[1;5F"); term.type_text("Deutsch");
    term.wait_for(vector["labels"]["de"]["dirty"].as_str().unwrap(), SLOW).unwrap();
    assert!(!term.text().contains("unsaved"));
    term.leader("w"); wait_document_bytes(&path, "base\nDeutsch");
    term.type_text("x"); term.leader("x");
    term.wait_for(vector["labels"]["de"]["discard"].as_str().unwrap(), SLOW).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "base\nDeutsch");
    term.checkpoint("native-editor-German-custom-controls");
    term.leader("D"); term.wait_for(file, SLOW).unwrap();
    term.leader("d"); assert_eq!(term.exit_code(SLOW), Some(0));
    ws.assert_paths();
}

fn unresolved_language_environment(ws:&Workspace)->Vec<(String,String)>{let mut environment=ws.env();for(name,value)in[("SEMIO_LANGUAGE",""),("LC_ALL","C"),("LC_MESSAGES","POSIX"),("LANG","fr_FR.UTF-8")]{environment.retain(|(key,_)|key!=name);environment.push((name.into(),value.into()));}environment}
#[test]
fn an_unresolved_language_has_no_preselection_and_cancels_without_a_preference_event(){
 let ws=Workspace::new("language-cancel");let environment=unresolved_language_environment(&ws);let mut term=terminal::Terminal::spawn(&workspace::binary(),&[],&ws.root,&environment,steps::ROWS,steps::COLS);
 term.wait_for("Choose language / Sprache wählen",SLOW).unwrap();let initial=term.text();assert!(initial.contains("English")&&initial.contains("Deutsch"));assert!(!initial.contains("> 1")&&!initial.contains("> 2"));assert!(!ws.preference_path().exists());
 term.send(terminal::ENTER);assert_eq!(term.exit_code(Duration::from_millis(250)),None);assert!(!ws.preference_path().exists());term.send(b"2");term.wait_for("> 2 Deutsch",SLOW).unwrap();assert!(!ws.preference_path().exists());term.checkpoint("language-choice-uncommitted");term.send(terminal::ESCAPE);assert_eq!(term.exit_code(SLOW),Some(0));assert!(!ws.preference_path().exists());
}
#[test]
fn an_explicit_language_choice_reopens_from_its_durable_event(){
 let ws=Workspace::new("language-reopen");let environment=unresolved_language_environment(&ws);let mut term=terminal::Terminal::spawn(&workspace::binary(),&[],&ws.root,&environment,steps::ROWS,steps::COLS);
 term.wait_for("Choose language / Sprache wählen",SLOW).unwrap();term.send(b"2\r");term.wait_for("Neue Aufgabe",SLOW).unwrap();let bytes=std::fs::read(ws.preference_path()).unwrap();let events:Vec<serde_json::Value>=std::str::from_utf8(&bytes).unwrap().lines().map(|line|serde_json::from_str(line).unwrap()).collect();assert_eq!(events.len(),1);assert_eq!(events[0]["change"]["language"],"de");term.checkpoint("language-choice-durable");term.leader("d");assert_eq!(term.exit_code(SLOW),Some(0));
 let mut reopened=terminal::Terminal::spawn(&workspace::binary(),&[],&ws.root,&environment,steps::ROWS,steps::COLS);let screen=reopened.wait_for("Neue Aufgabe",SLOW).unwrap();assert!(!screen.contains("Choose language / Sprache wählen"));assert_eq!(std::fs::read(ws.preference_path()).unwrap(),bytes);reopened.checkpoint("language-choice-reopened");reopened.leader("d");assert_eq!(reopened.exit_code(SLOW),Some(0));
}

#[test]
fn maximum_native_document_stays_responsive() {
    let fixture = workspace::journey_fixture(); let vector = &fixture["nativeEditor"]["performance"];
    let maximum = vector["bytes"].as_u64().unwrap() as usize; let entries = vector["entries"].as_u64().unwrap() as usize;
    let prefix = vector["prefix"].as_str().unwrap(); let line = vector["line"].as_str().unwrap(); let marker = vector["tail"].as_str().unwrap(); let removed = vector["removedAscii"].as_u64().unwrap() as usize;
    let tail = format!("{marker}{}", "x".repeat(removed)); let available = maximum - prefix.len() - tail.len(); let repeats = available / line.len();
    let original = format!("{prefix}{}{}{tail}", line.repeat(repeats), ".".repeat(available % line.len())); assert_eq!(original.len(), maximum);
    let load = scaled(Duration::from_millis(vector["loadMilliseconds"].as_u64().unwrap())); let interaction = scaled(Duration::from_millis(vector["interactionMilliseconds"].as_u64().unwrap()));
    let ws = Workspace::new("maximum-native-document"); let directory = vector["directory"].as_str().unwrap(); let file = vector["file"].as_str().unwrap(); let folder = ws.root.join(directory); let path = folder.join(file);
    std::fs::create_dir_all(&folder).unwrap(); std::fs::write(&path, &original).unwrap(); for index in 1..entries { std::fs::write(folder.join(format!("row-{index:04}.txt")), "").unwrap(); } assert_eq!(std::fs::read_dir(&folder).unwrap().count(), entries);
    let mut term = open(&ws); term.leader("F"); term.wait_for(&format!("{directory}/"), SLOW).unwrap(); term.type_text(directory); let listing = std::time::Instant::now(); term.send(terminal::ENTER); term.wait_for(file, load).unwrap(); assert!(listing.elapsed() <= load);
    term.type_text(file); let loading = std::time::Instant::now(); term.send(terminal::ENTER); term.wait_for("START_OF_MAXIMUM", load).unwrap(); assert!(loading.elapsed() <= load);
    let navigation = std::time::Instant::now(); term.send(b"\x1b[1;5F"); term.wait_for(&tail, interaction).unwrap(); assert!(navigation.elapsed() <= interaction);
    let editing = std::time::Instant::now(); term.send(&vec![0x7f; removed]); let inserted = vector["insert"].as_str().unwrap(); term.send(format!("\x1b[200~{inserted}\x1b[201~").as_bytes()); let expected = format!("{marker}{}", on_screen(inserted)); term.wait_for(&expected, interaction).unwrap(); assert!(term.cursor().0); assert!(editing.elapsed() <= interaction);
    let repaint = std::time::Instant::now(); term.send(b"\x1b[1;5H"); term.wait_for("START_OF_MAXIMUM", interaction).unwrap(); term.send(b"\x1b[1;5F"); term.wait_for(&expected, interaction).unwrap(); assert!(repaint.elapsed() <= interaction * 2);
    let closing = std::time::Instant::now(); term.leader("x"); term.wait_for("Unsaved changes retained", interaction).unwrap(); assert!(term.text().contains(&expected)); assert!(closing.elapsed() <= interaction); let resuming = std::time::Instant::now(); term.send(terminal::ESCAPE); term.send(b"\x1b[200~!\x1b[201~"); term.wait_for(&format!("{expected}!"), interaction).unwrap(); assert!(term.text().contains("unsaved")); assert!(resuming.elapsed() <= interaction); assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    term.checkpoint("maximum-native-document-responsive"); term.leader("x"); term.wait_for("Unsaved changes retained", SLOW).unwrap(); term.leader("D"); term.wait_until("explicit discard returned to Files", SLOW, |text| text.contains(&format!("{directory} · Filter:")) && !text.contains(&format!("{expected}!")) && !text.contains("unsaved")).unwrap(); term.leader("d"); assert_eq!(term.exit_code(SLOW), Some(0)); ws.assert_paths();
}


#[test]
fn guided_files_create_rename_confirm_retained_removal_and_cancel_folder_commands() {
    let ws=Workspace::new("guided-files");let mut term=open(&ws);term.leader("F");term.wait_for("Filter:",SLOW).unwrap();term.leader("N");term.wait_for("new file",SLOW).unwrap();term.type_text("fresh 🧪.txt");term.send(terminal::ENTER);term.wait_until("created document is editable",SLOW,|screen|screen.contains("fresh 🧪.txt · saved")).unwrap();term.paste("Grüße 🦑");term.wait_for("unsaved",SLOW).unwrap();term.leader("S");term.wait_until("saved new bytes",SLOW,|screen|screen.contains("saved")&&!screen.contains("unsaved")).unwrap();assert_eq!(std::fs::read_to_string(ws.root.join("fresh 🧪.txt")).unwrap(),"Grüße 🦑");term.leader("D");term.wait_for("Filter:",SLOW).unwrap();
    term.type_text("fresh 🧪.txt");term.leader("E");term.wait_for("rename entry",SLOW).unwrap();term.send(b"\x15");term.type_text("renamed 🦑.txt");term.send(terminal::ENTER);term.wait_until("renamed file list",SLOW,|screen|screen.contains("Filter:")&&screen.contains("renamed 🦑.txt")).unwrap();assert!(!ws.root.join("fresh 🧪.txt").exists());assert_eq!(std::fs::read_to_string(ws.root.join("renamed 🦑.txt")).unwrap(),"Grüße 🦑");
    term.type_text("renamed 🦑.txt");term.leader("X");term.wait_for("Type renamed 🦑.txt exactly",SLOW).unwrap();term.send(terminal::ENTER);assert!(ws.root.join("renamed 🦑.txt").exists());term.send(terminal::ESCAPE);term.wait_for("Filter:",SLOW).unwrap();assert!(ws.root.join("renamed 🦑.txt").exists());term.leader("X");term.wait_for("Type renamed 🦑.txt exactly",SLOW).unwrap();term.type_text("renamed 🦑.txt");term.send(terminal::ENTER);term.wait_for("Entry retained at",SLOW).unwrap();assert!(!ws.root.join("renamed 🦑.txt").exists());term.leader("V");term.wait_for("read only",SLOW).unwrap();term.wait_for("Grüße 🦑",SLOW).unwrap();term.leader("D");term.wait_for("Filter:",SLOW).unwrap();
    term.leader("M");term.wait_for("new folder",SLOW).unwrap();term.type_text("empty folder");term.send(terminal::ESCAPE);assert!(!ws.root.join("empty folder").exists());term.leader("M");term.wait_for("new folder",SLOW).unwrap();term.type_text("empty folder");term.send(terminal::ENTER);term.wait_until("created folder",SLOW,|screen|screen.contains("Filter:")&&screen.contains("empty folder/")).unwrap();assert!(ws.root.join("empty folder").is_dir());term.checkpoint("guided-files-retained-and-empty-folder");term.leader("d");assert_eq!(term.exit_code(SLOW),Some(0));ws.assert_paths();
}

#[test]
fn nonempty_directory_commands_browse_authenticated_retained_descendants_read_only(){
 let ws=Workspace::new("guided-tree");std::fs::create_dir_all(ws.root.join("bundle/nested")).unwrap();std::fs::write(ws.root.join("bundle/nested/file 🧪.txt"),"RETAINED_TREE_CONTENT").unwrap();let mut term=open(&ws);term.leader("F");term.wait_for("bundle/",SLOW).unwrap();term.type_text("bundle");term.leader("E");term.wait_for("rename entry",SLOW).unwrap();term.send(b"\x15");term.type_text("moved");term.send(terminal::ENTER);term.wait_until("committed tree rename",SLOW,|screen|screen.contains("Filter:")&&screen.contains("moved/")).unwrap();assert!(!ws.root.join("bundle").exists());assert_eq!(std::fs::read_to_string(ws.root.join("moved/nested/file 🧪.txt")).unwrap(),"RETAINED_TREE_CONTENT");
 term.type_text("moved");term.leader("X");term.wait_for("Type moved exactly",SLOW).unwrap();term.send(terminal::ENTER);assert!(ws.root.join("moved/nested/file 🧪.txt").is_file());term.type_text("moved");term.send(terminal::ENTER);term.wait_for("Entry retained at",SLOW).unwrap();assert!(!ws.root.join("moved").exists());term.leader("V");term.wait_until("readonly retained tree",SLOW,|screen|screen.contains("nested/")&&screen.contains("read only")).unwrap();term.send(terminal::ESCAPE);term.wait_for("retained history",SLOW).unwrap();let segments=ws.root.join(".workspace-events/segments");let before=std::fs::read_dir(&segments).unwrap().count();let retained=std::fs::read_dir(&segments).unwrap().flat_map(|entry|std::fs::read_dir(entry.unwrap().path()).unwrap()).map(|entry|entry.unwrap().path()).find(|path|path.extension().is_some_and(|value|value=="retained")).unwrap();term.leader("A");term.wait_for("Archive history segment",SLOW).unwrap();term.send(terminal::ENTER);term.wait_for("Enter the exact inspected selection identifier",SLOW).unwrap();term.send(terminal::ESCAPE);term.wait_for("Filter:",SLOW).unwrap();assert_eq!(std::fs::read_dir(&segments).unwrap().count(),before);term.leader("A");term.wait_for("type ",SLOW).unwrap();let screen=term.text();let token=screen.rsplit("selection ").next().unwrap().chars().take(8).collect::<String>();assert_eq!(token.len(),8);assert!(token.bytes().all(|byte|byte.is_ascii_hexdigit()));term.type_text(&token);term.send(terminal::ENTER);term.wait_until("archived history keeps retained index",SLOW,|screen|screen.contains("Filter:")&&screen.contains("moved/")).unwrap();assert_eq!(std::fs::read_dir(&segments).unwrap().count(),before+1);assert_eq!(std::fs::read_to_string(retained.join("nested/file 🧪.txt")).unwrap(),"RETAINED_TREE_CONTENT");term.leader("K");term.wait_for("Reconcile history",SLOW).unwrap();term.send(terminal::ESCAPE);term.wait_for("Filter:",SLOW).unwrap();term.type_text("moved");term.send(terminal::ENTER);term.wait_for("nested/",SLOW).unwrap();term.type_text("nested");term.send(terminal::ENTER);term.wait_for("file 🧪.txt",SLOW).unwrap();term.type_text("file 🧪.txt");term.send(terminal::ENTER);term.wait_for("RETAINED_TREE_CONTENT",SLOW).unwrap();term.paste("FORBIDDEN_EDIT");assert!(term.text().contains("read only"));assert!(!term.text().contains("FORBIDDEN_EDIT"));term.checkpoint("nonempty-retained-tree-readonly");term.leader("D");term.wait_for("Filter:",SLOW).unwrap();term.leader("d");assert_eq!(term.exit_code(SLOW),Some(0));ws.assert_paths();
}

#[test]
fn the_host_time_scale_follows_the_shared_vectors() {
    let fixture = workspace::journey_fixture(); let vectors = &fixture["hostScale"];
    assert!(vectors["cases"].as_array().unwrap().len() >= 8);
    for case in vectors["cases"].as_array().unwrap() {
        let load = case["report"].as_str().and_then(parse_load_average); let scale = time_scale(load, case["cores"].as_u64().unwrap() as usize);
        assert!((scale - case["scale"].as_f64().unwrap()).abs() < 1e-9, "{}: {scale} instead of {}", case["name"], case["scale"]);
    }
}
