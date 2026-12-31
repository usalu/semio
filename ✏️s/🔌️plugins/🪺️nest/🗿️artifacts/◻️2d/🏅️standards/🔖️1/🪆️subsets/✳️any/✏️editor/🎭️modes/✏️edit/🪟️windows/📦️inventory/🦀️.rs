//! 📦️ The quantities displayed in the parts and stock tables during a solver run.

use crate::schema::snapshot::{Nest2dPlacement, Nest2dSnapshot};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Inventory<'a> {
    pub manual: BTreeSet<&'a str>,
    pub occupied: BTreeSet<(&'a str, u32)>,
    pub placed: BTreeMap<&'a str, usize>,
    pub used: BTreeMap<&'a str, usize>,
}

pub(super) fn project<'a>(document: &'a Nest2dSnapshot, preview: &'a [Nest2dPlacement]) -> Inventory<'a> {
    let parts: BTreeMap<_, _> = document.parts.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let stock: BTreeMap<_, _> = document.stock.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let pinned: BTreeSet<_> = document.placements.iter().filter(|row| row.pinned).map(|row| (row.part_id.as_str(), row.copy)).collect();
    let mut visible = BTreeMap::new();
    for row in &document.placements {
        visible.insert((row.part_id.as_str(), row.copy), row);
    }
    for row in preview {
        let part_exists = parts.get(row.part_id.as_str()).is_some_and(|quantity| row.copy < *quantity);
        let stock_exists = stock.get(row.stock_id.as_str()).is_some_and(|quantity| row.stock_copy < *quantity);
        let reserved = document.waiting_reservations.binary_search_by(|key|
            (key.part_id.as_str(), key.copy).cmp(&(row.part_id.as_str(), row.copy))
        ).is_ok();
        if part_exists && stock_exists && !reserved && !pinned.contains(&(row.part_id.as_str(), row.copy)) {
            visible.insert((row.part_id.as_str(), row.copy), row);
        }
    }
    let mut placed = BTreeMap::new();
    let mut sheets = BTreeSet::new();
    for row in visible.values() {
        *placed.entry(row.part_id.as_str()).or_insert(0) += 1;
        sheets.insert((row.stock_id.as_str(), row.stock_copy));
    }
    let mut used = BTreeMap::new();
    for (id, _) in sheets {
        *used.entry(id).or_insert(0) += 1;
    }
    let occupied = visible.keys().copied().collect();
    let mut reserved = BTreeMap::new();
    for key in &document.waiting_reservations { *reserved.entry(key.part_id.as_str()).or_insert(0) += 1; }
    let manual = parts.iter().filter(|(id, quantity)| {
        let taken = placed.get(*id).copied().unwrap_or_default() + reserved.get(*id).copied().unwrap_or_default();
        taken < **quantity as usize
    }).map(|(&id, _)| id).collect();
    Inventory { manual, occupied, placed, used }
}
