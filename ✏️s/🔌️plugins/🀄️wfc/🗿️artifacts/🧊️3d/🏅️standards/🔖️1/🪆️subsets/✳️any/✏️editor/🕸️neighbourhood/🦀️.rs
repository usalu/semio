//! 🕸️ Which slots surround which: the one answer behind "select neighbours", "select connected" and "show neighbours up
//! to n". Edges count in both directions, whatever their relation.

use crate::Wfc3dSnapshot;
use std::collections::{BTreeMap, BTreeSet};

/// 🧭️ The seeds that the document declares plus every slot within `depth` edges of them; no `depth` follows the edges to the end.
pub fn within(document: &Wfc3dSnapshot, seeds: &BTreeSet<String>, depth: Option<u32>) -> BTreeSet<String> {
    let declared: BTreeSet<&str> = document.slots.iter().map(|slot| slot.id.as_str()).collect();
    let mut adjacent: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for edge in &document.edges {
        let (from, to) = (edge.from_slot_id.as_str(), edge.to_slot_id.as_str());
        if declared.contains(from) && declared.contains(to) {
            adjacent.entry(from).or_default().push(to);
            adjacent.entry(to).or_default().push(from);
        }
    }
    let mut reached: BTreeSet<&str> = seeds.iter().map(String::as_str).filter(|seed| declared.contains(seed)).collect();
    let mut frontier: Vec<&str> = reached.iter().copied().collect();
    let mut distance = 0;
    while !frontier.is_empty() && depth.is_none_or(|depth| distance < depth) {
        frontier = frontier.iter().flat_map(|slot| adjacent.get(slot).into_iter().flatten().copied()).filter(|slot| reached.insert(slot)).collect();
        distance += 1;
    }
    reached.into_iter().map(str::to_string).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
