//! 🗺️ Incremental stable identity mapping for a replacement sheet catalog.

use super::{Nest2dSnapshot, ProblemMapping};
use std::collections::BTreeMap;

#[derive(Default)]
struct InventoryMapping {
    indexed: usize,
    indices: BTreeMap<String, Option<u32>>,
    mapped: Vec<Option<u32>>,
}

impl InventoryMapping {
    fn advance<T>(&mut self, old: &[T], new: &[T], id: fn(&T) -> &str, should_yield: &mut dyn FnMut() -> bool) -> Option<Vec<Option<u32>>> {
        while let Some(row) = new.get(self.indexed) {
            if !self.indices.contains_key(id(row)) {
                self.indices.insert(id(row).to_owned(), u32::try_from(self.indexed).ok());
            }
            self.indexed += 1;
            if should_yield() { return None; }
        }
        while let Some(row) = old.get(self.mapped.len()) {
            self.mapped.push(self.indices.get(id(row)).copied().flatten());
            if should_yield() { return None; }
        }
        while self.retire_one() {
            if should_yield() { return None; }
        }
        Some(std::mem::take(&mut self.mapped))
    }

    fn retire_one(&mut self) -> bool { self.indices.pop_first().is_some() }
}

/// 🧮️ Maps the two inventories in stable order without blocking on the whole catalog.
#[derive(Default)]
pub(super) struct ProblemMappingPreparation {
    inventory: InventoryMapping,
    parts: Option<Vec<Option<u32>>>,
}

impl ProblemMappingPreparation {
    pub(super) fn advance(&mut self, old: &Nest2dSnapshot, new: &Nest2dSnapshot, should_yield: &mut dyn FnMut() -> bool) -> Option<ProblemMapping> {
        if self.parts.is_none() {
            self.parts = Some(self.inventory.advance(&old.parts, &new.parts, |part| &part.id, should_yield)?);
            self.inventory = InventoryMapping::default();
        }
        let stock = self.inventory.advance(&old.stock, &new.stock, |stock| &stock.id, should_yield)?;
        Some(ProblemMapping { parts: self.parts.take().unwrap(), stock })
    }

    pub(super) fn retire_one(&mut self) -> bool { self.inventory.retire_one() }
}
