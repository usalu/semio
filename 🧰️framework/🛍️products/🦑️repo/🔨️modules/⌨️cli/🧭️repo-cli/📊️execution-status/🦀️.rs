//! 📊️ Opens the configured transport only when the checkout can have execution observations.

use super::{entrypoint::build_operation_index, machine_state, owned_child, script_runtime, version};
use semio_framework_repo_profile as profile;
use semio_framework_repo_remote_execution_status as status;
use std::{io::{self, Write}, path::Path, process::Command, time::{Duration, Instant}};

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let mut at = build_operation_index(args)?;
    let build = (args[at] == "build").then_some(at);
    if build.is_some() { at += 1 + build_operation_index(&args[at + 1..])?; }
    if args[at] != "remote-execution" { return None; }
    let subcommand = at + 1 + build_operation_index(&args[at + 1..])?;
    if args[subcommand] != "status" { return None; }
    let global = |word: &str| matches!(word.split_once('=').map_or(word, |(flag, _)| flag),
        "--workers" | "--graph-policy" | "--tool" | "--service" | "--help" | "-h" | "--version");
    if args.iter().any(|word| global(word)) { return None; }
    let prefix = args[..subcommand].iter().enumerate().filter(|(index, _)| *index != at && Some(*index) != build)
        .map(|(_, word)| word.clone()).collect::<Vec<_>>();
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let result = status::Arguments::parse(&prefix, &args[subcommand + 1..]).and_then(|options| run(&root, &options, &env));
    Some(result.unwrap_or_else(|error| { eprintln!("{error}"); 2 }))
}

fn run(root: &Path, args: &status::Arguments, env: &impl Fn(&str) -> Option<String>) -> Result<i32, String> {
    let cancellation = script_runtime::observe_cancellation();
    let stopped = || cancellation.as_ref().is_some_and(|check|check());
    let facts = machine_state::path(root, [".cache", "f", "cache-facts.json"], env);
    let missing = std::fs::symlink_metadata(facts).is_err_and(|error|error.kind() == io::ErrorKind::NotFound);
    let observation = if status::local_only(args, missing, env) {
        profile::mark("remote-execution.status.local", None);
        None
    } else {
        let language = args.language.clone().or_else(|| env("SEMIO_LANGUAGE"));
        let mut completed = None;
        let command = transport(root, args, language.as_deref(), env, &mut completed);
        if stopped() { return Ok(130); }
        let Some(command) = command else {
            return completed.map_or_else(|| Err(status::observation_failed()), Ok);
        };
        let (bytes, timeout) = status::bounds();
        let mut heartbeat = Instant::now();
        let evidence = profile::phase("remote-execution.status.observe", None, || owned_child::capture_output_scoped(command, timeout, bytes, Some(&stopped), || {
            if heartbeat.elapsed() >= Duration::from_secs(1) {
                eprintln!("{}", status::progress(language.as_deref()));
                heartbeat = Instant::now();
            }
        }));
        if stopped() { return Ok(130); }
        let evidence = evidence.map_err(|_|status::observation_failed())?;
        if let Some(signal) = evidence.interruption { return Ok(128 + signal); }
        if evidence.exit != Some(0) || evidence.overflow { return Err(status::observation_failed()); }
        Some(evidence.stdout)
    };
    let output = profile::phase("remote-execution.status.report", None, || status::render(observation.as_deref(), args, env, &stopped));
    if stopped() { return Ok(130); }
    io::stdout().lock().write_all(output?.as_bytes()).map_err(|error|error.to_string())?;
    Ok(0)
}

fn transport(root: &Path, args: &status::Arguments, language: Option<&str>, env: version::Environment<'_>, completed: &mut Option<i32>) -> Option<Command> {
    let relative = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/📊️status/🟦️.ts";
    let helper = root.join(relative);
    if !script_runtime::namespace::allowed_path(&helper)
        || std::fs::canonicalize(&helper).ok()? != std::fs::canonicalize(root).ok()?.join(relative)
        || !std::fs::symlink_metadata(&helper).ok()?.is_file()
    {
        return None;
    }
    let registry = script_runtime::native_registry(root)?;
    if !script_runtime::runtime_environment_supported(&registry["cache"]) { return None; }
    let launch = &registry["runtimes"]["bun"]["launch"];
    let language: Vec<_> = language.map(|item| format!("--lang={item}")).into_iter().collect();
    let executable = script_runtime::runtime_executable(root, &registry, "bun", &language, env, completed)?;
    let launcher = std::env::current_exe().ok()?;
    let mut command = Command::new(&executable);
    for argument in launch["before"].as_array()? { command.arg(argument.as_str()?); }
    for (name, value) in launch["environment"].as_object()? { command.env(name, value.as_str()?); }
    command.arg(helper).args(args.join.iter()).current_dir(root).env_remove("SEMIO_REPO_PROFILE");
    command.env("PATH", script_runtime::path_with_runtime(executable.parent()?, launcher.parent()?, std::env::var_os("PATH").as_deref()));
    Some(command)
}
