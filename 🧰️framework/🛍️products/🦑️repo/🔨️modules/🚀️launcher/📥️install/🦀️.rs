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
const LAUNCHER: &str = env!("SEMIO_SEED_LAUNCHER_VERSION");
const BUN: &str = env!("SEMIO_SEED_RUNTIME");
const ENTRY: &str = env!("SEMIO_SEED_BUILD");
const WORKSPACE: &str = env!("SEMIO_SEED_WORKSPACE");

/// 🧭️ Where the standalone seed sends the arguments: [launcher README](../README.md), vectors in `🧪️tests/🔣️.json`.
#[derive(Debug, PartialEq, Eq)]
enum Route { Build, Workspace, Version, Mcp, Domain }

fn command_args(args: &[OsString]) -> &[OsString] {
    let mut index = 0;
    while let Some(word) = args.get(index).and_then(|word| word.to_str()) {
        if word.starts_with("--language=") {
            index += 1;
        } else if word == "--language" && index + 1 < args.len() {
            index += 2;
        } else {
            break;
        }
    }
    &args[index..]
}

fn route(args: &[OsString]) -> Route {
    let words: Vec<&str> = command_args(args).iter().map_while(|word| word.to_str()).collect();
    match words.as_slice() {
        ["--version" | "-V", ..] => Route::Version,
        ["mcp", ..] => Route::Mcp,
        ["dev", "mcp", "stdio", "os", ..] => Route::Workspace,
        ["micro-commit", ..] => Route::Domain,
        _ => Route::Build,
    }
}

impl Route {
    fn name(&self) -> &'static str {
        match self { Route::Build => "build", Route::Workspace => "workspace", Route::Version => "version", Route::Mcp => "mcp", Route::Domain => "domain" }
    }
}

fn announce(route: &Route, verb: &str) -> Option<i32> {
    match route {
        Route::Version => {
            println!("repo launcher {LAUNCHER} (contract 1), seed, runtime {BUN}, root {ROOT}\nrepo Launcher {LAUNCHER} (Vertrag 1), Starter-Seed, Laufzeit {BUN}, Wurzel {ROOT}");
            Some(0)
        }
        Route::Mcp | Route::Domain => {
            eprintln!("repo {verb} needs the full native command, this is the launcher only. Install it once: repo run repo-mcp:install");
            eprintln!("repo {verb} braucht den vollständigen nativen Befehl, dies ist nur der Launcher. Einmalig installieren: repo run repo-mcp:install");
            Some(2)
        }
        _ => None,
    }
}

fn main() {
    let original: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some((args, binding)) = handoff::bind(&original, Path::new(ROOT)) else { refuse_registry() };
    let planned = route(&args);
    let verb = command_args(&args).first().and_then(|word| word.to_str()).unwrap_or_default();
    if binding.is_none() && args.first().is_some_and(|word| word == "--semio-seed-route") {
        println!("{}", route(&args[1..]).name());
        std::process::exit(0);
    }
    if let Some(code) = announce(&planned, verb) { std::process::exit(code); }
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
            match route(&args) {
                Route::Workspace => command.arg(WORKSPACE).args(args),
                _ => command.arg(ENTRY).arg("repo").args(args),
            };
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
    if !handoff::verify(binding.as_ref()) { refuse_registry(); }
    let exit = launch(command).unwrap_or_else(|error| {
        eprintln!("Repository bootstrap failed / Repo-Einrichtung fehlgeschlagen: {error}");
        2
    });
    std::process::exit(exit);
}

fn refuse_registry() -> ! {
    let install = if cfg!(windows) { "powershell -NoProfile -ExecutionPolicy Bypass -File \"🧰️framework\\🛍️products\\🦑️repo\\🔨️modules\\🚀️launcher\\📥️install\\🔵️.ps1\"" }
        else { "bash \"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh\"" };
    eprintln!("Repository runtime registry handoff refused: the checkout's runtime pin or entries differ from the ones this launcher was built for (or the handoff names another checkout). Rebuild it once from the checkout root with: {install}");
    eprintln!("Übergabe der Repo-Laufzeitregistratur verweigert: Laufzeit-Pin oder Einstiege des Checkouts weichen von denen ab, für die dieser Launcher gebaut wurde (oder die Übergabe nennt einen anderen Checkout). Baue ihn einmalig im Checkout-Wurzelverzeichnis neu mit: {install}");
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
