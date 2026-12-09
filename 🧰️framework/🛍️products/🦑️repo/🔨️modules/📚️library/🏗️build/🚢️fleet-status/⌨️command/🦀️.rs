//! 🚢️ Bounded read-only native projections of the fleet status command: the readers live in their own crate, the command routes into them.
//!
//! @see ../📥️readers/🦀️.rs the readers and their runner

use super::{capacity_observation, scheduler, session_store, version};
use serde_json::Value;
use std::sync::LazyLock;

pub use semio_framework_repo_fleet_status_readers::native::{configure_reader, run_reader};
pub use semio_framework_repo_fleet_status_readers as readers;

static BACKENDS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔌️backends/📋️registry/🔣️.json")).expect("build backend registry"));

/// 🔌️ Hands the readers what only the CLI can reach: the host capacity observation and the scheduler snapshot.
pub fn install_ports() {
    readers::native::install(readers::native::Ports { capacity: capacity_observation::observe, scheduler: scheduler::read_snapshot });
}

/// 🚦️ Dispatches every `repo fleet status` form natively, without starting the build runtime.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let selection = readers::status::route(argv, &env, session_store::rows(&BACKENDS["backends"]))?;
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let launcher = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &launcher).ok()?;
    let language = version::language(&protocol, session_store::rows(&launcher["languages"]), argv, &env, version::system_languages).ok()?;
    install_ports();
    Some(readers::status::run(&selection, root, language, std::sync::Arc::default()))
}
