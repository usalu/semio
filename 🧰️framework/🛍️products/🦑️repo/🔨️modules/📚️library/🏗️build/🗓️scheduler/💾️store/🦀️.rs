//! 💾️ Loads the scheduler owner's checkpoint and journal without taking its writer lock.

use super::{number, policy, rank, service_cost, store_protocol, text, Environment};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub(super) fn directory(env: Environment<'_>) -> Option<PathBuf> {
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

fn read_checkpoint(path: &Path) -> Option<(u64, Value)> {
    let bytes = read(path)?;
    if bytes.is_empty() && !path.exists() {
        return Some((0, json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]})));
    }
    let mut wire: Value = serde_json::from_slice(&bytes).ok()?;
    let n = wire["n"].as_u64()?;
    let state = wire["state"].take();
    if state["version"] != 1 || state["seq"].as_u64().is_none() || state["virtualTime"].as_u64().is_none()
        || !["jobs","ticketJob","keyJob","agents"].iter().all(|field| state[*field].is_object()) || !state["finished"].is_array() { return None; }
    Some((n, state))
}

pub(super) fn load(directory: &Path) -> Option<Value> {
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

pub(super) fn load_journal(directory: &Path) -> Option<Journal> {
    let checkpoint = directory.join(text(&store_protocol()["checkpoint"]));
    let journal = directory.join(text(&store_protocol()["journal"]));
    for _ in 0..4 {
        let (sequence, mut state) = read_checkpoint(&checkpoint)?;
        let events = read(&journal)?;
        if read_checkpoint(&checkpoint)?.0 != sequence { continue; }
        let mut last = sequence;
        let mut rows = 0;
        let mut prefix = 0;
        for bytes in events.split_inclusive(|byte| *byte == b'\n') {
            let line = bytes.strip_suffix(b"\n").unwrap_or(bytes);
            if !line.is_empty() {
                let Ok(row) = serde_json::from_slice::<Value>(line) else { break; };
                let n = row["n"].as_u64()?;
                if n > sequence {
                    if n <= last { return None; }
                    apply(&mut state, &row["e"])?;
                    last = n;
                    rows += 1;
                }
            }
            prefix += bytes.len();
        }
        return Some(Journal { state, sequence: last, rows, prefix, torn: prefix < events.len(), separator: prefix > 0 && events[prefix - 1] != b'\n' });
    }
    None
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

fn finish(state: &mut Value, id: &str, exit: &str, at: u64, event: &Value) -> Option<()> {
    let Some(job) = state["jobs"].as_object_mut()?.remove(id) else { return Some(()); };
    let tickets = ordered_keys(&job["tickets"])?;
    for ticket in &tickets { delete(&mut state["ticketJob"], ticket)?; }
    delete(&mut state["keyJob"], job["key"].as_str()?)?;
    let mut summary = json!({"jobId":id,"key":job["key"],"exit":exit,"atMs":at,"tickets":tickets,"estimateClass":job["estimateClass"]});
    if let Some(peak) = event.get("observedPeakMegabytes") { summary["observedPeakMegabytes"] = peak.clone(); }
    if exit != "ok" {
        if let Some(reason) = event.get("reason") { summary["reason"] = reason.clone(); }
        if event["type"] == "lost" {
            if let Some(evidence) = event["pauseEvidence"].as_str() { summary["reason"] = json!(format!("warden-pause:{evidence}")); }
        }
    }
    let finished = state["finished"].as_array_mut()?;
    finished.push(summary);
    let excess = finished.len().saturating_sub(number(&policy()["maxFinished"]) as usize);
    finished.drain(..excess);
    if let Some(owner) = job["owner"].as_str() {
        if let Some(agent) = state["agents"].get_mut(owner) { agent["lastActive"] = json!(at); }
    }
    Some(())
}

pub(super) fn apply(state: &mut Value, event: &Value) -> Option<()> {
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
                "owner":owner,"weight":request.get("weight").unwrap_or(&policy()["defaultWeight"]), "priority":request["priority"],"depth":request["depth"],
                "reserveMegabytes":request["estimate"]["limitMegabytes"],"submittedAt":at,"seq":sequence,"status":"queued","tickets":{(ticket):subscriber}});
            if let Some(process) = request.get("process") { state["jobs"][id]["tickets"][ticket]["process"] = process.clone(); }
            for key in ["lane", "deadlineMs"] {
                if let Some(value) = request.get(key) { state["jobs"][id][key] = value.clone(); }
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
            if let Some(process) = subscriber.get("process") { job["tickets"][ticket]["process"] = process.clone(); }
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
                finish(state, &id, "cancelled", at, event)?;
            } else if runner {
                if kind == "lost" { finish(state, &id, "runner-lost", at, event)?; }
                else { job["stopping"] = json!(true); }
            }
        }
        "expired" => finish(state, id, "expired", at, &Value::Null)?,
        "completed" => finish(state, id, event["exit"].as_str()?, at, event)?,
        "pruned" => {
            let busy: std::collections::BTreeSet<_> = state["jobs"].as_object()?.values().map(|job| text(&job["owner"]).to_owned()).collect();
            let agents = state["agents"].as_object_mut()?;
            let mut idle: Vec<_> = agents.iter().filter(|(owner, _)| !busy.contains(*owner)).map(|(owner, agent)| (number(&agent["lastActive"]), owner.clone())).collect();
            idle.sort_by(|(left, owner), (right, other)| left.cmp(right).then_with(|| owner.encode_utf16().cmp(other.encode_utf16())));
            let mut excess = agents.len().saturating_sub(number(&policy()["maxAgents"]) as usize);
            for (active, owner) in idle {
                if excess > 0 || at.saturating_sub(active) >= number(&policy()["agingMs"]) * 10 {
                    agents.remove(&owner);
                    excess = excess.saturating_sub(1);
                }
            }
        }
        _ => return None,
    }
    Some(())
}

#[cfg(test)]
mod pause_tests {
    use super::*;

    #[test]
    fn loss_keeps_pause_evidence_on_terminal_row() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/⏸️pause/handover.json")).unwrap();
        let loss = &fixture["loss"];
        let request = json!({"id":"runner","agent":"test","workspace":"root","class":"plan","priority":"interactive","depth":0,"key":"runner","estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1}});
        let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
        apply(&mut state, &json!({"type":"submitted","at":loss["lastSeenMs"],"jobId":"runner","request":request})).unwrap();
        apply(&mut state, &json!({"type":"started","at":loss["lastSeenMs"],"jobId":"runner","runner":"runner","reserveMegabytes":1})).unwrap();
        apply(&mut state, &json!({"type":"lost","at":loss["atMs"],"ticket":"runner","pauseEvidence":loss["evidence"]})).unwrap();
        assert_eq!(state["finished"][0]["exit"], loss["exit"]);
        assert_eq!(state["finished"][0]["reason"], loss["reason"]);
    }
}
