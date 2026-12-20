//! 🪞️ The head divergence self-check of the fleet, the Rust side of `./🟨️.mjs` over the same fixture: the bounded summary of the heads of a manifest that the daemon publishes at `origins/<origin>/heads.json`, the relation of two cuts, the comparison of two records at their cuts, the findings of a set of records and the verdict of the coordinator on a repair.
//! @see ./🧬️schema/🔣️.json
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("heads schema")["definitions"]["Policy"]["const"].clone());

fn limit(name: &str) -> usize { POLICY[name].as_u64().unwrap_or(0) as usize }

/// 📐️ The policy of the self-check (`Policy` of the schema).
pub fn policy() -> &'static Value { &POLICY }

fn fnv32(bytes: &[u8]) -> u32 { bytes.iter().fold(0x811c_9dc5u32, |hash, byte| (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193)) }

fn fmix32(value: u32) -> u32 {
    let mut hash = value;
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae35);
    hash ^ (hash >> 16)
}

/// 🔢️ The 32-bit FNV-1a hash of a text as eight hex characters.
pub fn fnv32_hex(text: &str) -> String { format!("{:08x}", fnv32(text.as_bytes())) }

/// 🪣️ The bucket of a path: the low eight bits of the 32-bit FNV-1a hash over its UTF-8 bytes.
pub fn bucket_of(path: &str) -> usize { fnv32(path.as_bytes()) as usize & (limit("bucketCount") - 1) }

/// 🧮️ The term of one head: the avalanche of the FNV-1a hash of `path NUL hlc`.
pub fn term(path: &str, hlc: &str) -> u32 { fmix32(fnv32(format!("{path}\0{hlc}").as_bytes())) }

/// 🌳️ The root over the text of the buckets: the 64-bit FNV-1a hash as sixteen hex characters.
pub fn root_of(buckets: &str) -> String { format!("{:016x}", buckets.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))) }

/// 🧾️ The summary of the heads `rows` (`(path, hlc)` of every live shared path): the number of rows, the buckets (xor of the terms, 8 hex characters each), their root, the sample of the newest `sample_limit` heads (newest hlc first, then path; paths beyond `maximumPathBytes` are never listed) and its floor (the oldest hlc of a full sample, else empty).
pub fn summary<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>, sample_limit: usize) -> Value {
    let mut cells = vec![0u32; limit("bucketCount")];
    let (mut count, mut listed) = (0u64, Vec::new());
    for (path, hlc) in rows {
        count += 1;
        cells[bucket_of(path)] ^= term(path, hlc);
        if path.len() <= limit("maximumPathBytes") { listed.push((path, hlc)); }
    }
    let buckets: String = cells.iter().map(|cell| format!("{cell:08x}")).collect();
    let newest = |left: &(&str, &str), right: &(&str, &str)| right.1.cmp(left.1).then(left.0.cmp(right.0));
    let full = listed.len() > sample_limit;
    if full { listed.select_nth_unstable_by(sample_limit - 1, newest); listed.truncate(sample_limit); }
    listed.sort_by(newest);
    json!({"rows": count, "root": root_of(&buckets), "buckets": buckets, "floor": if full { listed.last().map_or("", |row| row.1) } else { "" }, "sample": listed.iter().map(|(path, hlc)| json!({"path": path, "hlc": hlc})).collect::<Vec<_>>()})
}

fn position(cut: &Value, origin: &str) -> (u64, u64) { (cut[origin]["segment"].as_u64().unwrap_or(0), cut[origin]["bytes"].as_u64().unwrap_or(0)) }

/// ✂️ How the cut `left` stands to the cut `right` (a missing origin counts from zero): `equal`, `ahead`, `behind` or `apart`.
pub fn relation(left: &Value, right: &Value) -> &'static str {
    let origins: std::collections::BTreeSet<&String> = left.as_object().into_iter().chain(right.as_object()).flat_map(|map| map.keys()).collect();
    let (mut ahead, mut behind) = (false, false);
    for origin in origins {
        let (one, two) = (position(left, origin), position(right, origin));
        if one > two { ahead = true; } else if one < two { behind = true; }
    }
    match (ahead, behind) { (true, true) => "apart", (true, false) => "ahead", (false, true) => "behind", _ => "equal" }
}

fn place<'a>(record: &'a Value, path: &str) -> (&'static str, Option<&'a str>) {
    match record["sample"].as_array().and_then(|rows| rows.iter().find(|row| row["path"] == path)) {
        Some(row) => ("head", row["hlc"].as_str()),
        None => if record["floor"].as_str().unwrap_or("").is_empty() { ("none", None) } else { ("below", record["floor"].as_str()) },
    }
}

/// 🔬️ Compares the record `other` with the `reference` at their cuts (see `headsCompareV1`): equal cuts must hold equal heads, a record that is ahead must hold no older head than the reference lists, a record that is behind or apart is not judged. The rows are at most `maximum_paths`, sorted by path.
pub fn compare(reference: &Value, other: &Value, maximum_paths: usize) -> Value {
    let kind = relation(&other["cursors"], &reference["cursors"]);
    if kind == "behind" || kind == "apart" { return json!({"relation": kind, "verdict": "unsettled", "buckets": [], "paths": []}); }
    let mut buckets: Vec<usize> = Vec::new();
    if kind == "equal" {
        if reference["root"] == other["root"] { return json!({"relation": kind, "verdict": "same", "buckets": [], "paths": []}); }
        let width = limit("bucketHexWidth");
        let (one, two) = (reference["buckets"].as_str().unwrap_or(""), other["buckets"].as_str().unwrap_or(""));
        buckets = (0..limit("bucketCount")).filter(|at| one.get(at * width..(at + 1) * width) != two.get(at * width..(at + 1) * width)).collect();
    }
    let mut names: std::collections::BTreeSet<&str> = reference["sample"].as_array().into_iter().flatten().filter_map(|row| row["path"].as_str()).collect();
    if kind == "equal" { names.extend(other["sample"].as_array().into_iter().flatten().filter_map(|row| row["path"].as_str())); }
    let mut paths = Vec::new();
    for path in names {
        if kind == "equal" && !buckets.contains(&bucket_of(path)) { continue; }
        let ((side, left), (found, right)) = (place(reference, path), place(other, path));
        let differs = if kind == "equal" {
            match (side, found) { ("head", "head") => left != right, ("head", "none") | ("none", "head") => true, ("head", "below") => left > right, ("below", "head") => right > left, _ => false }
        } else { side == "head" && match found { "head" => right < left, "below" => left > right, _ => false } };
        if differs { paths.push(json!({"path": path, "reference": if side == "head" { json!(left) } else { Value::Null }, "other": if found == "head" { json!(right) } else { Value::Null }, "bound": if side == "below" { json!("reference") } else if found == "below" { json!("other") } else { Value::Null }})); }
    }
    paths.truncate(maximum_paths);
    json!({"relation": kind, "verdict": if kind == "equal" || !paths.is_empty() { "diverged" } else { "same" }, "buckets": buckets, "paths": paths})
}

fn cut_key(record: &Value) -> String { serde_json::to_string(&record["cursors"].as_object().map(|map| map.iter().map(|(origin, at)| (origin.clone(), (at["segment"].as_u64(), at["bytes"].as_u64()))).collect::<BTreeMap<_, _>>())).unwrap_or_default() }

/// 🗳️ The record the members of a group are judged against: the one whose root most records share, only when at least two share it and no other root has as many; the first of them by origin.
pub fn majority<'a>(group: &[&'a Value]) -> Option<&'a Value> {
    let mut tally: BTreeMap<&str, usize> = BTreeMap::new();
    for record in group { *tally.entry(record["root"].as_str().unwrap_or("")).or_default() += 1; }
    let mut ranked: Vec<(&str, usize)> = tally.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));
    if ranked.first()?.1 < 2 || ranked.get(1).is_some_and(|second| second.1 == ranked[0].1) { return None; }
    let mut members: Vec<&&Value> = group.iter().filter(|record| record["root"] == ranked[0].0).collect();
    members.sort_by(|left, right| left["originId"].as_str().cmp(&right["originId"].as_str()));
    members.first().map(|record| **record)
}

/// 🧭️ The findings of a set of records `{originId, wallMs, cursors, root, buckets, floor, sample}` at `now_ms` (see `headsFindingsV1`): records older than `freshMilliseconds` are ignored, every worker is judged against the authority record, or against the majority of the records at its own cut when there is no authority record or it does not settle the worker; only `diverged` verdicts are returned, sorted by worker.
pub fn findings(records: &[Value], now_ms: u64, authorities: &[String], maximum_paths: usize) -> Vec<Value> {
    let fresh_ms = POLICY["freshMilliseconds"].as_u64().unwrap_or(0);
    let mut fresh: Vec<&Value> = records.iter().filter(|record| record["wallMs"].as_u64().is_some_and(|wall| now_ms.abs_diff(wall) <= fresh_ms)).collect();
    fresh.sort_by(|left, right| left["originId"].as_str().cmp(&right["originId"].as_str()));
    let mut groups: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for record in &fresh { groups.entry(cut_key(record)).or_default().push(record); }
    let authority = fresh.iter().find(|record| authorities.iter().any(|name| record["originId"] == name.as_str())).copied();
    let mut out = Vec::new();
    for record in &fresh {
        if authority.is_some_and(|head| std::ptr::eq(head, *record)) { continue; }
        let (mut reference, mut against) = (authority, "authority");
        let mut result = authority.map(|head| compare(head, record, maximum_paths));
        if result.as_ref().is_none_or(|found| found["verdict"] == "unsettled") {
            reference = majority(&groups[&cut_key(record)]);
            against = "majority";
            result = reference.filter(|head| !std::ptr::eq(*head, *record)).map(|head| compare(head, record, maximum_paths));
        }
        let (Some(head), Some(found)) = (reference, result) else { continue };
        if found["verdict"] == "diverged" { out.push(json!({"worker": record["originId"], "against": against, "reference": head["originId"], "verdict": "diverged", "buckets": found["buckets"], "paths": found["paths"]})); }
    }
    out
}

/// 🚫️ Whether a path is never repaired: not a plain relative path, a lock file or inside a closed prefix.
pub fn excluded(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\0') || path.contains('\\') || path.split('/').any(|part| part.is_empty() || part == "." || part == "..") { return true; }
    let name = path.rsplit('/').next().unwrap_or(path);
    POLICY["excludedNames"].as_array().into_iter().flatten().any(|each| each == name) || POLICY["excludedPrefixes"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|prefix| path.starts_with(prefix))
}

/// ⚖️ The verdict of the coordinator on one finding (see `headsHealVerdictV1`): `republish` only when every condition holds, else the first reason that forbids it.
pub fn heal_verdict(input: &Value) -> &'static str {
    if excluded(input["path"].as_str().unwrap_or("")) { return "excluded"; }
    if !matches!(input["relation"].as_str(), Some("equal" | "ahead")) { return "unsettled"; }
    if input["referenceSha"].is_null() { return "no-head"; }
    if input["otherSha"].is_null() { return "unknown"; }
    if input["otherSha"] == input["referenceSha"] { return "same"; }
    if input["file"] != input["referenceSha"] { return "moved"; }
    if input["older"] != "ok" { return "not-older"; }
    if input["attested"] != "ok" { return "unattested"; }
    if input["attempts"].as_u64().unwrap_or(0) >= POLICY["maximumAttempts"].as_u64().unwrap_or(0) { return "exhausted"; }
    if let Some(last) = input["lastMs"].as_u64() { if input["nowMs"].as_u64().unwrap_or(0).saturating_sub(last) < POLICY["cooldownMilliseconds"].as_u64().unwrap_or(0) { return "cooling"; } }
    "republish"
}

/// 📮️ The closed record `Heads` of the attest schema for the heads of one replica: the summary with its origin, stamp and cut.
pub fn record(origin: &str, wall_ms: u64, cursors: Value, summary: Value) -> Value {
    let mut map: Map<String, Value> = summary.as_object().cloned().unwrap_or_default();
    map.insert("version".into(), json!(1));
    map.insert("originId".into(), json!(origin));
    map.insert("wallMs".into(), json!(wall_ms));
    map.insert("cursors".into(), cursors);
    Value::Object(map)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
