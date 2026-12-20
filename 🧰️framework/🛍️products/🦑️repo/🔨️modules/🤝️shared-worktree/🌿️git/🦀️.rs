//! 🌿️ The git module of the shared worktree in Rust: the pins of every git process, the index realm, the working-tree view, the stage plumbing behind a `Runner`, the linearisation of concurrent commits, the fsmonitor bound and the helper daemons, behaviour-exact twins of the TypeScript module and run against the same fixtures.
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::{collections::BTreeMap, sync::LazyLock};

#[path = "🛡️guards/🦀️.rs"]
pub mod guards;
#[path = "🩹️heal/🦀️.rs"]
pub mod heal;
#[path = "🔭️observe/🦀️.rs"]
pub mod observe;
#[path = "📮️stage/🦀️.rs"]
pub mod stage;
#[path = "🧯️daemons/🦀️.rs"]
pub mod daemons;
#[path = "🧯️fsmonitor/🦀️.rs"]
pub mod fsmonitor;
#[path = "🔱️linearize/🦀️.rs"]
pub mod linearize;
#[path = "🧱️plumbing/🦀️.rs"]
pub mod plumbing;
#[path = "🏃️runner/🦀️.rs"]
pub mod runner;
#[path = "📚️committed/🦀️.rs"]
pub mod committed;
#[path = "🧹️sweep/🦀️.rs"]
pub mod sweep;
#[path = "🪟️view/🦀️.rs"]
pub mod view;

pub(crate) const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("git schema")["definitions"].clone());

/// 📐️ The `const` of one definition of the git schema.
pub fn definition(name: &str) -> &'static Value { &DEFINITIONS[name]["const"] }

/// ⏲️ One millisecond figure of the `Timing` definition.
pub fn timing(key: &str) -> u64 { definition("Timing")[key].as_u64().expect("git timing key") }

/// 🗂️ The register of the base tree of the index realm.
pub const INDEX_BASE: &str = ".cache/f/index-base";

/// 🗂️ The prefix of the entry registers: `<prefix><worktree path>`.
pub const INDEX_PREFIX: &str = ".cache/f/index/";

/// 🧭 Whether a replica path belongs to the virtual index realm.
pub fn index_realm(path: &str) -> bool { path == INDEX_BASE || path.starts_with(INDEX_PREFIX) }

/// 🛒️ Whether a replica path changes the checkout: it lies neither below `.git/` nor in the virtual index realm (twin of `checkoutPathV1`).
pub fn checkout_path(path: &str) -> bool { !path.starts_with(".git/") && !index_realm(path) }

/// 🧭 Whether a replica path is a branch ref that concurrent commits can fork: a loose file below `.git/refs/heads/` or the `.git/HEAD` of a detached worktree.
pub fn branch_ref(path: &str) -> bool { path == ".git/HEAD" || path.starts_with(".git/refs/heads/") }

/// ⏱️ The delay of the next stage retry: one second after the first failed attempt, doubling up to thirty seconds.
pub fn stage_retry_delay(attempts: u64) -> u64 { timing("maximumRetryMilliseconds").min(timing("retryMilliseconds").saturating_mul(1u64 << attempts.saturating_sub(1).min(40))) }

fn pairs(value: &Value) -> Vec<(String, String)> { value.as_array().into_iter().flatten().map(|pair| (pair[0].as_str().unwrap_or("").to_owned(), pair[1].as_str().unwrap_or("").to_owned())).collect() }

/// 📌️ The `-c` pins of every git process the replica starts.
pub fn pins() -> Vec<(String, String)> { pairs(&definition("Pins")["pins"]) }

/// 🪟️ The additional pins of the attested working-tree view.
pub fn view_pins() -> Vec<(String, String)> { pairs(&definition("Pins")["view"]) }

/// 🔖️ The first twelve hex digits of the sha256 over the pins, the environment pins and the oldest honouring git, as the TypeScript twin serialises them.
pub fn pins_hash() -> String {
    let pins = definition("Pins");
    let text = format!("{{\"pins\":{},\"view\":{},\"environment\":{},\"minimum\":{}}}", pins["pins"], pins["view"], pins["environment"], pins["minimum"]);
    sha256_hex(text.as_bytes())[..12].to_owned()
}

/// 🔍️ The ordered places a git executable is looked up: `SEMIO_GIT`, every `PATH` entry, then the usual install locations of the operating system.
pub fn candidates(environment: &BTreeMap<String, String>, platform: &str) -> Vec<String> {
    let windows = platform == "win32";
    let names: &[&str] = if windows { &["git.exe", "git.cmd"] } else { &["git"] };
    let mut found: Vec<String> = Vec::new();
    if let Some(chosen) = environment.get("SEMIO_GIT").filter(|text| !text.is_empty()) { found.push(chosen.clone()); }
    let path = environment.iter().find(|(key, _)| key.to_uppercase() == "PATH").map_or("", |(_, value)| value.as_str());
    for directory in path.split(if windows { ';' } else { ':' }).filter(|directory| !directory.is_empty()) {
        for name in names {
            found.push(if windows { format!("{}\\{name}", directory.trim_end_matches(['\\', '/'])) } else { format!("{}/{name}", directory.trim_end_matches('/')) });
        }
    }
    if windows {
        let local = environment.get("LOCALAPPDATA").filter(|text| !text.is_empty()).map(|text| format!("{text}\\Programs"));
        let roots = [environment.get("ProgramFiles").cloned(), environment.get("ProgramFiles(x86)").cloned(), environment.get("ProgramW6432").cloned(), local, Some("C:\\Program Files".to_owned()), Some("C:\\Program Files (x86)".to_owned())];
        for root in roots.into_iter().flatten().filter(|root| !root.is_empty()) {
            for sub in ["Git\\cmd\\git.exe", "Git\\bin\\git.exe", "Git\\mingw64\\bin\\git.exe"] { found.push(format!("{root}\\{sub}")); }
        }
    } else if platform == "darwin" {
        found.extend(["/usr/bin/git", "/opt/homebrew/bin/git", "/usr/local/bin/git", "/Library/Developer/CommandLineTools/usr/bin/git", "/Applications/Xcode.app/Contents/Developer/usr/bin/git"].map(str::to_owned));
    } else {
        found.extend(["/usr/bin/git", "/usr/local/bin/git", "/bin/git", "/usr/local/git/bin/git", "/snap/bin/git"].map(str::to_owned));
    }
    let mut seen = std::collections::HashSet::new();
    found.retain(|item| seen.insert(item.clone()));
    found
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🩹️.rs"]
mod heal_tests;
#[cfg(test)]
#[path = "🧪️tests/📮️.rs"]
mod stage_tests;
