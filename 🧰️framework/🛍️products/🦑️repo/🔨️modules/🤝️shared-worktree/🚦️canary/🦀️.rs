//! 🚦️ Which machine of a fleet may switch to new code and when: the pure admission, the tracker of the canary and the refusal records of the store. Twin of `🟦️.ts`; both play `🧪️tests/🧫️fixtures/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use semio_framework_replica_journal::store::{list_origins, replace_origin_file, store_paths};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}};

/// 🕰️ The times of the admission in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits { pub fresh: u64, pub wait: u64, pub turn: u64, pub canary: u64 }

/// 🕰️ The default times: fresh 60 s, wait 2 min, one turn 5 min, canary healthy for 1 min.
pub const LIMITS: Limits = Limits { fresh: 60_000, wait: 120_000, turn: 300_000, canary: 60_000 };

/// 📡️ What the admission needs of one attestation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer { pub origin_id: String, pub group_id: String, pub code: String, pub wall_ms: u64, pub sync: bool, pub fallback: bool }

/// 🚫️ A refusal record of one origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal { pub digest: String, pub reason: String, pub wall_ms: u64 }

/// 🚫️ A refusal together with the origin that published it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalBy { pub origin_id: String, pub refusal: Refusal }

/// 📥️ Everything the pure decision reads.
#[derive(Clone, Debug)]
pub struct Input { pub digest: String, pub running: String, pub origin_id: String, pub group_id: String, pub now: u64, pub waited: u64, pub authored: bool, pub peers: Vec<Peer>, pub retired: Vec<String>, pub snapshots: Vec<String>, pub refusals: Vec<RefusalBy>, pub healthy: BTreeMap<String, u64>, pub limits: Limits }

/// 🎖️ The role that grants a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Running, Snapshot, Follower, Author, Leader }

/// ⏳️ Why a switch waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why { Refused, Canary, Turn, Mixed }

/// 🚦️ The verdict of the admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict { Ok(Role), Wait { why: Why, origin: Option<String>, seconds: u64 } }

impl Verdict {
    /// 🧾️ The verdict as the fixtures spell it.
    pub fn to_value(&self) -> Value {
        match self {
            Verdict::Ok(role) => json!({"ok": true, "role": match role { Role::Running => "running", Role::Snapshot => "snapshot", Role::Follower => "follower", Role::Author => "author", Role::Leader => "leader" }}),
            Verdict::Wait { why, origin, seconds } => json!({"ok": false, "why": match why { Why::Refused => "refused", Why::Canary => "canary", Why::Turn => "turn", Why::Mixed => "mixed" }, "origin": origin, "seconds": seconds}),
        }
    }
}

fn text(value: &Value, name: &str) -> String { value[name].as_str().unwrap_or_default().to_owned() }
fn count(value: &Value, name: &str) -> u64 { value[name].as_u64().unwrap_or(0) }
fn texts(value: &Value, name: &str) -> Vec<String> { value[name].as_array().map(|list| list.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default() }

impl Peer {
    /// 📖️ Reads a peer of the fixtures.
    pub fn from_value(value: &Value) -> Self { Self { origin_id: text(value, "originId"), group_id: text(value, "groupId"), code: text(value, "code"), wall_ms: count(value, "wallMs"), sync: value["sync"] == true, fallback: value["fallback"] == true } }
}

impl Refusal {
    /// 📖️ Reads a refusal of the fixtures.
    pub fn from_value(value: &Value) -> Self { Self { digest: text(value, "digest"), reason: text(value, "reason"), wall_ms: count(value, "wallMs") } }
}

impl Input {
    /// 📖️ Reads an input of the fixtures.
    pub fn from_value(value: &Value) -> Self {
        let limits = &value["limits"];
        Self {
            digest: text(value, "digest"), running: text(value, "running"), origin_id: text(value, "originId"), group_id: text(value, "groupId"), now: count(value, "now"), waited: count(value, "waitedMs"), authored: value["authored"] == true,
            peers: value["peers"].as_array().map(|list| list.iter().map(Peer::from_value).collect()).unwrap_or_default(), retired: texts(value, "retired"), snapshots: texts(value, "snapshots"),
            refusals: value["refusals"].as_array().map(|list| list.iter().map(|item| RefusalBy { origin_id: text(item, "originId"), refusal: Refusal::from_value(item) }).collect()).unwrap_or_default(),
            healthy: value["healthy"].as_object().map(|map| map.iter().map(|(origin, age)| (origin.clone(), age.as_u64().unwrap_or(0))).collect()).unwrap_or_default(),
            limits: Limits { fresh: count(limits, "freshMs"), wait: count(limits, "waitMs"), turn: count(limits, "turnMs"), canary: count(limits, "canaryMs") },
        }
    }
}

fn seconds(milliseconds: u64) -> u64 { milliseconds.div_ceil(1000) }

fn fresh_peer(peer: &Peer, input: &Input, retired: &BTreeSet<&str>) -> bool { peer.group_id == input.group_id && !retired.contains(peer.origin_id.as_str()) && peer.sync && !peer.fallback && input.now.abs_diff(peer.wall_ms) <= input.limits.fresh }

/// 🎖️ The candidates in turn order: this origin and every other fresh, syncing origin of the group that runs no fallback and is not retired, the group server (`<group>-server`) first, the rest bytewise by id.
pub fn candidates(input: &Input) -> Vec<String> {
    let retired: BTreeSet<&str> = input.retired.iter().map(String::as_str).collect();
    let mut found: BTreeSet<String> = BTreeSet::from([input.origin_id.clone()]);
    for peer in &input.peers { if peer.origin_id != input.origin_id && fresh_peer(peer, input, &retired) { found.insert(peer.origin_id.clone()); } }
    let server = format!("{}-server", input.group_id);
    let rest: Vec<String> = found.iter().filter(|origin| **origin != server).cloned().collect();
    if found.contains(&server) { std::iter::once(server).chain(rest).collect() } else { rest }
}

const PATTERNS: [&str; 6] = ["the watchdog of the daemon fell silent", "the event loop was blocked for", "the daemon was not ready after", "the readiness side", "did not stop within", "the watchdog ended this code while it was new"];

/// 🌫️ Tells whether a start failure says something about the load of the machine and not about the code.
pub fn transient_start(reason: &str) -> bool { PATTERNS.iter().any(|pattern| reason.contains(pattern)) }

/// 🔢️ How many times in a row a transient refusal was published for its digest; 0 for a refusal that stays.
pub fn transient_count(reason: &str) -> u64 {
    let Some(body) = reason.strip_suffix(']') else { return 0 };
    let Some(at) = body.rfind(" [transient ") else { return 0 };
    let digits = &body[at + " [transient ".len()..];
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) { return 0; }
    digits.parse().unwrap_or(0)
}

/// ⏳️ The back-off of a transient refusal: five minutes, doubled with every further failure, at most half an hour.
pub fn transient_backoff(count: u64) -> u64 { 1_800_000u64.min(300_000u64.saturating_mul(1u64.checked_shl(count.saturating_sub(1).min(63) as u32).unwrap_or(u64::MAX))) }

/// 🕰️ Tells whether a transient refusal has served its back-off.
pub fn transient_expired(refusal: &Refusal, now: u64) -> bool { let count = transient_count(&refusal.reason); count > 0 && i128::from(now) - i128::from(refusal.wall_ms) >= i128::from(transient_backoff(count)) }

/// 🚦️ Decides whether this origin may switch to the code on disk. Deterministic and free of I/O, so that every origin that reads the same store reaches the same order.
pub fn decide(input: &Input) -> Verdict {
    if input.digest == input.running { return Verdict::Ok(Role::Running); }
    let mut refusals: Vec<&RefusalBy> = input.refusals.iter().filter(|item| item.refusal.digest == input.digest && !transient_expired(&item.refusal, input.now)).collect();
    refusals.sort_by(|left, right| left.refusal.wall_ms.cmp(&right.refusal.wall_ms).then_with(|| left.origin_id.as_bytes().cmp(right.origin_id.as_bytes())));
    if let Some(first) = refusals.first() { return Verdict::Wait { why: Why::Refused, origin: Some(first.origin_id.clone()), seconds: 0 }; }
    if input.snapshots.contains(&input.digest) { return Verdict::Ok(Role::Snapshot); }
    let retired: BTreeSet<&str> = input.retired.iter().map(String::as_str).collect();
    let mut runners: Vec<&str> = input.peers.iter().filter(|peer| peer.origin_id != input.origin_id && peer.code == input.digest && fresh_peer(peer, input, &retired)).map(|peer| peer.origin_id.as_str()).collect();
    runners.sort();
    if let Some(first) = runners.first() {
        let age = |origin: &str| input.healthy.get(origin).copied().unwrap_or(0);
        let mut best = *first;
        for origin in &runners { if age(origin) > age(best) { best = origin; } }
        let age = age(best);
        return if age >= input.limits.canary { Verdict::Ok(Role::Follower) } else { Verdict::Wait { why: Why::Canary, origin: Some(best.to_owned()), seconds: seconds(input.limits.canary - age) } };
    }
    if input.authored { return Verdict::Ok(Role::Author); }
    let order = candidates(input);
    let rank = order.iter().position(|origin| *origin == input.origin_id).unwrap_or(0) as u64;
    let due = input.limits.wait + rank * input.limits.turn;
    if input.waited >= due { return Verdict::Ok(Role::Leader); }
    if input.waited < input.limits.wait { return Verdict::Wait { why: Why::Mixed, origin: order.first().cloned(), seconds: seconds(input.limits.wait - input.waited) }; }
    Verdict::Wait { why: Why::Turn, origin: order.get(rank.saturating_sub(1) as usize).cloned(), seconds: seconds(due - input.waited) }
}

/// 📖️ The words of a waiting verdict, English and German in one line (`English / Deutsch`).
pub fn reason(why: Why, origin: Option<&str>, wait: u64) -> String {
    let origin = origin.unwrap_or("-");
    match why {
        Why::Refused => format!("the code was refused by {origin} / der Code wurde von {origin} abgelehnt"),
        Why::Canary => format!("{origin} runs this code and has to stay healthy for {wait} s more / {origin} führt diesen Code aus und muss noch {wait} s gesund bleiben"),
        Why::Mixed => format!("no origin runs this code yet and it was not all written on this machine; {origin} goes first in {wait} s / noch kein Ursprung führt diesen Code aus und er wurde nicht ganz auf diesem Rechner geschrieben; {origin} geht in {wait} s zuerst"),
        Why::Turn => format!("no origin runs this code yet; {origin} goes before this machine, which is next in {wait} s / noch kein Ursprung führt diesen Code aus; {origin} geht vor diesem Rechner, der in {wait} s an der Reihe ist"),
    }
}

/// 👁️ Follows how long each other origin has been healthy on one digest.
pub struct Tracker { fresh: u64, current: String, seen: BTreeMap<String, (u64, u64)> }

impl Tracker {
    /// 🏭️ Creates a tracker with the freshness window `fresh`.
    pub fn new(fresh: u64) -> Self { Self { fresh, current: String::new(), seen: BTreeMap::new() } }
    /// 👁️ Reads the peers at `now`: the time starts at the first reading and is kept while readings follow each other within the window; a gap, another digest or an unhealthy reading starts it again.
    pub fn observe(&mut self, digest: &str, origin_id: &str, peers: &[Peer], now: u64) -> BTreeMap<String, u64> {
        if digest != self.current { self.seen.clear(); self.current = digest.to_owned(); }
        let healthy: BTreeSet<&str> = peers.iter().filter(|peer| peer.origin_id != origin_id && peer.code == digest && peer.sync && !peer.fallback && now.abs_diff(peer.wall_ms) <= self.fresh).map(|peer| peer.origin_id.as_str()).collect();
        self.seen.retain(|origin, _| healthy.contains(origin.as_str()));
        let mut ages = BTreeMap::new();
        for origin in healthy {
            let since = match self.seen.get(origin) { Some((since, last)) if now.saturating_sub(*last) <= self.fresh => *since, _ => now };
            self.seen.insert(origin.to_owned(), (since, now));
            ages.insert(origin.to_owned(), now - since);
        }
        ages
    }
}

/// 📍️ The path of the refusal record of an origin in the store.
pub fn refusals_path(store: &Path, origin: &str) -> PathBuf { store_paths(store).origins.join(origin).join("refused.json") }

fn closed_refusal(value: &Value) -> Option<Refusal> {
    let object = value.as_object()?;
    if object.len() != 3 { return None; }
    let digest = object.get("digest")?.as_str()?;
    let reason = object.get("reason")?.as_str()?;
    let wall = object.get("wallMs")?.as_u64().filter(|wall| *wall <= 9_007_199_254_740_991)?;
    let units = reason.encode_utf16().count();
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) || units == 0 || units > 512 { return None; }
    Some(Refusal { digest: digest.to_owned(), reason: reason.to_owned(), wall_ms: wall })
}

/// 👀️ Reads the refusal record of one origin; `None` when there is none, it is torn or it is not closed.
pub fn read_refusals_of(store: &Path, origin: &str) -> Option<Vec<Refusal>> {
    let value: Value = serde_json::from_str(&fs::read_to_string(refusals_path(store, origin)).ok()?).ok()?;
    let object = value.as_object()?;
    if object.len() != 3 || object.get("version")? != 1 || object.get("originId")?.as_str()? != origin { return None; }
    let list = object.get("refused")?.as_array()?;
    if list.len() > 64 { return None; }
    list.iter().map(closed_refusal).collect()
}

/// 📚️ Reads the refusals of all origins of a store.
pub fn read_refusals(store: &Path) -> Vec<RefusalBy> {
    list_origins(store).unwrap_or_default().into_iter().flat_map(|origin| read_refusals_of(store, &origin).unwrap_or_default().into_iter().map(move |refusal| RefusalBy { origin_id: origin.clone(), refusal })).collect()
}

fn write_refusals(store: &Path, origin: &str, refused: &[Refusal]) -> Result<(), semio_framework_replica_journal::Error> {
    let list: Vec<Value> = refused.iter().map(|item| json!({"digest": item.digest, "reason": item.reason, "wallMs": item.wall_ms})).collect();
    replace_origin_file(store, origin, "refused.json", &json!({"version": 1, "originId": origin, "refused": list}).to_string())
}

fn clip(text: &str, units: usize) -> String { let mut out = String::new(); let mut used = 0; for letter in text.chars() { used += letter.len_utf16(); if used > units { break; } out.push(letter); } out }

/// 🚫️ Publishes that this origin refuses a code digest (the own record only): every origin that reads the store then waits for a different code. Idempotent; keeps the newest 64; `true` when a record was written.
pub fn publish_refusal(store: &Path, origin: &str, digest: &str, why: &str, now: u64) -> Result<bool, semio_framework_replica_journal::Error> {
    let before = read_refusals_of(store, origin).unwrap_or_default();
    let existing = before.iter().find(|item| item.digest == digest);
    let transient = transient_start(why);
    if let Some(existing) = existing { if !transient || transient_count(&existing.reason) == 0 || !transient_expired(existing, now) { return Ok(false); } }
    let count = if transient { existing.map_or(0, |item| transient_count(&item.reason)) + 1 } else { 0 };
    let reason = if transient { format!("{} [transient {count}]", clip(why, 480)) } else { clip(why, 512) };
    let reason = if reason.is_empty() { "refused".to_owned() } else { reason };
    let mut refused: Vec<Refusal> = before.into_iter().filter(|item| item.digest != digest).collect();
    refused.push(Refusal { digest: digest.to_owned(), reason, wall_ms: now });
    let skip = refused.len().saturating_sub(64);
    write_refusals(store, origin, &refused[skip..])?;
    Ok(true)
}

/// ↩️ Withdraws a refusal this origin published once the digest has proven itself. Returns whether a record was removed.
pub fn withdraw_refusal(store: &Path, origin: &str, digest: &str) -> Result<bool, semio_framework_replica_journal::Error> {
    let before = read_refusals_of(store, origin).unwrap_or_default();
    let refused: Vec<Refusal> = before.iter().filter(|item| item.digest != digest).cloned().collect();
    if refused.len() == before.len() { return Ok(false); }
    write_refusals(store, origin, &refused)?;
    Ok(true)
}

/// 🔎️ The start of the reason of a fallback because the worktree code did not start.
pub const FAILED_START_PREFIX: &str = "the worktree code does not start";

/// 🪂️ Tells whether a fallback reason means that the code of the worktree failed to start.
pub fn blames_start(reason: &str) -> bool { reason.starts_with(FAILED_START_PREFIX) }

/// 🧪️ Tells whether a failed self-check blames the code.
pub fn blames_check(reason: &str) -> bool { !["self-check timed out", "self-check cancelled", "self-check could not start"].iter().any(|prefix| reason.starts_with(prefix)) && !incomplete_check(reason) }

/// 🧩️ Whether a failed self-check says only that the candidate tree is incomplete (a module or file an importer names is not there yet, or it cannot read events that newer code wrote): not blamed, retried. Twin of `incompleteCheckV1`.
pub fn incomplete_check(reason: &str) -> bool {
    let Some(rest) = reason.strip_prefix("self-check exited with ") else { return false };
    let Some((code, text)) = rest.split_once(": ") else { return false };
    !code.is_empty() && code.bytes().all(|byte| byte.is_ascii_digit()) && ["Cannot find module", "Cannot find package", "Cannot resolve", "ENOENT", "No such file or directory", "the daemon does not boot: Closed fleet event"].iter().any(|needle| text.contains(needle)) || (text.contains("the daemon does not boot: Fleet segment") && text.contains("unsupported event version"))
}

/// 🕰️ The window in which a watchdog end blames the new code: three minutes after its first run.
pub const WATCHDOG_WINDOW: u64 = 180_000;

/// 🧾️ How long a daemon must have run a digest before it withdraws its own refusal of that digest: ten minutes.
pub const REFUSAL_PROOF: u64 = 600_000;

/// 🐕️ Tells whether the watchdog ended an earlier daemon of the code that runs now while that code was new, and `judged`.
pub fn blames_watchdog(first_run: Option<u64>, ended: Option<u64>, window: u64, judged: bool) -> bool {
    judged && matches!((first_run, ended), (Some(first), Some(end)) if end >= first && end - first <= window)
}

/// 🧑‍⚖️ Tells whether the boot stage that ended a daemon is the supervisor of the code that runs: only an equal sha256 blames the code.
pub fn judged_by(recorded: Option<&str>, supervisor: Option<&[u8]>) -> bool { matches!((recorded, supervisor), (Some(recorded), Some(bytes)) if sha256_hex(bytes) == recorded) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
mod incomplete_tests {
    use super::{blames_check, incomplete_check};

    #[test]
    fn a_missing_module_of_a_half_applied_tree_is_incomplete_and_not_blamed() {
        let published = "self-check exited with 1: Cannot find module '../🧯️delete-breaker/🗑️ledger/🟦️.ts' imported from /Users/ueli/Documents/semio/replica/⌨️command/🟦️.ts";
        assert!(incomplete_check(published) && !blames_check(published));
        let fault = "self-check exited with 1: 🔁️replica/🏃️daemon/🛟️supervise/📖️texts/🔣️.json: languages must be a non-empty list of names";
        assert!(!incomplete_check(fault) && blames_check(fault));
        assert!(!blames_check("self-check timed out after 60 s"));
        let older = "self-check exited with 1: the daemon does not boot: Closed fleet event required:  must match exactly one oneOf branch";
        assert!(incomplete_check(older) && !blames_check(older));
        assert!(blames_check("self-check exited with 1: the daemon does not boot: port already in use"));
    }
}
