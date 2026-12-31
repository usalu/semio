//! 🧰️ Outcomes and placement helpers the mutation leaves share.

use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, PlacementKey};

pub fn outcome(diff: Nest3dDiff) -> protocol::MutationOutcome<Nest3dDiff> {
    protocol::MutationOutcome::new(diff)
}

pub fn no_op(message: String) -> protocol::MutationOutcome<Nest3dDiff> {
    protocol::MutationOutcome::empty().warning("mutation.no-op", message)
}

pub fn duplicate(what: &str, id: &str) -> protocol::MutationOutcome<Nest3dDiff> {
    protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A {what} with id \"{id}\" already exists."), [id.to_string()])
}

pub fn missing(what: &str, id: &str) -> protocol::MutationOutcome<Nest3dDiff> {
    protocol::MutationOutcome::error("mutation.target-missing", format!("The {what} \"{id}\" does not exist."), [id.to_string()])
}

pub fn invalid(reason: String, target: &str) -> protocol::MutationOutcome<Nest3dDiff> {
    protocol::MutationOutcome::fatal("mutation.invariant", reason, [target.to_string()])
}

pub fn same_key(a: &Placement3d, b: &Placement3d) -> bool {
    a.part_id == b.part_id && a.copy == b.copy
}

pub fn is_key(row: &Placement3d, key: &PlacementKey) -> bool {
    row.part_id == key.part_id && row.copy == key.copy
}

pub fn sort_placements(rows: &mut [Placement3d]) {
    rows.sort_by(|a, b| (&a.part_id, a.copy).cmp(&(&b.part_id, b.copy)));
}

/// 🚪️ The rows naming an existing part copy and container copy, with the number skipped; duplicate keys and broken poses are refused.
pub fn admitted<'a>(base: &Nest3dSnapshot, rows: &'a [Placement3d]) -> Result<(Vec<&'a Placement3d>, usize), String> {
    let mut keys = std::collections::BTreeSet::new();
    for row in rows {
        if base.is_waiting_reserved(&row.placement_key()) { return Err("copy is reserved".into()); }
        if !keys.insert(row.placement_key()) {
            return Err(format!("placement {}#{} is listed twice", row.part_id, row.copy));
        }
        row.pose.validate()?;
    }
    let kept: Vec<_> = rows.iter().filter(|row| base.admits(row)).collect();
    let skipped = rows.len() - kept.len();
    Ok((kept, skipped))
}

/// 📍️ The outcome of a new placement list, naming skipped rows.
pub fn placement_outcome(base: &Nest3dSnapshot, placements: Vec<Placement3d>, skipped: usize) -> protocol::MutationOutcome<Nest3dDiff> {
    let diff = Nest3dDiff { placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() };
    if protocol::DiffAlgebra::is_empty(&diff) {
        return if skipped > 0 {
            protocol::MutationOutcome::error("mutation.target-missing", "No placement names an existing part and container copy.".to_string(), Vec::<String>::new())
        } else {
            no_op("The layout already is as requested.".to_string())
        };
    }
    if skipped > 0 {
        return outcome(diff).absorb_messages([protocol::MutationMessage::warning("mutation.partial", format!("Skipped {skipped} placements whose part or container copy is gone. / {skipped} Platzierungen ohne vorhandenes Teil oder vorhandenen Behälter übersprungen."))]);
    }
    outcome(diff)
}

/// ↩️ One `move-placements` bringing exactly these rows back, or nothing.
pub fn restore_rows<'a, Op: From<crate::schema::mutations::move_placements::MovePlacements>>(rows: impl Iterator<Item = &'a Placement3d>) -> Vec<Op> {
    let placements: Vec<_> = rows.cloned().collect();
    if placements.is_empty() {
        Vec::new()
    } else {
        vec![crate::schema::mutations::move_placements::MovePlacements { placements }.into()]
    }
}
