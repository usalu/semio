//! 🥾️ Launches the registered build door until the owned installer publishes the native CLI.

#![cfg_attr(windows, feature(windows_by_handle, windows_process_extensions_raw_attribute))]

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
#[path = "../../../../../🔨️modules/⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"]
mod windows_child;

#[path = "🤝️handoff/🦀️.rs"]
mod handoff;

const ROOT: &str = env!("SEMIO_SEED_ROOT");
const BUN: &str = env!("SEMIO_SEED_RUNTIME");
const ENTRY: &str = env!("SEMIO_SEED_BUILD");

fn main() {
    let original: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some((args, binding)) = handoff::bind(&original, Path::new(ROOT)) else { refuse_registry() };
    let mut command = Command::new(BUN);
    if binding.is_none() && args.len() == 1 && args[0] == "--semio-seed-probe" {
        command.arg("--version");
    } else {
        let mut index = 0;
        let mut flags = Vec::new();
        while let Some(word) = args.get(index).and_then(|word| word.to_str()) {
            if word == "--watch" || word.starts_with("--cwd=") {
                flags.push(args[index].clone());
                index += 1;
            } else if word == "--cwd" && index + 1 < args.len() {
                flags.extend_from_slice(&args[index..index + 2]);
                index += 2;
            } else {
                break;
            }
        }
        if args.get(index).and_then(|word| word.to_str()).is_some_and(|word| [".ts", ".mjs", ".js"].iter().any(|extension| word.ends_with(extension))) {
            command.args(flags).args(&args[index..]);
        } else {
            command.arg(ENTRY).arg("repo").args(args);
        }
        let current = std::env::current_exe().expect("Repository bootstrap command path");
        let path = std::env::var_os("PATH").unwrap_or_default();
        let runtime = Path::new(BUN).parent().unwrap();
        let bootstrap = current.parent().filter(|dir| binding.is_none() && *dir != runtime);
        let inherited = std::env::split_paths(&path).filter(|dir| dir != runtime && Some(dir.as_path()) != bootstrap);
        let directories = std::iter::once(runtime).chain(bootstrap).map(Path::to_path_buf).chain(inherited);
        command.env("PATH", std::env::join_paths(directories).expect("Portable repository bootstrap PATH"))
            .env("SEMIO_WORKSPACE_ROOT", ROOT).env("BUN_RUNTIME_TRANSPILER_CACHE_PATH", "0");
    }
    if !handoff::verify(binding.as_deref()) { refuse_registry(); }
    let exit = launch(command).unwrap_or_else(|error| {
        eprintln!("Repository bootstrap failed / Repo-Einrichtung fehlgeschlagen: {error}");
        2
    });
    std::process::exit(exit);
}

fn refuse_registry() -> ! {
    eprintln!("Repository runtime registry handoff refused. / Übergabe der Repo-Laufzeitregistratur verweigert.");
    std::process::exit(2)
}

#[cfg(unix)]
fn launch(mut command: Command) -> std::io::Result<i32> {
    use std::os::unix::process::CommandExt;
    Err(command.exec())
}

#[cfg(windows)]
fn launch(mut command: Command) -> std::io::Result<i32> {
    use windows_child::{ChildJob, ConsoleInterruptGuard, configure_console, exit_code};
    configure_console(&mut command);
    let _console = ConsoleInterruptGuard::new().ok_or_else(std::io::Error::last_os_error)?;
    let (mut child, _job) = ChildJob::spawn(&mut command, true)?;
    child.wait().map(exit_code)
}
