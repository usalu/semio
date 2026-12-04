//! 🛂 Validates public repository Cargo usage before captured implementation admission.

use super::build_request;
use semio_framework_repo_cargo_request::{diagnostic, read_request, CONTRACT};

const LIVE_CONTRACT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🧬️schema/🔣️.json";

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "cargo", LIVE_CONTRACT, CONTRACT)?;
    let mode = std::env::var("SEMIO_BUILD_MODE").ok();
    match read_request(&tail, mode.as_deref()) {
        Ok(_) => { semio_framework_repo_profile::mark("cargo.ingress.checked", None); None }
        Err(refusal) => build_request::refuse(&root, args, |language| diagnostic(&refusal, language)),
    }
}
