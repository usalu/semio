//! 🐙️ How the semio engine renders the remote-cache contract and where its reachability is proven.
//!
//! @see ../🔌️backend/🟦️.ts
use super::{words, Binding};
use semio_framework_pack_json::Value;

pub const TOOL: &str = "semio";
pub const PROTOCOL: &str = "nx-self-hosted";

/// 🩺️ The route that proves access.
pub fn probe_path() -> String { format!("/v1/cache/semio-{}", "0".repeat(64)) }

/// 🎛️ What the engine applies.
pub fn render(binding: &Binding) -> Value {
    let upload = binding.upload();
    let applied = vec![
        format!("url={}", binding.base()), format!("upload={upload}"),
        format!("timeoutSeconds={}", binding.contract["timeoutSeconds"].as_u64().unwrap_or(0)), format!("retries={}", binding.contract["retries"].as_u64().unwrap_or(0)),
    ];
    super::rendering("semio-engine", words(applied), &["compression", "download"], if upload { "none" } else { "client" })
}
