//! 🌀️ Subject adapter of the control-plane case: a daemon served from the Rust daemon crate starts tasks in the working directory and environment their command names, keeps them across views, leaves nothing behind on shutdown and folds the environment of a task from the boundary table.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the Node reference whose projections these are
//! @see ../../🌀️daemon/🧠️supervisor/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
use semio_framework_repo_dashboard_wire as _;

#[cfg(feature = "sut")]
#[path = "../../🌀️daemon/🧪️tests/🧰️harness/🦀️.rs"]
mod harness;

#[cfg(feature = "sut")]
mod subject {
    use super::harness::{at, child_command, flag, free_port, items, list, number, object, text, Daemon};
    use semio_framework_repo_dashboard_daemon::supervisor;
    use semio_framework_repo_dashboard_wire::ipc::SessionStatus;
    use semio_repo_test_host::{Context, Json, Outcome};
    use std::time::{Duration, Instant};

    const VECTORS: &str = "shared://🌀️control-plane/🔣️.json";

    fn value(output: &str, name: &str) -> String {
        output.lines().find_map(|line| line.trim_end().strip_prefix(&format!("{name}:"))).unwrap_or("").to_string()
    }

    /// 📍️ A task started with the working directory of the workspace and a variable of its view.
    pub fn start(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "plane-start");
        let mut view = daemon.view_with(&[("SEMIO_CLIENT_MARK", "marked")]);
        view.attach("view");
        view.spawn("here", child_command(ctx, "cwd", &[], &daemon.root));
        view.waited(30, "the task to end", |view| view.has_ended("here"))?;
        view.waited(10, "its output", |view| view.text("here").contains("mark:"))?;
        let output = view.text("here");
        let reported = std::fs::canonicalize(value(&output, "cwd")).unwrap_or_default();
        Ok(Outcome::projection(object(vec![("cwdIsWorkspace", flag(reported == daemon.root)), ("mark", text(&value(&output, "mark"))), ("code", number(view.session("here")?.code.map_or(-1, i64::from)))])))
    }

    /// 🔌️ Every view gone, a new view and a second one while the task runs.
    pub fn reconnect(ctx: &Context<'_>) -> Result<Outcome, String> {
        let daemon = Daemon::start(ctx, "plane-reconnect");
        let mut first = daemon.view();
        first.attach("first");
        first.spawn("keep", child_command(ctx, "sleep", &[], &daemon.root));
        first.waited(30, "the task to print", |view| view.text("keep").contains("sleeping"))?;
        drop(first);
        let mut second = daemon.view();
        second.attach("second");
        second.waited(20, "the replay", |view| view.replayed())?;
        let mut third = daemon.view();
        third.attach("third");
        third.waited(20, "the replay of the third view", |view| view.replayed())?;
        Ok(Outcome::projection(object(vec![
            ("running", flag(second.session("keep")?.status == SessionStatus::Running)),
            ("outputRestored", flag(second.text("keep").contains("sleeping"))),
            ("sessions", number(third.sessions.len() as i64)),
            ("sameProcess", flag(second.session("keep")?.pid == third.session("keep")?.pid)),
        ])))
    }

    fn alive(pid: u32) -> bool {
        std::process::Command::new("kill").arg("-0").arg(pid.to_string()).stderr(std::process::Stdio::null()).status().is_ok_and(|status| status.success())
    }

    /// 🧹️ A server with a helper process, gone with the workspace.
    pub fn shutdown(ctx: &Context<'_>) -> Result<Outcome, String> {
        let mut daemon = Daemon::start(ctx, "plane-orphans");
        let port = free_port();
        let mut view = daemon.view();
        view.attach("view");
        view.spawn("tree", child_command(ctx, "tree", &[&port.to_string()], &daemon.root));
        view.waited(30, "the helper to start", |view| view.text("tree").contains("grandchild "))?;
        view.waited(30, "the server to answer", |view| view.text("tree").contains("Local:"))?;
        let output = view.text("tree");
        let helper: u32 = output.lines().find_map(|line| line.trim().strip_prefix("grandchild ").and_then(|pid| pid.trim().parse().ok())).ok_or("no helper pid")?;
        let server = view.session("tree")?.pid.ok_or("no server pid")?;
        daemon.stop();
        let deadline = Instant::now() + Duration::from_secs(30);
        while (alive(helper) || alive(server)) && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(100)); }
        let free = std::net::TcpListener::bind(("127.0.0.1", port)).is_ok();
        Ok(Outcome::projection(object(vec![("serverGone", flag(!alive(server))), ("helperGone", flag(!alive(helper))), ("portFree", flag(free))])))
    }

    fn pairs(value: Option<&Json>) -> Vec<(String, String)> {
        let plain = |member: Option<&Json>| match member { Some(Json::String(word)) => word.clone(), _ => String::new() };
        items(value).iter().map(|pair| { let pair = items(Some(pair)); (plain(pair.first()), plain(pair.get(1))) }).collect()
    }

    /// 🛂️ The environment of a task from the boundary table.
    pub fn boundary(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(VECTORS)?;
        let table = at(&vectors, &["environmentBoundary"]).ok_or("no environment boundary")?;
        let folded = supervisor::child_environment(&pairs(table.get("client")), &pairs(table.get("declared")));
        Ok(Outcome::projection(object(vec![("environment", list(folded.iter().map(|(key, value)| list(vec![text(key), text(value)])).collect()))])))
    }
}

/// 🎯️ Subject role only — the reference is Node in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("start-with-cwd-and-environment", subject::start)
        .subject("detach-and-reconnect", subject::reconnect)
        .subject("no-orphans-after-shutdown", subject::shutdown)
        .subject("task-environment-boundary", subject::boundary);
    built
}
