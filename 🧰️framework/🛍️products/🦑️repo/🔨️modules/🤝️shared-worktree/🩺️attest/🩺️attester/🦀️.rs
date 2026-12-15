//! 🩺️ The attester of a daemon: states what the machine runs and agrees on (code digest, manifest, cursors, git state, checkpoints, latency), watches the code on disk and decides, step by step, when the machine may restart on new code. Twin of `createAttesterV1` of `../🟦️.ts` without the working-tree view and the git guards, which the git module of the daemon will feed through the same ports.
//! @see ../🟦️.ts

use crate::{gap::{cut_to_value, same_cut, Cursor, Cut}, record::write_attestation};
use semio_framework_hash::Sha256;
use serde_json::{json, Value};
use std::path::PathBuf;

/// 🧾️ The newest `limit` entries of a HEAD reflog without identity (`<old12> <new12> <unix time> <message>`, newest last); a line that cannot be read is skipped (schema `ReflogCase`).
pub fn reflog_entries(text: &str, limit: usize) -> Vec<String> {
    let hex = |field: &str| (40..=64).contains(&field.len()) && field.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    let mut entries: Vec<String> = text.lines().filter_map(|line| {
        let (head, message) = line.split_once('\t').unwrap_or((line, ""));
        let fields: Vec<&str> = head.split(' ').collect();
        let stamp = if fields.len() >= 5 { fields[fields.len() - 2] } else { return None };
        if !hex(fields[0]) || !hex(fields[1]) || stamp.is_empty() || !stamp.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        Some(format!("{} {} {stamp} {message}", &fields[0][..12], &fields[1][..12]).chars().take(240).collect())
    }).collect();
    let skip = entries.len().saturating_sub(limit);
    entries.drain(..skip);
    entries
}

/// 📸️ What the replica states at one tick.
#[derive(Clone, Debug)]
pub struct Snapshot { pub sync: bool, pub files: u64, pub expected: Option<u64>, pub unappliable: Option<serde_json::Value>, pub manifest_rows: Option<u64>, pub manifest_digest: Option<String>, pub manifest_finding: Option<String>, pub manifest_explained: Option<serde_json::Value>, pub manifest_judged: Option<serde_json::Value>, pub publish_ground: Option<String>, pub manifest_basis: Option<String>, pub manifest_heads: Option<String>, pub queue_blobs: Vec<String>, pub manifest: String, pub cursors: Cut, pub incoming: u64, pub hlc: String, pub buckets: Option<String>, pub busy: bool }

/// 🌿️ What the git module observed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitFacts { pub present: bool, pub head: Option<String>, pub commit: Option<String>, pub index_tree: Option<String>, pub observation: Option<String> }

impl GitFacts {
    fn unavailable(&self) -> bool { self.observation.is_some() || self.present && self.index_tree.is_none() }
}

/// 🧪️ The answer of the self-check of new code.
pub enum Check { Passed, Failed { reason: String, again: bool } }

/// 🚦️ What a tick did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick { Idle, Written, Restart }

/// 🔌️ What the attester needs from the machine.
pub trait Ports {
    /// 🕰️ The wall clock in milliseconds.
    fn now(&self) -> u64;
    /// 🧬️ The digest of the code on disk, `None` while it cannot be read.
    fn code(&mut self) -> Option<String>;
    /// 📡️ Whether the store answers.
    fn reachable(&mut self) -> bool;
    /// 🚦️ Whether this origin may switch to the code with this digest.
    fn admit(&mut self, digest: &str) -> Result<(), String>;
    /// 🧪️ Checks that the new code starts.
    fn check(&mut self, _digest: &str) -> Check { Check::Passed }
    /// 🚫️ Says that the digest was refused.
    fn refused(&mut self, _digest: &str, _reason: &str) {}
    /// 🚧️ The top faults of the daemon (`kind`, `count`, `sinceMs`, `lastMs`, `en`, `de`), the worst first; the attester states at most five.
    fn faults(&self) -> Vec<Value> { Vec::new() }
    /// 🌿️ The git state, `None` while it is not observed.
    fn git(&mut self) -> Option<GitFacts> { None }
    /// 📉️ The failures of the health record: kind, count, last millisecond.
    fn failures(&self) -> Vec<(String, u64, u64)> { Vec::new() }
    /// ⏱️ The latency report of the schema `Latency`.
    fn latency(&self) -> Value { crate::record::silent_latency() }
    /// 🐤️ The state of the event source (`unknown`, `live` or `dead`), `None` while no probe runs.
    fn event_source(&self) -> Option<Value> { None }
    /// 🧾️ What the local Git says about who writes into the worktree (schema `LocalGit`), `None` while it is not observed.
    fn local_git(&self) -> Option<Value> { None }
    /// 🚪️ The publish level of this code (schema `PublishFloorPolicy`), `None` while the host does not attest one.
    fn publish_code(&self) -> Option<u64> { None }
    /// 🧲️ Whether the replica is busy (incoming queue or an apply batch in flight).
    fn busy(&self) -> bool { false }
    /// ✋️ The paths with a named but unpublished change.
    fn unsettled(&self) -> Vec<String> { Vec::new() }
}

/// ⏳️ Whether a due reload waits for the sweep in progress: until the sweep ends or the reload has been due for `limit` milliseconds; twin of `sweepDeferredV1`.
pub fn sweep_deferred(sweeping: bool, due_for: u64, limit: u64) -> bool { sweeping && due_for < limit }

/// ⚙️ How an attester is wired.
#[derive(Clone, Debug)]
pub struct Options { pub store: PathBuf, pub origin: String, pub group: String, pub platform: String, pub heartbeat: u64, pub stable: u64, pub defer_limit: Option<u64>, pub jitter_span: u64, pub minimum_uptime: u64, pub busy_cap: u64, pub return_after: u64, pub retry: u64, pub fallback: Option<Value>, pub snapshot: Option<String> }

impl Options {
    /// ⚙️ The default times of the TypeScript twin: heartbeat 5 s, stable 5 s, jitter span 60 s, uptime 30 s, busy cap 5 min, return 5 min, retry 5 min.
    pub fn new(store: PathBuf, origin: &str, group: &str, platform: &str) -> Self { Self { store, origin: origin.to_owned(), group: group.to_owned(), platform: platform.to_owned(), heartbeat: 5000, stable: 5000, defer_limit: None, jitter_span: 60_000, minimum_uptime: 30_000, busy_cap: 300_000, return_after: 300_000, retry: 300_000, fallback: None, snapshot: None } }
}

/// 🎲️ The deterministic restart delay of one origin for one code digest in `[0, span)` milliseconds.
pub fn restart_jitter(origin: &str, digest: &str, span: u64) -> u64 {
    if span == 0 { return 0; }
    let mut hash = Sha256::new();
    hash.update(format!("{origin}\0{digest}").as_bytes());
    let bytes = hash.finalize();
    u64::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])) % span
}

/// ⏳️ Whether a refused self-check says only that the machine was too slow or could not start the check.
pub fn retryable_check(reason: &str) -> bool { reason.starts_with("self-check timed out") || reason.starts_with("self-check could not start") || incomplete_check(reason) }

/// 🧩️ Whether a failed self-check says only that the candidate tree is incomplete or older than the journal; the one definition lives in the canary.
/// @see ../../🚦️canary/🦀️.rs
pub use semio_framework_canary::incomplete_check;

struct Adopt { digest: String, since: u64, first: u64 }
struct Admission { digest: String, ok: bool, reason: String, at: u64 }
struct Verdict { digest: String, ok: bool, reason: String, retry_at: Option<u64> }
struct Pending { before: Cut, wall: u64, head: Option<String>, index_tree: Option<String> }

/// 🩺️ The attester.
pub struct Attester<P: Ports> {
    ports: P, options: Options, started: String, boot_at: u64, reported: bool, adopt: Option<Adopt>, admission: Option<Admission>, verdict: Option<Verdict>, signature: String, wrote: Option<u64>, refusal: Option<String>,
    git_at: Option<u64>, git_state: Option<GitFacts>, code_at: Option<u64>, hold_git_since: Option<u64>, manifest_checkpoint: Option<Value>, git_checkpoint: Option<Value>, git_pending: Option<Pending>, last_cut: Option<Cut>,
}

impl<P: Ports> Attester<P> {
    /// 🏭️ Creates an attester.
    pub fn new(ports: P, options: Options) -> Self {
        Self { ports, options, started: String::new(), boot_at: 0, reported: false, adopt: None, admission: None, verdict: None, signature: String::new(), wrote: None, refusal: None, git_at: None, git_state: None, code_at: None, hold_git_since: None, manifest_checkpoint: None, git_checkpoint: None, git_pending: None, last_cut: None }
    }

    /// 🔌️ The ports.
    pub fn ports(&mut self) -> &mut P { &mut self.ports }

    /// 🧬️ The digest of the code that runs.
    pub fn running(&self) -> &str { &self.started }

    /// ⏳️ What the attestation shows as pending: the refused code or the code that waits for its admission.
    pub fn pending(&self) -> Option<(String, String)> {
        if let Some(verdict) = self.verdict.as_ref().filter(|verdict| !verdict.ok) { return Some((verdict.digest.clone(), verdict.reason.clone())); }
        let (adopt, admission) = (self.adopt.as_ref()?, self.admission.as_ref()?);
        (admission.digest == adopt.digest && !admission.ok).then(|| (admission.digest.clone(), format!("waiting: {}", admission.reason)))
    }

    /// 🏁️ Records the digest of the code that runs and asks for the git state; `false` when the code cannot be read.
    pub fn start(&mut self) -> bool {
        let Some(digest) = self.ports.code() else { return false };
        self.started = digest;
        self.boot_at = self.ports.now();
        self.ask_git();
        true
    }

    /// 🚨️ Why the last full attestation was refused by its schema, `None` while it is accepted: the plain record stands in for it, so the machine is seen whatever one optional field says.
    pub fn refusal(&self) -> Option<&str> { self.refusal.as_deref() }

    /// 🪶️ The plain attestation: only what the schema requires and no optional field, `sync` false and the failure `attest-refused`, so a machine whose full record is refused (for whatever reason of its state) is never invisible to the fleet.
    fn plain(&self, snapshot: &Snapshot, now: u64) -> Value {
        let mut failures: Vec<Value> = self.ports.failures().iter().take(7).map(|(kind, count, last)| json!({"kind": kind, "count": count, "lastMs": last})).collect();
        failures.push(json!({"kind": "attest-refused", "count": 1, "lastMs": now}));
        json!({"version": 1, "originId": self.options.origin, "groupId": self.options.group, "platform": self.options.platform, "wallMs": now, "hlc": snapshot.hlc, "sync": false, "code": self.started, "daemonDigest": self.started, "capabilities": ["snapshot-resume", "journal-gap-jump"], "cursors": cut_to_value(&snapshot.cursors), "files": snapshot.files, "manifest": snapshot.manifest,
            "head": null, "indexTree": null, "view": null, "guards": null, "latency": crate::record::silent_latency(), "queue": {"incoming": snapshot.incoming}, "failures": failures})
    }

    fn ask_git(&mut self) {
        let at = self.ports.now();
        self.git_at = Some(at);
        let before = self.last_cut.clone();
        let Some(state) = self.ports.git() else { return };
        let unavailable = state.unavailable();
        if unavailable { self.git_checkpoint = None; }
        self.git_pending = match before { Some(before) if !unavailable => Some(Pending { before, wall: at, head: state.present.then(|| state.commit.clone()).flatten(), index_tree: state.present.then(|| state.index_tree.clone()).flatten() }), _ => None };
        self.git_state = Some(state);
    }

    fn refuse(&mut self, digest: &str, reason: &str) {
        if self.adopt.as_ref().is_none_or(|adopt| adopt.digest != digest) { return; }
        self.verdict = Some(Verdict { digest: digest.to_owned(), ok: false, reason: reason.to_owned(), retry_at: retryable_check(reason).then(|| self.ports.now() + self.options.retry) });
        self.ports.refused(digest, reason);
    }

    /// ⏱️ One step: watches the code on disk, takes the checkpoints and writes the attestation when a value changed (at most once per spacing) or the heartbeat is due.
    pub fn tick(&mut self, snapshot: &Snapshot) -> Tick {
        let hold = self.ports.unsettled();
        let now = self.ports.now();
        let named = hold.iter().any(|path| path == ".git/index" || crate::gap::git_path(path));
        if !named { self.hold_git_since = None; } else if self.hold_git_since.is_none() { self.hold_git_since = Some(now); }
        let hold_git = named && now - self.hold_git_since.unwrap_or(now) < 30_000;
        let spanned = snapshot.buckets.is_some();
        let shot: Option<Cut> = spanned.then(|| snapshot.cursors.clone());
        let eligible = shot.is_some() && snapshot.sync && snapshot.incoming == 0 && !snapshot.busy;
        if eligible {
            let shot = shot.clone().unwrap();
            self.manifest_checkpoint = Some(json!({"cursors": cut_to_value(&shot), "wallMs": now, "files": snapshot.files, "manifest": snapshot.manifest, "buckets": snapshot.buckets}));
            self.last_cut = Some(shot);
        }
        if let (Some(shot), Some(pending)) = (&shot, self.git_pending.take()) {
            if !hold_git {
                let mut checkpoint = json!({"cursors": cut_to_value(&pending.before), "wallMs": pending.wall, "head": pending.head, "indexTree": pending.index_tree});
                if !same_cut(&pending.before, shot) { checkpoint["until"] = cut_to_value(shot); }
                self.git_checkpoint = Some(checkpoint);
            }
        }
        if self.code_at.is_none_or(|at| now.saturating_sub(at) >= self.options.heartbeat) {
            self.code_at = Some(now);
            if let Some(digest) = self.ports.code() {
                if digest == self.started && self.options.fallback.is_none() { self.adopt = None; self.verdict = None; self.admission = None; }
                else if self.adopt.as_ref().is_none_or(|adopt| adopt.digest != digest) {
                    let first = self.adopt.as_ref().map_or(now, |adopt| adopt.first);
                    self.adopt = Some(Adopt { digest, since: now, first });
                    self.verdict = None;
                    self.admission = None;
                }
            }
        }
        let quiet_at = self.adopt.as_ref().map_or(u64::MAX, |adopt| (adopt.since + self.options.stable).min(self.options.defer_limit.map_or(u64::MAX, |limit| adopt.first.saturating_add(limit))));
        if self.adopt.is_some() && now >= quiet_at {
            let digest = self.adopt.as_ref().unwrap().digest.clone();
            if self.verdict.as_ref().is_some_and(|verdict| !verdict.ok && verdict.digest == digest && verdict.retry_at.is_some_and(|at| now >= at)) { self.verdict = None; }
            if self.verdict.is_none() && self.admission.as_ref().is_none_or(|admission| admission.digest != digest || (!admission.ok && now.saturating_sub(admission.at) >= self.options.heartbeat)) {
                let answer = self.ports.admit(&digest);
                self.admission = Some(Admission { digest: digest.clone(), ok: answer.is_ok(), reason: answer.err().unwrap_or_default(), at: self.ports.now() });
            }
            if self.verdict.is_none() && self.admission.as_ref().is_some_and(|admission| admission.digest == digest && admission.ok) {
                match self.ports.check(&digest) { Check::Passed => self.verdict = Some(Verdict { digest: digest.clone(), ok: true, reason: String::new(), retry_at: None }), Check::Failed { reason, again } => if !again { self.refuse(&digest, &reason); } }
            }
            if self.verdict.as_ref().is_some_and(|verdict| verdict.ok && verdict.digest == digest) {
                let at = quiet_at + restart_jitter(&self.options.origin, &digest, self.options.jitter_span);
                let uptime = self.options.minimum_uptime.max(if digest == self.started { self.options.return_after } else { 0 });
                if now >= at && now.saturating_sub(self.boot_at) >= uptime && (!self.ports.busy() || now.saturating_sub(at) >= self.options.busy_cap) { return Tick::Restart; }
            }
        }
        let unavailable = self.git_state.as_ref().is_some_and(GitFacts::unavailable);
        let spacing = self.options.heartbeat.min(1000);
        if self.git_at.is_none_or(|at| now.saturating_sub(at) >= self.options.heartbeat || (!unavailable && spanned && self.git_checkpoint.is_none() && self.git_pending.is_none() && now.saturating_sub(at) >= spacing)) { self.ask_git(); }
        let checkpoints = (spanned && self.git_state.is_some()).then(|| {
            let mut found = serde_json::Map::new();
            if let Some(manifest) = &self.manifest_checkpoint { found.insert("manifest".into(), manifest.clone()); }
            if let Some(git) = &self.git_checkpoint { found.insert("git".into(), git.clone()); }
            found
        });
        let pending = self.pending().map(|(code, reason)| json!({"code": code, "ok": false, "reason": crate::text::clip(&reason, 512)}));
        let faults: Vec<Value> = self.ports.faults().iter().take(5).map(|fault| json!({"kind": fault["kind"], "count": fault["count"], "sinceMs": fault["sinceMs"], "lastMs": fault["lastMs"], "en": fault["en"], "de": fault["de"]})).collect();
        let failures: Vec<Value> = self.ports.failures().iter().take(8).map(|(kind, count, last)| json!({"kind": kind, "count": count, "lastMs": last})).collect();
        let git = self.git_state.as_ref();
        let next = json!([self.options.fallback, snapshot.sync, snapshot.files, snapshot.manifest, cut_to_value(&snapshot.cursors), snapshot.incoming, snapshot.queue_blobs, self.started, pending, failures, faults, git.map(|state| &state.commit), git.map(|state| &state.index_tree), git.map(|state| &state.head), checkpoints.as_ref().map(|found| found.get("manifest").map(|item| json!([item["cursors"], item["manifest"]]))), checkpoints.as_ref().map(|found| found.get("git"))]).to_string();
        let due = self.wrote.is_none_or(|at| now.saturating_sub(at) >= self.options.heartbeat || (next != self.signature && now.saturating_sub(at) >= spacing));
        if !due || self.started.is_empty() || (self.git_state.is_none() && now.saturating_sub(self.boot_at) < self.options.heartbeat) { return Tick::Idle; }
        if !self.ports.reachable() { return Tick::Idle; }
        let failed = git.is_none_or(GitFacts::unavailable);
        let head = git.filter(|state| state.present).and_then(|state| state.commit.as_ref().map(|commit| json!({"ref": state.head.clone().unwrap_or_else(|| "HEAD".into()), "commit": commit})));
        let index_tree = git.filter(|state| state.present && !failed).and_then(|state| state.index_tree.clone());
        let mut record = json!({"version": 1, "originId": self.options.origin, "groupId": self.options.group, "platform": self.options.platform, "wallMs": now, "hlc": snapshot.hlc, "sync": snapshot.sync, "code": self.started, "daemonDigest": self.started, "capabilities": ["snapshot-resume", "journal-gap-jump"], "cursors": cut_to_value(&snapshot.cursors), "files": snapshot.files, "manifest": snapshot.manifest,
            "head": head, "indexTree": index_tree, "view": null, "guards": null, "latency": self.ports.latency(), "queue": {"incoming": snapshot.incoming}});
        if !snapshot.queue_blobs.is_empty() { record["queue"]["blobs"] = json!(snapshot.queue_blobs); }
        if let Some(expected) = snapshot.expected { record["expected"] = json!(expected); }
        if let Some(unappliable) = &snapshot.unappliable { record["unappliable"] = unappliable.clone(); }
        if let (Some(rows), Some(digest)) = (snapshot.manifest_rows, &snapshot.manifest_digest) { record["manifestRows"] = json!(rows); record["manifestDigest"] = json!(digest); }
        if let Some(explained) = snapshot.manifest_explained.as_ref().filter(|value| value.as_object().is_some_and(|map| !map.is_empty())) { record["manifestExplained"] = explained.clone(); }
        if let Some(judged) = &snapshot.manifest_judged { record["manifestJudged"] = judged.clone(); }
        if let Some(ground) = &snapshot.publish_ground { record["publishGround"] = json!(ground); }
        if let Some(heads) = &snapshot.manifest_heads { record["manifestHeads"] = json!(heads); }
        if let Some(basis) = &snapshot.manifest_basis { record["manifestBasis"] = json!(basis); }
        if let Some(finding) = &snapshot.manifest_finding { record["manifestFinding"] = json!(finding); }
        if let Some(mut found) = checkpoints { if failed { found.remove("git"); } record["checkpoints"] = Value::Object(found); }
        if let Some(source) = self.ports.event_source() { record["eventSource"] = source; }
        if let Some(local) = self.ports.local_git() { record["localGit"] = local; }
        if let Some(level) = self.ports.publish_code() { record["publishCode"] = json!(level); }
        if let Some(pending) = pending { record["pending"] = pending; }
        if !failures.is_empty() { record["failures"] = Value::Array(failures); }
        if !faults.is_empty() { record["faults"] = Value::Array(faults.clone()); }
        if let Some(fallback) = &self.options.fallback { record["fallback"] = fallback.clone(); }
        if let Some(adopted) = &self.options.snapshot { record["snapshot"] = json!(adopted); }
        if let Err(error) = write_attestation(&self.options.store, &record) {
            self.refusal = Some(crate::text::clip(&format!("{error:?}"), 400));
            let mut plain = self.plain(snapshot, now);
            if write_attestation(&self.options.store, &plain).is_err() { plain["hlc"] = json!(format!("{now:013}-000000-{}", self.options.origin)); if write_attestation(&self.options.store, &plain).is_err() { return Tick::Idle; } }
        } else { self.refusal = None; }
        self.signature = next;
        self.wrote = Some(now);
        self.reported = true;
        Tick::Written
    }
}

/// 📍️ The cursor of one origin in a cut.
pub fn cursor_of(cut: &Cut, origin: &str) -> Cursor { cut.get(origin).copied().unwrap_or_default() }