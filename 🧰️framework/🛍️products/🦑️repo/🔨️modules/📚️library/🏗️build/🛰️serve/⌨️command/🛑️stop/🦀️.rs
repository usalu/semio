//! 🪪️ Gates a private serve takeover on a captured launch and current native process identity.

use semio_framework_process_identity::{observe, process_is_absent, process_tree_relation, OwnerObservation, ProcessTreeRelation};
use serde::{Deserialize, Serialize};
use std::process::Child;
use std::io;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Birth { pid: u32, start_ms: u64 }

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Receipt {
    version: u8,
    name: String,
    started_at_ms: u64,
    boot_at_ms: u64,
    supervisor: Birth,
    #[serde(default, deserialize_with = "present_child", skip_serializing_if = "Option::is_none")]
    child: Option<Birth>,
}

fn present_child<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<Birth>, D::Error> {
    Birth::deserialize(input).map(Some)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Snapshot {
    pub name: String,
    pub started_at_ms: u64,
    pub supervisor_pid: Option<u32>,
    pub child_pid: Option<u32>,
    pub terminal: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Outcome { Terminal, Interrupted, Unproven, Terminated }

/// 🌲 The live proofs a physical tree owner must bind before terminating its handles.
pub(super) struct VerifiedTree {
    pub supervisor: OwnerObservation,
    pub child: Option<OwnerObservation>,
}

impl Receipt {
    /// 📜️ Supplies the same launch identity to the journal and the custody record.
    pub(super) fn journal_births(&self) -> (u64, u32, Option<u32>) {
        (self.started_at_ms, self.supervisor.pid, self.child.map(|child| child.pid))
    }

    /// 🪪️ Captures a supervisor and its live child while the native owner holds the child handle.
    pub(super) fn capture(name: &str, child: &Child) -> io::Result<Self> {
        let unproven = || io::Error::other("Live native serve ownership could not be established");
        let supervisor = observe(u64::from(std::process::id())).ok_or_else(unproven)?;
        let observed = observe(u64::from(child.id())).ok_or_else(unproven)?;
        if process_tree_relation(observed, supervisor) != Some(ProcessTreeRelation::Inside) {
            return Err(unproven());
        }
        Ok(Self {
            version: 1, name: name.into(), started_at_ms: supervisor.now_ms, boot_at_ms: supervisor.boot_at_ms,
            supervisor: Birth { pid: std::process::id(), start_ms: supervisor.start_ms },
            child: Some(Birth { pid: child.id(), start_ms: observed.start_ms }),
        })
    }

    pub(super) fn binds(&self, snapshot: &Snapshot) -> bool {
        self.version == 1 && self.boot_at_ms > 0 && self.name == snapshot.name
            && self.started_at_ms == snapshot.started_at_ms
            && self.supervisor.start_ms >= self.boot_at_ms && self.supervisor.start_ms <= self.started_at_ms
            && snapshot.supervisor_pid == Some(self.supervisor.pid)
            && snapshot.child_pid == self.child.map(|child| child.pid)
    }

    pub(super) fn live_for(&self, snapshot: &Snapshot) -> bool {
        self.binds(snapshot) && self.prove(observe, process_tree_relation).is_some()
    }

    /// ⏹️ Requires affirmative birth evidence before a recorded terminal generation can move.
    pub(super) fn gone_for(&self, snapshot: &Snapshot) -> bool {
        let gone = |birth: Birth| {
            let pid = u64::from(birth.pid);
            birth.pid != 0 && match observe(pid) {
                Some(owner) => owner.start_ms != birth.start_ms,
                None => process_is_absent(pid),
            }
        };
        snapshot.terminal && self.binds(snapshot) && gone(self.supervisor) && self.child.is_none_or(gone)
    }

    /// 🪪️ Records a supervisor that was stopped before the child entered native custody.
    pub(super) fn before_start(name: &str, owner: OwnerObservation) -> Self {
        Self {
            version: 1, name: name.into(), started_at_ms: owner.now_ms, boot_at_ms: owner.boot_at_ms,
            supervisor: Birth { pid: std::process::id(), start_ms: owner.start_ms }, child: None,
        }
    }

    fn prove(
        &self, sample: impl Fn(u64) -> Option<OwnerObservation>,
        relate: impl Fn(OwnerObservation, OwnerObservation) -> Option<ProcessTreeRelation>,
    ) -> Option<VerifiedTree> {
        let exact = |birth: Birth| sample(u64::from(birth.pid)).filter(|live| birth.pid != 0
            && live.pid == u64::from(birth.pid) && live.start_ms == birth.start_ms
            && live.boot_at_ms == self.boot_at_ms && live.start_ms <= live.now_ms);
        let supervisor = exact(self.supervisor)?;
        let child = match self.child {
            Some(birth) => {
                let child = exact(birth)?;
                if relate(child, supervisor) != Some(ProcessTreeRelation::Inside) { return None; }
                Some(child)
            }
            None => None,
        };
        Some(VerifiedTree { supervisor, child })
    }
}

/// 🔒️ Escalates only through an owned-tree terminator after the journal and the live birth attestations agree.
pub(super) fn escalate(
    receipt: Option<&Receipt>, read: impl FnMut() -> Option<Snapshot>, cancelled: impl Fn() -> bool,
    terminate_owned: impl FnOnce(VerifiedTree) -> io::Result<()>,
) -> io::Result<Outcome> {
    with_proof(receipt, read, cancelled, observe, process_tree_relation, terminate_owned)
}

fn with_proof(
    receipt: Option<&Receipt>, mut read: impl FnMut() -> Option<Snapshot>, cancelled: impl Fn() -> bool,
    sample: impl Fn(u64) -> Option<OwnerObservation>,
    relate: impl Fn(OwnerObservation, OwnerObservation) -> Option<ProcessTreeRelation>,
    terminate_owned: impl FnOnce(VerifiedTree) -> io::Result<()>,
) -> io::Result<Outcome> {
    let Some(snapshot) = read() else { return Ok(Outcome::Unproven) };
    if snapshot.terminal { return Ok(Outcome::Terminal); }
    if cancelled() { return Ok(Outcome::Interrupted); }
    let Some(receipt) = receipt.filter(|receipt| receipt.binds(&snapshot)) else { return Ok(Outcome::Unproven) };
    let Some(tree) = receipt.prove(sample, relate) else { return Ok(Outcome::Unproven) };
    let Some(current) = read() else { return Ok(Outcome::Unproven) };
    if current.terminal { return Ok(Outcome::Terminal); }
    if cancelled() { return Ok(Outcome::Interrupted); }
    if current != snapshot { return Ok(Outcome::Unproven); }
    terminate_owned(tree)?;
    Ok(Outcome::Terminated)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
