//! ⏳️ When each waiting request can start at the earliest and whom it waits for.
//! @see ./🟦️.ts (`hostWaitReportsV1`)
use super::{blockers, charge, floor, queue, Field, Number};
use serde_json::{json, Value};

const HOST_REASONS: [&str; 7] = ["pressure-warn", "pressure-critical", "swap", "swap-activity", "files", "attaches", "warden-held"];

struct Release<'a> { grant: &'a Value, end: Number, megabytes: Number }

fn stretched(wait: &Value, start: Number, duration: Number) -> Number {
    start + (duration * (10_000. + wait.number("backfillMarginBasisPoints")) / 10_000.).ceil()
}

fn label(grant: &Value) -> String {
    grant.named("label").map_or_else(|| format!("{} {}", grant.text("operation"), &grant.text("id")[..grant.text("id").len().min(6)]), str::to_owned)
}

/// ⏲️ When each live grant is expected to end and what its end frees: its learned duration stretched by the backfill margin, else the assumed duration; a grant past its end ends one assumed duration from now.
fn schedule<'a>(policy: &Value, ledger: &'a [Value], id: &str, now: Number) -> Vec<Release<'a>> {
    let (wait, memory) = (&policy["wait"], &policy["memory"]);
    let assumed = wait.optional("backfillAssumedMilliseconds");
    let mut rows: Vec<Release<'a>> = ledger.iter().filter(|grant| grant.text("id") != id && !grant.has("lentSinceMs") && !grant.has("nestedIn")).filter_map(|grant| {
        let expected = grant.optional("expectedMilliseconds").or(assumed)?;
        let end = stretched(wait, grant.optional("resumedAtMs").unwrap_or(grant.number("admittedAtMs")), expected);
        let end = if end > now { end } else { stretched(wait, now, assumed?) };
        Some(Release { grant, end, megabytes: charge::Charge { memory, share: 0., now }.committed(grant) })
    }).collect();
    rows.sort_by(|left, right| left.end.total_cmp(&right.end).then_with(|| left.grant.text("id").cmp(right.grant.text("id"))));
    rows
}

fn released_by(release: &Release<'_>, now: Number) -> Value {
    json!({"label": label(release.grant), "pid": release.grant.number("pid") as i64, "endsInMilliseconds": (release.end - now) as i64})
}

/// ⏳️ Reports, for every request that waits in `evaluation`, when it can start at the earliest and whom it waits for; the ends are the ones the grants themselves declare, never a guess.
pub fn wait_reports(policy: &Value, host: &Value, ledger: &[Value], waiters: &[Value], evaluation: &Value, now: Number) -> Vec<Value> {
    let decisions = evaluation["decisions"].as_array().map(Vec::as_slice).unwrap_or_default();
    let (memory, slots) = (&policy["memory"], queue::ramp_slots(policy, (host.number("totalMegabytes") - floor(policy, host.number("totalMegabytes"))).max(0.)));
    let mut reports: Vec<Value> = Vec::new();
    for decision in decisions.iter().filter(|row| row.text("verdict") == "wait") {
        let Some(waiter) = waiters.iter().find(|row| row["request"]["id"] == decision["id"]) else { continue };
        let request = &waiter["request"];
        let reason = decision.text("reason");
        let need = request.optional("minimumMegabytes").unwrap_or(Number::INFINITY).min(request.number("fixedMegabytes") + request.number("minimumJobs") * request.number("perJobMegabytes"));
        let taken: f64 = decisions.iter().take_while(|row| row["id"] != decision["id"]).map(|row| row.number("reservedMegabytes")).sum();
        let short = (need - (evaluation.number("headroomMegabytes") - taken)).max(0.);
        let schedule = schedule(policy, ledger, request.text("id"), now);
        let blockers: Vec<Value> = blockers::blockers(policy, ledger, waiters, evaluation, request.text("id"), now, 3).iter()
            .map(|row| json!({"label": row.label, "state": row.state, "jobs": row.jobs, "megabytes": row.megabytes})).collect();
        let outcome: (Option<i64>, &str, Option<Value>) = if HOST_REASONS.contains(&reason) { (None, "host", None) }
        else if reason == "memory" || reason == "starved" {
            let mut freed = 0.;
            schedule.iter().find(|row| { freed += row.megabytes; freed >= short }).map_or((None, "unknown", None), |row| (Some((row.end - now) as i64), "grant-ends", Some(released_by(row, now))))
        } else if reason == "ramp" {
            let ramp = |grant: &Value| grant.optional("rampMilliseconds").unwrap_or(memory.number("rampMilliseconds"));
            let mut rampers: Vec<(&Value, Number)> = ledger.iter().filter(|grant| grant.text("id") != request.text("id") && !grant.has("lentSinceMs") && !grant.has("nestedIn") && grant.yes("rampSlot") && !grant.yes("quiet")
                && now - grant.optional("resumedAtMs").unwrap_or(grant.number("admittedAtMs")) < ramp(grant) && !charge::idle_at_gate(memory, grant, now))
                .map(|grant| (grant, grant.optional("resumedAtMs").unwrap_or(grant.number("admittedAtMs")) + ramp(grant))).collect();
            rampers.sort_by(|left, right| left.1.total_cmp(&right.1));
            let index = (rampers.len() as i64 - slots).max(0) as usize;
            rampers.get(index).map_or((None, "unknown", None), |(grant, end)| (Some((end - now) as i64), "ramp-ends",
                Some(released_by(&Release { grant, end: *end, megabytes: 0. }, now))))
        } else if reason == "load" {
            schedule.iter().find(|row| row.grant.number("cpu") > 0.).map_or((None, "unknown", None), |row| (Some((row.end - now) as i64), "grant-ends", Some(released_by(row, now))))
        } else if reason == "queue-order" {
            reports.first().filter(|head| !head["etaMilliseconds"].is_null()).map_or((None, "unknown", None), |head| (head["etaMilliseconds"].as_i64(), "queue", head.get("releasedBy").cloned()))
        } else { (None, "unknown", None) };
        let mut report = json!({"id": request.text("id"), "pid": waiter.number("pid") as i64, "operation": request.text("operation"),
            "waitedMilliseconds": (now - waiter.number("arrivedAtMs")).max(0.) as i64, "reason": reason, "needMegabytes": need, "shortMegabytes": short,
            "etaMilliseconds": outcome.0, "basis": outcome.1, "blockers": blockers});
        if let Some(name) = request.named("label") { report["label"] = json!(name); }
        if let Some(by) = outcome.2 { report["releasedBy"] = by; }
        reports.push(report);
    }
    reports
}
