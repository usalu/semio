//! 📡️ The credentialed observation: how every build tool renders the contract, one probe per tool and what the server says about itself.
//!
//! @see 🟦️.ts `observeRemoteCacheStatusV1`
use super::{bazel, nx, object, semio, Binding, LIMITS};
use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value};
use semio_framework_repo_fleet_http::{Failure, Response};
use semio_framework_repo_remote_cache_client::{self as client, Resolution};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

type Tool = (&'static str, &'static str, fn() -> String, fn(&Binding) -> Value);
const TOOLS: [Tool; 3] = [(nx::TOOL, nx::PROTOCOL, nx::probe_path, nx::render), (bazel::TOOL, bazel::PROTOCOL, bazel::probe_path, bazel::render), (semio::TOOL, semio::PROTOCOL, semio::probe_path, semio::render)];
const MAXIMUM_PROBE_BYTES: usize = 64 * 1024;

fn sealed_fault(response: &Response) -> Option<&'static str> {
    if response.status != 503 { return None; }
    match response.header("x-semio-sealed-error") { Some("server-key-unknown") => Some("server-key-unknown"), Some("refused") => Some("sealed-refused"), _ => None }
}

fn probe(resolution: &Resolution, protocol: &str, path: &str) -> Value {
    let started = Instant::now();
    let instance = resolution.contract["instance"].as_str().unwrap_or_default();
    let response = resolution.get(&format!("{}/{instance}{path}", resolution.endpoint), MAXIMUM_PROBE_BYTES);
    let elapsed = started.elapsed().as_secs_f64() * 1000.0;
    let (reachable, status) = match &response {
        Ok(response) => (sealed_fault(response) != Some("server-key-unknown"), Some(u64::from(response.status))),
        Err(Failure::TooLarge) => (true, Some(200)),
        Err(_) => (false, None),
    };
    object([
        ("protocol", protocol.into()), ("reachable", reachable.into()), ("authorized", matches!(status, Some(200 | 404)).into()),
        ("status", status.into()), ("milliseconds", (elapsed.round() as u64).into()),
    ])
}

fn server(resolution: &Resolution) -> (Value, Value) {
    let fault = |reason: &str, status: Option<u64>| (Value::Null, object([("reason", reason.into()), ("status", status.into())]));
    let maximum = LIMITS["maximumServerBytes"].as_u64().expect("observation bound") as usize;
    let response = match resolution.get(&format!("{}/status", resolution.endpoint), maximum) {
        Ok(response) => response,
        Err(Failure::TooLarge) => return fault("malformed", Some(200)),
        Err(_) => return fault("unreachable", None),
    };
    let status = u64::from(response.status);
    if status != 200 {
        let reason = sealed_fault(&response).unwrap_or(match status {
            401 | 403 if resolution.unidentified => "no-identity",
            401 | 403 => "denied",
            404 | 405 => "unsupported",
            _ => "failed",
        });
        return fault(reason, Some(status));
    }
    match json::parse_bytes(&response.body, JsonMemberPolicy::Reject).ok().filter(|document| client::is("ServerStatus", document)) {
        Some(document) => (document, Value::Null),
        None => fault("malformed", Some(status)),
    }
}

/// 📡️ The closed observation of the checkout at `root`, the frame `report` composes the status from.
pub fn observe(root: &Path, environment: &Arc<BTreeMap<String, String>>, cancelled: &Arc<AtomicBool>) -> Result<Value, String> {
    let answer = client::ask(root, environment, cancelled, |resolution| {
        let (probes, answered) = std::thread::scope(|scope| {
            let probes = TOOLS.map(|(_, protocol, path, _)| scope.spawn(move || probe(resolution, protocol, &path())));
            let answered = server(resolution);
            (probes.map(|probe| probe.join().expect("probe")), answered)
        });
        let status = probes[0]["status"].as_u64().and_then(|status| u16::try_from(status).ok());
        ((probes, answered), status)
    })?;
    let Some(answer) = answer else { return Ok(object([("version", 1u64.into()), ("configured", false.into())])) };
    let resolution = &answer.resolution;
    let binding = Binding { contract: &resolution.contract, token: resolution.token(), signed: resolution.signed() };
    let (probes, (server, fault)) = answer.value;
    let mut renderings = json::Object::new();
    for (tool, _, _, render) in TOOLS { renderings.insert(tool.to_owned(), render(&binding)); }
    Ok(object([
        ("version", 1u64.into()), ("configured", true.into()), ("contract", resolution.contract.clone()),
        ("token", object([("environment", resolution.contract["auth"]["tokenEnvironment"].clone()), ("present", resolution.token().into())])),
        ("renderings", Value::Object(renderings)), ("probes", Value::Array(probes.into())), ("server", server), ("serverFault", fault),
        ("resolution", object([
            ("endpointFrom", resolution.endpoint_from.into()), ("tokenFrom", resolution.token_from.into()), ("instanceFrom", resolution.instance_from.into()),
            ("instanceRefused", resolution.instance_refused.clone().into()), ("factsGeneration", resolution.generation.into()), ("factsState", answer.state.into()),
        ])),
    ]))
}

#[cfg(test)]
#[path = "../🧪️tests/🖼️renderings/🦀️.rs"]
mod tests;
