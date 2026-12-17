//! 🚪️ Invokes the exact status command against the release lane’s libraries.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context as version;
use std::path::Path;

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs"]
mod serve;

fn main() {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("pass --repo=<fixture root>");
    version::bind_repository(Path::new(root.strip_prefix("--repo=").expect("repository selection")));
    std::process::exit(serve::try_run(&args.collect::<Vec<_>>()).unwrap_or(99));
}
