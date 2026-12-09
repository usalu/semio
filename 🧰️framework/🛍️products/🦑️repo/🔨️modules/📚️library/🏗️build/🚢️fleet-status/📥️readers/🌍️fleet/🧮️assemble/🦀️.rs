//! 🧮️ The fleet fact from what the scheduler and the cache answered: the machines with their load and counters, the cluster counters, the cache counters and claims, and the optional comparison of keys and code of the tree, in the key order of the TypeScript twin.
//!
//! @see ../../../../🌐️remote-execution/🚢️status/🟦️.ts `readRemoteExecutionFleetFactsV1`, `readFleetCacheFactsV1`

use contract::retention_valid;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::{n, Q};
use semio_framework_repo_fleet_status::obj;
use serde_json::Value;
use std::sync::LazyLock;

static EXECUTION: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🏃️execution/🧬️schema/🌐️remote-execution.json")).expect("remote execution schema"));

/// 🛡️ Whether a value is a closed `FleetLoad` table; the first problem otherwise.
pub fn load_problem(table: &Json) -> Option<String> {
    let checked = contract::validator(&EXECUTION, "FleetLoad")?;
    checked.validate_json(&table.compact()).err().map(|error| error.to_string())
}

/// 🔢️ A count as the TypeScript `whole` writes it: a finite number of at least zero rounded down, else zero.
pub fn whole(value: &Json) -> Json { if value.is_number() && value.num() >= 0.0 { n(value.num().floor()) } else { n(0.0) } }

/// 🚨️ What went wrong with the cache of the fleet.
#[derive(Clone, Debug, PartialEq)]
pub enum Fault { Unavailable, Http(u16), Malformed }

impl Fault {
    pub fn json(&self) -> Json {
        match self { Fault::Unavailable => obj! {"kind" => "unavailable"}, Fault::Malformed => obj! {"kind" => "malformed"}, Fault::Http(status) => obj! {"kind" => "http", "status" => *status as u64} }
    }
}

/// 🗄️ The cache counters, the claims and the retention of a status answer (`status`, body), or the fault that keeps them apart from observed counters.
pub fn cache_facts(answer: Result<(u16, &[u8]), Fault>) -> (Json, Option<Fault>) {
    let (status, body) = match answer { Ok(answer) => answer, Err(fault) => return (Json::obj(), Some(fault)) };
    if !(200..300).contains(&status) { return (Json::obj(), Some(Fault::Http(status))); }
    let malformed = || (Json::obj(), Some(Fault::Malformed));
    let Some(body) = std::str::from_utf8(body).ok().and_then(Json::parse) else { return malformed() };
    let counters = body.at("counters");
    let Json::Obj(rows) = counters else { return malformed() };
    if rows.iter().any(|(_, row)| row.is_null()) { return malformed(); }
    let sum = |key: &str| n(rows.iter().map(|(_, row)| whole(row.at(key)).num()).sum::<f64>());
    let mut facts = obj! {"cache" => obj! {"hits" => sum("hits"), "misses" => sum("misses"), "puts" => sum("puts")}};
    if body.is_defined("claims") {
        let claims = body.at("claims");
        if claims.is_null() { return malformed(); }
        facts.set("claims", obj! {"active" => whole(claims.at("active")), "waiting" => whole(claims.at("waiting")), "oldestSeconds" => whole(claims.at("oldestSeconds"))});
    }
    if body.is_defined("retention") && retention_valid(body.at("retention")) { facts.set("retention", body.at("retention").clone()); }
    (facts, None)
}

fn machine(row: &Json) -> Json {
    let unit = row.at("counters").at("unit");
    let mut out = obj! {"origin" => row.at("origin").clone(), "platform" => row.at("platform").at("key").clone(), "pressure" => row.at("pressure").clone(), "load" => row.at("load").clone(), "cores" => row.at("capacity").at("cores").clone(),
        "running" => row.at("running").clone(), "queued" => row.at("queued").clone(), "headroom" => row.at("headroom").clone(), "ageSeconds" => row.at("ageSeconds").clone()};
    if row.is_defined("code") { out.set("code", row.at("code").clone()); }
    out.set("worker", row.at("worker").at("state").clone());
    if row.at("worker").is_defined("why") { out.set("why", row.at("worker").at("why").clone()); }
    for key in ["offloadedIn", "offloadedOut", "refused"] { out.set(key, row.at(key).clone()); }
    if row.at("claim").is_defined("width") { out.set("width", row.at("claim").at("width").clone()); }
    out.set("cacheHit", n(unit.at("localHit").num() + unit.at("remoteHit").num()));
    out.set("cacheMiss", unit.at("miss").clone());
    out.set("cacheSkipped", if unit.is_defined("skipped") { unit.at("skipped").clone() } else { n(0.0) });
    let reasons: Vec<(String, Json)> = row.at("counters").at("skipReasons").entries().iter().map(|(name, value)| (name.clone(), whole(value))).filter(|(_, value)| value.num() > 0.0).collect();
    out.set("cacheSkipReasons", Json::Obj(reasons));
    out
}

/// 🌍️ The fleet fact.
pub fn fleet_fact(scheduler: &str, table: &Json, cache: Json, keys: Option<Json>, tree: Option<String>) -> Json {
    let mut fact = obj! {"scheduler" => scheduler, "expireSeconds" => whole(table.at("expireSeconds")), "machines" => Json::Arr(table.at("machines").list().iter().map(machine).collect()),
        "queued" => table.at("queued").clone(), "executing" => table.at("executing").clone(), "offloadRejected" => table.at("counters").at("offloadRejected").clone(),
        "refused" => table.at("counters").at("refused").clone(), "retried" => table.at("counters").at("retried").clone()};
    if !table.at("refusals").list().is_empty() { fact.set("refusals", table.at("refusals").clone()); }
    for (key, value) in cache.entries() { fact.set(key, value.clone()); }
    if let Some(keys) = keys { fact.set("keys", keys); }
    if let Some(tree) = tree { fact.set("treeCode", Json::from(tree)); }
    fact
}
