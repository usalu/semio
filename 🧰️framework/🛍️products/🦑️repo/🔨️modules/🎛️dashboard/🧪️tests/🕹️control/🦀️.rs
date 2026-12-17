//! 🕹️ Subject adapter of the control case: the control functions of the Rust daemon crate start launches against a daemon served from the same crate, report the address a launch serves, fail the members of a launch that broke, stop what a cancelled run left waiting and read the log files of a task without any daemon.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the Node reference whose projections these are
//! @see ../../🌀️daemon/🕹️control/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
use semio_framework_repo_dashboard_wire as _;

#[cfg(feature = "sut")]
#[path = "../../🌀️daemon/🧪️tests/🧰️harness/🦀️.rs"]
mod harness;

#[cfg(feature = "sut")]
mod subject {
    use super::harness::{child_command, flag, free_port, number, object, text, Daemon, View};
    use semio_framework_repo_dashboard_daemon::control;
    use semio_framework_repo_dashboard_launch::{Launch, LaunchProcess, Ready, Stop, TaskLabel};
    use semio_framework_repo_dashboard_wire::ipc::{ClientMsg, SessionStatus, SpawnGroup};
    use semio_repo_test_host::{Context, Outcome};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    fn process(ctx: &Context<'_>, id: &str, mode: &str, args: &[&str], root: &Path, ready: Option<Ready>) -> LaunchProcess {
        let command = child_command(ctx, mode, args, root);
        LaunchProcess { command_id: id.into(), cmd: command.cmd, args: command.args, cwd: command.cwd.into(), env: command.env, label: TaskLabel { verb: "dev".into(), subject: id.into(), ..Default::default() }, ready, long_running: true }
    }

    fn serving(ctx: &Context<'_>, id: &str, port: u16, delay: u64, root: &Path, path: &str) -> LaunchProcess {
        process(ctx, id, "serve", &[&port.to_string(), &delay.to_string()], root, Some(Ready { port, path: path.into(), printed: false }))
    }

    fn launch(id: &str, processes: Vec<LaunchProcess>, requires: Vec<Launch>, group: Option<&str>, together: bool) -> Launch {
        Launch { command_id: id.into(), label: processes[0].label.clone(), processes, requires, group: group.map(str::to_string), stop: if together { Stop::Together } else { Stop::Independent } }
    }

    fn ended(view: &View, id: &str) -> bool { view.sessions.get(id).is_some_and(|session| !session.status.live()) }

    fn masked(url: &str, port: u16) -> String { url.replace(&port.to_string(), "PORT") }

    /// 🚀️ A compound with a required service, a server and a client, and a second launch that reuses the service.
    pub fn ready_address(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "control-group");
        let (service_port, server_port) = (free_port(), free_port());
        let service = launch("svc:serve", vec![serving(ctx, "svc:serve", service_port, 400, &daemon.root, "")], vec![], None, false);
        let compound = launch("compound:t/pair", vec![serving(ctx, "srv:dev", server_port, 400, &daemon.root, "/admin"), process(ctx, "cli:dev", "sleep", &[], &daemon.root, None)], vec![service.clone()], Some("compound:t/pair"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let ids: Vec<String> = group.members.iter().chain(&group.requires).map(|member| member.session_id.clone()).collect();
        let (server, client, service_id) = (ids[0].clone(), ids[1].clone(), ids[2].clone());
        let mut view = daemon.view();
        let mut seen: Vec<(String, SessionStatus)> = Vec::new();
        let started = control::run(&mut view.connection, group, control::Wait::Ready, Some(Duration::from_secs(60)), &AtomicBool::new(false), &mut |session| seen.push((session.session_id.clone(), session.status))).map_err(|error| format!("{error}; seen {seen:?}"))?;
        let first_of = |id: &str, status: SessionStatus| seen.iter().position(|(seen_id, seen_status)| seen_id == id && *seen_status == status);
        let waited = |id: &str| matches!((first_of(id, SessionStatus::Pending), first_of(id, SessionStatus::Running)), (Some(pending), Some(running)) if pending < running);
        let tasks = control::tasks(&mut view.connection, Duration::from_secs(10)).map_err(|error| error.to_string())?;
        let find = |id: &str| tasks.iter().find(|session| session.session_id == id).ok_or_else(|| format!("{id} in {tasks:?}"));
        let (service_task, server_task, client_task) = (find(&service_id)?, find(&server)?, find(&client)?);
        let in_order = service_task.started_ms <= server_task.started_ms && server_task.started_ms <= client_task.started_ms;
        let again = launch("compound:t/other", vec![process(ctx, "other:dev", "sleep", &[], &daemon.root, None)], vec![service], None, false);
        let reused = SpawnGroup::from_launch(&again, &[]);
        let other = reused.members[0].session_id.clone();
        control::run(&mut view.connection, reused, control::Wait::Ready, Some(Duration::from_secs(60)), &AtomicBool::new(false), &mut |_| {}).map_err(|error| error.to_string())?;
        let tasks = control::tasks(&mut view.connection, Duration::from_secs(10)).map_err(|error| error.to_string())?;
        let service_runs = tasks.iter().filter(|session| session.command.command_id == "svc:serve").count();
        let other_runs = tasks.iter().any(|session| session.session_id == other && session.status == SessionStatus::Running);
        let selected_server = control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
            .into_iter().find(|row| row.session_id == server).unwrap();
        control::act(&mut view.connection, &selected_server, control::Action::Stop, Some(Duration::from_secs(30)), &AtomicBool::new(false)).map_err(|error| error.to_string())?;
        let mut watcher = daemon.view();
        watcher.send(&ClientMsg::Watch {});
        watcher.waited(30, "the other member to end with the first", |view| ended(view, &client))?;
        Ok(Outcome::projection(object(vec![
            ("readyUrl", text(&masked(started.ready_url().unwrap_or(""), server_port))),
            ("serverWaitedForService", flag(waited(&server))),
            ("clientWaitedForServer", flag(waited(&client))),
            ("servicesFirstMembersInOrder", flag(in_order)),
            ("serviceReused", flag(service_runs == 1 && other_runs)),
            ("groupEndsTogether", flag(ended(&watcher, &client))),
            ("serviceOutlivesGroup", flag(watcher.session(&service_id)?.status == SessionStatus::Running)),
        ])))
    }

    /// 💥️ A first member that ends before it printed its address.
    pub fn member_ends(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "control-failure");
        let compound = launch("compound:t/broken", vec![process(ctx, "bad:dev", "exit", &["5"], &daemon.root, Some(Ready { port: free_port(), path: String::new(), printed: false })), process(ctx, "after:dev", "sleep", &[], &daemon.root, None)], vec![], Some("compound:t/broken"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let (bad, after) = (group.members[0].session_id.clone(), group.members[1].session_id.clone());
        let mut view = daemon.view();
        let error = control::run(&mut view.connection, group, control::Wait::Ready, Some(Duration::from_secs(60)), &AtomicBool::new(false), &mut |_| {}).err().ok_or("a launch whose first member ended must fail")?;
        let (naming, code) = match &error {
            control::RunError::Ended(session) => (session.session_id == bad && session.command.command_id == "bad:dev", session.code.map_or(-1, i64::from)),
            control::RunError::Refused { code, .. } if code == "spawn" => (true, 5),
            other => return Err(format!("unexpected failure {other}")),
        };
        let mut watcher = daemon.view();
        watcher.attach("watcher");
        watcher.waited(20, "the later member to fail", |view| ended(view, &after))?;
        watcher.waited(10, "the reason in its output", |view| view.text(&after).contains("not started"))?;
        Ok(Outcome::projection(object(vec![("failureNamesFirstMember", flag(naming)), ("firstMemberCode", number(code)), ("laterMemberFails", flag(ended(&watcher, &after))), ("laterMemberNeverStarted", flag(watcher.session(&after)?.pid.is_none()))])))
    }

    /// ✋️ A run cancelled while its first member still waits for its port.
    pub fn cancelled(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "control-cancel");
        let port = free_port();
        let compound = launch("compound:t/slow", vec![serving(ctx, "slow:dev", port, 60_000, &daemon.root, ""), process(ctx, "later:dev", "sleep", &[], &daemon.root, None)], vec![], Some("compound:t/slow"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let later = group.members[1].session_id.clone();
        let mut view = daemon.view();
        let cancel = Arc::new(AtomicBool::new(false));
        let flagged = cancel.clone();
        let canceller = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(1500)); flagged.store(true, Ordering::SeqCst); });
        let error = control::run(&mut view.connection, group, control::Wait::Ready, Some(Duration::from_secs(60)), &cancel, &mut |_| {}).err();
        canceller.join().map_err(|_| "the canceller panicked".to_string())?;
        let mut watcher = daemon.view();
        watcher.send(&ClientMsg::Watch {});
        watcher.waited(30, "the waiting member to end", |view| ended(view, &later))?;
        Ok(Outcome::projection(object(vec![("endedAsCancelled", flag(matches!(error, Some(control::RunError::Cancelled)))), ("waitingMemberNeverStarted", flag(watcher.session(&later)?.pid.is_none()))])))
    }

    /// 📜️ The log of an ended task read after the daemon is gone.
    pub fn logs(ctx: &Context<'_>) -> Result<Outcome, String> {
        let mut daemon = Daemon::start(ctx, "control-logs");
        let mut view = daemon.view();
        view.attach("view");
        view.spawn("t1", child_command(ctx, "exit", &["7"], &daemon.root));
        view.waited(30, "the task to end", |view| view.has_ended("t1"))?;
        daemon.stop();
        let mut logged = Vec::new();
        let written = control::logs_offline(&daemon.root, "t1", &mut logged).map_err(|error| error.to_string())?;
        Ok(Outcome::projection(object(vec![("written", flag(written > 0)), ("containsOutput", flag(String::from_utf8_lossy(&logged).contains("exiting with 7")))])))
    }
}

/// 🎯️ Subject role only — the reference is Node's child process and http modules in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("launch-ready-address", subject::ready_address)
        .subject("member-ends-before-ready", subject::member_ends)
        .subject("cancelled-run", subject::cancelled)
        .subject("logs-without-daemon", subject::logs);
    built
}
