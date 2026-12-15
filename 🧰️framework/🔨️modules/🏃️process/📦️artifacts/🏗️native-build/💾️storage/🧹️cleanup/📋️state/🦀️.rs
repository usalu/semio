//! 📋️ The pure cleanup evidence and decisions of native images: the settlement state machine that reduces accepted evidence events, the cleanup funding that subtracts its reserve from the same finite absolute operation, the finite operation admission, and the receiver, command, preparation and successful-retirement decisions. Everything here is data in and data out; serialized evidence never becomes authority, and only the real owner of a resource can execute what a decision names.
//! @see 🧬️schema/🔣️.json
//! @see ../🧬️schema/📥️continuation.json
//! @see ../🧪️tests/🧫️fixtures/📥️continuation.json

use serde_json::Value;

const RESERVE: u64 = 10_000;
const SLOTS: usize = 32;

/// 🪙️ Already accepted finite time; never an execution grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Funding { pub accepted_at: u64, pub whole_deadline: u64, pub body_deadline: u64, pub reserve: u64 }

fn integer(value: &Value, key: &str) -> Result<u64, String> { value[key].as_u64().filter(|number| *number <= 9_007_199_254_740_991).ok_or_else(|| "Finite closed image cleanup funding required".to_owned()) }

fn closed(value: &Value, keys: &[&str]) -> bool { value.as_object().is_some_and(|row| row.len() == keys.len() && keys.iter().all(|key| row.contains_key(*key))) }

/// 🖼️ Computes preaccepted funding data without minting an Original or cleanup capability.
pub fn funding(value: &Value) -> Result<Funding, String> {
    if !closed(value, &["version", "acceptedAtMilliseconds", "wholeDeadlineMilliseconds", "reserveMilliseconds"]) || value["version"] != 1 || integer(value, "reserveMilliseconds")? != RESERVE { return Err("Finite closed image cleanup funding required".to_owned()); }
    let (accepted_at, whole_deadline) = (integer(value, "acceptedAtMilliseconds")?, integer(value, "wholeDeadlineMilliseconds")?);
    let body_deadline = whole_deadline.checked_sub(RESERVE).filter(|deadline| *deadline > accepted_at).ok_or("Original image operation cannot fund its terminal reserve")?;
    Ok(Funding { accepted_at, whole_deadline, body_deadline, reserve: RESERVE })
}

/// ⏱️ Seals one terminal phase within the already accepted whole-operation absolute bound.
pub fn terminal_deadline(funding: &Funding, closing: u64) -> Result<u64, String> {
    if funding.body_deadline != funding.whole_deadline.saturating_sub(funding.reserve) || funding.body_deadline <= funding.accepted_at || closing < funding.accepted_at { return Err("Actual accepted image cleanup funding facts required".to_owned()); }
    let deadline = funding.whole_deadline.min(closing + funding.reserve);
    if deadline <= closing { return Err("Original image cleanup absolute deadline exhausted".to_owned()); }
    Ok(deadline)
}

/// ⚠️ Every independently retained settlement failure role.
pub const ROLES: [&str; 6] = ["body", "progress", "cleanup", "handoff", "guard", "admission"];

/// 📋️ Physical and pending-work evidence without a resource or command capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State { pub received: bool, pub enrolled: bool, pub owned: bool, pub stopped: bool, pub closing: bool, pub persistent: bool, pub transferred: bool, pub refused: bool, pub accepted_work: u32, pub activation_pending: bool, pub progress_pending: bool, pub deactivation_pending: bool, pub deactivation_attempts: u8, pub physical: Physical, pub changed: bool, pub expired: bool, pub guard_failed: bool, pub failures: Vec<&'static str> }

/// 🔬️ What is known of the physical image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Physical { Unknown, Active, Inactive }

/// 🌱️ Begins unaccepted evidence; no receipt, signal or structural control can activate it.
pub fn state() -> State { State { received: false, enrolled: false, owned: false, stopped: false, closing: false, persistent: false, transferred: false, refused: false, accepted_work: 0, activation_pending: false, progress_pending: false, deactivation_pending: false, deactivation_attempts: 0, physical: Physical::Unknown, changed: false, expired: false, guard_failed: false, failures: Vec::new() } }

/// 🔄️ Reduces one accepted evidence event; consumers must separately prove private issuance before any effect.
pub fn transition(state: &State, event: &str) -> Result<State, String> {
    let mut next = state.clone();
    let fail = |next: &mut State, role: &'static str| if !next.failures.contains(&role) { next.failures.push(role); };
    if next.refused { return Err("Refused image cleanup evidence cannot be renewed".to_owned()); }
    match event {
        "receive-original" => next.received = true,
        "present-copied-grant" | "refuse-expired-original" => { next.refused = true; fail(&mut next, "admission"); }
        "enroll-funded-cleanup" => { if !next.received || next.enrolled { return Err("One received cleanup enrollment required".to_owned()); } next.enrolled = true; }
        "create-owned-backing" => { if !next.enrolled || next.stopped || next.owned { return Err("One accepted live image backing required before creation".to_owned()); } next.owned = true; next.physical = Physical::Inactive; }
        "submit-activation" => { if !next.owned || next.stopped { return Err("Accepted live image backing required before activation".to_owned()); } next.activation_pending = true; }
        "join-activation-child" => next.activation_pending = false,
        "submit-body-work" => { if !next.enrolled || next.stopped { return Err("Live accepted image body work required".to_owned()); } next.accepted_work += 1; }
        "join-body-work" => { if next.accepted_work < 1 { return Err("Actual accepted image work join required".to_owned()); } next.accepted_work -= 1; }
        "activation-child-fails" => fail(&mut next, "body"),
        "observe-exact-active" => next.physical = Physical::Active,
        "observe-exact-inactive" => next.physical = Physical::Inactive,
        "publish-body-progress" => { if next.stopped { return Err("Image body progress admission closed".to_owned()); } next.progress_pending = true; }
        "join-body-progress" => next.progress_pending = false,
        "reject-body-progress" => { fail(&mut next, "progress"); next.stopped = true; }
        "cancel-body" | "expire-body-cutoff" => { fail(&mut next, "body"); next.stopped = true; }
        "fail-persistent-publication" => { fail(&mut next, "handoff"); next.stopped = true; }
        "accept-persistent-handoff" => { if !next.enrolled || next.closing || next.activation_pending || next.physical != Physical::Active || next.changed { return Err("Settled exact persistent handoff required".to_owned()); } next.persistent = true; }
        "close-first" | "close-second" | "close-after-settlement" => { if !next.enrolled { return Err("Accepted image cleanup enrollment required".to_owned()); } next.stopped = true; next.closing = true; }
        "replace-backing" => { next.changed = true; fail(&mut next, "cleanup"); }
        "fail-observation" => { next.physical = Physical::Unknown; fail(&mut next, "cleanup"); }
        "fail-deactivation" | "observe-still-active" => { next.physical = Physical::Active; fail(&mut next, "cleanup"); }
        "join-deactivation-child" => next.deactivation_pending = false,
        "expire-cleanup-absolute-bound" => { next.expired = true; if next.progress_pending { fail(&mut next, "progress"); } fail(&mut next, "cleanup"); }
        "accept-unresolved-handoff" => { if !next.closing || next.accepted_work > 0 || next.activation_pending || next.progress_pending || next.deactivation_pending || next.failures.is_empty() { return Err("Settled accepted unresolved ownership transfer required".to_owned()); } next.transferred = true; }
        "fail-guard-release" => { next.guard_failed = true; fail(&mut next, "guard"); }
        "stall-body-progress" | "stall-deactivation" | "complete-deactivation" => {}
        _ => return Err("Closed image cleanup transition required".to_owned()),
    }
    let settled = !next.persistent && !next.transferred && next.accepted_work == 0 && !next.activation_pending && !next.progress_pending && !next.deactivation_pending && !next.changed && !next.expired && !next.failures.contains(&"cleanup") && next.physical == Physical::Active && next.deactivation_attempts == 0;
    if next.closing && settled { next.deactivation_attempts = 1; next.deactivation_pending = true; }
    Ok(next)
}

/// 📎️ Settlement obligations; actual authority stays in the canonical issuer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace { pub deactivation_attempts: u8, pub guard_release: &'static str, pub settlement: &'static str, pub failures: Vec<&'static str> }

/// 🧾️ Projects every failure and guard obligation without releasing physical custody.
pub fn result(state: &State) -> Trace {
    let pending = state.accepted_work > 0 || state.activation_pending || state.progress_pending || state.deactivation_pending;
    let settlement = if state.refused { "refused" } else if state.guard_failed { "unresolved" } else if state.persistent && state.closing { "persistent" } else if state.closing && !pending && !state.changed && state.physical == Physical::Inactive { "physical" } else { "unresolved" };
    let guard_release = if state.refused { "never-acquired" } else if state.guard_failed || pending { "held" } else if settlement == "persistent" { "persistent-reader-release" } else if settlement == "physical" { "after-physical-settlement" } else if state.transferred { "after-unresolved-handoff" } else { "held" };
    Trace { deactivation_attempts: state.deactivation_attempts, guard_release, settlement, failures: state.failures.clone() }
}

/// 📚️ Projects a complete language-neutral schedule; serialized evidence never becomes authority.
pub fn trace(schedule: &[&str]) -> Result<Trace, String> { schedule.iter().try_fold(state(), |current, event| transition(&current, event)).map(|state| result(&state)) }

/// 🧮️ The finite pending operation slots.
pub const fn operation_slots() -> usize { SLOTS }

/// 🚪️ How a call is admitted: `pending` counts only the table the call enters, `accepts` means room now, `waits` means a live or open caller queues for room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admission { pub accepts: bool, pub waits: bool, pub must_drain: bool }

pub fn operation_admission(pending: usize, top_open: bool, nested_live: bool) -> Result<Admission, String> {
    if pending > SLOTS { return Err("Closed finite Native operation data required".to_owned()); }
    let (live, room) = (top_open || nested_live, pending < SLOTS);
    Ok(Admission { accepts: live && room, waits: live && !room, must_drain: pending > 0 })
}

fn word<'a>(value: &'a Value, key: &str, allowed: &[&str]) -> Result<&'a str, String> { value[key].as_str().filter(|text| allowed.contains(text)).ok_or_else(|| format!("closed evidence: {key}")) }

fn flag(value: &Value, key: &str) -> Result<bool, String> { value[key].as_bool().ok_or_else(|| format!("closed evidence: {key}")) }

fn count(value: &Value, key: &str, maximum: u64) -> Result<u64, String> { value[key].as_u64().filter(|number| *number <= maximum).ok_or_else(|| format!("closed evidence: {key}")) }

fn exact(value: &Value, keys: &[&str], message: &str) -> Result<(), String> { if closed(value, keys) && value["version"] == 1 { Ok(()) } else { Err(message.to_owned()) } }

/// 🧭️ Names the next bounded cleanup command action; serialized facts never issue command custody.
pub fn action(value: &Value) -> Result<&'static str, String> {
    let refuse = "Closed cleanup command evidence required";
    exact(value, &["version", "platform", "phase", "creator", "mapping", "pending", "deactivations", "observations", "persistent"], refuse)?;
    let read = || -> Result<_, String> { Ok((word(value, "platform", &["darwin", "linux", "win32"])?, word(value, "phase", &["body", "cleanup"])?, word(value, "creator", &["none", "exact", "unknown", "changed"])?, word(value, "mapping", &["unknown", "inactive", "exact-active", "ambiguous", "changed"])?, count(value, "pending", 32)?, count(value, "deactivations", 1)?, count(value, "observations", 2)?, flag(value, "persistent")?)) };
    let (platform, phase, creator, mapping, pending, deactivations, observations, persistent) = read().map_err(|_| refuse.to_owned())?;
    Ok(if platform != "darwin" { "refuse-platform" } else if pending > 0 { "join-accepted" } else if phase == "body" { "stop-body" } else if creator == "none" { "settled-no-effects" } else if creator != "exact" { "retain-unresolved" } else if persistent { if mapping == "exact-active" && observations > 0 && deactivations == 0 { "persistent-transfer" } else { "retain-unresolved" } } else if observations == 0 { "observe" } else if deactivations == 1 && observations == 1 { "verify-inactive" } else if mapping == "inactive" { "remove-created" } else if mapping == "exact-active" && deactivations == 0 && observations == 1 { "deactivate" } else { "retain-unresolved" })
}

/// 📬️ Closed receiver transitions without issuing a physical owner or guard.
pub fn receiver(value: &Value) -> Result<&'static str, String> {
    let refuse = "Closed Native receiver evidence required";
    exact(value, &["version", "role", "guard", "mapping", "receipt", "creator", "pending", "bodyLive", "openingLive", "receiverOwnsGuard", "acknowledged", "activationAccepted", "verified"], refuse)?;
    let read = || -> Result<_, String> { Ok((word(value, "role", &["fresh", "inactive", "mounted"])?, word(value, "guard", &["none", "exclusive", "shared"])?, word(value, "mapping", &["unknown", "inactive", "active", "ambiguous"])?, word(value, "receipt", &["absent", "created", "existing", "changed"])?, word(value, "creator", &["none", "exact", "unknown"])?, count(value, "pending", 32)?, flag(value, "bodyLive")?, flag(value, "openingLive")?, flag(value, "receiverOwnsGuard")?, flag(value, "acknowledged")?, flag(value, "activationAccepted")?, flag(value, "verified")?)) };
    let (role, guard, mapping, receipt, creator, pending, body_live, opening_live, owns, acknowledged, accepted, verified) = read().map_err(|_| refuse.to_owned())?;
    let made = receipt == "created" || receipt == "existing";
    Ok(if pending > 0 { "join-accepted" } else if !opening_live { "retain-unresolved" } else if role == "mounted" { if guard == "shared" && receipt == "existing" && mapping == "active" && owns && verified { "ready" } else { "refuse" } }
    else if acknowledged { if !owns || creator != "exact" || !made || mapping != "active" { "retain-unresolved" } else if guard == "exclusive" { "transfer-to-shared" } else if guard == "none" { "acquire-shared" } else if verified { "ready" } else { "verify-receiver" } }
    else if !body_live { "cleanup-before-ack" }
    else if guard != "exclusive" || receipt == "changed" || (role == "fresh" && receipt == "existing") || (role == "inactive" && (receipt != "existing" || creator != "exact")) { "refuse" }
    else if creator == "unknown" || mapping == "ambiguous" { "retain-unresolved" }
    else if role == "fresh" && creator == "none" { if receipt == "absent" && mapping == "unknown" { "create" } else { "refuse" } }
    else if accepted && mapping == "unknown" { "observe-after-effect" } else if mapping == "unknown" { "observe-before-effect" } else if mapping == "inactive" && !accepted { "activate" }
    else if mapping == "active" && accepted { if owns && made { "acknowledge" } else if receipt == "created" { "refuse" } else { "construct-receiver" } } else { "refuse" })
}

/// 🧲️ Selects a finite preparation obligation; only real provider custody can execute it.
pub fn preparation(value: &Value) -> Result<&'static str, String> {
    let refuse = "Closed finite Native preparation evidence required";
    exact(value, &["version", "failed", "pendingCommands", "pendingOperations", "acknowledged", "bodyOpen"], refuse)?;
    let read = || -> Result<_, String> { Ok((flag(value, "failed")?, count(value, "pendingCommands", 1)?, count(value, "pendingOperations", 32)?, flag(value, "acknowledged")?, flag(value, "bodyOpen")?)) };
    let (failed, commands, operations, acknowledged, body_open) = read().map_err(|_| refuse.to_owned())?;
    Ok(if commands > 0 || operations > 0 { "drain" } else if failed { "settle-failure" } else if acknowledged && !body_open { "handoff" } else { "retain" })
}

/// ♻️ Describes complete terminal obligations; neutral evidence issues no physical retirement authority.
pub fn successful_child_retirement(value: &Value) -> Result<bool, String> {
    let keys = ["version", "known", "committed", "parentRetained", "childExclusive", "readersClosed", "requestBound", "physicalRemoved", "claimRemoved", "metadataSynced", "kernelClosed", "phase"];
    exact(value, &keys, "Closed successful child retirement evidence required")?;
    let phase = word(value, "phase", &["body", "cleanup"]).map_err(|_| "Closed successful child retirement evidence required".to_owned())?;
    let all = keys.iter().filter(|key| !matches!(**key, "version" | "phase")).map(|key| flag(value, key)).collect::<Result<Vec<_>, _>>().map_err(|_| "Closed successful child retirement evidence required".to_owned())?;
    Ok(phase == "cleanup" && all.into_iter().all(|row| row))
}

/// 🥀️ Describes the terminal obligations of a child whose directory another birth replaced: the allocation is released although nothing is removed physically.
pub fn superseded_child_retirement(value: &Value) -> Result<bool, String> {
    let keys = ["version", "known", "committed", "parentRetained", "childForeign", "claimQuarantined", "readersClosed", "requestBound", "metadataSynced", "kernelClosed", "phase"];
    exact(value, &keys, "Closed superseded child retirement evidence required")?;
    let phase = word(value, "phase", &["body", "cleanup"]).map_err(|_| "Closed superseded child retirement evidence required".to_owned())?;
    let all = keys.iter().filter(|key| !matches!(**key, "version" | "phase")).map(|key| flag(value, key)).collect::<Result<Vec<_>, _>>().map_err(|_| "Closed superseded child retirement evidence required".to_owned())?;
    Ok(phase == "cleanup" && all.into_iter().all(|row| row))
}

/// 💻️ Joins terminal close after body settlement and preserves the first failure.
pub fn with_terminal_close<T>(body: impl FnOnce() -> Result<T, String>, close: impl FnOnce() -> Result<(), String>) -> Result<T, String> {
    let first = body();
    let closed = close();
    match (first, closed) { (Err(error), _) | (Ok(_), Err(error)) => Err(error), (Ok(value), Ok(())) => Ok(value) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
