//! 🧠️ Subject adapter of the supervisor case: a daemon served from the Rust daemon crate runs the shared Node child program as tasks, and the projections state what the daemon reports of each — exit codes, replays, titles, environments, signal deaths, queued input, the selected time limit and the exit receipt.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the Node child process reference whose projections these are
//! @see ../../🌀️daemon/🧠️supervisor/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
use semio_framework_repo_dashboard_wire as _;

#[cfg(feature = "sut")]
#[path = "../../🌀️daemon/🧪️tests/🧰️harness/🦀️.rs"]
mod harness;

#[cfg(feature = "sut")]
mod subject {
    use super::harness::{at, canonical, child_command, flag, items, list, number, object, reencode, text, Daemon};
    use semio_framework_repo_dashboard_daemon::{control, supervisor};
    use semio_framework_repo_dashboard_wire::ipc::{ClientMsg, ServerMsg, SessionStatus};
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use std::time::Duration;

    const DEADLINE: &str = "shared://🌀️control-plane/⏱️deadline.json";
    const VECTORS: &str = "shared://🌀️control-plane/🔣️.json";
    const EXIT_STATUS: &str = "shared://🌀️control-plane/exit-status.json";
    const SCHEMA: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json";

    fn done(view: &super::harness::View, id: &str) -> bool { view.has_ended(id) }

    fn replayed_whole(view: &super::harness::View) -> bool { view.replayed() }

    fn position(view: &super::harness::View, wanted: &dyn Fn(&ServerMsg) -> bool) -> Option<usize> { view.control.iter().position(wanted) }

    fn printed(view: &super::harness::View, id: &str, line: &str) -> bool { view.text(id).contains(line) }

    /// 🏁️ A task that prints and exits with 7, seen by a second view and, after a restart, by a third, and read from the log files alone.
    pub fn exit_and_replay(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "supervisor-replay");
        let mut first = daemon.view();
        first.attach("first");
        first.spawn("t1", child_command(ctx, "exit", &["7"], &daemon.root));
        first.waited(30, "the task to end", |view| done(view, "t1"))?;
        first.waited(10, "its output", |view| printed(view, "t1", "exiting with 7"))?;
        let live = first.session("t1")?;
        let mut second = daemon.view();
        second.attach("second");
        second.waited(20, "the replay of the second view", replayed_whole)?;
        let start = position(&second, &|message| matches!(message, ServerMsg::ReplayStart { session_id, .. } if session_id == "t1"));
        let complete = position(&second, &|message| matches!(message, ServerMsg::ReplayComplete { session_id: Some(id) } if id == "t1"));
        let all = position(&second, &|message| matches!(message, ServerMsg::ReplayComplete { session_id: None }));
        let in_order = matches!((start, complete, all), (Some(start), Some(complete), Some(all)) if start < complete && complete < all);
        let mut logged = Vec::new();
        let written = control::logs_offline(&daemon.root, "t1", &mut logged).map_err(|error| error.to_string())?;
        let daemon = daemon.restart();
        let mut third = daemon.view();
        third.attach("third");
        third.waited(20, "the replay of the restarted daemon", replayed_whole)?;
        Ok(Outcome::projection(object(vec![
            ("code", number(live.code.map_or(-1, i64::from))),
            ("printed", flag(printed(&first, "t1", "exiting with 7"))),
            ("secondViewCode", number(second.session("t1")?.code.map_or(-1, i64::from))),
            ("secondViewPrinted", flag(printed(&second, "t1", "exiting with 7"))),
            ("replayInOrder", flag(in_order)),
            ("thirdViewCode", number(third.session("t1")?.code.map_or(-1, i64::from))),
            ("thirdViewPrinted", flag(printed(&third, "t1", "exiting with 7"))),
            ("logsWithoutDaemon", flag(written > 0 && String::from_utf8_lossy(&logged).contains("exiting with 7"))),
        ])))
    }

    /// 🔁️ An ended task restarted into the same log.
    pub fn restart(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "supervisor-restart");
        let mut view = daemon.view();
        view.attach("view");
        view.spawn("r", child_command(ctx, "print", &["3"], &daemon.root));
        view.waited(30, "the first run to end", |view| done(view, "r"))?;
        let first = view.session("r")?;
        {
            let target: String = "r".into();
            let session = dashboard_daemon::control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
                .into_iter().find(|row| row.session_id == target).unwrap();
            view.send(&session.task_action(dashboard_wire::ipc::TaskAction::Restart).unwrap());
        }
        view.waited(30, "the second run to end", |view| view.sessions.get("r").is_some_and(|session| session.started_ms > first.started_ms && session.status == SessionStatus::Exited))?;
        view.waited(10, "both runs in one log", |view| view.text("r").matches("child-output-line-2").count() == 2)?;
        Ok(Outcome::projection(object(vec![("runs", number(2)), ("newProcess", flag(view.session("r")?.pid != first.pid)), ("bothRunsInOneLog", flag(view.text("r").matches("child-output-line-2").count() == 2))])))
    }

    /// 🖥️ A title and a full-screen program, read by a view that attaches afterwards.
    pub fn title_and_screen(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "supervisor-screen");
        let mut view = daemon.view();
        view.attach("view");
        view.spawn("title", child_command(ctx, "title", &[], &daemon.root));
        view.spawn("alt", child_command(ctx, "alt", &[], &daemon.root));
        view.waited(30, "the title", |view| view.sessions.get("title").is_some_and(|session| session.title.is_some()))?;
        view.waited(20, "the screen", |view| printed(view, "alt", "full screen marker"))?;
        let mut late = daemon.view();
        late.attach("late");
        late.waited(20, "the replay of the late view", replayed_whole)?;
        let screen = late.text("alt");
        let taken = cfg!(windows) || screen.contains("\x1b[?1049h");
        Ok(Outcome::projection(object(vec![
            ("title", text(late.session("title")?.title.as_deref().unwrap_or(""))),
            ("screenReplayed", flag(screen.contains("full screen marker") && taken)),
        ])))
    }

    /// 🌱️ The environment of the view that asked for a task.
    pub fn environment(ctx: &Context<'_>) -> Result<Outcome, String> {
        std::env::set_var("SEMIO_DAEMON_ONLY", "daemon");
        let daemon = Daemon::start(ctx, "supervisor-environment");
        let _quiet = daemon.view_with(&[("SEMIO_CLIENT_MARK", "first")]);
        let mut asking = daemon.view_with(&[("SEMIO_CLIENT_MARK", "second")]);
        asking.attach("asking");
        asking.spawn("env", child_command(ctx, "env", &[], &daemon.root));
        asking.waited(30, "the task to end", |view| done(view, "env"))?;
        asking.waited(10, "its environment", |view| printed(view, "env", "ENV:SEMIO_CLIENT_MARK="))?;
        let output = asking.text("env");
        let value = |name: &str| output.lines().find_map(|line| line.trim_end().strip_prefix(&format!("ENV:{name}="))).unwrap_or("").to_string();
        Ok(Outcome::projection(object(vec![
            ("mark", text(&value("SEMIO_CLIENT_MARK"))),
            ("term", text(&value("TERM"))),
            ("colorterm", text(&value("COLORTERM"))),
            ("daemonEnvironment", flag(output.contains("SEMIO_DAEMON_ONLY"))),
            ("otherViewMark", flag(output.contains("=first"))),
        ])))
    }

    /// 🛑️ Interrupt, kill and the interrupt that is ignored.
    pub fn stop(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "supervisor-stop");
        let mut view = daemon.view();
        view.attach("view");
        view.spawn("polite", child_command(ctx, "sleep", &[], &daemon.root));
        view.spawn("stubborn", child_command(ctx, "stubborn", &[], &daemon.root));
        view.spawn("victim", child_command(ctx, "sleep", &[], &daemon.root));
        view.waited(30, "the tasks to start", |view| ["polite", "stubborn", "victim"].iter().all(|id| printed(view, id, "sleeping") || printed(view, id, "stubborn")))?;
        let polite = view.session("polite")?;
        let (pid, started_ms) = (polite.pid.ok_or("a running task has a process")?, polite.started_ms);
        view.send(&ClientMsg::StopRun { session_id: "polite".into(), pid, started_ms: started_ms + 1 });
        view.waited(10, "the stale stop to be refused", |view| view.failed("stale_task"))?;
        let still_running = view.session("polite")?.status == SessionStatus::Running;
        view.send(&ClientMsg::StopRun { session_id: "polite".into(), pid, started_ms });
        {
            let target: String = "victim".into();
            let session = dashboard_daemon::control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
                .into_iter().find(|row| row.session_id == target).unwrap();
            view.send(&session.task_action(dashboard_wire::ipc::TaskAction::Kill).unwrap());
        }
        view.waited(20, "the first and the third to end", |view| done(view, "polite") && done(view, "victim"))?;
        {
            let target: String = "stubborn".into();
            let session = dashboard_daemon::control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
                .into_iter().find(|row| row.session_id == target).unwrap();
            view.send(&session.task_action(dashboard_wire::ipc::TaskAction::Stop).unwrap());
        }
        view.waited(30, "the stubborn task to end", |view| done(view, "stubborn"))?;
        let code = |view: &super::harness::View, id: &str| -> Result<i64, String> { Ok(view.session(id)?.code.map_or(-1, i64::from)) };
        Ok(Outcome::projection(object(vec![
            ("polite", number(code(&view, "polite")?)),
            ("victim", number(code(&view, "victim")?)),
            ("stubborn", number(code(&view, "stubborn")?)),
            ("staleStopRefused", flag(still_running)),
        ])))
    }

    /// ⌨️ A paste of five hundred lines and a line for a task that ended.
    pub fn input(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "supervisor-input");
        let mut view = daemon.view();
        view.attach("view");
        view.spawn("echo", child_command(ctx, "echo", &[], &daemon.root));
        view.waited(30, "the task to read its input", |view| printed(view, "echo", "echo-ready"))?;
        let paste: Vec<u8> = (0..500).flat_map(|index| format!("{index:04} {}\r", "x".repeat(40)).into_bytes()).chain(b"quit\r".iter().copied()).collect();
        view.connection.input("echo", &paste).map_err(|error| error.to_string())?;
        view.waited(120, "the task to end", |view| done(view, "echo"))?;
        view.waited(10, "the count of lines", |view| view.text("echo").contains("lines:"))?;
        let output = view.text("echo");
        let lines = output.lines().find_map(|line| line.trim().strip_prefix("lines:").and_then(|count| count.parse::<i64>().ok())).unwrap_or(-1);
        view.connection.input("echo", b"late\r").map_err(|error| error.to_string())?;
        view.waited(10, "the answer for an ended task", |view| view.failed("not_running"))?;
        Ok(Outcome::projection(object(vec![("linesRead", number(lines)), ("code", number(view.session("echo")?.code.map_or(-1, i64::from))), ("afterEnd", text("not_running"))])))
    }

    fn whole(value: Option<&Json>) -> Option<u64> { value.and_then(|number| number.to_string().parse().ok()) }

    /// ⏱️ The selected time limit read as Node reads numbers, expired exactly at the limit and never renewed by the traffic of a task.
    pub fn deadline(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(DEADLINE)?;
        let parsed = items(vectors.get("parseCases")).iter().map(|row| {
            let raw = match row.get("raw") { Some(Json::String(raw)) => Some(raw.clone()), _ => None };
            supervisor::selected_process_budget_ms(raw.as_deref()).map_or(Json::Null, |milliseconds| number(milliseconds as i64))
        }).collect();
        let expired = |row: &Json, limit: u64| flag(supervisor::process_budget_expired(limit, Duration::from_millis(whole(row.get("elapsed")).unwrap_or(0))));
        let expirations = items(vectors.get("expirationCases")).iter().map(|row| expired(row, whole(row.get("milliseconds")).unwrap_or(0))).collect();
        let continuations = items(vectors.get("continuations")).iter().map(|row| expired(row, 100)).collect();
        let timed_out = items(ctx.input_json(VECTORS)?.get("valid")).into_iter().find(|message| at(message, &["session", "status"]).is_some_and(|status| status.to_string() == "\"timed_out\"")).ok_or("no timed out vector")?;
        let survives = reencode(&timed_out.to_string()).and_then(|written| parse_json(&written).ok()).is_some_and(|written| canonical(&written) == canonical(&timed_out));
        let schema = parse_json(&std::fs::read_to_string(ctx.repo_root.join(SCHEMA)).map_err(|error| error.to_string())?)?;
        let code = at(&schema, &["definitions", "ProcessDeadlineProtocol", "const", "code"]).map_or(-1, |code| code.to_string().parse().unwrap_or(-1));
        Ok(Outcome::projection(object(vec![("parsed", list(parsed)), ("expirations", list(expirations)), ("continuations", list(continuations)), ("timedOutSurvives", flag(survives)), ("timeLimitCode", number(code))])))
    }

    /// 🧾️ The exit value Windows uses for a pending process, its receipt after a reattach and the stop of an old and of the current run.
    pub fn receipt(ctx: &Context<'_>) -> Result<Outcome, String> {
        let fixture = ctx.input_json(EXIT_STATUS)?;
        let (id, ready, release) = (fixture.str("session"), fixture.str("ready"), fixture.str("release"));
        let exit_code = fixture.get("exitCode").map_or("0".to_string(), Json::to_string);
        let daemon = Daemon::start(ctx, "supervisor-receipt");
        let mut view = daemon.view();
        view.attach("view");
        view.spawn(&id, child_command(ctx, "exit", &[&exit_code, &ready], &daemon.root));
        view.waited(30, "the task to be ready", |view| printed(view, &id, &ready))?;
        view.connection.input(&id, release.as_bytes()).map_err(|error| error.to_string())?;
        view.waited(30, "the task to end", |view| done(view, &id))?;
        let first = view.session(&id)?;
        let mut again = daemon.view();
        again.attach("again");
        again.waited(20, "the replay of the second view", replayed_whole)?;
        let receipt = again.text(&id).contains(&fixture.str("receipt"));
        {
            let target: String = id.clone();
            let session = dashboard_daemon::control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
                .into_iter().find(|row| row.session_id == target).unwrap();
            view.send(&session.task_action(dashboard_wire::ipc::TaskAction::Restart).unwrap());
        }
        view.waited(30, "the new run to be ready", |view| view.sessions.get(&id).is_some_and(|session| session.status == SessionStatus::Running && session.started_ms > first.started_ms) && view.text(&id).matches(&ready).count() == 2)?;
        let current = view.session(&id)?;
        let (old_pid, old_started) = (first.pid.ok_or("an ended task keeps its process identity")?, first.started_ms);
        view.send(&ClientMsg::StopRun { session_id: id.clone(), pid: old_pid, started_ms: old_started });
        view.waited(10, "the stop of the old run to be refused", |view| view.failed("stale_task"))?;
        let survived = view.session(&id)?.status == SessionStatus::Running;
        view.send(&ClientMsg::StopRun { session_id: id.clone(), pid: current.pid.ok_or("a running task has a process")?, started_ms: current.started_ms });
        view.waited(20, "the stop of the current run", |view| done(view, &id))?;
        Ok(Outcome::projection(object(vec![
            ("exitCode", number(first.code.map_or(-1, i64::from))),
            ("receiptAfterReattach", flag(receipt)),
            ("staleStopRefused", flag(survived)),
            ("currentStopCode", number(view.session(&id)?.code.map_or(-1, i64::from))),
        ])))
    }
}

/// 🎯️ Subject role only — the reference is Node's child process module in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("task-exit-and-replay", subject::exit_and_replay)
        .subject("restart-same-log", subject::restart)
        .subject("title-and-screen", subject::title_and_screen)
        .subject("environment-of-the-asking-view", subject::environment)
        .subject("stop-escalates", subject::stop)
        .subject("input-in-full", subject::input)
        .subject("selected-deadline", subject::deadline)
        .subject("signaled-receipt", subject::receipt);
    built
}
