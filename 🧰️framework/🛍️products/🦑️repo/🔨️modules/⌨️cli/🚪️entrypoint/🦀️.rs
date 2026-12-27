//! 🚀️ The unified repository command entrypoint.
use semio_framework_repo_cli::repo_cli::{self, entrypoint};
use semio_framework_repo_profile as profile;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;


#[path = "../../📚️library/🏗️build/🌐️remote-cache/🛜️store-reach/🦀️.rs"]
mod store_reach;

/// 🛜️ Whether the store the checkout names is a network mount whose server does not answer; then says so and gives this process and its children a store root that fails at once.
/// @see ../../📚️library/🏗️build/🌐️remote-cache/🛜️store-reach/🦀️.rs
fn store_unreachable(root: &std::path::Path) -> bool {
    let Some(store) = std::fs::read(root.join(".cache").join("f").join("machine.json")).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok()).and_then(|machine| machine["storeRoot"].as_str().map(str::to_owned)) else { return false };
    let Some(line) = store_reach::refusal(&store, std::env::var("SEMIO_LANGUAGE").ok().as_deref()) else { return false };
    eprintln!("{line}");
    std::env::set_var("SEMIO_FLEET_STORE_ROOT", store_reach::UNREACHABLE_ROOT);
    true
}

fn main() -> std::process::ExitCode {
    if semio_framework_repo_cli_mesh_ensure::run_helper() { return std::process::ExitCode::SUCCESS; }
    semio_framework_repo_cli::open_files::raise();
    let process: Vec<OsString> = std::env::args_os().collect();
    #[cfg(unix)]
    if repo_cli::compiler_wrapper(&process) { return repo_cli::run_compiler_wrapper(); }
    if let Some(code) = repo_cli::compiler_ingress::try_run(process.get(1).map(OsString::as_os_str)) {
        return std::process::ExitCode::from(code as u8);
    }
    repository(process);
    std::process::ExitCode::SUCCESS
}

fn repository(mut original: Vec<OsString>) {
    let profile_mode = profile::initialize();
    let executable = finish_installation(std::env::current_exe());
    let _generation = finish_installation(repo_cli::installation::hold_running_generation(&executable));
    let _dispatch = profile::enter("cli.dispatch",None);
    profile::phase("boot.arguments", None, || drop(original.drain(..original.len().min(1))));
    match profile::phase("boot.installation", None, || repo_cli::installation::dispatch_installed(&executable)) {
        Ok(Some(path)) => {
            profile::discard();
            if let Some(code) = front(&original, executable) { finish(code); }
            finish(handoff(Some(path), &original, None));
        }
        Ok(None) => {}
        Err(error) => finish_installation(Err(error)),
    }
    if entrypoint::may_select_private_worker(original.first().map(OsString::as_os_str)) {
        dispatch_private_worker(&original);
    }
    if let Err(error) = profile_mode { refusal(&error); }
    if let Some(result) = repo_cli::installation::publish_invocation(&original) {
        finish_installation(result);
        finish(0);
    }
    entrypoint::order_repository_prefix(&mut original).unwrap_or_else(|error| refusal(error));
    let (selected, arguments) = entrypoint::repository_prefix(&original).unwrap_or_else(|error| refusal(error));
    let root = selected.map(|path| {
        let cwd = std::env::current_dir().unwrap_or_else(|error| refusal(&error.to_string()));
        semio_framework_repo_workspace::select_repo_root(&cwd, Some(path)).unwrap_or_else(|error| refusal(&error))
    });
    if let Some(root) = &root {
        repo_cli::version::bind_repository(root);
        std::env::set_var("SEMIO_WORKSPACE_ROOT", root);
    }
    let argv: Vec<String> = arguments.iter().map(|value| value.to_string_lossy().into_owned()).collect();
    if entrypoint::legacy_cache_lease_v1(&argv) {
        eprintln!("The cache gc --lease route is not supported. / Der Pfad cache gc --lease wird nicht unterstützt.");
        finish(2);
    }
    let unicode_root = root.as_ref().is_none_or(|path| path.to_str().is_some());
    let fast = profile::phase("selection.fast",None,|| {
        unicode_root.then(|| repo_cli::version::show_fast_version(&argv)).flatten().map(|code|(code,"version"))
            .or_else(|| repo_cli::help::show_fast_help(&argv).map(|code|(code,"help")))
    });
    if let Some((code,owner)) = fast {
        profile::mark("cli.fast.served",Some(owner));
        finish(code);
    }
    let gated = semio_framework_repo_consent_door::gate_root(root.clone(), || std::env::current_dir().ok().and_then(|cwd| semio_framework_repo_workspace::select_repo_root(&cwd, None).ok()));
    if let Some(fault) = gated.as_ref().and_then(|root| semio_framework_repo_consent_door::gate(root, "cli")) {
        eprintln!("{}", fault.line());
        finish(4);
    }
    let unicode_prefix = arguments.iter().take_while(|value| value.to_str().is_some()).count();
    let unicode = unicode_prefix == arguments.len();
    if unicode {
        if let Some(code) = entrypoint::run_native_verify(&argv, gated.as_deref()) { finish(code); }
    }
    let local_query = unicode && unicode_root && entrypoint::is_local_native_query(&argv);
    if local_query {
        if let Some(code) = entrypoint::run_native_build(&argv) { finish(code); }
    }
    let early_task_plan = (unicode && unicode_root && !local_query).then(|| repo_cli::script_runtime::early_task_plan(&argv)).flatten();
    let store_unreachable = !local_query && gated.as_ref().is_some_and(|root| store_unreachable(root));
    let ensure_mesh = || if let Some(root) = gated.as_ref().filter(|_| !store_unreachable) { let _ = profile::phase("mesh.ensure",None,|| semio_framework_repo_cli_mesh_ensure::ensure(root)); };
    let mesh_deferred = early_task_plan.is_some();
    if !mesh_deferred { ensure_mesh(); }
    if unicode {
        if let Some(code) = repo_cli::install_flight(&argv) { finish(code); }
    }
    if unicode && unicode_root && !local_query {
        if let Some(code) = entrypoint::run_native_build(&argv) {
            finish(code);
        }
    }
    let mut plan = profile::phase("selection.entrypoint",None,||entrypoint::plan_native_entrypoint(&argv));
    if matches!(plan.kind, "mcp" | "dashboard") {
        let (language, arguments) = entrypoint::port_arguments(&plan.arguments).unwrap_or_else(|error| refusal(&error));
        if let Some(language) = language { std::env::set_var("SEMIO_LANGUAGE", language); }
        plan.arguments = arguments;
    }
    let language_prefix = if matches!(plan.kind, "workspace" | "script") {
        let (width, language) = entrypoint::workspace_language_prefix(&plan.arguments).unwrap_or_else(|error| refusal(&error));
        if let Some(language) = language { std::env::set_var("SEMIO_LANGUAGE", language); }
        if width > unicode_prefix { refusal("Invalid language encoding / Ungültige Sprachkodierung"); }
        plan.arguments.drain(..width);
        width
    } else { 0 };
    if plan.kind == "build" && arguments.iter().take_while(|word| *word != "--").any(|word| {
        word == "--service" || word.as_encoded_bytes().starts_with(b"--service=")
    }) {
        refusal("Unknown build option --service. / Unbekannte Build-Option --service.");
    }
    let rewritten_build = unicode && plan.kind == "build" && plan.arguments != argv;
    if rewritten_build && unicode_root {
        if let Some(code) = entrypoint::run_native_build(&plan.arguments) {
            finish(code);
        }
    }
    let repository = &original[..original.len() - arguments.len()];
    let normalized = if rewritten_build {
        Some(repository.iter().cloned().chain(plan.arguments.iter().map(OsString::from)).collect::<Vec<_>>())
    } else if language_prefix > 0 {
        Some(repository.iter().chain(&arguments[language_prefix..]).cloned().collect())
    } else { None };
    let handoff_args = normalized.as_deref().unwrap_or(&original);
    let runtime_args = unicode_root.then(|| plan.runtime_arguments(&arguments[language_prefix..], unicode_prefix - language_prefix)).flatten();
    let code = match (plan.kind, runtime_args) {
        ("build" | "script" | "workspace", Some(runtime)) => {
            let mut binding = None;
            repo_cli::script_runtime::try_run(plan.kind, runtime, &mut binding, early_task_plan.filter(|_| !rewritten_build), || if mesh_deferred { ensure_mesh() })
                .unwrap_or_else(|| handoff(bootstrap_launcher(), handoff_args, binding.as_ref()))
        }
        ("build" | "script" | "workspace", None) => {
            let binding = if unicode_root {
                repo_cli::script_runtime::verify_handoff().unwrap_or_else(|error| refusal(&error))
            } else { None };
            handoff(bootstrap_launcher(), handoff_args, binding.as_ref())
        }
        _ if !unicode => {
            eprintln!("This command needs Unicode arguments. / Dieser Befehl benötigt Unicode-Argumente.");
            2
        }
        ("mcp", _) if plan.arguments.iter().any(|arg| matches!(arg.as_str(), "-h" | "--help")) => repo_cli::run_selected(&argv, root.as_deref()),
        ("mcp", _) => match entrypoint::serve_native_mcp(&plan.arguments, root.as_deref()) {
            Ok(()) => 0,
            Err(error) => { eprintln!("{error}"); 1 }
        },
        ("dashboard", _) => { repo_cli::fleet::install_ports(); semio_framework_repo_dashboard::run_selected(&plan.arguments, root.as_deref()) }
        _ => repo_cli::run_selected(&argv, root.as_deref()),
    };
    finish(code);
}

fn front(original: &[OsString], executable: PathBuf) -> Option<i32> {
    use semio_framework_repo_mcp_front::launch;
    let client = std::env::var(semio_framework_repo_mcp::PROFILE_ENVIRONMENT).ok();
    let plan = launch::plan(original, std::env::var_os(launch::ACTIVE_ENVIRONMENT).is_some(), client.as_deref())?;
    let resolve = move || repo_cli::installation::dispatch_installed(&executable).and_then(|path| path.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "No active generation / Keine aktive Generation")));
    Some(launch::serve(plan, resolve, repo_cli::installation::installation_root()))
}

fn dispatch_private_worker(original: &[OsString]) {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let Some(code) = repo_cli::serve_status::try_run_supervisor_worker(original) { finish(code); }
    use semio_framework_repo_scheduler_identity::worker as scheduler_identity;
    if original.first().is_some_and(|argument| argument == scheduler_identity::ARGUMENT) {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        std::process::exit(scheduler_identity::run(&original[1..], &stop));
    }
    #[cfg(any(unix,windows))]
    if original.len() == 1 && original[0] == "--copy-snapshot-files-v2" {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        std::process::exit(repo_cli::snapshot_inventory::batch_copy::run(&stop));
    }
    #[cfg(any(unix,windows))]
    if original.len() == 1 && original[0] == "--compare-overlay-bytes-v1" {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        std::process::exit(repo_cli::snapshot_inventory::batch_copy::compare(&stop));
    }
    if original.len() == 1 && original[0] == "--clone-source-snapshot-v1" {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        std::process::exit(repo_cli::snapshot_inventory::directory_clone::run(&stop));
    }
    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--materialize-") {
        if let Some(stop) = repo_cli::observe_cache_verification_cancellation() {
            if let Some(code) = repo_cli::source_materialization::try_run(original, &stop) { std::process::exit(code); }
        } else { std::process::exit(2); }
    }
    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--project-") {
        if let Some(code) = repo_cli::graph_projection_worker(original) { std::process::exit(code); }
    }
    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--inventory-") {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        if let Some(code) = repo_cli::unit_source_inventory::try_run(original, &stop) { std::process::exit(code); }
        if let Some(code) = repo_cli::snapshot_inventory::try_run(original, &stop) { std::process::exit(code); }
        if let Some(code) = repo_cli::limits_inventory::try_run(original, &stop) { std::process::exit(code); }
        if let Some(code) = repo_cli::source_digests::try_run(original, &stop) { std::process::exit(code); }
    }
    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--read-lease-status-") {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        if let Some(code) = repo_cli::lease_status::worker::try_run(original, &stop) { std::process::exit(code); }
    }
    if (1..=2).contains(&original.len()) && original[0].as_encoded_bytes().starts_with(b"--observe-green-contracts-") {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        if let Some(code) = semio_framework_repo_green_contract_observation::try_run(original, &stop) { std::process::exit(code); }
    }
    if let Some(code) = semio_framework_repo_typecheck_command::compiler::try_run(original) { std::process::exit(code); }
    if let Some(code) = semio_framework_repo_typecheck_command::local::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::test_file_go::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::run_test_file_cargo(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::unit_plan::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::capacity_observation::try_worker(&repo_cli::script_runtime::CapacityRuntime, original) { finish(code); }
    if original.len() == 1 && original[0] == "--verify-graph-members-v1" {
        if let Some(stop) = repo_cli::observe_cache_verification_cancellation() {
            if let Some(code) = semio_framework_repo_graph_verify::try_run(original,&stop) { std::process::exit(code); }
        }
        std::process::exit(2);
    }
    if original.len() == 1 && original[0] == "--render-tool-verification-v1" {
        if let Some(code) = semio_framework_repo_tool_report::try_run(original) { std::process::exit(code); }
    }
    if let Some(code) = repo_cli::fleet::run_reader(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::preflight_worker(original) { std::process::exit(code); }
    if semio_framework_repo_dependency_ownership::worker::matches(original) {
        let code = repo_cli::observe_cache_verification_cancellation()
            .and_then(|stop| semio_framework_repo_dependency_ownership::worker::try_run(original, &stop));
        std::process::exit(code.unwrap_or(2));
    }
    if original.first().is_some_and(|argument| argument == "--observe-dependency-generations-v1") {
        if let Some(stop) = repo_cli::observe_cache_verification_cancellation() {
            if let Some(code) = semio_framework_repo_dependency_facts::try_run(original, &stop) { std::process::exit(code); }
        }
        std::process::exit(2);
    }
}

fn finish(code: i32) -> ! {
    profile::flush();
    std::process::exit(code)
}

fn refusal(text: &str) -> ! {
    eprintln!("{text}");
    finish(2)
}

fn finish_installation<T>(result: std::io::Result<T>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Repository installation unavailable / Repository-Installation nicht verfügbar: {error}");
            finish(2);
        }
    }
}

#[cfg(unix)]
fn bootstrap_launcher() -> Option<PathBuf> {
    let root = std::env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()).map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    Some(root.join("semio/launcher/bin/repo"))
}

#[cfg(windows)]
fn bootstrap_launcher() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("semio/launcher/bin/repo.exe"))
}

fn handoff(program: Option<PathBuf>, argv: &[OsString], binding: Option<&repo_cli::script_runtime::RegistryHandoff>) -> i32 {
    let current = std::env::current_exe().ok().and_then(|path| path.canonicalize().ok());
    let Some(program) = program.filter(|path| path.is_absolute())
        .filter(|path| path.canonicalize().is_ok_and(|target| Some(target) != current))
    else {
        let install = if cfg!(windows) { "powershell -NoProfile -ExecutionPolicy Bypass -File \"🧰️framework\\🛍️products\\🦑️repo\\🔨️modules\\🚀️launcher\\📥️install\\🔵️.ps1\"" }
            else { "bash \"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh\"" };
        eprintln!("Repository build backend unavailable. Prepare the retained launcher with: {install} / Repository-Build-Backend fehlt. Bereite den Starter vor mit: {install}");
        return 2;
    };
    let mut command = Command::new(&program);
    if let Some(frontend) = current.as_deref().filter(|_| binding.is_some()) {
        let filename = if cfg!(windows) { "repo.exe" } else { "repo" };
        if frontend.file_name().is_some_and(|name| name.eq_ignore_ascii_case(filename)) {
            let path = std::env::var_os("PATH").unwrap_or_default();
            if let Some(paths) = frontend.parent().and_then(|dir| std::env::join_paths(
                std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&path).filter(|entry| entry != dir))
            ).ok()) { command.env("PATH", paths); }
        }
    }
    if let Some(binding)=binding{binding.apply(&mut command);}
    command.args(argv);
    match entrypoint::execute_handoff(command) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("Cannot start {} / Start fehlgeschlagen: {error}", program.display());
            2
        }
    }
}
