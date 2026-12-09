//! ⚖️ The pure fleet verdict: the attestations of the origins are compared at the cuts of their checkpoints, the outliers are named and each origin gets one verdict. Twin of `judgeFleetV1`, `compareCheckpointsV1` and `separateOutliersV1` of `../🟦️.ts`; both play the verdict and agreement vectors of `../🧪️tests/🧫️fixtures/🔣️.json`.
//! @see ../🟦️.ts

use crate::gap::{cut_from_value, gap_between, oldest_unseen, Cursor, Cut, Span, Windows};
use semio_framework_replica_book::terms::BUCKETS;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// 🕰️ An attestation is fresh for this many seconds.
pub const FRESH_SECONDS: i64 = 60;
/// 🕰️ An attestation more than this many seconds in the reader's future is not fresh.
pub const SKEW_SECONDS: i64 = 30;

fn utf16(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn recent_at(now: u64, wall: u64) -> bool { let raw = (now as i64 - wall as i64).div_euclid(1000); raw <= FRESH_SECONDS && raw >= -SKEW_SECONDS }

const FIELDS: [&str; 12] = ["code", "manifest", "head.commit", "indexTree", "view.digest", "guards.pins", "guards.infoExclude", "guards.caseIgnore", "guards.caseMismatch", "guards.trackedIgnored", "guards.trackedRefused", "guards.modeMismatch"];
const COMPARED: [&str; 4] = ["manifest", "head.commit", "indexTree", "view.digest"];

fn value_of(attestation: &Value, field: &str) -> Option<String> {
    let text = |value: &Value| match value { Value::Null => None, Value::String(text) => Some(text.clone()), other => Some(other.to_string()) };
    match field {
        "code" => text(&attestation["code"]),
        "manifest" => text(&attestation["manifest"]),
        "head.commit" => text(&attestation["head"]["commit"]),
        "indexTree" => text(&attestation["indexTree"]),
        "view.digest" => text(&attestation["view"]["digest"]),
        _ => { if attestation["guards"].is_null() { None } else { text(&attestation["guards"][&field[7..]]) } }
    }
}

fn majority(values: &[String]) -> Option<String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for value in values { *counts.entry(value).or_default() += 1; }
    let mut rows: Vec<(&str, usize)> = counts.into_iter().collect();
    rows.sort_by(|left, right| utf16(left.0, right.0));
    let (mut best, mut most) = (None, 0);
    for (value, count) in rows { if count > most { best = Some(value.to_owned()); most = count; } }
    best
}

fn failures<'a>(attestation: &'a Value) -> &'a [Value] { attestation["failures"].as_array().map_or(&[], Vec::as_slice) }

fn recent_failure<'a>(attestation: &'a Value, wanted: &dyn Fn(&str) -> bool) -> Option<&'a Value> {
    let wall = attestation["wallMs"].as_i64().unwrap_or(0);
    failures(attestation).iter().find(|failure| failure["kind"].as_str().is_some_and(wanted) && wall - failure["lastMs"].as_i64().unwrap_or(0) < 120_000)
}

fn broken_reason(attestation: &Value) -> Option<String> { recent_failure(attestation, &|kind| kind.starts_with("git-broken-")).map(|failure| failure["kind"].as_str().unwrap()[11..].to_owned()) }

fn stage_reason(attestation: &Value) -> Option<String> {
    let unknown = attestation["indexTree"].is_null();
    recent_failure(attestation, &|kind| kind.starts_with("stage-") && (unknown || !kind.starts_with("stage-observe-"))).map(|failure| failure["kind"].as_str().unwrap()[6..].to_owned())
}

fn warning(origin: &str, kind: &str, detail: String) -> Value { json!({"originId": origin, "kind": kind, "detail": detail}) }

fn clip(text: &str, units: usize) -> String { let mut out = String::new(); let mut used = 0; for letter in text.chars() { used += letter.len_utf16(); if used > units { break; } out.push(letter); } out }

fn capabilities(origins: &[String], attestations: &BTreeMap<String, Value>) -> Vec<Value> {
    let mut warnings = Vec::new();
    let measured: Vec<&String> = origins.iter().filter(|origin| !attestations[*origin]["guards"].is_null()).collect();
    let version = |origin: &String| attestations[origin]["guards"]["version"].as_str().unwrap_or("-").to_owned();
    let volume = |origin: &String| { let found = &attestations[origin]["guards"]["volume"]; format!("case={} normalisation={}", if found["caseInsensitive"] == true { "insensitive" } else { "sensitive" }, if found["normalisationInsensitive"] == true { "insensitive" } else { "sensitive" }) };
    let usual = majority(&measured.iter().map(|origin| version(origin)).collect::<Vec<_>>());
    let common = majority(&measured.iter().map(|origin| volume(origin)).collect::<Vec<_>>());
    for origin in &measured {
        let guards = &attestations[*origin]["guards"];
        if Some(version(origin)) != usual { warnings.push(warning(origin, "git-version", version(origin))); }
        if Some(volume(origin)) != common { warnings.push(warning(origin, "volume", volume(origin))); }
        if guards["overBudget"].as_u64().unwrap_or(0) > 0 { warnings.push(warning(origin, "over-budget", guards["overBudget"].to_string())); }
        if guards["volume"]["symlinks"] != true && guards["links"].as_u64().unwrap_or(0) > 0 { warnings.push(warning(origin, "symlinks", guards["links"].to_string())); }
    }
    for origin in origins { let item = &attestations[origin]; if item["legacy"] == true { warnings.push(warning(origin, "guards-unknown", clip(item["code"].as_str().unwrap_or(""), 12))); } }
    for (name, kind, window) in [("blob-wanted", "blobs", 120_000), ("blocked-disk-short", "disk-short", 120_000), ("apply-stalled", "apply-stalled", 21_600_000), ("storagekit-wedged", "storagekit-wedged", 1_200_000)] {
        for origin in origins {
            let item = &attestations[origin];
            let wall = item["wallMs"].as_i64().unwrap_or(0);
            if let Some(found) = failures(item).iter().find(|failure| failure["kind"] == name && wall - failure["lastMs"].as_i64().unwrap_or(0) < window) { warnings.push(warning(origin, kind, found["count"].to_string())); }
        }
    }
    for origin in origins { let fallback = &attestations[origin]["fallback"]; if fallback.is_object() { warnings.push(warning(origin, "code-fallback", clip(&format!("{}: {}", fallback["source"].as_str().unwrap_or(""), fallback["reason"].as_str().unwrap_or("")), 200))); } }
    warnings
}

/// 🔬️ One value compared: the field, the bucket (`-1` for a whole value), both sides and whether they are the same.
pub struct Item { pub field: &'static str, pub bucket: i64, pub left: String, pub right: String, pub same: bool }

/// 🔬️ Every value compared and the components that could be decided.
pub struct Comparison { pub items: Vec<Item>, pub known: BTreeSet<&'static str> }

fn slice(buckets: &str, bucket: usize) -> String { buckets.chars().skip(bucket * 4).take(4).collect() }

fn span_of(checkpoint: &Value) -> Span { let from = cut_from_value(&checkpoint["cursors"]); let to = if checkpoint["until"].is_object() { cut_from_value(&checkpoint["until"]) } else { from.clone() }; Span { from, to } }

fn mask_buckets(mask: &str) -> BTreeSet<usize> { (0..BUCKETS).filter(|bucket| mask.len().checked_sub(1 + bucket / 4).and_then(|at| mask.as_bytes().get(at)).and_then(|digit| (*digit as char).to_digit(16)).is_some_and(|nibble| (nibble >> (bucket % 4)) & 1 == 1)).collect() }

/// 🔬️ Compares two workers at the cuts of their checkpoints, component by component.
pub fn compare_checkpoints(left: &Value, right: &Value, now: u64, windows: &Windows) -> Comparison {
    let (mut items, mut known) = (Vec::new(), BTreeSet::new());
    let spread = |items: &mut Vec<Item>, field: &'static str, skip: &BTreeSet<usize>, one: &str, two: &str| for bucket in 0..BUCKETS { if !skip.contains(&bucket) { let (a, b) = (slice(one, bucket), slice(two, bucket)); items.push(Item { field, bucket: bucket as i64, same: a == b, left: a, right: b }); } };
    let wall = |value: &Value| value["wallMs"].as_u64().unwrap_or(0);
    let (one, two) = (&left["manifest"], &right["manifest"]);
    if one.is_object() && two.is_object() && recent_at(now, wall(one)) && recent_at(now, wall(two)) {
        if let Some(gap) = gap_between(&span_of(one), &span_of(two), windows) {
            if gap.events == 0 || gap.buckets.len() < BUCKETS { known.insert("manifest"); spread(&mut items, "manifest", &gap.buckets, one["buckets"].as_str().unwrap_or(""), two["buckets"].as_str().unwrap_or("")); }
        }
    }
    let (first, second) = (&left["git"], &right["git"]);
    if first.is_object() && second.is_object() && recent_at(now, wall(first)) && recent_at(now, wall(second)) {
        if let Some(gap) = gap_between(&span_of(first), &span_of(second), windows).filter(|gap| !gap.git) {
            let text = |value: &Value| value.as_str().unwrap_or("-").to_owned();
            items.push(Item { field: "head.commit", bucket: -1, left: text(&first["head"]), right: text(&second["head"]), same: first["head"] == second["head"] });
            if (!first["indexTree"].is_null() || first["head"].is_null()) && (!second["indexTree"].is_null() || second["head"].is_null()) {
                known.insert("git");
                items.push(Item { field: "indexTree", bucket: -1, left: text(&first["indexTree"]), right: text(&second["indexTree"]), same: first["indexTree"] == second["indexTree"] });
            }
        }
    }
    let (above, below) = (&left["view"], &right["view"]);
    if !above.is_object() || !below.is_object() { known.insert("view"); }
    else if recent_at(now, wall(above)) && recent_at(now, wall(below)) {
        if let Some(gap) = gap_between(&span_of(above), &span_of(below), windows).filter(|gap| !gap.git) {
            let mut skip = gap.buckets.clone();
            skip.extend(mask_buckets(above["pending"].as_str().unwrap_or("")));
            skip.extend(mask_buckets(below["pending"].as_str().unwrap_or("")));
            if skip.len() < BUCKETS { known.insert("view"); spread(&mut items, "view.digest", &skip, above["buckets"].as_str().unwrap_or(""), below["buckets"].as_str().unwrap_or("")); }
        }
    }
    Comparison { items, known }
}

/// 🧮️ A pair of workers whose values differ in one compared component.
#[derive(Clone, Debug)]
pub struct Apart { pub one: String, pub two: String, pub left: String, pub right: String }

/// 🪢️ Picks, for one compared component, the workers that disagree with the rest; workers that tie while they differ from each other are `ambiguous`.
pub fn separate_outliers(apart: &[Apart], alike: &[(String, String)], pointed: usize) -> (Vec<(String, Apart)>, Vec<String>) {
    let (mut victims, mut ambiguous, mut removed) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    let mut rest: Vec<Apart> = apart.to_vec();
    while !rest.is_empty() {
        let mut score: BTreeMap<String, i64> = BTreeMap::new();
        for item in &rest { *score.entry(item.one.clone()).or_default() += 1; *score.entry(item.two.clone()).or_default() += 1; }
        for (one, two) in alike {
            if removed.contains(one) || removed.contains(two) { continue; }
            if let Some(value) = score.get_mut(one) { *value -= 1; }
            if let Some(value) = score.get_mut(two) { *value -= 1; }
        }
        let (mut most, mut tied): (i64, Vec<String>) = (i64::MIN, Vec::new());
        for (origin, value) in &score { if *value > most { most = *value; tied = vec![origin.clone()]; } else if *value == most { tied.push(origin.clone()); } }
        if tied.len() > 1 && pointed >= 3 {
            let kept: Vec<Apart> = rest.iter().filter(|item| !(tied.contains(&item.one) && tied.contains(&item.two))).cloned().collect();
            if kept.len() < rest.len() { ambiguous.extend(tied); rest = kept; continue; }
        }
        let victim = tied.last().unwrap().clone();
        let first = rest.iter().find(|item| item.one == victim || item.two == victim).unwrap().clone();
        victims.push((victim.clone(), first));
        removed.insert(victim.clone());
        rest.retain(|item| item.one != victim && item.two != victim);
    }
    (victims, ambiguous.into_iter().collect())
}

fn spell(bucket: i64, value: &str) -> String { if bucket < 0 { value.to_owned() } else { format!("#{bucket}={value}") } }

struct State { fresh: bool, settled: bool, live: bool, checkpoint: bool }

/// ⚖️ The pure fleet verdict at `input.now` over `heads`, `attestations`, `retirements`, optional `windows` and `registered` origins; returns the report of the schema `Report`.
pub fn judge_fleet(input: &Value) -> Value {
    let now = input["now"].as_u64().unwrap_or(0);
    let windows = crate::gap::windows_from_value(&input["windows"]);
    let heads: Cut = cut_from_value(&input["heads"]);
    let attestations: BTreeMap<String, Value> = input["attestations"].as_object().map(|map| map.iter().map(|(origin, item)| (origin.clone(), item.clone())).collect()).unwrap_or_default();
    let retired: BTreeSet<String> = input["retirements"].as_object().map(|map| map.iter().filter(|(_, item)| item["retired"] == true).map(|(origin, _)| origin.clone()).collect()).unwrap_or_default();
    let origins: Vec<String> = heads.keys().chain(attestations.keys()).chain(&retired).cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let live_heads: Cut = heads.iter().filter(|(origin, _)| !retired.contains(*origin)).map(|(origin, head)| (origin.clone(), *head)).collect();
    let (mut rows, mut state): (BTreeMap<String, Value>, BTreeMap<String, State>) = (BTreeMap::new(), BTreeMap::new());
    for origin in &origins {
        let Some(attestation) = attestations.get(origin) else {
            rows.insert(origin.clone(), json!({"originId": origin, "platform": null, "sync": null, "ageSeconds": null, "behindOrigins": null, "incoming": null, "code": null, "fresh": false, "settled": false, "view": null, "latency": null, "verdict": if retired.contains(origin) { "retired" } else { "missing" }, "differs": []}));
            state.insert(origin.clone(), State { fresh: false, settled: false, live: false, checkpoint: false });
            continue;
        };
        let raw = (now as i64 - attestation["wallMs"].as_i64().unwrap_or(0)).div_euclid(1000);
        let behind = heads.iter().filter(|(other, head)| !retired.contains(*other) && attestation["cursors"].get(other.as_str()).is_none_or(|cursor| Cursor::from_value(cursor) != **head)).count();
        let checkpoint = attestation["checkpoints"].is_object();
        let taken = &attestation["checkpoints"]["manifest"];
        let fresh = raw <= FRESH_SECONDS && raw >= -SKEW_SECONDS;
        let sync = attestation["sync"] == true;
        let settled = if checkpoint {
            taken.is_object() && recent_at(now, taken["wallMs"].as_u64().unwrap_or(0)) && oldest_unseen(&cut_from_value(&taken["cursors"]), &live_heads, &windows).is_some_and(|unseen| unseen.is_none_or(|at| now as i64 - at as i64 <= FRESH_SECONDS * 1000))
        } else { behind == 0 && attestation["queue"]["incoming"] == 0 && attestation["view"]["stale"] != true };
        state.insert(origin.clone(), State { fresh, settled, live: sync && fresh && settled && !retired.contains(origin), checkpoint });
        let verdict = if retired.contains(origin) { "retired" } else if !sync { "off" } else if !fresh { "stale" } else if !settled { "lagging" } else { "ok" };
        let mut row = json!({"originId": origin, "platform": attestation["platform"], "sync": sync, "ageSeconds": raw.max(0), "behindOrigins": behind, "incoming": attestation["queue"]["incoming"], "code": clip(attestation["code"].as_str().unwrap_or(""), 12), "fresh": fresh, "settled": settled, "view": attestation["view"], "latency": attestation["latency"], "verdict": verdict, "differs": []});
        if checkpoint { row["basis"] = json!("checkpoint"); row["checkpointSeconds"] = if taken.is_object() { json!((now as i64 - taken["wallMs"].as_i64().unwrap_or(0)).div_euclid(1000).max(0)) } else { Value::Null }; }
        rows.insert(origin.clone(), row);
    }
    let (mut differing, mut diverged): (Vec<Value>, BTreeMap<String, Vec<String>>) = (Vec::new(), BTreeMap::new());
    let live: Vec<String> = origins.iter().filter(|origin| state[*origin].live).cloned().collect();
    let counted: Vec<String> = live.iter().filter(|origin| !state[*origin].checkpoint).cloned().collect();
    let pointed: Vec<String> = live.iter().filter(|origin| state[*origin].checkpoint).cloned().collect();
    for field in FIELDS {
        let pool = if field == "code" || field.starts_with("guards.") { &live } else { &counted };
        let all = matches!(field, "manifest" | "head.commit" | "indexTree");
        let voters: Vec<&String> = pool.iter().filter(|origin| all || value_of(&attestations[*origin], field).is_some()).collect();
        let mut counts: Vec<(Option<String>, usize)> = Vec::new();
        for origin in &voters { let value = value_of(&attestations[*origin], field); match counts.iter_mut().find(|(seen, _)| *seen == value) { Some(row) => row.1 += 1, None => counts.push((value, 1)) } }
        counts.sort_by(|left, right| utf16(left.0.as_deref().unwrap_or(""), right.0.as_deref().unwrap_or("")));
        let (mut expected, mut best): (Option<String>, i64) = (None, -1);
        for (value, count) in &counts { if *count as i64 > best { best = *count as i64; expected = value.clone(); } }
        for origin in voters {
            let value = value_of(&attestations[origin], field);
            if value != expected { differing.push(json!({"originId": origin, "field": field, "value": value, "expected": expected})); diverged.entry(origin.clone()).or_default().push(field.to_owned()); }
        }
    }
    let mut known: BTreeMap<&String, BTreeSet<&'static str>> = pointed.iter().map(|origin| (origin, BTreeSet::new())).collect();
    let mut keys: BTreeMap<i64, (&'static str, Vec<Apart>, Vec<(String, String)>)> = BTreeMap::new();
    for (index, one) in pointed.iter().enumerate() {
        for two in &pointed[index + 1..] {
            let found = compare_checkpoints(&attestations[one]["checkpoints"], &attestations[two]["checkpoints"], now, &windows);
            for track in &found.known { known.get_mut(one).unwrap().insert(track); known.get_mut(two).unwrap().insert(track); }
            for item in found.items {
                let rank = COMPARED.iter().position(|name| *name == item.field).unwrap() as i64 * 1000 + item.bucket + 1;
                let entry = keys.entry(rank).or_insert((item.field, Vec::new(), Vec::new()));
                if item.same { entry.2.push((one.clone(), two.clone())); } else { entry.1.push(Apart { one: one.clone(), two: two.clone(), left: spell(item.bucket, &item.left), right: spell(item.bucket, &item.right) }); }
            }
        }
    }
    let mut flagged: BTreeMap<String, Vec<(&'static str, Vec<String>, Vec<String>)>> = BTreeMap::new();
    let mut ambiguous: BTreeSet<String> = BTreeSet::new();
    for (field, apart, alike) in keys.values() {
        let (victims, unsure) = separate_outliers(apart, alike, pointed.len());
        ambiguous.extend(unsure);
        for (victim, first) in victims {
            let fields = flagged.entry(victim.clone()).or_default();
            let at = match fields.iter().position(|row| row.0 == *field) { Some(at) => at, None => { fields.push((field, Vec::new(), Vec::new())); fields.len() - 1 } };
            let victim_first = first.one == victim;
            fields[at].1.push(if victim_first { first.left.clone() } else { first.right.clone() });
            fields[at].2.push(if victim_first { first.right.clone() } else { first.left.clone() });
        }
    }
    for (origin, fields) in &flagged { for (field, value, expected) in fields { differing.push(json!({"originId": origin, "field": field, "value": value.join(","), "expected": expected.join(",")})); diverged.entry(origin.clone()).or_default().push((*field).to_owned()); } }
    let undecided = |origin: &String| { let others = pointed.iter().filter(|other| *other != origin).count(); others > 0 && !(known[origin].contains("manifest") && known[origin].contains("git")) };
    let headed = origins.iter().any(|origin| attestations.get(origin).is_some_and(|item| !retired.contains(origin) && state[origin].fresh && item["sync"] == true && !item["head"].is_null()));
    let mut broken: BTreeMap<String, String> = BTreeMap::new();
    for origin in &origins {
        let Some(item) = attestations.get(origin) else { continue };
        if retired.contains(origin) || !state[origin].fresh || item["sync"] != true { continue; }
        let reason = broken_reason(item).or_else(|| (headed && item["head"].is_null() && !item["indexTree"].is_null()).then(|| "head-null".to_owned()));
        if let Some(reason) = reason { broken.insert(origin.clone(), reason); }
    }
    for origin in broken.keys() {
        let fields = diverged.entry(origin.clone()).or_default();
        if !fields.iter().any(|field| field == "head.commit") {
            let commit = origins.iter().filter_map(|other| attestations.get(other).and_then(|item| item["head"]["commit"].as_str())).next();
            differing.push(json!({"originId": origin, "field": "head.commit", "value": null, "expected": commit}));
            fields.push("head.commit".to_owned());
        }
    }
    let view_only: BTreeSet<String> = diverged.iter().filter(|(_, names)| names.len() == 1 && names[0] == "view.digest").map(|(origin, _)| origin.clone()).collect();
    for origin in &view_only { diverged.remove(origin); }
    let view_warnings: Vec<Value> = differing.iter().filter(|item| view_only.contains(item["originId"].as_str().unwrap())).map(|item| warning(item["originId"].as_str().unwrap(), "view", item["value"].as_str().unwrap_or("-").to_owned())).collect();
    let finished: Vec<Value> = origins.iter().map(|origin| {
        let mut row = rows[origin].clone();
        if let Some(names) = diverged.get(origin) { row["verdict"] = json!("diverged"); row["differs"] = json!(names); }
        else if row["verdict"] == "ok" && state[origin].checkpoint && (ambiguous.contains(origin) || undecided(origin)) { row["verdict"] = json!("lagging"); }
        row
    }).collect();
    let unproven: Vec<Value> = if pointed.is_empty() { Vec::new() } else { origins.iter().filter(|origin| attestations.get(*origin).is_some_and(|item| !state[*origin].checkpoint && item["sync"] == true && !retired.contains(*origin))).map(|origin| warning(origin, "no-checkpoints", clip(attestations[origin]["code"].as_str().unwrap_or(""), 12))).collect() };
    let registered: BTreeSet<String> = input["registered"].as_array().map(|list| list.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let silent: Vec<Value> = registered.iter().filter(|origin| !heads.contains_key(*origin) && !attestations.contains_key(*origin) && !retired.contains(*origin)).map(|origin| warning(origin, "never-attested", "fleet-auth.json".to_owned())).collect();
    let broken_warnings: Vec<Value> = broken.iter().map(|(origin, reason)| warning(origin, "git-broken", reason.clone())).collect();
    let stage_warnings: Vec<Value> = origins.iter().filter_map(|origin| { let item = attestations.get(origin)?; if retired.contains(origin) || !state[origin].fresh || item["sync"] != true { return None; } stage_reason(item).map(|reason| warning(origin, "stage", reason)) }).collect();
    let ok = finished.iter().all(|row| matches!(row["verdict"].as_str(), Some("ok" | "off" | "retired"))) && finished.iter().any(|row| row["verdict"] == "ok");
    let mut warnings = capabilities(&live, &attestations);
    for group in [unproven, broken_warnings, stage_warnings, view_warnings, silent] { warnings.extend(group); }
    let differing: Vec<Value> = differing.into_iter().filter(|item| !view_only.contains(item["originId"].as_str().unwrap())).collect();
    json!({"version": 1, "ok": ok, "freshSeconds": FRESH_SECONDS, "rows": finished, "differing": differing, "warnings": warnings})
}

/// 🪢 The fields in which `origin` disagrees with the rest of the settled fleet and which a repair of its own state can mend: the manifest.
pub fn repairable_drift(report: &Value, origin: &str) -> Vec<String> {
    let row = report["rows"].as_array().and_then(|rows| rows.iter().find(|item| item["originId"] == origin));
    row.filter(|row| row["verdict"] == "diverged").and_then(|row| row["differs"].as_array()).map(|list| list.iter().filter_map(|field| field.as_str()).filter(|field| *field == "manifest").map(str::to_owned).collect()).unwrap_or_default()
}
