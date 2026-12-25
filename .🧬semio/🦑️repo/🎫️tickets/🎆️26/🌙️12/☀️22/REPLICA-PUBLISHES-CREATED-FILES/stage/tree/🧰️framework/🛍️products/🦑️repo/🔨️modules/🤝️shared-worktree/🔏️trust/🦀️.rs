//! 🔏️ What a reader may believe of the manifest of a shared worktree: the scope `shared-source`, the classification of failure keys, the tracker the daemon keeps and the tier a reader gives a health record. Twin of `🟦️.ts`; both play `🧪️tests/🧫️fixtures/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

use serde_json::{json, Value};

/// 🕰️ The times of the rule in milliseconds.
pub struct Policy { pub health_maximum_age: u64, pub verified_maximum_age: u64, pub drift_grace: u64, pub wait_bound: u64 }

/// 🕰️ The standard policy: health fresh for 30 s, a verification believed for 10 min, a drift younger than 30 s is no drift.
pub const POLICY: Policy = Policy { health_maximum_age: 30_000, verified_maximum_age: 600_000, drift_grace: 30_000, wait_bound: 300_000 };

/// 🔏️ The tier a reader gives the manifest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier { Unusable, Verify, Trusted }

impl Tier {
    /// 🏷️ The name of the tier in the fixtures.
    pub fn name(self) -> &'static str { match self { Tier::Unusable => "unusable", Tier::Verify => "verify", Tier::Trusted => "trusted" } }
}

/// 🏷️ Whether a failure can make the manifest wrong for the scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class { Manifest, Neutral, Wait }

/// 🔏️ The statement of the daemon about its manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trust { pub verified_ms: Option<u64>, pub lost_ms: Option<u64>, pub lost_kind: Option<String> }

impl Trust {
    /// 🧾️ The statement as the health file holds it.
    pub fn to_value(&self) -> Value { json!({"scope": "shared-source", "verifiedMs": self.verified_ms, "lostMs": self.lost_ms, "lostKind": self.lost_kind}) }
    /// 📖️ Reads the statement of a health file.
    pub fn from_value(value: &Value) -> Option<Self> {
        let number = |name: &str| value.get(name).and_then(Value::as_u64);
        Some(Self { verified_ms: number("verifiedMs"), lost_ms: number("lostMs"), lost_kind: value.get("lostKind").and_then(Value::as_str).map(str::to_owned) })
    }
}

const TICKETS: &str = ".🧬semio/🦑️repo/🎫️tickets/";
const NEUTRAL: [&str; 13] = ["attest", "skipped", "watch", "seal", "entry-boot", "skew", "scan", "compaction", "unsupported", "publish-held", "stale-put-held", "stale-base-write", "history-unreadable"];

/// 🎯️ Whether a path belongs to the scope `shared-source`: everything but the git directory, the machine cache, the ticket tree and AppleDouble litter.
pub fn source_path(path: &str) -> bool {
    let name = path.split(':').next().unwrap_or("");
    let base = &name[name.rfind('/').map_or(0, |at| at + 1)..];
    !(name == ".git" || name.starts_with(".git/") || name.starts_with(".cache/") || name.starts_with(TICKETS) || base.starts_with("._"))
}

/// 🧭️ What a path a sweep found different or missing means (twin of `driftVerdictV1`): `live`, `outside-scope`, `case-pair` or `drift`; only `drift` loses trust.
pub fn drift_verdict(path: &str, age_ms: Option<u64>, hot: bool, case_twin: bool) -> &'static str {
    if hot || age_ms.is_some_and(|age| age < POLICY.drift_grace) { return "live"; }
    if !source_path(path) { return "outside-scope"; }
    if case_twin { "case-pair" } else { "drift" }
}

fn origin_name(text: &str) -> bool {
    let bytes = text.as_bytes();
    (1..=40).contains(&bytes.len()) && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit()) && bytes.iter().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
}

/// 🏷️ Classifies a failure key (`kind:rest`): `Manifest` when it can make the manifest wrong for the scope, else `Neutral`; unknown kinds are `Manifest`.
pub fn classify_failure(key: &str) -> Class {
    let (head, rest) = key.split_once(':').unwrap_or((key, ""));
    let source = |path: &str| if source_path(path) { Class::Manifest } else { Class::Neutral };
    if head.starts_with("git-broken-") || NEUTRAL.contains(&head) { return Class::Neutral; }
    match head {
        "blocked" if rest == "publish-lag" || rest.ends_with(":store-ahead") => Class::Wait,
        "blocked" if rest.starts_with("journal:") => Class::Manifest,
        "blocked" if rest.starts_with("objects:") => Class::Neutral,
        "refused" if rest.ends_with(":ignored") => Class::Neutral,
        "blocked" | "blocked-long" | "blob-wanted" | "entry-guard" | "refused" | "unstable" => source(rest),
        "error" if rest.starts_with("git:") => Class::Neutral,
        "error" if rest.starts_with("clash:") => Class::Manifest,
        "error" => { let first = rest.split(':').next().unwrap_or(""); if !first.contains('/') && origin_name(first) { Class::Neutral } else { source(rest) } }
        _ => Class::Manifest,
    }
}

/// 🩺️ What the tier reads of a health file.
pub struct Health { pub wall_ms: u64, pub pid: u64, pub store_ok: bool, pub trust: Option<Trust> }

/// 🩺️ The tier for a health file: `Unusable` unless it is fresh, its store is ok and its process lives; then `Verify` unless a verification started after the last loss and is not older than the policy allows; else `Trusted`.
pub fn decide(health: &Health, now: u64, alive: &dyn Fn(u64) -> bool, policy: &Policy) -> Tier {
    if !(now.abs_diff(health.wall_ms) <= policy.health_maximum_age && health.store_ok && alive(health.pid)) { return Tier::Unusable; }
    let Some(trust) = &health.trust else { return Tier::Verify };
    let Some(verified) = trust.verified_ms else { return Tier::Verify };
    if trust.lost_ms.is_some_and(|lost| verified <= lost) || now.saturating_sub(verified) > policy.verified_maximum_age { return Tier::Verify; }
    Tier::Trusted
}

/// 🔏️ The sweeps that can verify.
#[derive(Clone, Copy, Debug)]
pub enum Part { File, Directory, Walk }

impl Part {
    /// 📖️ Reads the name of a sweep.
    pub fn parse(name: &str) -> Option<Self> { match name { "file" => Some(Part::File), "directory" => Some(Part::Directory), "walk" => Some(Part::Walk), _ => None } }
}

/// 🏭️ The tracker of the daemon: loses trust on a failure that can make the manifest wrong, records the sweeps that found the manifest equal to the tree.
pub struct Tracker { waits: std::collections::HashMap<String, u64>, lost: Option<(u64, String)>, file: Option<u64>, directory: Option<u64>, walk: Option<u64> }

impl Default for Tracker { fn default() -> Self { Self { waits: Default::default(), lost: None, file: None, directory: None, walk: None } } }

fn kind_of(key: &str) -> String {
    let head = key.split(':').next().unwrap_or("").to_lowercase();
    let cleaned: String = head.chars().map(|letter| if letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-' { letter } else { '-' }).collect();
    let trimmed = cleaned.trim_start_matches(|letter: char| !letter.is_ascii_lowercase());
    let kind = if trimmed.is_empty() { "failure" } else { trimmed };
    kind.chars().take(40).collect()
}

impl Tracker {
    /// 🏭️ A tracker that trusts nothing yet.
    pub fn new() -> Self { Self::default() }
    /// 📉️ Notes a failure; trust is lost when it can make the manifest wrong. Returns whether it did.
    pub fn failure(&mut self, key: &str, now: u64) -> bool {
        match classify_failure(key) {
            Class::Neutral => false,
            Class::Wait => {
                let first = *self.waits.entry(key.to_owned()).or_insert(now);
                if now.saturating_sub(first) < POLICY.wait_bound { return false; }
                self.lost = Some((now, "blocked-long".to_owned())); true
            }
            Class::Manifest => { self.lost = Some((now, kind_of(key))); true }
        }
    }
    /// ✅️ A wait that ended: its bound starts again the next time it is noted.
    pub fn resolved(&mut self, key: &str) { self.waits.remove(key); }
    /// 📉️ Loses trust for a drift the sweeps found.
    pub fn lost(&mut self, kind: &str, now: u64) { self.lost = Some((now, kind.to_owned())); }
    /// ✅️ Records a sweep that began at `started` and found the manifest equal to the tree.
    pub fn verified(&mut self, part: Part, started: u64) {
        let slot = match part { Part::File => &mut self.file, Part::Directory => &mut self.directory, Part::Walk => &mut self.walk };
        if slot.is_none_or(|before| started > before) { *slot = Some(started); }
    }
    /// 🧾️ The statement for the health file.
    pub fn record(&self) -> Trust {
        let both = match (self.file, self.directory) { (Some(file), Some(directory)) => Some(file.min(directory)), _ => None };
        let verified = match (both, self.walk) { (None, walk) => walk, (both, None) => both, (Some(both), Some(walk)) => Some(both.max(walk)) };
        Trust { verified_ms: verified, lost_ms: self.lost.as_ref().map(|(at, _)| *at), lost_kind: self.lost.as_ref().map(|(_, kind)| kind.clone()) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
