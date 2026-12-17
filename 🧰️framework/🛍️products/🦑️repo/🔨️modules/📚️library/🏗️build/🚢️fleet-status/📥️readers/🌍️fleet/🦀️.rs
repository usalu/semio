//! 🌍️ The fleet: the machines with their load, pressure, queue, worker and offload counters from the scheduler of remote execution, and the counters and claims of the cache server; nothing while no scheduler is published.
//!
//! The scheduler and the cache answer only to requests signed with the fleet identity of this machine; the signer, the HTTP client and the assembly of the fact are native (no TypeScript child), checked against the vectors and fixtures of the TypeScript twin. The sealed transport (`transport: sealed` in the facts) has its own envelope and is not read natively: the source then fails with a named reason.
//!
//! @see ../../../🌐️remote-execution/🚢️status/🟦️.ts `readRemoteExecutionFleetFactsV1`

#![cfg_attr(windows, feature(windows_by_handle))]

use context::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_http::Failure;
use semio_framework_repo_fleet_identity::signer::Audience;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::text::fill;

#[path = "🧭️resolve/🦀️.rs"]
mod resolve;
#[path = "✍️fetch/🦀️.rs"]
mod fetch;
#[path = "🧮️assemble/🦀️.rs"]
mod assemble;
#[path = "🔑️keys/🦀️.rs"]
mod keys;
#[path = "🌳️tree/🦀️.rs"]
mod tree;

const MAXIMUM_TABLE_BYTES: usize = 16 * 1024 * 1024;
const MAXIMUM_STATUS_BYTES: usize = 16 * 1024 * 1024;
const SAMPLE_PARALLEL: usize = 8;

/// 📋️ Observes the same live scheduler roster used for named admission.
pub fn scheduler_roster(ctx: &Context) -> Result<serde_json::Value, &'static str> {
    let copy = resolve::local_copy(ctx);
    let endpoint = resolve::execution_endpoint(ctx, copy.as_ref()).ok_or("unavailable")?;
    let scheduler = resolve::scheduler_url(ctx, &endpoint).ok_or("unavailable")?;
    let cache = resolve::cache(ctx, copy.as_ref());
    let fetcher = fetch::Fetcher::new(ctx, resolve::named(copy.as_ref()), cache.as_ref());
    let response = fetcher.execution_observation(&format!("{}/status", scheduler.trim_end_matches('/')), MAXIMUM_STATUS_BYTES)
        .map_err(|failure| if matches!(failure, Failure::TooLarge) { "invalid" } else { "unavailable" })?;
    if !(200..300).contains(&response.status) { return Err("unavailable"); }
    let body: serde_json::Value = serde_json::from_slice(&response.body).map_err(|_| "invalid")?;
    Ok(body.get("workers").cloned().unwrap_or_default())
}

/// 🚨️ The text of a cache fault in the chosen language.
pub fn fault_text(language: &str, fault: &Json) -> String {
    let kind = fault.at("kind").text();
    if kind == "http" { fill(language, "error.cache-http", &[("status", fault.at("status").show())]) } else { fill(language, &format!("error.cache-{kind}"), &[]) }
}

fn reason(ctx: &Context, failure: &Failure) -> String {
    match failure {
        Failure::Cancelled => ctx.timeout(),
        Failure::Unsupported => "the endpoint is neither an http nor an https URL / der Endpunkt ist weder eine http- noch eine https-URL".to_owned(),
        Failure::TooLarge => "the answer is larger than the bound / die Antwort ist größer als die Grenze".to_owned(),
        Failure::Unavailable(text) => text.clone(),
    }
}

fn cache_answer(ctx: &Context, fetcher: &fetch::Fetcher<'_>, cache: Option<&resolve::Cache>) -> (Json, Option<assemble::Fault>) {
    let Some(cache) = cache else { return (Json::obj(), None) };
    let url = format!("{}{}", cache.endpoint.trim_end_matches('/'), resolve::status_path());
    match fetcher.get(&url, "cache-read", Audience::Cache, &[], MAXIMUM_STATUS_BYTES) {
        Ok(response) => assemble::cache_facts(Ok((response.status, &response.body))),
        Err(Failure::TooLarge) => assemble::cache_facts(Err(assemble::Fault::Malformed)),
        Err(_) => { let _ = ctx; assemble::cache_facts(Err(assemble::Fault::Unavailable)) }
    }
}

fn key_comparison(fetcher: &fetch::Fetcher<'_>, cache: Option<&resolve::Cache>, table: &Json) -> Option<Json> {
    let cache = cache?;
    let base = format!("{}/{}/cas/", cache.endpoint.trim_end_matches('/'), cache.instance);
    let refs: Vec<(String, String)> = table.at("machines").list().iter().filter(|row| row.at("counters").is_defined("keySamples")).map(|row| (row.at("origin").text().to_owned(), row.at("counters").at("keySamples").at("blob").text().to_owned())).collect();
    let mut blobs: Vec<&str> = Vec::new();
    for (_, blob) in &refs { if !blobs.contains(&blob.as_str()) { blobs.push(blob); } }
    let mut loaded: Vec<(&str, Json)> = Vec::new();
    for group in blobs.chunks(SAMPLE_PARALLEL) {
        let read: Vec<Option<Json>> = std::thread::scope(|scope| {
            let base = &base;
            let jobs: Vec<_> = group.iter().map(|blob| scope.spawn(move || {
                let response = fetcher.get(&format!("{base}{blob}"), "cache-read", Audience::Cache, &[], keys::maximum_bytes()).ok().filter(|response| response.status == 200)?;
                keys::document_of(blob, &response.body)
            })).collect();
            jobs.into_iter().map(|job| job.join().unwrap_or(None)).collect()
        });
        for (blob, document) in group.iter().zip(read) { if let Some(document) = document { loaded.push((blob, document)); } }
    }
    if loaded.is_empty() { return None; }
    let found: Vec<(String, Json)> = refs.iter().filter_map(|(origin, blob)| loaded.iter().find(|(name, _)| name == blob).map(|(_, document)| (origin.clone(), document.clone()))).collect();
    Some(keys::compare(&found))
}

/// 📥️ The `fleet` fact; every request is bounded by the budget of the context and stops with its cancellation.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let copy = resolve::local_copy(ctx);
    let Some(endpoint) = resolve::execution_endpoint(ctx, copy.as_ref()) else { return Ok(Json::obj()) };
    let named = resolve::named(copy.as_ref());
    let cache = resolve::cache(ctx, copy.as_ref());
    let fetcher = fetch::Fetcher::new(ctx, named, cache.as_ref());
    let scheduler = resolve::scheduler_url(ctx, &endpoint).ok_or_else(|| format!("The scheduler endpoint is not a URL: {endpoint}"))?;
    let headers: Vec<(String, String)> = resolve::worker_token(ctx).map(|token| vec![("authorization".to_owned(), format!("Bearer {token}"))]).unwrap_or_default();
    let response = fetcher.get(&format!("{}/v1/fleet/load", scheduler.trim_end_matches('/')), "submit", Audience::Execution, &headers, MAXIMUM_TABLE_BYTES).map_err(|failure| reason(ctx, &failure))?;
    if !(200..300).contains(&response.status) { return Err(format!("The scheduler answered {}", response.status)); }
    let table = std::str::from_utf8(&response.body).ok().and_then(Json::parse).ok_or_else(|| "The scheduler answered no JSON".to_owned())?;
    if let Some(problem) = assemble::load_problem(&table) { return Err(format!("Closed fleet load required: {problem}")); }
    let env = |name: &str| ctx.env(name);
    let memory = machine_state::path(&ctx.root, [".cache", "f", "fleet-sidecar-closure.json"], &env);
    let ((cache_facts, fault), compared, code) = std::thread::scope(|scope| {
        let keys_job = scope.spawn(|| key_comparison(&fetcher, cache.as_ref(), &table));
        let tree_job = scope.spawn(|| tree::tree_code(&ctx.root, &memory));
        let answered = cache_answer(ctx, &fetcher, cache.as_ref());
        (answered, keys_job.join().unwrap_or(None), tree_job.join().unwrap_or(None))
    });
    let facts = Json::obj().with("fleet", assemble::fleet_fact(&scheduler, &table, cache_facts, compared, code));
    match fault {
        Some(fault) => { ctx.publish(facts); Err(fault_text(&ctx.language, &fault.json())) }
        None => Ok(facts),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
