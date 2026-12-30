//! 🧶️ How Nx renders the remote-cache contract and where its reachability is proven.
//!
//! @see ../../../../⚡️caching/🚀️bootstrap/🛠️tools/🌐️remote-cache/🟦️.ts
use super::{words, Binding};
use semio_framework_pack_json::Value;

pub const TOOL: &str = "nx";
pub const PROTOCOL: &str = "nx-self-hosted";

/// 🩺️ The route that proves access.
pub fn probe_path() -> String { "/v1/cache/semio-probe".to_owned() }

/// 🎛️ The environment Nx is given.
pub fn render(binding: &Binding) -> Value {
    let mut applied = vec![format!("NX_SELF_HOSTED_REMOTE_CACHE_SERVER={}", binding.base())];
    if binding.token { applied.push("NX_SELF_HOSTED_REMOTE_CACHE_ACCESS_TOKEN=<redacted>".to_owned()); }
    super::rendering("nx-environment", words(applied), &["compression", "download", "timeoutSeconds", "retries"], if binding.upload() { "none" } else { "server" })
}
