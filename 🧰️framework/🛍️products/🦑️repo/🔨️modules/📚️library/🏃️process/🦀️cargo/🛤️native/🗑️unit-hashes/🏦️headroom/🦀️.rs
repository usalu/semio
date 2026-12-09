//! 🏦️ The image headroom admission: what a command is expected to write, how much of that is still outstanding, whether the free bytes of the image admit it now and what a finished command is recorded as having written. Pure and deterministic; the same rule as the TypeScript owner, checked by the same vectors and an independent Python oracle.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🐍️headroom.py

use semio_framework_repo_cargo_unit_hashes_policy::policy;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn rules() -> &'static serde_json::Value { &policy()["headroom"] }
fn number(name: &str) -> u128 { rules()[name].as_u64().expect("headroom policy number") as u128 }
fn estimate_number(name: &str) -> u128 { rules()["estimate"][name].as_u64().expect("headroom estimate number") as u128 }
fn bytes(value: u128) -> u64 { u64::try_from(value).unwrap_or(u64::MAX) }

/// 🛟️ The free bytes that are never promised away: the floor share of the image, at least the minimum.
pub fn floor_bytes(volume_bytes: u64) -> u64 { bytes(number("floorMinimumBytes").max(volume_bytes as u128 * number("floorBasisPoints") / 10000)) }

/// 📊️ The nearest-rank quantile of integers (the smallest value that at least `basis_points` of ten thousand of the values do not exceed); 0 for no values.
pub fn quantile(values: &[u64], basis_points: u64) -> u64 {
    if values.is_empty() { return 0; }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = (basis_points as u128 * sorted.len() as u128).div_ceil(10000).max(1) as usize;
    sorted[rank.min(sorted.len()) - 1]
}

/// 📍️ What one finished command wrote to the image and how long it took.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Sample { pub bytes: u64, pub wall_ms: u64, pub at_ms: u64 }

/// 📚️ The newest samples of every class of command.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Default)]
pub struct History { #[serde(default)] pub classes: BTreeMap<String, Vec<Sample>> }

/// 🌱️ What a class without enough samples is assumed to write.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Prior { pub bytes: u64, pub ramp_milliseconds: u64 }

/// 🔮️ The reservation a command asks for and the class its numbers were learned under (`None` for the prior).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Estimate { pub reserved_bytes: u64, pub ramp_milliseconds: u64, pub samples: u64, pub class: Option<String> }

/// 🎮️ What a command of these classes (general to specific) is expected to write and how long it takes: the quantile of the most specific class with enough samples plus the margin, else the prior; the bytes never exceed the maximum share of the image and the ramp stays inside its bounds.
pub fn estimate(history: &History, classes: &[String], prior: &Prior, volume_bytes: u64) -> Estimate {
    let ceiling = volume_bytes as u128 * number("maximumShareBasisPoints") / 10000;
    let bytes_of = |value: u128| bytes(value.max(number("minimumBytes")).min(ceiling));
    let ramp_of = |value: u128| bytes(value.max(estimate_number("minimumRampMilliseconds")).min(estimate_number("maximumRampMilliseconds")));
    for name in classes.iter().rev() {
        let all = history.classes.get(name).map(Vec::as_slice).unwrap_or(&[]);
        let rows = &all[all.len().saturating_sub(estimate_number("maximumSamples") as usize)..];
        if rows.len() as u128 >= estimate_number("minimumSamples") {
            let basis = estimate_number("quantileBasisPoints") as u64;
            let written = quantile(&rows.iter().map(|row| row.bytes).collect::<Vec<_>>(), basis) as u128 * (10000 + estimate_number("marginBasisPoints")) / 10000;
            return Estimate { reserved_bytes: bytes_of(written), ramp_milliseconds: ramp_of(quantile(&rows.iter().map(|row| row.wall_ms).collect::<Vec<_>>(), basis) as u128), samples: rows.len() as u64, class: Some(name.clone()) };
        }
    }
    Estimate { reserved_bytes: bytes_of(prior.bytes as u128), ramp_milliseconds: ramp_of(prior.ramp_milliseconds as u128), samples: 0, class: None }
}

/// 🌱️ The prior of a command: the first class prior whose prefix one of the classes starts with, else the general one; `temperature` is `cold` or `warm`.
pub fn prior(classes: &[String], temperature: &str) -> Option<Prior> {
    let row = rules()["classPriors"].as_array()?.iter().find(|entry| classes.iter().any(|name| name.starts_with(entry["prefix"].as_str().unwrap_or("\u{0}")))).map(|entry| &entry[temperature]).unwrap_or(&rules()["prior"][temperature]);
    serde_json::from_value(row.clone()).ok()
}

/// 🧾️ One command in the headroom ledger: a waiting command has reserved nothing yet, a running command is still expected to write `reserved_bytes` over its ramp, counted from `admitted_ms`.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Row { pub id: String, pub state: String, pub reserved_bytes: u64, pub ramp_milliseconds: u64, pub arrived_ms: u64, pub admitted_ms: Option<u64> }

/// ⏳️ The bytes a running command is still expected to write: its reservation shrinks linearly to zero over its ramp. A waiting command expects nothing yet.
pub fn outstanding(row: &Row, now_ms: u64) -> u64 {
    let Some(admitted) = row.admitted_ms.filter(|_| row.state == "running") else { return 0 };
    let ramp = row.ramp_milliseconds.max(1) as u128;
    let left = ramp.saturating_sub(now_ms.saturating_sub(admitted) as u128);
    bytes(row.reserved_bytes as u128 * (left * 10000 / ramp) / 10000)
}

/// 🙋️ The command that asks for admission.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Request { pub id: String, pub reserved_bytes: u64, pub arrived_ms: u64 }

/// 📋️ Everything the pure admission rule decides on.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Input { pub free_bytes: u64, pub volume_bytes: u64, pub now_ms: u64, pub request: Request, pub rows: Vec<Row>, pub reclaimed: bool }

/// ⚖️ The verdict on one command: admitted because it fits, because nothing else runs and a cleanup found nothing more (`alone`), or kept waiting for space or for the commands ahead of it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Decision { pub verdict: String, pub reason: String, pub floor_bytes: u64, pub held_bytes: u64, pub ahead_bytes: u64, pub shortfall_bytes: u64, pub running: u64 }

/// 🚦️ Admits a fitting reservation after accounting for the floor, outstanding writes and earlier waiters; a cleaned-up image may admit an underfunded request only when no live command runs and no waiter is ahead.
pub fn decide(input: &Input) -> Decision {
    let others: Vec<&Row> = input.rows.iter().filter(|row| row.id != input.request.id).collect();
    let running: Vec<&&Row> = others.iter().filter(|row| row.state == "running").collect();
    let floor = floor_bytes(input.volume_bytes);
    let held: u64 = running.iter().map(|row| outstanding(row, input.now_ms)).sum();
    let ahead: Vec<&&Row> = others.iter().filter(|row| row.state == "waiting" && (row.arrived_ms, row.id.as_str()) < (input.request.arrived_ms, input.request.id.as_str())).collect();
    let ahead_bytes: u64 = ahead.iter().map(|row| row.reserved_bytes).sum();
    let room = input.free_bytes as i128 - floor as i128 - held as i128 - ahead_bytes as i128;
    let shortfall = (input.request.reserved_bytes as i128 - room).max(0) as u64;
    let facts = |verdict: &str, reason: &str| Decision { verdict: verdict.to_owned(), reason: reason.to_owned(), floor_bytes: floor, held_bytes: held, ahead_bytes, shortfall_bytes: shortfall, running: running.len() as u64 };
    if shortfall == 0 { return facts("admit", "fits"); }
    if running.is_empty() && ahead.is_empty() && input.reclaimed { return facts("admit", "alone"); }
    let queued = ahead_bytes > 0 && input.free_bytes as i128 - floor as i128 - held as i128 >= input.request.reserved_bytes as i128;
    facts("wait", if queued { "queue" } else { "space" })
}

/// 🧮️ The most one image can take: its own free bytes, capped by the host's free bytes plus the blocks its sparse backing already holds beyond its use (`host_allocated_bytes` unknown: the host cap alone).
pub fn writable_bytes(image_free_bytes: u64, image_used_bytes: u64, host_free_bytes: u64, host_allocated_bytes: Option<u64>) -> u64 {
    let spare = host_allocated_bytes.map_or(0, |allocated| allocated.saturating_sub(image_used_bytes));
    image_free_bytes.min(host_free_bytes.saturating_add(spare))
}

/// 🧮️ What one finished command is recorded as having written: the growth of its own lane, or the growth of the image's used bytes when that is larger, no other measured writer was admitted meanwhile and the command was short enough that writers outside the ledger cannot have filled the image in its window.
pub fn sample_bytes(lane_grown_bytes: u64, used_before: Option<u64>, used_after: Option<u64>, exclusive: bool, wall_ms: u64) -> u64 {
    let trusted = exclusive && wall_ms as u128 <= estimate_number("trustedImageDeltaMilliseconds");
    let delta = match (trusted, used_before, used_after) { (true, Some(before), Some(after)) => after.saturating_sub(before), _ => 0 };
    lane_grown_bytes.max(delta)
}

/// 🧮️ The history after one finished command is recorded under each of its classes: every class keeps its newest samples and the classes beyond the maximum are dropped, least recently measured first.
pub fn record(history: &History, names: &[String], sample: &Sample) -> History {
    let mut classes = history.classes.clone();
    for name in names {
        let rows = classes.entry(name.clone()).or_default();
        rows.push(sample.clone());
        let keep = estimate_number("maximumSamples") as usize;
        if rows.len() > keep { rows.drain(..rows.len() - keep); }
    }
    let newest = |rows: &Vec<Sample>| rows.iter().map(|row| row.at_ms).max().unwrap_or(0);
    let mut order: Vec<(&String, u64)> = classes.iter().map(|(name, rows)| (name, newest(rows))).collect();
    order.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
    let kept: Vec<String> = order.into_iter().take(estimate_number("maximumClasses") as usize).map(|(name, _)| name.clone()).collect();
    History { classes: classes.into_iter().filter(|(name, _)| kept.contains(name)).collect() }
}
