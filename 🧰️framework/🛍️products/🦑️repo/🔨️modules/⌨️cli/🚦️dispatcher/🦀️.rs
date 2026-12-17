//! 🚦️ Dispatches the stable installed entry to its active native generation.

use semio_framework_repo_installation::{InstalledDispatch, InstalledInvocation};
use semio_framework_repo_mcp_front::launch;
use semio_framework_repo_profile as profile;
use std::io;
use std::process::Command;

#[path = "../../🔌️mcp/🚀️entrypoint/🪪️profile/🦀️.rs"]
mod mcp_profile;

fn main() {
    semio_framework_repo_cli::open_files::raise();
    let _ = profile::initialize();
    let result = run();
    profile::flush();
    match result {
        Ok(status) => std::process::exit(status),
        Err(error) => {
            eprintln!("Repository installation unavailable / Repository-Installation nicht verfügbar: {error}");
            std::process::exit(2);
        }
    }
}

fn run() -> io::Result<i32> {
    let dispatch = profile::phase("dispatch.installed.select", None, InstalledDispatch::current)?.ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "Managed repository installation required / Verwaltete Repository-Installation erforderlich")
    })?;
    let (arguments, client, front_active) = profile::phase("dispatch.arguments", None, || {
        let arguments = std::env::args_os().skip(1).collect::<Vec<_>>();
        let client = std::env::var(mcp_profile::PROFILE_ENVIRONMENT).ok();
        (arguments, client, std::env::var_os(launch::ACTIVE_ENVIRONMENT).is_some())
    });
    let invocation = InstalledInvocation { arguments: &arguments, profile: client.as_deref(), front_active };
    let _native = profile::enter("dispatch.native", None);
    dispatch.run(invocation, |invocation, owner| {
        let plan = profile::phase("dispatch.mcp.select", None, || {
            launch::plan(invocation.arguments, invocation.front_active, invocation.profile)
        });
        Ok(plan.map(|plan| {
            let state = owner.root().to_path_buf();
            let resolver = owner.clone();
            launch::serve(plan, move || resolver.resolve_frontend(), Some(state))
        }))
    }, |command| {
        profile::mark("dispatch.handoff", None);
        profile::flush();
        handoff(command)
    })
}

#[cfg(unix)]
fn handoff(mut command: Command) -> io::Result<i32> {
    use std::os::unix::process::CommandExt;
    Err(command.exec())
}

#[cfg(windows)]
fn handoff(mut command: Command) -> io::Result<i32> {
    use semio_framework_process_owned_child::windows_child::{ChildJob, ConsoleInterruptGuard, configure_console, exit_code};
    configure_console(&mut command);
    let _console = ConsoleInterruptGuard::new().ok_or_else(io::Error::last_os_error)?;
    let (mut child, _job) = ChildJob::spawn(&mut command, true)?;
    child.wait().map(exit_code)
}
