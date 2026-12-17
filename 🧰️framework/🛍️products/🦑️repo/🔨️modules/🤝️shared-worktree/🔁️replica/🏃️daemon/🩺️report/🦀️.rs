//! 🩺️ What the daemon states about itself: the health record `.cache/f/health.json`, the status record `.cache/f/replica-status.json` (`source: daemon`) and the attestation `origins/<origin>/attest.json` in the store; twins of `writeHealthV1`, `createReplicaStatusPublisherV1` and `writeAttestationV1`.
//! @see ../../🏮️status/🟦️.ts

use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_replica_book::terms::{fold_term, manifest_term};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_lock::{health, Paths};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, io::Read, path::Path};

static DIR_MODES: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../🔏️dir-modes/🧬️schema/🔣️.json")).expect("dir modes schema"));

/// 🔏️ The digest of the code that runs: sha256 of the executable.
pub fn code_digest() -> String {
    let mut hash = Sha256::new();
    if let Ok(mut file) = std::env::current_exe().and_then(fs::File::open) {
        let mut buffer = vec![0u8; 1 << 20];
        while let Ok(count) = file.read(&mut buffer) { if count == 0 { break; } hash.update(&buffer[..count]); }
    }
    hex_lower(&hash.finalize())
}

/// 🧮️ The order-independent digest of the shared files of a replica and their number; the term of a file is hashed once and kept while its entry stays the same, so a round costs a lookup per file instead of a hash.
#[derive(Default)]
pub struct ManifestDigest { terms: HashMap<String, (&'static str, String, [u8; 32], u64)>, round: u64 }

impl ManifestDigest {
    /// 🧮️ The digest, the number of the shared files of `replica` now and the number it must hold (`expected`): the files plus every live shared row of the fleet head that the register lacks and did not absorb (a deletion at the version of the head, a loose object a pack holds, a path this machine does not share), so a gap shows at a glance as `expected - files`.
    pub fn of(&mut self, replica: &Replica) -> (String, u64, u64) {
        self.round += 1;
        let (mut digest, mut count) = ([0u8; 32], 0u64);
        for (path, known) in &replica.files {
            let (name, value): (&'static str, &str) = match &known.entry.operation { Operation::Put { sha256, .. } => ("put", sha256), Operation::Link { target } => ("link", target), Operation::Delete => continue };
            if let Some(held) = self.terms.get_mut(path.as_str()) {
                if held.0 == name && held.1 == value { held.3 = self.round; fold_term(&mut digest, &held.2); count += 1; continue; }
            }
            if let Some(term) = manifest_term(path, name, value) { fold_term(&mut digest, &term); count += 1; self.terms.insert(path.clone(), (name, value.to_owned(), term, self.round)); }
        }
        let round = self.round;
        self.terms.retain(|_, held| held.3 == round);
        let gap = replica.missing_shared_rows();
        (hex_lower(&digest), count, count + gap)
    }
}

/// 🩺️ The state the health record reports.
pub struct Vitals { pub wall: u64, pub code: String, pub store_ok: bool, pub store_since: u64, pub failures: Vec<(String, u64, u64)>, pub findings: Vec<Value>, pub trust: Value, pub sidecars: Vec<Value> }

/// ✍️ Writes the health record, validated against the resilience schema.
pub fn write_health(paths: &Paths, vitals: &Vitals) -> std::io::Result<()> {
    let failures: Vec<Value> = vitals.failures.iter().take(8).map(|(kind, count, last)| json!({"kind": kind, "count": count, "lastMs": last})).collect();
    let mut record = json!({"version": 1, "wallMs": vitals.wall, "pid": std::process::id(), "code": vitals.code, "store": if vitals.store_ok { "ok" } else { "unreachable" }, "storeSinceMs": vitals.store_since, "pending": null, "failures": failures,
        "trust": vitals.trust, "sidecars": vitals.sidecars});
    if !vitals.findings.is_empty() { record["findings"] = Value::Array(vitals.findings.clone()); }
    health::write(paths, &record)
}

/// 🔏️ How often the daemon repeats the audit of directory modes, in milliseconds.
pub fn dir_modes_refresh() -> u64 { DIR_MODES["definitions"]["DirModesPolicy"]["const"]["refreshMilliseconds"].as_u64().unwrap_or(300_000) }

/// 🔏️ The audit of the worktree directories that lack the owner read or search bit (`{count, sample}`), bounded by the policy of `🔏️dir-modes`; an unreadable directory is itself a finding.
/// @see ../../🔏️dir-modes/🟦️.ts the twin that shares its vectors
pub fn dir_modes(worktree: &Path) -> Value {
    let policy = &DIR_MODES["definitions"]["DirModesPolicy"]["const"];
    let (required, maximum, sample) = (policy["requiredOwnerBits"].as_u64().unwrap_or_default() as u32, policy["directoryMaximum"].as_u64().unwrap_or_default() as usize, policy["sampleMaximum"].as_u64().unwrap_or_default() as usize);
    let skip: Vec<&str> = policy["skip"].as_array().map(|names| names.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let (mut rows, mut queue) = (Vec::new(), std::collections::VecDeque::from([String::new()]));
    while let Some(relative) = queue.pop_front() {
        if rows.len() >= maximum { break; }
        let path = worktree.join(&relative);
        let Ok(info) = fs::symlink_metadata(&path) else { continue };
        if !info.file_type().is_dir() { continue; }
        rows.push((if relative.is_empty() { ".".to_owned() } else { relative.clone() }, mode_of(&info)));
        let Ok(names) = fs::read_dir(&path) else { continue };
        for name in names.flatten().filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| !skip.contains(&name.as_str())) { queue.push_back(if relative.is_empty() { name } else { format!("{relative}/{name}") }); }
    }
    dir_mode_findings(&rows, required, sample)
}

/// 🔏️ The findings of directory modes: those lacking a bit of `required`, counted and sampled in code point order.
pub fn dir_mode_findings(rows: &[(String, u32)], required: u32, sample: usize) -> Value {
    let mut bad: Vec<&str> = rows.iter().filter(|(_, mode)| mode & required != required).map(|(path, _)| path.as_str()).collect();
    bad.sort_unstable();
    json!({"count": bad.len(), "sample": bad.iter().take(sample).collect::<Vec<_>>()})
}

#[cfg(unix)]
fn mode_of(info: &fs::Metadata) -> u32 { use std::os::unix::fs::PermissionsExt; info.permissions().mode() & 0o7777 }

#[cfg(not(unix))]
fn mode_of(_: &fs::Metadata) -> u32 { 0o700 }

/// 📈️ The change counter of the replica turned into a rate: samples of (wall time, events folded since the daemon opened) kept for one window, so the status record states how many events (every applied and every local one) the tree saw in the last minute, exactly, without walking its files.
#[derive(Default)]
pub struct ChangeMeter { samples: std::collections::VecDeque<(u64, u64)> }

impl ChangeMeter {
    const WINDOW_MILLISECONDS: u64 = 60_000;

    /// 📈️ Records the counter at `wall` and returns the record `changes`: the events per minute over the samples of the window (the oldest one that is still inside it) and the counter itself.
    pub fn sample(&mut self, wall: u64, events: u64) -> Value {
        self.samples.push_back((wall, events));
        while self.samples.len() > 2 && wall.saturating_sub(self.samples[1].0) >= Self::WINDOW_MILLISECONDS { self.samples.pop_front(); }
        let (first_wall, first_events) = self.samples[0];
        let span = wall.saturating_sub(first_wall).max(1);
        json!({"eventsPerMinute": events.saturating_sub(first_events) as f64 * 60_000.0 / span as f64, "windowMilliseconds": span, "events": events})
    }
}

/// 🏮️ Writes the status record of the daemon: the backlog facts are the origins that are further behind than the bound; a known `dir_modes` audit rides along.
pub fn write_status(worktree: &Path, origin: &str, wall: u64, over: &[(String, u64)], dir_modes: &Value, changes: &Value) -> std::io::Result<()> {
    let rows: Vec<Value> = over.iter().map(|(name, events)| json!({"origin": name, "events": events, "bound": 2000, "source": "vcs", "share": 100})).collect();
    let mut record = json!({"version": 1, "source": "daemon", "origin": origin, "wallMs": wall, "reason": "fresh", "backlog": {"over": rows, "toolOutput": []}});
    if !dir_modes.is_null() { record["dirModes"] = dir_modes.clone(); }
    if !changes.is_null() { record["changes"] = changes.clone(); }
    let file = worktree.join(".cache").join("f").join("replica-status.json");
    let temporary = file.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, serde_json::to_string_pretty(&record)?)?;
    fs::rename(&temporary, &file).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}
