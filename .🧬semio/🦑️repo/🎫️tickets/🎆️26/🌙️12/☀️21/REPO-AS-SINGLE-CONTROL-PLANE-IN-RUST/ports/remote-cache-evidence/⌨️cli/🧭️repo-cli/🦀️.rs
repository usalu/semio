//! 🧭️ The `repo_cli` facade: mounts the declared command tree and the process entry, and re-exports the entry points the binaries and the
//! language-agnostic test adapters use. The event stream, the command framework, the tree source, the verbs and the MCP repository are
//! producer crates this crate depends on.

//#region 🧭️RepoCli

use semio_framework_runtime_language as language;

use semio_framework_repo_cli_command_tree as command_tree;

fn root_command() -> command_tree::Command { command_tree::root(entrypoint::domain_mcp) }


//#region 🚦️Verbs
/// 🚦️ One handler per verb, each a thin front for its domain owner.
pub use semio_framework_repo_cli_verbs as verbs;
//#endregion 🚦️Verbs

#[path = "🚀️run-and-projection/🦀️.rs"]
mod run_and_projection;
pub use run_and_projection::{command_paths, export_records_json, graphql_roundtrip_json, hook_verb_dispatch_json, mcp_conversation, projection, render_stream_json, run, run_selected, test_verb_lines_json, usage};

//#endregion 🧭️RepoCli

#[path = "🚪️entrypoint/🦀️.rs"]
pub mod entrypoint;

#[path = "../../📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🚪️worker/🦀️.rs"]
pub mod test_file_go;
use semio_framework_repo_test_runner::cargo_execution as test_file_cargo;

pub fn run_test_file_cargo(arguments: &[std::ffi::OsString]) -> Option<i32> {
    if !test_file_cargo::selects(arguments) { return None; }
    let Some(cancelled) = script_runtime::observe_cancellation() else { return Some(2); };
    Some(test_file_cargo::run(|root| version::paired_root(root).ok().flatten() == Some(root),
        &cancelled, semio_framework_process_owned_child::relay_observed))
}

#[path = "📖️help/🦀️.rs"]
pub mod help;

#[path = "../../📚️library/🏗️build/🗂️queries/🦀️.rs"]
pub mod build_queries;

#[path = "../../📚️library/🏗️build/🧭️selection/👁️watch/🦀️.rs"]
mod watch_request;

#[path = "../../📚️library/🏗️build/🧭️selection/🏃️run-many/🚪️entry/🦀️.rs"]
mod run_many_request;

#[path = "../../📚️library/🏗️build/⌨️command/📦️dependencies/🦀️.rs"]
mod dependency_request;

#[path = "../../📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs"]
mod cargo_request;

pub use semio_framework_repo_compiler_ingress as compiler_ingress;


/// 🎟️ Whether this process is the compiler wrapper of a native Cargo session: the marker is set and the first operand is a compiler program.
#[cfg(unix)]
pub fn compiler_wrapper(args: &[std::ffi::OsString]) -> bool {
    let index = if args.get(1).is_some_and(|argument| semio_framework_repo_compiler_scheduler::scheduler::is_owned_compiler_selector(argument)) { 2 } else { 1 };
    std::env::var_os("SEMIO_CARGO_WRAPPER").is_some_and(|value| value == "1")
        && args.get(index).and_then(|program| std::path::Path::new(program).file_stem()).is_some_and(|name| name == "rustc" || name == "clippy-driver")
}

/// 🎟️ Runs the compiler wrapper; its exit status is the compiler's.
#[cfg(unix)]
pub fn run_compiler_wrapper() -> std::process::ExitCode { semio_framework_repo_compiler_scheduler::scheduler::main() }

/// 📡️ Runs a private graph worker with the native child cancellation observer.
pub fn graph_projection_worker(args: &[std::ffi::OsString]) -> Option<i32> {
    let observe = script_runtime::observe_cancellation();
    semio_framework_repo_library_build_graph::worker::try_run(args, &|| observe.as_ref().is_some_and(|check| check()))
}

/// 🩺️ Handles the private worker before public CLI parsing or profiling.
pub fn preflight_worker(args: &[std::ffi::OsString]) -> Option<i32> {
    if !semio_framework_repo_preflight::worker::matches(args) { return None; }
    let observe = script_runtime::observe_cancellation();
    semio_framework_repo_preflight::worker::try_run(args, &|| observe.as_ref().is_some_and(|check| check()))
}

/// 📋️ Refuses invalid public preflight operands before a kernel or tool scope is acquired.
pub mod preflight {
    pub fn try_run(args: &[String]) -> Option<i32> {
        use super::version::{self, build_operation_index};
        if !semio_framework_repo_preflight::rejects_launcher_arguments(args, build_operation_index)? { return None; }
        let notice = semio_framework_repo_preflight::arguments_diagnostic();
        let env=|name:&str|std::env::var(name).ok();
        let language = (|| {
            let start=version::start_directory(&env).ok()?;
            let root=version::paired_root(&start).ok()??;
            let registry=version::registry(root).ok()?;
            let protocol=version::language_protocol(root,&registry).ok()?;
            version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok().map(str::to_owned)
        })();
        match language.as_deref() {
            Some("en") => eprintln!("{}",notice.en),
            Some("de") => eprintln!("{}",notice.de),
            _ => eprintln!("{} / {}",notice.en,notice.de),
        }
        Some(2)
    }
}

pub use semio_framework_repo_source_materialization as source_materialization;

#[path = "../../📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🦀️.rs"]
pub mod unit_plan;
pub use semio_framework_repo_library_build_unit_planner::source_inventory as unit_source_inventory;

pub use semio_framework_repo_source_inventory as snapshot_inventory;

pub use semio_framework_repo_limits_inventory as limits_inventory;

pub use semio_framework_repo_source_inventory::source_digests;

pub use semio_framework_repo_limits_command as limits;

#[path = "../../📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/⌨️command/🦀️.rs"]
pub mod latency;

#[path = "../../📚️library/🏗️build/📏️incremental/🏎️bench/📊️compare/⌨️command/🦀️.rs"]
mod bench_compare;

/// 🛰️ The ensure step of the fleet mesh: starts the enrolment of this account from the newest verified store snapshot when it has no mesh.
///
/// @see ../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/🦀️.rs
pub use semio_framework_repo_cli_mesh_ensure as mesh_ensure;

pub use semio_framework_repo_cli_launcher_context as version;
pub use semio_framework_repo_cli_build_request as build_request;
use version::store_gate;

#[path = "🧰️tools/🦀️.rs"]
pub mod tools;

use semio_framework_repo_tool_process as owned_child;

/// 🛑️ Observes terminal cancellation in the internal graph verification reader.
/// 🛫 Queues `repo run repo-mcp:install` in the machine-wide flight whoever starts it (launcher, bootstrap, sidecar, MCP, session hook, person); `None` for every other command line.
pub fn install_flight(args: &[String]) -> Option<i32> {
    build_request::reinstall::publish_argv(args);
    build_request::reinstall::guard(version::command_words(args), args, script_runtime::observe_cancellation)
}

pub fn observe_cache_verification_cancellation() -> Option<impl Fn() -> bool+Sync> { script_runtime::observe_cancellation() }

/// 📣️ Writes diagnostic bytes straight to the terminal of this process.
pub(crate) fn write_terminal_diagnostic_raw(bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut terminal = std::io::stderr().lock();
    terminal.write_all(bytes)?;
    terminal.flush()
}

/// 📣️ Writes one diagnostic line to the terminal of this process.
pub(crate) fn write_terminal_diagnostic(line: &str) {
    let _ = write_terminal_diagnostic_raw(format!("{line}\n").as_bytes());
}

#[path = "🧾️run-record/🦀️.rs"]
mod run_record_command;

pub use semio_framework_repo_run_record::adopt_launch_channel;

#[path = "🏃️script-runtime/🦀️.rs"]
pub mod script_runtime;

use semio_framework_agent_sessions as session_store;

use semio_framework_repo_run_record as run_record;

use semio_framework_capacity_sampling::profile as host_profile;

use semio_framework_repo_fleet_status_readers::host_capacity;

pub use semio_framework_repo_capacity_command as capacity_observation;

pub use semio_framework_repo_cli_session_command as session;

#[path = "../../📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command/🦀️.rs"]
mod cache_status;

pub use semio_framework_repo_land_status_command as land_status;

pub use semio_framework_repo_land_stage_command as land_stage;

#[path = "../../📚️library/🏗️build/🩺️doctor/⌨️command/🦀️.rs"]
pub mod doctor;

use semio_framework_repo_claim_command as claim;

use semio_framework_repo_prelaunch as prelaunch;

pub use semio_framework_repo_cli_graph_reset as graph_reset;

pub use semio_framework_repo_installation as installation;

#[path = "../../📚️library/🏗️build/🏡️resident/🚪️client/🦀️.rs"]
pub mod resident;

pub use semio_framework_repo_rust_change_command as rust_change;

use semio_framework_repo_scheduler_command as scheduler;

#[path = "../../📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs"]
pub mod fleet;

pub use semio_framework_repo_cli_serve_command as serve_status;

pub use semio_framework_process_lease_status as lease_status;

pub use semio_framework_repo_cli_leases_command as leases;

use semio_framework_repo_typecheck_command as typecheck;

#[path = "../../📚️library/🎛️commands/🧬️schema/🔏️atomic-write/🦀️.rs"]
mod atomic_write;

use semio_framework_repo_cli_test_rust_command as test_rust;

mod test_file_plan {
    use std::io::Write;
    use super::{script_runtime,version};
    use semio_framework_repo_test_runner::direct_test_file::{self,Outcome};

    pub(super) fn try_run(args:&[String])->Option<i32>{
        let env=|name:&str|std::env::var(name).ok();
        let empty_run = env("SEMIO_SOURCE_SNAPSHOT_MODE").as_deref() == Some("off");
        if !direct_test_file::eligible(args, empty_run){return None;}
        if env("SEMIO_BUILD_WORKERS").is_some_and(|value| !matches!(value.as_str(), "" | "on" | "off")) { return None; }
        if ["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_SOURCE_SNAPSHOT_FRESH"]
            .iter().any(|name|env(name).is_some_and(|value|!value.is_empty()))
            || std::env::var_os("SEMIO_SNAPSHOT_TERMINAL_REQUEST").is_some()
            || env("SEMIO_SOURCE_SNAPSHOT_MODE").is_some_and(|mode|mode!="off"){return None;}
        let root=version::paired_root(&version::start_directory(&env).ok()?).ok()??.canonicalize().ok()?;
        let registry=version::registry(&root).ok()?;
        let protocol=version::language_protocol(&root,&registry).ok()?;
        let lang=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
        let cancelled = script_runtime::observe_cancellation()?;
        let (output, notices, deliver, status) = match direct_test_file::direct_plan(&root, &std::env::current_dir().ok()?, args, lang, &cancelled)? {
            Outcome::Output(output) => (output, Vec::new(), false, 0),
            Outcome::Affected { output, notices } => (output, notices, false, 0),
            Outcome::EmptyRun { output, notices, json } => (output, notices, json, 0),
            Outcome::RefusedPlan { output, notices } => (output, notices, false, 2),
            Outcome::Refused(message) => { eprintln!("{message}"); return Some(2); }
            Outcome::Cancelled => return Some(130),
        };
        let channel = deliver.then(|| std::env::var_os("SEMIO_TEST_FILE_RESULT")).flatten().filter(|value| !value.is_empty());
        if let Some(destination) = &channel {
            let path = std::path::Path::new(destination);
            if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).ok()?;
            }
            if !super::atomic_write::write_text_atomic(path, &output, &cancelled).ok()? { return Some(130); }
        }
        let mut diagnostics = std::io::stderr().lock();
        for line in notices { if writeln!(diagnostics, "{line}").is_err() { return Some(1); } }
        if channel.is_none() && writeln!(std::io::stdout().lock(), "{output}").is_err() { return Some(1); }
        Some(status)
    }
}


#[path = "📊️execution-status/🦀️.rs"]
mod remote_execution_status;

/// 🧾️ Binds the native evidence list; whatever it cannot answer from the local fleet facts stays with the TypeScript command.
mod remote_cache_evidence {
    use super::{script_runtime, version::{self, build_operation_index}};
    use semio_framework_repo_remote_cache_evidence::{self as evidence, Outcome, Request};
    use std::io::{self, Write};

    pub(super) fn try_run(args: &[String]) -> Option<i32> {
        let mut at = build_operation_index(args)?;
        let build = (args[at] == "build").then_some(at);
        if build.is_some() { at += 1 + build_operation_index(&args[at + 1..])?; }
        if args[at] != "remote-cache" { return None; }
        let subcommand = at + 1 + build_operation_index(&args[at + 1..])?;
        if args[subcommand] != "evidence" { return None; }
        let words: Vec<String> = args.iter().enumerate().filter(|(index, _)| ![Some(at), Some(subcommand), build].contains(&Some(*index))).map(|(_, word)| word.clone()).collect();
        let request = Request::parse(&words)?;
        let env = |name: &str| std::env::var(name).ok();
        let root = version::paired_root(&version::start_directory(&env).ok()?).ok()??;
        let cancellation = script_runtime::observe_cancellation();
        let cancelled = || cancellation.as_ref().is_some_and(|check| check());
        match evidence::list(root, std::env::vars().collect(), &request, &cancelled, &mut |line| eprintln!("{line}")) {
            Outcome::Document(document) => Some(if io::stdout().lock().write_all(document.as_bytes()).is_ok() { 0 } else { 1 }),
            Outcome::Cancelled => Some(130),
            Outcome::Undecided => None,
        }
    }
}

/// 📊️ Binds native remote-cache presentation to the scoped credentialed observation process.
mod remote_cache_status {
    use super::{owned_child, script_runtime, version::{self, build_operation_index}};
    use semio_framework_repo_remote_cache_status as status;
    use semio_framework_repo_profile as profile;
    use std::{io::{self, Write}, process::Command, time::{Duration, Instant}};

    pub(super) fn try_run(args: &[String]) -> Option<i32> {
        let mut at=build_operation_index(args)?;
        let build=(args[at]=="build").then_some(at);
        if build.is_some() { at+=1+build_operation_index(&args[at+1..])?; }
        if args[at]!="remote-cache" { return None; }
        let subcommand=at+1+build_operation_index(&args[at+1..])?;
        if args[subcommand]!="status" { return None; }
        let prefix:Vec<_>=args[..subcommand].iter().enumerate().filter(|(index,_)|*index!=at&&Some(*index)!=build).map(|(_,word)|word.clone()).collect();
        let env=|name:&str|std::env::var(name).ok();
        let start=version::start_directory(&env).ok()?;
        let root=version::paired_root(&start).ok()??;
        let helper=root.join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/📊️status/🟦️.ts");
        let result=status::arguments(&prefix,&args[subcommand+1..],env).and_then(|options|run(root,&helper,args,options));
        Some(result.unwrap_or_else(|error| { eprintln!("{error}");2 }))
    }

    fn run(root: &std::path::Path, helper: &std::path::Path, argv: &[String], args: status::Arguments) -> Result<i32, String> {
        let cancellation=script_runtime::observe_cancellation();
        let stopped=||cancellation.as_ref().is_some_and(|check|check());
        let language=(|| {
            let env=|name:&str|std::env::var(name).ok();
            let registry=version::registry(root).ok()?;
            let protocol=version::language_protocol(root,&registry).ok()?;
            version::language(&protocol,registry["languages"].as_array()?,argv,&env,Vec::new).ok().map(str::to_owned)
        })();
        let mut last=Instant::now();
        profile::mark("remote-cache.scan",None);
        let store=match status::scan(root,&args,|| {
            if stopped() { return Err(io::ErrorKind::Interrupted.into()); }
            if last.elapsed()>=Duration::from_secs(1) { eprintln!("{}",status::progress(false,language.as_deref()));profile::mark("remote-cache.scan.progress",None);last=Instant::now(); }
            Ok(())
        }) {
            Ok(store)=>store,
            Err(error) if error.kind()==io::ErrorKind::Interrupted=>return Ok(130),
            Err(error)=>return Err(format!("Local remote-cache scan failed / Lokale Remote-Cache-Prüfung fehlgeschlagen: {error}")),
        };
        let local=|name:&str|machine_state::path(root,[".cache","f",name],&|key|std::env::var(key).ok());
        let build=helper.ancestors().nth(3).expect("remote-cache helper within build");
        if status::local_only(&build.join("🔣️policy.json"),[&local("machine.json"),&local("cache-facts.json")],|name|std::env::var_os(name)) {
            profile::mark("remote-cache.local-only",None);
            return output(status::render(&status::unconfigured_report(store),&args,language.as_deref())?);
        }
        if !std::fs::symlink_metadata(helper).is_ok_and(|metadata|metadata.is_file()) {
            return Err("Remote-cache observation helper is unavailable / Das Hilfsprogramm zur Remote-Cache-Beobachtung ist nicht verfügbar".into());
        }
        let mut command=Command::new(std::env::current_exe().map_err(|error|error.to_string())?);
        command.arg("--repo").arg(root).arg(helper).current_dir(root).env_remove("SEMIO_REPO_PROFILE");
        profile::mark("remote-cache.observe",None);
        let (bytes,timeout)=status::observation_bounds();
        let mut heartbeat=Instant::now();
        let evidence=profile::phase("remote-cache.observe.wait",None,||owned_child::capture_output_scoped(command,timeout,bytes,Some(&stopped),|| {
            if heartbeat.elapsed()>=Duration::from_secs(1) { eprintln!("{}",status::progress(true,language.as_deref()));profile::mark("remote-cache.observe.progress",None);heartbeat=Instant::now(); }
        }));
        if stopped() { return Ok(130); }
        let evidence=evidence.map_err(|_|"Remote-cache observation failed / Remote-Cache-Beobachtung fehlgeschlagen")?;
        if let Some(signal)=evidence.interruption { return Ok(128+signal); }
        if evidence.exit!=Some(0) || evidence.overflow { return Err("Remote-cache observation failed / Remote-Cache-Beobachtung fehlgeschlagen".into()); }
        let document=profile::phase("remote-cache.report",None,||status::report(&evidence.stdout,store,&stopped));
        if stopped() { return Ok(130); }
        let document=document.map_err(|_|"Invalid remote-cache observation / Ungültige Remote-Cache-Beobachtung")?;
        output(status::render(&document,&args,language.as_deref())?)
    }

    fn output(text:String)->Result<i32,String>{
        io::stdout().lock().write_all(text.as_bytes()).map_err(|error|error.to_string())?;
        Ok(0)
    }
}
