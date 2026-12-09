//! 💾️ Storage: the images and areas of the cache ledger from statfs and the size ledger (no tree is walked) and the machine budget plan.
//!
//! @see ../🟦️.ts `readFleetStorageV1`, ../../../🧹️cache-gc/📋️status/🦀️.rs the ledger

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_cache_status as cache;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;
use std::path::PathBuf;

/// 💾️ The storage fact of one ledger report (the JSON of `repo cache status --json`) and the observed host volume.
pub fn storage_fact(report: &Json, host_free: Option<u64>, host_total: Option<u64>, source: &str) -> Json {
    let machine = report.at("machine");
    let copy = |from: &Json, keys: &[&str]| Json::Obj(keys.iter().filter(|key| from.is_defined(key)).map(|key| (key.to_string(), from.at(key).clone())).collect());
    let images = report.at("partitions").list().iter().map(|row| copy(row, &["id", "kind", "state", "usedBytes", "capacityBytes", "budgetBytes", "source"])).collect();
    let over = report.at("areas").list().iter().filter(|row| row.at("over").flag()).map(|row| row.at("id").clone()).collect();
    let mut plan = copy(machine, &["totalBytes", "effectiveTotalBytes", "usedBytes", "footprintBytes", "overBytes", "evictBytes", "blockedBytes"]);
    plan.set("source", Json::from(source));
    obj! {"storage" => obj! {
        "hostFreeBytes" => host_free.map_or(Json::Null, Json::from),
        "hostFreeFloorBytes" => cache::machine_host_floor(host_total),
        "images" => Json::Arr(images), "overAreas" => Json::Arr(over), "machine" => plan,
    }}
}

/// 💾️ Reads the cache ledger and the machine budget plan of this checkout.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let home = ctx.env("HOME").filter(|value| !value.is_empty()).or_else(|| ctx.env("USERPROFILE")).map(PathBuf::from).or_else(std::env::home_dir).ok_or_else(|| "home directory required".to_owned())?;
    let request = match cache::parse(&["status".to_owned(), "--json".to_owned()]) { Some(Ok(request)) => request, _ => return Err("cache status request refused".to_owned()) };
    let text = match cache::run(&ctx.root, &home, &request, &ctx.language, &|| ctx.cancelled()) {
        cache::Outcome::Output(text) => text,
        cache::Outcome::Refused(message) | cache::Outcome::Cancelled(message) => return Err(message),
        cache::Outcome::Unavailable => return Err("cache status unavailable".to_owned()),
    };
    let report = Json::parse(&text).ok_or_else(|| "cache status is not JSON".to_owned())?;
    let volume = semio_framework_repo_preflight::physical::volume(&ctx.root).ok();
    let source = cache::machine_total_source(&ctx.root).unwrap_or("default");
    Ok(storage_fact(&report, volume.map(|row| row.available_bytes), volume.map(|row| row.total_bytes), source))
}
