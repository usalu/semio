//! 🌳️ How the tree of every worker differs from the tree of this machine, by the replica's own view comparison (the multiset difference of the sorted view lines each origin publishes with its digest) and the fleet verdict of each origin; nothing when this machine is not an origin of the store or attests no view.
//!
//! @see ../../🟦️.ts `readWorkerTreesV1`, ../../../../../🤝️shared-worktree/🩺️attest/🟦️.ts `fleetViewStatusV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor as Input, Read};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, LazyLock};

#[path = "⚖️judge/🦀️.rs"]
pub mod judge;

use judge::{cursor, cut, Cursor, Cut, Window, Windows};

static ATTEST: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../🤝️shared-worktree/🩺️attest/🧬️schema/🔣️.json")).expect("attestation schema"));

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut schema = ATTEST.clone();
    schema["$ref"] = format!("#/definitions/{definition}").into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("closed attestation schema")
}

static ATTESTATION: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Attestation"));
static RETIREMENT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Retirement"));

fn origin_name(name: &str) -> bool {
    name.len() <= 64 && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn document(directory: &Path, name: &str, maximum: u64) -> Option<String> {
    let file = directory.join(name);
    let metadata = std::fs::symlink_metadata(&file).ok()?;
    if !metadata.is_file() || metadata.len() > maximum { return None; }
    let mut bytes = Vec::new();
    std::fs::File::open(file).ok()?.take(maximum + 1).read_to_end(&mut bytes).ok()?;
    String::from_utf8(bytes).ok()
}

fn closed(validator: &OwnedJsonSchemaValidator, text: &str, origin: &str) -> Option<Json> {
    let (value, _) = validator.validate_document_with_control(text, &ValidationControl::default()).ok()?;
    if value["originId"].as_str() == Some(origin) { Json::parse(text) } else { None }
}

fn attestation(directory: &Path, origin: &str, maximum: u64) -> Option<Json> {
    let text = document(directory, "attest.json", maximum)?;
    if let Some(found) = closed(&ATTESTATION, &text, origin) { return Some(found); }
    let mut value: Value = serde_json::from_str(&text).ok()?;
    if value["version"] != 1 || value.get("guards").is_some() { return None; }
    let record = value.as_object_mut()?;
    record.insert("guards".into(), Value::Null);
    record.entry("latency").or_insert_with(|| ATTEST["definitions"]["UnobservedLatency"]["const"].clone());
    closed(&ATTESTATION, &value.to_string(), origin)?;
    value["legacy"] = Value::Bool(true);
    Json::parse(&value.to_string())
}

fn retirement(directory: &Path, origin: &str, maximum: u64) -> Option<Json> { closed(&RETIREMENT, &document(directory, "retired.json", maximum)?, origin) }

fn reference(ctx: &Context) -> String {
    if let Some(explicit) = ctx.env("SEMIO_FLEET_ORIGIN").filter(|value| origin_name(value)) { return explicit; }
    let env = |name: &str| ctx.env(name);
    let file = machine_state::path(&ctx.root, [".cache", "f", "machine.json"], &env);
    if let Some(id) = std::fs::read(file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|value| value["originId"].as_str().map(str::to_owned)).filter(|id| origin_name(id)) { return id; }
    let name: String = super::memory::machine_name().unwrap_or_default().chars().map(|character| if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') { character } else { '-' }).collect();
    let name: String = name.trim_start_matches(|character: char| !character.is_ascii_alphanumeric()).chars().take(64).collect();
    if name.is_empty() { "machine".to_owned() } else { name }
}

fn frames(run: impl FnOnce(mpsc::Sender<Value>) -> std::io::Result<()>) -> Option<Vec<Value>> {
    let (send, receive) = mpsc::channel();
    run(send).ok()?;
    Some(receive.into_iter().collect())
}

fn heads(store: &Path, origins: &[String]) -> std::io::Result<Option<Cut>> {
    let request = serde_json::to_vec(origins).map_err(std::io::Error::other)?;
    let found = replica::native::collect::published_heads(store.to_path_buf(), Input::new(request))?;
    if found["type"] != "heads" { return Ok(None); }
    Ok(found["heads"].as_object().map(|heads| heads.iter().map(|(origin, head)| (origin.clone(), (head["segment"].as_f64().unwrap_or(0.0), head["bytes"].as_f64().unwrap_or(0.0)))).collect()))
}

fn windows(store: &Path, cuts: &[Cut], live_heads: &Cut) -> Option<Windows> {
    let segments = ATTEST["definitions"]["GapReadPolicy"]["const"]["segments"].as_f64().unwrap_or(8.0);
    let all: Vec<&Cut> = cuts.iter().chain(std::iter::once(live_heads)).collect();
    let origins: BTreeSet<&String> = all.iter().flat_map(|cut| cut.keys()).collect();
    let mut ranges = Vec::new();
    let mut wanted: BTreeMap<String, (Cursor, Cursor)> = BTreeMap::new();
    for origin in origins {
        let at = |cut: &Cut| cut.get(origin).copied().unwrap_or((0.0, 0.0));
        let (mut start, mut to) = (at(all[0]), at(all[0]));
        let below = |left: Cursor, right: Cursor| left.0 < right.0 || left.0 == right.0 && left.1 < right.1;
        for cut in &all { let here = at(cut); if below(here, start) { start = here; } if below(to, here) { to = here; } }
        let Some(head) = live_heads.get(origin) else { continue };
        if below(start, to) && to.0 - start.0 < segments {
            ranges.push(json!({"origin":origin,"start":{"segment":start.0,"bytes":start.1},"to":{"segment":to.0,"bytes":to.1},"head":{"segment":head.0,"bytes":head.1}}));
            wanted.insert(origin.clone(), (start, to));
        }
    }
    if ranges.is_empty() { return Some(Windows::new()); }
    let request = json!({"ranges":ranges}).to_string();
    let base = store.join("v1").join("origins");
    let rows = frames(|send| replica::native::collect::gaps(base, Input::new(request), send))?;
    let mut pending: BTreeMap<String, Vec<(Cursor, String, f64)>> = BTreeMap::new();
    let mut found = Windows::new();
    for row in &rows {
        let origin = row["origin"].as_str().unwrap_or_default().to_owned();
        match row["type"].as_str() {
            Some("events") => pending.entry(origin).or_default().extend(row["events"].as_array().map(Vec::as_slice).unwrap_or_default().iter().map(|event| ((event["end"]["segment"].as_f64().unwrap_or(0.0), event["end"]["bytes"].as_f64().unwrap_or(0.0)), event["path"].as_str().unwrap_or_default().to_owned(), event["ms"].as_f64().unwrap_or(0.0)))),
            Some("window") if row["available"] == true => {
                let Some((from, to)) = wanted.get(&origin).copied() else { continue };
                found.insert(origin.clone(), Window { from, to, events: pending.remove(&origin).unwrap_or_default() });
            }
            _ => {}
        }
    }
    Some(found)
}

fn tree(reference: &str, difference: Option<&Value>, stale: bool, verdict: &str) -> Json {
    let count = |key: &str| Json::from(difference.map_or(0, |found| found[key].as_u64().unwrap_or(0)));
    Json::obj().with("reference", Json::from(reference)).with("files", count("files")).with("onlyThere", count("onlyThere")).with("onlyHere", count("onlyHere")).with("stale", Json::Bool(stale)).with("verdict", Json::from(verdict))
}

/// 🌳️ The tree of every worker with a published view against this machine's: `null` for a view that is missing or torn, no entry for an origin without a view; `None` when no comparison is possible.
pub fn read(ctx: &Context, store: &Path) -> Result<Option<BTreeMap<String, Json>>, String> {
    let mut failure = None;
    let result = (|| {
    let base: PathBuf = store.join("v1").join("origins");
    let mut origins: Vec<String> = std::fs::read_dir(&base).ok()?.filter_map(Result::ok).filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| origin_name(name)).collect();
    origins.sort();
    let (own, target) = (reference(ctx), ctx.origin.clone());
    if !origins.contains(&own) || target.as_deref() == Some(own.as_str()) || target.as_ref().is_some_and(|name| !origins.contains(name)) { return None; }
    let maximum = context::native::SCHEMA["definitions"]["NativeReplicaLagPolicy"]["const"]["maximumAttestationBytes"].as_u64().unwrap_or(262_144);
    let attestations: BTreeMap<String, Json> = origins.iter().filter_map(|origin| attestation(&base.join(origin), origin, maximum).map(|found| (origin.clone(), found))).collect();
    let retirements: BTreeMap<String, Json> = origins.iter().filter_map(|origin| retirement(&base.join(origin), origin, maximum).map(|found| (origin.clone(), found))).collect();
    let view = attestations.get(&own)?.at("view");
    if view.is_null() || !attestations[&own].is_defined("view") { return None; }
    let retired: BTreeSet<String> = retirements.iter().filter(|(_, row)| row.at("retired").flag()).map(|(origin, _)| origin.clone()).collect();
    let published = match heads(store, &origins) { Ok(heads) => heads?, Err(error) => { failure = Some(error.to_string()); return None; } }; 
    let now = ctx.now as f64;
    let mut cuts: Vec<Cut> = Vec::new();
    for item in attestations.values().filter(|item| item.at("sync").flag() && item.is_defined("checkpoints")) {
        for name in ["manifest", "git", "view"] {
            let checkpoint = item.at("checkpoints").at(name);
            if !item.at("checkpoints").is_defined(name) || !(((now - checkpoint.at("wallMs").num()) / 1000.0).floor() <= 60.0 && ((now - checkpoint.at("wallMs").num()) / 1000.0).floor() >= -30.0) { continue; }
            cuts.push(cut(checkpoint.at("cursors")));
            if checkpoint.is_defined("until") { cuts.push(cut(checkpoint.at("until"))); }
        }
    }
    let live_heads: Cut = published.iter().filter(|(origin, _)| !retired.contains(*origin)).map(|(origin, head)| (origin.clone(), *head)).collect();
    let found = if cuts.is_empty() { Windows::new() } else { windows(store, &cuts, &live_heads)? };
    let verdicts = judge::verdicts(now, &published, &attestations, &retired, &found);
    let targets: Vec<&String> = attestations.keys().filter(|origin| **origin != own && target.as_ref().is_none_or(|name| name == *origin) && !attestations[*origin].at("view").is_null() && !retired.contains(*origin)).collect();
    let identity = |origin: &str, digest: &Json| json!({"origin":origin,"digest":digest.text()});
    let request = json!({"workspace":ctx.root.to_string_lossy(),"reference":identity(&own, view.at("digest")),"targets":targets.iter().map(|origin| identity(origin, attestations[*origin].at("view").at("digest"))).collect::<Vec<_>>()}).to_string();
    let rows = frames(|send| context::native::collect_replica_views(store.to_path_buf(), Input::new(request), send))?;
    if !rows.iter().any(|row| row["type"] == "reference" && row["found"] == true) || rows.iter().any(|row| row["type"] == "complete" && row["complete"] != true) { return None; }
    let differences: BTreeMap<&str, &Value> = rows.iter().filter(|row| row["type"] == "view").filter_map(|row| Some((row["origin"].as_str()?, &row["difference"]))).collect();
    let stale = view.at("stale").flag();
    Some(attestations.iter().filter(|(origin, item)| **origin != own && target.as_ref().is_none_or(|name| name == *origin) && !item.at("view").is_null()).map(|(origin, _)| {
        let verdict = verdicts.get(origin).map_or("missing", String::as_str);
        let row = match differences.get(origin.as_str()) { Some(difference) if difference.is_null() => Json::Null, Some(difference) => tree(&own, Some(difference), stale, verdict), None => tree(&own, None, stale, verdict) };
        (origin.clone(), row)
    }).collect())
    })();
    match failure { Some(error) => Err(error), None => Ok(result) }
}
