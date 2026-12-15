//! 🧮️ Derives findings, wait chains and process phases from one facts document; a pure function of the facts, the policy and the rule catalogue.
//! @see ../🧮️analysis/🟦️.ts

use crate::{areas, clip, fill_data, label, num, protocol, round, Json, Q, BUDGET, PATTERNS, POLICY, RULES};
use std::collections::{HashMap, HashSet};

/// 🔎️ One catalogued finding.
pub struct Finding { pub id: String, pub area: String, pub severity: &'static str, pub json: Json }

/// 🧮️ Everything the analysis derives from one facts document.
pub struct Analysis { pub findings: Vec<Finding>, pub waits: Vec<Json>, pub waits_kind: Vec<&'static str>, pub processes: Vec<Json> }

type Data = Vec<(String, Json)>;

fn d(rows: &[(&str, Json)]) -> Data { rows.iter().map(|(key, value)| ((*key).to_owned(), value.clone())).collect() }
fn f(value: f64) -> Json { Json::Float(value) }
fn t(value: &str) -> Json { Json::Str(value.to_owned()) }
fn o(value: Option<f64>) -> Json { value.map_or(Json::Null, Json::Float) }
fn tenth(value: f64) -> f64 { round(value * 10.0) / 10.0 }
fn rank(severity: &str) -> usize { match severity { "error" => 0, "warn" => 1, _ => 2 } }

fn text_pair(row: &Json, data: &Data) -> Json { Json::obj().with("en", Json::Str(fill_data(row.g("en").s(), data))).with("de", Json::Str(fill_data(row.g("de").s(), data))) }

struct Sink { found: Vec<Finding>, areas: Vec<&'static str> }

impl Sink {
    fn add(&mut self, id: &str, severity: &'static str, subject: &str, data: Data, owner: Option<&str>) {
        let rule = RULES.g(id);
        assert!(!rule.is_null(), "Catalogued doctor rule required: {id}");
        assert!(rule.g("severities").as_array().iter().any(|row| row.s() == severity), "Doctor rule {id} cannot take severity {severity}");
        let mut declared: Vec<&str> = rule.g("data").as_array().iter().map(|row| row.s()).collect();
        let mut given: Vec<&str> = data.iter().map(|(key, _)| key.as_str()).collect();
        declared.sort_unstable();
        given.sort_unstable();
        assert!(declared == given, "Doctor rule {id} needs data {declared:?} but got {given:?}");
        let fix = rule.g("fix");
        let mut fixed = Json::obj().with("kind", fix.g("kind").clone());
        if !fix.g("command").is_null() { fixed.set("command", Json::Str(fill_data(fix.g("command").s(), &data))); }
        if !fix.g("repair").is_null() { fixed.set("repair", fix.g("repair").clone()); }
        fixed.set("note", text_pair(fix.g("note"), &data));
        let owner = owner.filter(|name| { let mut chars = name.chars(); chars.next().is_some_and(|c| c.is_ascii_lowercase()) && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') }).unwrap_or(rule.g("owner").s());
        let area = rule.g("area").s();
        let json = Json::obj().with("id", t(id)).with("area", t(area)).with("owner", t(owner)).with("severity", t(severity)).with("subject", Json::Str(subject.chars().take(300).collect())).with("data", Json::Obj(data.clone())).with("title", text_pair(rule.g("title"), &data)).with("detail", text_pair(rule.g("detail"), &data)).with("fix", fixed);
        self.found.push(Finding { id: id.to_owned(), area: area.to_owned(), severity, json });
    }
}

struct Proc { pid: f64, parent: f64, age: f64, rss: f64, cpu: f64, command: String }

fn party(pid: f64, command: &str, role: &str, held: Option<f64>, reserved: Option<f64>) -> Json {
    Json::obj().with("pid", f(pid)).with("command", t(command)).with("role", t(role)).with("heldSeconds", o(held)).with("reservedMegabytes", o(reserved))
}

fn pick_holder(rows: &[Json]) -> Option<&Json> {
    let mut holders: Vec<&Json> = rows.iter().filter(|row| row.g("role").s() == "holder").collect();
    holders.sort_by(|a, b| b.g("heldSeconds").n().partial_cmp(&a.g("heldSeconds").n()).unwrap().then(a.g("pid").n().partial_cmp(&b.g("pid").n()).unwrap()));
    holders.first().copied().or(rows.first())
}

/// 🔬️ Derives the findings, the wait chains and the process phases from the facts.
pub fn analyze(facts: &Json) -> Analysis {
    let policy = &*POLICY;
    let mut sink = Sink { found: Vec::new(), areas: areas() };
    let table: Vec<Proc> = facts.g("processes").as_array().iter().map(|row| Proc { pid: row.g("pid").n(), parent: row.g("parent").n(), age: row.g("ageSeconds").n(), rss: row.g("rssMegabytes").n(), cpu: row.g("cpuPercent").n(), command: row.g("command").s().to_owned() }).collect();
    let by_pid: HashMap<u64, &Proc> = table.iter().map(|row| (row.pid as u64, row)).collect();
    let leases = facts.g("leases");
    let capacity = facts.g("capacity");
    let host = facts.g("host");
    let storage = facts.g("storage");
    let mut labels: HashMap<u64, String> = HashMap::new();
    for key in ["holders", "waiters"] { for row in leases.g(key).as_array() { labels.insert(row.g("pid").n() as u64, label(row.g("command").s())); } }
    for row in &table { labels.insert(row.pid as u64, label(&row.command)); }
    let command_of = |pid: f64| labels.get(&(pid as u64)).cloned().unwrap_or_else(|| "?".to_owned());
    let dead: Vec<f64> = leases.g("deadHolders").as_array().iter().map(|row| row.n()).collect();

    for probe in facts.g("probes").as_array() {
        let area = probe.g("area").s();
        let overrides = policy.g("probe").g("timeoutOverrides").g(area);
        match probe.g("status").s() {
            "failed" => sink.add("doctor.probe-failed", "warn", area, d(&[("area", t(area)), ("reason", Json::Str(probe.g("reason").as_str().unwrap_or("unknown").to_owned()))]), None),
            "timeout" => sink.add("doctor.probe-timeout", "warn", area, d(&[("area", t(area)), ("seconds", f(round(overrides.on().unwrap_or(policy.g("probe").g("timeoutMilliseconds").n()) / 1000.0)))]), None),
            "unavailable" => sink.add("doctor.probe-unavailable", "info", area, d(&[("area", t(area)), ("reason", Json::Str(probe.g("reason").as_str().unwrap_or("nothing to read").to_owned()))]), None),
            _ => {}
        }
    }

    let mut waits: Vec<Json> = Vec::new();
    let mut wait_kinds: Vec<&'static str> = Vec::new();
    let waiting: HashSet<u64> = leases.g("waiters").as_array().iter().chain(capacity.g("waiters").as_array()).map(|row| row.g("pid").n() as u64).collect();
    let holders_of = |hash: &str| -> Vec<&Json> { leases.g("holders").as_array().iter().filter(|row| row.g("hash").s() == hash).collect() };
    let rows_behind = |waiter: &Json, blockers: &[f64]| -> Vec<Json> {
        let mut seen: Vec<f64> = Vec::new();
        let mut rows = Vec::new();
        for pid in blockers {
            if seen.contains(pid) || *pid == waiter.g("pid").n() { continue; }
            seen.push(*pid);
            rows.push(match holders_of(waiter.g("hash").s()).iter().find(|row| row.g("pid").n() == *pid) { Some(held) => party(*pid, &command_of(*pid), "holder", Some(held.g("heldSeconds").n()), None), None => party(*pid, &command_of(*pid), "ahead", None, None) });
        }
        rows
    };
    for waiter in leases.g("waiters").as_array() {
        let blockers: Vec<f64> = waiter.g("blockers").as_array().iter().map(|row| row.n()).collect();
        let behind = rows_behind(waiter, &blockers);
        let mut root = pick_holder(&behind).cloned();
        let mut state = "unknown";
        let mut visited: Vec<f64> = vec![waiter.g("pid").n()];
        let mut hop = 0;
        while let Some(current) = root.clone() {
            if hop >= 8 { break; }
            hop += 1;
            visited.push(current.g("pid").n());
            let next = leases.g("waiters").as_array().iter().find(|row| row.g("pid").n() == current.g("pid").n());
            let Some(next) = next else {
                state = if dead.contains(&current.g("pid").n()) { "gone" } else if by_pid.contains_key(&(current.g("pid").n() as u64)) { "running" } else { "unknown" };
                break;
            };
            let next_blockers: Vec<f64> = next.g("blockers").as_array().iter().map(|row| row.n()).filter(|pid| *pid != next.g("pid").n()).collect();
            let rows: Vec<Json> = next_blockers.iter().map(|pid| match holders_of(next.g("hash").s()).iter().find(|row| row.g("pid").n() == *pid) { Some(held) => party(*pid, &command_of(*pid), "holder", Some(held.g("heldSeconds").n()), None), None => party(*pid, &command_of(*pid), "ahead", None, None) }).collect();
            match pick_holder(&rows) {
                Some(candidate) if !visited.contains(&candidate.g("pid").n()) => root = Some(candidate.clone()),
                _ => { state = "waiting"; break; }
            }
        }
        let owner = waiter.g("owner").s();
        let owner = if !owner.is_empty() && owner.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && owner.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') { owner } else { "leases" };
        waits.push(Json::obj().with("kind", t("lease")).with("pid", f(waiter.g("pid").n())).with("command", Json::Str(command_of(waiter.g("pid").n()))).with("waitedSeconds", f(waiter.g("waitedSeconds").n())).with("subject", Json::Str(clip(waiter.g("resource").s()))).with("reason", Json::Null).with("owner", t(owner)).with("position", waiter.g("position").clone()).with("behind", Json::Arr(behind)).with("root", root.map_or(Json::Null, |row| Json::obj().with("pid", row.g("pid").clone()).with("command", row.g("command").clone()).with("heldSeconds", row.g("heldSeconds").clone()).with("state", t(state)))));
        wait_kinds.push("lease");
    }
    let mut grants: Vec<&Json> = capacity.g("grants").as_array().iter().collect();
    grants.sort_by(|a, b| b.g("reservedMegabytes").n().partial_cmp(&a.g("reservedMegabytes").n()).unwrap().then(a.g("pid").n().partial_cmp(&b.g("pid").n()).unwrap()));
    for waiter in capacity.g("waiters").as_array() {
        let behind: Vec<Json> = grants.iter().take(3).map(|grant| party(grant.g("pid").n(), &command_of(grant.g("pid").n()), "grant", Some(grant.g("heldSeconds").n()), Some(grant.g("reservedMegabytes").n()))).collect();
        let root = grants.first().map_or(Json::Null, |top| { let pid = top.g("pid").n(); Json::obj().with("pid", f(pid)).with("command", Json::Str(command_of(pid))).with("heldSeconds", f(top.g("heldSeconds").n())).with("state", t(if waiting.contains(&(pid as u64)) { "waiting" } else if by_pid.contains_key(&(pid as u64)) { "running" } else { "unknown" })) });
        waits.push(Json::obj().with("kind", t("capacity")).with("pid", f(waiter.g("pid").n())).with("command", Json::Str(command_of(waiter.g("pid").n()))).with("waitedSeconds", f(waiter.g("waitedSeconds").n())).with("subject", t(waiter.g("operation").s())).with("reason", waiter.g("reason").clone()).with("owner", t("host-capacity")).with("position", Json::Null).with("behind", Json::Arr(behind)).with("root", root));
        wait_kinds.push("capacity");
    }
    let mut order: Vec<usize> = (0..waits.len()).collect();
    order.sort_by(|a, b| waits[*b].g("waitedSeconds").n().partial_cmp(&waits[*a].g("waitedSeconds").n()).unwrap().then(waits[*a].g("pid").n().partial_cmp(&waits[*b].g("pid").n()).unwrap()));
    let waits_kind: Vec<&'static str> = order.iter().map(|at| wait_kinds[*at]).collect();
    let waits: Vec<Json> = order.iter().map(|at| waits[*at].clone()).collect();

    if !host.is_null() {
        let hp = policy.g("host");
        match host.g("pressure").s() {
            "critical" => sink.add("host.memory-pressure", "error", "memory", d(&[("pressure", t("critical"))]), None),
            "warn" => sink.add("host.memory-pressure", "warn", "memory", d(&[("pressure", t("warn"))]), None),
            _ => {}
        }
        let floor = host.g("floorMegabytes").n();
        if floor > 0.0 {
            let data = d(&[("availableMegabytes", f(host.g("availableMegabytes").n())), ("floorMegabytes", f(floor)), ("totalMegabytes", f(host.g("totalMegabytes").n()))]);
            let available = host.g("availableMegabytes").n();
            if available <= floor { sink.add("host.low-memory", "error", "memory", data, None); } else if available * 100.0 < floor * (100.0 + hp.g("lowMemoryHeadroomPercent").n()) { sink.add("host.low-memory", "warn", "memory", data, None); }
        }
        let swap = host.g("swapUsedMegabytes").on();
        let swap_out = host.g("swapOutMegabytesPerSecond").on();
        if swap.is_some_and(|v| v >= hp.g("swapWarnMegabytes").n()) || swap_out.is_some_and(|v| v >= hp.g("swapOutWarnMegabytesPerSecond").n()) { sink.add("host.swap-high", "warn", "swap", d(&[("swapUsedMegabytes", o(swap)), ("swapOutMegabytesPerSecond", o(swap_out.map(tenth)))]), None); }
        if let Some(load) = host.g("load").on() {
            let ratio = load / host.g("cores").n();
            let data = d(&[("load", f(tenth(load))), ("cores", f(host.g("cores").n()))]);
            if ratio >= hp.g("loadPerCoreError").n() { sink.add("host.load-high", "error", "load", data, None); } else if ratio >= hp.g("loadPerCoreWarn").n() { sink.add("host.load-high", "warn", "load", data, None); }
        }
        if let (Some(open), Some(maximum)) = (host.g("openFiles").on(), host.g("openFilesMaximum").on()) {
            let percent = (100.0 * open / maximum).floor();
            if percent >= hp.g("openFilesWarnPercent").n() { sink.add("host.open-files-high", "warn", "files", d(&[("openFiles", f(open)), ("openFilesMaximum", f(maximum)), ("percent", f(percent))]), None); }
        }
        if let Some(images) = host.g("attachedImages").on() {
            if images >= hp.g("imagesError").n() { sink.add("host.images-many", "error", "images", d(&[("attachedImages", f(images)), ("limit", f(hp.g("imagesError").n()))]), None); } else if images >= hp.g("imagesWarn").n() { sink.add("host.images-many", "warn", "images", d(&[("attachedImages", f(images)), ("limit", f(hp.g("imagesWarn").n()))]), None); }
        }
        if host.g("governor").s() == "off" { sink.add("capacity.governor-off", "warn", "SEMIO_HOST_CAPACITY", d(&[]), None); }
    }

    let arbitration = facts.g("diskArbitration");
    if !arbitration.is_null() {
        let ap = policy.g("diskArbitration");
        let (hung, orphans) = (arbitration.g("hungProcesses").n(), arbitration.g("orphanImageHelpers").on());
        let recovery = ap.g("recoveryCommand").clone();
        if arbitration.g("probe").s() == "timedOut" {
            sink.add("host.disk-arbitration-wedged", "error", "diskarbitrationd", d(&[("probeSeconds", f(arbitration.g("probeSeconds").n())), ("hungProcesses", f(hung)), ("orphanImageHelpers", o(orphans)), ("recovery", recovery)]), None);
        } else if hung >= ap.g("hungProcessesWarn").n() || orphans.is_some_and(|count| count >= ap.g("orphanImageHelpersWarn").n()) {
            sink.add("host.disk-arbitration-hung-processes", "warn", "diskarbitrationd", d(&[("hungProcesses", f(hung)), ("orphanImageHelpers", o(orphans)), ("hungAgeSeconds", f(ap.g("hungAgeSeconds").n())), ("recovery", recovery)]), None);
        }
    }

    let daemons = policy.g("eventDaemons");
    for daemon in facts.g("eventDaemons").as_array() {
        let (rss, cpu) = (daemon.g("rssMegabytes").n(), daemon.g("cpuPercent").n());
        let severity = if rss >= daemons.g("rssErrorMegabytes").n() { "error" } else if rss >= daemons.g("rssWarnMegabytes").n() || cpu >= daemons.g("cpuWarnPercent").n() { "warn" } else { continue };
        let program = daemon.g("program").s();
        sink.add("host.event-daemon-heavy", severity, program, d(&[("program", Json::str(program)), ("pid", f(daemon.g("pid").n())), ("rssMegabytes", f(rss)), ("cpuPercent", f(tenth(cpu))), ("rssWarnMegabytes", f(daemons.g("rssWarnMegabytes").n())), ("cpuWarnPercent", f(daemons.g("cpuWarnPercent").n())), ("recovery", Json::str(format!("{} {program}", daemons.g("recoveryCommand").s())))]), None);
    }

    if !storage.is_null() {
        let sp = policy.g("storage");
        let directory = |id: &str| BUDGET.g("partitions").g(id).g("directory").s().to_owned();
        if let (Some(free), Some(total)) = (storage.g("hostFreeBytes").on(), storage.g("hostTotalBytes").on()) {
            if total > 0.0 {
                let data = d(&[("freeBytes", f(free)), ("totalBytes", f(total)), ("freePercent", f((100.0 * free / total).floor()))]);
                if free < sp.g("hostFreeErrorBytes").n() { sink.add("storage.host-free-low", "error", "cache-disk", data, None); } else if free < sp.g("hostFreeWarnBytes").n() { sink.add("storage.host-free-low", "warn", "cache-disk", data, None); }
            }
        }
        for part in storage.g("partitions").as_array() {
            let id = part.g("id").s();
            let pid = d(&[("partition", t(id))]);
            let state = part.g("state").s();
            if part.g("image").s() == "damaged" { sink.add("storage.image-damaged", "error", id, pid.clone(), None); }
            if part.g("image").s() == "ok" && state == "absent" && part.g("backing").s() == "missing" { sink.add("storage.backing-missing", "error", id, pid.clone(), None); }
            if state == "misplaced" { sink.add("storage.image-misplaced", "error", id, d(&[("partition", t(id)), ("attachedAt", Json::Str(part.g("attachedAt").as_str().unwrap_or("-").to_owned())), ("device", Json::Str(part.g("device").as_str().unwrap_or("-").to_owned())), ("directory", Json::Str(directory(id)))]), None); }
            if state == "detached" { sink.add(if storage.g("loaderBlocked").as_bool() == Some(true) { "storage.image-detached-blocking" } else { "storage.image-detached" }, "error", id, d(&[("partition", t(id)), ("directory", Json::Str(directory(id)))]), None); }
            if part.g("publication").s() != "none" {
                let age = part.g("publicationAgeSeconds").on().unwrap_or(0.0);
                sink.add("storage.publication-pending", if age >= sp.g("publicationErrorSeconds").n() { "error" } else { "info" }, id, d(&[("partition", t(id)), ("which", part.g("publication").clone()), ("ageSeconds", f(age))]), None);
            }
            if let (true, "ok", Some(image), Some(need)) = (state == "mounted", part.g("image").s(), part.g("imageBytes").on(), part.g("needBytes").on()) {
                if need > 0.0 && image - sp.g("imageTrailerBytes").n() + sp.g("imageUnitBytes").n() < need { sink.add("storage.image-below-need", "error", id, d(&[("partition", t(id)), ("imageBytes", f(image)), ("needBytes", f(need))]), None); }
            }
            if let (true, Some(free), Some(capacity)) = (state == "mounted", part.g("freeBytes").on(), part.g("capacityBytes").on()) {
                if capacity > 0.0 {
                    let floor = sp.g("floorBytes").g(id).on();
                    let percent = (100.0 * free / capacity).floor();
                    let data = d(&[("partition", t(id)), ("freeBytes", f(free)), ("capacityBytes", f(capacity)), ("freePercent", f(percent))]);
                    if let Some(floor) = floor.filter(|floor| free < *floor) { sink.add("storage.image-below-floor", "error", id, d(&[("partition", t(id)), ("freeBytes", f(free)), ("floorBytes", f(floor))]), None); } else if percent < sp.g("freePercentError").n() { sink.add("storage.image-low", "error", id, data, None); } else if percent < sp.g("freePercentWarn").n() { sink.add("storage.image-low", "warn", id, data, None); }
                }
            }
        }
    }

    let essential: Vec<&str> = policy.g("tools").g("essential").as_array().iter().map(|row| row.s()).collect();
    for row in facts.g("tools").g("rows").as_array() {
        let id = row.g("id").s();
        match row.g("state").s() {
            "missing" => { let main = essential.contains(&id); sink.add(if main { "tools.missing-essential" } else { "tools.missing" }, if main { "error" } else { "warn" }, id, d(&[("tool", t(id))]), None); }
            "drift" => sink.add("tools.pin-drift", "warn", id, d(&[("tool", t(id)), ("found", row.g("found").clone()), ("pinned", row.g("pin").clone())]), None),
            _ => {}
        }
    }
    for lock in facts.g("tools").g("wasmLocks").as_array() {
        if lock.g("version") != lock.g("pinned") { sink.add("tools.wasm-lock-drift", "error", lock.g("path").s(), d(&[("path", lock.g("path").clone()), ("found", Json::Str(lock.g("version").as_str().unwrap_or("unreadable").to_owned())), ("pinned", lock.g("pinned").clone())]), None); }
    }

    for shadow in facts.g("tools").g("pathShadows").as_array() {
        sink.add("tools.path-shadow", "warn", shadow.g("tool").s(), d(&[("tool", shadow.g("tool").clone()), ("path", shadow.g("path").clone()), ("found", Json::Str(shadow.g("version").as_str().unwrap_or("unknown").to_owned())), ("pinned", shadow.g("pinned").clone())]), None);
    }

    let worktree = facts.g("tools").g("worktreeVolume");
    if !worktree.is_null() {
        let volume = worktree.g("volume").s();
        if !volume.is_empty() && !policy.g("tools").g("nativeVolumes").as_array().iter().any(|row| row.s().eq_ignore_ascii_case(volume)) {
            sink.add("tools.worktree-volume", "warn", worktree.g("path").s(), d(&[("path", worktree.g("path").clone()), ("volume", worktree.g("volume").clone())]), None);
        }
    }

    if !leases.is_null() {
        let lp = policy.g("leases");
        for cycle in leases.g("cycles").as_array() {
            let members: Vec<&str> = cycle.g("members").as_array().iter().map(|row| row.s()).collect();
            sink.add("leases.cycle", "error", &members.join(" → "), d(&[("members", Json::Str(members.join(", "))), ("victim", cycle.g("victim").clone())]), None);
        }
        let mut seen: Vec<String> = Vec::new();
        for holder in leases.g("holders").as_array() {
            let key = format!("{}\0{}", num(holder.g("pid").n()), holder.g("hash").s());
            if seen.contains(&key) || holder.g("mode").s() != "exclusive" { continue; }
            seen.push(key);
            let behind = leases.g("waiters").as_array().iter().filter(|row| row.g("hash").s() == holder.g("hash").s() && row.g("pid").n() != holder.g("pid").n()).count() as f64;
            let held = holder.g("heldSeconds").n();
            let data = d(&[("resource", holder.g("resource").clone()), ("class", holder.g("class").clone()), ("owner", holder.g("owner").clone()), ("mode", holder.g("mode").clone()), ("pid", holder.g("pid").clone()), ("command", Json::Str(command_of(holder.g("pid").n()))), ("heldSeconds", f(held)), ("waiters", f(behind))]);
            let owner = holder.g("owner").s();
            if behind > 0.0 && held >= lp.g("holdErrorSeconds").n() { sink.add("leases.hold-long", "error", holder.g("resource").s(), data, Some(owner)); } else if behind > 0.0 && held >= lp.g("holdWarnSeconds").n() || held >= lp.g("holdErrorSeconds").n() { sink.add("leases.hold-long", "warn", holder.g("resource").s(), data, Some(owner)); }
        }
        for waiter in leases.g("waiters").as_array() {
            if waiter.g("waitedSeconds").n() < lp.g("waitWarnSeconds").n() { continue; }
            let chain = waits.iter().zip(&waits_kind).find(|(row, kind)| **kind == "lease" && row.g("pid").n() == waiter.g("pid").n() && row.g("subject").s() == clip(waiter.g("resource").s()));
            let root = chain.map(|(row, _)| row.g("root")).filter(|root| !root.is_null());
            let severity = if waiter.g("waitedSeconds").n() >= lp.g("waitErrorSeconds").n() { "error" } else { "warn" };
            sink.add("leases.wait-long", severity, waiter.g("resource").s(), d(&[("resource", Json::Str(clip(waiter.g("resource").s()))), ("class", waiter.g("class").clone()), ("owner", waiter.g("owner").clone()), ("mode", waiter.g("mode").clone()), ("pid", waiter.g("pid").clone()), ("command", Json::Str(command_of(waiter.g("pid").n()))), ("waitedSeconds", waiter.g("waitedSeconds").clone()), ("position", waiter.g("position").clone()), ("queued", waiter.g("queued").clone()), ("rootPid", root.map_or(Json::Null, |row| row.g("pid").clone())), ("rootCommand", root.map_or(Json::Null, |row| row.g("command").clone())), ("rootHeldSeconds", root.map_or(Json::Null, |row| row.g("heldSeconds").clone()))]), Some(waiter.g("owner").s()));
        }
        let mut groups: Vec<(String, Vec<&Json>)> = Vec::new();
        for waiter in leases.g("waiters").as_array() {
            match groups.iter_mut().find(|(hash, _)| hash == waiter.g("hash").s()) { Some((_, rows)) => rows.push(waiter), None => groups.push((waiter.g("hash").s().to_owned(), vec![waiter])) }
        }
        for (_, rows) in &groups {
            let queued = rows.iter().map(|row| row.g("queued").on().unwrap_or(0.0)).fold(rows.len() as f64, f64::max);
            if queued >= lp.g("queueDepthWarn").n() { sink.add("leases.queue-deep", "warn", rows[0].g("resource").s(), d(&[("resource", Json::Str(clip(rows[0].g("resource").s()))), ("class", rows[0].g("class").clone()), ("owner", rows[0].g("owner").clone()), ("queued", f(queued))]), Some(rows[0].g("owner").s())); }
        }
        let mut kinds: Vec<(String, Vec<&Json>)> = Vec::new();
        for row in leases.g("violations").as_array() {
            match kinds.iter_mut().find(|(kind, _)| kind == row.g("kind").s()) { Some((_, rows)) => rows.push(row), None => kinds.push((row.g("kind").s().to_owned(), vec![row])) }
        }
        for (kind, rows) in &kinds {
            let last = rows[rows.len() - 1];
            sink.add("leases.order-violation", if kind == "out-of-order" { "info" } else { "warn" }, kind, d(&[("kind", t(kind)), ("count", f(rows.len() as f64)), ("held", last.g("held").clone()), ("requested", last.g("requested").clone())]), None);
        }
        let registry = leases.g("registry");
        if registry.g("orphanFolders").n() > 0.0 || registry.g("deadEntries").n() > 0.0 { sink.add("leases.registry-stale", if registry.g("orphanFolders").n() >= lp.g("registryOrphanFoldersWarn").n() { "warn" } else { "info" }, "lease-registry", d(&[("orphanFolders", registry.g("orphanFolders").clone()), ("deadEntries", registry.g("deadEntries").clone()), ("folders", registry.g("folders").clone())]), None); }
        if leases.g("deadTickets").n() > 0.0 { sink.add("leases.dead-ticket", "info", "queue", d(&[("count", leases.g("deadTickets").clone())]), None); }
        let mut sorted = dead.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pid in sorted {
            let behind: Vec<&Json> = leases.g("waiters").as_array().iter().filter(|row| row.g("blockers").as_array().iter().any(|blocker| blocker.n() == pid)).collect();
            if behind.is_empty() { continue; }
            let longest = behind.iter().map(|row| row.g("waitedSeconds").n()).fold(f64::MIN, f64::max);
            sink.add("leases.dead-holder", if longest >= lp.g("waitWarnSeconds").n() { "warn" } else { "info" }, &num(pid), d(&[("pid", f(pid)), ("resource", Json::Str(clip(behind[0].g("resource").s()))), ("waiters", f(behind.len() as f64)), ("waitedSeconds", f(longest))]), None);
        }
    }

    if !capacity.is_null() {
        let cp = policy.g("capacity");
        for waiter in capacity.g("waiters").as_array() {
            if waiter.g("waitedSeconds").n() < cp.g("waitWarnSeconds").n() { continue; }
            let severity = if waiter.g("waitedSeconds").n() >= cp.g("waitErrorSeconds").n() { "error" } else { "warn" };
            sink.add("capacity.wait-long", severity, waiter.g("operation").s(), d(&[("operation", waiter.g("operation").clone()), ("pid", waiter.g("pid").clone()), ("command", Json::Str(command_of(waiter.g("pid").n()))), ("waitedSeconds", waiter.g("waitedSeconds").clone()), ("reason", waiter.g("reason").clone()), ("blocker", Json::Str(waiter.g("blocker").as_str().unwrap_or("-").to_owned())), ("holder", Json::Str(waiter.g("holder").as_str().unwrap_or("none").to_owned())), ("needMegabytes", waiter.g("needMegabytes").clone()), ("headroomMegabytes", capacity.g("headroomMegabytes").clone()), ("floorMegabytes", f(host.g("floorMegabytes").on().unwrap_or(0.0)))]), None);
        }
        for grant in capacity.g("grants").as_array() {
            let orphaned = grant.g("orphaned");
            if orphaned.is_null() { continue; }
            sink.add("capacity.grant-orphaned", "warn", grant.g("operation").s(), d(&[("operation", grant.g("operation").clone()), ("pid", grant.g("pid").clone()), ("command", Json::Str(command_of(grant.g("pid").n()))), ("idleSeconds", orphaned.g("idleSeconds").clone()), ("heldSeconds", grant.g("heldSeconds").clone()), ("reservedMegabytes", grant.g("reservedMegabytes").clone()), ("observedMegabytes", f(grant.g("observedMegabytes").on().unwrap_or(0.0))), ("chargedMegabytes", orphaned.g("chargedMegabytes").clone())]), None);
        }
        if !capacity.g("waiters").as_array().is_empty() {
            for grant in capacity.g("grants").as_array() {
                if let Some(observed) = grant.g("observedMegabytes").on() {
                    let reserved = grant.g("reservedMegabytes").n();
                    if grant.g("heldSeconds").n() >= cp.g("idleGrantSeconds").n() && reserved > 0.0 && observed * 100.0 < reserved * cp.g("idleObservedPercent").n() { sink.add("capacity.grant-idle", "warn", grant.g("operation").s(), d(&[("operation", grant.g("operation").clone()), ("pid", grant.g("pid").clone()), ("command", Json::Str(command_of(grant.g("pid").n()))), ("heldSeconds", grant.g("heldSeconds").clone()), ("reservedMegabytes", f(reserved)), ("observedMegabytes", f(observed))]), None); }
                }
            }
        }
    }

    let sessions = facts.g("sessions");
    if !sessions.is_null() {
        if sessions.g("gone").n() > 0.0 { sink.add("sessions.gone", "info", "agent-sessions", d(&[("count", sessions.g("gone").clone())]), None); }
        if sessions.g("live").n() >= policy.g("sessions").g("crowdedLive").n() { sink.add("sessions.crowded", "warn", "agent-sessions", d(&[("live", sessions.g("live").clone()), ("idle", sessions.g("idle").clone())]), None); }
        if sessions.g("damaged").n() > 0.0 { sink.add("sessions.damaged", "warn", "agent-sessions", d(&[("count", sessions.g("damaged").clone())]), None); }
    }

    let typecheck = facts.g("typecheck");
    if !typecheck.is_null() {
        let tp = policy.g("typecheck");
        let named = |pick: &dyn Fn(&Json) -> f64| -> String {
            let mut rows: Vec<&Json> = typecheck.g("areas").as_array().iter().filter(|row| pick(row) > 0.0).collect();
            rows.sort_by(|a, b| pick(b).partial_cmp(&pick(a)).unwrap().then(a.g("area").s().cmp(b.g("area").s())));
            let text = rows.iter().take(tp.g("areasShown").n() as usize).map(|row| format!("{} {}", row.g("area").s(), num(pick(row)))).collect::<Vec<_>>().join(", ");
            if text.is_empty() { "-".to_owned() } else { text }
        };
        if typecheck.g("product").n() > 0.0 { sink.add("typecheck.product-errors", "warn", "library", d(&[("areas", Json::Str(named(&|row| row.g("product").n()))), ("errors", typecheck.g("errors").clone()), ("product", typecheck.g("product").clone())]), None); }
        if typecheck.g("errors").n() > 0.0 { sink.add("typecheck.errors", "info", "library", d(&[("ageSeconds", typecheck.g("ageSeconds").clone()), ("areas", Json::Str(named(&|row| row.g("errors").n()))), ("errors", typecheck.g("errors").clone()), ("product", typecheck.g("product").clone()), ("tests", typecheck.g("tests").clone())]), None); }
        if typecheck.g("ageSeconds").n() >= tp.g("staleSeconds").n() { sink.add("typecheck.stale", "info", "library", d(&[("ageSeconds", typecheck.g("ageSeconds").clone())]), None); }
    }

    let replica = facts.g("replica");
    if !replica.is_null() {
        for row in replica.g("over").as_array() { sink.add("replica.backlog", "warn", row.g("origin").s(), d(&[("origin", row.g("origin").clone()), ("events", row.g("events").clone()), ("bound", row.g("bound").clone()), ("source", row.g("source").clone()), ("share", row.g("share").clone())]), None); }
        if !replica.g("status").is_null() { sink.add("replica.status", "info", "status", d(&[("reason", replica.g("status").g("reason").clone())]), None); }
        for row in replica.g("toolOutput").as_array() { sink.add("replica.tool-output", "info", row.g("path").s(), d(&[("path", row.g("path").clone()), ("megabytes", Json::Str(format!("{:.1}", row.g("bytes").n() / 1048576.0))), ("rewrites", row.g("rewrites").clone()), ("hours", row.g("hours").clone()), ("folder", t("🗑️generated"))]), None); }
        let (mesh, mp) = (replica.g("mesh"), policy.g("mesh"));
        if !mesh.is_null() {
            let directory = mesh.g("directory").clone();
            if !mesh.g("provisioned").as_bool().unwrap_or(false) { sink.add("replica.mesh-unprovisioned", "info", "mesh", d(&[("directory", directory)]), None); } else {
                let age = |value: &Json, bound: f64| (value.is_null() || value.n() >= bound).then(|| if value.is_null() { t("-") } else { value.clone() });
                if let Some(seconds) = age(mesh.g("serveAgeSeconds"), mp.g("serveStaleSeconds").n()) { sink.add("replica.mesh-service-down", "warn", "mesh", d(&[("seconds", seconds), ("directory", directory)]), None); }
                if let Some(seconds) = age(mesh.g("rosterAgeSeconds"), mp.g("rosterStaleSeconds").n()) { sink.add("replica.mesh-roster-stale", "warn", "mesh", d(&[("seconds", seconds)]), None); }
                if mesh.g("overdueKeys").n() > 0.0 { sink.add("replica.mesh-key-overdue", "warn", "mesh", d(&[("count", mesh.g("overdueKeys").clone())]), None); }
                let peers = mesh.g("unreachable").as_array();
                if !peers.is_empty() { sink.add("replica.mesh-peers-unreachable", "warn", "mesh", d(&[("count", Json::Int(peers.len() as i64)), ("peers", Json::Str(peers.iter().map(|row| row.s()).collect::<Vec<_>>().join(", ")))]), None); }
            }
        }
    }

    let graph = facts.g("graph");
    if !graph.is_null() {
        let slow = leases.g("waiters").as_array().iter().any(|row| row.g("owner").s() == "graph" && row.g("waitedSeconds").n() >= policy.g("leases").g("waitWarnSeconds").n());
        let manifest = graph.g("manifest").s();
        match graph.g("pointer").s() {
            "absent" => sink.add("graph.unpublished", if slow { "error" } else { "warn" }, "graph", d(&[]), None),
            "damaged" => sink.add("graph.damaged", "error", "graph", d(&[("file", t("current.json"))]), None),
            _ if manifest == "missing" || manifest == "damaged" => sink.add("graph.damaged", "error", "graph", d(&[("file", t("manifest"))]), None),
            _ => if graph.g("implementationNewerSeconds").on().is_some_and(|v| v > 0.0) { sink.add("graph.implementation-newer", "info", "graph", d(&[("generation", graph.g("generation").clone()), ("ageSeconds", graph.g("publishedAgeSeconds").clone()), ("newerSeconds", graph.g("implementationNewerSeconds").clone())]), None); },
        }
    }

    let dependencies = facts.g("dependencies");
    if !dependencies.is_null() {
        let dp = policy.g("dependencies");
        if dependencies.g("pointers").s() == "absent" { sink.add("dependencies.unpublished", "error", "dependencies", d(&[]), None); }
        for scope in dependencies.g("scopes").as_array() {
            if scope.g("directory").s() != "ready" { sink.add("dependencies.generation-missing", "error", scope.g("scope").s(), d(&[("scope", scope.g("scope").clone()), ("generation", Json::Str(scope.g("generation").s().chars().take(20).collect()))]), None); }
            if !scope.g("inputsNewer").is_null() { sink.add("dependencies.inputs-newer", "warn", scope.g("scope").s(), d(&[("scope", scope.g("scope").clone()), ("file", scope.g("inputsNewer").clone())]), None); }
        }
        let orphans = dependencies.g("orphans").n();
        if orphans > 0.0 { sink.add("dependencies.orphans", if orphans >= dp.g("orphanCountWarn").n() { "warn" } else { "info" }, "dependencies", d(&[("count", f(orphans)), ("estimatedBytes", dependencies.g("orphanEstimatedBytes").clone())]), None); }
        let building = leases.g("holders").as_array().iter().any(|row| row.g("mode").s() == "exclusive" && row.g("resource").s().to_lowercase().contains("dependenc"));
        if !building && dependencies.g("unready").n() > 0.0 && dependencies.g("unreadyOldestSeconds").on().unwrap_or(0.0) >= dp.g("unreadyAgeSeconds").n() { sink.add("dependencies.unready-generation", "warn", "dependencies", d(&[("count", dependencies.g("unready").clone()), ("oldestSeconds", dependencies.g("unreadyOldestSeconds").clone())]), None); }
    }

    let caches = facts.g("caches");
    if !caches.is_null() {
        let cp = policy.g("caches");
        if caches.g("deadPublications").n() > 0.0 {
            let declared = cp.g("deadPublications").as_array().first().map_or("graph", |row| row.g("partition").s());
            let part = storage.g("partitions").as_array().iter().find(|row| row.g("id").s() == declared);
            let floor = policy.g("storage").g("floorBytes").g(declared).on();
            let tight = part.and_then(|row| row.g("freeBytes").on()).zip(floor).is_some_and(|(free, floor)| free < floor);
            let severity = if tight { "error" } else if caches.g("deadPublicationBytes").n() >= cp.g("deadPublicationWarnBytes").n() { "warn" } else { "info" };
            sink.add("caches.dead-publication", severity, declared, d(&[("count", caches.g("deadPublications").clone()), ("bytes", caches.g("deadPublicationBytes").clone()), ("partition", t(declared))]), None);
        }
        let shown = |names: &[Json]| -> String { let limit = cp.g("retiredNamesShown").n() as usize; names.iter().take(limit).map(|row| row.s()).collect::<Vec<_>>().join(", ") + if names.len() > limit { ", …" } else { "" } };
        let retired = caches.g("retired").as_array();
        let undeclared = caches.g("undeclared").as_array();
        if !retired.is_empty() { sink.add("caches.retired-roots", "info", "cache", d(&[("count", f(retired.len() as f64)), ("names", Json::Str(shown(retired)))]), None); }
        if !undeclared.is_empty() { sink.add("caches.undeclared", "info", "cache", d(&[("count", f(undeclared.len() as f64)), ("names", Json::Str(shown(undeclared)))]), None); }
        let kept = caches.g("remoteRetention");
        if !kept.is_null() && kept.g("puts").n() >= kept.g("warnMinimumPuts").n() && kept.g("retainedPercent").n() < kept.g("warnBelowPercent").n() { sink.add("caches.remote-retention-low", "warn", "cache", d(&[("percent", kept.g("retainedPercent").clone()), ("puts", kept.g("puts").clone()), ("threshold", kept.g("warnBelowPercent").clone())]), None); }
        if kept.g("fundedBelowMinimum").as_bool() == Some(true) { sink.add("caches.remote-retention-unfunded", "warn", "cache", d(&[("fundedHours", kept.g("fundedHours").clone()), ("minimumHours", kept.g("minimumHours").clone())]), None); }
        for row in caches.g("sidecarCode").as_array() { sink.add("caches.sidecar-code-stale", "warn", row.g("role").s(), d(&[("role", row.g("role").clone()), ("minutes", row.g("staleMinutes").clone())]), None); }
    }

    let processes = analyze_processes(facts, &table, &by_pid, &command_of, &mut sink, &waiting);
    let order = sink.areas.clone();
    sink.found.sort_by(|a, b| rank(a.severity).cmp(&rank(b.severity)).then(order.iter().position(|row| *row == a.area).cmp(&order.iter().position(|row| *row == b.area))).then(a.id.cmp(&b.id)).then(a.json.g("subject").s().cmp(b.json.g("subject").s())));
    sink.found.truncate(protocol().g("maximumFindings").n() as usize);
    let waits_limit = protocol().g("maximumWaitRows").n() as usize;
    Analysis { findings: sink.found, waits: waits.into_iter().take(waits_limit).collect(), waits_kind: waits_kind.into_iter().take(waits_limit).collect(), processes }
}

fn phase_rank(phase: &str) -> usize { ["waiting-lease", "waiting-capacity", "holding", "admitted", "orphan", "running"].iter().position(|row| *row == phase).unwrap_or(9) }

fn analyze_processes(facts: &Json, table: &[Proc], by_pid: &HashMap<u64, &Proc>, command_of: &dyn Fn(f64) -> String, sink: &mut Sink, _waiting: &HashSet<u64>) -> Vec<Json> {
    let policy = POLICY.g("processes");
    let leases = facts.g("leases");
    let capacity = facts.g("capacity");
    let pid = |row: &Json| row.g("pid").n() as u64;
    let waiting_lease: HashSet<u64> = leases.g("waiters").as_array().iter().map(pid).collect();
    let waiting_capacity: HashSet<u64> = capacity.g("waiters").as_array().iter().map(pid).collect();
    let mut exclusive: HashMap<u64, String> = HashMap::new();
    let mut holding: HashSet<u64> = HashSet::new();
    let mut admitted: HashMap<u64, String> = HashMap::new();
    for row in leases.g("holders").as_array() { holding.insert(pid(row)); if row.g("mode").s() == "exclusive" { exclusive.entry(pid(row)).or_insert_with(|| row.g("resource").s().to_owned()); } }
    for row in capacity.g("grants").as_array() { admitted.insert(pid(row), row.g("operation").s().to_owned()); }
    let known: HashSet<u64> = waiting_lease.iter().chain(&waiting_capacity).chain(&holding).chain(admitted.keys()).copied().collect();
    let waiting_all: HashSet<u64> = waiting_lease.union(&waiting_capacity).copied().collect();
    let matches = |row: &Proc| crate::command_relevant(&row.command);
    let ancestor = |start: u64| -> Option<u64> {
        let mut visited: HashSet<u64> = HashSet::new();
        let mut current = by_pid.get(&start).map(|row| row.parent as u64);
        while let Some(at) = current {
            if at <= 1 || visited.contains(&at) { break; }
            if known.contains(&at) { return Some(at); }
            visited.insert(at);
            current = by_pid.get(&at).map(|row| row.parent as u64);
        }
        None
    };
    let mut children: HashMap<u64, Vec<u64>> = HashMap::new();
    for row in table { children.entry(row.parent as u64).or_default().push(row.pid as u64); }
    let tree_cpu = |start: u64| -> f64 {
        let (mut total, mut stack, mut visited) = (0.0, vec![start], HashSet::new());
        while let Some(current) = stack.pop() {
            if !visited.insert(current) { continue; }
            total += by_pid.get(&current).map_or(0.0, |row| row.cpu);
            stack.extend(children.get(&current).cloned().unwrap_or_default());
        }
        total
    };
    let mut rows: Vec<(String, f64, f64, Json)> = Vec::new();
    let orphan_age = policy.g("orphanAgeSeconds").n();
    for row in table {
        let id = row.pid as u64;
        let via = if known.contains(&id) { None } else { ancestor(id) };
        if !matches(row) && !known.contains(&id) && via.is_none() { continue; }
        let own = if waiting_lease.contains(&id) { Some("waiting-lease") } else if waiting_capacity.contains(&id) { Some("waiting-capacity") } else if holding.contains(&id) { Some("holding") } else if admitted.contains_key(&id) { Some("admitted") } else { None };
        let mut phase = own.unwrap_or(match via { Some(at) => if waiting_all.contains(&at) { "running" } else { "admitted" }, None => "running" });
        let service = PATTERNS.services.iter().any(|pattern| pattern.is_match(&row.command));
        if own.is_none() && via.is_none() && row.parent <= 1.0 && !service && row.age >= orphan_age && matches(row) { phase = "orphan"; }
        rows.push((phase.to_owned(), row.age, row.pid, Json::obj().with("pid", f(row.pid)).with("parent", f(row.parent)).with("ageSeconds", f(row.age)).with("rssMegabytes", f(row.rss)).with("cpuPercent", f(tenth(row.cpu))).with("phase", t(phase)).with("via", if own.is_none() { via.map_or(Json::Null, |at| f(at as f64)) } else { Json::Null }).with("command", Json::Str(command_of(row.pid)))));
        if own.is_some() && row.parent == 1.0 && row.age >= orphan_age && matches(row) && tree_cpu(id) < policy.g("idleCpuPercent").n() {
            let holds = leases.g("holders").as_array().iter().filter(|item| pid(item) == id).count() + usize::from(admitted.contains_key(&id));
            if holds > 0 { sink.add("processes.orphan", "warn", &num(row.pid), d(&[("pid", f(row.pid)), ("ageSeconds", f(row.age)), ("command", Json::Str(command_of(row.pid))), ("holds", f(holds as f64))]), None); }
        }
        if let Some(own) = own.filter(|own| *own != "waiting-lease" && *own != "waiting-capacity" && (exclusive.contains_key(&id) || admitted.contains_key(&id))) {
            let _ = own;
            let held = leases.g("holders").as_array().iter().filter(|item| pid(item) == id && item.g("mode").s() == "exclusive").map(|item| item.g("heldSeconds").n()).chain(capacity.g("grants").as_array().iter().filter(|item| pid(item) == id).map(|item| item.g("heldSeconds").n())).fold(0.0, f64::max);
            let cpu = tree_cpu(id);
            if held >= policy.g("idleHolderSeconds").n() && cpu < policy.g("idleCpuPercent").n() { sink.add("processes.idle-holder", "warn", &num(row.pid), d(&[("pid", f(row.pid)), ("heldSeconds", f(held)), ("cpuPercent", f(tenth(cpu))), ("resource", Json::Str(exclusive.get(&id).or(admitted.get(&id)).cloned().unwrap_or_else(|| "grant".to_owned()))), ("command", Json::Str(command_of(row.pid)))]), None); }
        }
    }
    rows.sort_by(|a, b| phase_rank(&a.0).cmp(&phase_rank(&b.0)).then(b.1.partial_cmp(&a.1).unwrap()).then(a.2.partial_cmp(&b.2).unwrap()));
    rows.into_iter().take(protocol().g("maximumProcessRows").n() as usize).map(|row| row.3).collect()
}

/// ⚖️ Counts the findings by severity and names the verdict: any error blocks, any warning degrades.
pub fn summarize(findings: &[Finding]) -> (&'static str, [usize; 3]) {
    let mut counts = [0usize; 3];
    for row in findings { counts[rank(row.severity)] += 1; }
    (if counts[0] > 0 { "blocked" } else if counts[1] > 0 { "degraded" } else { "ok" }, counts)
}

/// 📋️ Assembles the report document from the facts, their analysis and the repairs that ran.
pub fn build_report(facts: &Json, analysis: &Analysis, repairs: &[Json]) -> Json {
    let (verdict, counts) = summarize(&analysis.findings);
    Json::obj().with("version", Json::Int(1)).with("atMs", facts.g("atMs").clone()).with("platform", facts.g("platform").clone()).with("verdict", t(verdict))
        .with("counts", Json::obj().with("error", Json::from(counts[0])).with("warn", Json::from(counts[1])).with("info", Json::from(counts[2])))
        .with("probes", facts.g("probes").clone()).with("findings", Json::Arr(analysis.findings.iter().map(|row| row.json.clone()).collect())).with("waits", Json::Arr(analysis.waits.clone())).with("processes", Json::Arr(analysis.processes.clone())).with("repairs", Json::Arr(repairs.to_vec()))
}
