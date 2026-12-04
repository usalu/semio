//! 🏋️ Pseudo-terminal load scenarios (feature: ./🥒️.feature, scenarios tagged @pty): sixteen simultaneous
//! views, the launcher over fifty thousand commands and a flow-controlled ten megabyte burst, driven through
//! `portable-pty` and read through `vt100`.

#[path = "../🧰️steps/🦀️.rs"]
mod steps;
#[path = "../🖥️terminal/🦀️.rs"]
mod terminal;
#[path = "../🏗️workspace/🦀️.rs"]
mod workspace;

use std::time::{Duration, Instant};
use steps::{SLOW, connected, open, tasks, wait_task, command_id};
use terminal::Terminal;
use workspace::Workspace;

#[test]
fn launcher_command_previews_stay_responsive_with_a_retained_build_graph() {
    use serde_json::json;
    let vectors = workspace::journey_fixture();
    let fixture = &vectors["launcherGraphPreview"];
    let workspace = Workspace::new("retained graph preview");
    let projects = fixture["projects"].as_u64().unwrap();
    let moves = fixture["cursorMoves"].as_u64().unwrap();
    let prefix = fixture["prefix"].as_str().unwrap();
    let padding = "x".repeat(fixture["manifestPadding"].as_u64().unwrap() as usize);
    let budget = steps::scaled(Duration::from_millis(fixture["maximumInteractionMilliseconds"].as_u64().unwrap()));
    let baseline = std::env::var_os("SEMIO_PTY_LAUNCHER_GRAPH_BASELINE").is_some();
    let mut graph = serde_json::Map::new();
    for index in 0..projects {
        let name = format!("{prefix}{index:03}");
        let relative = format!("p/{index:03}");
        let root = workspace.root.join(&relative);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("📋️project.json"), serde_json::to_vec(&json!({
            "name":name,"root":relative,"targets":{"build":{"command":"bun --version"}},"description":padding
        })).unwrap()).unwrap();
        graph.insert(name.clone(),json!({"name":name,"root":relative,"targets":{"build":{"continuous":false}}}));
    }
    std::fs::write(workspace.root.join("package.json"), b"{\"name\":\"launcher-preview-fixture\"}\n").unwrap();
    let declaration: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎮️registry/🏗️workspace.json")).unwrap();
    let publication = workspace.root.join(declaration["publication"]["path"].as_str().unwrap());
    std::fs::create_dir_all(publication.parent().unwrap()).unwrap();
    std::fs::write(publication, serde_json::to_vec(&json!({"version":1,"projects":graph})).unwrap()).unwrap();
    for locale in ["en", "de"] {
        let mut env = workspace.env();
        env.push(("SEMIO_DASHBOARD_GRAPH".into(), String::new()));
        let mut term = Terminal::spawn(&workspace::binary(), &["--language", locale], &workspace.root, &env, steps::ROWS, 180);
        term.wait_for(vectors["localizedForm"]["labels"][locale]["newTask"].as_str().unwrap(), SLOW).unwrap();
        term.leader("n");
        term.type_text(prefix);
        let first = format!("repo run {prefix}000:build");
        term.wait_for(&first, SLOW).unwrap();
        let start = Instant::now();
        let mut down = b"\x1b[B".repeat(moves as usize);
        down.extend_from_slice(b"\x1b[F");
        term.send(&down);
        let last = format!("repo run {prefix}{:03}:build", projects - 1);
        term.wait_for(&last,SLOW).unwrap();
        let navigation = start.elapsed();
        let start = Instant::now();
        term.send(terminal::ENTER);
        let form = vectors["localizedForm"]["labels"][locale]["start"].as_str().unwrap();
        term.wait_until("selected build form and command", SLOW, |screen| screen.contains(form) && screen.contains(&last)).unwrap();
        let configuration = start.elapsed();
        eprintln!("{locale} {projects} graph inputs, arrow burst to last build {navigation:?}, open matching form {configuration:?}");
        if !baseline { assert!([navigation,configuration].iter().all(|time| *time <= budget), "keyboard budget {budget:?}"); }
    }
}

#[test]
fn navigation_and_launch_stay_responsive_beside_a_large_retained_fleet() {
    use serde_json::json;
    let vectors = workspace::journey_fixture();
    let fixture = &vectors["fleetNavigation"];
    let count = fixture["origins"].as_u64().unwrap();
    let columns = fixture["seriesColumns"].as_u64().unwrap();
    let moves = fixture["cursorMoves"].as_u64().unwrap();
    let prefix = fixture["originPrefix"].as_str().unwrap();
    let budget = steps::scaled(Duration::from_millis(fixture["maximumInteractionMilliseconds"].as_u64().unwrap()));
    let baseline = std::env::var_os("SEMIO_PTY_FLEET_BASELINE").is_some();
    let history = &vectors["retainedSessions"];
    let observations: serde_json::Value = serde_json::from_str(include_str!("../../../📊️fleet/🧪️tests/🧫️fixtures/observation.json")).unwrap();
    for locale in ["en", "de"] {
        let ws = Workspace::with_fixture_tool("retained fleet navigation", "terminalReceipt");
        let count_history = history["count"].as_u64().unwrap();
        let id_prefix = history["idPrefix"].as_str().unwrap();
        let title_prefix = history["titlePrefix"].as_str().unwrap();
        let journal = ws.root.join(".🧬semio/🦑️repo/⚡️cache/🎛️dashboard");
        std::fs::create_dir_all(&journal).unwrap();
        let mut events = String::new();
        for item in 0..count_history {
            let event = json!({"type":"session_changed","session":{
                "session_id":format!("{id_prefix}{item:03}"),
                "command":{"cmd":format!("{title_prefix}{item:03}"),"args":[],"cwd":ws.root,"env":[],"cols":80,"rows":24},
                "status":"exited","pid":null,"code":0,"started_ms":1000+item,"ended_ms":2000+item
            }});
            events.push_str(&event.to_string());
            events.push('\n');
        }
        std::fs::write(journal.join("events.jsonl"), events).unwrap();
        let store = ws.root.join("unavailable-store");
        let saved = ws.root.join(".cache/f/dashboard-observations");
        std::fs::create_dir_all(&saved).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let series = (0..columns).map(|column| {
            let at = now - 300_000 + column * 18_750;
            [at, 18_750, column, column+32, column+15, column+20]
        }).collect::<Vec<_>>();
        let rows = (0..count).map(|index| json!({
            "origin":format!("{prefix}{index:03}"),"freshness":"live","hostName":"ok","duplicates":0,
            "cpu":0.65,"memory":0.72,"disk":0.42,"unitsPerMinute":22,"cpuSeries":series,"unitsSeries":series,
        })).collect::<Vec<_>>();
        std::fs::write(saved.join("overview.json"), serde_json::to_vec(&json!({
            "version":1,"source":store.join("v1/origins"),"snapshot":{
                "atMs":now,"range":"5m","columns":columns,"fromMs":now-300_000,"toMs":now,"store":"available","rows":rows
            }
        })).unwrap()).unwrap();
        let first = format!("{prefix}000");
        let last = format!("{prefix}{:03}", count - 1);
        let stale = observations["cachedLabels"][locale].as_str().unwrap();
        let labels = &vectors["taskMonitoring"]["labels"][locale];
        let mut env = ws.env();
        env.push(("SEMIO_FLEET_STORE_ROOT".into(), store.display().to_string()));
        let cold = Instant::now();
        let mut term = Terminal::spawn(&workspace::binary(), &["--language", locale], &ws.root, &env, steps::ROWS, 220);
        let new_task = vectors["localizedForm"]["labels"][locale]["newTask"].as_str().unwrap();
        term.wait_frame("first dashboard frame", SLOW, |screen| screen.contains(new_task)).unwrap();
        let first_frame = cold.elapsed();
        let first_task = format!("{title_prefix}000");
        let last_task = format!("{title_prefix}{:03}", count_history - 1);
        term.wait_frame("first retained task page", SLOW, |screen| screen.contains(&first_task)).unwrap();
        let first_tasks = cold.elapsed();
        let start = Instant::now();
        let mut down = b"\x1b[B".repeat(moves as usize);
        down.extend_from_slice(b"\x1b[F");
        term.send(&down);
        term.wait_frame("last retained task", SLOW, |screen| screen.contains(&last_task)).unwrap();
        let task_end = start.elapsed();
        let start = Instant::now();
        term.send(b"\x1b[H");
        term.wait_frame("first retained task again", SLOW, |screen| screen.contains(&first_task)).unwrap();
        let task_home = start.elapsed();
        eprintln!("{locale} {count_history} tasks, {moves} cursor moves and End {task_end:?}, Tasks Home {task_home:?}");
        #[cfg(unix)]
        if std::env::var_os("SEMIO_PTY_TASK_CURSOR_CPU").is_some() {
            let cycles = 64;
            let used = term.cpu_seconds().expect("working dashboard process");
            let start = Instant::now();
            for _ in 0..cycles {
                term.send(&down);
                term.wait_frame("retained task end", SLOW, |screen| screen.contains(&last_task)).unwrap();
                term.send(b"\x1b[H");
                term.wait_frame("retained task home", SLOW, |screen| screen.contains(&first_task)).unwrap();
            }
            let elapsed = start.elapsed();
            let consumed = term.cpu_seconds().expect("working dashboard process") - used;
            eprintln!("{locale} retained task cursor CPU {consumed:.3}s CTIME, wall {elapsed:?}, cycles {cycles}");
        }

        let open = Instant::now();
        term.send(b"\x02W");
        term.wait_frame("retained fleet snapshot", SLOW, |screen| screen.contains(stale) && screen.contains(&first)).unwrap();
        eprintln!("{locale} first frame {first_frame:?}, first retained task list {first_tasks:?}, first fleet {:?}", open.elapsed());
        let start = Instant::now();
        term.send(&down);
        term.wait_frame("last fleet worker", SLOW, |screen| screen.contains(&last)).unwrap();
        let bottom = start.elapsed();
        let start = Instant::now();
        term.send(b"\x1b[H");
        term.wait_frame("first worker and stale observation restored on Home", SLOW, |screen| screen.contains(&first) && screen.contains(stale)).unwrap();
        let top = start.elapsed();
        let start = Instant::now();
        term.send(b"\x02n");
        term.wait_frame("launcher opened", SLOW, |screen| screen.contains(labels["launcher"].as_str().unwrap())).unwrap();
        let launch = start.elapsed();
        eprintln!("{locale} {count} workers, {moves} cursor moves and End {bottom:?}, Home {top:?}, launcher {launch:?}");
        if !baseline { assert!([task_end, task_home, bottom, top, launch].iter().all(|time| *time <= budget), "keyboard budget {budget:?}"); }
        let task = &vectors["terminalReceipt"];
        let command = task["commandId"].as_str().unwrap();
        let marker = task["marker"].as_str().unwrap();
        term.type_text(command);
        term.wait_for(labels["matched"].as_str().unwrap(), SLOW).unwrap();
        let started = Instant::now();
        term.send(terminal::ENTER);
        let confirm = vectors["localizedForm"]["labels"][locale]["start"].as_str().unwrap();
        let outcome = term.wait_until("start form or fixture output", SLOW, |screen| screen.contains(confirm) || screen.contains(marker)).unwrap();
        if !outcome.contains(marker) { term.send(terminal::ENTER); }
        term.wait_for(marker, SLOW).unwrap();
        let running = wait_task(&ws, "task launched while Fleet stays mounted", |task| command_id(task) == command && task["status"] == "running");
        let first_output = started.elapsed();
        let stopped = Instant::now();
        term.leader("c");
        let receipt = wait_task(&ws, "cancelled exact task", |task| task["session"] == running["session"] && task["status"] == "exited");
        assert_eq!(receipt["startedMs"],running["startedMs"]);
        assert_eq!(receipt["code"],23);
        let stop = stopped.elapsed();
        let reopened = Instant::now();
        term.send(b"\x02h");
        term.wait_for(&format!("{title_prefix}001"), SLOW).unwrap();
        term.leader("i");
        term.wait_for(history["languages"][locale]["filter"].as_str().unwrap(), SLOW).unwrap();
        term.paste(running["session"].as_str().unwrap());
        term.send(terminal::ENTER);
        let outcome = term.wait_until("the exact task's terminal status in the refreshed list", SLOW, |screen| {
            screen.lines().any(|line| line.contains(history["languages"][locale]["exited"].as_str().unwrap()) && line.contains(task["cases"][locale]["exit"].as_str().unwrap()))
        }).unwrap();
        assert!(!outcome.contains(marker));
        eprintln!("{locale} Tasks switch, filter and updated exit row {:?}", reopened.elapsed());
        eprintln!("{locale} launch to fixture output and receipt {first_output:?}, task stop {stop:?}");
    }
}

#[test]
fn cold_preference_journals_keep_the_first_frame_cancellable() {
    use std::io::{Seek, SeekFrom, Write};
    let vectors = workspace::journey_fixture();
    let fixture = &vectors["coldPreferences"];
    let count = fixture["eventsPerJournal"].as_u64().unwrap();
    let cap = fixture["maximumJournalBytes"].as_u64().unwrap();
    let lock_budget = steps::scaled(Duration::from_millis(fixture["lockFrameMilliseconds"].as_u64().unwrap()));
    let baseline = std::env::var_os("SEMIO_PTY_PREFERENCES_BASELINE").is_some();
    for locale in ["en", "de"] {
        let ws = Workspace::new("cold preferences");
        let local = ws.preference_path();
        let shared = ws.root.join(".🧬semio/🦑️repo/🎛️dashboard/⚙️preferences.jsonl");
        std::fs::create_dir_all(shared.parent().unwrap()).unwrap();
        let mut env = ws.env();
        env.retain(|(key, _)| key != "SEMIO_LANGUAGE");
        env.push(("SEMIO_LANGUAGE".into(), String::new()));
        let next = if locale == "en" { "de" } else { "en" };
        for (path, language) in [(&shared, next), (&local, locale)] {
            let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
            for revision in 1..count {
                writeln!(file, r#"{{"version":1,"revision":{revision},"change":{{"layout":"tabs"}}}}"#).unwrap();
            }
            writeln!(file, r#"{{"version":1,"revision":{count},"change":{{"language":"{language}"}}}}"#).unwrap();
            file.flush().unwrap();
            assert!(std::fs::metadata(path).unwrap().len() <= cap);
        }
        let ready = fixture["labels"][locale]["ready"].as_str().unwrap();
        let loading = fixture["labels"][locale]["loading"].as_str().unwrap();
        let sample = || Terminal::spawn(&workspace::binary(), &[], &ws.root, &env, steps::ROWS, 100);
        let start = Instant::now();
        let current = sample();
        current.wait_for(ready, SLOW).unwrap();
        eprintln!("{locale} cold preferences benchmark: {} events, first useful frame {:?}", count * 2, start.elapsed());
        #[cfg(unix)]
        if std::env::var_os("SEMIO_PTY_PREFERENCES_MEASURE").is_some() {
            eprintln!("{locale} first useful frame resident KiB: {:?}", current.resident_kib());
        }
        drop(current);
        let mut lock = std::fs::OpenOptions::new().read(true).write(true).open(&local).unwrap();
        lock.lock().unwrap();
        let start = Instant::now();
        let mut waiting = sample();
        if baseline {
            assert!(waiting.wait_for(ready, lock_budget).is_err());
            assert!(waiting.raw_bytes().is_empty(), "baseline emitted a frame while the journal remained locked");
            lock.unlock().unwrap();
            waiting.wait_for(ready, SLOW).unwrap();
            eprintln!("{locale} locked baseline, first useful frame {:?}", start.elapsed());
        } else {
            waiting.wait_for(loading, lock_budget).unwrap();
            eprintln!("{locale} locked preferences, first progress frame {:?}", start.elapsed());
            waiting.send(terminal::ESCAPE);
            assert_eq!(waiting.exit_code(lock_budget), Some(0), "the view must be cancellable while the publisher still owns its lock");
            drop(waiting);
            let start = Instant::now();
            let mut continuation = sample();
            continuation.wait_for(loading, lock_budget).unwrap();
            let revision = count + 1;
            lock.seek(SeekFrom::End(0)).unwrap();
            let prefix = fixture["publishedPrefix"].as_str().unwrap();
            writeln!(&mut lock, r#"{{"version":1,"revision":{revision},"change":{{"language":"{next}","prefix":"{prefix}"}}}}"#).unwrap();
            lock.sync_data().unwrap();
            lock.unlock().unwrap();
            continuation.wait_for(fixture["labels"][next]["ready"].as_str().unwrap(), SLOW).unwrap();
            eprintln!("{locale} released preferences, first useful frame {:?}", start.elapsed());
            continuation.send(&[0x1b, prefix.as_bytes()[4]]);
            continuation.send(b"n");
            continuation.wait_for(vectors["taskMonitoring"]["labels"][next]["launcher"].as_str().unwrap(), SLOW).unwrap();
        }
    }
}

/// 🔢️ The match line of the launcher window: `N of M commands` while filtered, `M commands` without a filter,
/// `No command matches` for none. The status bar also says `M commands`, so only lines of the window count.
fn counts(screen: &str) -> Option<(u64, u64)> {
    let last_number = |text: &str| -> Option<u64> { text.rsplit(|c: char| !c.is_ascii_digit()).find(|part| !part.is_empty())?.parse().ok() };
    let first_number = |text: &str| -> Option<u64> { text.split(|c: char| !c.is_ascii_digit()).find(|part| !part.is_empty())?.parse().ok() };
    if screen.contains("No command matches") { return Some((0, 0)); }
    screen.lines().filter(|line| line.starts_with('\u{2503}')).find_map(|line| {
        if let Some((shown, rest)) = line.split_once(" of ") {
            if rest.contains("command") { return Some((last_number(shown)?, first_number(rest)?)); }
        }
        let (head, _) = line.split_once(" commands")?;
        let total = last_number(head)?;
        Some((total, total))
    })
}

#[test]
fn sixteen_views_attach_to_one_workspace_and_see_the_same_output() {
    let ws = Workspace::new("sixteen");
    ws.ok(&["run", "tool:journey-fixture/ticker", "--detach"]);
    wait_task(&ws, "ticker running", |task| command_id(task) == "tool:journey-fixture/ticker" && task["status"] == "running");
    let mut views: Vec<Terminal> = (0..16).map(|_| open(&ws)).collect();
    let mut failures = Vec::new();
    for (index, view) in views.iter_mut().enumerate() {
        view.leader("s");
        std::thread::sleep(Duration::from_millis(300));
        view.send(b"	");
        if view.wait_for("TICK ", Duration::from_secs(20)).is_err() { failures.push(format!("view {index}:\n{}", view.text())); }
    }
    assert!(failures.is_empty(), "{} of 16 views show no output of the running ticker (Ctrl+B s on the freshly attached view):\n{}", failures.len(), failures.join("\n---\n"));
    let listed = tasks(&ws);
    assert!(listed.iter().all(|task| task["status"] != "interrupted"), "with 16 views attached `repo dashboard tasks` reports the live ticker as interrupted (daemon status: {:?}; tasks stderr: {:?}; journal tail: {}): {listed:?}", String::from_utf8_lossy(&ws.cli(&["daemon", "status"]).stdout), String::from_utf8_lossy(&ws.cli(&["tasks"]).stderr), journal_tail(&ws));
    assert_eq!(listed.iter().filter(|task| task["status"] == "running").count(), 1, "attaching 16 views changed the set of running tasks: {listed:?}");
    let seventeenth = Terminal::spawn(&workspace::binary(), &[], &ws.root, &ws.env(), steps::ROWS, 240);
    let verdict = seventeenth.wait_until("a refusal or an explanation in the status line", Duration::from_secs(30), |screen| screen.lines().rev().find(|line| !line.trim().is_empty()).is_some_and(|status| ["16", "limit", "too many", "views"].iter().any(|word| status.to_lowercase().contains(word))));
    let mut seventeenth = seventeenth;
    let ended = seventeenth.exit_code(Duration::from_secs(5));
    assert!(verdict.is_ok() || ended.is_some_and(|code| code != 0), "a seventeenth view is neither refused nor explained:\n{}", seventeenth.text());
}


/// 📜️ The last lines of the daemon's event journal of a workspace, to name what happened to its tasks.
fn journal_tail(ws: &Workspace) -> String {
    let text = std::fs::read_to_string(ws.root.join(".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/events.jsonl")).unwrap_or_default();
    text.lines().rev().take(12).collect::<Vec<_>>().join(" | ")
}

#[test]
fn typing_in_the_launcher_over_fifty_thousand_commands_repaints_within_the_latency_budget() {
    let ws = Workspace::with_bulk_tools("fifty-thousand", 50_000);
    let budget = Duration::from_millis(std::env::var("SEMIO_TYPE_BUDGET_MS").ok().and_then(|text| text.parse().ok()).unwrap_or(1_500));
    let mut term = Terminal::spawn(&workspace::binary(), &[], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
    term.wait_for("New task", SLOW).unwrap_or_else(|screen| panic!("{screen}"));
    term.leader("n");
    let opened = term.wait_until("the launcher with every command", Duration::from_secs(120), |screen| counts(screen).is_some_and(|(shown, total)| shown == total && total >= 50_000)).unwrap_or_else(|screen| panic!("the launcher never counted 50 000 commands: {screen}"));
    let (_, total) = counts(&opened).unwrap();
    assert!(total >= 50_000, "the launcher counts {total} commands, expected at least 50 000");
    term.type_text("bulk-");
    term.wait_until("the prefix narrowing to the generated tools", SLOW, |screen| screen.contains("bulk-") && counts(screen).is_some_and(|(shown, _)| shown == 50_000)).unwrap_or_else(|screen| panic!("typing bulk- should match the 50 000 generated tools: {screen}"));
    let mut latencies = Vec::new();
    let mut typed = String::from("bulk-");
    for (key, expected) in [('0', 50_000u64), ('4', 10_000), ('9', 1_000), ('9', 100)] {
        typed.push(key);
        let pressed = Instant::now();
        term.type_text(&key.to_string());
        term.wait_until("the new match count", Duration::from_secs(60), |screen| screen.contains(&typed) && counts(screen).is_some_and(|(shown, _)| shown == expected)).unwrap_or_else(|screen| panic!("after {typed:?} the launcher should show {expected} matches: {screen}"));
        latencies.push((key, pressed.elapsed().saturating_sub(Duration::from_millis(15))));
    }
    let worst = latencies.iter().map(|(_, took)| *took).max().unwrap();
    println!("[load] launcher over {total} commands: key latencies {latencies:?}");
    assert!(worst <= budget, "the slowest key took {worst:?}, budget {budget:?}: {latencies:?}");
}

#[test]
fn a_view_stays_connected_while_a_task_prints_ten_megabytes() {
    let ws = Workspace::new("burst-view");
    let mut term = open(&ws);
    ws.ok(&["run", "tool:journey-fixture/burst", "--param", "bytes=10485760", "--detach"]);
    term.leader("s");
    std::thread::sleep(Duration::from_millis(300));
    term.send(b"	");
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut samples = 0u32;
    let mut disconnected = Vec::new();
    loop {
        let screen = term.text();
        samples += 1;
        if !connected(&screen) && !screen.contains("BURST-DONE") { disconnected.push(screen.lines().last().unwrap_or_default().to_string()); }
        if screen.contains("BURST-DONE 105") { break; }
        assert!(Instant::now() < deadline, "the burst never finished on screen after {samples} samples:\n{screen}");
        std::thread::sleep(Duration::from_millis(120));
    }
    let ended = wait_task(&ws, "burst exited", |task| command_id(task) == "tool:journey-fixture/burst" && task["status"] == "exited");
    assert_eq!(ended["code"], 0, "{ended}");
    assert!(disconnected.len() * 4 <= samples as usize, "the view reported no live connection in {} of {samples} samples, e.g. {:?}", disconnected.len(), disconnected.first());
}

#[test]
#[ignore = "exploration aid: prints the launcher screens"]
fn explore_launcher() {
    let ws = Workspace::with_bulk_tools("explore-launcher", 2_000);
    let mut term = Terminal::spawn(&workspace::binary(), &[], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
    term.wait_for("New task", SLOW).unwrap();
    std::thread::sleep(Duration::from_secs(5));
    term.leader("n");
    std::thread::sleep(Duration::from_secs(2));
    println!("--- opened\n{}", term.text());
    term.type_text("bulk-");
    std::thread::sleep(Duration::from_secs(2));
    println!("--- typed bulk-\n{}", term.text());
    term.type_text("04");
    std::thread::sleep(Duration::from_secs(2));
    println!("--- typed 04\n{}", term.text());
}

#[test]
fn a_warm_launcher_stays_responsive_after_a_large_inventory_and_can_start_and_stop_a_task() {
    let v: serde_json::Value = serde_json::from_str(include_str!("🚀️launch/🔣️.json")).unwrap();
    let number = |name| v[name].as_u64().unwrap();
    let word = |name| v[name].as_str().unwrap();
    let ws = Workspace::with_bulk_tools("launcher-hot-path", number("commands") as usize);
    for index in 0..number("scanFolders") {
        std::fs::create_dir_all(ws.root.join(format!("src/{index:04}/nested"))).unwrap();
    }
    let started = Instant::now();
    let mut term = Terminal::spawn(&workspace::binary(), &[], &ws.root, &ws.env(), steps::ROWS, steps::COLS);
    term.wait_for("New task", SLOW).unwrap();
    let first = started.elapsed();
    let chord = |term: &mut Terminal, name| term.send(format!("\x02{}", word(name)).as_bytes());
    let pressed = Instant::now();
    chord(&mut term, "open");
    term.wait_until("a usable launcher", SLOW, |screen| counts(screen).is_some_and(|(_, total)| total > 0)).unwrap();
    let first_launcher = pressed.elapsed();
    term.wait_until("bulk inventory", SLOW, |screen| counts(screen).is_some_and(|(_, total)| total >= number("commands"))).unwrap();
    let inventory = started.elapsed();
    let mut openings = Vec::new();
    for _ in 0..3 {
        term.send(terminal::ESCAPE);
        term.wait_for("New task", SLOW).unwrap();
        let pressed = Instant::now();
        chord(&mut term, "open");
        term.wait_until("a reused launcher", SLOW, |screen| counts(screen).is_some_and(|(_, total)| total >= number("commands"))).unwrap();
        openings.push(pressed.elapsed().as_millis());
    }
    let key = Instant::now();
    term.send(word("task").as_bytes());
    term.wait_until("one command from the inventory", SLOW, |screen| counts(screen).is_some_and(|(shown, _)| shown == 1)).unwrap();
    let filter = key.elapsed();
    let action = Instant::now();
    term.send(terminal::ENTER);
    let screen = term.wait_until("task form or output", SLOW, |screen| screen.contains(word("ready")) || screen.contains("[ Start ]")).unwrap();
    if !screen.contains(word("ready")) { term.send(terminal::ENTER); }
    term.wait_for(word("ready"), SLOW).unwrap();
    let launch = action.elapsed();
    term.send(word("input").as_bytes());
    term.send(terminal::ENTER);
    term.wait_for(word("echo"), SLOW).unwrap();
    chord(&mut term, "refresh");
    chord(&mut term, "cancel");
    term.wait_for("Discovery cancelled", SLOW).unwrap();
    let stopped = Instant::now();
    chord(&mut term, "stop");
    wait_task(&ws, "stopped hot-path task", |task| command_id(task) == word("task") && task["status"] == "exited");
    let stop = stopped.elapsed();
    println!("[hot-path] first={first:?} first-launcher={first_launcher:?} inventory={inventory:?} warm={openings:?} filter={filter:?} launch={launch:?} stop={stop:?}");
    let budget = steps::scaled(Duration::from_millis(number("warmOpenMilliseconds"))).as_millis();
    openings.sort_unstable();
    assert!(openings[1] <= budget, "median warm launcher exceeded {budget} ms: {openings:?}");
}
