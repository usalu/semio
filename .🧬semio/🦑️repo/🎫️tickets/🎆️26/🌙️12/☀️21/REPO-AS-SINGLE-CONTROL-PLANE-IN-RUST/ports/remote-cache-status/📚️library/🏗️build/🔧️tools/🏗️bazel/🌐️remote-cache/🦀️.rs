//! 🏗️ How Bazel renders the remote-cache contract and where its reachability is proven.
//!
//! @see 🟦️.ts `bazelRemoteCacheV1`
use super::{words, Binding};
use semio_framework_pack_json::Value;

pub const TOOL: &str = "bazel";
pub const PROTOCOL: &str = "bazel-http";

/// 🩺️ The action-cache route that proves access.
pub fn probe_path() -> String { format!("/ac/{}", "0".repeat(64)) }

/// 🎛️ The flags Bazel is given; a signed machine reaches the cache through the loopback proxy.
pub fn render(binding: &Binding) -> Value {
    let contract = binding.contract;
    let upload = binding.upload();
    let instance = binding.word("instance");
    let not = |on: bool| if on { "" } else { "no" };
    let remote = if binding.signed { format!("http://127.0.0.1:<proxy>/{instance}") } else { binding.base() };
    let mut flags = vec![
        format!("--remote_cache={remote}"),
        format!("--remote_instance_name={instance}"),
        format!("--{}remote_upload_local_results", not(upload)),
        format!("--{}remote_cache_compression", not(contract["compression"].as_bool() == Some(true))),
        format!("--remote_download_outputs={}", binding.word("download")),
        format!("--remote_timeout={}s", contract["timeoutSeconds"].as_u64().unwrap_or(0)),
        format!("--remote_retries={}", contract["retries"].as_u64().unwrap_or(0)),
    ];
    if binding.token && !binding.signed {
        let authority = binding.word("endpoint").split_once("://").map_or("", |(_, rest)| rest).split(['/', '?', '#']).next().unwrap_or("");
        let host = match authority.strip_prefix('[') { Some(inner) => inner.split(']').next().unwrap_or(""), None => authority.rsplit_once(':').map_or(authority, |(host, _)| host) };
        let (separator, extension) = if cfg!(windows) { ("\\", "cmd") } else { ("/", "sh") };
        flags.push(format!("--credential_helper={}=<tmp>{separator}remote-cache-credentials.{extension}", host.to_ascii_lowercase()));
    }
    super::rendering("bazel-flags", words(flags), &[], if upload { "none" } else { "client" })
}
