//! 🌱️ A running grant's in-place growth and consecutive admission window.

use super::{evaluate, protocol, Field, Value};
use serde_json::json;

/// 🪟️ Consecutive admitted attempts and the fewest jobs they could admit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrowthWindow {
    pub attempts: u64,
    pub jobs: u64,
}

/// 📈️ Reservation and timestamps the owner can apply to the observed grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Growth {
    pub jobs: u64,
    pub cpu: u64,
    pub reserved_megabytes: u64,
    pub floor_megabytes: u64,
    pub at_ms: u64,
}

/// 🚦 The resulting window, or a settled change ready for the ledger owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GrowthStep {
    Ineligible,
    Waiting(Option<GrowthWindow>),
    Ready(Growth),
}

fn attempts_required() -> u64 {
    protocol()["growSettleAttempts"].as_u64().expect("growth protocol attempts")
}

pub(super) fn settle(previous: Option<GrowthWindow>, admitted_jobs: Option<u64>) -> (Option<GrowthWindow>, Option<u64>) {
    let Some(jobs) = admitted_jobs else { return (None, None); };
    let next = match previous {
        Some(window) => GrowthWindow { attempts: window.attempts.saturating_add(1), jobs: window.jobs.min(jobs) },
        None => GrowthWindow { attempts: 1, jobs },
    };
    if next.attempts >= attempts_required() { (None, Some(next.jobs)) } else { (Some(next), None) }
}

/// 🧮️ Projects one growth attempt against the checked roster and real host sample.
/// The matching grant and competing queue are read-only, and the synthetic waiter stays private.
pub fn decide_growth(
    policy: &Value,
    host: &Value,
    ledger: &[Value],
    waiters: &[Value],
    full: &Value,
    at_ms: u64,
    previous: Option<GrowthWindow>,
    cancelled: &dyn Fn() -> bool,
) -> Option<GrowthStep> {
    if cancelled() { return None; }
    let id = full["id"].as_str()?;
    let mut matching = ledger.iter().filter(|row| row.text("id") == id);
    let held = matching.next()?;
    if matching.next().is_some() { return None; }
    let current = held["jobs"].as_u64()?;
    let preferred = full["preferredJobs"].as_u64()?;
    if held.yes("quiet") || held.has("lentSinceMs") || current >= preferred {
        return Some(GrowthStep::Ineligible);
    }

    let mut request = full.clone();
    request["minimumJobs"] = (current + 1).into();
    let mut queue: Vec<_> = waiters.iter().filter(|row| row["request"].text("id") != id).cloned().collect();
    queue.push(json!({
        "request": request,
        "arrivedAtMs": held["arrivedAtMs"].as_u64().or_else(|| held["admittedAtMs"].as_u64())?,
        "pid": held["pid"].as_u64()?,
        "upgrade": true,
        "grow": true,
    }));
    let evaluation = evaluate(policy, host, ledger, &queue, at_ms as f64, cancelled)?;
    if cancelled() { return None; }
    let own = evaluation["decisions"].as_array()?.iter().find(|row| row.text("id") == id)?;
    let admitted = match own["verdict"].as_str()? {
        "admit" => Some(own["jobs"].as_u64().filter(|jobs| *jobs > current && *jobs <= preferred)?),
        "wait" => None,
        _ => return None,
    };
    let previous = previous.filter(|window| window.jobs > current && window.jobs <= preferred && (1..attempts_required()).contains(&window.attempts));
    let (next, jobs) = settle(previous, admitted);
    let Some(jobs) = jobs else { return Some(GrowthStep::Waiting(next)); };
    let floor_megabytes = evaluation["floorMegabytes"].as_u64()?;
    project(full, host, held, jobs, floor_megabytes, at_ms).map(GrowthStep::Ready)
}

pub(super) fn project(full: &Value, host: &Value, held: &Value, jobs: u64, floor_megabytes: u64, at_ms: u64) -> Option<Growth> {
    let cap = host["totalMegabytes"].as_u64()?.saturating_sub(floor_megabytes);
    let requested = full["perJobMegabytes"].as_u64()?.checked_mul(jobs)?.checked_add(full["fixedMegabytes"].as_u64()?)?;
    let reserved_megabytes = held["reservedMegabytes"].as_u64()?.max(requested.min(cap));
    let cpu = jobs.checked_mul(full["cpuPerJob"].as_u64()?)?;
    Some(Growth { jobs, cpu, reserved_megabytes, floor_megabytes, at_ms })
}
