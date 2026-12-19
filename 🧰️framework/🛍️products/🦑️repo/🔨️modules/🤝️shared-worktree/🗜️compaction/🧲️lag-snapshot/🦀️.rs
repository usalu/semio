//! 🧲️ The rules of snapshot on lag, byte-compatible with the TypeScript twin `🟦️.ts`: the verdict on a joiner, its pace, the election rank and the decision of one host. The protocol (claims in the store) and the publication live in the TypeScript replica.
//! @see ./🧬️schema/🔣️.json

use serde_json::Value;
use std::sync::LazyLock;

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("lag snapshot schema"));

fn constant(key: &str) -> &'static Value { &ROOT["definitions"]["Policy"]["const"][key] }

/// 📐️ One whole-number constant of the policy (`Policy` of the schema).
pub fn policy(key: &str) -> u64 { constant(key).as_u64().expect("lag snapshot policy key") }

/// ⏱️ The minutes a joiner needs for `behind` events at `rate` events a minute (a pace below the minimum counts as the minimum); `None` while the pace is unknown.
pub fn minutes(behind: u64, rate: Option<f64>) -> Option<f64> { rate.map(|rate| behind as f64 / rate.max(constant("minimumRatePerMinute").as_f64().expect("minimumRatePerMinute"))) }

/// 🧮️ The verdict on one joiner: `ok`, `switch` (the newest snapshot saves it enough) or `publish` (a fresh snapshot is needed).
pub fn verdict(behind: u64, rate: Option<f64>, saves: Option<i64>) -> &'static str {
    let hopeless = behind > policy("lagEvents") || minutes(behind, rate).is_some_and(|value| value > policy("catchUpMinutes") as f64);
    if !hopeless { return "ok"; }
    if saves.is_some_and(|value| value >= policy("switchSavesEvents") as i64) { "switch" } else { "publish" }
}

/// 📈️ The pace of a joiner in events a minute from its samples `(at, behind)`, oldest first; `None` when no sample is old enough and young enough.
pub fn rate(samples: &[(u64, u64)], now: u64) -> Option<f64> {
    let present = samples.last()?;
    let older = samples.iter().find(|sample| present.0 as i128 - sample.0 as i128 >= policy("sampleMinimumMilliseconds") as i128 && now as i128 - sample.0 as i128 <= policy("sampleWindowMilliseconds") as i128)?;
    Some(((older.1 as f64 - present.1 as f64) / ((present.0 - older.0) as f64 / 60000.0)).max(0.0))
}

/// 🦘️ Whether a replica takes the newest snapshot for itself (`JumpCase` of the schema, twin of `lagJumpV1`): `skip` when automatic compaction is off, the last look at `tried_ms` is younger than `jumpRetryMilliseconds` or it lags less than `catch_up` events; `look` while the newest snapshot is to be read (`saves` unknown) or saves it less than `catch_up`; `jump` when the snapshot saves it at least that many.
pub fn joiner_jump(automatic: bool, now_ms: u64, tried_ms: Option<u64>, behind: u64, saves: Option<i64>, catch_up: u64) -> &'static str {
    if !automatic || tried_ms.is_some_and(|tried| now_ms.saturating_sub(tried) < policy("jumpRetryMilliseconds")) || behind < catch_up { return "skip"; }
    if saves.is_some_and(|saved| saved >= catch_up as i64) { "jump" } else { "look" }
}

/// 🎲️ The place of an origin in the order that publishes claim `number`: the group server first on a clean record, else the FNV-1a hash of the number and the origin as a fraction in [0,1).
pub fn rank(number: u64, origin: &str, failures: u64) -> f64 {
    if origin.ends_with(constant("serverSuffix").as_str().expect("serverSuffix")) && failures == 0 { return 0.0; }
    let mut hash: u32 = 0x811c9dc5;
    for byte in format!("{number}\n{origin}").bytes() { hash ^= byte as u32; hash = hash.wrapping_mul(0x01000193); }
    hash as f64 / 4294967296.0
}

/// ⏳️ The wait after `failures` failed attempts: the base doubled per further failure up to the maximum.
pub fn backoff(failures: u64) -> u64 { if failures == 0 { 0 } else { policy("backoffMaximumMilliseconds").min(policy("backoffBaseMilliseconds").saturating_mul(1u64 << (failures - 1).min(40))) } }

/// ⚖️ The decision of one look from its fixture input: `(action, wait, number)`, rules of `lagDecideV1`.
pub fn decide(input: &Value) -> (&'static str, u64, Option<u64>) {
    let now = input["nowMs"].as_i64().expect("nowMs");
    if !input["needed"].as_bool().unwrap_or(false) { return ("none", 0, None); }
    let view = &input["view"];
    let latest = view["latest"].as_object();
    if let Some(published) = view["lastPublishedMs"].as_i64() { let rest = published + policy("cooldownMilliseconds") as i64 - now; if rest > 0 { return ("cooldown", rest as u64, None); } }
    if view["windowPublished"]["count"].as_u64().unwrap_or(0) >= policy("maximumPerWindow") { if let Some(oldest) = view["windowPublished"]["oldestMs"].as_i64() { let rest = oldest + policy("budgetWindowMilliseconds") as i64 - now; if rest > 0 { return ("cooldown", rest as u64, None); } } }
    if !input["eligible"].as_bool().unwrap_or(false) { return ("ineligible", 0, None); }
    if let Some(latest) = latest { if latest["outcome"].is_null() { let rest = latest["lastBeatMs"].as_i64().unwrap_or(0) + policy("leaseMilliseconds") as i64 - now; if rest > 0 { return ("held", rest as u64, latest["number"].as_u64()); } } }
    if let Some(last) = view["failures"]["lastMs"].as_i64() { let rest = last + backoff(view["failures"]["count"].as_u64().unwrap_or(0)) as i64 - now; if rest > 0 { return ("backoff", rest as u64, None); } }
    let since = input["readySinceMs"].as_i64().unwrap_or(now);
    let rest = (input["rank"].as_f64().unwrap_or(0.0) * policy("electionWindowMilliseconds") as f64).ceil() as i64 - (now - since);
    if rest > 0 { return ("staggering", rest as u64, None); }
    ("claim", 0, Some(latest.and_then(|row| row["number"].as_u64()).unwrap_or(0) + 1))
}
