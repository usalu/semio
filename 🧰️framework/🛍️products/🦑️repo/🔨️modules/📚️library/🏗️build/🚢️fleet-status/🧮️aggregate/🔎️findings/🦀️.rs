//! 🔎️ Findings: what an agent should look at, derived from the facts alone and ordered by severity, id and subject.

use super::estimates::Estimates;
use super::runs::short_resource;
use crate::access::{compare, n, Q};
use crate::obj;
use crate::text::{disk_bytes, disk_level, duration, fill, fill_object, gib, limit, CAS};
use semio_framework_io_ordered_json::Json;
use std::sync::LazyLock;

static TARGETS: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🚧️limits/🕳️missing-targets/🔣️.json")).expect("missing targets policy"));

struct Finding { id: String, severity: &'static str, subject: String, values: Json }

struct Collector<'a> { language: &'a str, rows: Vec<Finding> }

impl Collector<'_> {
    fn say(&mut self, id: &str, severity: &'static str, subject: impl Into<String>, values: Json) { self.rows.push(Finding { id: id.to_owned(), severity, subject: subject.into(), values }); }
}

/// 🔕️ Why a worker went quiet: `consent` (the replica cannot read its worktree, or the worker's consent door publishes the fault `consent-blocked`), `memory` or `down`.
pub fn offline_cause(worker: &Json, memory: Option<&Json>) -> &'static str {
    if worker.has("access") || worker.at("refusal").at("code").text() == "consent-blocked" { return "consent"; }
    match memory { Some(row) if !row.is_null() && !row.at("absent").flag() && (row.at("level").text() == "danger" || row.at("hold").as_bool() == Some(true)) => "memory", _ => "down" }
}

fn or<'a>(value: &'a Json, fallback: &'a Json) -> &'a Json { if value.is_null() { fallback } else { value } }

fn finite_min(left: &Json, right: &Json) -> f64 {
    let pick = |value: &Json| if value.is_number() { value.num() } else { f64::INFINITY };
    pick(left).min(pick(right))
}

fn margin(used: f64, cap: f64, free: f64, reserve: f64) -> &'static str {
    let basis = CAS["definitions"]["Admission"]["const"]["marginBasisPoints"].as_f64().unwrap_or(0.0);
    let band = (cap * basis / 10000.0).floor();
    if used > cap || free < reserve { "over" } else if used >= cap - band || free < reserve + band { "near" } else { "ok" }
}

/// 🔎️ All findings of the facts, sorted; also the number of alerts and warnings before the cut.
pub fn findings(facts: &Json, language: &str, images: &[Json], sealed: &[Json], grants: &[Json], _lease_wait: &Estimates) -> (Vec<Json>, usize, usize) {
    let mut out = Collector { language, rows: Vec::new() };
    let leases = facts.at("leases");
    let policy = |path: &[&str]| limit(&[&["findings"][..], path].concat());
    for cycle in leases.at("cycles").list() { out.say("cycle", "alert", cycle.text(), obj! {"subject" => cycle.clone()}); }
    let mut seen: Vec<(i64, String)> = Vec::new();
    let mut sorted: Vec<&Json> = leases.at("holders").list().iter().collect();
    sorted.sort_by(|left, right| left.at("pid").num().total_cmp(&right.at("pid").num()).then(compare(left.at("resource").text(), right.at("resource").text())));
    for row in sorted {
        let state = row.at("standing").at("state").text();
        let key = (row.at("pid").num() as i64, state.to_owned());
        if (state == "stuck" || state == "stale") && !seen.contains(&key) {
            seen.push(key);
            let pid = row.at("pid").clone();
            if state == "stuck" {
                let silent = row.at("standing").at("silentSeconds").num();
                out.say("holder-stuck", "alert", format!("pid {}", pid.display().unwrap_or_default()), obj! {"pid" => pid, "resource" => short_resource(row.at("resource").text()), "minutes" => n(((silent + 30.0) / 60.0).floor())});
            } else {
                let ids: Vec<&str> = row.at("standing").at("staleIds").list().iter().map(Q::text).collect();
                out.say("holder-stale", "warn", format!("pid {}", pid.display().unwrap_or_default()), obj! {"pid" => pid, "resource" => short_resource(row.at("resource").text()), "ids" => ids.join(", ")});
            }
        }
    }
    let host = facts.at("host");
    if facts.is_defined("host") && host.is_defined("pressure") && host.at("pressure").text() != "normal" {
        out.say("memory-pressure", if host.at("pressure").text() == "critical" { "alert" } else { "warn" }, "host", obj! {"pressure" => host.at("pressure").clone()});
    }
    if facts.is_defined("host") && host.at("ageSeconds").num() > policy(&["sampleStaleSeconds"]) {
        out.say("sample-stale", "warn", "host", obj! {"age" => duration(language, host.at("ageSeconds").num())});
    }
    let mut by_pid: Vec<&Json> = grants.iter().collect();
    by_pid.sort_by(|left, right| left.at("pid").num().total_cmp(&right.at("pid").num()).then(compare(left.at("id").text(), right.at("id").text())));
    for row in by_pid {
        if row.at("observedMegabytes").is_number() && row.at("reservedMegabytes").num() > 0.0 && row.at("observedMegabytes").num() * 10000.0 > row.at("reservedMegabytes").num() * policy(&["underReservedBasisPoints"]) {
            out.say("under-reserved", "warn", format!("pid {}", row.at("pid").display().unwrap_or_default()), obj! {"pid" => row.at("pid").clone(), "observed" => row.at("observedMegabytes").clone(), "reserved" => row.at("reservedMegabytes").clone()});
        }
    }
    let mut waiters: Vec<&Json> = facts.at("capacity").at("waiters").list().iter().collect();
    waiters.sort_by(|left, right| left.at("position").num().total_cmp(&right.at("position").num()));
    for row in waiters {
        if row.at("waitedSeconds").num() >= policy(&["capacityWaitSeconds"]) {
            out.say("capacity-wait", "warn", format!("pid {}", row.at("pid").display().unwrap_or_default()), obj! {"pid" => row.at("pid").clone(), "waited" => duration(language, row.at("waitedSeconds").num()), "operation" => row.at("operation").clone(), "need" => row.at("needMegabytes").clone()});
        }
    }
    let mut waited: Vec<(String, &Json)> = Vec::new();
    for row in leases.at("waiters").list() {
        let key = super::estimates::lease_key(row.at("pid"), row.at("resource").text());
        let current = waited.iter().position(|(name, _)| *name == key);
        let held = current.map_or(-1.0, |at| waited[at].1.at("waitedSeconds").num());
        if row.at("waitedSeconds").num() >= policy(&["leaseWaitSeconds"]) && held < row.at("waitedSeconds").num() {
            match current { Some(at) => waited[at].1 = row, None => waited.push((key, row)) }
        }
    }
    let mut rows: Vec<&Json> = waited.into_iter().map(|(_, row)| row).collect();
    rows.sort_by(|left, right| right.at("waitedSeconds").num().total_cmp(&left.at("waitedSeconds").num()).then(left.at("pid").num().total_cmp(&right.at("pid").num())));
    for row in rows {
        out.say("lease-wait", "warn", format!("pid {}", row.at("pid").display().unwrap_or_default()), obj! {"pid" => row.at("pid").clone(), "waited" => duration(language, row.at("waitedSeconds").num()), "resource" => short_resource(row.at("resource").text())});
    }
    if facts.is_defined("storage") {
        let storage = facts.at("storage");
        if storage.at("hostFreeBytes").is_number() && storage.at("hostFreeBytes").num() < storage.at("hostFreeFloorBytes").num() {
            out.say("disk-low", "alert", "host", obj! {"free" => gib(storage.at("hostFreeBytes").num()), "floor" => gib(storage.at("hostFreeFloorBytes").num())});
        }
        if storage.at("machine").at("overBytes").num() > 0.0 { out.say("disk-over-budget", "warn", "machine", obj! {"over" => gib(storage.at("machine").at("overBytes").num())}); }
        for row in images {
            if row.at("usedBasisPoints").is_number() && row.at("usedBasisPoints").num() >= policy(&["imageFullBasisPoints"]) {
                out.say("image-full", "warn", row.at("id").text(), obj! {"id" => row.at("id").clone(), "percent" => n((row.at("usedBasisPoints").num() / 100.0).floor())});
            }
        }
    }
    let cas = facts.at("cas");
    if cas.is_defined("reserve") && !cas.at("lastCollection").is_null() {
        let (used, cap) = (cas.at("lastCollection").at("bytes").num(), cas.at("effectiveCapBytes").num());
        let (free, reserve) = (cas.at("reserve").at("freeBytes").num(), cas.at("reserve").at("reserveBytes").num());
        let verdict = margin(used, cap, free, reserve);
        if verdict != "ok" {
            let holder = cas.at("holder");
            let over = verdict == "over";
            out.say(if over { "cas-over-cap" } else { "cas-near-cap" }, if over { "alert" } else { "warn" }, "host-store", obj! {
                "used" => gib(used), "cap" => gib(cap), "free" => gib(free), "reserve" => gib(reserve),
                "holder" => if cas.is_defined("holder") { format!("{} {}", holder.at("kind").text(), holder.at("label").text()) } else { "?".into() },
                "holderSize" => if cas.is_defined("holder") { gib(holder.at("bytes").num()) } else { "?".into() },
            });
        }
    }
    for row in sealed {
        if row.has("blocked") {
            let blocked = row.at("blocked");
            let first = if blocked.is_defined("first") { blocked.at("first").text().to_owned() } else { blocked.at("rows").display().unwrap_or_default() };
            out.say("sealed-blocked", "alert", row.at("entry").text(), obj! {"entry" => row.at("entry").clone(), "first" => first});
        } else if row.at("fresh").as_bool() == Some(false) {
            out.say("sealed-drifted", "info", row.at("entry").text(), obj! {"entry" => row.at("entry").clone(), "changed" => row.at("changed").clone()});
        }
    }
    let rate = |origin: &str, id: &str| facts.at("rates").at("origins").at(origin).at(id).list().first().map_or(0.0, Q::num);
    for machine in facts.at("fleet").at("machines").list() {
        let origin = machine.at("origin").text();
        let window = duration(language, facts.at("rates").at("windowsSeconds").list().first().map_or(0.0, Q::num));
        let (denied, read_only) = (rate(origin, "cache.skip.upload-expired-denied"), rate(origin, "cache.skip.read-only"));
        if denied > 0.0 { out.say("unit-cache-denied", "alert", origin, obj! {"origin" => origin, "count" => n(denied), "window" => window.as_str()}); }
        if read_only > 0.0 { out.say("unit-cache-read-only", "warn", origin, obj! {"origin" => origin, "count" => n(read_only), "window" => window.as_str()}); }
    }
    for diff in facts.at("fleet").at("keys").at("diffs").list() {
        if diff.at("sameSource").flag() {
            let join = |key: &str| diff.at(key).list().iter().map(Q::text).collect::<Vec<_>>().join(",");
            out.say("unit-key-machine-dependent", "warn", diff.at("crate").text(), obj! {"crate" => diff.at("crate").clone(), "origins" => join("origins"), "components" => join("differs")});
        }
    }
    let workers = facts.at("workers");
    let alert_seconds = policy(&["workerOfflineAlertSeconds"]);
    let origin_memory = |origin: &str| facts.at("memory").at("origins").get(origin);
    let mut crash_groups: Vec<((String, String), Vec<String>)> = Vec::new();
    let mut heal_groups: Vec<(String, f64, bool, Vec<String>)> = Vec::new();
    let mut heal_failures: Vec<(String, String, Json, String)> = Vec::new();
    let heal_window = duration(language, limit(&["readers", "healWindowSeconds"]));
    for worker in workers.at("rows").list() {
        let origin = worker.at("origin").text();
        let seen = finite_min(worker.at("recordAgeSeconds"), worker.at("heartbeatAgeSeconds"));
        let recorded = if worker.has("recorded") { worker.at("recorded").clone() } else { Json::from("-") };
        let stage = if worker.has("stage") { worker.at("stage").clone() } else { Json::from("-") };
        let values = |age: f64| obj! {"origin" => origin, "age" => duration(language, age), "recorded" => recorded.clone(), "stage" => stage.clone()};
        let liveness = worker.at("liveness").text();
        if liveness == "offline" {
            out.say(&format!("worker-offline-{}", offline_cause(worker, origin_memory(origin))), if seen >= alert_seconds { "alert" } else { "warn" }, origin, values(if seen.is_finite() { seen } else { 0.0 }));
        } else if liveness == "silent" && worker.at("crashLoops").list().is_empty() {
            out.say("worker-silent", "warn", origin, values(worker.at("recordAgeSeconds").num()));
        } else if liveness == "absent" && (worker.at("heartbeatAgeSeconds").is_null() || worker.at("heartbeatAgeSeconds").num() >= workers.at("offlineSeconds").num()) {
            out.say("worker-absent", "info", origin, obj! {"origin" => origin});
        }
        let disk = worker.at("disk");
        let level = disk_level(disk);
        if level == "low" || level == "critical" {
            let threshold = if level == "critical" { policy(&["workerDiskCriticalBytes"]) } else { policy(&["workerDiskLowBytes"]) };
            let largest = disk.at("largest");
            out.say("worker-disk-low", if level == "critical" { "alert" } else { "warn" }, origin, obj! {
                "origin" => origin, "free" => disk_bytes(disk.at("freeBytes").num()), "total" => disk_bytes(disk.at("totalBytes").num()), "threshold" => disk_bytes(threshold),
                "images" => disk_bytes(disk.at("imagesBytes").num()), "tickets" => disk_bytes(disk.at("ticketOutputBytes").num()),
                "largest" => if largest.is_null() { "-".to_owned() } else { format!("{} {}", largest.at("name").text(), disk_bytes(largest.at("bytes").num())) },
            });
        }
        let refused: f64 = ["cache.refused.unauthorized", "cache.refused.forbidden"].iter().map(|id| facts.at("rates").at("origins").at(origin).at(id).list().first().map_or(0.0, Q::num)).sum();
        if refused >= policy(&["workerCacheRefusedMinimum"]) {
            out.say(if worker.at("tree").at("verdict").text() == "retired" { "worker-cache-refused-retired" } else { "worker-cache-refused" }, "warn", origin, obj! {"origin" => origin, "refused" => n(refused), "window" => duration(language, facts.at("rates").at("windowsSeconds").list().first().map_or(0.0, Q::num))});
        }
        for crash in worker.at("crashLoops").list() {
            let key = (crash.at("role").text().to_owned(), crash.at("refusal").text().to_owned());
            match crash_groups.iter().position(|row| row.0 == key) { Some(at) => crash_groups[at].1.push(origin.to_owned()), None => crash_groups.push((key, vec![origin.to_owned()])) }
        }
        let mut held = 0.0;
        let mut reasserted = 0.0;
        for heal in worker.at("heals").list() {
            let action = heal.at("action").text();
            let listed = |key: &str| crate::text::policy()["findings"][key].as_array().is_some_and(|list| list.iter().any(|name| name.as_str() == Some(action)));
            let is_held = listed("heldActions") || listed("reassertActions");
            if is_held && heal.at("outcome").text() == "done" {
                if listed("heldActions") { held += heal.at("count").num(); } else { reasserted += heal.at("count").num(); }
            } else if !is_held && heal.at("outcome").text() == "done" {
                let mark = if heal.at("count").num() > 1.0 { format!("{origin} x{}", heal.at("count").display().unwrap_or_default()) } else { origin.to_owned() };
                let repeated = heal.at("count").num() >= policy(&["healRepeatedMinimum"]);
                match heal_groups.iter().position(|row| row.0 == action) {
                    Some(at) => { heal_groups[at].1 += heal.at("count").num(); heal_groups[at].2 |= repeated; heal_groups[at].3.push(mark); }
                    None => heal_groups.push((action.to_owned(), heal.at("count").num(), repeated, vec![mark])),
                }
            } else if !worker.at("heals").list().iter().any(|other| other.at("action").text() == action && other.at("outcome").text() == "done" && other.at("atMs").num() > heal.at("atMs").num()) {
                let reason = if heal.at("reason").text().is_empty() { "-" } else { heal.at("reason").text() };
                heal_failures.push((origin.to_owned(), action.to_owned(), heal.at("count").clone(), reason.to_owned()));
            }
        }
        if held > 0.0 { out.say("worker-publish-held", "warn", origin, obj! {"origin" => origin, "count" => n(held), "window" => heal_window.as_str()}); }
        if reasserted > 0.0 {
            let rebaselines: f64 = worker.at("heals").list().iter().filter(|heal| heal.at("action").text() == "rebaseline" && heal.at("outcome").text() == "done").map(|heal| heal.at("count").num()).sum();
            if rebaselines > 0.0 { out.say("worker-stale-reassert-rebaselined", "warn", origin, obj! {"origin" => origin, "count" => n(reasserted), "window" => heal_window.as_str(), "rebaselines" => n(rebaselines)}); }
            else { out.say("worker-stale-reassert", "warn", origin, obj! {"origin" => origin, "count" => n(reasserted), "window" => heal_window.as_str()}); }
        }
        let wedged: Vec<&Json> = worker.at("heals").list().iter().filter(|heal| crate::text::policy()["findings"]["wedgedActions"].as_array().is_some_and(|list| list.iter().any(|name| name.as_str() == Some(heal.at("action").text())))).collect();
        if !wedged.is_empty() {
            let mut actions: Vec<&str> = wedged.iter().map(|heal| heal.at("action").text()).collect();
            actions.sort_by(|left, right| compare(left, right));
            actions.dedup();
            let attempts: f64 = wedged.iter().map(|heal| heal.at("count").num()).sum();
            out.say("worker-replica-wedged", if actions.len() > 1 { "alert" } else { "warn" }, origin, obj! {"origin" => origin, "actions" => actions.join(", "), "attempts" => n(attempts), "window" => heal_window.as_str()});
        }
        let host_name = worker.at("hostName");
        if worker.has("hostName") && matches!(host_name.at("state").text(), "duplicate" | "named-as") {
            let others: Vec<&str> = host_name.at("others").list().iter().map(Q::text).collect();
            out.say(&format!("worker-host-name-{}", host_name.at("state").text()), "warn", origin, obj! {"origin" => origin, "label" => or(host_name.at("label"), &Json::from("-")).clone(), "others" => others.join(", ")});
        }
    }
    crash_groups.sort_by(|(left, _), (right, _)| compare(&left.0, &right.0).then(compare(&left.1, &right.1)));
    for ((role, refusal), mut origins) in crash_groups {
        origins.sort_by(|left, right| compare(left, right));
        let shown = if refusal.is_empty() { "-".to_owned() } else { refusal.clone() };
        let fix = fill(language, if refusal.to_lowercase().contains("policy") { "workers.crashloop.fix.policy" } else { "workers.crashloop.fix.other" }, &[]);
        out.say("worker-sidecar-crashloop", "alert", format!("{role}: {shown}"), obj! {"role" => role.as_str(), "refusal" => shown.as_str(), "count" => origins.len(), "origins" => origins.join(", "), "fix" => fix});
    }
    heal_groups.sort_by(|left, right| compare(&left.0, &right.0));
    for (action, count, repeated, mut origins) in heal_groups {
        origins.sort_by(|left, right| compare(left, right));
        out.say("worker-auto-healed", if repeated { "warn" } else { "info" }, action.as_str(), obj! {"action" => action.as_str(), "count" => n(count), "origins" => origins.join(", "), "window" => heal_window.as_str()});
    }
    heal_failures.sort_by(|left, right| compare(&left.0, &right.0).then(compare(&left.1, &right.1)));
    for (origin, action, attempts, reason) in heal_failures {
        out.say("worker-heal-failed", "alert", format!("{origin}: {action}"), obj! {"origin" => origin.as_str(), "action" => action.as_str(), "attempts" => attempts, "reason" => reason.as_str(), "window" => heal_window.as_str()});
    }
    let rows = workers.at("rows").list();
    let gone: Vec<&Json> = rows.iter().filter(|row| matches!(row.at("liveness").text(), "offline" | "silent")).collect();
    let here = rows.iter().filter(|row| matches!(row.at("liveness").text(), "ready" | "working" | "idle")).count();
    if !gone.is_empty() {
        let alert = gone.iter().any(|row| row.at("liveness").text() == "offline" && finite_min(row.at("recordAgeSeconds"), row.at("heartbeatAgeSeconds")) >= alert_seconds);
        let mut missing: Vec<&str> = gone.iter().map(|row| row.at("origin").text()).collect();
        missing.sort_by(|left, right| compare(left, right));
        out.say("workers-missing", if alert { "alert" } else { "warn" }, "fleet", obj! {"expected" => gone.len() + here, "present" => here, "missing" => missing.join(", ")});
    }
    let mut wardens: Vec<(String, &Json)> = Vec::new();
    let stale_seconds = policy(&["workerMemoryStaleSeconds"]);
    let local = facts.at("memory").at("local");
    for (origin, row) in facts.at("memory").at("origins").entries() {
        if !row.is_null() { match wardens.iter().position(|(name, _)| name == origin) { Some(at) => wardens[at].1 = row, None => wardens.push((origin.clone(), row)) } }
    }
    if !local.is_null() && !wardens.iter().any(|(name, _)| name == local.at("origin").text()) { wardens.push((local.at("origin").text().to_owned(), local)); }
    wardens.sort_by(|left, right| compare(&left.0, &right.0));
    for (origin, row) in &wardens {
        if row.at("absent").flag() || row.at("ageSeconds").num() > stale_seconds { continue; }
        let level = fill(language, &format!("workers.level.{}", row.at("level").text()), &[]);
        let or_mark = |value: &Json| if value.is_null() { Json::from("?") } else { value.clone() };
        if matches!(row.at("level").text(), "guard" | "danger") {
            out.say("worker-memory-tight", if row.at("level").text() == "danger" { "alert" } else { "warn" }, origin.as_str(), obj! {"origin" => origin.as_str(), "level" => level.as_str(), "available" => row.at("availableMegabytes").clone(), "guard" => row.at("guardMegabytes").clone(), "danger" => row.at("dangerMegabytes").clone(), "swap" => or_mark(row.at("swapUsedMegabytes")), "pressure" => row.at("pressure").clone()});
        }
        let counters = row.at("counters");
        let recent = rate(origin, "warden.cancelled");
        if recent > 0.0 {
            let alarm = row.at("lastAlarm");
            out.say("worker-warden-intervened", "alert", origin.as_str(), obj! {"origin" => origin.as_str(), "recent" => n(recent), "window" => duration(language, facts.at("rates").at("windowsSeconds").list().first().map_or(0.0, Q::num)), "suspended" => counters.at("suspended").clone(), "resumed" => counters.at("resumed").clone(), "cancelled" => counters.at("cancelled").clone(), "alarm" => if alarm.is_null() { "-".to_owned() } else { alarm.at("text").at(language).text().to_owned() }});
        }
        if row.at("mode").text() == "observe" { out.say("worker-warden-observing", "info", origin.as_str(), obj! {"origin" => origin.as_str(), "level" => level.as_str()}); }
        if row.at("swapUsedMegabytes").is_number() && row.at("totalMegabytes").is_number() && row.at("swapUsedMegabytes").num() * 10000.0 > row.at("totalMegabytes").num() * policy(&["workerSwapWarnBasisPoints"]) {
            out.say("worker-swap-high", "warn", origin.as_str(), obj! {"origin" => origin.as_str(), "swap" => row.at("swapUsedMegabytes").clone(), "percent" => n((row.at("swapUsedMegabytes").num() * 100.0 / row.at("totalMegabytes").num()).floor()), "total" => row.at("totalMegabytes").clone()});
        }
        let overhead = row.at("overhead");
        if !overhead.is_null() && overhead.at("cpuBasisPoints").num() > policy(&["wardenOverheadBasisPoints"]) {
            out.say("worker-warden-overhead", "warn", origin.as_str(), obj! {"origin" => origin.as_str(), "percent" => n((overhead.at("cpuBasisPoints").num() / 100.0).floor()), "tick" => n((overhead.at("tickMillisecondsP95").num() + 0.5).floor()), "resident" => n((overhead.at("residentMegabytes").num() + 0.5).floor())});
        }
    }
    let memory_incomplete = facts.at("sources").list().iter().any(|source| source.at("id").text() == "memory" && !source.at("ok").flag());
    if facts.is_defined("memory") {
        for worker in workers.at("rows").list() {
            if !matches!(worker.at("liveness").text(), "working" | "ready" | "idle") { continue; }
            let origin = worker.at("origin").text();
            let row = wardens.iter().find(|(name, _)| name == origin).map(|(_, row)| *row);
            if row.is_none() && memory_incomplete { continue; }
            let reason = match row {
                None => fill(language, "workers.warden.missing", &[]),
                Some(row) if row.at("absent").flag() => fill(language, "workers.warden.absent", &[]),
                Some(row) if row.at("ageSeconds").num() > stale_seconds => fill(language, "workers.warden.stale", &[("age", duration(language, row.at("ageSeconds").num()))]),
                _ => continue,
            };
            out.say("worker-warden-absent", "warn", origin, obj! {"origin" => origin, "reason" => reason});
        }
    }
    for row in facts.at("backlog").at("over").list() {
        out.say("replica-backlog", "warn", row.at("origin").text(), obj! {"origin" => row.at("origin").clone(), "events" => row.at("events").clone(), "bound" => row.at("bound").clone(), "source" => row.at("source").clone(), "share" => row.at("share").clone()});
    }
    for row in facts.at("backlog").at("toolOutput").list() {
        let tenths = ((row.at("bytes").num() * 10.0 + 524288.0) / 1048576.0).floor() as i64;
        let megabytes = format!("{}.{}", tenths / 10, tenths % 10);
        out.say("ticket-tool-output", "info", row.at("path").text(), obj! {"path" => row.at("path").clone(), "megabytes" => megabytes, "rewrites" => row.at("rewrites").clone(), "hours" => row.at("hours").clone(), "folder" => "🗑️generated"});
    }
    let missing = facts.at("missingTargets");
    if facts.is_defined("missingTargets") {
        let (origin, age) = (missing.at("origin").text(), duration(language, missing.at("ageSeconds").num()));
        for row in missing.at("rows").list() {
            let id = match row.at("operation").text() { "put" => "missing-target-sent", "delete" => "missing-target-deleted", _ => "missing-target" };
            let target = row.at("target").text();
            let mut tail: Vec<&str> = target.rsplit('/').take(3).collect();
            tail.reverse();
            out.say(id, "warn", tail.join("/"), obj! {"importer" => row.at("importer").clone(), "target" => target, "others" => row.at("others").clone(), "origin" => origin, "holder" => row.at("holder").text(), "age" => age.clone()});
        }
        if missing.at("total").num() as usize > missing.at("rows").list().len() {
            out.say("missing-targets-more", "info", origin, obj! {"origin" => origin, "total" => missing.at("total").clone(), "shown" => n(missing.at("rows").list().len() as f64)});
        }
        if missing.at("ageSeconds").num() > TARGETS["limits"]["staleHours"].as_f64().unwrap_or(f64::INFINITY) * 3600.0 {
            out.say("missing-targets-stale", "warn", origin, obj! {"origin" => origin, "age" => age});
        }
    }
    for source in facts.at("sources").list() {
        if !source.at("ok").flag() {
            out.say("source-failed", "warn", source.at("id").text(), obj! {"section" => source.at("id").clone(), "reason" => or(source.at("error"), &Json::from("?")).clone()});
        }
    }
    let rank = |severity: &str| match severity { "alert" => 0, "warn" => 1, _ => 2 };
    out.rows.sort_by(|left, right| rank(left.severity).cmp(&rank(right.severity)).then(compare(&left.id, &right.id)).then(compare(&left.subject, &right.subject)));
    let alerts = out.rows.iter().filter(|row| row.severity == "alert").count();
    let warnings = out.rows.iter().filter(|row| row.severity == "warn").count();
    let kept = limit(&["findings", "maximum"]) as usize;
    let language = out.language;
    let rows = out.rows.into_iter().take(kept).map(|row| {
        let text = fill_object(language, &format!("finding.{}", row.id), &row.values);
        obj! {"id" => row.id.as_str(), "severity" => row.severity, "subject" => row.subject.as_str(), "values" => row.values, "text" => text}
    }).collect();
    (rows, alerts, warnings)
}
