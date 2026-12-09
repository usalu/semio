//! 💾️ The storage gate of a Cargo pass: a pass is charged what it still has to write, and the image grows only while no pass runs and never into the host's hard reserve.
//! @see 🧬️schema/🔣️.json

use crate::Json;
use std::collections::BTreeSet;
use std::sync::OnceLock;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

fn policy(key: &str) -> f64 {
    static CELL: OnceLock<Json> = OnceLock::new();
    CELL.get_or_init(|| Json::parse(SCHEMA).and_then(|schema| schema.get("definitions")?.get("Policy")?.get("const").cloned()).expect("storage gate policy")).get(key).and_then(Json::as_f64).expect("policy key")
}

/// 🏃️ One running pass as the gate sees it: what it predicted and the output bytes its finished units already wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct Run { pub predicted_bytes: f64, pub written_bytes: f64 }

/// 💰️ What a running pass still charges: its prediction less the bytes it already wrote, never negative.
pub fn storage_charge_bytes(row: &Run) -> f64 { (row.predicted_bytes - row.written_bytes).max(0.0) }

/// 🧾️ What the gate decides: `needed` (prediction plus reserve), `charged` (what running passes still have to write), `free` (free now less the charges) and the `short` bytes that would admit the pass.
#[derive(Debug, Clone, PartialEq)]
pub struct Gate { pub admitted: bool, pub needed_bytes: f64, pub charged_bytes: f64, pub free_bytes: f64, pub short_bytes: f64 }

impl Gate {
    pub fn json(&self) -> Json {
        Json::obj().with("admitted", Json::Bool(self.admitted)).with("neededBytes", number(self.needed_bytes)).with("chargedBytes", number(self.charged_bytes)).with("freeBytes", number(self.free_bytes)).with("shortBytes", number(self.short_bytes))
    }
}

/// 🔢️ A JavaScript number as JSON: whole values are integers.
pub fn number(value: f64) -> Json { if value.fract() == 0.0 && value.abs() < 9.0e15 { Json::Int(value as i64) } else { Json::Float(value) } }

/// ⚖️ Admits one pass when the free bytes, less what the running passes still have to write, hold its prediction and the reserve.
pub fn storage_gate(headroom_bytes: f64, reserve_bytes: f64, predicted_bytes: f64, running: &[Run]) -> Gate {
    let needed_bytes = predicted_bytes + reserve_bytes;
    let charged_bytes: f64 = running.iter().map(storage_charge_bytes).sum();
    let free_bytes = headroom_bytes - charged_bytes;
    Gate { admitted: free_bytes >= needed_bytes, needed_bytes, charged_bytes, free_bytes, short_bytes: (needed_bytes - free_bytes).max(0.0) }
}

/// 🌱️ What a grow decision reads.
#[derive(Debug, Clone, PartialEq)]
pub struct GrowFacts { pub need_bytes: f64, pub running: u64, pub image_bytes: f64, pub host_free_bytes: Option<f64>, pub host_reserve_bytes: f64, pub align_bytes: f64, pub initial_bytes: f64 }

/// 🌱️ The verdict: `Grow` to a target, or why not.
#[derive(Debug, Clone, PartialEq)]
pub enum Grow { Grow { target_bytes: f64, added_bytes: f64, host_free_after_bytes: f64 }, Busy, HostReserve { added_bytes: f64, host_free_after_bytes: f64 }, HostUnknown }

impl Grow {
    pub fn json(&self) -> Json {
        match self {
            Grow::Grow { target_bytes, added_bytes, host_free_after_bytes } => Json::obj().with("kind", Json::str("grow")).with("targetBytes", number(*target_bytes)).with("addedBytes", number(*added_bytes)).with("hostFreeAfterBytes", number(*host_free_after_bytes)),
            Grow::Busy => Json::obj().with("kind", Json::str("busy")),
            Grow::HostReserve { added_bytes, host_free_after_bytes } => Json::obj().with("kind", Json::str("host-reserve")).with("addedBytes", number(*added_bytes)).with("hostFreeAfterBytes", number(*host_free_after_bytes)),
            Grow::HostUnknown => Json::obj().with("kind", Json::str("host-unknown")),
        }
    }
}

/// 📈️ Decides whether the image may grow by what is missing: never while a pass runs on it, never into the host's hard reserve; the host must hold the whole larger envelope plus the initial extent.
pub fn storage_grow_decision(facts: &GrowFacts) -> Grow {
    if facts.running > 0 { return Grow::Busy; }
    let Some(host_free) = facts.host_free_bytes else { return Grow::HostUnknown };
    let target_bytes = ((facts.image_bytes + facts.need_bytes) / facts.align_bytes).ceil() * facts.align_bytes;
    let added_bytes = target_bytes - facts.image_bytes;
    let host_free_after_bytes = host_free - (added_bytes + facts.initial_bytes);
    if host_free_after_bytes < facts.host_reserve_bytes { Grow::HostReserve { added_bytes, host_free_after_bytes } } else { Grow::Grow { target_bytes, added_bytes, host_free_after_bytes } }
}

/// 🗺️ A write device and the bytes available on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mount { pub device: String, pub available: f64 }

/// 🗺️ Limits a corrected root by the host and every distinct additional write mount.
pub fn mount_headroom(root_device: &str, root_bytes: f64, host_bytes: f64, mounts: &[Mount]) -> f64 {
    mounts.iter().filter(|row| row.device != root_device).map(|row| row.available).fold(root_bytes.min(host_bytes), f64::min)
}

/// 🗺️ Limits a writer by its actual mounts and the host, correcting the backing mount only when it is in that scope.
pub fn scoped_mount_headroom(root_device: &str, root_bytes: f64, host_bytes: f64, mounts: &[Mount]) -> f64 {
    mounts.iter().map(|row| if row.device == root_device { root_bytes } else { row.available }).fold(host_bytes, f64::min)
}

/// 🧭️ The facts of a lane storage shortfall.
#[derive(Debug, Clone, PartialEq)]
pub struct Lane<'a> { pub lane_device: &'a str, pub home_device: &'a str, pub host_bytes: f64, pub needed_bytes: f64, pub started: u64, pub serial: bool, pub mounts: &'a [Mount] }

/// 🧭️ Attributes a pre-Cargo refusal only to a distinct lane device when every other writer and the host have room.
pub fn lane_storage_shortfall_device(facts: &Lane<'_>) -> Option<String> {
    let only = facts.serial && facts.started == 0 && facts.lane_device != facts.home_device && facts.host_bytes >= facts.needed_bytes
        && facts.mounts.iter().any(|row| row.device == facts.lane_device && row.available < facts.needed_bytes)
        && facts.mounts.iter().all(|row| row.device == facts.lane_device || row.available >= facts.needed_bytes);
    only.then(|| facts.lane_device.to_owned())
}

/// 🧭️ Attributes an admitted compiler reserve refusal only when its owned lane is the sole constrained device.
pub fn runtime_lane_shortfall_device(facts: &Lane<'_>, stage_active: bool, effects_started: bool) -> Option<String> {
    (!stage_active && !effects_started).then(|| lane_storage_shortfall_device(&Lane { serial: true, started: 0, ..facts.clone() })).flatten()
}

/// 🛡️ The confirmed bytes when the free bytes fall below the reserve and the confirmed reading does too.
pub fn storage_floor(available: f64, reserve: f64, confirm: &dyn Fn() -> f64) -> Option<f64> {
    if available >= reserve { return None; }
    let confirmed = confirm();
    (confirmed < reserve).then_some(confirmed)
}

/// 📐️ The `q` quantile with linear interpolation between closest ranks (R-7); none for no values.
pub fn quantile_r7(values: &[f64], q: f64) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let position = (sorted.len().checked_sub(1)? as f64) * q;
    let lower = position.floor() as usize;
    Some(if lower + 1 >= sorted.len() { sorted[lower] } else { sorted[lower] + (position - lower as f64) * (sorted[lower + 1] - sorted[lower]) })
}

/// 📚️ A batch's bytes and whether they were measured.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch { pub bytes: f64, pub measured: bool }

/// 📚️ Raises a computed batch to the learned quantile of earlier growth rows when enough rows exist and the quantile is larger.
pub fn learned_batch_bytes(computed: &Batch, rows: Option<&[f64]>) -> Batch {
    let Some(rows) = rows.filter(|rows| rows.len() as f64 >= policy("ledgerMinimumRows")) else { return computed.clone() };
    let learned = quantile_r7(rows, policy("ledgerQuantile")).map_or(0.0, f64::ceil);
    if learned > computed.bytes { Batch { bytes: learned, measured: true } } else { computed.clone() }
}

/// ♻️ The identities a batch adds to the shared build directory: those no earlier batch of the lane already accounted, which it then records in `present`.
pub fn batch_additions(identities: &BTreeSet<String>, present: &mut BTreeSet<String>) -> BTreeSet<String> {
    let added = identities.difference(present).cloned().collect();
    present.extend(identities.iter().cloned());
    added
}

/// 💳️ Credits present bytes once per lane in the order batches consume them; each row yields its remaining bytes and its credit.
pub fn credit_present_bytes(rows: &[(String, f64)], present: &dyn Fn(&str) -> f64) -> Vec<(f64, f64)> {
    let mut left: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
    rows.iter().map(|(lane, bytes)| {
        let available = *left.entry(lane.clone()).or_insert_with(|| present(lane).max(0.0));
        let credit = bytes.min(available);
        left.insert(lane.clone(), available - credit);
        (bytes - credit, credit)
    }).collect()
}
