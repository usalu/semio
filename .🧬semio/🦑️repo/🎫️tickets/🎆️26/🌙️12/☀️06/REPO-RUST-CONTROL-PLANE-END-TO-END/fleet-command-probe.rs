//! 🚢️ Invokes the exact fleet CLI command ahead of a full repository link.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context as version;
use std::path::Path;

mod capacity_observation {
    use std::path::Path;
    pub(crate) fn observe<T>(_: &Path, _: &dyn Fn(&str) -> Option<String>, _: &dyn Fn() -> bool) -> Result<Option<T>, i32> {
        unreachable!("the readiness command never enters the capacity status port")
    }
}

mod scheduler {
    pub(crate) fn read_snapshot(_: &dyn Fn(&str) -> Option<String>) -> Option<serde_json::Value> {
        unreachable!("the readiness command never enters the scheduler status port")
    }
}

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs"]
mod fleet;

fn main() {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("pass --repo=<fixture root>");
    version::bind_repository(Path::new(root.strip_prefix("--repo=").expect("repository selection")));
    std::process::exit(fleet::try_run(&args.collect::<Vec<_>>()).expect("native readiness dispatch"));
}
