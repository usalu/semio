//! 🎚️ Projects the authored machine disk budget and weighted store allocation.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::Path, sync::LazyLock};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

const MAX_SAFE_NUMBER: u64 = 9_007_199_254_740_991;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Policy {
    default_total_bytes: u64,
    environment: String,
    file: String,
    host_free_floor_bytes: u64,
    host_free_floor_percent: Option<u64>,
    host_reserve_bytes: Option<u64>,
    host_reserve_percent: Option<u64>,
    host_share_percent: Option<u64>,
    align_bytes: u64,
    tolerance_bytes: u64,
    stores: Vec<Store>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Store {
    id: String,
    weight_basis_points: u64,
    floor_bytes: u64,
    headroom_basis_points: u64,
    #[serde(default)]
    admits_commands: bool,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Use {
    pub id: String,
    pub used_bytes: u64,
    pub envelope_bytes: Option<u64>,
    pub allocated_bytes: Option<u64>,
    pub evictable_bytes: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Plan {
    version: u8,
    pub total_bytes: u64,
    pub effective_total_bytes: u64,
    pub reserve_bytes: u64,
    pub host_budget_bytes: Option<u64>,
    pub pressure_bytes: u64,
    pub used_bytes: u64,
    pub footprint_bytes: u64,
    pub over_bytes: u64,
    pub evict_bytes: u64,
    pub blocked_bytes: u64,
    converged: bool,
    pub stores: Vec<StorePlan>,
    pub source: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StorePlan {
    pub id: String,
    pub used_bytes: u64,
    demand_bytes: u64,
    pub quota_bytes: u64,
    content_limit_bytes: u64,
    excess_bytes: u64,
    pub evict_bytes: u64,
    pub blocked_bytes: u64,
    pub envelope_bytes: Option<u64>,
    pub resize_to_bytes: Option<u64>,
    state: &'static str,
}

/// 🧬️ The machine allocation policy shared with CAS status.
pub const SOURCE: &str = include_str!("../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json");
static POLICY: LazyLock<Policy> = LazyLock::new(|| serde_json::from_str(SOURCE).expect("authored cache machine policy"));
static FILE_SCHEMA: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let source: Value = serde_json::from_str(include_str!("../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🧬️schema/🔣️.json")).expect("authored cache machine schema");
    OwnedJsonSchemaValidator::compile(&json!({"$defs":source["$defs"],"$ref":"#/$defs/machineFile"}).to_string()).expect("authored cache machine file schema")
});
static HEADROOM: LazyLock<Value> = LazyLock::new(|| {
    let source: Value = serde_json::from_str(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🧬️schema/🔣️.json")).expect("authored Cargo headroom policy");
    source["definitions"]["Policy"]["const"].clone()
});

pub(crate) struct Total {
    pub bytes: u64,
    pub source: &'static str,
}

fn parse_size(value: &str) -> Option<u64> {
    let text = value.trim();
    let boundary = text.find(|character: char| !character.is_ascii_digit() && character != '.').unwrap_or(text.len());
    let (number, unit) = text.split_at(boundary);
    if number.is_empty() || number.starts_with('.') || number.ends_with('.') { return None; }
    let factor = match unit.trim_start().to_ascii_uppercase().as_str() {
        "" | "B" => 1.0,
        "K" | "KIB" => 1024.0,
        "M" | "MIB" => 1048576.0,
        "G" | "GIB" => 1073741824.0,
        "T" | "TIB" => 1099511627776.0,
        _ => return None,
    };
    let bytes = (number.parse::<f64>().ok()? * factor).round();
    (bytes.is_finite() && bytes <= MAX_SAFE_NUMBER as f64).then_some(bytes as u64)
}

fn parse_size_or_refuse(input: &str) -> Result<u64, String> {
    parse_size(input).ok_or_else(|| super::render::both("machine.error.size", &[("value", input.to_owned())]))
}

fn resolve_total(argument: Option<&str>, environment: Option<&str>, file: Option<&str>) -> Result<Total, String> {
    let (bytes, source) = if let Some(value) = argument {
        (parse_size_or_refuse(value)?, "argument")
    } else if let Some(value) = environment.filter(|value| !value.is_empty()) {
        (parse_size_or_refuse(value)?, "environment")
    } else if let Some(text) = file {
        let refuse = || super::render::both("machine.error.file", &[("file", POLICY.file.clone())]);
        let value: Value = serde_json::from_str(text).map_err(|_| refuse())?;
        FILE_SCHEMA.validate_json(text).map_err(|_| refuse())?;
        match &value["totalBytes"] {
            Value::Null => (POLICY.default_total_bytes, "default"),
            Value::String(value) => (parse_size_or_refuse(value)?, "file"),
            value => (value.as_f64().ok_or_else(refuse)? as u64, "file"),
        }
    } else {
        (POLICY.default_total_bytes, "default")
    };
    let floors = POLICY.stores.iter().map(|store| store.floor_bytes).sum();
    if bytes < floors {
        return Err(super::render::both("machine.error.floors", &[("total",super::render::bytes(bytes)), ("floors",super::render::bytes(floors))]));
    }
    Ok(Total { bytes, source })
}

pub(crate) fn load_total(repository_cache: &Path, argument: Option<&str>) -> Result<Total, String> {
    let environment = std::env::var(&POLICY.environment).ok();
    let path = repository_cache.join(&POLICY.file);
    let file = if argument.is_none() && environment.as_deref().is_none_or(str::is_empty) {
        super::read_text(&path, 256 * 1024).ok()
    } else { None };
    resolve_total(argument, environment.as_deref(), file.as_deref())
}

fn ratio(value: u64, multiplier: u64, divisor: u64) -> u64 {
    (u128::from(value) * u128::from(multiplier) / u128::from(divisor)) as u64
}

fn demand(used: u64, headroom: u64) -> u64 {
    (u128::from(used) * 10000).div_ceil(u128::from(10000 - headroom)) as u64
}

fn align_down(value: u64, align: u64) -> u64 { value / align * align }

fn host_percentage(whole: Option<u64>, percent: Option<u64>, align: u64) -> Option<u64> {
    let whole = whole.filter(|bytes| *bytes != 0)?;
    Some(align.max(align_down(ratio(whole, percent?, 100), align)))
}

/// 📏️ The machine allocation step shared with CAS status.
pub fn alignment() -> u64 { POLICY.align_bytes }

/// 🛟️ The minimum caller-available space on the host volume.
pub fn host_floor(total: Option<u64>) -> u64 {
    host_percentage(total, POLICY.host_free_floor_percent, alignment())
        .map_or(POLICY.host_free_floor_bytes, |host| host.min(POLICY.host_free_floor_bytes))
}

/// 🧱️ The space available to all caches on the host volume.
pub fn host_cap(total: Option<u64>) -> u64 {
    host_percentage(total, POLICY.host_share_percent, alignment()).unwrap_or(u64::MAX)
}

fn store_capacity(store: &Store, envelope: Option<u64>) -> u64 {
    let Some(envelope) = envelope else { return u64::MAX; };
    if !store.admits_commands { return envelope; }
    let policy = |key: &str| HEADROOM[key].as_u64().expect("authored headroom bound");
    let floor = policy("floorMinimumBytes").max(ratio(envelope, policy("floorBasisPoints"), 10000));
    envelope.saturating_sub(floor.saturating_add(ratio(envelope, policy("maximumShareBasisPoints"), 10000)))
}

fn distribute(stores: &[Store], active: &[usize], amount: u64, quota: &mut [u64]) {
    let weight: u64 = active.iter().map(|&index| stores[index].weight_basis_points).sum();
    let (amount, weight) = (u128::from(amount), u128::from(weight));
    let mut parts: Vec<_> = active.iter().map(|&index| {
        let share = amount * u128::from(stores[index].weight_basis_points);
        (index, share / weight, share % weight)
    }).collect();
    let left = amount - parts.iter().map(|row| row.1).sum::<u128>();
    parts.sort_unstable_by(|a, b| b.2.cmp(&a.2).then_with(|| stores[a.0].id.cmp(&stores[b.0].id)));
    for (place, (index, whole, _)) in parts.into_iter().enumerate() {
        quota[index] += (whole + u128::from((place as u128) < left)) as u64;
    }
}

fn split(stores: &[Store], demands: &[u64], total: u64, spare: bool) -> Vec<u64> {
    let mut quota: Vec<_> = stores.iter().map(|store| store.floor_bytes).collect();
    let mut remaining = total - quota.iter().sum::<u64>();
    let mut active: Vec<usize> = (0..stores.len()).filter(|&i| demands[i] > quota[i]).collect();
    while remaining > 0 && !active.is_empty() {
        let weight = u128::from(active.iter().map(|&index| stores[index].weight_basis_points).sum::<u64>());
        let met: Vec<_> = active.iter().copied().filter(|&i| u128::from(demands[i] - quota[i]) * weight <= u128::from(remaining) * u128::from(stores[i].weight_basis_points)).collect();
        if met.is_empty() {
            distribute(stores, &active, remaining, &mut quota);
            break;
        }
        for &i in &met {
            remaining -= demands[i] - quota[i];
            quota[i] = demands[i];
        }
        active.retain(|i| !met.contains(i));
    }
    if spare && remaining > 0 && active.is_empty() {
        distribute(stores, &(0..stores.len()).collect::<Vec<_>>(), remaining, &mut quota);
    }
    quota
}

pub(crate) fn plan(total: Total, host_free: Option<u64>, host_total: Option<u64>, uses: &[Use]) -> Plan {
    let policy = &*POLICY;
    let empty = Use::default();
    let inputs: Vec<_> = policy.stores.iter().map(|store| uses.iter().rev().find(|row| row.id == store.id).unwrap_or(&empty)).collect();
    let demands: Vec<_> = policy.stores.iter().zip(&inputs).map(|(store, row)| demand(row.used_bytes, store.headroom_basis_points)).collect();
    let floors: u64 = policy.stores.iter().map(|store| store.floor_bytes).sum();
    let used_bytes: u64 = inputs.iter().map(|row| row.used_bytes).sum();
    let demand_total: u64 = demands.iter().sum();
    let align = alignment();
    let floor = host_floor(host_total);
    let reserve = policy.host_reserve_bytes.map_or(floor, |bound| floor.max(host_percentage(host_total, policy.host_reserve_percent, align).map_or(bound, |host| host.min(bound))));
    let need_total: u64 = demands.iter().zip(&policy.stores).map(|(bytes, store)| (*bytes).max(store.floor_bytes)).sum();
    let host_budget_bytes = host_free.map(|free| {
        let slack = i128::from(free) - i128::from(reserve);
        let weighted = if used_bytes == 0 { slack } else { (slack * i128::from(demand_total)).div_euclid(i128::from(used_bytes)) };
        (i128::from(need_total) + weighted).max(0) as u64
    });
    let ceiling = total.bytes.min(host_cap(host_total));
    let effective = floors.max(ceiling.min(host_budget_bytes.unwrap_or(u64::MAX)));
    let quotas = split(&policy.stores, &demands, effective, true);
    let stores: Vec<_> = policy.stores.iter().zip(inputs.iter().zip(demands.iter().zip(quotas))).map(|(store, (row, (&demand_bytes, quota)))| {
        let quota = quota.min(store_capacity(store, row.envelope_bytes)).max(store.floor_bytes);
        let limit = ratio(quota, 10000 - store.headroom_basis_points, 10000);
        let excess = row.used_bytes.saturating_sub(limit);
        let excess = if excess > policy.tolerance_bytes { excess } else { 0 };
        let evict = excess.min(row.evictable_bytes.unwrap_or(row.used_bytes));
        let blocked = excess - evict;
        let mut fit = align_down(quota, align);
        if quota >= demand_bytes { fit = fit.max(demand_bytes.div_ceil(align) * align); }
        StorePlan { id: store.id.clone(), used_bytes: row.used_bytes, demand_bytes, quota_bytes: quota, content_limit_bytes: limit, excess_bytes: excess, evict_bytes: evict, blocked_bytes: blocked, envelope_bytes: row.envelope_bytes, resize_to_bytes: row.envelope_bytes.filter(|bytes| bytes.saturating_sub(fit) >= align).map(|_| fit), state: if blocked > 0 { "blocked" } else if evict > 0 { "evict" } else { "within" } }
    }).collect();
    let footprint_bytes: u64 = inputs.iter().map(|row| row.allocated_bytes.or(row.envelope_bytes).unwrap_or(row.used_bytes).max(row.used_bytes)).sum();
    let evict_bytes = stores.iter().map(|row| row.evict_bytes).sum();
    let blocked_bytes = stores.iter().map(|row| row.blocked_bytes).sum();
    Plan { version: 1, total_bytes: total.bytes, effective_total_bytes: effective, reserve_bytes: reserve, host_budget_bytes, pressure_bytes: host_free.map_or(0, |free| reserve.saturating_sub(free)), used_bytes, footprint_bytes, over_bytes: footprint_bytes.saturating_sub(ceiling), evict_bytes, blocked_bytes, converged: blocked_bytes == 0, stores, source: total.source }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_parser_and_precedence_match_reference() {
        for (input, expected) in [("",None),("1e3",None),(".5G",None),("1.G",None),("-1",None),("40XB",None),("1.5GiB",Some(1_610_612_736)),("512MiB",Some(536870912)),("64KiB",Some(65536)),("7B",Some(7)),("2T",Some(2199023255552))] {
            assert_eq!(parse_size(input),expected, "{input}");
        }
        assert_eq!(resolve_total(Some("40GiB"),Some("32GiB"),Some("broken")).unwrap().source,"argument");
        assert_eq!(resolve_total(None,Some("32GiB"),Some("broken")).unwrap().source,"environment");
        assert_eq!(resolve_total(None,Some(""),Some(r#"{"version":1,"totalBytes":"20GiB"}"#)).unwrap().source,"file");
        assert_eq!(resolve_total(None,None,Some(r#"{"version":1}"#)).unwrap().source,"default");
        for file in ["{","{}",r#"{"version":1,"totalBytes":"20gib"}"#] { assert!(resolve_total(None,None,Some(file)).is_err(), "{file}"); }
    }

    #[test]
    fn authored_machine_cases_match_cross_implementation_expectations() {
        let document: Value = serde_json::from_str(include_str!("../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for test in document["cases"].as_array().unwrap() {
            let uses: Vec<Use> = serde_json::from_value(test["uses"].clone()).unwrap();
            let source = if test["source"] == "default" { "default" } else { "argument" };
            let result = plan(Total{bytes:test["totalBytes"].as_u64().unwrap(),source},test["hostFreeBytes"].as_u64(),test["hostTotalBytes"].as_u64(),&uses);
            assert_eq!(json!(result.pressure_bytes > 0),test["expect"]["pressure"],"{}",test["name"]);
            assert_eq!(json!(result.evict_bytes > 0),test["expect"]["evicts"],"{}",test["name"]);
        }
    }
}
