//! 🛡️ Memory: the `memory.json` every worker mirrors to the fleet store next to its readiness record, plus the state of the warden of this machine.
//!
//! @see ../🟦️.ts `readFleetMemoryV1`, `workerMemoryOfV1`

use super::order::{arrange, MEMORY};
use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::text::policy;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::Instant;

#[cfg(unix)]
pub(super) fn machine_name() -> Option<String> {
    use std::ffi::{c_char, c_int};
    unsafe extern "C" { fn gethostname(name: *mut c_char, length: usize) -> c_int; }
    let mut buffer = [0 as c_char; 256];
    if unsafe { gethostname(buffer.as_mut_ptr(), buffer.len()) } != 0 { return None; }
    let bytes: Vec<u8> = buffer.iter().take_while(|byte| **byte != 0).map(|byte| *byte as u8).collect();
    String::from_utf8(bytes).ok()
}

#[cfg(not(unix))]
pub(super) fn machine_name() -> Option<String> { std::env::var("COMPUTERNAME").ok() }

/// 🛡️ The memory fact of one origin from a validated warden state or mirror, in the order of the twin; absent mirrors have empty fields.
pub fn memory_of(origin: &str, mirror: &Json, now: u64) -> Json {
    let age = ((now as f64 - mirror.at("atMs").num()) / 1000.0).floor().max(0.0);
    let absent = mirror.at("absent").flag();
    let host = mirror.at("host");
    let alarm = mirror.at("lastAlarms").list().iter().fold(None::<&Json>, |newest, row| if newest.is_none_or(|best| row.at("atMs").num() >= best.at("atMs").num()) { Some(row) } else { newest });
    let value: Value = if absent {
        json!({"origin":origin,"ageSeconds":age,"absent":true,"mode":null,"level":null,"hold":null,"guardMegabytes":null,"dangerMegabytes":null,"availableMegabytes":null,"totalMegabytes":null,"swapUsedMegabytes":null,"swapOutMegabytesPerSecond":null,"compressedMegabytes":null,"pressure":null,"subjects":null,"subjectMegabytes":null,"suspended":null,"counters":null,"lastAlarm":null,"overhead":null})
    } else {
        let field = |source: &Json, key: &str| serde_json::from_str::<Value>(&source.at(key).compact()).unwrap_or(Value::Null);
        json!({"origin":origin,"ageSeconds":age,"absent":false,"mode":field(mirror,"mode"),"level":field(mirror,"level"),"hold":field(mirror,"hold"),
            "guardMegabytes":field(mirror,"guardMegabytes"),"dangerMegabytes":field(mirror,"dangerMegabytes"),"availableMegabytes":field(host,"availableMegabytes"),
            "totalMegabytes":field(host,"totalMegabytes"),"swapUsedMegabytes":field(host,"swapUsedMegabytes"),"swapOutMegabytesPerSecond":field(host,"swapOutMegabytesPerSecond"),
            "compressedMegabytes":field(host,"compressedMegabytes"),"pressure":field(host,"pressure"),"subjects":field(mirror.at("subjects"),"count"),"subjectMegabytes":field(mirror.at("subjects"),"megabytes"),
            "suspended":mirror.at("suspended").list().len(),
            "counters":{"suspended":field(mirror.at("counters"),"suspended"),"resumed":field(mirror.at("counters"),"resumed"),"cancelled":field(mirror.at("counters"),"cancelled")},
            "lastAlarm":alarm.map(|row| json!({"atMs":field(row,"atMs"),"action":field(row,"action"),"kind":field(row,"kind"),"pid":field(row,"pid"),"owner":field(row,"owner"),"megabytes":field(row,"megabytes"),"text":{"en":field(row.at("text"),"en"),"de":field(row.at("text"),"de")}})),
            "overhead":{"tickMillisecondsP95":field(mirror.at("overhead"),"tickMillisecondsP95"),"cpuBasisPoints":field(mirror.at("overhead"),"cpuBasisPoints"),"residentMegabytes":field(mirror.at("overhead"),"residentMegabytes")}})
    };
    arrange(&value, &MEMORY)
}

fn local_state(ctx: &Context) -> Option<Json> {
    let env = |name: &str| ctx.env(name);
    let directory = crate::host_capacity::directory(&env)?;
    Json::parse(&crate::host_capacity::warden_state(&directory, ctx.now)?.to_string())
}

fn snapshot(local: &Json, origins: &BTreeMap<String, Json>) -> Json {
    Json::obj().with("memory", Json::obj().with("local", local.clone()).with("origins", Json::Obj(origins.iter().map(|(name, memory)| (name.clone(), memory.clone())).collect())))
}

/// 🛡️ The memory facts of this machine and of every origin of the fleet store; a missing, oversized or invalid record is `null` for its origin.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let name = ctx.env("SEMIO_FLEET_ORIGIN").filter(|value| !value.is_empty()).or_else(machine_name).unwrap_or_default();
    let local = local_state(ctx).map_or(Json::Null, |state| memory_of(&name, &state, ctx.now));
    let mut origins = BTreeMap::new();
    let Some(store) = ctx.store()? else { return Ok(snapshot(&local, &origins)) };
    ctx.publish(snapshot(&local, &origins));
    let maximum = policy()["readers"]["maximumMemoryRecordBytes"].as_u64().unwrap_or(262_144);
    let (send, receive) = mpsc::channel();
    let (now, origin, own, deadline) = (ctx.now, ctx.worker_origin.clone(), (!local.is_null()).then(|| name.clone()), Instant::now() + ctx.remaining());
    ctx.spawn_observation(move || {
        if semio_framework_repo_fleet_worker_memory::collect(&store, now, origin, own, maximum, deadline, send.clone()).is_err() { let _ = send.send(json!({"type":"complete","complete":false})); }
    });
    loop {
        let Ok(frame) = receive.recv_timeout(ctx.remaining()) else { return Err(ctx.timeout()) };
        match frame["type"].as_str() {
            Some("origins") => {
                for id in frame["origins"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_str) {
                    origins.insert(id.to_owned(), if id == name { local.clone() } else { Json::Null });
                }
                ctx.publish(snapshot(&local, &origins));
            }
            Some("memory") => {
                origins.insert(frame["origin"].as_str().unwrap_or_default().to_owned(), arrange(&frame["memory"], &MEMORY));
                ctx.publish(snapshot(&local, &origins));
            }
            Some("complete") if frame["complete"] == true => break,
            Some("complete") => return Err(ctx.timeout()),
            _ => {}
        }
        if ctx.cancelled() { return Err(ctx.timeout()); }
    }
    Ok(snapshot(&local, &origins))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
