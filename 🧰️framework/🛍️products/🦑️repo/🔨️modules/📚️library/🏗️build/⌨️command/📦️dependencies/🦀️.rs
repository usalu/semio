//! 📥️ Admits dependency requests before entering the captured installer.

use super::build_request;
use semio_framework_repo_build_catalogue::dependencies::{read_request, usage, CONTRACT};

const LIVE_CONTRACT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️dependencies.json";

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "dependencies", LIVE_CONTRACT, CONTRACT)?;
    if read_request(&tail).is_some() {
        semio_framework_repo_profile::mark("dependencies.ingress.checked", None);
        return None;
    }
    build_request::refuse(&root, args, |language| usage(language).expect("dependency diagnostic language").into())
}
