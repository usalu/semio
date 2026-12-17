//! 🧩️ Plans admitted compilation units without recapturing their file inventory.

use crate::repo_cli::script_runtime;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;

#[path = "🚪️public/🦀️.rs"]
mod public;
#[path = "🏃️exec/🦀️.rs"]
mod exec;

/// 🛣️ Tries native unit plans and admitted language actions.
pub fn try_public(args:&[String])->Option<i32> {
    exec::try_public(args).or_else(||public::try_public(args))
}

#[path = "../../../🟦️typescript/🧩️units/🚏️plan/🦀️.rs"]
mod typescript;
#[path = "../../🐹️go/🪆️suite-port/🦀️.rs"]
mod go_suite;

pub(crate) fn configure_script_planners(command:&mut Command,executable:&Path) {
    typescript::configure(command,executable);
    go_suite::configure(command,executable);
}

use semio_framework_repo_library_build_unit_planner::{admitted::{self,matches_source,plan,port,unavailable,CONTRACT},Plan,Source,POLICY};
const CANCELLED:i32=130;

/// 🎟️ Binds the command to the admitted native unit planner in this launcher.
pub(crate) fn configure(command: &mut Command, executable: &Path) {
    command.env(port()["environment"].as_str().unwrap(), executable).env(port()["texEnvironment"].as_str().unwrap(), executable)
        .env(port()["dotnetEnvironment"].as_str().unwrap(), executable)
        .env(port()["cppEnvironment"].as_str().unwrap(), executable)
        .env(port()["pythonEnvironment"].as_str().unwrap(), executable)
        .env(port()["goEnvironment"].as_str().unwrap(), executable)
        .env(port()["goOverlayEnvironment"].as_str().unwrap(), executable)
        .env(port()["bazelEnvironment"].as_str().unwrap(), executable);
}

fn run(cancelled: &dyn Fn() -> bool) -> Result<(),i32> {
    let maximum=port()["maximumBytes"].as_u64().unwrap();
    let mut request=String::new();
    io::stdin().lock().take(maximum+1).read_to_string(&mut request).map_err(|_|2)?;
    if request.len() as u64>maximum { return Err(unavailable()); }
    let root=std::env::current_dir().and_then(|path|path.canonicalize()).map_err(|_|unavailable())?;
    let output=admitted::project(&root,&request,cancelled)?;
    let mut stdout=io::stdout().lock();
    stdout.write_all(output.as_bytes()).and_then(|_|stdout.write_all(b"\n")).map_err(|_|1)
}

/// 📥️ Accepts only a bounded inventory and builds the graph and its dependency layers.
pub fn try_run(arguments: &[OsString]) -> Option<i32> {
    if let Some(code)=typescript::try_run(arguments).or_else(||go_suite::try_run(arguments)) { return Some(code); }
    if arguments.len()!=1 || arguments[0]!=port()["argument"].as_str()? { return None; }
    let stop=script_runtime::observe_cancellation()?;
    Some(run(&stop).err().unwrap_or(0))
}
