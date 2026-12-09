//! 🏃️ Runs: every process the ledgers know, joined to the run of its outermost known ancestor, and the graph custody as the leases show it.

use super::estimates::{estimate_json, lease_key, Estimates};
use crate::access::{compare, n, Q};
use crate::obj;
use crate::text::limit;
use semio_framework_io_ordered_json::Json;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};

/// ✂️ `text.slice(0, count)` in UTF-16 units.
pub fn slice_units(text: &str, count: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= count { text.to_owned() } else { String::from_utf16_lossy(&units[..count]) }
}

/// 🔤️ The length in UTF-16 units.
pub fn units(text: &str) -> usize { text.encode_utf16().count() }

/// ✂️ A resource name shortened from the front.
pub fn short_resource(resource: &str) -> String {
    let maximum = limit(&["runs", "resourceCharacters"]) as usize;
    let all: Vec<u16> = resource.encode_utf16().collect();
    if all.len() > maximum { format!("…{}", String::from_utf16_lossy(&all[all.len() - (maximum - 1)..])) } else { resource.to_owned() }
}

fn starts_with_any(text: &str, prefixes: &[Json]) -> bool { prefixes.iter().any(|prefix| text.starts_with(prefix.text())) }

fn prefixes(name: &str) -> Vec<Json> {
    crate::text::policy()["graph"][name].as_array().map_or_else(Vec::new, |rows| rows.iter().map(|row| Json::from(row.as_str().unwrap_or(""))).collect())
}

fn cmp(left: f64, right: f64) -> Ordering { left.total_cmp(&right) }

struct Group<'a> { pids: BTreeSet<i64>, holders: Vec<&'a Json>, waiters: Vec<&'a Json>, grants: Vec<&'a Json>, memory_waiters: Vec<&'a Json> }

fn pid(row: &Json) -> i64 { row.at("pid").num() as i64 }

/// 🏃️ Joins every process the ledgers know into runs.
pub fn build_runs<'a>(facts: &'a Json, lease_wait: &Estimates, capacity_wait: &Estimates) -> Vec<Json> {
    let holders = facts.at("leases").at("holders").list();
    let waiters = facts.at("leases").at("waiters").list();
    let grants = facts.at("capacity").at("grants").list();
    let memory_waiters = facts.at("capacity").at("waiters").list();
    let known: HashSet<i64> = holders.iter().chain(waiters).chain(grants).chain(memory_waiters).map(pid).collect();
    let mut parent: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
    for row in holders {
        let standing = row.at("standing");
        if !row.is_defined("standing") || parent.contains_key(&pid(row)) { continue; }
        let up = if standing.is_defined("parentPid") { Some(standing.at("parentPid").num() as i64) } else { standing.at("chain").list().last().map(|value| value.num() as i64) };
        if let Some(up) = up { parent.insert(pid(row), up); }
    }
    let walk = limit(&["runs", "parentWalk"]) as usize;
    let root_of = |start: i64| {
        let mut at = start;
        for _ in 0..walk {
            match parent.get(&at) { Some(&up) if up != at && known.contains(&up) => at = up, _ => break }
        }
        at
    };
    let mut groups: Vec<(i64, Group<'_>)> = Vec::new();
    let place = |groups: &mut Vec<(i64, Group<'a>)>, row: &'a Json| -> usize {
        let root = root_of(pid(row));
        let index = groups.iter().position(|(name, _)| *name == root).unwrap_or_else(|| {
            groups.push((root, Group { pids: BTreeSet::new(), holders: vec![], waiters: vec![], grants: vec![], memory_waiters: vec![] }));
            groups.len() - 1
        });
        groups[index].1.pids.insert(pid(row));
        index
    };
    for row in holders { let at = place(&mut groups, row); groups[at].1.holders.push(row); }
    for row in waiters { let at = place(&mut groups, row); groups[at].1.waiters.push(row); }
    for row in grants { let at = place(&mut groups, row); groups[at].1.grants.push(row); }
    for row in memory_waiters { let at = place(&mut groups, row); groups[at].1.memory_waiters.push(row); }
    let mut standings: Vec<&Json> = holders.iter().filter(|row| row.at("standing").is_defined("implementationDigest") && row.at("standing").is_defined("implementationAgeSeconds")).map(|row| row.at("standing")).collect();
    standings.sort_by(|left, right| cmp(left.at("implementationAgeSeconds").num(), right.at("implementationAgeSeconds").num()).then(compare(left.at("implementationDigest").text(), right.at("implementationDigest").text())));
    let newest = standings.first().map(|row| row.at("implementationDigest").text().to_owned());
    let digest_characters = limit(&["digestCharacters"]) as usize;
    let mut runs: Vec<Json> = Vec::new();
    for (root, found) in &groups {
        let own = |rows: &[&'a Json]| -> Vec<&'a Json> {
            let mut rows = rows.to_vec();
            rows.sort_by(|left, right| (pid(right) == *root).cmp(&(pid(left) == *root)).then(pid(left).cmp(&pid(right))));
            rows
        };
        let mut with_session = own(&found.holders);
        with_session.extend(own(&found.waiters));
        with_session.extend(own(&found.grants));
        with_session.extend(own(&found.memory_waiters));
        let first = |key: &str| with_session.iter().find(|row| !row.at(key).text().is_empty()).map(|row| row.at(key).text().to_owned());
        let (command, session, agent) = (first("command"), first("session"), first("agent"));
        let mut by_grant = found.grants.clone();
        by_grant.sort_by(|left, right| cmp(right.at("heldSeconds").num(), left.at("heldSeconds").num()).then(pid(left).cmp(&pid(right))));
        let grant = by_grant.first().copied();
        let exclusive_first = |rows: &mut Vec<&Json>| rows.sort_by(|left, right| (right.at("mode").text() == "exclusive").cmp(&(left.at("mode").text() == "exclusive")).then(cmp(right.at("heldSeconds").num(), left.at("heldSeconds").num())).then(pid(left).cmp(&pid(right))));
        let mut with_standing: Vec<&Json> = found.holders.iter().copied().filter(|row| row.is_defined("standing")).collect();
        exclusive_first(&mut with_standing);
        let standing = with_standing.first().copied();
        let mut with_phase: Vec<&Json> = found.holders.iter().copied().filter(|row| row.at("standing").is_defined("phase")).collect();
        exclusive_first(&mut with_phase);
        let detail = with_phase.first().map(|row| row.at("standing"));
        struct Wait<'b> { kind: &'static str, pid: i64, waited: f64, subject: String, estimate: Json, priority: Option<&'b Json> }
        let mut waits: Vec<Wait<'_>> = found.waiters.iter().map(|row| Wait { kind: "lease", pid: pid(row), waited: row.at("waitedSeconds").num(), subject: short_resource(row.at("resource").text()), estimate: estimate_json(lease_wait, &lease_key(row.at("pid"), row.at("resource").text())), priority: row.get("priority") })
            .chain(found.memory_waiters.iter().map(|row| Wait { kind: "capacity", pid: pid(row), waited: row.at("waitedSeconds").num(), subject: row.at("operation").text().to_owned(), estimate: estimate_json(capacity_wait, row.at("id").text()), priority: None })).collect();
        waits.sort_by(|left, right| cmp(right.waited, left.waited).then(left.pid.cmp(&right.pid)).then(compare(left.kind, right.kind)));
        let ages: Vec<f64> = found.holders.iter().map(|row| row.at("heldSeconds").num()).chain(found.waiters.iter().map(|row| row.at("waitedSeconds").num())).chain(found.grants.iter().map(|row| row.at("heldSeconds").num())).chain(found.memory_waiters.iter().map(|row| row.at("waitedSeconds").num())).collect();
        let observed_rows: Vec<&&Json> = found.grants.iter().filter(|row| row.at("observedMegabytes").is_number()).collect();
        let admitted = (!found.grants.is_empty()).then(|| found.grants.iter().map(|row| row.at("reservedMegabytes").num()).sum::<f64>());
        let observed = (!observed_rows.is_empty()).then(|| observed_rows.iter().map(|row| row.at("observedMegabytes").num()).sum::<f64>());
        let state = if waits.is_empty() { "running" } else if found.holders.len() + found.grants.len() == 0 { "waiting" } else { "blocked" };
        let mut run = obj! {"pid" => *root, "pids" => Json::arr(found.pids.iter().map(|value| Json::from(*value))), "state" => state, "ageSeconds" => n(ages.iter().copied().reduce(f64::max).unwrap_or(0.0))};
        if let Some(agent) = &agent { run.set("agent", Json::from(agent.as_str())); }
        if let Some(session) = &session { run.set("session", Json::from(session.as_str())); }
        if let Some(command) = &command { run.set("command", Json::from(slice_units(command, limit(&["runs", "commandCharacters"]) as usize))); }
        if let Some(grant) = grant { run.set("operation", grant.at("operation").clone()); }
        let phase = detail.filter(|row| row.has("phase")).map(|row| row.at("phase")).or_else(|| grant.filter(|row| row.has("phase")).map(|row| row.at("phase")));
        if let Some(phase) = phase { run.set("phase", phase.clone()); }
        if let Some(detail) = detail {
            if detail.is_defined("done") { run.set("done", detail.at("done").clone()); }
            if detail.is_defined("total") { run.set("total", detail.at("total").clone()); }
        }
        let chosen = standing.map(|row| row.at("standing")).or(detail);
        if let Some(chosen) = chosen {
            if chosen.is_defined("etaMinutes") { run.set("etaSeconds", n(chosen.at("etaMinutes").num() * 60.0)); }
            if chosen.at("etaOverdue").flag() { run.set("etaOverdue", Json::Bool(true)); }
        }
        let priority = chosen.filter(|row| row.is_defined("priority")).map(|row| row.at("priority")).or_else(|| waits.iter().find_map(|row| row.priority));
        if let Some(priority) = priority { run.set("priority", priority.clone()); }
        if let Some(standing) = standing.map(|row| row.at("standing")) {
            let digest = standing.get("implementationDigest").map(|value| value.text().to_owned());
            let mut implementation = obj! {"state" => standing.at("state").clone()};
            if let Some(digest) = &digest { implementation.set("digest", Json::from(slice_units(digest, digest_characters))); }
            if standing.is_defined("implementationAgeSeconds") { implementation.set("ageSeconds", standing.at("implementationAgeSeconds").clone()); }
            implementation.set("freshness", Json::from(match &digest { None => "unknown", Some(value) if Some(value) == newest.as_ref() => "current", _ => "older" }));
            run.set("implementation", implementation);
        }
        run.set("memory", obj! {
            "admittedMegabytes" => admitted.map_or(Json::Null, n), "observedMegabytes" => observed.map_or(Json::Null, n),
            "deltaMegabytes" => admitted.zip(observed).map_or(Json::Null, |(a, o)| n(o - a)), "jobs" => n(found.grants.iter().map(|row| row.at("jobs").num()).sum::<f64>()),
        });
        if let Some(first) = waits.first() {
            run.set("waitingFor", obj! {"kind" => first.kind, "subject" => first.subject.as_str(), "waitedSeconds" => n(first.waited), "estimatedWaitSeconds" => first.estimate.clone()});
        }
        let mut exclusive_rows: Vec<&Json> = found.holders.iter().copied().filter(|row| row.at("mode").text() == "exclusive").collect();
        exclusive_rows.sort_by(|left, right| cmp(right.at("heldSeconds").num(), left.at("heldSeconds").num()).then(compare(left.at("resource").text(), right.at("resource").text())));
        let mut names: Vec<String> = Vec::new();
        for row in exclusive_rows { let name = short_resource(row.at("resource").text()); if !names.contains(&name) { names.push(name); } }
        run.set("exclusive", Json::arr(names.into_iter().take(limit(&["runs", "exclusiveShown"]) as usize).map(Json::from)));
        if found.grants.iter().any(|row| row.at("lent").as_bool() == Some(true)) { run.set("lent", Json::Bool(true)); }
        runs.push(run);
    }
    let rank = |run: &Json| match run.at("state").text() { "running" => 0, "blocked" => 1, _ => 2 };
    runs.sort_by(|left, right| rank(left).cmp(&rank(right)).then(cmp(right.at("ageSeconds").num(), left.at("ageSeconds").num())).then(cmp(left.at("pid").num(), right.at("pid").num())));
    runs
}

/// 🕸️ The graph custody as the leases show it.
pub fn build_graph(facts: &Json, lease_wait: &Estimates) -> Json {
    let holders = facts.at("leases").at("holders").list();
    let waiters = facts.at("leases").at("waiters").list();
    let (builders, claims, slots) = (prefixes("builderResources"), prefixes("claimResources"), prefixes("slotResources"));
    let mut candidates: Vec<&Json> = holders.iter().filter(|row| row.at("mode").text() == "exclusive" && starts_with_any(row.at("resource").text(), &builders)).collect();
    candidates.sort_by(|left, right| cmp(right.at("heldSeconds").num(), left.at("heldSeconds").num()).then(pid(left).cmp(&pid(right))));
    let all: Vec<Json> = builders.iter().chain(&claims).chain(&slots).cloned().collect();
    let mut waiting: Vec<&Json> = waiters.iter().filter(|row| starts_with_any(row.at("resource").text(), &all)).collect();
    waiting.sort_by(|left, right| cmp(right.at("waitedSeconds").num(), left.at("waitedSeconds").num()).then(pid(left).cmp(&pid(right))));
    let head = waiting.first();
    let builder = candidates.first().map_or(Json::Null, |row| {
        let standing = row.at("standing");
        let mut value = obj! {"pid" => row.at("pid").clone()};
        for key in ["phase", "done", "total"] { if standing.is_defined(key) { value.set(key, standing.at(key).clone()); } }
        value.set("heldSeconds", row.at("heldSeconds").clone());
        value.set("state", if standing.is_defined("state") { standing.at("state").clone() } else { Json::from("unknown") });
        value.set("etaSeconds", if standing.is_defined("etaMinutes") { n(standing.at("etaMinutes").num() * 60.0) } else { Json::Null });
        value
    });
    obj! {
        "builder" => builder,
        "computers" => holders.iter().filter(|row| starts_with_any(row.at("resource").text(), &claims)).map(pid).collect::<HashSet<_>>().len(),
        "slots" => holders.iter().filter(|row| starts_with_any(row.at("resource").text(), &slots)).map(|row| lease_key(row.at("pid"), row.at("resource").text())).collect::<HashSet<_>>().len(),
        "waiting" => waiting.iter().map(|row| pid(row)).collect::<HashSet<_>>().len(),
        "longestWaitSeconds" => head.map_or(Json::Int(0), |row| row.at("waitedSeconds").clone()),
        "estimatedWaitSeconds" => head.map_or(Json::Null, |row| estimate_json(lease_wait, &lease_key(row.at("pid"), row.at("resource").text()))),
    }
}
