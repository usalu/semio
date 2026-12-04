//! ⏱️ Applies the scheduler's due lifecycle and admission events around an admitted command.

use super::{number, policy, snapshot, store, text, warden_pause};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub(super) fn record(state: &mut Value, written: &mut Vec<Value>, event: Value) -> Option<()> {
    store::apply(state, &event)?;
    written.push(event);
    Some(())
}

fn jobs(state: &Value) -> Option<Vec<&Value>> {
    let mut jobs: Vec<_> = state["jobs"].as_object()?.values().collect();
    jobs.sort_by_key(|job| number(&job["seq"]));
    Some(jobs)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Owner { Gone, Queued, Alive, Unknown }

fn due(age: u64, owner: Owner, load: Option<f64>, timeout: u64, cap: u64, grace: u64) -> bool {
    match owner {
        Owner::Gone => age >= grace,
        Owner::Queued => false,
        Owner::Unknown => age >= timeout,
        Owner::Alive => {
            let cap = cap.max(timeout);
            let bound = load.filter(|value| value.is_finite()).map_or(cap, |value| {
                ((timeout as f64) * (1.0 + 2.0 * value.max(0.0).ceil())).min(cap as f64) as u64
            });
            age >= bound
        }
    }
}

pub(super) fn apply(state: &mut Value, written: &mut Vec<Value>, at: u64, budget: u64, available: u64, pause: &impl Fn(&Value) -> Option<warden_pause::Pause>, owner: &impl Fn(&Value) -> Owner, load: Option<f64>) -> Option<()> {
    let policy = policy();
    let active: Vec<Value> = jobs(state)?.into_iter().cloned().collect();
    for job in &active {
        for ticket in store::ordered_keys(&job["tickets"])? {
            let row = &job["tickets"][&ticket];
            let seen = row["lastSeen"].as_u64()?;
            let timeout = number(&policy["heartbeatTimeoutMs"]);
            let age = at.saturating_sub(seen);
            if row["state"] == "live" {
                static LIVENESS: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🫀️liveness/🧬️schema/🔣️.json")).expect("host liveness schema"));
                let grace = number(&LIVENESS["definitions"]["Policy"]["const"]["deadOwnerGraceMilliseconds"]);
                if age < grace.min(timeout) { continue; }
                let owner_state = row.get("process").map_or(Owner::Unknown, owner);
                if !due(age, owner_state, load, timeout, number(&policy["liveSilenceMs"]), grace) { continue; }
                let proof = if owner_state == Owner::Gone { None } else { row.get("process").and_then(pause) };
                let evidence = if proof.is_some() { "accepted" } else { "unavailable" };
                if owner_state != Owner::Gone && warden_pause::elapsed(seen, at, timeout, proof) < timeout { continue; }
                record(state, written, json!({"type":"lost","at":at,"ticket":ticket,"pauseEvidence":evidence}))?;
            } else if age >= timeout && row["state"] == "cancelled" && job["runner"] == ticket && job["stopping"] == true {
                record(state, written, json!({"type":"completed","at":at,"jobId":job["id"],"exit":"runner-lost"}))?;
            }
        }
    }
    let expired: Vec<_> = jobs(state)?.into_iter().filter(|job| job["status"] == "queued" &&
        job["deadlineMs"].as_u64().is_some_and(|deadline| at.checked_sub(number(&job["submittedAt"])).is_some_and(|age| age >= deadline)))
        .map(|job| job["id"].clone()).collect();
    for job in expired { record(state, written, json!({"type":"expired","at":at,"jobId":job}))?; }
    loop {
        let jobs = jobs(state)?;
        let running: Vec<_> = jobs.iter().copied().filter(|job| job["status"] == "running").collect();
        if running.len() as u64 >= number(&policy["maxConcurrent"]) { break; }
        let reserved = running.iter().map(|job| number(&job["reserveMegabytes"])).try_fold(0u64, u64::checked_add)?;
        let lanes = &policy["sharedCompilerLanes"];
        let eligible: Vec<_> = jobs.into_iter().filter(|job| {
            if job["status"] != "queued" { return false; }
            let lane = &job["lane"];
            let owned = running.iter().filter(|row| row["owner"] == job["owner"]);
            let extra_plans = number(&policy["extraPlansPerAgent"]);
            let allowance = if job["class"] == "plan" && (owned.clone().filter(|row| row["class"] == "plan").count() as u64) < extra_plans {
                extra_plans
            } else { 0 };
            ((owned.count() as u64) < number(&policy["maxPerAgent"]).saturating_add(allowance))
                && lane.as_str().and_then(|lane| lanes[lane].as_u64()).is_none_or(|limit| {
                    (running.iter().filter(|running| &running["lane"] == lane).count() as u64) < limit
                })
        }).map(|job| (job, snapshot::effective(job, at))).collect();
        let tag = |job: &Value| number(&state["agents"][text(&job["owner"])]["vt"]).max(number(&state["virtualTime"]));
        let fit = |job: &Value| {
            let reserve = number(&job["reserveMegabytes"]);
            running.is_empty() || reserved.saturating_add(reserve) <= budget
                && reserve.saturating_add(number(&policy["availableHeadroomMegabytes"])) <= available
        };
        let Some(head) = snapshot::pick(&eligible, tag).map(|index| eligible[index].0) else { break; };
        let chosen = if fit(head) { Some(head) }
            else if head["top"] != true && at.saturating_sub(number(&head["submittedAt"])) < number(&policy["agingMs"]) {
                let fit_jobs: Vec<_> = eligible.iter().copied().filter(|row| fit(row.0)).collect();
                snapshot::pick(&fit_jobs, tag).map(|index| fit_jobs[index].0)
            } else { None };
        let Some(job) = chosen else { break; };
        let runner = job["tickets"].as_object()?.iter().filter(|(_, ticket)| ticket["state"] == "live")
            .min_by_key(|(_, ticket)| number(&ticket["order"]))?.0;
        let event = json!({"type":"started","at":at,"jobId":job["id"],"runner":runner,"reserveMegabytes":job["reserveMegabytes"]});
        record(state, written, event)?;
    }
    let busy: BTreeSet<_> = jobs(state)?.into_iter().map(|job| text(&job["owner"])).collect();
    let agents = state["agents"].as_object()?;
    if agents.len() as u64 > number(&policy["maxAgents"]) || agents.iter().any(|(name, agent)| {
        !busy.contains(name.as_str()) && at.saturating_sub(number(&agent["lastActive"])) >= number(&policy["agingMs"]) * 10
    }) {
        record(state, written, json!({"type":"pruned","at":at}))?;
    }
    Some(())
}

#[cfg(test)]
mod pause_tests {
    use super::*;
    #[test]
    fn owner_liveness_matches_shared_scenarios() {
        let suite: Value = serde_json::from_str(include_str!("../🧪️tests/🫀️silent-alive/🔣️.json")).unwrap();
        for row in suite["cases"].as_array().unwrap() {
            let owner = match row["owner"].as_str() { Some("gone") => Owner::Gone, Some("queued") => Owner::Queued, Some("alive") => Owner::Alive, _ => Owner::Unknown };
            assert_eq!(number(&policy()["heartbeatTimeoutMs"]), number(&row["timeout"]));
            assert_eq!(number(&policy()["liveSilenceMs"]), number(&row["live"]));
            assert_eq!(due(number(&row["age"]), owner, row["load"].as_f64(), number(&row["timeout"]), number(&row["live"]), number(&row["grace"])), row["lost"].as_bool().unwrap(), "{row}");
            let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
            let request = json!({"id":"t","agent":"a","workspace":"w","class":"plan","priority":"interactive","depth":0,"key":"k","estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1},"process":{"pid":123,"start":"fixture"}});
            store::apply(&mut state, &json!({"type":"submitted","at":0,"jobId":"job","request":request})).unwrap();
            store::apply(&mut state, &json!({"type":"started","at":0,"jobId":"job","runner":"t","reserveMegabytes":1})).unwrap();
            let mut events = Vec::new();
            apply(&mut state, &mut events, number(&row["age"]), 4096, 4096, &|_| None, &|_| owner, row["load"].as_f64()).unwrap();
            assert_eq!(events.iter().any(|event| event["type"] == "lost"), row["lost"].as_bool().unwrap(), "{row}");
        }
    }

    #[test]
    fn extra_planning_admission_matches_scenarios() {
        let suite: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in suite["scenarios"].as_array().unwrap().iter().filter(|row| matches!(text(&row["id"]), "one-plan-beyond-compile-slots" | "additional-plan-still-needs-host-memory")) {
            let jobs = row["jobs"].as_array().unwrap();
            let budget = number(&row["budgetMegabytes"]);
            let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
            let mut arrivals: BTreeSet<_> = jobs.iter().map(|job| number(&job["at"])).collect();
            let mut running = std::collections::BTreeMap::new();
            let mut starts = Vec::new();
            while let Some(at) = arrivals.pop_first() {
                let completed: Vec<_> = running.iter().filter(|(_, end)| **end == at).map(|(id, _)| *id).collect();
                for id in completed {
                    store::apply(&mut state, &json!({"type":"completed","at":at,"jobId":id,"exit":"ok"})).unwrap();
                    running.remove(id);
                }
                for job in jobs.iter().filter(|job| number(&job["at"]) == at) {
                    let id = text(&job["ticket"]);
                    let request = json!({"id":id,"agent":job["agent"],"workspace":"fixture","class":job["class"].as_str().unwrap_or("compile"),
                        "priority":job["priority"],"depth":job["depth"],"key":job["key"],"estimate":{"class":"fixture","floorMegabytes":0,
                        "learnedPeakMegabytes":job["peakMegabytes"],"limitMegabytes":job["peakMegabytes"]}});
                    store::apply(&mut state, &json!({"type":"submitted","at":at,"jobId":id,"request":request})).unwrap();
                }
                let mut events = Vec::new();
                apply(&mut state, &mut events, at, budget, 16_384, &|_| None, &|_| Owner::Unknown, None).unwrap();
                for event in events.iter().filter(|event| event["type"] == "started") {
                    let job = jobs.iter().find(|job| job["ticket"] == event["runner"]).unwrap();
                    let id = text(&job["ticket"]);
                    let end = at + number(&job["durationMs"]);
                    starts.push(json!([id, at]));
                    running.insert(id, end);
                    arrivals.insert(end);
                }
            }
            assert_eq!(json!(starts), row["starts"], "{}", row["id"]);
        }
    }

    #[test]
    fn warden_pause_lifecycle_matches_the_scenario() {
        let suite: Value = serde_json::from_str(include_str!("../🧪️tests/⏸️pause/🧫️.json")).unwrap();
        let seen = suite["lastSeen"].as_u64().unwrap();
        for row in suite["cases"].as_array().unwrap() {
            let at = row["at"].as_u64().unwrap();
            let subject = json!({"pid":12345,"start":"actual start"});
            let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
            let request = json!({"id":"ticket","agent":"test","workspace":"fixture","class":"plan","priority":"interactive",
                "depth":0,"key":"job","estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1},"process":subject});
            store::apply(&mut state, &json!({"type":"submitted","at":seen,"jobId":"job","request":request})).unwrap();
            assert_eq!(state["jobs"]["job"]["tickets"]["ticket"]["process"], subject);
            let mut events = Vec::new();
            apply(&mut state, &mut events, seen, 4096, 4096, &|_| None, &|_| Owner::Unknown, None).unwrap();
            if row["cancelled"] == true {
                store::apply(&mut state, &json!({"type":"cancelled","at":seen+1,"ticket":"ticket"})).unwrap();
            }
            events.clear();
            apply(&mut state, &mut events, at, 4096, 4096, &|identity| {
                assert_eq!(identity, &subject);
                warden_pause::timing(&row["pause"])
            }, &|_| Owner::Unknown, None).unwrap();
            assert_eq!(events.iter().any(|event| matches!(event["type"].as_str(),Some("lost"|"completed"))),
                row["lost"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}
