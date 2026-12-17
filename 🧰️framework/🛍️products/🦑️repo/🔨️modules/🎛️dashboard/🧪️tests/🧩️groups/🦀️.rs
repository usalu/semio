//! 🧩️ Subject adapter of the groups case: a daemon served from the dashboard daemon crate on a thread of the host starts launches as groups, and the control surface of the dashboard launches them, stops them and cancels them; the facts it observes are the projections of the Node orchestrator.
//!
//! The processes are the Node programs of the shared control-plane child fixture, so the subject and the oracle start the very same programs. The daemon decides readiness from the address a program printed; the oracle decides it by connecting to the declared port.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, whose projections these are
//! @see ../../🌀️daemon/🧩️groups/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
use semio_framework_repo_dashboard_daemon as _;

#[cfg(feature = "sut")]
#[allow(dead_code)]
#[path = "../../🌀️daemon/🧪️tests/🧰️harness/🦀️.rs"]
mod harness;

#[cfg(feature = "sut")]
mod subject {
    use super::harness::{child_command, flag, free_port, list, object, text, count, Daemon, View};
    use semio_framework_repo_dashboard_daemon::control;
    use semio_framework_repo_dashboard_launch::{Launch, LaunchProcess, Ready, Stop, TaskLabel};
    use semio_framework_repo_dashboard_wire::ipc::{ClientMsg, SessionInfo, SessionStatus, SpawnGroup};
    use semio_repo_test_host::{Context, Outcome};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    /// ▶️ One process of a launch: a program of the shared child fixture.
    fn process(ctx: &Context<'_>, command_id: &str, mode: &str, args: &[&str], root: &Path, ready: Option<Ready>) -> LaunchProcess {
        let command = child_command(ctx, mode, args, root);
        LaunchProcess { command_id: command_id.into(), cmd: command.cmd, args: command.args, cwd: std::path::PathBuf::from(&command.cwd), env: command.env, label: TaskLabel { verb: "dev".into(), subject: command_id.into(), ..Default::default() }, ready, long_running: true }
    }

    /// 🌐️ A program that listens on a port after a delay and prints its address.
    fn serving(ctx: &Context<'_>, command_id: &str, port: u16, delay: u64, root: &Path) -> LaunchProcess {
        process(ctx, command_id, "serve", &[&port.to_string(), &delay.to_string()], root, Some(Ready { port, path: String::new(), printed: false }))
    }

    /// 🚀️ A launch of processes with the services it requires.
    fn launch(command_id: &str, processes: Vec<LaunchProcess>, requires: Vec<Launch>, group: Option<&str>, together: bool) -> Launch {
        Launch { command_id: command_id.into(), label: processes[0].label.clone(), processes, requires, group: group.map(str::to_string), stop: if together { Stop::Together } else { Stop::Independent } }
    }

    /// 🎬️ Starts a launch on the daemon and waits until every member that declares readiness printed its address, recording each state the sessions went through.
    fn launched(view: &mut View, group: SpawnGroup) -> Result<(Vec<(String, SessionStatus)>, control::Started), String> {
        let mut seen: Vec<(String, SessionStatus)> = Vec::new();
        let result = control::run(&mut view.connection, group, control::Wait::Ready, Some(Duration::from_secs(40)), &AtomicBool::new(false), &mut |session: &SessionInfo| seen.push((session.session_id.clone(), session.status)));
        result.map(|started| (seen.clone(), started)).map_err(|error| format!("{error}; seen {seen:?}"))
    }

    /// 👀️ Whether a session was seen waiting before it ran.
    fn waited(seen: &[(String, SessionStatus)], id: &str) -> bool {
        let first = |status: SessionStatus| seen.iter().position(|(seen_id, seen_status)| seen_id == id && *seen_status == status);
        first(SessionStatus::Pending).is_some() && first(SessionStatus::Pending) < first(SessionStatus::Running)
    }

    /// 🔖️ The ids of the processes in the order they started.
    fn order(tasks: &[SessionInfo], named: &[(&str, &str)]) -> Vec<String> {
        let mut rows: Vec<(u64, &str)> = named.iter().filter_map(|(logical, id)| tasks.iter().find(|session| session.session_id == *id).map(|session| (session.started_ms as u64, *logical))).collect();
        rows.sort_by_key(|(started, _)| *started);
        rows.into_iter().map(|(_, logical)| logical.to_string()).collect()
    }

    /// 🔤️ A list of texts.
    fn words(values: Vec<String>) -> semio_repo_test_host::Json { list(values.iter().map(|value| text(value)).collect()) }

    /// 🥇️ A required service starts first and the command waits for its address.
    pub fn services_first(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "groups-services-first");
        let (service_port, command_port) = (free_port(), free_port());
        let service = launch("svc:serve", vec![serving(ctx, "svc:serve", service_port, 400, &daemon.root)], vec![], None, false);
        let command = launch("cmd:dev", vec![serving(ctx, "cmd:dev", command_port, 200, &daemon.root)], vec![service], None, false);
        let group = SpawnGroup::from_launch(&command, &[]);
        let (command_id, service_id) = (group.members[0].session_id.clone(), group.requires[0].session_id.clone());
        let mut view = daemon.view();
        let (seen, started) = launched(&mut view, group)?;
        let tasks = control::tasks(&mut view.connection, Duration::from_secs(5)).map_err(|error| error.to_string())?;
        let announced = started.ready_url().is_some_and(|url| url.starts_with("http://localhost:"));
        Ok(Outcome::projection(object(vec![
            ("startOrder", words(order(&tasks, &[("svc", &service_id), ("cmd", &command_id)]))),
            ("commandWaited", flag(waited(&seen, &command_id))),
            ("readyAddress", flag(announced)),
        ])))
    }

    /// ♻️ A service that runs is reused by the next command that requires it.
    pub fn reuse_running_service(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "groups-reuse");
        let port = free_port();
        let service = launch("svc:serve", vec![serving(ctx, "svc:serve", port, 200, &daemon.root)], vec![], None, false);
        let mut view = daemon.view();
        let first = launch("first:dev", vec![process(ctx, "first:dev", "sleep", &[], &daemon.root, None)], vec![service.clone()], None, false);
        launched(&mut view, SpawnGroup::from_launch(&first, &[]))?;
        let second = launch("other:dev", vec![process(ctx, "other:dev", "sleep", &[], &daemon.root, None)], vec![service], None, false);
        let group = SpawnGroup::from_launch(&second, &[]);
        let other = group.members[0].session_id.clone();
        launched(&mut view, group)?;
        let tasks = control::tasks(&mut view.connection, Duration::from_secs(5)).map_err(|error| error.to_string())?;
        Ok(Outcome::projection(object(vec![
            ("serviceProcesses", count(tasks.iter().filter(|session| session.command.command_id == "svc:serve").count())),
            ("otherRunning", flag(tasks.iter().any(|session| session.session_id == other && session.status == SessionStatus::Running))),
        ])))
    }

    /// 📜️ The members of a compound start in order and share one group.
    pub fn members_in_order(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "groups-members");
        let port = free_port();
        let compound = launch("compound:t/pair", vec![serving(ctx, "server:dev", port, 400, &daemon.root), process(ctx, "client:dev", "sleep", &[], &daemon.root, None)], vec![], Some("compound:t/pair"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let (server, client) = (group.members[0].session_id.clone(), group.members[1].session_id.clone());
        let mut view = daemon.view();
        let (seen, _) = launched(&mut view, group)?;
        let tasks = control::tasks(&mut view.connection, Duration::from_secs(5)).map_err(|error| error.to_string())?;
        let find = |id: &str| tasks.iter().find(|session| session.session_id == id).ok_or_else(|| format!("no session {id}"));
        let (first, second) = (find(&server)?, find(&client)?);
        Ok(Outcome::projection(object(vec![
            ("startOrder", words(order(&tasks, &[("server", &server), ("client", &client)]))),
            ("clientWaited", flag(waited(&seen, &client))),
            ("sameGroup", flag(first.group.is_some() && first.group == second.group)),
        ])))
    }

    /// 🛑️ Stopping one member of a compound that stops together ends the others, and members that never started end without a process.
    pub fn stop_together(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "groups-stop");
        let (service_port, server_port) = (free_port(), free_port());
        let service = launch("svc:serve", vec![serving(ctx, "svc:serve", service_port, 200, &daemon.root)], vec![], None, false);
        let compound = launch("compound:t/pair", vec![serving(ctx, "server:dev", server_port, 200, &daemon.root), process(ctx, "client:dev", "sleep", &[], &daemon.root, None)], vec![service], Some("compound:t/pair"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let (server, client, service_id) = (group.members[0].session_id.clone(), group.members[1].session_id.clone(), group.requires[0].session_id.clone());
        let mut view = daemon.view();
        launched(&mut view, group)?;
        let selected_server = control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
            .into_iter().find(|row| row.session_id == server).unwrap();
        control::act(&mut view.connection, &selected_server, control::Action::Stop, Some(Duration::from_secs(15)), &AtomicBool::new(false)).map_err(|error| error.to_string())?;
        let mut watcher = daemon.view();
        watcher.send(&ClientMsg::Watch {});
        let ended = watcher.until(Duration::from_secs(15), |view| view.sessions.get(&client).is_some_and(|session| !session.status.live()));
        let service_running = watcher.sessions.get(&service_id).is_some_and(|session| session.status == SessionStatus::Running);

        let gate = daemon.root.join("never-opened");
        let gated_port = free_port();
        let gated = launch("compound:t/gated", vec![process(ctx, "first:dev", "late", &[&gated_port.to_string(), &gate.display().to_string()], &daemon.root, Some(Ready { port: gated_port, path: String::new(), printed: false })), process(ctx, "second:dev", "sleep", &[], &daemon.root, None)], vec![], Some("compound:t/gated"), true);
        let pending = SpawnGroup::from_launch(&gated, &[]);
        let (first, second) = (pending.members[0].session_id.clone(), pending.members[1].session_id.clone());
        let mut starter = daemon.view();
        let run = std::thread::spawn(move || control::run(&mut starter.connection, pending, control::Wait::Ready, Some(Duration::from_secs(60)), &AtomicBool::new(false), &mut |_| {}).map(|_| ()).map_err(|error| error.to_string()));
        let mut observer = daemon.view();
        observer.send(&ClientMsg::Attach { client_id: "observer".into(), resume: None });
        let running = observer.until(Duration::from_secs(20), |view| view.sessions.get(&first).is_some_and(|session| session.status == SessionStatus::Running));
        if !running { return Err(format!("the first member never ran: {:?}", observer.sessions.get(&first))); }
        let selected_first = control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
            .into_iter().find(|row| row.session_id == first).unwrap();
        control::act(&mut view.connection, &selected_first, control::Action::Stop, Some(Duration::from_secs(15)), &AtomicBool::new(false)).map_err(|error| error.to_string())?;
        let _ = run.join();
        let skipped = observer.until(Duration::from_secs(15), |view| view.sessions.get(&second).is_some_and(|session| !session.status.live()));
        let no_process = observer.sessions.get(&second).is_some_and(|session| session.pid.is_none());
        Ok(Outcome::projection(object(vec![("clientEnded", flag(ended)), ("serviceRunning", flag(service_running)), ("pendingEndedWithoutProcess", flag(skipped && no_process))])))
    }

    /// ❌️ A member that ends before it is ready fails the launch and the members after it.
    pub fn member_fails_to_become_ready(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "groups-failure");
        let compound = launch("compound:t/broken", vec![process(ctx, "bad:dev", "exit", &["5"], &daemon.root, Some(Ready { port: free_port(), path: String::new(), printed: false })), process(ctx, "after:dev", "sleep", &[], &daemon.root, None)], vec![], Some("compound:t/broken"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let after = group.members[1].session_id.clone();
        let mut view = daemon.view();
        let error = control::run(&mut view.connection, group, control::Wait::Ready, Some(Duration::from_secs(30)), &AtomicBool::new(false), &mut |_| {}).err();
        let named = error.as_ref().is_some_and(|error| matches!(error, control::RunError::Ended(session) if session.code == Some(5)) || matches!(error, control::RunError::Refused { code, .. } if code == "spawn"));
        let mut watcher = daemon.view();
        watcher.send(&ClientMsg::Attach { client_id: "watcher".into(), resume: None });
        let ended = watcher.until(Duration::from_secs(10), |view| view.sessions.get(&after).is_some_and(|session| !session.status.live()));
        let reason = watcher.until(Duration::from_secs(5), |view| view.text(&after).contains("not started"));
        let pid = watcher.sessions.get(&after).and_then(|session| session.pid);
        Ok(Outcome::projection(object(vec![("launchRefused", flag(named)), ("afterEnded", flag(ended)), ("afterWithoutProcess", flag(pid.is_none())), ("reasonInOutput", flag(reason))])))
    }

    /// ⏹️ A cancelled launch never starts the members that still wait.
    pub fn cancel_starting_launch(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "groups-cancel");
        let port = free_port();
        let compound = launch("compound:t/slow", vec![serving(ctx, "slow:dev", port, 60_000, &daemon.root), process(ctx, "later:dev", "sleep", &[], &daemon.root, None)], vec![], Some("compound:t/slow"), true);
        let group = SpawnGroup::from_launch(&compound, &[]);
        let later = group.members[1].session_id.clone();
        let mut view = daemon.view();
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let canceller = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(1500)); signal.store(true, Ordering::SeqCst); });
        let error = control::run(&mut view.connection, group, control::Wait::Ready, Some(Duration::from_secs(30)), &cancel, &mut |_| {}).err();
        canceller.join().map_err(|_| "the canceller panicked".to_string())?;
        let mut watcher = daemon.view();
        watcher.send(&ClientMsg::Watch {});
        let ended = watcher.until(Duration::from_secs(15), |view| view.sessions.get(&later).is_some_and(|session| !session.status.live()));
        let pid = watcher.sessions.get(&later).and_then(|session| session.pid);
        Ok(Outcome::projection(object(vec![("cancelled", flag(matches!(error, Some(control::RunError::Cancelled)))), ("laterEndedWithoutProcess", flag(ended && pid.is_none()))])))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("services-first", subject::services_first)
        .subject("reuse-running-service", subject::reuse_running_service)
        .subject("members-in-order", subject::members_in_order)
        .subject("stop-together", subject::stop_together)
        .subject("member-fails-to-become-ready", subject::member_fails_to_become_ready)
        .subject("cancel-starting-launch", subject::cancel_starting_launch);
    built
}
