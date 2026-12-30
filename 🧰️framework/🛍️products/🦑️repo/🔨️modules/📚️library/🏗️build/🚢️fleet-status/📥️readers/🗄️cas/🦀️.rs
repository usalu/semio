//! 🗄️ Host store: the cap in force with its watermarks and the last finished collection from the usage hint the collector leaves, and the leased and expired transient inputs from the census the last complete scan left. It reads no object tree and no lease ledger.
//!
//! @see ../🟦️.ts `readFleetCasV1`, ../../../🗄️cas/📋️status/🦀️.rs the status owner

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_cache_status::Outcome;
use semio_framework_repo_cas_status as status;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;

/// 🗄️ The cas fact of one status report (the JSON of `repo cache cas status --json`).
pub fn cas_fact(report: &Json) -> Json {
    let census = report.at("census");
    let leased = census.at("classes").at("leased");
    let expired = census.at("classes").at("expired");
    let number_or = |value: &Json, fallback: Json| if value.is_null() { fallback } else { value.clone() };
    let mut fact = obj! {"root" => report.at("root").clone()};
    if report.is_defined("reserveBytes") {
        let mut reserve = obj! {"reserveBytes" => report.at("reserveBytes").clone(), "freeBytes" => report.at("partition").at("freeBytes").clone()};
        if report.is_defined("keepFreeBytes") { reserve.set("keepFreeBytes", report.at("keepFreeBytes").clone()); }
        fact.set("reserve", reserve);
    }
    for key in ["capBytes", "effectiveCapBytes", "highWatermarkBytes", "lowWatermarkBytes", "incrementBytes"] { fact.set(key, report.at(key).clone()); }
    fact.set("leases", obj! {"leased" => number_or(leased.at("objects"), Json::from(0_u64)), "expired" => number_or(expired.at("objects"), Json::from(0_u64)), "leasedBytes" => number_or(leased.at("bytes"), Json::Null), "expiredBytes" => number_or(expired.at("bytes"), Json::Null)});
    fact.set("lastCollection", if report.at("lastCollection").is_null() { Json::Null } else { obj! {"atMs" => report.at("lastCollection").at("atMs").clone(), "bytes" => report.at("lastCollection").at("bytes").clone()} });
    if !census.is_null() {
        let mut candidates: Vec<(String, String, f64, Json)> = census.at("holders").list().iter().map(|row| (row.at("kind").text().to_owned(), row.at("label").text().to_owned(), row.at("bytes").num(), row.at("bytes").clone())).collect();
        candidates.push(("unreferenced".to_owned(), "nobody".to_owned(), census.at("classes").at("unreferenced").at("bytes").num(), census.at("classes").at("unreferenced").at("bytes").clone()));
        let mut best = 0;
        for (index, row) in candidates.iter().enumerate() { if row.2 > candidates[best].2 { best = index; } }
        let (kind, label, _, bytes) = &candidates[best];
        fact.set("holder", obj! {"kind" => kind.as_str(), "label" => label.as_str(), "bytes" => bytes.clone()});
    }
    obj! {"cas" => fact}
}

/// 🗄️ Reads the host CAS status of this machine.
pub fn read(ctx: &Context) -> Result<Json, String> {
    if !status::supports_workspace(&ctx.root) { return Err("cas status policy of this checkout differs from the native one".to_owned()); }
    let request = match status::parse(&["cas".to_owned(), "status".to_owned(), "--json".to_owned()]) { Some(Ok(request)) => request, _ => return Err("cas status request refused".to_owned()) };
    match status::run(request, &ctx.language, &|| ctx.cancelled()) {
        Outcome::Output(text) => Json::parse(&text).map(|report| cas_fact(&report)).ok_or_else(|| "cas status is not JSON".to_owned()),
        Outcome::Refused(message) | Outcome::Cancelled(message) => Err(message),
        Outcome::Unavailable => Err("cas status unavailable".to_owned()),
    }
}
