//! 🔭️ The rolling drift audit of an idle replica: a bounded slice of its register rows per turn, set against the fleet head of the manifest, so a file whose bytes are not the head heals by itself even when the apply queue is empty (g1-m15, 17 Dec 2026: `lanes.rs` 107961 B against a head of 109206 B, queue 0, release build failing for hours).
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `DriftAuditPolicy`
//! @see ../../../🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json `driftAudits`

use super::{absolute, wall, Replica};
use semio_framework_replica_engine_drift::{load_holds, save_holds, Cycle, DRIFT_FILE, HOLDS_FILE};
use semio_framework_replica_journal::{blob::blob_path, event::{Event, Operation}, hlc};
use semio_framework_replica_tiers::{drift_audit_bound, stale_hold_release_verdict};
use serde_json::{json, Value};
use std::collections::BTreeMap;

impl Replica {

    /// 🔭️ The counts of the drift audit for the attestation (`driftAudit`): the current or last cycle, its cadence clock and the restores of all cycles; `None` until a slice ran; a member without a value (`finishedMs` while the first cycle runs) is left out, because the attestation schema takes integers only and refuses the whole attestation otherwise.
    pub fn drift_report(&self) -> Option<Value> {
        let file = absolute(&self.settings.worktree, DRIFT_FILE);
        if !file.exists() { return None; }
        let state = Cycle::load(&file);
        let mut report = state.value();
        let members = report.as_object_mut()?;
        members.remove("cursor");
        members.remove("version");
        members.retain(|_, member| !member.is_null());
        members.insert("holding".to_owned(), json!(self.stale_held.as_ref().map_or(0, |held| held.len() as u64)));
        Some(report)
    }


    /// 🪝️ Notes a put the stale-writer guard held as the newest held put of its path (`release_stale_holds` adopts it later); a held put that is no put is not noted.
    #[doc(hidden)]
    pub fn remember_hold(&mut self, event: &Event) {
        if !matches!(event.operation, Operation::Put { .. }) { return; }
        let file = absolute(&self.settings.worktree, HOLDS_FILE);
        let held = self.stale_held.get_or_insert_with(|| load_holds(&file));
        if held.get(&event.path).is_some_and(|known| !hlc::wins(&event.hlc, Some(known.hlc.as_str()))) { return; }
        held.insert(event.path.clone(), event.clone());
        save_holds(&file, held);
    }

    /// 🪝️ Adopts the puts the stale-writer guard of this replica holds as the head of their path, so the next apply installs them and keeps the local bytes under `lost/`: the guard is a verdict of this replica alone (the ring of recent contents is local), and a replica that held what the rest of the fleet applied stays on an older head for ever, agreeing with its own register, its drift audit and a receive-only restart (g1-m08, 19 Dec 2026: `admission` without the export of the fleet head). A held put is adopted when `StaleHoldReleaseCase` says `release` (`rebaselining`, or older than `holdReleaseSeconds`) and its blob exists; one that another head superseded is forgotten. Returns how many were adopted.
    pub fn release_stale_holds(&mut self, rebaselining: bool) -> usize {
        let file = absolute(&self.settings.worktree, HOLDS_FILE);
        let rows: Vec<(String, Event)> = self.stale_held.get_or_insert_with(|| load_holds(&file)).iter().map(|(path, event)| (path.clone(), event.clone())).collect();
        if rows.is_empty() { return 0; }
        let (now, release) = (wall(&self.settings), drift_audit_bound("holdReleaseSeconds"));
        let (mut gone, mut events) = (Vec::new(), Vec::new());
        for (path, event) in rows {
            if !hlc::wins(&event.hlc, self.manifest.get(&path).map(|head| head.hlc.as_str())) { gone.push(path); continue; }
            let Operation::Put { sha256, .. } = &event.operation else { gone.push(path); continue };
            let age = hlc::parse_hlc(&event.hlc).map_or(0, |parsed| now.saturating_sub(parsed.ms) / 1000);
            if stale_hold_release_verdict(age, rebaselining, release) == "release" && blob_path(&self.settings.store, sha256).is_ok_and(|blob| blob.exists()) { events.push(event); }
        }
        let count = events.len();
        let paths: Vec<String> = events.iter().map(|event| event.path.clone()).collect();
        let adopted = if count > 0 && self.adopt(events).is_ok() { gone.extend(paths); count } else { 0 };
        if gone.is_empty() { return 0; }
        let held = self.stale_held.get_or_insert_with(BTreeMap::new);
        for path in &gone { held.remove(path); }
        save_holds(&file, held);
        adopted
    }
}
