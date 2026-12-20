//! 🚢️ Bounded read-only native projections of the fleet status command: the readers live in their own crate, the command routes into them.
//!
//! @see ../📥️readers/🦀️.rs the readers and their runner

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_capacity_command as capacity_observation;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_scheduler_command as scheduler;
use serde_json::Value;
use std::sync::LazyLock;

pub use semio_framework_repo_fleet_status_readers::native::{configure_reader, run_reader};
pub use semio_framework_repo_fleet_status_readers as readers;

static BACKENDS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔌️backends/📋️registry/🔣️.json")).expect("build backend registry"));

/// 🔌️ Hands the readers what only the CLI can reach: the host capacity observation and the scheduler snapshot.
pub fn install_ports() {
    readers::native::install(readers::native::Ports { capacity: capacity_observation::observe, scheduler: scheduler::read_snapshot });
}

#[path = "../🩺️why-not-ready/🦀️.rs"]
mod readiness;

fn readiness_request<'a>(argv: &'a [String], env: version::Environment<'_>) -> Option<(Option<&'a str>, bool)> {
    let mut args = argv.iter().map(String::as_str);
    let mut words = Vec::new();
    let mut json = false;
    let mut backend = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    while let Some(word) = args.next() {
        let (key, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        match key {
            "--tool" => backend = Some(value.or_else(|| args.next())?.to_owned()),
            "--workers" => workers = Some(value.or_else(|| args.next())?.to_owned()),
            "--graph-policy" => graph = Some(value.or_else(|| args.next())?.to_owned()),
            "--language" => { value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?; }
            "--json" if value.is_none() && !json => json = true,
            _ if !word.starts_with('-') => words.push(word),
            _ => return None,
        }
    }
    let words = words.strip_prefix(&["build"]).unwrap_or(&words);
    let ["fleet", "why-not-ready", selection @ ..] = words else { return None };
    if backend.is_some_and(|id| !session_store::rows(&BACKENDS["backends"]).iter().any(|entry| entry["id"] == id))
        || workers.is_some_and(|value| !matches!(value.as_str(), "" | "on" | "off"))
        || graph.is_some_and(|value| !matches!(value.as_str(), "fresh" | "current")) {
        return None;
    }
    match selection {
        [] => Some((None, json)),
        [worker] => Some((Some(*worker), json)),
        _ => None,
    }
}

fn run_readiness(root: &std::path::Path, argv: &[String], env: version::Environment<'_>, worker: Option<&str>, json: bool) -> i32 {
    let launcher = (!json).then(|| version::registry(root).ok()).flatten();
    let language = launcher.as_ref().and_then(|launcher| {
        let protocol = version::language_protocol(root, launcher).ok()?;
        version::language(&protocol, session_store::rows(&launcher["languages"]), argv, env, version::system_languages).ok()
    });
    let store = readers::native::store_root(root, &|name| (name != "SEMIO_FLEET_STORE_ROOT").then(|| env(name)).flatten())
        .or_else(|| env("SEMIO_STORE_ROOT").filter(|root| !root.is_empty()).map(std::path::PathBuf::from));
    let Some(store) = store else { return readiness::emit(&[], Some("no-store"), worker, language, json); };
    let requested = worker.map(str::to_owned);
    let workers = readers::native::store_gate::read_bounded(move || readiness::read(&store, requested.as_deref(), session_store::now));
    match workers {
        Some(Ok(mut workers)) => {
            readiness::observe_scheduler(&mut workers, || {
                let base = readers::Base {
                    root: root.to_path_buf(), language: language.unwrap_or_default().into(), now: session_store::now(),
                    origin: None, worker_origin: None, environment: std::sync::Arc::new(std::env::vars().collect()), cancelled: std::sync::Arc::default(),
                };
                let context = readers::Context::new(&base, std::time::Instant::now() + readiness::scheduler_timeout());
                readers::scheduler_roster(&context)
            }, session_store::now);
            readiness::emit(&workers, None, worker, language, json)
        }
        Some(Err(reason)) => readiness::emit(&[], Some(reason), worker, language, json),
        None => readiness::emit(&[], Some("store-unavailable"), worker, language, json),
    }
}

/// 🚦️ Dispatches fleet status and readiness queries natively, without starting the build runtime.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let readiness = readiness_request(argv, &env);
    let selection = readers::status::route(argv, &env, session_store::rows(&BACKENDS["backends"]));
    if readiness.is_none() && selection.is_none() { return None; }
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    if let Some((worker, json)) = readiness { return Some(run_readiness(root, argv, &env, worker, json)); }
    let selection = selection?;
    let launcher = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &launcher).ok()?;
    let language = version::language(&protocol, session_store::rows(&launcher["languages"]), argv, &env, version::system_languages).ok()?;
    install_ports();
    Some(readers::status::run(&selection, root, language, std::sync::Arc::default()))
}
