//! 🔌️ Wires every public MCP invocation to repository tools and the dashboard activity publisher.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};

pub(crate) fn domain_mcp(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let mut arguments = invocation.args().to_vec();
    if invocation.flag("dry-run") { arguments.push("--dry-run".into()); }
    if let Some(language) = invocation.parsed.explicit_language() {
        let language = super::super::help::domain_language(Some(language)).map_err(CliError::Message)?;
        std::env::set_var("SEMIO_LANGUAGE", language);
    }
    serve_native_mcp(&arguments, invocation.repo_root.selected()).map_err(CliError::Message)
}

/// 🌐️ Opens the workspace server with progress reporting or waits for the client's workspace roots.
pub fn serve_native_mcp(arguments: &[String], selected: Option<&std::path::Path>) -> Result<(), String> {
    use semio_framework_repo_cli_mcp_verb::RepoRepository;
    use semio_framework_repo_mcp::{serve_client_workspace, serve_workspace, PROFILE_ENVIRONMENT};
    use semio_framework_repo_workspace::{discover_mcp_root, select_mcp_client_root, select_mcp_root, select_repo_root};
    let options = super::McpOptions::parse(arguments, &std::env::var(PROFILE_ENVIRONMENT).unwrap_or_default())?;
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
    let profile = options.profile;
    if options.dry_run {
        let root = match root { Some(root) => root, None => select_mcp_root(&current, None, None, None)? };
        let repository = RepoRepository::open(&root, profile);
        return semio_framework_repo_profile::phase("mcp.workspace.initialize", None, ||
            semio_framework_repo_mcp::workspace_server(repository, profile, root, None, None)
        ).map(drop).map_err(|error| error.to_string());
    }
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
    let native = semio_framework_repo_installation::installed_entry();
    match root {
        Some(root) => serve_workspace(RepoRepository::open(&root, profile), profile, root, native, observer),
        None => serve_client_workspace(profile, move |root| RepoRepository::open(root, profile),
            |uris| select_mcp_client_root(uris.iter().map(String::as_str)), native, observer),
    }.map_err(|error| error.to_string())
}
