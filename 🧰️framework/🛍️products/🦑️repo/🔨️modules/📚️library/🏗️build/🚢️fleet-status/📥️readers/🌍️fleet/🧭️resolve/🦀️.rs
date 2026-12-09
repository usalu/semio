//! 🧭️ Where the scheduler and the cache of the fleet are: the explicit variables first, then the local copy of the fleet facts, the same order as the TypeScript resolvers (no network, one small file).
//!
//! @see ../../../../🌐️remote-execution/🧭️endpoint/🟦️.ts, ../../../../🌐️remote-cache/🛰️fleet/🟦️.ts `resolveRemoteCacheV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use serde_json::Value;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🔣️policy.json")).expect("build policy"));

const KEPT_MILLISECONDS: f64 = 7.0 * 86_400_000.0;
const TOPOLOGY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json";

fn name(section: &str, key: &str) -> String { POLICY[section]["environment"][key].as_str().unwrap_or_default().to_owned() }

fn filled(ctx: &Context, variable: &str) -> Option<String> { ctx.env(variable).filter(|value| !value.is_empty()) }

/// 🏠️ The scheme and host of an `http` or `grpc` endpoint and the origin (`scheme://host:port`) it names.
pub fn origin(url: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("", url));
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    format!("{scheme}://{authority}")
}

/// 🏠️ The host of a URL.
pub fn host(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = match authority.strip_prefix('[') { Some(inner) => inner.split_once(']')?.0, None => authority.rsplit_once(':').map_or(authority, |(host, _)| host) };
    (!host.is_empty()).then(|| host.to_owned())
}

/// 🗃️ The local copy of the fleet facts (`.cache/f/cache-facts.json`), `None` when absent, invalid or older than seven days.
pub fn local_copy(ctx: &Context) -> Option<Json> {
    let env = |variable: &str| ctx.env(variable);
    let path = machine_state::path(&ctx.root, [".cache", "f", "cache-facts.json"], &env);
    let copy = Json::parse(&std::fs::read_to_string(path).ok()?)?;
    let facts = copy.at("facts");
    let sound = copy.at("version").num() == 1.0 && copy.at("fetchedAtMs").is_number() && copy.at("candidates").list().iter().all(|row| row.as_str().is_some())
        && facts.at("version").num() == 1.0 && facts.at("cache").at("instance").as_str().is_some() && facts.at("generation").is_number();
    (sound && (ctx.now as f64) - copy.at("fetchedAtMs").num() <= KEPT_MILLISECONDS).then_some(copy)
}

fn candidates(copy: &Json) -> Vec<String> { copy.at("candidates").list().iter().filter_map(|row| row.as_str().map(str::to_owned)).collect() }

/// 🧭️ The endpoint of the remote execution: the explicit variable, else the scheduler endpoint of the fleet facts.
pub fn execution_endpoint(ctx: &Context, copy: Option<&Json>) -> Option<String> {
    filled(ctx, &name("remoteExecution", "endpoint")).or_else(|| {
        let copy = copy?;
        copy.at("selectedExecution").as_str().filter(|_| copy.at("facts").is_defined("execution")).map(str::to_owned)
    })
}

fn declared_worker_port(ctx: &Context) -> Option<u64> {
    let env = |variable: &str| ctx.env(variable);
    let machine: Value = serde_json::from_slice(&std::fs::read(machine_state::path(&ctx.root, [".cache", "f", "machine.json"], &env)).ok()?).ok()?;
    let topology: Value = serde_json::from_slice(&std::fs::read(ctx.root.join(TOPOLOGY)).ok()?).ok()?;
    topology["groups"].as_array()?.iter().find(|group| group["id"] == machine["groupId"])?["ports"]["worker"].as_u64()
}

/// 🗓️ The worker and load API of the scheduler: the explicit variable, else the host of the endpoint on the worker port that the environment, the topology row of the group or the policy declares; `None` when the endpoint is not a URL.
pub fn scheduler_url(ctx: &Context, endpoint: &str) -> Option<String> {
    if let Some(explicit) = filled(ctx, &name("remoteExecution", "scheduler")) { return Some(explicit); }
    let named: Option<Vec<u64>> = ctx.env("SEMIO_REMOTE_EXECUTION_PORTS").map(|text| text.split(',').map(|part| part.parse::<u64>().unwrap_or(u64::MAX)).collect());
    let port = match named { Some(ports) if ports.len() == 2 && ports.iter().all(|port| *port <= 65535) => ports[1], _ => declared_worker_port(ctx).or_else(|| POLICY["remoteExecution"]["server"]["workerPort"].as_u64())? };
    let converted = endpoint.replacen("grpc:", "http:", 1).replacen("grpcs:", "https:", 1);
    let scheme = converted.split_once("://")?.0.to_owned();
    let host = host(&converted)?;
    Some(format!("{scheme}://{}:{port}", if host.contains(':') { format!("[{host}]") } else { host }))
}

/// 🔐️ The bearer token of the scheduler workers, from its variable.
pub fn worker_token(ctx: &Context) -> Option<String> { filled(ctx, &name("remoteExecution", "workerToken")) }

/// 🗄️ The remote cache of this process.
pub struct Cache { pub endpoint: String, pub instance: String, pub token: Option<String>, pub explicit: Option<String> }

/// 🗄️ Resolves the remote cache: the environment field by field, then the fleet facts of the local copy; `None` means the remote cache is off.
pub fn cache(ctx: &Context, copy: Option<&Json>) -> Option<Cache> {
    let (pointer_name, instance_name) = (name("remoteCache", "endpoint"), name("remoteCache", "instance"));
    let (pointer, own_instance) = (filled(ctx, &pointer_name), filled(ctx, &instance_name));
    let override_set = filled(ctx, "SEMIO_REMOTE_CACHE_ENDPOINT_OVERRIDE").is_some();
    let listed = copy.map(candidates).unwrap_or_default();
    let superseded = pointer.as_ref().is_some_and(|pointer| !listed.is_empty() && !override_set && !listed.iter().any(|endpoint| origin(endpoint) == origin(pointer)));
    let explicit = if superseded { None } else { pointer.clone() };
    let facts = copy.map(|copy| copy.at("facts"));
    let refused = facts.and_then(|facts| own_instance.as_ref().filter(|value| value.as_str() != facts.at("cache").at("instance").text() && !override_set));
    let mut endpoint = pointer.clone();
    let mut instance = own_instance.clone();
    if let (Some(copy), Some(facts)) = (copy, facts) {
        if explicit.is_none() { endpoint = copy.at("selectedEndpoint").as_str().map(str::to_owned).or_else(|| listed.first().cloned()); }
        if own_instance.is_none() || refused.is_some() { instance = Some(facts.at("cache").at("instance").text().to_owned()); }
    }
    let endpoint = endpoint?;
    let token_name = filled(ctx, &name("remoteCache", "tokenEnvironment")).unwrap_or_else(|| POLICY["remoteCache"]["defaults"]["tokenEnvironment"].as_str().unwrap_or_default().to_owned());
    Some(Cache { endpoint, instance: instance.unwrap_or_else(|| POLICY["remoteCache"]["defaults"]["instance"].as_str().unwrap_or("main").to_owned()), token: filled(ctx, &token_name), explicit })
}

/// 🗃️ The cache endpoints, the scheduler endpoint and the transport the local copy names.
pub struct Named { pub candidates: Vec<String>, pub execution: Option<String>, pub has_execution: bool, pub sealed: bool, pub group: String }

/// 🗃️ What the local copy names.
pub fn named(copy: Option<&Json>) -> Named {
    match copy {
        Some(copy) => Named { candidates: candidates(copy), execution: copy.at("selectedExecution").as_str().map(str::to_owned), has_execution: copy.at("facts").is_defined("execution"), sealed: copy.at("facts").at("cache").at("transport").text() == "sealed", group: copy.at("facts").at("group").text().to_owned() },
        None => Named { candidates: Vec::new(), execution: None, has_execution: false, sealed: false, group: String::new() },
    }
}

/// 🧭️ Whether the fleet facts name a URL: a cache endpoint, the scheduler, or another port of their hosts.
pub fn names(named: &Named, url: &str) -> bool {
    let where_ = origin(url);
    named.candidates.iter().any(|endpoint| origin(endpoint) == where_)
        || named.execution.as_ref().is_some_and(|execution| origin(execution) == where_ || host(execution) == host(url))
        || named.has_execution && named.candidates.iter().any(|endpoint| host(endpoint) == host(url))
}

/// 🛰️ The request of the fleet view of the cache status, from the cache server schema.
pub fn status_path() -> String {
    static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🌐️remote-cache/🖥️server/🧬️schema/🔣️.json")).expect("cache server schema"));
    let request = &SCHEMA["definitions"]["FleetStatusRequest"]["const"];
    format!("{}?{}={}", request["path"].as_str().unwrap_or("/status"), request["parameter"].as_str().unwrap_or("view"), request["value"].as_str().unwrap_or("fleet"))
}
