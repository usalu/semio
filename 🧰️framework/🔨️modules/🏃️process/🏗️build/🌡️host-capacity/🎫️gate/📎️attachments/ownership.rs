//! 🔐 Fences explicit attachments against overlapping grants under the physical writer lock.

use super::{GrantProcessAttachment, LedgerTransaction, invalid, roots, same_boot};
use semio_framework_process_identity::{OwnerObservation, ProcessTreeRelation, observe, process_is_absent, process_tree_relation};
use serde_json::Value;
use std::io;

#[derive(Clone, Copy)]
enum Presence { Live(OwnerObservation), Gone, Unknown }

fn presence(root: GrantProcessAttachment) -> Presence {
    match observe(root.pid) {
        Some(observed) if same_boot(root.boot_at_ms, observed.boot_at_ms)
            && (root.start_ms == 0 || root.start_ms == observed.start_ms) => Presence::Live(observed),
        Some(_) => Presence::Gone,
        None if process_is_absent(root.pid) => Presence::Gone,
        None => Presence::Unknown,
    }
}

fn holder(row: &Value) -> io::Result<GrantProcessAttachment> {
    Ok(GrantProcessAttachment {
        pid: row["pid"].as_u64().ok_or_else(invalid)?,
        start_ms: row["startMs"].as_u64().unwrap_or_default(),
        boot_at_ms: row["bootAtMs"].as_u64().ok_or_else(invalid)?,
    })
}

fn covered(root: Presence, owner: Presence) -> bool {
    match (root, owner) {
        (Presence::Gone, _) => true,
        (Presence::Live(root), Presence::Live(owner)) => matches!(process_tree_relation(root, owner),
            Some(ProcessTreeRelation::Same | ProcessTreeRelation::Inside)),
        _ => false,
    }
}

fn separate(first: Presence, second: Presence) -> bool {
    match (first, second) {
        (Presence::Gone, _) | (_, Presence::Gone) => true,
        (Presence::Live(first), Presence::Live(second)) => {
            process_tree_relation(first, second) == Some(ProcessTreeRelation::Disjoint)
        }
        _ => false,
    }
}

impl LedgerTransaction {
    fn competing_grant(
        &self, id: &str, boot_at_ms: u64,
        mut competes: impl FnMut(&Value, GrantProcessAttachment) -> io::Result<bool>,
    ) -> io::Result<bool> {
        let mut conflict = false;
        self.visit_grants(&|| false, |other, row| {
            if !conflict && id != other {
                let owner = holder(&row)?;
                if same_boot(boot_at_ms, owner.boot_at_ms) {
                    conflict = competes(&row, owner)?;
                }
            }
            Ok(())
        })?;
        Ok(conflict)
    }

    pub(super) fn attachment_conflicts(&self, id: &str, row: &Value, root: GrantProcessAttachment) -> io::Result<bool> {
        let mut target = None;
        self.competing_grant(id, root.boot_at_ms, |other, owner| {
            let (attached, belongs_to_owner) = *target.get_or_insert_with(|| {
                let attached = presence(root);
                let own = holder(row).map(presence).unwrap_or(Presence::Unknown);
                (attached, covered(attached, own))
            });
            if matches!(attached, Presence::Gone) { return Ok(true); }
            let competing = presence(owner);
            if matches!(competing, Presence::Gone) { return Ok(false); }
            if !belongs_to_owner && !separate(attached, competing) { return Ok(true); }
            Ok(roots(other)?.into_iter().map(presence)
                .any(|prior| !covered(prior, competing) && !separate(attached, prior)))
        })
    }

    pub(crate) fn credited_holders(&self, id: &str, boot: u64) -> io::Result<Vec<GrantProcessAttachment>> {
        let mut holders = Vec::new();
        self.visit_grants(&|| false, |other, row| {
            if id != other && row["observedMegabytes"].as_u64().is_some_and(|megabytes| megabytes > 0) {
                let root = holder(&row)?;
                if same_boot(boot, root.boot_at_ms) { holders.push(root); }
            }
            Ok(())
        })?;
        holders.sort_unstable_by_key(|root| (root.pid, root.start_ms, root.boot_at_ms));
        Ok(holders)
    }

    pub(crate) fn conflicts_with_attached_root(&self, id: &str, row: &Value) -> io::Result<bool> {
        let requested = holder(row)?;
        let mut target = None;
        self.competing_grant(id, requested.boot_at_ms, |other, owner| {
            let roots = roots(other)?;
            if roots.is_empty() { return Ok(false); }
            let existing = presence(owner);
            if matches!(existing, Presence::Gone) { return Ok(false); }
            let requested = *target.get_or_insert_with(|| presence(requested));
            Ok(roots.into_iter().map(presence)
                .any(|prior| !covered(prior, existing) && !separate(requested, prior)))
        })
    }
}

/// 🌳 Checks overlapping base trees outside the ledger writer lock.
pub(crate) fn overlaps_credit(row: &Value, holders: &[GrantProcessAttachment], cancelled: &dyn Fn() -> bool) -> io::Result<bool> {
    let own = presence(holder(row)?);
    Ok(holders.iter().any(|root| cancelled() || !separate(own, presence(*root))))
}
