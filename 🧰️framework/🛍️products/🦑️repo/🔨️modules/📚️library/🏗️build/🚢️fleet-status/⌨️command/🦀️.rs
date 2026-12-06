//! 🚢️ Bounded read-only native projections of the fleet status command.

use super::{machine_state, session_store, store_gate, version};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[path = "🚢️rates/🦀️.rs"]
mod rates;

use semio_framework_repo_dashboard_fleet::{compile_health as health, physical_observations as observations, replica_views, store::{format_template, read_parallel}, workers};

#[path = "💥️broken/🦀️.rs"]
mod broken;

#[path = "🗓️scheduler/🦀️.rs"]
mod scheduler;

#[path = "../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/🦀️.rs"]
mod backlog;

#[path = "../../🏛️sealed/🌳️drift/🦀️.rs"]
mod sealed_drift;

pub fn configure_reader(command: &mut std::process::Command, executable: &Path) {
    semio_framework_repo_dashboard_fleet::configure_reader(command, executable);
    command.env("SEMIO_FLEET_NATIVE_REPLICA_HEADS", "1");
}

fn worker_options(options: &[std::ffi::OsString]) -> Option<(bool, Option<String>, bool)> {
    let (details, options) = if let [flag, rest @ ..] = options { if flag == "--details" {(true,rest)} else {(false,options)} } else {(false,options)};
    match options {
        [] => Some((details, None, false)),
        [value] if value != "--origin-only" => Some((details, Some(value.to_str()?.to_owned()), false)),
        [flag, value] if !details && flag == "--origin-only" && value.to_str().is_some_and(semio_framework_repo_dashboard_fleet::readiness::valid_origin) => Some((false, Some(value.to_str()?.to_owned()), true)),
        _ => None,
    }
}

/// 🔌️ Runs a private fleet observation task before CLI dispatch.
pub fn run_reader(args: &[std::ffi::OsString]) -> Option<i32> {
    if let Some(code) = semio_framework_repo_fleet_output::try_run(args) { return Some(code); }
    if let Some(code) = semio_framework_repo_dashboard_fleet::remote_arguments::try_run(args) { return Some(code); }
    if let Some(code) = semio_framework_repo_dashboard_fleet::remote_placement::try_run(args) { return Some(code); }
    if let Some(code) = semio_framework_repo_test_runner::direct_test_file::fleet_receipt::try_run(args) { return Some(code); }
    let [flag, section, store, now, options @ ..] = args else { return None };
    if flag != "--read-fleet" { return None; }
    let section = section.to_str()?;
    let Some(now) = now.to_str().and_then(|value| value.parse::<u64>().ok()) else { return Some(2) };
    if section == "worker-report" { return Some(if options.is_empty() { semio_framework_repo_fleet_worker_report::run(store.to_str()?, now) } else {2}); }
    if section == "key-samples" { return Some(if options.is_empty() { semio_framework_repo_fleet_worker_report::run_key_samples(semio_framework_hash::sha256_hex) } else {2}); }
    if section == "memory" {
        let [origin, local] = options else { return Some(2) };
        let selected = |value: &std::ffi::OsStr| value.to_str().filter(|value| !value.is_empty()).map(str::to_owned);
        let (root, origin, local) = (PathBuf::from(store), selected(origin), selected(local));
        let readers = &policy()["readers"];
        return Some(stream_reader(move |send| semio_framework_repo_fleet_worker_memory::collect(&root, now, origin, local, readers["maximumMemoryRecordBytes"].as_u64().unwrap(), std::time::Instant::now() + std::time::Duration::from_millis(readers["timeoutMilliseconds"].as_u64().unwrap()), send)));
    }
    let base = Path::new(store).join("v1").join("origins");
    if section == "workers" {
        let (heads, options) = match options {
            [flag, rest @ ..] if flag == "--published-heads" => (true, rest),
            _ => (false, options),
        };
        let Some((details, origin, origin_only)) = worker_options(options) else { return Some(2) };
        if heads && origin_only { return Some(2); }
        let enrich = details.then(|| {
            let readers = &policy()["readers"];
            (PathBuf::from(store), workers::EnrichmentPolicy { maximum_bytes: readers["maximumMemoryRecordBytes"].as_u64().unwrap(), mapping_fresh_seconds: readers["mappingFreshSeconds"].as_u64().unwrap(), deadline: std::time::Instant::now() + std::time::Duration::from_millis(readers["timeoutMilliseconds"].as_u64().unwrap()) })
        });
        let root = PathBuf::from(store);
        return Some(stream_reader(move |send| {
            if !heads { return workers::collect(base, now, origin, origin_only, enrich, send); }
            stream_with_published_heads(root, io::stdin(), &send, move |frames| {
                workers::collect(base, now, origin, origin_only, enrich, frames)
            })
        }));
    }
    if section == "backlog" {
        if !options.is_empty() { return Some(2); }
        let store = PathBuf::from(store);
        return Some(stream_reader(move |send| {
            let cache = (|| {
                let workspace = local_workspace()?;
                let env = |name: &str| std::env::var(name).ok();
                let file = machine_state::path(&workspace, [".cache", "f", "backlog-observation.json"], &env);
                let parent = fs::canonicalize(file.parent()?).ok()?;
                let store_dir = fs::canonicalize(store).ok()?;
                (!parent.starts_with(&store_dir)).then(|| (store_dir.join("v1").join("origins"),parent.join("backlog-observation.json")))
            })();
            let (base,cache_file) = cache.map_or_else(|| (base,None), |(base,file)| (base,Some(file)));
            backlog::collect(base, now,cache_file,send)
        }));
    }
    if section == "replica-lag" {
        let (share, witness) = match options {
            [] => (false,false), [flag] if flag == "--attestations" => (true,false), [flag] if flag == "--witness" => (false,true),
            [share, witness] if share == "--attestations" && witness == "--witness" => (true,true), _ => return Some(2),
        };
        return Some(stream_reader(move |send| backlog::lag::collect(base, share, witness.then(local_workspace).flatten(), send)));
    }
    if !options.is_empty() { return Some(2); }
    if section == "replica-views" {
        let store = PathBuf::from(store);
        return Some(stream_reader(move |send| collect_replica_views(store, io::stdin().lock(), send)));
    }
    if section == "replica-gaps" {
        return Some(stream_reader(move |send| backlog::tail::collect_gaps(base, io::stdin().lock(), send)));
    }
    if section == "replica-tail" {
        return Some(stream_reader(move |send| backlog::tail::collect(&base, io::stdin().lock(), send)));
    }
    if section == "sealed" {
        let root = PathBuf::from(store);
        return Some(stream_reader(move |send| sealed_drift::collect(root, io::stdin().lock(), send)));
    }
    if section == "rates" {
        let store = PathBuf::from(store);
        return Some(stream_reader(move |send| rates::collect(store, now, local_workspace(), send)));
    }
    None
}

fn observation_directory(workspace: &Path, store: &Path, leaf: &str, slots: usize) -> Option<PathBuf> {
    let env = |name: &str| std::env::var(name).ok();
    observations::directory(&machine_state::path(workspace, [".cache", "f", leaf], &env), store, slots)
}

fn collect_replica_views(store: PathBuf, input: impl Read, send: std::sync::mpsc::Sender<Value>) -> io::Result<()> {
    use semio_framework_schema_validator::OwnedJsonSchemaValidator;
    static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        let definitions = &SCHEMA["definitions"];
        let schema = json!({"$ref":"#/definitions/NativeReplicaViewRequest","definitions":{
            "NativeReplicaViewRequest":definitions["NativeReplicaViewRequest"],
            "NativeReplicaViewIdentity":definitions["NativeReplicaViewIdentity"],
        }});
        OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native replica view schema")
    });
    let bounds = &SCHEMA["definitions"]["NativeReplicaViewPolicy"]["const"];
    let limit = |name| bounds[name].as_u64().expect("replica view bound");
    let mut raw = String::new();
    let maximum = limit("maximumInputBytes");
    input.take(maximum+1).read_to_string(&mut raw)?;
    if raw.len() as u64 > maximum || REQUEST.validate_json(&raw).is_err() { return Err(io::Error::other("invalid replica view request")); }
    let request: Value = serde_json::from_str(&raw)?;
    let workspace = Path::new(request["workspace"].as_str().expect("validated workspace"));
    let slots = limit("maximumWitnessSlots") as usize;
    let cache = workspace.is_absolute().then(|| observation_directory(workspace,&store,"mv",slots)).flatten();
    let base = store.join("v1").join("origins");
    let view = |row: &Value| replica_views::View {
        origin:row["origin"].as_str().expect("validated view origin").to_owned(),
        digest:row["digest"].as_str().expect("validated view digest").to_owned(),
    };
    let own = replica_views::ReferenceView::read(&base,view(&request["reference"]),limit("maximumViewBytes"),cache.as_deref())?;
    if send.send(json!({"type":"reference","found":own.is_some()})).is_err() { return Ok(()); }
    let mut complete = true;
    if let Some(own) = own {
        let targets = request["targets"].as_array().expect("validated replica views").iter().map(view).enumerate().collect();
        for reading in read_parallel(targets,limit("parallelOrigins") as usize,move |(index,target)| {
            let slot = cache.as_ref().filter(|_| *index+1 < slots).map(|path| path.join(format!("{}.data",index+1)));
            own.compare(&base,target,slot.as_deref()).map(|(difference,reused)| json!({"type":"view","origin":target.origin,"reused":reused,"difference":difference}))
        }) {
            match reading {
                Ok(frame) => if send.send(frame).is_err() { return Ok(()); },
                Err(_) => complete = false,
            }
        }
    }
    let _ = send.send(json!({"type":"complete","complete":complete}));
    Ok(())
}

fn local_workspace() -> Option<PathBuf> {
    let mut workspace = String::new();
    io::stdin().lock().take(1025).read_to_string(&mut workspace).ok()?;
    let path = PathBuf::from(&workspace);
    (path.is_absolute() && workspace.encode_utf16().count() <= 256).then_some(path)
}

fn stream_with_published_heads(
    root: PathBuf,
    input: impl Read + Send,
    send: &std::sync::mpsc::Sender<Value>,
    workers: impl FnOnce(std::sync::mpsc::Sender<Value>) -> io::Result<()> + Send,
) -> io::Result<()> {
    std::thread::scope(|scope| {
        let heads = scope.spawn(|| send.send(backlog::lag::read_published_heads(root, input)?).map_err(io::Error::other));
        let (frames, receive) = std::sync::mpsc::channel();
        let readiness = scope.spawn(|| workers(frames));
        let mut complete = false;
        for frame in receive {
            if frame["type"] == "complete" { complete = frame["complete"] == true; }
            else { send.send(frame).map_err(io::Error::other)?; }
        }
        let readiness_result = readiness.join().map_err(|_| io::Error::other("native readiness failed"))?;
        let heads_result = heads.join().map_err(|_| io::Error::other("native published head observation failed"))?;
        readiness_result?;
        heads_result?;
        send.send(json!({"type":"complete","complete":complete})).map_err(io::Error::other)
    })
}

fn stream_reader(collect: impl FnOnce(std::sync::mpsc::Sender<Value>) -> io::Result<()> + Send + 'static) -> i32 {
    use std::{sync::mpsc, time::Duration};
    let duration = Duration::from_millis(policy()["readers"]["timeoutMilliseconds"].as_u64().expect("fleet reader timeout"));
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(duration);
        std::process::exit(124);
    });
    std::thread::spawn(move || {
        if collect(send.clone()).is_err() { let _ = send.send(json!({"type":"complete","complete":false})); }
    });
    let mut stdout = io::stdout().lock();
    for message in receive {
        if writeln!(stdout, "{message}").and_then(|()| stdout.flush()).is_err() { return 1; }
        if message["type"] == "complete" { return if message["complete"] == true {0} else {1}; }
    }
    1
}

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("fleet status schema"));
static BACKENDS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔌️backends/📋️registry/🔣️.json")).expect("build backend registry"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

fn text(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    format_template(SCHEMA["definitions"]["Messages"]["const"][key][language].as_str().expect("fleet status message"), values)
}

fn duration(language: &str, seconds: u64) -> String {
    let (key, number) = if seconds < 120 { ("unit.s", seconds.to_string()) }
        else if seconds < 7200 { ("unit.min", ((seconds + 30) / 60).to_string()) }
        else {
            let tenths = (seconds + 180) / 360;
            ("unit.h", format!("{}.{}", tenths / 10, tenths % 10))
        };
    text(language, key, &[("n", &number)])
}

struct Selection<'a> { section: &'a str, json: bool, limit: usize }

fn route<'a>(argv: &'a [String], env: session_store::Environment<'_>) -> Option<Selection<'a>> {
    let mut input = argv.iter().map(String::as_str);
    let mut args = Vec::new();
    let mut backend = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    while let Some(arg) = input.next() {
        let (key, value) = arg.split_once('=').map_or((arg, None), |(key, value)| (key, Some(value)));
        match key {
            "-h" | "--help" | "--" => return None,
            "--lang" => { value.or_else(|| input.next()).filter(|value| !value.starts_with('-'))?; }
            "--tool" => backend = Some(value.or_else(|| input.next())?.to_owned()),
            "--workers" => workers = Some(value.or_else(|| input.next())?.to_owned()),
            "--graph-policy" => graph = Some(value.or_else(|| input.next())?.to_owned()),
            "--section" | "--limit" => args.push((key, Some(value.or_else(|| input.next()).filter(|value| !value.starts_with('-'))?))),
            _ => args.push((key, value)),
        }
    }
    if args.first() == Some(&("build", None)) { args.remove(0); }
    let [("fleet", None), ("status", None), options @ ..] = args.as_slice() else { return None };
    if backend.is_some_and(|id| !session_store::rows(&BACKENDS["backends"]).iter().any(|entry| entry["id"] == id))
        || workers.is_some_and(|flag| !matches!(flag.as_str(), "" | "on" | "off"))
        || graph.is_some_and(|flag| !matches!(flag.as_str(), "fresh" | "current")) { return None; }
    let mut seen = BTreeSet::new();
    let mut section = None;
    let mut limit = 20;
    for (flag, value) in options {
        if !seen.insert(*flag) { return None; }
        match (*flag, *value) {
            ("--json" | "--detail", None) => {}
            ("--section", Some(name @ ("rates" | "broken" | "scheduler" | "health"))) => section = Some(name),
            ("--limit", Some(value)) if value.parse::<u64>().is_ok_and(|number| (1..=policy()["runs"]["maximumRows"].as_u64().unwrap_or_default()).contains(&number)) => limit = value.parse().ok()?,
            _ => return None,
        }
    }
    Some(Selection {section: section?, json: seen.contains("--json"), limit})
}

fn store_root(root: &Path, env: session_store::Environment<'_>) -> Option<PathBuf> {
    env("SEMIO_FLEET_STORE_ROOT").or_else(|| {
        let path = machine_state::path(root, [".cache", "f", "machine.json"], env);
        let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
        value.get("storeRoot")?.as_str().map(str::to_owned)
    }).filter(|value| !value.is_empty()).map(PathBuf::from)
}

fn output(selection: &Selection<'_>, root: &Path, language: &str, data: Option<(Value, String)>, error: Option<&str>, clock: u64) -> (String, String, i32) {
    let absent = data.is_none();
    let mut sections = BTreeMap::new();
    let mut display = String::new();
    if let Some((value, lines)) = data { sections.insert(selection.section, value); display = lines; }
    if selection.json {
        let selected = json!({"version":1,"view":"detail","atMs":clock,"workspace":root.to_string_lossy(),"sections":sections});
        display = serde_json::to_string_pretty(&selected).expect("fleet section selection") + "\n";
    }
    if let Some(reason) = error {
        let key = if absent { "error.absent" } else { "error.partial" };
        return (display, text(language, key, &[("section", selection.section), ("reason", reason)]) + "\n", i32::from(absent));
    }
    (display, String::new(), 0)
}

/// 🚦️ Dispatches native fleet detail sections without starting the build runtime.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let selection = route(argv, &env)?;
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let launcher = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &launcher).ok()?;
    let language = version::language(&protocol, session_store::rows(&launcher["languages"]), argv, &env, version::system_languages).ok()?;
    let workspace = root.to_path_buf();
    let store = move || store_root(&workspace, &env);
    let (data, error) = match selection.section {
        "rates" => {
            let (section, error) = rates::read(root, store, language);
            (section.map(|data| if selection.json {(data.value(), String::new())} else {(Value::Null, data.render(language))}), error)
        }
        "scheduler" => {
            super::scheduler::supports(root, &env)?;
            let snapshot = super::scheduler::read_snapshot(&env)?;
            let section = scheduler::project(&snapshot)?;
            let lines = if selection.json { String::new() } else { scheduler::render(&section, language)? };
            (Some((section, lines)), None)
        }
        "broken" => {
            let (section, error) = broken::read(store, language);
            (section.map(|data| {
                let lines = if selection.json {String::new()} else {broken::render(&data, language, selection.limit)};
                (data, lines)
            }), error)
        }
        "health" => {
            let duration = std::time::Duration::from_millis(policy()["readers"]["timeoutMilliseconds"].as_u64().expect("fleet deadline"));
            let (section, failure) = health::read(move || {
                let Some(store) = store() else { return Ok(None) };
                let result = store_gate::probe(&store);
                if result == "ok" { Ok(Some(store)) }
                else { Err(result) }
            }, duration, session_store::now);
            let error = failure.map(|error| match error {
                health::ReadFailure::Store(access) => store_gate::skip(access)[language].as_str().unwrap_or("?").to_owned(),
                health::ReadFailure::Incomplete => text(language, "error.timeout", &[("seconds", &duration.as_secs().to_string())]),
            });
            (section.map(|data| {
                let lines = if selection.json {String::new()} else {data.render(language, selection.limit)};
                (data.into(), lines)
            }), error)
        }
        _ => return None,
    };
    let (display, diagnostic, exit) = output(&selection, root, language, data, error.as_deref(), session_store::now());
    let _ = io::stdout().lock().write_all(display.as_bytes());
    let _ = io::stderr().lock().write_all(diagnostic.as_bytes());
    Some(exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worker_exact_origin_requires_a_valid_name() {
        let args = |values: &[&str]| values.iter().map(|value| std::ffi::OsString::from(*value)).collect::<Vec<_>>();
        assert_eq!(worker_options(&args(&["--origin-only"])), None);
        assert_eq!(worker_options(&args(&["--origin-only", "../other"])), None);
        assert_eq!(worker_options(&args(&["--details", "--origin-only", "worker-1"])), None);
        assert_eq!(worker_options(&args(&["--origin-only", "worker-1"])), Some((false, Some("worker-1".into()), true)));
        assert_eq!(worker_options(&args(&["--details", "worker-1"])), Some((true, Some("worker-1".into()), false)));
    }
    #[test]
    fn scheduler_section_selects_native_detail() {
        let args = ["fleet", "status", "--section=scheduler", "--json"].map(str::to_owned);
        let selected = route(&args, &|_| None).expect("native scheduler selection");
        assert_eq!(selected.section, "scheduler");
        assert!(selected.json);
    }
}
