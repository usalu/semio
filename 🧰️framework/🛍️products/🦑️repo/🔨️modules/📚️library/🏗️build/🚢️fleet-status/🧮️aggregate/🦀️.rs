//! 🧮️ Aggregates the facts into the report: runs joined across the ledgers, the queues with their waiting-time estimates, memory admitted
//! against really used, the Bazel servers, storage against its budgets, the sealed implementation, the last graph generation and the
//! findings worth an agent's attention. A pure function of its arguments.
//!
//! @see ../🟦️.ts `summarizeFleetV1`

use crate::access::{compare, n, Q};
use crate::obj;
use crate::text::limit;
use semio_framework_io_ordered_json::Json;
use std::cmp::Ordering;

#[path = "⏳️estimates/🦀️.rs"]
pub mod estimates;

#[path = "🏃️runs/🦀️.rs"]
pub mod runs;

#[path = "🔎️findings/🦀️.rs"]
pub mod findings;

pub use findings::offline_cause;
use estimates::{capacity_estimates, estimate_json, lease_estimates, lease_key};
use runs::{build_graph, build_runs, short_resource, slice_units};

fn or_value(row: &Json, key: &str, fallback: Json) -> Json { if row.has(key) { row.at(key).clone() } else { fallback } }

fn natural(left: &str, right: &str) -> Ordering {
    let split = |text: &str| {
        let digits = text.bytes().rev().take_while(u8::is_ascii_digit).count();
        let (head, tail) = text.split_at(text.len() - digits);
        (digits > 0 && head.bytes().all(|byte| byte.is_ascii_lowercase())).then(|| (head.to_owned(), tail.parse::<f64>().unwrap_or(0.0)))
    };
    match (split(left), split(right)) {
        (Some(a), Some(b)) => compare(&a.0, &b.0).then(a.1.total_cmp(&b.1)),
        _ => compare(left, right),
    }
}

fn sum(rows: &[Json], key: &str) -> f64 { rows.iter().map(|row| row.at(key).num()).sum() }

fn fleet_section(fact: &Json) -> Json {
    let mut machines: Vec<Json> = fact.at("machines").list().to_vec();
    machines.sort_by(|left, right| compare(left.at("origin").text(), right.at("origin").text()));
    let rows = fact.at("machines").list();
    let mut section = obj! {"scheduler" => fact.at("scheduler").clone()};
    if fact.is_defined("treeCode") { section.set("treeCode", fact.at("treeCode").clone()); }
    section.set("machines", Json::Arr(machines));
    section.set("queued", fact.at("queued").clone());
    section.set("executing", fact.at("executing").clone());
    section.set("offloadedIn", n(sum(rows, "offloadedIn")));
    section.set("offloadedOut", n(sum(rows, "offloadedOut")));
    section.set("refused", fact.at("refused").clone());
    section.set("declined", fact.at("offloadRejected").clone());
    section.set("retried", fact.at("retried").clone());
    section.set("cacheHit", n(sum(rows, "cacheHit")));
    section.set("cacheMiss", n(sum(rows, "cacheMiss")));
    for key in ["cache", "claims", "refusals", "keys"] { if fact.is_defined(key) { section.set(key, fact.at(key).clone()); } }
    section
}

fn cas_section(fact: &Json, at_ms: f64) -> Json {
    let used = fact.at("lastCollection").get("bytes").filter(|_| !fact.at("lastCollection").is_null()).map(Q::num);
    let mut section = obj! {"root" => fact.at("root").clone()};
    if fact.is_defined("reserve") {
        let reserve = fact.at("reserve");
        let mut shown = obj! {"reserveBytes" => reserve.at("reserveBytes").clone(), "freeBytes" => reserve.at("freeBytes").clone(), "distanceBytes" => n(reserve.at("freeBytes").num() - reserve.at("reserveBytes").num())};
        if reserve.is_defined("keepFreeBytes") { shown.set("keepFreeBytes", reserve.at("keepFreeBytes").clone()); }
        section.set("reserve", shown);
    }
    let cap = fact.at("effectiveCapBytes").num();
    section.set("usedBytes", used.map_or(Json::Null, n));
    section.set("usedBasisPoints", match used { Some(used) if cap != 0.0 => n((used * 10000.0 / cap).floor()), _ => Json::Null });
    for key in ["capBytes", "effectiveCapBytes", "highWatermarkBytes", "lowWatermarkBytes", "incrementBytes", "leases"] { section.set(key, fact.at(key).clone()); }
    let last = fact.at("lastCollection");
    section.set("lastCollection", if last.is_null() { Json::Null } else { obj! {"atMs" => last.at("atMs").clone(), "ageSeconds" => n(((at_ms - last.at("atMs").num()) / 1000.0).floor().max(0.0)), "bytes" => last.at("bytes").clone()} });
    if fact.is_defined("holder") { section.set("holder", fact.at("holder").clone()); }
    section
}

fn retention_section(fact: &Json, at_ms: f64) -> Json {
    let stale: f64 = fact.at("stale").entries().iter().map(|(_, count)| count.num()).sum();
    obj! {
        "mode" => fact.at("mode").clone(), "sweptAt" => fact.at("sweptAt").clone(),
        "ageSeconds" => if fact.at("sweptAt").num() == 0.0 { Json::Null } else { n(((at_ms - fact.at("sweptAt").num()) / 1000.0).floor().max(0.0)) },
        "entries" => fact.at("entries").clone(), "judged" => fact.at("declared").clone(), "live" => fact.at("live").clone(), "grace" => fact.at("grace").clone(),
        "stale" => n(stale), "staleByReason" => fact.at("stale").clone(), "unreached" => fact.at("unreached").clone(),
        "undeclared" => n((fact.at("entries").num() - fact.at("declared").num()).max(0.0)), "retired" => fact.at("retired").clone(), "refused" => fact.at("refused").clone(),
    }
}

fn offload_section(fact: &Json) -> Json {
    let mut builds: Vec<Json> = fact.at("builds").list().to_vec();
    builds.sort_by(|left, right| left.at("pid").num().total_cmp(&right.at("pid").num()));
    let reason = |key: &str| if fact.at("reasons").has(key) { fact.at("reasons").at(key).clone() } else { Json::Int(0) };
    let mut section = obj! {"local" => fact.at("local").clone(), "fleet" => fact.at("fleet").clone(), "builds" => Json::Arr(builds), "out" => fact.at("out").clone(), "refused" => fact.at("refused").clone(), "fellBack" => fact.at("fellBack").clone()};
    if fact.is_defined("spool") { section.set("spool", fact.at("spool").clone()); }
    section.set("deadline", reason("deadline"));
    section.set("lost", reason("operation-lost"));
    section.set("silent", reason("silent"));
    section.set("reasons", fact.at("reasons").clone());
    section
}

fn rates_section(fact: &Json) -> Json {
    let mut names: Vec<&(String, Json)> = fact.at("origins").entries().iter().collect();
    names.sort_by(|left, right| compare(&left.0, &right.0));
    let mut fleet: Vec<(String, Vec<f64>)> = Vec::new();
    let mut origins = Json::obj();
    for (origin, metrics) in names {
        origins.set(origin, metrics.clone());
        for (id, values) in metrics.entries() {
            let at = fleet.iter().position(|(name, _)| name == id).unwrap_or_else(|| { fleet.push((id.clone(), Vec::new())); fleet.len() - 1 });
            let row = &mut fleet[at].1;
            for (index, value) in values.list().iter().enumerate() {
                if row.len() <= index { row.resize(index + 1, 0.0); }
                row[index] += value.num();
            }
        }
    }
    obj! {"windowsSeconds" => fact.at("windowsSeconds").clone(), "origins" => origins, "fleet" => Json::Obj(fleet.into_iter().map(|(id, values)| (id, Json::arr(values.into_iter().map(n)))).collect())}
}

fn workers_section(fact: &Json, memory: &Json) -> Json {
    let mut sorted: Vec<&Json> = fact.at("rows").list().iter().collect();
    sorted.sort_by(|left, right| compare(left.at("origin").text(), right.at("origin").text()));
    let rows: Vec<Json> = sorted.into_iter().map(|row| {
        let mut row = row.clone();
        row.set("memory", memory.at("origins").get(row.at("origin").text()).cloned().unwrap_or(Json::Null));
        row
    }).collect();
    let count = |state: &str| rows.iter().filter(|row| row.at("liveness").text() == state).count();
    obj! {
        "offlineSeconds" => fact.at("offlineSeconds").clone(),
        "counts" => obj! {"ready" => count("ready"), "working" => count("working"), "idle" => count("idle"), "silent" => count("silent"), "offline" => count("offline"), "absent" => count("absent")},
        "rows" => Json::Arr(rows),
    }
}

fn scheduler_section(fact: &Json) -> Json {
    let running = fact.at("running").list();
    let queued = fact.at("queued").list();
    let all: Vec<Json> = running.iter().chain(queued).cloned().collect();
    obj! {
        "budgetMegabytes" => fact.at("budgetMegabytes").clone(), "reservedMegabytes" => fact.at("reservedMegabytes").clone(),
        "running" => running.len(), "queued" => queued.len(), "waiting" => queued.len(),
        "longestWaitSeconds" => n(queued.iter().map(|row| row.at("waitedSeconds").num()).fold(0.0, f64::max)),
        "sharedTickets" => n(all.iter().map(|row| row.at("tickets").num() - 1.0).sum::<f64>()),
        "jobs" => Json::arr(all.into_iter().take(limit(&["runs", "maximumRows"]) as usize)),
        "agents" => fact.at("agents").clone(),
    }
}

/// 🧮️ Aggregates the facts into the report.
pub fn summarize(facts: &Json, language: &str) -> Json {
    let lease_wait = lease_estimates(facts);
    let capacity_wait = capacity_estimates(facts);
    let runs = build_runs(facts, &lease_wait, &capacity_wait);
    let leases = facts.at("leases");
    let capacity = facts.at("capacity");
    let at_ms = facts.at("atMs").num();
    let digest_characters = limit(&["digestCharacters"]) as usize;
    let grants = capacity.at("grants").list();
    let observed_grants: Vec<&Json> = grants.iter().filter(|row| row.at("observedMegabytes").is_number()).collect();
    let host = facts.at("host");
    let number_or = |row: &Json, key: &str, fallback: Json| or_value(row, key, fallback);
    let mut memory = obj! {
        "totalMegabytes" => number_or(host, "totalMegabytes", Json::Int(0)), "availableMegabytes" => number_or(host, "availableMegabytes", Json::Int(0)),
        "floorMegabytes" => number_or(capacity, "floorMegabytes", Json::Int(0)), "spareMegabytes" => number_or(capacity, "headroomMegabytes", Json::Int(0)),
        "pressure" => number_or(host, "pressure", Json::from("normal")), "swapUsedMegabytes" => number_or(host, "swapUsedMegabytes", Json::Null), "load" => number_or(host, "load", Json::Null),
        "sampleAgeSeconds" => number_or(host, "ageSeconds", Json::Null), "cores" => number_or(host, "cores", Json::Null),
        "admittedMegabytes" => n(grants.iter().map(|row| row.at("reservedMegabytes").num()).sum()),
        "observedMegabytes" => n(observed_grants.iter().map(|row| row.at("observedMegabytes").num()).sum()),
        "unobservedGrants" => grants.len() - observed_grants.len(),
        "overReservedMegabytes" => n(observed_grants.iter().map(|row| (row.at("reservedMegabytes").num() - row.at("observedMegabytes").num()).max(0.0)).sum()),
        "underReservedMegabytes" => n(observed_grants.iter().map(|row| (row.at("observedMegabytes").num() - row.at("reservedMegabytes").num()).max(0.0)).sum()),
        "grants" => grants.len(), "waiters" => capacity.at("waiters").list().len(),
    };
    if facts.is_defined("memory") { memory.set("warden", facts.at("memory").at("local").clone()); }
    struct Queue<'a> { resource: &'a str, longest: f64, waiters: Vec<&'a Json> }
    let mut queues: Vec<Queue<'_>> = Vec::new();
    for waiter in leases.at("waiters").list() {
        let resource = waiter.at("resource").text();
        match queues.iter_mut().find(|row| row.resource == resource) { Some(row) => row.waiters.push(waiter), None => queues.push(Queue { resource, longest: 0.0, waiters: vec![waiter] }) }
    }
    let position = |row: &Json| if row.is_defined("position") { row.at("position").num() } else { f64::INFINITY };
    for queue in &mut queues {
        queue.longest = queue.waiters.iter().map(|row| row.at("waitedSeconds").num()).fold(f64::NEG_INFINITY, f64::max);
        queue.waiters.sort_by(|left, right| position(left).partial_cmp(&position(right)).unwrap_or(Ordering::Equal).then(right.at("waitedSeconds").num().total_cmp(&left.at("waitedSeconds").num())).then(left.at("pid").num().total_cmp(&right.at("pid").num())));
    }
    queues.sort_by(|left, right| right.longest.total_cmp(&left.longest).then(compare(left.resource, right.resource)));
    let lease_queues: Vec<Json> = queues.iter().take(limit(&["queues", "maximumLeaseQueues"]) as usize).map(|queue| {
        let mut holders: Vec<&Json> = leases.at("holders").list().iter().filter(|row| row.at("resource").text() == queue.resource).collect();
        holders.sort_by(|left, right| right.at("heldSeconds").num().total_cmp(&left.at("heldSeconds").num()).then(left.at("pid").num().total_cmp(&right.at("pid").num())));
        obj! {
            "resource" => short_resource(queue.resource), "class" => queue.waiters[0].at("class").clone(),
            "holders" => Json::arr(holders.into_iter().map(|row| {
                let mut value = obj! {"pid" => row.at("pid").clone(), "mode" => row.at("mode").clone(), "heldSeconds" => row.at("heldSeconds").clone(), "etaSeconds" => if row.at("standing").is_defined("etaMinutes") { n(row.at("standing").at("etaMinutes").num() * 60.0) } else { Json::Null }};
                if row.is_defined("standing") { value.set("state", row.at("standing").at("state").clone()); }
                value
            })),
            "waiters" => Json::arr(queue.waiters.iter().map(|row| {
                let mut value = obj! {"pid" => row.at("pid").clone(), "mode" => row.at("mode").clone(), "position" => if row.is_defined("position") { row.at("position").clone() } else { Json::Null }, "waitedSeconds" => row.at("waitedSeconds").clone()};
                if row.is_defined("priority") { value.set("priority", row.at("priority").clone()); }
                value.set("estimatedWaitSeconds", estimate_json(&lease_wait, &lease_key(row.at("pid"), row.at("resource").text())));
                value
            })),
        }
    }).collect();
    let prefix = facts.at("bazel").at("slotPrefix").text();
    let mut slot_holders: Vec<(String, Json)> = Vec::new();
    for row in leases.at("holders").list() {
        if !prefix.is_empty() && row.at("resource").text().starts_with(prefix) && row.at("mode").text() == "exclusive" {
            let name = slice_tail(row.at("resource").text(), prefix);
            match slot_holders.iter().position(|(key, _)| *key == name) { Some(at) => slot_holders[at].1 = row.at("pid").clone(), None => slot_holders.push((name, row.at("pid").clone())) }
        }
    }
    let mut slots: Vec<&Json> = facts.at("bazel").at("slots").list().iter().collect();
    slots.sort_by(|left, right| natural(left.at("slot").text(), right.at("slot").text()));
    let servers: Vec<Json> = slots.into_iter().map(|row| {
        let holder = slot_holders.iter().find(|(name, _)| name == row.at("slot").text()).map(|(_, pid)| pid.clone());
        let mut value = obj! {"slot" => row.at("slot").clone(), "live" => !row.at("pid").is_null(), "held" => holder.is_some(), "pid" => row.at("pid").clone(), "holderPid" => holder.unwrap_or(Json::Null), "treeMegabytes" => row.at("treeMegabytes").clone()};
        for key in ["key", "usedAt", "agent"] { if row.is_defined(key) { value.set(key, row.at(key).clone()); } }
        value
    }).collect();
    let storage = facts.at("storage");
    let mut image_rows: Vec<&Json> = storage.at("images").list().iter().collect();
    image_rows.sort_by(|left, right| compare(left.at("id").text(), right.at("id").text()));
    let images: Vec<Json> = image_rows.into_iter().map(|row| {
        let mut value = row.clone();
        let (used, capacity_bytes) = (row.at("usedBytes"), row.at("capacityBytes"));
        value.set("usedBasisPoints", if used.is_null() || capacity_bytes.is_null() || capacity_bytes.num() == 0.0 { Json::Null } else { n((used.num() * 10000.0 / capacity_bytes.num()).floor()) });
        value
    }).collect();
    let mut sealed_entries: Vec<Json> = facts.at("sealed").at("entries").list().iter().map(|row| {
        let mut value = obj! {
            "entry" => row.at("entry").clone(), "digest" => slice_units(row.at("digest").text(), digest_characters), "files" => row.at("files").clone(), "bytes" => row.at("bytes").clone(),
            "promotedAtMs" => row.at("promotedAtMs").clone(), "ageSeconds" => n(((at_ms - row.at("promotedAtMs").num()) / 1000.0).floor().max(0.0)), "fresh" => row.at("fresh").clone(), "changed" => row.at("changed").clone(),
        };
        for key in ["blocked", "last"] { if row.is_defined(key) { value.set(key, row.at(key).clone()); } }
        value
    }).collect();
    sealed_entries.sort_by(|left, right| compare(left.at("entry").text(), right.at("entry").text()));
    let generation = if facts.is_defined("generation") {
        let source = facts.at("generation");
        let verified = source.at("verified");
        obj! {
            "number" => source.at("number").clone(), "built" => source.at("built").clone(), "owners" => source.at("owners").clone(), "implementation" => slice_units(source.at("implementation").text(), digest_characters),
            "publishedAtMs" => source.at("publishedAtMs").clone(),
            "ageSeconds" => if source.at("publishedAtMs").is_null() { Json::Null } else { n(((at_ms - source.at("publishedAtMs").num()) / 1000.0).floor().max(0.0)) },
            "verified" => if verified.is_null() { Json::Null } else { obj! {"atMs" => verified.at("atMs").clone(), "ageSeconds" => n(((at_ms - verified.at("atMs").num()) / 1000.0).floor().max(0.0)), "covered" => verified.at("covered").clone(), "count" => verified.at("count").clone(), "basisPoints" => if verified.at("count").num() == 0.0 { Json::Int(0) } else { n((verified.at("covered").num() * 10000.0 / verified.at("count").num()).floor()) }} },
        }
    } else { Json::Null };
    let (found, alerts, warnings) = findings::findings(facts, language, &images, &sealed_entries, grants, &lease_wait);
    let count = |state: &str| runs.iter().filter(|row| row.at("state").text() == state).count();
    let maximum_rows = limit(&["runs", "maximumRows"]) as usize;
    let mut capacity_waiters: Vec<&Json> = capacity.at("waiters").list().iter().collect();
    capacity_waiters.sort_by(|left, right| left.at("position").num().total_cmp(&right.at("position").num()));
    let default_machine = obj! {"totalBytes" => 0, "effectiveTotalBytes" => 0, "usedBytes" => 0, "footprintBytes" => 0, "overBytes" => 0, "evictBytes" => 0, "blockedBytes" => 0, "source" => "default"};
    let mut over_areas: Vec<&str> = storage.at("overAreas").list().iter().map(Q::text).collect();
    over_areas.sort_by(|left, right| compare(left, right));
    let sealed_count = |key: &str| sealed_entries.iter().filter(|row| if key == "blocked" { row.is_defined("blocked") } else { row.at("fresh").as_bool() == Some(false) }).count();
    let mut report = obj! {
        "version" => 1, "atMs" => facts.at("atMs").clone(), "workspace" => facts.at("workspace").clone(),
        "summary" => obj! {"running" => count("running"), "blocked" => count("blocked"), "waiting" => count("waiting"), "alerts" => alerts, "warnings" => warnings},
        "memory" => memory, "runs" => Json::arr(runs.into_iter().take(maximum_rows)),
        "queues" => obj! {
            "graph" => build_graph(facts, &lease_wait),
            "capacity" => obj! {
                "floorMegabytes" => number_or(capacity, "floorMegabytes", Json::Int(0)), "spareMegabytes" => number_or(capacity, "headroomMegabytes", Json::Int(0)), "grants" => grants.len(),
                "waiters" => Json::arr(capacity_waiters.into_iter().map(|row| obj! {"id" => row.at("id").clone(), "pid" => row.at("pid").clone(), "operation" => row.at("operation").clone(), "needMegabytes" => row.at("needMegabytes").clone(), "waitedSeconds" => row.at("waitedSeconds").clone(), "reason" => row.at("reason").clone(), "reasonText" => row.at("reasonText").clone(), "position" => row.at("position").clone(), "estimatedWaitSeconds" => estimate_json(&capacity_wait, row.at("id").text())})),
            },
            "leases" => Json::Arr(lease_queues), "leasesOmitted" => n((queues.len() as f64 - limit(&["queues", "maximumLeaseQueues"])).max(0.0)),
        },
        "bazel" => obj! {"slots" => servers.len(), "live" => servers.iter().filter(|row| row.at("live").flag()).count(), "held" => servers.iter().filter(|row| row.at("held").flag()).count(), "rssMegabytes" => n(servers.iter().map(|row| row.at("treeMegabytes").num()).sum()), "servers" => Json::Arr(servers.clone())},
        "storage" => obj! {"hostFreeBytes" => number_or(storage, "hostFreeBytes", Json::Null), "hostFreeFloorBytes" => number_or(storage, "hostFreeFloorBytes", Json::Int(0)), "machine" => number_or(storage, "machine", default_machine), "overAreas" => Json::arr(over_areas.into_iter().map(Json::from)), "images" => Json::Arr(images.clone())},
        "sealed" => obj! {"mode" => or_value(facts.at("sealed"), "mode", Json::from("live")), "drifted" => sealed_count("drifted"), "blocked" => sealed_count("blocked"), "entries" => Json::Arr(sealed_entries.clone())},
        "generation" => generation,
    };
    if facts.is_defined("scheduler") { report.set("scheduler", scheduler_section(facts.at("scheduler"))); }
    if facts.is_defined("fleet") { report.set("fleet", fleet_section(facts.at("fleet"))); }
    if facts.is_defined("workers") { report.set("workers", workers_section(facts.at("workers"), facts.at("memory"))); }
    if facts.is_defined("cas") { report.set("cas", cas_section(facts.at("cas"), at_ms)); }
    if facts.is_defined("broken") { report.set("broken", facts.at("broken").clone()); }
    if facts.is_defined("health") { report.set("health", facts.at("health").clone()); }
    if facts.is_defined("fleet") { report.set("retention", if facts.at("fleet").is_defined("retention") { retention_section(facts.at("fleet").at("retention"), at_ms) } else { Json::Null }); }
    if facts.is_defined("offload") { report.set("offload", offload_section(facts.at("offload"))); }
    if facts.is_defined("rates") { report.set("rates", rates_section(facts.at("rates"))); }
    report.set("findings", Json::Arr(found));
    report.set("sources", facts.at("sources").clone());
    report
}

fn slice_tail(text: &str, prefix: &str) -> String { text[prefix.len()..].to_owned() }
