//! 🧾️ Names what a waiting request stands behind, decided by its reason.
//! @see ../../🧪️tests/🧾️blockers/🟦️.ts
use super::{charge,observation,reserved,Field,Number};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Blocker { pub label: String, pub state: &'static str, pub jobs: u64, pub megabytes: Number }

fn named(row: &Value, operation: &str, id: &str) -> String {
    row.named("label").map_or_else(|| format!("{operation} {}", &id[..id.len().min(6)]), str::to_owned)
}

fn waiting(request: &Value) -> Blocker {
    let (jobs, per) = (request.number("minimumJobs"), request.number("perJobMegabytes"));
    Blocker { label: named(request, request.text("operation"), request.text("id")), state: "waiting", jobs: jobs as u64, megabytes: request.number("fixedMegabytes") + jobs * per }
}

/// 📛️ At most `limit` blockers of the request `id` in `evaluation`, largest first, then by label; empty when the host itself holds it back.
pub fn blockers(policy: &Value, ledger: &[Value], waiters: &[Value], evaluation: &Value, id: &str, now: Number, limit: usize) -> Vec<Blocker> {
    let decisions = evaluation["decisions"].as_array().map(Vec::as_slice).unwrap_or_default();
    let Some(position) = decisions.iter().position(|row| row["id"] == id) else { return Vec::new() };
    let mine = &decisions[position];
    if mine.text("verdict") != "wait" { return Vec::new(); }
    let memory = &policy["memory"];
    let ramping = |grant: &Value| charge::ramping(memory, grant, now);
    let active: Vec<&Value> = ledger.iter().filter(|grant| !grant.has("lentSinceMs")).collect();
    let booked = |grant: &Value| if charge::retains(grant) { reserved(grant) } else if ramping(grant) { charge::kept(memory, grant, now) } else { 0. };
    let credits = observation::credits(active.iter().copied(), booked);
    let committed = |grant: &Value| {
        let resident = credits.get(grant.text("id")).copied().or_else(|| grant.optional("observedMegabytes"));
        if charge::retains(grant) || ramping(grant) { booked(grant).max(resident.unwrap_or(0.)) } else { resident.unwrap_or_else(|| charge::unobserved(memory, grant, now).unwrap_or_else(|| reserved(grant))) }
    };
    let growing: Vec<&str> = waiters.iter().filter(|row| row["upgrade"] == true).map(|row| row["request"].text("id")).collect();
    let of_grant = |grant: &Value| Blocker {
        label: named(grant, grant.text("operation"), grant.text("id")),
        state: if grant.yes("quiet") { if growing.contains(&grant.text("id")) { "growing" } else { "quiet" } } else { "running" },
        jobs: grant.number("jobs") as u64, megabytes: committed(grant),
    };
    let request_of = |row: &Value| waiters.iter().find(|waiter| waiter["request"]["id"] == row["id"]).map(|waiter| &waiter["request"]);
    let before = &decisions[..position];
    let ahead = before.iter().filter(|row| row.text("verdict") == "wait").filter_map(request_of).map(waiting);
    let admitted: Vec<(Blocker, bool)> = before.iter().filter(|row| row.text("verdict") == "admit" && !ledger.iter().any(|grant| grant["id"] == row["id"]))
        .filter_map(|row| request_of(row).map(|request| (Blocker { label: named(request, request.text("operation"), request.text("id")), state: "projected", jobs: row.number("jobs") as u64, megabytes: row.number("reservedMegabytes") }, request.yes("rampSlot")))).collect();
    let others: Vec<&Value> = active.iter().copied().filter(|grant| grant.text("id") != id).collect();
    let reason = mine.text("reason");
    let mut rows: Vec<Blocker> = match reason {
        "memory" | "starved" => others.iter().map(|grant| of_grant(grant)).chain(admitted.iter().map(|row| row.0.clone())).collect(),
        "load" => others.iter().filter(|grant| grant.number("cpu") > 0.).map(|grant| of_grant(grant)).chain(admitted.iter().map(|row| row.0.clone())).collect(),
        "ramp" => others.iter().filter(|grant| grant.yes("rampSlot") && ramping(grant) && !charge::idle_at_gate(memory, grant, now)).map(|grant| of_grant(grant))
            .chain(admitted.iter().filter(|row| row.1).map(|row| row.0.clone())).collect(),
        "quiet-limit" => others.iter().filter(|grant| grant.yes("quiet")).map(|grant| of_grant(grant)).collect(),
        "queue-order" => ahead.collect(),
        _ => Vec::new(),
    };
    let key = |row: &Blocker| if reason == "load" { row.jobs as Number } else { row.megabytes };
    rows.sort_by(|left, right| key(right).total_cmp(&key(left)).then_with(|| left.label.encode_utf16().cmp(right.label.encode_utf16())));
    rows.truncate(limit);
    rows
}
