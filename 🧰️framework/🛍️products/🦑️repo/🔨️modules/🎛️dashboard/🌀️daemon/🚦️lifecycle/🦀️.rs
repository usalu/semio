//! 🚦️ The lifecycle of the workspace daemon: serving a workspace, starting the daemon detached, asking its status, stopping it, and a
//! connection that starts it first when none runs.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧠️supervisor/🦀️.rs

use super::client::{Connection, Message};
use super::control;
use super::ipc::{self, ClientMsg, ServerMsg};
use super::lease::WorkspaceLease;
use super::supervisor::Supervisor;
use super::transport::Listener;
use dashboard_labels::DashboardLabels;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// 🔗 A connection to the workspace daemon, which is started first when none runs.
pub fn connect_or_start(root: &Path, executable: &Path) -> std::io::Result<Connection> {
    if let Ok(connection) = Connection::connect(root) { return Ok(connection); }
    spawn_daemon(root, executable)?;
    Connection::connect(root)
}

/// 🎙️ Records the checkout into the file journal under `.cache/t` for as long as the daemon serves, so every `repo todo list` and `repo interaction list` replays a durable change feed instead of scanning. Linux only (macOS and Windows read the system journal); the daemon is the one process that already lives as long as the workspace is open. A recorder that cannot watch every folder (inotify limit) writes no lease and the readers fall back to the stamp table.
#[cfg(target_os = "linux")]
fn record_changes<'scope>(scope: &'scope std::thread::Scope<'scope, '_>, root: &'scope Path, stop: &'scope AtomicBool) {
    let folder = machine_state::path(root, [".cache", "t", "history"], &|name| std::env::var(name).ok());
    let folder = folder.parent().map(Path::to_path_buf).unwrap_or(folder);
    scope.spawn(move || { let _ = todos::record_changes(root, &folder, Duration::from_secs(u64::from(u32::MAX)), stop); });
}

/// 🌀 Serves the workspace until `running` is cleared or a view asks the daemon to shut down.
pub fn serve(root: &Path, running: &AtomicBool) -> std::io::Result<()> {
    let lease = WorkspaceLease::acquire(root)?;
    let watcher = lease.observe()?;
    let listener = Listener::bind_leased(&lease)?;
    let mut supervisor = Supervisor::new(root, Some(listener))?;
    let mut pid = lease.publish_pid()?;
    let interrupts = semio_ui_tui_terminal::pty::interrupts();
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        #[cfg(target_os = "linux")]
        record_changes(scope, root, &stop);
        #[cfg(not(target_os = "linux"))]
        let _ = (scope, &stop);
        let served = (|| {
            while running.load(Ordering::SeqCst) && !supervisor.is_shutdown() {
                if watcher.lost() {
                    pid.disarm();
                    supervisor.retire_workspace();
                }
                if interrupts.load(Ordering::SeqCst) > 0 { supervisor.shut_down(); }
                supervisor.turn(Duration::from_millis(250))?;
            }
            Ok::<(), std::io::Error>(())
        })();
        stop.store(true, Ordering::SeqCst);
        served
    })?;
    supervisor.drain(Duration::from_secs(1));
    Ok(())
}

/// 🔌 Refuses an endpoint a unix socket cannot bind (a runtime directory deeper than the platform's `sun_path`) before a daemon is started for it, instead of waiting for a daemon that died on bind.
#[cfg(unix)]
pub fn usable_endpoint(path: &Path) -> std::io::Result<()> {
    std::os::unix::net::SocketAddr::from_pathname(path).map(|_| ()).map_err(|error| std::io::Error::other(format!("dashboard socket {} is unusable: {error}", path.display())))
}

/// 🚀 Starts a detached daemon process (`repo dashboard daemon serve --root …`) and waits until it answers; the answer is its pid.
pub fn spawn_daemon(root: &Path, executable: &Path) -> std::io::Result<u32> {
    #[cfg(unix)]
    usable_endpoint(&ipc::socket_path(root))?;
    let root_argument = root.to_string_lossy();
    let args = [dashboard_core::args::child_prefix(executable), &["daemon", "serve", "--root", &root_argument]].concat();
    let spawned = semio_ui_tui_terminal::pty::spawn_detached(&executable.to_string_lossy(), &args, &["SEMIO_BUILD_INVOCATION_PID"], root).map_err(|error| std::io::Error::other(error.message))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(connection) = Connection::connect(root) { return Ok(connection.daemon_pid()); }
        std::thread::sleep(Duration::from_millis(20));
    }
    Err(std::io::Error::other(format!("daemon {spawned} did not become ready")))
}

/// 🌅️ Starts the workspace daemon unless one runs, and reports it.
pub fn start_detached(root: &Path, executable: &Path, text: &DashboardLabels) -> i32 {
    if Connection::connect(root).is_ok() {
        print!("{}", status(root, text));
        return 0;
    }
    match spawn_daemon(root, executable) {
        Ok(pid) => { println!("{}", text.cli_daemon_ready.fill(&[("pid", &pid.to_string())]).into_string()); 0 }
        Err(error) => { eprintln!("{}", text.cli_daemon_start_failed.fill(&[("error", &error.to_string())]).into_string()); 1 }
    }
}

/// 📊 One line about the daemon of a workspace, and a second one when its build differs from this one.
pub fn status(root: &Path, text: &DashboardLabels) -> String {
    let Ok(mut connection) = Connection::connect(root) else { return format!("{}\n", text.cli_daemon_not_running.as_str()) };
    let count = control::tasks(&mut connection, Duration::from_secs(2)).map_or(0, |sessions| sessions.iter().filter(|session| session.status.live()).count());
    let mut report = format!("{}\n", text.cli_daemon_status.fill(&[("pid", &connection.daemon_pid().to_string()), ("build", connection.daemon_build()), ("count", &count.to_string()), ("endpoint", &ipc::endpoint(root))]).into_string());
    if let Some(skew) = connection.skew() { report.push_str(&format!("{}\n", text.cli_warning.fill(&[("message", &text.skew(&skew))]).into_string())); }
    report
}

/// 🌇️ Asks the daemon to end its tasks and itself, and waits for it to say so.
pub fn stop(root: &Path, text: &DashboardLabels) -> i32 {
    let outcome = Connection::connect(root).and_then(|mut connection| {
        connection.send(&ClientMsg::Shutdown {})?;
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            let messages = match connection.receive(Duration::from_millis(100)) { Ok(messages) => messages, Err(_) => return Ok(()) };
            if messages.iter().any(|message| matches!(message, Message::Control(ServerMsg::Shutdown {}) | Message::Disconnected(_))) { return Ok(()); }
        }
        Err(std::io::Error::other(text.cli_daemon_stop_timed_out.as_str()))
    });
    match outcome {
        Ok(()) => { println!("{}", text.cli_daemon_stopped.as_str()); 0 }
        Err(error) => { eprintln!("{}", text.cli_daemon_stop_failed.fill(&[("error", &error.to_string())]).into_string()); 1 }
    }
}
