//! 🧹️ `repo` for the ticket's builds: the native cleanup of the unit cache (`cache gc --area=cargo-unit-hashes`) runs from the live tree, which knows compressed objects; every other command runs the installed `repo` unchanged.
use std::{env, path::PathBuf, process::{exit, Command}};

fn installed() -> PathBuf {
    env::var_os("SEMIO_INSTALLED_REPO").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env::var_os("HOME").expect("HOME")).join(".local/bin/repo"))
}

fn main() {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.iter().any(|word| word == "--area=cargo-unit-hashes") {
        if let Some(code) = semio_framework_repo_cli_cache_status_command::try_run(&arguments) { exit(code); }
    }
    match Command::new(installed()).args(&arguments).env_remove("SEMIO_REPO_BINARY").status() {
        Ok(status) => exit(status.code().unwrap_or(1)),
        Err(error) => { eprintln!("{}: {error}", installed().display()); exit(1); }
    }
}
