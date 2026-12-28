//! 📐️ Evaluates exact admission against the shared host queue, warden, and lanes.
use super::{notice, Error, GatePolicy, Pending, Wait};
use semio_framework_capacity_decision as decision;
use semio_framework_capacity_lanes as lanes;
use semio_framework_capacity_ledger::{Roster, Value};
use semio_framework_capacity_run_request::Priority;
use std::sync::LazyLock;

static WARDEN: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🛡️warden/🧬️schema/🔣️.json")).expect("warden policy"));
static LANES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🛤️lanes/🧬️schema/🔣️.json")).expect("lane policy"));

fn integer(row: &Value, name: &str) -> u64 { row[name].as_u64().unwrap_or_default() }

pub(super) fn lanes_policy() -> lanes::Policy {
    let rules = &LANES["definitions"]["Policy"]["const"];
    lanes::Policy {
        interactive_reserve_megabytes: integer(rules, "interactiveReserveMegabytes"),
        high_memory_phases: rules["highMemoryPhases"].as_array().expect("high-memory phases").iter()
            .map(|name| name.as_str().expect("phase name").to_owned()).collect(),
        high_memory_concurrent: integer(rules, "highMemoryConcurrent"),
        starve_milliseconds: integer(rules, "starveMilliseconds"),
        alone_milliseconds: integer(rules, "aloneMilliseconds"),
        poll_milliseconds: integer(rules, "pollMilliseconds"),
    }
}

/// 🛑️ The hold and actual held counts from the same assessed Warden publication.
pub(super) struct WardenAdmission {
    pub(super) hold: bool,
    pub(super) held_subjects: u64,
}

impl WardenAdmission {
    pub(super) fn project_host(self, host: &Value) -> Value {
        let mut host = host.clone();
        if self.held_subjects > 0 { host["wardenHeldSubjects"] = self.held_subjects.into(); }
        host
    }
}

/// 🚦️ Leaves uncovered-pressure policy intact and admits counts only from a publication within the current clock window.
pub(super) fn warden_admission(state: Option<&Value>, memory: u64, operation: &str, now: u64, pressure: &str) -> Result<WardenAdmission, Error> {
    let rules = &WARDEN["definitions"]["Policy"]["const"];
    let monitored = memory >= integer(rules, "holdMinimumMegabytes")
        || rules["holdOperations"].as_array().expect("warden operations").iter().any(|name| name == operation);
    let uncovered = monitored && WARDEN["definitions"]["UncoveredPressure"]["const"].as_array().expect("uncovered pressure")
        .iter().any(|level| level == pressure);
    let absent = WardenAdmission { hold: uncovered, held_subjects: 0 };
    let Some(state) = state else { return Ok(absent); };
    let Some(at) = state["atMs"].as_u64() else {
        return if monitored { Err(Error::InvalidObservation("warden timestamp")) } else { Ok(absent) };
    };
    if now.checked_sub(at).is_none_or(|age| age > integer(rules, "staleMilliseconds")) { return Ok(absent); }

    let suspended = state.get("suspended").map(|list| list.as_array().ok_or(Error::InvalidObservation("warden suspension list"))).transpose();
    let held_subjects = (suspended.as_ref().ok().and_then(|list| *list).map_or(0, Vec::len) as u64)
        .saturating_add(state["flapped"].as_u64().unwrap_or(0));
    let hold = if !monitored {
        false
    } else if uncovered && state["mode"] != "enforce" {
        true
    } else if !state["hold"].as_bool().ok_or(Error::InvalidObservation("warden hold"))? {
        false
    } else {
        let suspended = suspended?;
        !(state["level"] == "guard" && suspended.is_none_or(Vec::is_empty)
            && state["host"]["availableMegabytes"].as_u64().zip(state["guardMegabytes"].as_u64())
                .is_some_and(|(available, guard)| available.checked_sub(memory).is_some_and(|left| left >= guard)))
    };
    Ok(WardenAdmission { hold, held_subjects })
}

fn work(row: &Value) -> lanes::Work<'_> {
    lanes::Work { id: row["id"].as_str().expect("closed roster id"), operation: row["operation"].as_str().expect("closed roster operation"),
        label: row["label"].as_str(), interactive: row["priority"] == "interactive" }
}

fn lane(policy: &GatePolicy, pending: &Pending<'_>, roster: &Roster, now: u64, budget: u64, wanted: u64) -> Option<Wait> {
    let holders = roster.grants.iter().map(|row| lanes::Holding {
        work: work(row),
        held_megabytes: decision::idle_report(policy.plan.document(), row, now).map_or_else(|| integer(row, "reservedMegabytes"), |idle| integer(&idle, "chargedMegabytes")),
        lent: row.get("lentSinceMs").is_some(), foreign: row.get("foreign").is_some(),
    });
    let waiters = roster.waiters.iter().map(|row| lanes::Waiting { work: work(&row["request"]), arrived_at_ms: integer(row,"arrivedAtMs") });
    let request = lanes::Request { work: work(&pending.waiter["request"]), need_megabytes: if pending.prepared.request.minimum_megabytes.is_some() { pending.minimum_memory } else { 0 }.max(integer(&policy.plan.document()["estimates"],"minimumMegabytes")), wanted_megabytes: wanted,
        waited_milliseconds: now.saturating_sub(pending.arrived_at) };
    let ask = request.ask(&policy.lanes, holders, waiters, now, budget);
    if ask.running_total == 0 { return None; }
    match lanes::decide(&policy.lanes, &ask).verdict {
        lanes::Verdict::Wait | lanes::Verdict::Refuse => Some(Wait::Lane),
        _ => None,
    }
}

fn selection<'a>(evaluated: &'a Value, id: &str) -> Result<&'a Value, Error> {
    evaluated["decisions"].as_array().and_then(|rows| rows.iter().find(|row| row["id"] == id))
        .ok_or(Error::InvalidObservation("own capacity decision"))
}

pub(super) enum Choice { Wait(Wait), Unreachable { capacity: notice::Capacity, facts: notice::Unreachable }, Admit { jobs: u64, memory: u64, reason: &'static str, admission: Option<Value> } }

/// 🪦 Removes the rows whose owner process is gone and returns the vanished grants so the caller reclaims them in the same pass.
pub(super) fn without_vanished(roster: &mut Roster, absent: &dyn Fn(u64) -> bool) -> Vec<Value> {
    let gone = |row: &Value| row["pid"].as_u64().is_some_and(absent);
    roster.waiters.retain(|row| !gone(row));
    let (dead, live) = std::mem::take(&mut roster.grants).into_iter().partition(gone);
    roster.grants = live;
    dead
}

/// ⏳️ Whether a queued transition (upgrade, growth, rebuild, holder, inheritance or lent request) is served in this very round (`evaluated` admits it): it is served before any new request, so a new request waits for it even when both would fit. A transition that cannot fit holds no one back: the queue decision already reserves its room against later requests, bounded by bypass counts and aging.
pub(super) fn transition_ahead(roster: &Roster, evaluated: Option<&Value>) -> bool {
    let waits = |row: &Value| evaluated.and_then(|full| selection(full, row["request"]["id"].as_str()?).ok()).is_some_and(|own| own["verdict"] != "admit");
    roster.waiters.iter().any(|row| (row["upgrade"] == true || row["grow"] == true || row.get("rebuild").is_some()
        || row["request"].get("holder").is_some() || row["request"].get("inherit").is_some() || row["request"]["priority"] == "lent") && !waits(row))
}

pub(super) fn competing_ownership(roster: &Roster, evaluated: Option<&Value>) -> bool {
     roster.grants.iter().any(|row| row.get("holder").is_some() || row.get("lentSinceMs").is_some()
        || row.get("handover").is_some() || row["quiet"] == true
        || (row.get("rebuildBookedAtMs").is_some() || row.get("rebuildScopeMode").is_some())
            && !semio_framework_capacity_ledger::fixed_rebuild_scope(row))
        || transition_ahead(roster, evaluated)
}

pub(super) fn unreachable_wait(full: &Value, host: &Value, least: u64, ordinary: bool, reason: &str) -> Option<notice::Unreachable> {
    if !ordinary || !matches!(reason, "memory" | "queue-order") { return None; }
    notice::unreachable(full, host, least)
}

pub(super) fn pick(policy: &GatePolicy, pending: &Pending<'_>, host: &Value, roster: &Roster, now: u64, cancelled: &dyn Fn() -> bool) -> Result<Choice, Error> {
    let adjusted = decision::with_unmanaged(host, &roster.grants);
    let at = now as f64;
    let graph_plan=matches!(pending.ownership, super::Ownership::GraphPlan);
    let evaluate=if graph_plan { decision::evaluate_paid_graph } else { decision::evaluate };
    let local = || evaluate(policy.plan.document(), &adjusted, &roster.grants, &roster.waiters, at, cancelled);
    let full = if graph_plan { local() } else { super::current::evaluate(policy.current.as_ref(), &|| super::current::inputs(policy.plan.document(), &adjusted, &roster.grants, &roster.waiters, at), &local) }
        .ok_or_else(|| if cancelled() { Error::Cancelled } else { Error::InvalidObservation("capacity decision") })?;
    let own = selection(&full, &pending.prepared.request.id)?;
    let reason = own["reason"].as_str().ok_or(Error::InvalidObservation("capacity decision reason"))?;
    if own["verdict"] != "admit" {
        return match reason {
            "never" => {
                let least = pending.minimum_memory.max(integer(&policy.plan.document()["estimates"], "minimumMegabytes"));
                Err(Error::Refused(notice::never_refusal(&pending.prepared.request.operation, &full, host, least, policy.plan.limit(host["totalMegabytes"].as_u64().unwrap_or_default()))))
            }
            "starved" => Err(Error::Refused(reason.into())),
            _ => {
                let capacity = notice::Capacity { reason: reason.into(), facts: notice::facts(policy, pending, host, roster, &full, now) };
                let ordinary = matches!(pending.ownership, super::Ownership::Ordinary) && pending.prepared.request.operation != "cargo-growth";
                let least = pending.minimum_memory.max(integer(&policy.plan.document()["estimates"], "minimumMegabytes"));
                match unreachable_wait(&full, host, least, ordinary, reason) {
                    Some(facts) => Ok(Choice::Unreachable { capacity, facts }),
                    None => Ok(Choice::Wait(Wait::Capacity(capacity))),
                }
            }
        };
    }
    let jobs = integer(own, "jobs");
    let memory = integer(own, "reservedMegabytes");
    let request=&pending.prepared.request;
    let wanted=request.booking(jobs).map_err(Error::Request)?;
    let small=reason=="light-lane";
    let normal=matches!(reason,"fits" | "reduced" | "override" | "lane-loan" | "light-lane") && memory==wanted;
    let shrunk=(!pending.retained || graph_plan) && matches!(reason,"shrunk" | "light-lane") && memory<wanted;
    if !(request.minimum_jobs..=request.preferred_jobs).contains(&jobs) || memory<pending.minimum_memory || !(normal||shrunk) {
        return Ok(Choice::Wait(Wait::ExactReservation));
    }
    let loaned = pending.prepared.request.priority == Priority::Interactive && !roster.grants.is_empty() || competing_ownership(roster, Some(&full));
    if !graph_plan && loaned && !small {
        let without = decision::evaluate_unloaned(policy.plan.document(), &adjusted, &roster.grants, &roster.waiters, at, cancelled)
            .ok_or_else(|| if cancelled() { Error::Cancelled } else { Error::InvalidObservation("unloaned capacity decision") })?;
        let physical = selection(&without, &pending.prepared.request.id)?;
        if transition_ahead(roster, Some(&full)) || physical["verdict"] != "admit" || integer(physical, "jobs") != jobs || integer(physical, "reservedMegabytes") != memory {
            return Ok(Choice::Wait(Wait::Loan));
        }
    }
    if matches!(reason,"fits" | "reduced") {
        let total = host["totalMegabytes"].as_f64().ok_or(Error::InvalidObservation("host total"))?;
        let floor = full["floorMegabytes"].as_f64().ok_or(Error::InvalidObservation("host floor"))?;
        let share = policy.plan.document()["memory"]["budgetBasisPoints"].as_f64().ok_or(Error::InvalidObservation("host budget"))?;
        let budget = ((total-floor).max(0.0)*share/10_000.0).floor() as u64;
        if let Some(wait) = lane(policy,pending,roster,now,budget,memory) { return Ok(Choice::Wait(wait)); }
    }
    let admission = (reason == "lane-loan").then(|| serde_json::json!({"reason":reason,"rule":own["trace"]["rule"],"availableMegabytes":host["availableMegabytes"],"spareMegabytes":own["trace"]["spareMegabytes"],"ahead":own["trace"]["ahead"]}));
    Ok(Choice::Admit { jobs, memory, reason: match reason { "reduced" => "reduced", "override" => "override", "shrunk" => "shrunk", "light-lane" if memory<wanted => "shrunk", "light-lane" => "light-lane", "lane-loan" => "lane-loan", _ => "fits" }, admission })
}
