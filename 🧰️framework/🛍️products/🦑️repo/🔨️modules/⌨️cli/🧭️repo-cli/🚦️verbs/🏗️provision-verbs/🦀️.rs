//! 🏗️ Provision verbs: `setup`, `new` and `build`, thin fronts for their command crates; progress and cancellation come from the process control.
//!
//! @see ../../../../📚️library/🎛️commands/🔧️setup/🦀️.rs
//! @see ../../../../📚️library/🏗️authoring/🎮️command/🦀️.rs
//! @see ../../../../📚️library/🏗️build/🦀️.rs

use semio_framework_repo_cli_command_framework::{CliError, CommandControl, Invocation};

fn control(invocation: &Invocation<'_>, name: &str) -> Result<CommandControl, CliError> {
    invocation.control().ok_or_else(|| CliError::Message(format!("{name} requires process cancellation / {name} benötigt Prozessabbruch")))
}

fn exit(code: i32) -> Result<(), CliError> { if code == 0 { Ok(()) } else { Err(CliError::Exit(code)) } }

/// 🔧️ `setup [postinstall|git|native|deps|prepare|devcontainer <start|attach>]`.
pub fn setup(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (root, control) = (invocation.root(), control(invocation, "setup")?);
    let environment = |name: &str| std::env::var(name).ok();
    let (out, err) = (|line: &str| println!("{line}"), |line: &str| eprintln!("{line}"));
    let platform = match std::env::consts::OS { "windows" => "win32", other => other };
    let architecture = match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", other => other };
    let context = semio_framework_repo_command_setup::Context { root: &root, language: control.language, platform, architecture, environment: &environment, cancelled: &*control.cancelled, out: &out, err: &err };
    exit(semio_framework_repo_command_setup::run(&context, &semio_framework_repo_command_setup::System, invocation.args()))
}

/// 🏗️ `new artifact|standard|subset|mutation|crates|leaves …`.
pub fn new(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (root, control) = (invocation.root(), control(invocation, "new")?);
    let runner = semio_framework_repo_command_new::SelfRunner { executable: std::env::current_exe().map_err(|error| CliError::Message(error.to_string()))? };
    exit(semio_framework_repo_command_new::run(&root, Some(control.language), invocation.args(), &runner, &*control.cancelled, &|line| println!("{line}")))
}

/// 🔨️ `build [canvas fonts|storybook|assets|repo-cli|repo-server]`.
pub fn build(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (root, control) = (invocation.root(), control(invocation, "build")?);
    let runner = semio_framework_repo_command_build::SelfRunner { executable: std::env::current_exe().map_err(|error| CliError::Message(error.to_string()))? };
    let mode = std::env::var("SEMIO_BUILD_MODE").ok();
    exit(semio_framework_repo_command_build::run(&root, Some(control.language), mode.as_deref(), invocation.args(), &runner, &*control.cancelled))
}
