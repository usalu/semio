//! 🧼️ Workspace verbs: `agents` writes or checks the MCP configuration of the agent clients, `clean` removes generated junk.
//!
//! @see ../../../../📚️library/🤖️agent-clients/🦀️.rs
//! @see ../../../../📚️library/🧼️workspace-cleanup/🦀️.rs

use semio_framework_repo_agent_clients as agent_clients;
use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_event_stream::{EXIT_CANCELED, EXIT_ERROR};
use semio_framework_repo_workspace_cleanup as cleanup;

fn language(invocation: &Invocation<'_>) -> &'static str {
    invocation.control().map_or("en", |control| control.language)
}

pub fn agents(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let language = language(invocation);
    let root = invocation.root();
    match invocation.arg(0).as_str() {
        "write" => {
            let changed = agent_clients::write(&root)?;
            if changed.is_empty() {
                invocation.println(&agent_clients::text("writeCurrent", language, &[]));
            }
            for path in changed { invocation.println(&agent_clients::text("wrote", language, &[("path", path)])); }
            Ok(())
        }
        "check" => {
            let drift = agent_clients::check(&root)?;
            for entry in &drift {
                let line = agent_clients::text(if entry.missing { "missing" } else { "drift" }, language, &[("path", entry.path), ("client", entry.client)]);
                let _ = writeln!(invocation.err, "{line}");
            }
            if !drift.is_empty() { return Err(CliError::Exit(EXIT_ERROR)); }
            invocation.println(&agent_clients::text("match", language, &[]));
            Ok(())
        }
        _ => {
            let _ = writeln!(invocation.err, "{}", agent_clients::text("usage", language, &[]));
            Err(CliError::Exit(EXIT_ERROR))
        }
    }
}

pub fn clean(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let language = language(invocation);
    let entry = cleanup::parse_entry(invocation.args(), language)?;
    let root = invocation.root();
    let cancelled = invocation.control().map(|control| control.cancelled);
    let never = || cancelled.as_ref().is_some_and(|check| check());
    let progress = |line: &str| eprintln!("{}", cleanup::command::progress_text(line, language));
    let control = cleanup::Control { cancelled: &never, progress: &progress };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as i128);
    let outcome = cleanup::run(&root, &entry, &cleanup::SystemTools, &control, language, now, &mut |line| invocation.println(line));
    match outcome {
        Ok(0) => Ok(()),
        Ok(code) => Err(CliError::Exit(code)),
        Err(cleanup::Stop::Cancelled) => Err(CliError::Exit(EXIT_CANCELED)),
        Err(cleanup::Stop::Failed(message)) => Err(CliError::Message(message)),
    }
}
