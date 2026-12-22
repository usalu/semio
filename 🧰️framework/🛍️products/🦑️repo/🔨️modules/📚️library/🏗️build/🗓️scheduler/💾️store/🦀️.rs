//! 💾️ Loads the scheduler owner's checkpoint and journal without taking its writer lock.

use super::{number, policy, rank, service_cost, store_protocol, text, Environment, SCHEMA};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub fn directory(env: Environment<'_>) -> Option<PathBuf> {
    let rule = store_protocol();
    if let Some(selected) = env(text(&rule["directoryEnvironment"])).filter(|value| !value.is_empty()) {
        return Some(selected.into());
    }
    Some(cache_base(env)?.join(rule["directory"].as_array()?.iter().map(text).collect::<PathBuf>()))
}

pub(super) fn cache_base(env: Environment<'_>) -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let base = if cfg!(target_os = "macos") { home.join("Library/Caches") }
        else if cfg!(windows) { env("LOCALAPPDATA").map_or_else(|| home.join("AppData/Local"), PathBuf::from) }
        else { env("XDG_CACHE_HOME").filter(|value| Path::new(value).is_absolute()).map_or_else(|| home.join(".cache"), PathBuf::from) };
    Some(base)
}

fn read(path: &Path) -> Option<Vec<u8>> {
    const LIMIT: u64 = 64 << 20;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let facts = file.metadata().ok()?;
    if !facts.is_file() || facts.len() > LIMIT { return None; }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= LIMIT).then_some(bytes)
}

fn read_checkpoint(path: &Path) -> Result<(u64, Value), &'static str> {
    let bytes = read(path).ok_or("checkpointUnreadable")?;
    if bytes.is_empty() && !path.exists() {
        return Ok((0, json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"groupJob":{},"agents":{},"finished":[]})));
    }
    let mut wire: Value = serde_json::from_slice(&bytes).map_err(|_| "checkpointUnreadable")?;
    let n = wire["n"].as_u64().ok_or("checkpointShape")?;
    let state = wire["state"].take();
    if writer_version(&state).is_some() { return Err("checkpointWriterVersion"); }
    if state["version"] != 1 || state["seq"].as_u64().is_none() || state["virtualTime"].as_u64().is_none()
        || !["jobs","ticketJob","keyJob","agents"].iter().all(|field| state[*field].is_object()) || !state["finished"].is_array() { return Err("checkpointShape"); }
    Ok((n, state))
}

fn writer_version(state: &Value) -> Option<u64> {
    state["version"].as_u64().filter(|found| *found != number(&store_protocol()["recordVersion"]))
}

fn known_event(kind: &str) -> bool {
    SCHEMA["definitions"]["Event"]["oneOf"].as_array().is_some_and(|rows| rows.iter().any(|row| row["properties"]["type"]["const"] == kind))
}

/// 🚧️ Names the writer of scheduler records this binary cannot interpret: a checkpoint version or a journal event kind that its compiled schema does not declare.
pub fn incompatible_writer(directory: &Path) -> Option<String> {
    let checkpoint = read(&directory.join(text(&store_protocol()["checkpoint"])))?;
    if let Some(found) = serde_json::from_slice::<Value>(&checkpoint).ok().and_then(|wire| writer_version(&wire["state"])) { return Some(format!("version {found}")); }
    let journal = read(&directory.join(text(&store_protocol()["journal"])))?;
    journal.split(|byte| *byte == b'\n').filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .find_map(|row| row["e"]["type"].as_str().filter(|kind| !known_event(kind)).map(|kind| format!("event {kind}")))
}

pub fn load(directory: &Path) -> Option<Value> {
    load_journal(directory).map(|view| view.state)
}

pub(super) struct Journal {
    pub(super) state: Value,
    pub(super) sequence: u64,
    pub(super) rows: usize,
    pub(super) prefix: usize,
    pub(super) torn: bool,
    pub(super) separator: bool,
}

pub(super) fn load_journal(directory: &Path) -> Option<Journal> { try_load_journal(directory).ok() }

pub(super) fn try_load_journal(directory: &Path) -> Result<Journal, &'static str> {
    let checkpoint = directory.join(text(&store_protocol()["checkpoint"]));
    let journal = directory.join(text(&store_protocol()["journal"]));
    for attempt in 0..32u64 {
        if attempt > 0 { std::thread::sleep(std::time::Duration::from_millis(attempt.min(8))); }
        let (sequence, mut state) = read_checkpoint(&checkpoint)?;
        let events = read(&journal).ok_or("journalUnreadable")?;
        if read_checkpoint(&checkpoint)?.0 != sequence { continue; }
        let mut last = sequence;
        let mut previous: Option<u64> = None;
        let mut rows = 0;
        let mut prefix = 0;
        for bytes in events.split_inclusive(|byte| *byte == b'\n') {
            let line = bytes.strip_suffix(b"\n").unwrap_or(bytes);
            if !line.is_empty() {
                let row = match serde_json::from_slice::<Value>(line) {
                    Ok(row) => row,
                    Err(_) if !bytes.ends_with(b"\n") => break,
                    Err(_) => return Err("journalCorrupt"),
                };
                let n = row["n"].as_u64().ok_or("journalSequence")?;
                if n == 0 || n >= 1 << 53 || previous.is_some_and(|prev| prev.checked_add(1) != Some(n)) { return Err("journalSequence"); }
                previous = Some(n);
                if n > sequence {
                    if row["e"]["type"].as_str().is_some_and(|kind| !known_event(kind)) { return Err("journalWriterEvent"); }
                    if last.checked_add(1) != Some(n) { return Err("journalSequence"); }
                    apply(policy(), &mut state, &row["e"]).ok_or("eventRejected")?;
                    last = n;
                    rows += 1;
                }
            }
            prefix += bytes.len();
        }
        return Ok(Journal { state, sequence: last, rows, prefix, torn: prefix < events.len(), separator: prefix > 0 && events[prefix - 1] != b'\n' });
    }
    Err("journalUnsettled")
}

fn delete(value: &mut Value, key: &str) -> Option<()> {
    value.as_object_mut()?.remove(key);
    Some(())
}

fn agent<'a>(state: &'a mut Value, owner: &str, at: u64) -> Option<&'a mut Value> {
    state["agents"].as_object_mut().map(|agents| agents.entry(owner).or_insert_with(|| json!({"vt":0,"served":0,"lastActive":at})))
}

pub(super) fn ordered_keys(rows: &Value) -> Option<Vec<String>> {
    let mut keys: Vec<_> = rows.as_object()?.keys().cloned().collect();
    keys.sort_by_key(|key| {
        let index = key.parse::<u32>().ok().filter(|index| *index != u32::MAX && index.to_string() == *key);
        (index.is_none(), index.map_or_else(|| number(&rows[key]["order"]), u64::from))
    });
    Some(keys)
}

fn close_group(state: &mut Value, group: Option<&str>, id: &str) -> Option<()> {
    if let Some(group) = group {
        if state["groupJob"][group] == id { delete(&mut state["groupJob"], group)?; }
    }
    Some(())
}

fn project_parts(job: &Value, event: &Value) -> Option<serde_json::Map<String, Value>> {
    let source = event.get("parts")?.as_object()?;
    let tickets = job["tickets"].as_object()?;
    let mut exits: serde_json::Map<String, Value> = source.iter().filter(|(ticket, _)| tickets.contains_key(*ticket))
        .map(|(ticket, exit)| (ticket.clone(), exit.clone())).collect();
    if job.get("group").is_some() {
        let mut by_part = std::collections::BTreeMap::new();
        for (ticket, exit) in &exits {
            let Some(part) = tickets[ticket]["part"].as_str() else { continue; };
            by_part.entry(part).and_modify(|previous| if *previous != *exit { *previous = json!("split"); }).or_insert_with(|| exit.clone());
        }
        for (ticket, row) in tickets {
            if row["state"] != "live" || exits.contains_key(ticket) { continue; }
            if let Some(part) = row["part"].as_str() {
                exits.insert(ticket.clone(), by_part.get(part).cloned().unwrap_or_else(|| json!("split")));
            }
        }
    }
    Some(exits)
}

fn finish(policy: &Value, state: &mut Value, id: &str, exit: &str, at: u64, event: &Value) -> Option<()> {
    let Some(job) = state["jobs"].as_object_mut()?.remove(id) else { return Some(()); };
    let tickets = ordered_keys(&job["tickets"])?;
    for ticket in &tickets { delete(&mut state["ticketJob"], ticket)?; }
    delete(&mut state["keyJob"], job["key"].as_str()?)?;
    close_group(state, job["group"].as_str(), id)?;
    let mut summary = json!({"jobId":id,"key":job["key"],"exit":exit,"atMs":at,"tickets":tickets,"estimateClass":job["estimateClass"]});
    let cancelled:Vec<_>=tickets.iter().filter(|ticket|job["tickets"][ticket.as_str()]["state"]=="cancelled").collect();
    if !cancelled.is_empty() { summary["cancelledTickets"]=json!(cancelled); }
    if let Some(peak) = event.get("observedPeakMegabytes") { summary["observedPeakMegabytes"] = peak.clone(); }
    if exit != "ok" {
        if let Some(reason) = event.get("reason") { summary["reason"] = reason.clone(); }
        if event["type"] == "lost" {
            if let Some(evidence) = event["pauseEvidence"].as_str() { summary["reason"] = json!(format!("warden-pause:{evidence}")); }
        }
    }
    for key in ["code", "output"] {
        if let Some(value) = event.get(key) { summary[key] = value.clone(); }
    }
    if let Some(parts) = project_parts(&job, event).filter(|parts| !parts.is_empty()) {
        summary["partExits"] = parts.into();
    }
    let finished = state["finished"].as_array_mut()?;
    finished.push(summary);
    let excess = finished.len().saturating_sub(number(&policy["maxFinished"]) as usize);
    finished.drain(..excess);
    if let Some(owner) = job["owner"].as_str() {
        if let Some(agent) = state["agents"].get_mut(owner) { agent["lastActive"] = json!(at); }
    }
    Some(())
}

pub fn apply(policy: &Value, state: &mut Value, event: &Value) -> Option<()> {
    let kind = event["type"].as_str()?;
    let at = event["at"].as_u64()?;
    let id = text(&event["jobId"]);
    match kind {
        "submitted" => {
            let request = &event["request"];
            let owner = request["agent"].as_str()?;
            let ticket = request["id"].as_str()?;
            let sequence = state["seq"].as_u64()?.checked_add(1)?;
            let subscriber = json!({"agent":owner,"workspace":request["workspace"],"priority":request["priority"],"depth":request["depth"],"lastSeen":at,"order":sequence,"state":"live"});
            state["seq"] = json!(sequence);
            state["jobs"][id] = json!({"id":id,"key":request["key"],"class":request["class"],"estimateClass":request["estimate"]["class"],
                "owner":owner,"weight":request.get("weight").unwrap_or(&policy["defaultWeight"]), "priority":request["priority"],"depth":request["depth"],
                "reserveMegabytes":request["estimate"]["limitMegabytes"],"submittedAt":at,"seq":sequence,"status":"queued","tickets":{(ticket):subscriber}});
            if let Some(process) = request.get("process") { state["jobs"][id]["tickets"][ticket]["process"] = process.clone(); }
            for key in ["lane", "deadlineMs"] {
                if let Some(value) = request.get(key) { state["jobs"][id][key] = value.clone(); }
            }
            if let Some(group) = request["merge"]["group"].as_str() {
                state["jobs"][id]["group"] = json!(group);
                state["jobs"][id]["tickets"][ticket]["part"] = request["merge"]["part"].clone();
                state["groupJob"][group] = json!(id);
            }
            state["ticketJob"][ticket] = json!(id);
            state["keyJob"][request["key"].as_str()?] = json!(id);
            agent(state, owner, at)?["lastActive"] = json!(at);
        }
        "attached" => {
            let subscriber = &event["subscriber"];
            let ticket = subscriber["ticket"].as_str()?;
            let sequence = state["seq"].as_u64()?.checked_add(1)?;
            state["seq"] = json!(sequence);
            let job = state["jobs"].get_mut(id)?;
            job["tickets"][ticket] = json!({"agent":subscriber["agent"],"workspace":subscriber["workspace"],"priority":subscriber["priority"],"depth":subscriber["depth"],"lastSeen":at,"order":sequence,"state":"live"});
            for key in ["process", "part"] {
                if let Some(value) = subscriber.get(key) { job["tickets"][ticket][key] = value.clone(); }
            }
            if job["status"] == "queued" && number(&subscriber["reserveMegabytes"]) > number(&job["reserveMegabytes"]) {
                job["reserveMegabytes"] = subscriber["reserveMegabytes"].clone();
            }
            if rank(text(&subscriber["priority"])) > rank(text(&job["priority"])) { job["priority"] = subscriber["priority"].clone(); }
            if number(&subscriber["depth"]) > number(&job["depth"]) { job["depth"] = subscriber["depth"].clone(); }
            state["ticketJob"][ticket] = json!(id);
        }
        "started" => {
            let job = state["jobs"].get_mut(id)?;
            let owner = job["owner"].as_str()?.to_owned();
            let reserve = event["reserveMegabytes"].as_u64()?;
            let cost = service_cost(reserve, job["weight"].as_u64()?)?;
            job["status"] = json!("running");
            job["runner"] = event["runner"].clone();
            job["startedAt"] = json!(at);
            job["reserveMegabytes"] = json!(reserve);
            let group = job["group"].as_str().map(str::to_owned);
            close_group(state, group.as_deref(), id)?;
            let vt = state["virtualTime"].as_u64()?;
            let agent = agent(state, &owner, at)?;
            let start = vt.max(agent["vt"].as_u64()?);
            agent["vt"] = json!(start.checked_add(cost)?);
            agent["served"] = json!(agent["served"].as_u64()?.checked_add(1)?);
            agent["lastActive"] = json!(at);
            state["virtualTime"] = json!(start);
        }
        "prioritized" => if let Some(job) = state["jobs"].get_mut(id) {
            if event["priority"] == "top" { job["top"] = json!(true); }
            else { delete(job, "top")?; job["priority"] = event["priority"].clone(); }
        },
        "heartbeat" | "progressed" | "cancelled" | "lost" => {
            let ticket = event["ticket"].as_str()?;
            let Some(id) = state["ticketJob"][ticket].as_str().map(str::to_owned) else { return Some(()); };
            let job = state["jobs"].get_mut(&id)?;
            let runner = job["runner"] == ticket;
            if matches!(kind, "heartbeat" | "progressed") {
                job["tickets"].get_mut(ticket)?["lastSeen"] = json!(at);
                if runner && kind == "progressed" { job["progress"] = event["progress"].clone(); }
                return Some(());
            }
            let subscriber = job["tickets"].get_mut(ticket)?;
            if subscriber["state"] != "live" { return Some(()); }
            subscriber["state"] = json!(kind);
            if job["status"] == "queued" && !job["tickets"].as_object()?.values().any(|ticket| ticket["state"] == "live") {
                finish(policy, state, &id, "cancelled", at, event)?;
            } else if runner {
                if kind == "lost" { finish(policy, state, &id, "runner-lost", at, event)?; }
                else { job["stopping"] = json!(true); }
            }
        }
        "expired" => finish(policy, state, id, "expired", at, &Value::Null)?,
        "completed" => finish(policy, state, id, event["exit"].as_str()?, at, event)?,
        "pruned" => {
            let busy: std::collections::BTreeSet<_> = state["jobs"].as_object()?.values().map(|job| text(&job["owner"]).to_owned()).collect();
            let agents = state["agents"].as_object_mut()?;
            let mut idle: Vec<_> = agents.iter().filter(|(owner, _)| !busy.contains(*owner)).map(|(owner, agent)| (number(&agent["lastActive"]), owner.clone())).collect();
            idle.sort_by(|(left, owner), (right, other)| left.cmp(right).then_with(|| owner.encode_utf16().cmp(other.encode_utf16())));
            let mut excess = agents.len().saturating_sub(number(&policy["maxAgents"]) as usize);
            for (active, owner) in idle {
                if excess > 0 || at.saturating_sub(active) >= number(&policy["agingMs"]) * 10 {
                    agents.remove(&owner);
                    excess = excess.saturating_sub(1);
                }
            }
        }
        _ => return None,
    }
    Some(())
}
