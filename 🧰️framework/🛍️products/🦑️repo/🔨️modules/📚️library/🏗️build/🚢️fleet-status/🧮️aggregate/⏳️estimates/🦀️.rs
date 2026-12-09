//! ⏳️ Waiting-time estimates: what the holders of a lease still need plus the typical hold of every waiter ahead, and when the grants give their memory back.

use crate::access::{compare, n, round, Q};
use crate::text::STANDING;
use semio_framework_io_ordered_json::Json;
use std::cmp::Ordering;
use std::collections::HashMap;

pub type Estimates = HashMap<String, Option<f64>>;

/// 🗝️ The key of a lease waiter: its pid and resource.
pub fn lease_key(pid: &Json, resource: &str) -> String { format!("{}\0{resource}", pid.display().unwrap_or_default()) }

/// 🧮️ The typical duration of earlier holds in seconds, undefined below the minimum number of samples.
pub fn median_seconds(durations: Option<&Json>) -> Option<f64> {
    let eta = &STANDING["definitions"]["Policy"]["const"]["eta"];
    let maximum = eta["maximumSamples"].as_u64().unwrap_or(0) as usize;
    let minimum = eta["minimumSamples"].as_u64().unwrap_or(0) as usize;
    let all = durations.map_or(&[][..], Json::as_array);
    let mut rows: Vec<f64> = all[all.len().saturating_sub(maximum)..].iter().filter_map(Json::as_f64).filter(|value| value.is_finite()).collect();
    rows.sort_by(f64::total_cmp);
    if rows.len() < minimum { return None; }
    let middle = rows.len() >> 1;
    let median = if rows.len() % 2 == 1 { rows[middle] } else { (rows[middle - 1] + rows[middle]) / 2.0 };
    Some(round(median / 1000.0))
}

fn position(row: &Json) -> f64 { if row.is_defined("position") { row.at("position").num() } else { f64::INFINITY } }

/// ⏳️ Waiting time of every lease waiter; a waiter nobody blocks waits no time.
pub fn lease_estimates(facts: &Json) -> Estimates {
    let mut found = HashMap::new();
    if !facts.is_defined("leases") { return found; }
    let leases = facts.at("leases");
    let mut groups: Vec<(&str, Vec<&Json>)> = Vec::new();
    for waiter in leases.at("waiters").list() {
        let resource = waiter.at("resource").text();
        match groups.iter_mut().find(|(name, _)| *name == resource) { Some((_, rows)) => rows.push(waiter), None => groups.push((resource, vec![waiter])) }
    }
    for (resource, mut waiters) in groups {
        let times: Vec<Option<f64>> = leases.at("holders").list().iter().filter(|row| row.at("resource").text() == resource)
            .map(|row| row.at("standing").is_defined("etaMinutes").then(|| row.at("standing").at("etaMinutes").num() * 60.0)).collect();
        let remaining = if times.is_empty() { Some(0.0) } else if times.iter().any(Option::is_none) { None } else { times.iter().flatten().copied().reduce(f64::max) };
        waiters.sort_by(|left, right| position(left).partial_cmp(&position(right)).unwrap_or(Ordering::Equal)
            .then(right.at("waitedSeconds").num().total_cmp(&left.at("waitedSeconds").num())).then(left.at("pid").num().total_cmp(&right.at("pid").num())));
        let mut ahead = Some(0.0);
        for waiter in waiters {
            let estimate = if waiter.at("blockers").list().is_empty() { Some(0.0) } else { remaining.zip(ahead).map(|(remaining, ahead)| remaining + ahead) };
            found.insert(lease_key(waiter.at("pid"), resource), estimate);
            let service = waiter.has("historyKey").then(|| median_seconds(facts.at("history").get(waiter.at("historyKey").text()))).flatten();
            ahead = ahead.zip(service).map(|(ahead, service)| ahead + service);
        }
    }
    found
}

/// 🧠️ Time until each memory waiter is admitted, in queue order.
pub fn capacity_estimates(facts: &Json) -> Estimates {
    let mut found = HashMap::new();
    if !facts.is_defined("capacity") { return found; }
    let capacity = facts.at("capacity");
    let mut pending: Vec<(f64, f64)> = Vec::new();
    fn insert(pending: &mut Vec<(f64, f64)>, time: f64, megabytes: f64) {
        let mut at = pending.len();
        while at > 0 && (pending[at - 1].0 > time || pending[at - 1].0 == time && pending[at - 1].1 > megabytes) { at -= 1; }
        pending.insert(at, (time, megabytes));
    }
    for grant in capacity.at("grants").list() {
        if let Some(typical) = median_seconds(facts.at("activeMilliseconds").get(grant.at("operation").text())) {
            insert(&mut pending, (typical - grant.at("heldSeconds").num()).max(0.0), grant.at("reservedMegabytes").num());
        }
    }
    let mut free = capacity.at("headroomMegabytes").num();
    let (mut now, mut unknown) = (0.0f64, false);
    let mut waiters: Vec<&Json> = capacity.at("waiters").list().iter().collect();
    waiters.sort_by(|left, right| left.at("position").num().total_cmp(&right.at("position").num()).then(compare(left.at("id").text(), right.at("id").text())));
    for waiter in waiters {
        let id = waiter.at("id").text().to_owned();
        if unknown { found.insert(id, None); continue; }
        let total = capacity.at("capacityMegabytes").num();
        let need = if total > 0.0 { waiter.at("needMegabytes").num().min(total) } else { waiter.at("needMegabytes").num() };
        while !pending.is_empty() && pending[0].0 <= now { free += pending.remove(0).1; }
        while free < need && !pending.is_empty() {
            let next = pending.remove(0);
            now = now.max(next.0);
            free += next.1;
            while !pending.is_empty() && pending[0].0 <= now { free += pending.remove(0).1; }
        }
        if free < need { unknown = true; found.insert(id, None); continue; }
        found.insert(id, Some(now));
        free -= need;
        if let Some(typical) = median_seconds(facts.at("activeMilliseconds").get(waiter.at("operation").text())) { insert(&mut pending, now + typical, need); }
    }
    found
}

/// 🔢️ An estimate as JSON: a number or null.
pub fn estimate_json(estimates: &Estimates, key: &str) -> Json { estimates.get(key).copied().flatten().map_or(Json::Null, n) }
