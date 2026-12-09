//! 🛠️ Workspace tool verbs: `os`, `semio` and `cpp`, thin fronts for their command crates; cargo travels through the repo cargo gate.

use semio_framework_repo_cli_command_framework::{CliError, CommandControl, Invocation};
use semio_framework_repo_command_os::{Context, RegistryWatcher, RepoCargoGate};

fn control(invocation: &Invocation<'_>, name: &str) -> Result<CommandControl, CliError> {
    invocation.control().ok_or_else(|| CliError::Message(format!("{name} requires process cancellation / {name} benötigt Prozessabbruch")))
}

fn mode() -> Result<String, CliError> {
    match std::env::var("SEMIO_BUILD_MODE").ok().as_deref() {
        None | Some("prototype") => Ok("prototype".to_owned()),
        Some("release") => Ok("release".to_owned()),
        Some(_) => Err(CliError::Message("Build mode must be prototype or release / Der Build-Modus muss prototype oder release sein".to_owned())),
    }
}

fn exit(code: i32) -> Result<(), CliError> { if code == 0 { Ok(()) } else { Err(CliError::Exit(code)) } }

fn gate() -> Result<RepoCargoGate, CliError> {
    let executable = std::env::current_exe().map_err(|error| CliError::Message(error.to_string()))?;
    Ok(RepoCargoGate { executable, configuration: mode()? })
}

/// 🕸️ `os run <bundle>.studio [--node <id>] [--watch] [--dry]`.
pub fn os(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (root, control, gate) = (invocation.root(), control(invocation, "os")?, gate()?);
    let context = Context { root: &root, language: Some(control.language), cancelled: &*control.cancelled };
    exit(semio_framework_repo_command_os::run_os(&context, &gate, &RegistryWatcher { root: &root }, invocation.args()))
}

/// 🧬 `semio inspect|verify|open|convert <file>`.
pub fn semio(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (root, control, gate) = (invocation.root(), control(invocation, "semio")?, gate()?);
    let context = Context { root: &root, language: Some(control.language), cancelled: &*control.cancelled };
    exit(semio_framework_repo_command_os::run_semio(&context, &gate, invocation.args()))
}

/// 🏗️ `cpp [setup|configure|build|test|all]`.
pub fn cpp(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (root, control) = (invocation.root(), control(invocation, "cpp")?);
    let owner = semio_framework_repo_command_cpp::SelfOwner {
        executable: std::env::current_exe().map_err(|error| CliError::Message(error.to_string()))?,
        directory: root.clone(),
    };
    let mode = std::env::var("SEMIO_BUILD_MODE").ok();
    exit(semio_framework_repo_command_cpp::run(&root, Some(control.language), mode.as_deref(), invocation.args(), &owner, &*control.cancelled))
}
