//! 📋️ Reports the host CAS from recorded receipts and partition observations.

use semio_framework_repo_cache_status as cache;
use serde::Deserialize;
use serde_json::Value;
use std::{path::Path,sync::LazyLock};

#[path = "💽️observe/🦀️.rs"]
mod observe;
#[path = "📖️render/🦀️.rs"]
mod render;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Policy {
    cap_bytes: u64,
    minimum_cap_bytes: u64,
    sizing: Sizing,
    partition: Watermarks,
    holder_protected_share: f64,
    high_watermark: f64,
    low_watermark: f64,
    increment_bytes: u64,
    slice_backoff_max_ms: u64,
    transient_lease_ms: u64,
    requester_lease_ms: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sizing {
    default_role: String,
    roles: Vec<Role>,
    transient_bytes: u64,
    release_bytes: u64,
    server_bytes: u64,
    reserve_floor_max_percent: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Role {
    id: String,
    share_percent: u64,
    free_percent: u64,
    releases: u64,
    server: bool,
    reserve_percent: u64,
    reserve_floor_bytes: u64,
    #[serde(default)]
    keep_free_bytes: u64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Watermarks {
    critical_used_fraction: f64,
    high_used_fraction: f64,
    low_used_fraction: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Budget {
    largest_need_bytes: u64,
    cushion_divisor: u64,
    minimum_total_factor: u64,
}

const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");
const VOLUME: &str = include_str!("../🧊️volume/🧬️schema/🔣️.json");
const SCALE: &str = include_str!("../../📏️workspace-scale/🧬️schema/🔣️.json");
static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("authored CAS schema")["definitions"].clone());
static POLICY: LazyLock<Policy> = LazyLock::new(|| serde_json::from_value(DEFINITIONS["Policy"]["const"].clone()).expect("authored CAS policy"));
static BUDGET: LazyLock<Budget> = LazyLock::new(|| serde_json::from_value(DEFINITIONS["Budget"]["const"].clone()).expect("authored CAS partition budget"));
static SAFETY_FACTOR: LazyLock<u64> = LazyLock::new(|| serde_json::from_str::<Value>(SCALE).expect("authored workspace scale")["definitions"]["Family"]["const"]["safetyFactor"].as_u64().expect("authored safety factor"));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Partition {
    partition: String,
    total_bytes: u64,
    free_bytes: u64,
    role: Option<String>,
    host_total_bytes: Option<u64>,
}

/// 🧮️ The measured capacity and usable bytes of one cache or workspace volume.
pub struct DiskAdmissionPartition {
    pub mount: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// 📜️ Binds the CAS partition observer to its authored role and volume laws.
pub fn disk_admission_laws() -> [(&'static str, &'static [u8]);2] {
    [("🧬️schema/🔣️.json",SCHEMA.as_bytes()),("🧊️volume/🧬️schema/🔣️.json",VOLUME.as_bytes())]
}

/// 📏️ Reads the actual partition used by the CAS reserve, including mounted backing allowance.
pub fn disk_admission_partition(path: &Path, now: u64) -> std::io::Result<Option<DiskAdmissionPartition>> {
    observe::disk_admission_partition(path, now).map_err(|_| std::io::ErrorKind::InvalidData.into())
}

#[derive(Clone, Copy)]
struct Usage {
    at_ms: i64,
    bytes: i64,
}

fn safe_integer(value: &Value) -> Option<i64> {
    let count = value.as_f64()?;
    (count.fract() == 0. && count.abs() <= 9_007_199_254_740_991.).then_some(count as i64)
}

fn usage_hint(row: &Value) -> Option<Usage> {
    let bytes = safe_integer(&row["bytes"])?;
    let at_ms = safe_integer(&row["atMs"])?;
    if safe_integer(&row["version"]) != Some(1) || bytes < 0 || at_ms <= 0 {
        return None;
    }
    if let (Some(bytes), Some(measured_at)) = (safe_integer(&row["measuredBytes"]), safe_integer(&row["measuredAtMs"])) {
        if bytes >= 0 && measured_at > at_ms {
            return Some(Usage { at_ms: measured_at, bytes });
        }
    }
    Some(Usage { at_ms, bytes })
}

fn census_usage(row: &Value) -> Option<Usage> {
    if safe_integer(&row["version"]) != Some(1) || !row["holders"].is_array() ||
        !["pinned", "held", "leased", "linked", "expired", "young", "unreferenced"].iter().all(|kind| row["classes"][*kind]["bytes"].is_number())
    {
        return None;
    }
    Some(Usage { at_ms: safe_integer(&row["atMs"])?, bytes: safe_integer(&row["bytes"])? })
}

fn role(id: Option<&str>) -> &'static Role {
    POLICY.sizing.roles.iter().find(|row| row.id == id.unwrap_or(&POLICY.sizing.default_role))
        .unwrap_or_else(|| POLICY.sizing.roles.iter().find(|row| row.id == POLICY.sizing.default_role).expect("authored default CAS role"))
}

fn percent(total: u64, share: u64) -> u64 {
    (total as f64 * share as f64 / 100.).floor() as u64
}

fn reserve_floor(role: &Role, total: u64) -> u64 {
    role.reserve_floor_bytes.min(percent(total, POLICY.sizing.reserve_floor_max_percent))
}

fn reserve(role: &Role, total: u64) -> u64 {
    (total / 2).min(percent(total, role.reserve_percent).max(reserve_floor(role, total)).max(cache::machine_host_floor(Some(total))))
}

fn keep_free(role: &Role, total: u64) -> u64 {
    role.keep_free_bytes.min(percent(total, POLICY.sizing.reserve_floor_max_percent))
}

struct Limits {
    budget: u64,
    refusal: u64,
    effective: u64,
    held: u64,
    partition: Watermarks,
}

fn limits(partition: Option<&Partition>, usage: Option<Usage>, role: &Role) -> Limits {
    let policy = &*POLICY;
    let mut result = Limits {budget:policy.cap_bytes,refusal:policy.cap_bytes,effective:policy.cap_bytes,held:policy.cap_bytes,partition:policy.partition};
    let Some(partition) = partition else { return result; };
    let total = partition.total_bytes;
    let step = cache::machine_alignment();
    let need = BUDGET.largest_need_bytes;
    let derived_reserve = need * *SAFETY_FACTOR;
    let derivable = total >= (derived_reserve + need) * BUDGET.minimum_total_factor;
    let watermark_free = if derivable { derived_reserve } else { (total as f64 * (1. - policy.partition.high_used_fraction)).ceil() as u64 };
    if derivable {
        result.partition = Watermarks {
            low_used_fraction: 1. - (derived_reserve + need) as f64 / total as f64,
            high_used_fraction: 1. - derived_reserve as f64 / total as f64,
            critical_used_fraction: 1. - need.div_ceil(BUDGET.cushion_divisor) as f64 / total as f64,
        };
    }
    result.budget = result.budget.min(cache::machine_host_cap(Some(partition.host_total_bytes.unwrap_or(total))));
    let headroom = watermark_free.max(cache::machine_host_floor(Some(total)));
    let room = usage.map(|usage| (usage.bytes as i128 + partition.free_bytes.saturating_sub(headroom) as i128).max(0) as u64);
    let claim = room.map_or(0, |room| percent(room, role.free_percent));
    let role_floor = policy.sizing.transient_bytes + role.releases * policy.sizing.release_bytes
        + if role.server { policy.sizing.server_bytes } else { 0 };
    let wanted = percent(total, role.share_percent).max(role_floor).max(claim).min(room.unwrap_or(u64::MAX));
    let aligned = |bytes: u64| (bytes / step * step).max(policy.minimum_cap_bytes);
    let proportional = result.budget.min(aligned(wanted));
    let leaving = |untouched: u64| usage.map_or(proportional, |usage| {
        let hard = (usage.bytes as i128 + partition.free_bytes as i128 - untouched as i128).max(0) as u64;
        proportional.min(aligned(hard))
    });
    result.effective = leaving(reserve(role, total).max(keep_free(role, total)));
    result.refusal = leaving(reserve(role, total));
    result.held = if result.effective == policy.cap_bytes || !role.server || !usage.is_some_and(|usage| usage.bytes as i128 > result.effective as i128) {
        proportional
    } else {
        result.effective.max((proportional as f64 * policy.holder_protected_share).floor() as u64)
    };
    result
}

const LIBRARY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const POLICY_SOURCES: &[(&str, &str)] = &[
    ("🏗️build/🗄️cas/🧬️schema/🔣️.json", SCHEMA),
    ("🏗️build/🗄️cas/🧊️volume/🧬️schema/🔣️.json", VOLUME),
    ("🏗️build/📏️workspace-scale/🧬️schema/🔣️.json", SCALE),
    ("⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json", cache::MACHINE_POLICY),
];

/// 🧬️ Binds native projection to the policy sources authored by the selected checkout.
pub fn supports_workspace(root: &Path) -> bool {
    let owner = root.join(LIBRARY);
    POLICY_SOURCES.iter().all(|(path, expected)| {
        cache::read_text(&owner.join(path), expected.len()).is_ok_and(|actual| actual == *expected)
    })
}

/// 🧷️ The selected read-only CAS status request.
pub struct Request { json: bool, language: Option<String> }

/// 🛂️ Leaves CAS mutation and help to their existing command owners.
pub fn parse(arguments: &[String]) -> Option<Result<Request, &'static str>> {
    if arguments.first()?.as_str() != "cas" || arguments.get(1)?.as_str() != "status" || arguments.iter().any(|arg| matches!(arg.as_str(), "-h" | "--help" | "--tasks")) {
        return None;
    }
    let flags = &arguments[2..];
    if flags.iter().any(|flag| !matches!(flag.as_str(),"--json"|"--dry-run"|"--unreferenced"|"--reset") && !flag.starts_with("--language=")) {
        return Some(Err("Usage / Aufruf: cache cas status|adopt|gc|volume [--dry-run] [--unreferenced] [--reset] [--json] [--language=en|de]"));
    }
    if flags.iter().any(|flag| flag == "--unreferenced") {
        return Some(Err("--unreferenced belongs to gc / --unreferenced gehört zu gc"));
    }
    let language = flags.iter().find_map(|flag| flag.strip_prefix("--language="));
    if language.is_some_and(|language| !matches!(language, "en" | "de")) {
        return Some(Err("Language en or de required / Sprache en oder de erforderlich"));
    }
    Some(Ok(Request { json:flags.iter().any(|flag| flag == "--json"),language:language.map(str::to_owned) }))
}

/// 🔍️ Takes a bounded snapshot of the current host CAS observations.
pub fn run(mut request: Request, language: &str, cancelled: &dyn Fn() -> bool) -> cache::Outcome {
    request.language = Some(language.to_owned());
    observe::run(&request, cancelled)
}
