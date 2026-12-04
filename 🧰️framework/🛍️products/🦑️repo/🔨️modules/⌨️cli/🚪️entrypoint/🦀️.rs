//! 🚀️ The unified repository command entrypoint.
use semio_framework_repo_cli::repo_cli::{self, entrypoint};
use semio_framework_repo_profile as profile;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let profile_mode = profile::initialize();
    let _dispatch = profile::enter("cli.dispatch",None);
    let original: Vec<OsString> = profile::phase("boot.arguments",None,||std::env::args_os().skip(1).collect());
    match profile::phase("boot.installation",None,repo_cli::installation::dispatch_installed) {
        Ok(Some(path)) => {
            profile::discard();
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
    let (selected, arguments) = entrypoint::repository_prefix(&original).unwrap_or_else(|error| refusal(error));
    let root = selected.map(|path| {
        let cwd = std::env::current_dir().unwrap_or_else(|error| refusal(&error.to_string()));
        semio_framework_repo_workspace::select_repo_root(&cwd, Some(path)).unwrap_or_else(|error| refusal(&error))
    });
    if let Some(root) = &root {
        entrypoint::bind_repository(root);
        std::env::set_var("SEMIO_WORKSPACE_ROOT", root);
    }
    let argv: Vec<String> = arguments.iter().map(|value| value.to_string_lossy().into_owned()).collect();
    let unicode_root = root.as_ref().is_none_or(|path| path.to_str().is_some());
    let fast = profile::phase("selection.fast",None,|| {
        unicode_root.then(|| repo_cli::version::show_fast_version(&argv)).flatten().map(|code|(code,"version"))
            .or_else(|| repo_cli::help::show_fast_help(&argv).map(|code|(code,"help")))
    });
    if let Some((code,owner)) = fast {
        profile::mark("cli.fast.served",Some(owner));
        finish(code);
    }
    let unicode_prefix = arguments.iter().take_while(|value| value.to_str().is_some()).count();
    let unicode = unicode_prefix == arguments.len();
    if unicode && unicode_root {
        if let Some(code) = entrypoint::run_native_build(&argv) {
            finish(code);
        }
    }
    let plan = profile::phase("selection.entrypoint",None,||entrypoint::plan_native_entrypoint(&argv));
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
    let normalized = rewritten_build.then(|| {
        original[..original.len() - arguments.len()].iter().cloned()
            .chain(plan.arguments.iter().map(OsString::from)).collect::<Vec<_>>()
    });
    let handoff_args = normalized.as_deref().unwrap_or(&original);
    let runtime_args = unicode_root.then(|| plan.runtime_arguments(arguments, unicode_prefix)).flatten();
    let code = match (plan.kind, runtime_args) {
        ("build" | "script" | "workspace", Some(runtime)) => {
            let mut binding = None;
            repo_cli::script_runtime::try_run(plan.kind, runtime, &mut binding)
                .unwrap_or_else(|| handoff(backend().or_else(bootstrap_launcher), handoff_args, binding.as_deref()))
        }
        ("build" | "script" | "workspace", None) => {
            let binding = if unicode_root {
                repo_cli::script_runtime::verify_handoff().unwrap_or_else(|error| refusal(&error))
            } else { None };
            handoff(backend().or_else(bootstrap_launcher), handoff_args, binding.as_deref())
        }
        _ if !unicode => {
            eprintln!("This command needs Unicode arguments. / Dieser Befehl benötigt Unicode-Argumente.");
            2
        }
        ("mcp", _) if plan.arguments.iter().any(|arg| matches!(arg.as_str(), "-h" | "--help")) => repo_cli::run_selected(&argv, root.as_deref()),
        ("mcp", _) => match serve_native_mcp(&plan.arguments, root.as_deref()) {
            Ok(()) => 0,
            Err(error) => { eprintln!("{error}"); 1 }
        },
        ("dashboard", _) => semio_framework_repo_dashboard::run_selected(&plan.arguments, root.as_deref()),
        _ => repo_cli::run_selected(&argv, root.as_deref()),
    };
    finish(code);
}

fn dispatch_private_worker(original: &[OsString]) {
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
    if let Some(code) = repo_cli::typecheck::compiler::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::typecheck::local::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::test_file_go::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::unit_plan::try_run(original) { std::process::exit(code); }
    if let Some(code) = repo_cli::capacity_observation::try_worker(original) { std::process::exit(code); }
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

fn finish_installation(result: std::io::Result<()>) {
    if let Err(error) = result {
        eprintln!("Repository installation unavailable / Repository-Installation nicht verfügbar: {error}");
        finish(2);
    }
}

fn serve_native_mcp(arguments: &[String], selected: Option<&std::path::Path>) -> Result<(), String> {
    use semio_framework_repo_cli::mcp_verb::RepoRepository;
    use semio_framework_repo_mcp::{serve_client_workspace, serve_workspace, PROFILE_ENVIRONMENT};
    use semio_framework_repo_workspace::{discover_mcp_root, select_mcp_client_root, select_mcp_root, select_repo_root};
    let options = entrypoint::McpOptions::parse(arguments, &std::env::var(PROFILE_ENVIRONMENT).unwrap_or_default())?;
    if selected.is_some() && options.root.is_some() { return Err("--repo specified twice / --repo zweimal angegeben".into()); }
    let current = std::env::current_dir().map_err(|error| error.to_string())?;
    let workspace = std::env::var_os("SEMIO_WORKSPACE_ROOT");
    let repo = std::env::var_os("REPO_ROOT");
    let specified = selected.or(options.root.as_deref().map(std::path::Path::new))
        .or(workspace.as_deref().filter(|value| !value.is_empty()).map(std::path::Path::new))
        .or(repo.as_deref().filter(|value| !value.is_empty()).map(std::path::Path::new));
    let root = match specified {
        Some(path) => Some(select_repo_root(&current, Some(path))?),
        None => discover_mcp_root(&current)?,
    };
    if options.dry_run { return root.map_or_else(|| select_mcp_root(&current, None, None, None).map(|_| ()), |_| Ok(())); }
    let profile = options.profile;
    let observer = std::env::current_exe().ok().and_then(|executable| semio_framework_repo_dashboard::agent_activity::Publisher::new(executable).ok())
        .map(|publisher| std::sync::Arc::new(move |root: &std::path::Path, activity: semio_framework_repo_mcp::BuildActivity| {
            use semio_framework_repo_dashboard::agent_activity::{Job, Status};
            use semio_framework_repo_mcp::BuildActivityOutcome;
            let (status, exit_code) = match activity.outcome {
                BuildActivityOutcome::Running => (Status::Running, None),
                BuildActivityOutcome::Finished(code) => (Status::Finished, Some(code)),
                BuildActivityOutcome::Cancelled => (Status::Cancelled, None),
                BuildActivityOutcome::FailedToStart => (Status::FailedToStart, None),
                BuildActivityOutcome::OutcomeUnavailable => (Status::OutcomeUnavailable, None),
            };
            publisher.observe(root, Job { id: activity.id, tool: activity.tool, agent: activity.agent, sequence: activity.sequence, updates: activity.updates, status, exit_code });
        }) as semio_framework_repo_mcp::BuildObserver);
    match root {
        Some(root) => serve_workspace(RepoRepository::open(&root, profile), profile, root, observer),
        None => serve_client_workspace(profile, move |root| RepoRepository::open(root, profile),
            |uris| select_mcp_client_root(uris.iter().map(String::as_str)), observer),
    }.map_err(|error| error.to_string())
}

fn backend() -> Option<PathBuf> {
    let file = std::env::current_exe().ok()?.canonicalize().ok()?.with_file_name(if cfg!(windows) { "repo-build.exe" } else { "repo-build" });
    file.is_file().then_some(file)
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

fn handoff(program: Option<PathBuf>, argv: &[OsString], binding: Option<&std::ffi::OsStr>) -> i32 {
    let current = std::env::current_exe().ok().and_then(|path| path.canonicalize().ok());
    let Some(program) = program.filter(|path| path.is_absolute())
        .filter(|path| path.canonicalize().is_ok_and(|target| Some(target) != current))
    else {
        eprintln!("Repository build backend unavailable. Run the repository bootstrap. / Repository-Build-Backend fehlt. Führe die Repository-Einrichtung aus.");
        return 2;
    };
    let mut command = Command::new(&program);
    command.args(binding).args(argv);
    match entrypoint::execute_handoff(command) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("Cannot start {} / Start fehlgeschlagen: {error}", program.display());
            2
        }
    }
}
