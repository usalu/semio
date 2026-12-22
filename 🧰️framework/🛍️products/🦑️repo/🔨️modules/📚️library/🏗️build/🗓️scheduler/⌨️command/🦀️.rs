//! 🗓️ Reads the scheduler owner's status and renders its public command.

#[path = "../💾️store/🦀️.rs"]
mod store;
#[path = "../📸️snapshot/🦀️.rs"]
mod snapshot;
#[path = "../⏱️tick/🦀️.rs"]
mod tick;
use semio_framework_warden_pause as warden_pause;
#[path = "../🔒️writer/🦀️.rs"]
mod writer;

pub use writer::ticket::{run_ticket,run_merged_ticket};
pub use snapshot::say as ticket_message;
pub use store::directory as ticket_directory;

use semio_framework_agent_sessions as session_store;
use semio_framework_capacity_sampling::profile::memory;
use semio_framework_process_lease_status as lease_status;
use semio_framework_repo_cli_launcher_context::{self as version, store_gate};
use semio_framework_repo_fleet_status_readers::host_capacity;
use semio_framework_repo_run_record::Run;
use serde_json::Value;
use std::io::{self, Write};
use std::sync::LazyLock;

type Environment<'a> = version::Environment<'a>;
const LIBRARY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const SCHEMA_TEXT: &str = include_str!("../🧬️schema/🔣️.json");
const HOST_SCHEMA: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA_TEXT).expect("scheduler schema"));
static HOST: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(HOST_SCHEMA).expect("host capacity schema"));
static BUILD: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔣️policy.json")).expect("build policy"));
static SEALED: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🏛️sealed/🔣️.json")).expect("sealed door policy"));

pub fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
pub fn number(value: &Value) -> u64 { value.as_u64().unwrap_or_default() }
pub fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
pub fn store_protocol() -> &'static Value { &SCHEMA["definitions"]["StoreProtocol"]["const"] }

fn rank(priority: &str) -> i64 {
    let order = &HOST["definitions"]["Protocol"]["const"]["priorityOrder"];
    -order[priority].as_i64().unwrap_or_else(|| order.as_object().unwrap().values().filter_map(Value::as_i64).max().unwrap_or(0) + 1)
}

fn service_cost(reserve: u64, weight: u64) -> Option<u64> {
    let scaled = reserve.checked_mul(1000)?.checked_div(number(&policy()["referenceMegabytes"]))?;
    scaled.max(number(&policy()["minimumCostMilli"])).checked_mul(1000)?.checked_div(weight)
}

fn host_budget(total: u64) -> Option<u64> {
    let memory = &BUILD["hostCapacity"]["memory"];
    let share = total.checked_mul(memory["floorBasisPoints"].as_u64()?)? / 10_000;
    let floor = total.min(share.min(memory["floorMaximumMegabytes"].as_u64()?).max(memory["floorMinimumMegabytes"].as_u64()?));
    Some(total.saturating_sub(floor).max(1))
}

#[derive(Clone, Copy)]
enum Command<'a> {
    Status(bool),
    Cancel(&'a str),
    Prioritize(&'a str, &'a str),
}

fn arguments(args: &[String]) -> Option<Command<'_>> {
    let mut positional = Vec::new();
    let mut args = args.iter().map(String::as_str);
    while let Some(word) = args.next() {
        if word == "--language" { if !matches!(args.next(), Some("en" | "de")) { return None; } }
        else if matches!(word, "--language=en" | "--language=de") {}
        else { positional.push(word); }
    }
    match positional.as_slice() {
        ["scheduler", "status", options @ ..] if options.iter().all(|word| *word == "--json") => Some(Command::Status(!options.is_empty())),
        ["scheduler", "cancel", ticket] if !ticket.is_empty() && !ticket.starts_with('-') => Some(Command::Cancel(ticket)),
        ["scheduler", "prioritize", target, options @ ..] if !target.is_empty() => {
            let priority = match options {
                [] => "top",
                [option] => option.strip_prefix("--priority=")?,
                _ => return None,
            };
            if priority == "top" || policy()["priorityBands"].as_array()?.iter().any(|row| row == priority) {
                Some(Command::Prioritize(target, priority))
            } else { None }
        }
        _ => None,
    }
}

/// 📈️ Reads bounded host learning for the scheduler's policy-sized reservation.
pub fn learned_estimate(directory:&std::path::Path,class:&str,floor_megabytes:u64,cancelled:&dyn Fn()->bool)
    ->io::Result<semio_framework_repo_scheduler_ticket::estimates::JobEstimate>{
    use semio_framework_repo_scheduler_ticket::estimates;
    let (path,name,at)=(directory.to_owned(),class.to_owned(),session_store::now());
    let read=store_gate::read_observed(Some(cancelled),move||estimates::from_directory(&path,&name,floor_megabytes,at));
    if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
    read.unwrap_or_else(||estimates::from_history(class,floor_megabytes,None,at))
}

/// 📸️ Reads the host scheduler's public snapshot without opening its coordination path.
pub fn read_snapshot(env: Environment<'_>) -> Option<Value> {
    let directory = store::directory(env)?;
    let now = session_store::now();
    let pause_root = writer::pause_root(env);
    store_gate::read_bounded(move || {
        let mut state = store::load(&directory)?;
        writer::live_view(&directory, pause_root.as_deref(), &mut state, now)?;
        snapshot::project(&state, now, host_budget(memory()?.0 >> 20)?)
    })?
}

/// 🧭 Checks that the environment addressing the scheduler state is readable; the compiled contract is authoritative.
pub fn environment_supported() -> Option<()> {
    let host = &HOST["definitions"]["Protocol"]["const"];
    let variables = [text(&store_protocol()["directoryEnvironment"]), text(&SEALED["modeVariable"]), "HOME",
        "LOCALAPPDATA", "XDG_CACHE_HOME", "SEMIO_WORKSPACE_ROOT", "REPO_ROOT", text(&host["directoryEnvironment"]), text(&host["totalEnvironment"])];
    if variables.iter().any(|name| std::env::var_os(name).is_some_and(|value| value.to_str().is_none())) { return None; }
    Some(())
}

/// 🧭 Checks the environment and mode that address the live scheduler state; the compiled schema is authoritative and the records read are validated against it.
pub fn serves_status(env: Environment<'_>) -> Option<()> {
    environment_supported()?;
    let mode = env(text(&SEALED["modeVariable"])).filter(|value| !value.is_empty()).unwrap_or_else(|| text(&SEALED["defaultMode"]).to_owned());
    mode.eq_ignore_ascii_case("live").then_some(())
}

/// 🧭 Checks, before a write, that the live scheduler policy of the source tree equals the compiled one.
pub fn supports(root: &std::path::Path, env: Environment<'_>) -> Option<()> {
    serves_status(env)?;
    let authored = std::fs::read(root.join(LIBRARY).join("🗓️scheduler/🧬️schema/🔣️.json")).ok()?;
    if authored != SCHEMA_TEXT.as_bytes() { return None; }
    let authored_host: Value = serde_json::from_slice(&std::fs::read(root.join("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json")).ok()?).ok()?;
    let authored_build: Value = serde_json::from_slice(&std::fs::read(root.join(LIBRARY).join("🔣️policy.json")).ok()?).ok()?;
    if authored_host["definitions"]["Protocol"] != HOST["definitions"]["Protocol"] || authored_build["hostCapacity"] != BUILD["hostCapacity"] { return None; }
    Some(())
}

/// 🪢 Confirms the enclosing job still belongs to a running ancestor in the shared scheduler.
pub fn inherited_runner(env:Environment<'_>, id:&str)->Option<()> {
    let state=store::load(&store::directory(env)?)?;
    let job=state["jobs"].get(id)?;
    let runner=job["runner"].as_str()?;
    let ticket=job["tickets"].get(runner)?;
    if job["status"]!="running" || job["stopping"]==true || ticket["state"]!="live" || state["ticketJob"][runner]!=id { return None; }
    let process=&ticket["process"];
    let pid=process["pid"].as_u64()?;
    semio_framework_process_identity::observe_ancestor(pid)?;
    matches!(writer::queue::ticket_owner(&Default::default(),process),tick::Owner::Alive|tick::Owner::Stopped).then_some(())
}

/// 📋️ Runs a snapshot read or an admitted scheduler control command.
pub fn try_run(args: &[String]) -> Option<i32> {
    let command = arguments(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    if matches!(command, Command::Status(_)) { serves_status(&env)?; } else { supports(root, &env)?; }
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let record = || Run::start(root, args, &env);
    if let Command::Status(json) = command {
        let Some(snapshot) = read_snapshot(&env) else {
            let writer = store::directory(&env).and_then(|directory| store::incompatible_writer(&directory))?;
            let values = [("writer", writer), ("supported", number(&store_protocol()["recordVersion"]).to_string())];
            return Some(output(record(), 1, vec![snapshot::say(language, "incompatibleWriter", &values)], true));
        };
        let lines = if json { vec![serde_json::to_string_pretty(&snapshot).ok()?] } else { snapshot::format(&snapshot, language)? };
        return Some(output(record(), 0, lines, false));
    }
    let warden_path = root.join("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json");
    let warden = lease_status::snapshot::document(&warden_path)?;
    if warden != *host_capacity::WARDEN { return None; }
    let directory = store::directory(&env)?;
    let capacity = match command {
        Command::Prioritize(..) => Some(writer::priority::Plan::prepare(&env)?),
        _ => None,
    };
    let cancelled = version::observe_cancellation()?;
    let check = || if cancelled() { Err(io::Error::from(io::ErrorKind::Interrupted)) } else { Ok(()) };
    let record = record();
    let waiting = |key: &str, values: &Value| {
        let values: Vec<(&str, String)> = ["pid", "operation", "command", "seconds", "position"].into_iter()
            .map(|name| (name, values[name].as_str().map_or_else(|| values[name].to_string(), str::to_owned))).collect();
        eprintln!("{}", snapshot::say(language, key, &values));
    };
    let result = match command {
        Command::Cancel(ticket) => writer::transact(&directory, &env, "cancel", check, waiting,
            |state, events, at| writer::cancel(state, events, at, ticket).ok_or_else(|| writer::refuse("eventRejected")), |_| Ok(())).map(|found| {
            let key = if found { "cancelled" } else { "cancelUnknown" };
            (i32::from(!found), vec![snapshot::say(language, key, &[("ticket", ticket.into())])])
        }),
        Command::Prioritize(target, priority) => writer::transact(&directory, &env, "prioritize", check, waiting,
            |state, events, at| writer::prioritize(state, events, at, target, priority).map(|job| (job, false)).ok_or_else(|| writer::refuse("priorityRejected")),
            |(job, waiter)| {
                *waiter = capacity.as_ref().unwrap().update(target, priority == "top", job.as_deref(), check)?;
                Ok(())
            }).map(|(job, waiter)| {
                let values = [("target", target.into()), ("priority", priority.into())];
                let mut lines = Vec::new();
                if job.is_some() { lines.push(snapshot::say(language, "prioritized", &values)); }
                if waiter { lines.push(snapshot::say(language, "prioritizedWaiter", &values)); }
                if lines.is_empty() { lines.push(snapshot::say(language, "prioritizeUnknown", &values)); }
                (i32::from(job.is_none() && !waiter), lines)
            }),
        Command::Status(_) => unreachable!(),
    };
    let code = match result {
        Ok((code, lines)) => output(record, code, lines, false),
        Err(error) if error.kind() == io::ErrorKind::Interrupted => output(record, 130, Vec::new(), false),
        Err(error) if error.get_ref().is_some_and(|inner| inner.is::<writer::queue::Silent>()) => {
            let silent = error.get_ref().and_then(|inner| inner.downcast_ref::<writer::queue::Silent>()).map(|silent| &silent.values).unwrap();
            let values: Vec<(&str, String)> = ["pid", "operation", "command", "seconds"].into_iter()
                .map(|name| (name, silent[name].as_str().map_or_else(|| silent[name].to_string(), str::to_owned))).collect();
            output(record, 1, vec![snapshot::say(language, "lockHolderSilent", &values)], true)
        }
        Err(error) => output(record, 1, vec![snapshot::say(language, "error.writer", &[("reason", error.to_string())])], true),
    };
    Some(code)
}

fn output(mut record: Option<Run>, mut code: i32, lines: Vec<String>, errors: bool) -> i32 {
    let mut out: Box<dyn Write> = if errors { Box::new(io::stderr().lock()) } else { Box::new(io::stdout().lock()) };
    for line in lines {
        let line = format!("{line}\n");
        if let Some(record) = &mut record { record.copy(line.as_bytes()); }
        if out.write_all(line.as_bytes()).is_err() { code = 1; break; }
    }
    if let Some(record) = record { record.finish(code); }
    code
}

/// 🔬️ The scheduler internals the companion scheduler tests exercise.
#[doc(hidden)]
pub mod seam {
    pub mod ticket {
        pub use super::super::writer::ticket::{run_ticket,run_merged_ticket};
        pub use semio_framework_repo_scheduler_ticket::{Action,Completion,Exit,MergedWorkDone,Notice,PartExit,Position,Progress,Reply,TicketPorts,TicketRequest,WorkDone};
    }
    pub use super::{number, policy, store_protocol, text};
    pub mod store { pub use super::super::store::{apply,incompatible_writer,load}; }
    pub mod snapshot { pub use super::super::snapshot::{format, project, say, ticket_position}; }
    pub mod tick { pub use super::super::tick::{apply, due, Owner}; }
    pub mod queue { pub use super::super::writer::queue::{decide, now_ms, own_start, owner_alive, plan_queue, queued_ticket_owners, ticket_owner, Entry, Holder}; }
}
