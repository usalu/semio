//! 📋️ Native observation and projection of the published lease registry.

use serde_json::{json, Value};
use semio_framework_hash::{hex_lower, Sha256};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

#[path = "📥️snapshot/🦀️.rs"]
pub mod snapshot;

pub static STATUS: LazyLock<Value> = LazyLock::new(|| parse(include_str!("🧬️schema/🔣️.json")));
pub static ORDER: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../🧭️order/🧬️schema/🔣️.json")));
pub static STANDING: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../📈️standing/🧬️schema/🔣️.json")));
pub static POLICY: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../🧭️order/🔣️policy.json")));

fn parse(text: &str) -> Value { serde_json::from_str(text).expect("lease report policy") }
pub fn array(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
pub fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
pub fn number(value: &Value) -> u64 { value.as_u64().unwrap_or_default() }
pub fn hash(value: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(value.as_bytes());
    hex_lower(&digest.finalize())
}
fn seconds(now: u64, start: u64) -> u64 { now.saturating_sub(start) / 1000 }
fn copy(out: &mut Value, source: &Value, fields: &[&str]) {
    for name in fields { if let Some(value) = source.get(name) { out[*name] = value.clone(); } }
}

#[derive(Clone)]
pub struct Ticket { pub hash: String, pub pid: u64, pub at: u64, pub shared: bool }
#[derive(Clone)]
struct Resource { key: String, shared: bool }
struct Wait { resource: Resource, at: u64, queued: bool }
#[derive(Default)]
struct Node { holds: Vec<Resource>, wait: Option<Wait> }

pub struct Snapshot {
    pub directory: String,
    pub now: u64,
    pub entries: Vec<Value>,
    pub tickets: Vec<Ticket>,
    pub violations: Vec<Value>,
    /// 🚧️ Fresh records whose writer version this binary cannot interpret; they are reported, never read.
    pub incompatible: Vec<Value>,
    pub history: HashMap<String, Vec<f64>>,
    pub requests: HashMap<u64, Value>,
    pub agents: HashMap<String, String>,
    /// 🔗️ The component ids that bind a resource (the stamps whose movement makes a holder obsolete); without a provider no holder is ever stale, like the TypeScript twin of a process without one.
    pub bound: Option<fn(&str) -> Vec<String>>,
}

fn class<'a>(policy: &'a Value, resource: &str) -> (&'a str, u64) {
    array(&policy["classes"]).iter().filter_map(|row| {
        let rank = array(&row["match"]).iter().filter_map(|rule| {
            let name = text(&rule["value"]);
            match text(&rule["kind"]) {
                "exact" if resource == name => Some(usize::MAX),
                "prefix" if resource.starts_with(name) => Some(name.encode_utf16().count()),
                _ => None,
            }
        }).max()?;
        Some((rank, row))
    }).max_by_key(|(rank, _)| *rank).map_or(("unclassified", 0), |(_, row)| (text(&row["id"]), number(&row["rank"])))
}

fn newest_implementation(snapshot: &Snapshot) -> Option<&Value> {
    snapshot.entries.iter().map(|entry| &entry["standing"]["implementation"])
        .filter(|row| row["components"].as_object().is_some_and(|components| !components.is_empty()))
        .fold(None, |best: Option<&Value>, row| if best.is_none_or(|best| number(&row["loadedAtMs"]) > number(&best["loadedAtMs"])) { Some(row) } else { best })
}

/// 🩺️ The ids of the bound components whose value differs between a requester that loaded later and the holder, sorted; empty when the holder is not stale.
fn stale_ids(snapshot: &Snapshot, holder: &Value, resource: &str) -> Vec<String> {
    let (Some(newest), Some(bound)) = (newest_implementation(snapshot), snapshot.bound) else { return Vec::new() };
    if number(&newest["loadedAtMs"]) <= number(&holder["loadedAtMs"]) { return Vec::new(); }
    let mut ids: Vec<String> = bound(resource).into_iter().filter(|id| holder["components"].get(id).is_some() && newest["components"].get(id).is_some() && holder["components"][id] != newest["components"][id]).collect();
    ids.sort();
    ids
}

fn holder(snapshot: &Snapshot, entry: Option<&Value>, resource: &str, at: u64) -> Value {
    let Some(entry) = entry.filter(|row| row["standing"].is_object()) else { return json!({"state":"unknown"}); };
    let standing = &entry["standing"];
    let policy = &STANDING["definitions"]["Policy"]["const"];
    let quiet = snapshot.now.saturating_sub(at.max(number(&standing["progressAtMs"])));
    let stuck = array(&policy["freshness"]["stuckAfterMilliseconds"]).iter()
        .filter(|rule| resource.starts_with(text(&rule["prefix"])))
        .max_by_key(|rule| text(&rule["prefix"]).len()).map_or(u64::MAX, |rule| number(&rule["milliseconds"]));
    let implementation = &standing["implementation"];
    let moved = stale_ids(snapshot, implementation, resource);
    let state = if !moved.is_empty() {"stale"} else if quiet >= stuck {"stuck"} else if quiet >= number(&policy["freshness"]["silentAfterMilliseconds"]) {"silent"} else {"progressing"};
    let mut result = json!({"state":state,"implementationDigest":implementation["digest"],
                            "implementationAgeSeconds":seconds(snapshot.now,number(&implementation["loadedAtMs"]))});
    if moved.is_empty() { result["silentSeconds"] = json!(quiet/1000); } else { result["staleIds"] = json!(moved); }
    copy(&mut result, standing, &["priority","phase","done","total","parentPid","chain"]);
    let key = history_key(resource, text(&entry["command"]));
    let history = snapshot.history.get(&key).map(Vec::as_slice).unwrap_or_default();
    let elapsed = snapshot.now as f64 - at as f64;
    let eta = &policy["eta"];
    let maximum = number(&eta["maximumSamples"]) as usize;
    let mut known = history[history.len().saturating_sub(maximum)..].to_vec();
    known.retain(|sample| sample.is_finite());
    known.sort_by(f64::total_cmp);
    let median = (known.len() >= number(&eta["minimumSamples"]) as usize).then(|| (known[known.len()/2] + known[(known.len()-1)/2])/2.);
    let factor = eta["overdueFactor"].as_f64().unwrap_or(1.);
    let counter = standing["done"].as_f64().zip(standing["total"].as_f64()).zip(standing["phaseStartedAtMs"].as_f64()).and_then(|((done,total),start)| {
        let phase = snapshot.now as f64 - start;
        if total <= 0. || done <= 0. || done > total || phase <= 0. || done/total < eta["minimumFraction"].as_f64().unwrap_or(1.) { return None; }
        let remaining = (phase/done*(total-done)/1000.).round();
        median.is_none_or(|median| elapsed + remaining*1000. <= median*factor).then_some((remaining, false))
    });
    if let Some((remaining, overdue)) = counter.or_else(|| median.map(|median| (((median-elapsed).max(0.)/1000.).round(), elapsed>median))) {
        if overdue { result["etaOverdue"] = json!(true); }
        else { result["etaMinutes"] = json!(((remaining/60.).round() as u64).max(1)); }
    }
    if let Some(request) = snapshot.requests.get(&number(&entry["pid"])) {
        result["yieldRequest"] = json!({"requesterPid":request["requesterPid"],"reason":request["reason"],"ageSeconds":seconds(snapshot.now,number(&request["atMs"]))});
    }
    result
}

fn history_key(resource: &str, command: &str) -> String {
    let family: String = resource.split(':').next().unwrap_or_default().chars().take(48).collect();
    let words = command.split_whitespace().filter(|word| !word.starts_with(['-','/','@','.']) && ![".ts",".mjs",".js"].iter().any(|ending| word.ends_with(ending))).take(2).collect::<Vec<_>>().join(" ");
    format!("{family} {words}").trim().to_owned()
}

fn base(snapshot: &Snapshot, policy: &Value, resource: &str, key: &str, shared: bool, pid: u64, task: u64, at: u64, source: &str, entry: Option<&Value>) -> Value {
    let (class,rank) = class(policy,resource);
    let mut value = json!({"resource":resource,"hash":key,"mode":if shared {"shared"}else{"exclusive"},"pid":pid,"task":task,"sinceMs":at,"class":class,"rank":rank,"source":source});
    if let Some(entry) = entry {
        copy(&mut value,entry,&["command","session"]);
        if let Some(agent) = snapshot.agents.get(text(&entry["session"])) { value["agent"] = json!(agent); }
    }
    value
}

fn node<'a>(nodes: &'a mut Vec<(String,Node)>, indices: &mut HashMap<String,usize>, id: String) -> &'a mut Node {
    let index = *indices.entry(id.clone()).or_insert_with(|| { let at = nodes.len(); nodes.push((id,Node::default())); at });
    &mut nodes[index].1
}

fn cycle(from: usize, edges: &[Vec<usize>], nodes: &[(String,Node)], cancelled: &dyn Fn()->bool) -> Option<(Vec<String>,String)> {
    let mut stack = vec![(from,0)];
    let mut seen = HashSet::from([from]);
    while let Some((at,next)) = stack.last_mut() {
        if cancelled() { return None; }
        let Some(&to) = edges[*at].get(*next) else { stack.pop(); continue; };
        *next += 1;
        if to == from {
            let ids = stack.iter().map(|(index,_)| nodes[*index].0.clone()).collect();
            let victim = stack.iter().filter_map(|(index,_)| nodes[*index].1.wait.as_ref().map(|wait| (wait.at,&nodes[*index].0))).max()?.1.clone();
            return Some((ids,victim));
        }
        if seen.insert(to) { stack.push((to,0)); }
    }
    None
}

/// 📊️ Builds the read-only report from one physical snapshot without acquiring any resource.
pub fn report(snapshot: &Snapshot, policy: &Value, cancelled: &dyn Fn()->bool) -> Option<Value> {
    let mut holders = Vec::new();
    let mut waiters = Vec::new();
    let mut names = HashMap::new();
    let mut known = HashSet::new();
    let owners: HashMap<_,_> = snapshot.entries.iter().map(|entry| (number(&entry["pid"]),entry)).collect();
    let mut nodes = Vec::new();
    let mut indices = HashMap::new();
    for entry in &snapshot.entries {
        if cancelled() { return None; }
        let pid = number(&entry["pid"]);
        for (field, holding) in [("holds",true),("waits",false)] {
            for row in array(&entry[field]) {
                let resource = text(&row["resource"]);
                let key = hash(resource);
                let shared = row["mode"] == "shared";
                let task = number(&row["task"]);
                let at = number(&row["sinceMs"]);
                names.insert(key.clone(),resource);
                known.insert((holding,pid,key.clone()));
                let participant = node(&mut nodes,&mut indices,format!("{pid}/{task}"));
                if holding {
                    let mut value = base(snapshot,policy,resource,&key,shared,pid,task,at,"registry",Some(entry));
                    value["heldSeconds"] = json!(seconds(snapshot.now,at));
                    if !shared || entry["standing"].is_object() { value["standing"] = holder(snapshot,Some(entry),resource,at); }
                    holders.push(value);
                    participant.holds.push(Resource {key,shared});
                } else {
                    participant.wait = Some(Wait {resource:Resource{key,shared},at,queued:row["queued"]==true});
                }
            }
        }
    }
    let mut queues: HashMap<&str,Vec<&Ticket>> = HashMap::new();
    let mut queue_order = Vec::new();
    for ticket in &snapshot.tickets {
        let rows = queues.entry(&ticket.hash).or_insert_with(|| {queue_order.push(ticket.hash.as_str());Vec::new()});
        rows.push(ticket);
    }
    for key in queue_order {
        if cancelled() { return None; }
        let tickets = &queues[key];
        let head = if tickets[0].shared { tickets.iter().take_while(|row| row.shared).count() } else { 1 };
        for (index,ticket) in tickets.iter().enumerate() {
            let held = known.contains(&(true,ticket.pid,ticket.hash.clone()));
            let waiting = known.contains(&(false,ticket.pid,ticket.hash.clone()));
            if held || index >= head && waiting { continue; }
            let participant = node(&mut nodes,&mut indices,format!("{}/q",ticket.pid));
            let fact = Resource {key:ticket.hash.clone(),shared:ticket.shared};
            if index < head {
                let resource = names.get(key).copied().unwrap_or_default();
                let entry = owners.get(&ticket.pid).copied();
                let mut value = base(snapshot,policy,resource,key,ticket.shared,ticket.pid,0,ticket.at,"queue",entry);
                value["heldSeconds"] = json!(seconds(snapshot.now,ticket.at));
                if !ticket.shared { value["standing"] = holder(snapshot,entry,resource,ticket.at); }
                holders.push(value);
                participant.holds.push(fact);
            } else {
                participant.wait = Some(Wait {resource:fact,at:ticket.at,queued:true});
            }
        }
    }
    let mut edges = Vec::new();
    let mut relationships=0usize;
    let mut adjacency = vec![Vec::new();nodes.len()];
    let mut holding: HashMap<&str,Vec<usize>> = HashMap::new();
    let mut waiting: HashMap<&str,Vec<usize>> = HashMap::new();
    for (index,(_,row)) in nodes.iter().enumerate() {
        for hold in &row.holds { holding.entry(&hold.key).or_default().push(index); }
        if let Some(wait) = &row.wait { waiting.entry(&wait.resource.key).or_default().push(index); }
    }
    for (index,(id,row)) in nodes.iter().enumerate() {
        if cancelled() { return None; }
        if let Some(wait) = &row.wait {
            let key = &wait.resource.key;
            let resource = names.get(key).copied().unwrap_or_default();
            let conflict = |other: &Resource| !other.shared || !wait.resource.shared;
            let mut blockers = BTreeSet::new();
            for &other in holding.get(key.as_str()).into_iter().flatten() {
                if cancelled(){return None;}
                if other != index && nodes[other].1.holds.iter().any(|hold| hold.key == *key && conflict(hold)) { blockers.insert((&nodes[other].0,other)); }
            }
            if wait.queued {
                for &other in waiting.get(key.as_str()).into_iter().flatten() {
                    if cancelled(){return None;}
                    let (other_id,other_node) = &nodes[other];
                    let other_wait = other_node.wait.as_ref().unwrap();
                    if other_wait.queued && (other_wait.at,other_id) < (wait.at,id) && conflict(&other_wait.resource) { blockers.insert((other_id,other)); }
                }
            }
            let (pid,task) = id.split_once('/').unwrap();
            let pid = pid.parse().unwrap_or(0);
            let task = task.parse().unwrap_or(0);
            let entry = owners.get(&pid).copied();
            let source = if known.contains(&(false,pid,key.clone())) {"registry"} else {"queue"};
            let mut value = base(snapshot,policy,resource,key,wait.resource.shared,pid,task,wait.at,source,entry);
            value["waitedSeconds"] = json!(seconds(snapshot.now,wait.at));
            if let Some(rows) = queues.get(key.as_str()) {
                if let Some(at) = rows.iter().position(|row| row.pid == pid) { value["position"]=json!(at+1);value["queued"]=json!(rows.len()); }
            }
            if let Some(entry) = entry { copy(&mut value,&entry["standing"],&["priority"]); }
            value["blockers"] = json!(blockers.iter().map(|(id,_)| *id).collect::<Vec<_>>());
            relationships=relationships.checked_add(blockers.len())?;
            if relationships>131_072{return None;}
            for (to,other) in blockers { edges.push(json!({"from":id,"to":to,"resource":resource}));adjacency[index].push(other); }
            waiters.push(value);
        }
        let owner = id.split_once('/').unwrap().0;
        let mut related = BTreeSet::new();
        for hold in row.holds.iter().filter(|hold| hold.shared) {
            for &other in waiting.get(hold.key.as_str()).into_iter().flatten() {
                if cancelled(){return None;}
                let (other_id,other_node) = &nodes[other];
                let wait = other_node.wait.as_ref().unwrap();
                if other != index && other_id.split_once('/').unwrap().0 == owner && wait.queued && wait.resource.shared { related.insert((other_id,other)); }
            }
        }
        relationships=relationships.checked_add(related.len())?;
        if relationships>131_072{return None;}
        adjacency[index].extend(related.into_iter().map(|(_,other)| other));
    }
    let mut cycles = Vec::new();
    let mut seen = HashSet::new();
    for (index,(_,row)) in nodes.iter().enumerate().filter(|(_,(_,row))| row.wait.is_some()) {
        if cancelled() { return None; }
        let _ = row;
        if let Some((members,victim)) = cycle(index,&adjacency,&nodes,cancelled) {
            let mut signature = members.clone();
            signature.sort();
            if seen.insert(signature) { cycles.push(json!({"members":members,"victim":victim})); }
        }
    }
    for (rows,field) in [(&mut holders,"heldSeconds"),(&mut waiters,"waitedSeconds")] {
        rows.sort_by_key(|row| (std::cmp::Reverse(number(&row[field])),number(&row["pid"])));
    }
    let mut report = json!({"version":1,"directory":snapshot.directory,"atMs":snapshot.now,"holders":holders,"waiters":waiters,"waitFor":edges,"cycles":cycles,"violations":snapshot.violations});
    if !snapshot.incompatible.is_empty() { report["incompatible"] = json!(snapshot.incompatible); }
    (!cancelled()).then_some(report)
}

#[path = "📡️worker/🦀️.rs"]
pub mod worker;

#[path = "🖨️text/🦀️.rs"]
pub mod presentation;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
