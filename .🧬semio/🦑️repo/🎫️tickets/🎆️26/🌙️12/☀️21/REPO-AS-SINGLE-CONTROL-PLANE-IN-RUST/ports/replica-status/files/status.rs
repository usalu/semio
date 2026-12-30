//! 📋️ `repo replica status`: what the lock, the beat, the health record, the converge record, the status record and the daemon's summary say. The command never touches the store: what it knows about the store is what the daemon last gathered; `--deep` also scans the tree for the outgoing queue.
//! @see ../🧬️schema/🔣️.json `Status`

#[path = "📊️facts/🦀️.rs"]
pub mod facts;
#[path = "🏠️local/🦀️.rs"]
mod local;

use super::{both, locate, machine_of, notice_languages, parse, Context, Voice};
use semio_framework_replica_lock::{health, paths, read::{beat_pid, read_lock}, wall_ms, Paths};
use serde_json::{json, Map, Value};
use semio_framework_replica_daemon::summary;
use semio_framework_replica_engine_persist::load_state;
use std::fs;

fn json_of(file: &std::path::Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

fn sync_of(local: &Paths) -> bool { semio_framework_replica_lock::sync_enabled(&local.root) }

/// 🫀️ The daemon as the lock and the beat show it: running, its pid, how long the event loop has not answered and the last memory sample.
pub fn daemon_of(local: &Paths, now: u64) -> (Value, Option<Value>) {
    let pulse = beat_pid(local, now).and_then(|pid| json_of(&local.beat).map(|beat| (pid, beat)));
    let held = read_lock(&local.lock, now, &|| beat_pid(local, now)).ok().flatten().filter(|held| !held.stale && held.pid > 0);
    let pid = held.map(|held| held.pid).or(pulse.as_ref().map(|(pid, _)| *pid));
    let mut daemon = Map::new();
    daemon.insert("running".into(), json!(held.is_some() || pulse.is_some()));
    daemon.insert("pid".into(), json!(pid));
    let mut code = None;
    if let Some((_, beat)) = &pulse {
        let lag = beat["lagMs"].as_u64().unwrap_or_default();
        if lag >= 5000 { daemon.insert("busySeconds".into(), json!(lag / 1000)); }
        if beat["memory"].is_object() { daemon.insert("memory".into(), beat["memory"].clone()); }
        code = Some(json!({"source": beat["source"], "phase": beat["phase"]}));
    }
    (Value::Object(daemon), code)
}

pub fn bytes_text(bytes: u64) -> String {
    if bytes < 1024 { return format!("{bytes} B"); }
    let (mut value, mut index) = (bytes as f64, 0usize);
    loop { value /= 1024.0; if value < 1024.0 || index == 3 { break; } index += 1; }
    format!("{value:.2} {}", ["KiB", "MiB", "GiB", "TiB"][index])
}

fn show(context: &mut Context<'_>, voice: &Voice, report: &Value, now: u64) -> Result<(), String> {
    let text = |value: &Value| value.as_str().unwrap_or("-").to_owned();
    let number = |value: &Value| value.as_u64().map_or("-".to_owned(), |number| number.to_string());
    let seconds = |since: &Value| (now.saturating_sub(since.as_u64().unwrap_or(now)) / 1000).to_string();
    let gib = |value: &Value| format!("{:.1} GiB", value.as_f64().unwrap_or(0.0) / 1_073_741_824.0);
    voice.say(context, "status.header", &[("origin", text(&report["originId"])), ("group", text(&report["groupId"])), ("store", text(&report["storeRoot"])), ("state", match report["reachable"].as_bool() { Some(true) => "@status.reachable", Some(false) => "@status.unreachable", None => "@status.unchecked" }.to_owned())])?;
    voice.say(context, if report["sync"] == true { "status.sync.on" } else { "status.sync.off" }, &[])?;
    let daemon = &report["daemon"];
    if daemon["running"] == true { voice.say(context, "status.daemon.running", &[("pid", number(&daemon["pid"]))])?; } else { voice.say(context, "status.daemon.stopped", &[])?; }
    if let Some(source) = report["summary"]["source"].as_str().filter(|source| *source != "daemon") { voice.say(context, &format!("status.summary.{source}"), &[("seconds", number(&report["summary"]["ageSeconds"]))])?; }
    if report["summary"]["storeStale"] == true { voice.say(context, "status.summary.store-stale", &[("seconds", number(&report["summary"]["storeAgeSeconds"]))])?; }
    let disk = &report["disk"];
    if disk.is_object() { voice.say(context, if disk["short"] == true { "status.disk.short" } else { "status.disk.ok" }, &[("free", gib(&disk["freeBytes"])), ("reserve", gib(&disk["reserveBytes"])), ("waiting", number(&report["queue"]["incoming"]))])?; }
    voice.say(context, "status.queue", &[("files", number(&report["files"])), ("incoming", number(&report["queue"]["incoming"])), ("outgoing", report["queue"]["outgoing"].as_u64().map_or("?".to_owned(), |count| count.to_string())), ("lost", number(&report["lost"]))])?;
    if report["refused"].as_u64().is_some_and(|count| count > 0) { voice.say(context, "status.refused", &[("refused", number(&report["refused"]))])?; }
    let recent = report["refusedPaths"]["recent"].as_array().cloned().unwrap_or_default();
    if !recent.is_empty() {
        let mut reasons: Vec<(String, u64)> = Vec::new();
        for item in &recent { let reason = text(&item["reason"]); match reasons.iter_mut().find(|(name, _)| *name == reason) { Some(row) => row.1 += 1, None => reasons.push((reason, 1)) } }
        voice.say(context, "status.refusals", &[("count", recent.len().to_string()), ("total", number(&report["refusedPaths"]["total"])), ("reasons", reasons.iter().map(|(reason, count)| format!("{reason} {count}")).collect::<Vec<_>>().join(", "))])?;
        for item in recent.iter().rev().take(5) { voice.say(context, "status.refusals.item", &[("reason", text(&item["reason"])), ("path", text(&item["path"]))])?; }
    }
    if report["retired"].is_object() { let reason = text(&report["retired"]["reason"]); voice.say(context, "status.retired", &[("origin", text(&report["originId"])), ("by", text(&report["retired"]["by"])), ("reason", if reason.is_empty() { "-".to_owned() } else { reason })])?; }
    if !daemon["busySeconds"].is_null() { voice.say(context, "status.daemon.busy", &[("seconds", number(&daemon["busySeconds"]))])?; }
    if daemon["memory"].is_object() {
        let memory = &daemon["memory"];
        let over = memory["footprintMegabytes"].as_u64() > memory["budgetMegabytes"].as_u64();
        voice.say(context, if over { "status.daemon.memory.over" } else { "status.daemon.memory" }, &[("footprint", number(&memory["footprintMegabytes"])), ("resident", number(&memory["residentMegabytes"])), ("heap", number(&memory["heapMegabytes"])), ("budget", number(&memory["budgetMegabytes"]))])?;
    }
    if report["code"]["source"].as_str().is_some_and(|source| source != "worktree") {
        voice.say(context, "status.code.fallback", &[("source", format!("@status.code.{}", text(&report["code"]["source"]))), ("phase", format!("@status.code.phase.{}", text(&report["code"]["phase"])))])?;
    }
    let record = &report["health"];
    if record.is_object() {
        if record["store"] != "ok" { voice.say(context, "status.health.store", &[("state", text(&record["store"])), ("seconds", seconds(&record["storeSinceMs"]))])?; }
        if record["pending"].is_object() { voice.say(context, "status.health.pending", &[("digest", text(&record["pending"]["code"]).chars().take(12).collect()), ("reason", text(&record["pending"]["reason"]))])?; }
        let trust = &record["trust"];
        if trust["verifiedMs"].is_null() { voice.say(context, "status.health.trust.pending", &[])?; }
        else if !trust["lostMs"].is_null() && trust["verifiedMs"].as_u64() <= trust["lostMs"].as_u64() { voice.say(context, "status.health.trust.lost", &[("seconds", seconds(&trust["lostMs"])), ("kind", text(&trust["lostKind"]))])?; }
        for finding in record["findings"].as_array().into_iter().flatten() { voice.say(context, "status.health.finding", &[("kind", text(&finding["kind"])), ("origin", text(&finding["origin"])), ("count", number(&finding["count"]))])?; }
        for failure in record["failures"].as_array().into_iter().flatten() { voice.say(context, "status.health.failure", &[("kind", text(&failure["kind"])), ("count", number(&failure["count"])), ("seconds", seconds(&failure["lastMs"]))])?; }
        for item in record["sidecars"].as_array().into_iter().flatten() { voice.say(context, "status.health.sidecar", &[("name", text(&item["name"])), ("state", format!("@status.sidecar.{}", text(&item["state"]))), ("pid", number(&item["pid"])), ("restarts", number(&item["restarts"])), ("seconds", seconds(&item["sinceMs"])), ("exit", text(&item["lastExit"]))])?; }
    }
    let store = &report["store"];
    if store.is_object() {
        voice.say(context, "status.store.journal", &[("origins", number(&store["journal"]["origins"])), ("segments", number(&store["journal"]["segments"])), ("bytes", bytes_text(store["journal"]["bytes"].as_u64().unwrap_or(0)))])?;
        if store["snapshot"].is_null() { voice.say(context, "status.store.nosnapshot", &[])?; }
        else { voice.say(context, "status.store.snapshot", &[("origin", text(&store["snapshot"]["origin"])), ("age", format!("{}s", number(&store["snapshot"]["ageSeconds"]))), ("bytes", bytes_text(store["snapshot"]["bytes"].as_u64().unwrap_or(0)))])?; }
    }
    voice.say(context, &format!("status.git.{}", text(&report["git"]["reason"])), &[("tree", text(&report["git"]["indexTree"])), ("objects", "-".to_owned())])?;
    let latency = &report["latency"];
    if latency.is_object() {
        let tier = |row: &Value| if row["lastMs"].is_null() { "-".to_owned() } else { format!("{} ms {}%", number(&row["lastMs"]), number(&row["dutyPercent"])) };
        let rows = &latency["tiers"];
        voice.say(context, "status.tiers", &[("hot", tier(&rows["hot"])), ("sweep", tier(&rows["sweep"])), ("file", tier(&rows["file"])), ("walk", tier(&rows["walk"])), ("view", tier(&rows["view"]))])?;
        voice.say(context, "status.latency", &[("publish", number(&latency["samples"]["publish"])), ("apply", number(&latency["samples"]["apply"])), ("publishp50", number(&latency["publishMs"]["p50"])), ("publishp95", number(&latency["publishMs"]["p95"])), ("applyp50", number(&latency["applyMs"]["p50"])), ("applyp95", number(&latency["applyMs"]["p95"]))])?;
    }
    for lag in report["origins"].as_array().into_iter().flatten() {
        let origin = text(&lag["origin"]);
        if lag["retired"] == true { voice.say(context, "status.origin.retired", &[("origin", origin)])?; }
        else if lag["rejoinRequired"] == true { voice.say(context, "status.origin.rejoin", &[("origin", origin)])?; }
        else { voice.say(context, "status.origin", &[("origin", origin), ("events", number(&lag["behindEvents"])), ("bytes", bytes_text(lag["behindBytes"].as_u64().unwrap_or(0))), ("age", lag["ageSeconds"].as_u64().map_or("-".to_owned(), |age| format!("{age}s")))])?; }
    }
    Ok(())
}

/// 📋️ Runs the verb: 0 with the report, an identity error when the machine has no `machine.json` (run `seed` or `join` first).
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    run_with(context, args, full)
}

fn run_with(context: &mut Context<'_>, args: &[String], full: impl FnOnce(&mut Context<'_>, super::Arguments, Voice, &std::path::Path) -> Result<i32, String>) -> Result<i32, String> {
    let parsed = parse("status", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    if parsed.flags.contains("--local") {
        if parsed.flags.contains("--deep") || parsed.values.contains_key("--store") {
            return Err(both("error.status.local-conflict", &[]));
        }
        return local::run(context, &voice, &worktree, parsed.flags.contains("--json"));
    }
    full(context, parsed, voice, &worktree)
}

fn full(context: &mut Context<'_>, parsed: super::Arguments, voice: Voice, worktree: &std::path::Path) -> Result<i32, String> {
    let (origin, group, machine_store) = machine_of(worktree)?.ok_or_else(|| both("error.identity", &[]))?;
    let store = parsed.values.get("--store").map_or_else(|| machine_store.clone(), |given| locate(&context.root, given).to_string_lossy().into_owned());
    let (local, now) = (paths(worktree), wall_ms());
    let (daemon, code) = daemon_of(&local, now);
    let running = daemon["running"] == true;
    let reading = summary::read(worktree, running, now);
    let own = std::path::Path::new(&store) == std::path::Path::new(&machine_store);
    let gathered = if own { reading.summary["store"].clone() } else { Value::Null };
    let health = health::read(&local).map(|mut record| { if let Some(object) = record.as_object_mut() { object.remove("version"); object.remove("pid"); } record });
    let reachable = health.as_ref().filter(|_| running && own).and_then(|record| record["store"].as_str()).map(|state| state == "ok");
    let found = facts::gather(worktree, &reading.summary, &gathered);
    let state = if parsed.flags.contains("--deep") { load_state(worktree).ok().flatten() } else { None };
    let outgoing = state.as_ref().and_then(|state| facts::outgoing(worktree, state, context.cancelled));
    if parsed.flags.contains("--deep") && (context.cancelled)() { return Ok(130); }
    let mut report = json!({"version": 1, "source": "native", "originId": origin, "groupId": group, "storeRoot": store, "reachable": reachable, "sync": sync_of(&local), "daemon": daemon,
        "files": found.files, "queue": {"incoming": found.incoming, "outgoing": outgoing}, "disk": found.disk, "lost": found.lost, "refused": null, "refusedPaths": found.refused_paths, "git": found.git, "origins": found.origins, "latency": found.latency, "retired": found.retired, "store": found.store,
        "health": health, "converge": json_of(&local.converge), "record": json_of(&local.directory.join("replica-status.json"))});
    report["summary"] = json!({"source": reading.source, "ageSeconds": reading.age_seconds, "storeAgeSeconds": reading.store_age_seconds, "storeStale": reading.store_stale});
    if let Some(code) = code { report["code"] = code; }
    if parsed.flags.contains("--json") { (context.write)(&report.to_string()); } else { show(context, &voice, &report, now)?; }
    Ok(0)
}
