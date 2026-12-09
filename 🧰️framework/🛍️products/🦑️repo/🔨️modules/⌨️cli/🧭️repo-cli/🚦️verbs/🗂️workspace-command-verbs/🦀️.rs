//! 🗂️ Workspace command verbs: `stdio`, `examples`, `generate`, `scale-fixture`, `lint`, `format`, `schema`, `publish`, `components` and `release`, thin fronts for their command crates. Each takes the
//! explicit language and process cancellation from the invocation control.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_command_context::Context;
use std::io::Write;

type Command = fn(&Context<'_>, &[String], &mut dyn Write, &mut dyn Write) -> i32;

fn front(invocation: &mut Invocation<'_>, name: &str, command: Command) -> Result<(), CliError> {
    let control = invocation.control().ok_or_else(|| CliError::Message(format!("{name} requires process cancellation / {name} benötigt Prozessabbruch")))?;
    let root = invocation.root();
    let arguments = invocation.args().to_vec();
    let context = Context { root: &root, language: control.language, cancelled: &*control.cancelled };
    match command(&context, &arguments, &mut *invocation.out, &mut *invocation.err) {
        0 => Ok(()),
        code => Err(CliError::Exit(code)),
    }
}

/// 🗄️ `stdio [ledger|quick|long|exhaustive|schema-parity|standards-coverage|codec|mutation-law|inference|runtime|fuzz|cross-platform]`.
pub fn stdio(invocation: &mut Invocation<'_>) -> Result<(), CliError> { front(invocation, "stdio", semio_framework_repo_command_stdio::run) }

/// 📚️ `examples <list|verify> [plugin]`.
pub fn examples(invocation: &mut Invocation<'_>) -> Result<(), CliError> { front(invocation, "examples", semio_framework_repo_command_examples::run) }

/// 🏭️ `generate <config [--check]|taxonomy|plugin-glue|scale-fixture>`.
pub fn generate(invocation: &mut Invocation<'_>) -> Result<(), CliError> { front(invocation, "generate", semio_framework_repo_command_generate::run) }

/// 🧱️ `scale-fixture check`.
pub fn scale_fixture(invocation: &mut Invocation<'_>) -> Result<(), CliError> { front(invocation, "scale-fixture", semio_framework_repo_command_scale_fixture::run) }

fn control(invocation: &Invocation<'_>, name: &str) -> Result<semio_framework_repo_cli_command_framework::CommandControl, CliError> {
    invocation.control().ok_or_else(|| CliError::Message(format!("{name} requires process cancellation / {name} benötigt Prozessabbruch")))
}

fn exit(code: i32) -> Result<(), CliError> { if code == 0 { Ok(()) } else { Err(CliError::Exit(code)) } }

fn executable() -> Result<std::path::PathBuf, CliError> { std::env::current_exe().map_err(|error| CliError::Message(error.to_string())) }

fn code_style(invocation: &mut Invocation<'_>, name: &str, command: semio_framework_repo_command_code_style::Command) -> Result<(), CliError> {
    let (root, control) = (invocation.root(), control(invocation, name)?);
    let runner = semio_framework_repo_command_code_style::RegistryRunner { executable: executable()? };
    exit(semio_framework_repo_command_code_style::run(command, &root, Some(control.language), invocation.args(), &runner, &*control.cancelled))
}

/// 🧹️ `lint [repo]`.
pub fn lint(invocation: &mut Invocation<'_>) -> Result<(), CliError> { code_style(invocation, "lint", semio_framework_repo_command_code_style::Command::Lint) }

/// 🎨️ `format`.
pub fn format(invocation: &mut Invocation<'_>) -> Result<(), CliError> { code_style(invocation, "format", semio_framework_repo_command_code_style::Command::Format) }

fn release_command(invocation: &mut Invocation<'_>, name: &str, command: semio_framework_repo_command_release::Command) -> Result<(), CliError> {
    let (root, control) = (invocation.root(), control(invocation, name)?);
    let runner = semio_framework_repo_command_release::RegistryRunner { executable: executable()? };
    exit(semio_framework_repo_command_release::run(command, &root, Some(control.language), invocation.args(), &runner, &*control.cancelled))
}

/// 📦️ `publish <os-hub|os-mcp> [--dry-run]`.
pub fn publish(invocation: &mut Invocation<'_>) -> Result<(), CliError> { release_command(invocation, "publish", semio_framework_repo_command_release::Command::Publish) }

/// 🧩️ `components <describe|iterate|profile-independence> … [--dry-run]`.
pub fn components(invocation: &mut Invocation<'_>) -> Result<(), CliError> { release_command(invocation, "components", semio_framework_repo_command_release::Command::Components) }

/// 🚀️ `release [--dry-run]`.
pub fn release(invocation: &mut Invocation<'_>) -> Result<(), CliError> { release_command(invocation, "release", semio_framework_repo_command_release::Command::Release) }

/// 🧬️ `schema <generate|check|verify|audit|docs|oracle|parsers|twins|compile|entries|test|runtime-graph>`.
pub fn schema(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let control = control(invocation, "schema")?;
    let root = invocation.root();
    let arguments = invocation.args().to_vec();
    let context = Context { root: &root, language: control.language, cancelled: &*control.cancelled };
    exit(semio_framework_repo_command_schema::dispatch(&context, &arguments, &mut *invocation.out, &mut *invocation.err))
}
