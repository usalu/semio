//! ⏱️ Applies the scheduler's due lifecycle and admission events around an admitted command.

use super::{number, snapshot, store, text, warden_pause};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub(super) fn record(policy: &Value, state: &mut Value, written: &mut Vec<Value>, event: Value) -> Option<()> {
    store::apply(policy, state, &event)?;
    written.push(event);
    Some(())
}

fn jobs(state: &Value) -> Option<Vec<&Value>> {
    let mut jobs: Vec<_> = state["jobs"].as_object()?.values().collect();
    jobs.sort_by_key(|job| number(&job["seq"]));
    Some(jobs)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner { Gone, Queued, Alive, Stopped, Unknown }

pub fn due(age: u64, owner: Owner, load: Option<f64>, timeout: u64, cap: u64, grace: u64, stopped: u64) -> bool {
    match owner {
        Owner::Gone => age >= grace,
        Owner::Queued => false,
        Owner::Unknown => age >= timeout,
        Owner::Stopped => age >= stopped.max(timeout),
        Owner::Alive => {
            let cap = cap.max(timeout);
            let bound = load.filter(|value| value.is_finite()).map_or(cap, |value| {
                ((timeout as f64) * (1.0 + 2.0 * value.max(0.0).ceil())).min(cap as f64) as u64
            });
            age >= bound
        }
    }
}

/// ⌛️ Applies losses and deadlines to a scheduler view before any admission decisions.
pub fn expire(policy: &Value, state: &mut Value, written: &mut Vec<Value>, at: u64, pause: &dyn Fn(&Value) -> Option<warden_pause::Pause>, owner: &dyn Fn(&Value) -> Owner, load: Option<f64>, awake: Option<u64>) -> Option<()> {
    let active: Vec<Value> = jobs(state)?.into_iter().cloned().collect();
    for job in &active {
        for ticket in store::ordered_keys(&job["tickets"])? {
            let row = &job["tickets"][&ticket];
            let seen = row["lastSeen"].as_u64()?.max(awake.unwrap_or(0));
            let timeout = number(&policy["heartbeatTimeoutMs"]);
            let age = at.saturating_sub(seen);
            if row["state"] == "live" {
                static LIVENESS: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🫀️liveness/🧬️schema/🔣️.json")).expect("host liveness schema"));
                let grace = number(&LIVENESS["definitions"]["Policy"]["const"]["deadOwnerGraceMilliseconds"]);
                if age < grace.min(timeout) { continue; }
                let owner_state = row.get("process").map_or(Owner::Unknown, owner);
                if !due(age, owner_state, load, timeout, number(&policy["liveSilenceMs"]), grace, number(&policy["stoppedSilenceMs"])) { continue; }
                let proof = if owner_state == Owner::Gone { None } else { row.get("process").and_then(pause) };
                let evidence = if proof.is_some() { "accepted" } else { "unavailable" };
                if owner_state != Owner::Gone && warden_pause::elapsed(seen, at, timeout, proof) < timeout { continue; }
                record(policy, state, written, json!({"type":"lost","at":at,"ticket":ticket,"pauseEvidence":evidence}))?;
            } else if age >= timeout && row["state"] == "cancelled" && job["runner"] == ticket && job["stopping"] == true
                && !(age < number(&policy["stoppedSilenceMs"]) && row.get("process").is_some_and(|process| owner(process) == Owner::Stopped)) {
                record(policy, state, written, json!({"type":"completed","at":at,"jobId":job["id"],"exit":"runner-lost"}))?;
            }
        }
    }
    let expired: Vec<_> = jobs(state)?.into_iter().filter(|job| job["status"] == "queued" &&
        job["deadlineMs"].as_u64().is_some_and(|deadline| at.checked_sub(number(&job["submittedAt"])).is_some_and(|age| age >= deadline)))
        .map(|job| job["id"].clone()).collect();
    for job in expired { record(policy, state, written, json!({"type":"expired","at":at,"jobId":job}))?; }
    Some(())
}

pub fn apply(policy: &Value, state: &mut Value, written: &mut Vec<Value>, at: u64, budget: u64, available: Option<u64>, shedding: bool, pause: &dyn Fn(&Value) -> Option<warden_pause::Pause>, owner: &dyn Fn(&Value) -> Owner, load: Option<f64>, awake: Option<u64>) -> Option<()> {
    expire(policy, state, written, at, pause, owner, load, awake)?;
    loop {
        let jobs = jobs(state)?;
        let running: Vec<_> = jobs.iter().copied().filter(|job| job["status"] == "running").collect();
        if running.len() as u64 >= number(&policy["maxConcurrent"]) || shedding && !running.is_empty() { break; }
        let reserved = running.iter().map(|job| number(&job["reserveMegabytes"])).try_fold(0u64, u64::checked_add)?;
        let lanes = &policy["sharedCompilerLanes"];
        let prefix = policy["serialLanePrefix"].as_str().unwrap_or("serial:");
        let lane_fits = |job: &Value| job["lane"].as_str().and_then(|lane| lanes[lane].as_u64().or_else(|| lane.starts_with(prefix).then_some(1))).is_none_or(|limit| {
            (running.iter().filter(|running| running["lane"] == job["lane"]).count() as u64) < limit
        });
        let queued = |job: &Value| job["status"] == "queued" && (available.is_some() || number(&job["reserveMegabytes"]) == 0);
        let queued_work: Vec<_> = jobs.iter().copied().filter(|job| queued(job) && job["class"] != "service").collect();
        let owners: BTreeSet<_> = running.iter().copied().filter(|job| job["class"] != "service").chain(queued_work.iter().copied()).map(|job| text(&job["owner"])).collect();
        let cap = number(&policy["maxPerAgent"]).max(number(&policy["maxConcurrent"]).div_ceil(owners.len().max(1) as u64));
        let under_share = |job: &Value| {
            let work = running.iter().filter(|row| row["owner"] == job["owner"] && row["class"] != "service");
            let extra_plans = number(&policy["extraPlansPerAgent"]);
            let allowance = if job["class"] == "plan" && (work.clone().filter(|row| row["class"] == "plan").count() as u64) < extra_plans { extra_plans } else { 0 };
            (work.count() as u64) < cap.saturating_add(allowance) && lane_fits(job)
        };
        let eligible: Vec<_> = jobs.iter().copied().filter(|job| {
            if !queued(job) { return false; }
            if job["class"] == "service" { return !running.iter().any(|row| row["owner"] == job["owner"] && row["class"] == "service") && lane_fits(job); }
            lane_fits(job) && (under_share(job) || !queued_work.iter().any(|other| other["owner"] != job["owner"] && under_share(other)))
        }).map(|job| (job, snapshot::effective(policy, job, at))).collect();
        let tag = |job: &Value| number(&state["agents"][text(&job["owner"])]["vt"]).max(number(&state["virtualTime"]));
        let fit = |job: &Value| {
            let reserve = number(&job["reserveMegabytes"]);
            available.is_none_or(|available| running.is_empty() || reserved.saturating_add(reserve) <= budget
                && reserve.saturating_add(number(&policy["availableHeadroomMegabytes"])) <= available)
        };
        let Some(head) = snapshot::pick(policy, &eligible, tag).map(|index| eligible[index].0) else { break; };
        let chosen = if fit(head) { Some(head) }
            else if head["top"] != true && at.saturating_sub(number(&head["submittedAt"])) < number(&policy["agingMs"]) {
                let fit_jobs: Vec<_> = eligible.iter().copied().filter(|row| fit(row.0)).collect();
                snapshot::pick(policy, &fit_jobs, tag).map(|index| fit_jobs[index].0)
            } else if head["top"] != true && number(&policy["agingMs"]) > 0 && at.saturating_sub(number(&head["submittedAt"])) >= 2 * number(&policy["agingMs"]) {
                let newer = running.iter().filter(|row| row["startedAt"].as_u64().is_some_and(|started| started >= number(&head["submittedAt"])))
                    .map(|row| number(&row["reserveMegabytes"])).try_fold(0u64, u64::checked_add)?;
                let beside: Vec<_> = eligible.iter().copied().filter(|row| !std::ptr::eq(row.0, head) && fit(row.0)
                    && newer.saturating_add(number(&row.0["reserveMegabytes"])).saturating_add(number(&head["reserveMegabytes"])) <= budget).collect();
                snapshot::pick(policy, &beside, tag).map(|index| beside[index].0)
            } else { None };
        let chosen = if chosen.is_none() && !fit(head) && number(&policy["backfillMaxRunning"]) > 0 {
            let classes = policy["backfillClasses"].as_array()?;
            let light = |job: &Value| classes.iter().any(|class| *class == job["class"]) || number(&job["reserveMegabytes"]) <= number(&policy["backfillMaxMegabytes"]);
            let lights: Vec<_> = running.iter().copied().filter(|job| light(job)).collect();
            let held = lights.iter().map(|row| number(&row["reserveMegabytes"])).try_fold(0u64, u64::checked_add)?;
            if (lights.len() as u64) < number(&policy["backfillMaxRunning"]) {
                let beside: Vec<_> = eligible.iter().copied().filter(|row| !std::ptr::eq(row.0, head) && light(row.0) && fit(row.0)
                    && held.saturating_add(number(&row.0["reserveMegabytes"])).saturating_add(number(&head["reserveMegabytes"])) <= budget).collect();
                snapshot::pick(policy, &beside, tag).map(|index| beside[index].0)
            } else { None }
        } else { chosen };
        let Some(job) = chosen else { break; };
        let runner = job["tickets"].as_object()?.iter().filter(|(_, ticket)| ticket["state"] == "live")
            .min_by_key(|(_, ticket)| number(&ticket["order"]))?.0;
        let event = json!({"type":"started","at":at,"jobId":job["id"],"runner":runner,"reserveMegabytes":job["reserveMegabytes"]});
        record(policy, state, written, event)?;
    }
    let busy: BTreeSet<_> = jobs(state)?.into_iter().map(|job| text(&job["owner"])).collect();
    let agents = state["agents"].as_object()?;
    if agents.len() as u64 > number(&policy["maxAgents"]) || agents.iter().any(|(name, agent)| {
        !busy.contains(name.as_str()) && at.saturating_sub(number(&agent["lastActive"])) >= number(&policy["agingMs"]) * 10
    }) {
        record(policy, state, written, json!({"type":"pruned","at":at}))?;
    }
    Some(())
}
