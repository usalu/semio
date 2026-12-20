//! 📥️ Admits dependency requests before entering the captured installer.

use super::doctor::probes;
use crate::repo_cli::build_request;
use serde_json::Value;
use std::sync::LazyLock;
use semio_framework_repo_build_catalogue::dependencies::{read_request, usage, CONTRACT};

static TEXT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(CONTRACT).expect("dependency admission contract"));

fn backing_unavailable(language: &str, partition: &str) -> String {
    TEXT["definitions"]["BackingUnavailable"]["const"][language].as_str()
        .expect("dependency admission diagnostic").replace("{partition}", partition)
}

const LIVE_CONTRACT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️dependencies.json";

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "dependencies", LIVE_CONTRACT, CONTRACT)?;
    if read_request(&tail).is_some() {
        semio_framework_repo_profile::mark("dependencies.ingress.checked", None);
        if let Some(partition) = ["leases", "dependencies"].into_iter()
            .find(|id| probes::partition_blocks_opening(&root, id)) {
            semio_framework_repo_profile::mark("dependencies.ingress.blocked", Some(partition));
            return build_request::refuse(&root, args, |language| backing_unavailable(language, partition)).map(|_| 1);
        }
        return None;
    }
    build_request::refuse(&root, args, |language| usage(language).expect("dependency diagnostic language").into())
}
