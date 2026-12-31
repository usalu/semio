//! 🧰️ What the mutation leaves share: refusals, canonical insertion, outcomes and restore steps.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;
use std::collections::BTreeSet;

/// 🚫️ A duplicate identity.
pub fn duplicate(id: &str) -> Nest2dRefusal {
    Nest2dRefusal::new(NEST_2D_INVARIANT, format!("\"{id}\" already exists"), format!("\"{id}\" existiert bereits"), id)
}

/// 🚫️ An unknown part.
pub fn missing_part(id: &str) -> Nest2dRefusal {
    Nest2dRefusal::new(NEST_2D_MISSING, format!("part \"{id}\" does not exist"), format!("Teil \"{id}\" existiert nicht"), id)
}

/// 🚫️ An unknown stock piece.
pub fn missing_stock(id: &str) -> Nest2dRefusal {
    Nest2dRefusal::new(NEST_2D_MISSING, format!("stock \"{id}\" does not exist"), format!("Material \"{id}\" existiert nicht"), id)
}

/// 🔢️ Inserts a part at its canonical position.
pub fn insert_part(next: &mut Nest2dSnapshot, part: Nest2dPart) {
    let index = next.parts.partition_point(|other| other.id < part.id);
    next.parts.insert(index, part);
}

/// 🔢️ Inserts a stock piece at its canonical position.
pub fn insert_stock(next: &mut Nest2dSnapshot, stock: Nest2dStock) {
    let index = next.stock.partition_point(|other| other.id < stock.id);
    next.stock.insert(index, stock);
}

/// ✋️ Replaces or inserts the placement of one copy in canonical order.
pub fn upsert(next: &mut Nest2dSnapshot, placement: Nest2dPlacement) {
    let key = placement.key();
    match next.placements.binary_search_by(|other| other.key().cmp(&key)) {
        Ok(index) => next.placements[index] = placement,
        Err(index) => next.placements.insert(index, placement),
    }
}

/// ✅️ Every placement is valid on its own and no copy is named twice.
pub fn check_placements(base: &Nest2dSnapshot, placements: &[Nest2dPlacement]) -> Result<(), Nest2dRefusal> {
    let mut seen = BTreeSet::new();
    for placement in placements {
        if crate::schema::snapshot::is_waiting_reserved(base, &placement.key()) { return Err(Nest2dRefusal::new("mutation.conflict", "copy is reserved", "Stück ist reserviert", placement.key().to_string())); }
        validate_placement(base, placement)?;
        if !seen.insert(placement.key()) {
            return Err(duplicate(&placement.key().to_string()));
        }
    }
    Ok(())
}

/// ✅️ Every key names a placed copy once.
pub fn check_keys(base: &Nest2dSnapshot, keys: &[Nest2dInstanceKey]) -> Result<(), Nest2dRefusal> {
    let mut seen = BTreeSet::new();
    for key in keys {
        let name = key.to_string();
        if !seen.insert(key) {
            return Err(duplicate(&name));
        }
        if placement(base, &key.part_id, key.copy).is_none() {
            return Err(Nest2dRefusal::new(NEST_2D_MISSING, format!("{name} is not placed"), format!("{name} ist nicht platziert"), name.clone()));
        }
    }
    Ok(())
}

/// 📌️ The document with the listed copies pinned or released.
pub fn pinning(base: &Nest2dSnapshot, keys: &[Nest2dInstanceKey], pinned: bool) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    check_keys(base, keys)?;
    let mut next = base.clone();
    next.placements.iter_mut().filter(|placement| keys.contains(&placement.key())).for_each(|placement| placement.pinned = pinned);
    Ok(next)
}

/// 📌️ The listed copies whose pin state the mutation really changes, if any.
pub fn changed_keys(base: &Nest2dSnapshot, keys: &[Nest2dInstanceKey], pinned: bool) -> Option<Vec<Nest2dInstanceKey>> {
    let changed: Vec<_> = keys.iter().filter(|key| placement(base, &key.part_id, key.copy).is_some_and(|placement| placement.pinned != pinned)).cloned().collect();
    (!changed.is_empty()).then_some(changed)
}

/// ♻️ Moves the placements the mutation dropped back, touching no other row.
pub fn restore<Op: From<MovePlacements>>(base: &Nest2dSnapshot, next: &Nest2dSnapshot) -> Option<Op> {
    let kept: BTreeSet<_> = next.placements.iter().map(Nest2dPlacement::key).collect();
    let dropped: Vec<_> = base.placements.iter().filter(|placement| !kept.contains(&placement.key())).cloned().collect();
    (!dropped.is_empty()).then(|| MovePlacements { placements: dropped }.into())
}

/// 🎯️ Turns a successor or refusal into the outcome the framework reports.
pub fn outcome(base: &Nest2dSnapshot, successor: Result<Nest2dSnapshot, Nest2dRefusal>) -> protocol::MutationOutcome<Nest2dDiff> {
    sparse_outcome(successor.map(|next| (next != *base).then(|| Nest2dDiff::between(base, &next))))
}

/// 🔺️ Publishes a checked sparse edit through the standard planar outcome contract.
pub fn sparse_outcome(edit: Result<Option<Nest2dDiff>, Nest2dRefusal>) -> protocol::MutationOutcome<Nest2dDiff> {
    match edit {
        Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts."),
        Ok(Some(diff)) => protocol::MutationOutcome::new(diff),
        Err(refusal) if refusal.code == NEST_2D_MISSING => protocol::MutationOutcome::error(refusal.code, refusal.message, refusal.targets),
        Err(refusal) => protocol::MutationOutcome::fatal(refusal.code, refusal.message, refusal.targets),
    }
}
