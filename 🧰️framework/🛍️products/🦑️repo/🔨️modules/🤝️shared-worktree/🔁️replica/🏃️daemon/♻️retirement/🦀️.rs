//! ♻️ The retirement watch of a daemon: it lifts the retirement of an origin that asks for it (`autoLift`, or a probation breach after its strike cooldown) once the origin attests a drained queue on the current publish level, and it retires an origin again that breached its probation. The rules are those of the tiers schema (`RetirementWatchCase`, `ProbationPutCase`), the records are those of the attest schema; the TypeScript twin is `liftDrainedRetirementsV1` and `retireAfterProbationBreachV1`.
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `RetirementPolicy`
//! @see ../../../🩺️attest/🧬️schema/🔣️.json `Retirement`

use semio_framework_attest::record::{read_attestation, read_retirement, read_retirement_audit, read_retirements, write_retirement};
use semio_framework_replica_journal::hlc::{format_hlc, parse_hlc, tick, Clock};
use semio_framework_replica_tiers::{retirement_policy, retirement_watch, LiftEvidence, LiftHead};
use serde_json::{json, Value};
use std::path::Path;

/// 🕰️ The hlc of a record that supersedes the ones in `seen`: later than all of them and than the wall clock `now`.
fn superseding_hlc(origin: &str, now: u64, seen: &[&str]) -> Option<String> {
    let last = seen.iter().filter_map(|text| parse_hlc(text).ok()).max_by_key(|hlc| (hlc.ms, hlc.counter))?;
    format_hlc(tick(Clock { ms: last.ms, counter: last.counter }, now).ok()?, origin).ok()
}

/// 🕰️ How long the loop of a drained origin may have stood still, by its own activity record, for its retirement to be lifted: a heartbeat of its fleet thread says nothing about a loop that hangs.
const LIFT_STALL_MILLISECONDS: u64 = 120_000;

/// ♻️ Lifts the retirement of every origin whose record asks for it and whose attestation shows it drained (`retirement_watch`): the origin is re-admitted on probation (`probation.untilMs` = now + `probationMilliseconds`), watched by every receiver. The own origin is left alone; a race of two machines lifting the same origin is harmless. Returns the lifted origins.
pub fn lift_drained(store: &Path, me: &str, now: u64) -> Vec<String> {
    let mut lifted = Vec::new();
    for (origin, record) in read_retirements(store) {
        let breach = record["reason"].as_str().is_some_and(|text| text.starts_with("probation:"));
        if origin == me || record["retired"] != true || (record["autoLift"] != true && !breach) { continue; }
        let stage = semio_framework_attest::record::read_activity(store, &origin).and_then(|activity| activity["stage"].as_str().map(str::to_owned));
        let attestation = read_attestation(store, &origin).map(|found| LiftEvidence { wall_ms: found["wallMs"].as_u64().unwrap_or(0), incoming: found["queue"]["incoming"].as_u64(), publish_code: found["publishCode"].as_u64(), sync: found["sync"].as_bool(), expected: found["expected"].as_u64(), daemon_digest: found["daemonDigest"].as_str().map(str::to_owned), stage });
        let own = read_attestation(store, me);
        let head = LiftHead { expected: own.as_ref().and_then(|found| found["expected"].as_u64()), daemon_digest: own.as_ref().and_then(|found| found["daemonDigest"].as_str().map(str::to_owned)) };
        if semio_framework_attest::record::read_activity(store, &origin).is_some_and(|activity| activity["wallMs"].as_u64().unwrap_or(0).saturating_sub(activity["sinceMs"].as_u64().unwrap_or(0).max(activity["progressMs"].as_u64().unwrap_or(0))) > LIFT_STALL_MILLISECONDS) { continue; }
        if retirement_watch(true, record["autoLift"] == true, breach, record["wallMs"].as_u64().unwrap_or(0), attestation.as_ref(), &head, now).is_err() { continue; }
        if !read_retirement(store, &origin).is_some_and(|current| current["retired"] == true && current["hlc"] == record["hlc"]) { continue; }
        let Some(hlc) = record["hlc"].as_str().and_then(|seen| superseding_hlc(me, now, &[seen])) else { continue };
        let wall = parse_hlc(&hlc).map_or(now, |parsed| parsed.ms);
        let lift = json!({"version": 1, "originId": origin, "by": me, "hlc": hlc, "wallMs": wall, "reason": "", "retired": false, "probation": {"untilMs": now + retirement_policy("probationMilliseconds")}});
        if write_retirement(store, &lift).is_ok() { lifted.push(origin); }
    }
    lifted
}

/// 🔁️ How long a breach retirement counts as a strike: an origin that breached its probation again within this window after the fleet lifted it stays retired for a person (the lift rebaselines the whole tree, so an endless lift and retire cycle must not start).
const BREACH_STRIKE_MILLISECONDS: u64 = 21_600_000;

/// 🚨️ Retires `origin` again because it published a put that differs from the head of its path while on probation: the record is in force with `autoLift` unless the origin already breached once within `BREACH_STRIKE_MILLISECONDS` (a strike: lifted after `struckMinimumRetiredMilliseconds`, never kept for a person) and with the finding as reason, later than the put: once the origin attests a drained queue on the current publish level (`lift_drained`) the fleet lifts it onto a new probation and the lift rebaselines the origin receive-only, so a stale-base peer heals without an operator. Nothing is written when the origin is retired already. Returns whether a record was written.
pub fn retire_after_breach(store: &Path, me: &str, origin: &str, path: &str, put_hlc: &str, now: u64) -> bool {
    let current: Option<Value> = read_retirement(store, origin);
    if current.as_ref().is_some_and(|record| record["retired"] == true) { return false; }
    let previous = current.as_ref().and_then(|record| record["hlc"].as_str());
    let seen: Vec<&str> = previous.into_iter().chain(Some(put_hlc)).collect();
    let Some(hlc) = superseding_hlc(me, now, &seen) else { return false };
    let wall = parse_hlc(&hlc).map_or(now, |parsed| parsed.ms);
    let struck = read_retirement_audit(store, origin).iter().any(|row| row["record"]["retired"] == true && row["record"]["reason"].as_str().is_some_and(|text| text.starts_with("probation:")) && row["atMs"].as_u64().unwrap_or(0) + BREACH_STRIKE_MILLISECONDS > now);
    let later = if struck { " after the strike cooldown" } else { "" };
    let reason: String = format!("probation: a put of {path} differs from the head of its path; the origin is lifted by the fleet{later} once it drained and rebaselined").chars().take(500).collect();
    let mut record = json!({"version": 1, "originId": origin, "by": me, "hlc": hlc, "wallMs": wall, "reason": reason, "retired": true});
    if !struck { record["autoLift"] = json!(true); }
    write_retirement(store, &record).is_ok()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
