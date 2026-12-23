//! 🧭️ Pure facts about a slot graph that the graph window, the inspector and the selection commands read: rules that apply to a relation, neighbours, connected slots, shared values and the candidates an edge still supports.

use crate::schema::snapshot::{Wfc2dRule, Wfc2dSlot};
use crate::Wfc2dSnapshot;
use std::collections::{BTreeMap, BTreeSet};

/// ⚖️ The rules that name tiles `a` and `b` on edges of `relation`, in either order.
pub fn pair_rules<'a>(document: &'a Wfc2dSnapshot, relation: &str, a: &str, b: &str) -> impl Iterator<Item = &'a Wfc2dRule> + 'a {
    let (relation, a, b) = (relation.to_string(), a.to_string(), b.to_string());
    document.rules.iter().filter(move |rule| rule.relation.as_ref().is_none_or(|name| *name == relation) && ((rule.tile_a_id == a && rule.tile_b_id == b) || (rule.tile_a_id == b && rule.tile_b_id == a)))
}

/// 🤝️ Whether tiles `a` and `b` may sit on the two ends of a `relation` edge: some rule allows the pair and none denies it.
pub fn compatible(document: &Wfc2dSnapshot, relation: &str, a: &str, b: &str) -> bool {
    let mut allowed = false;
    for rule in pair_rules(document, relation, a, b) {
        if !rule.allowed {
            return false;
        }
        allowed = true;
    }
    allowed
}

/// 🀄️ The tiles the document itself leaves to `slot`: its pin, else its restriction, else every tile.
pub fn authored_candidates(document: &Wfc2dSnapshot, slot: &Wfc2dSlot) -> Vec<String> {
    let known = |id: &String| document.tiles.iter().any(|tile| tile.id == *id);
    if let Some(pin) = slot.pinned_tile_id.as_ref().filter(|id| known(id)) {
        return vec![pin.clone()];
    }
    document.tiles.iter().filter(|tile| slot.allowed_tile_ids.is_empty() || slot.allowed_tile_ids.contains(&tile.id)).map(|tile| tile.id.clone()).collect()
}

/// 🔗️ One adjacency seen from a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wfc2dNeighbour {
    pub edge_id: String,
    pub relation: String,
    pub slot_id: String,
}

/// 🔗️ The adjacencies of `slot_id`, ordered by relation and neighbour.
pub fn neighbours(document: &Wfc2dSnapshot, slot_id: &str) -> Vec<Wfc2dNeighbour> {
    let mut found: Vec<Wfc2dNeighbour> = document
        .edges
        .iter()
        .filter_map(|edge| {
            let other = if edge.from_slot_id == slot_id {
                &edge.to_slot_id
            } else if edge.to_slot_id == slot_id {
                &edge.from_slot_id
            } else {
                return None;
            };
            Some(Wfc2dNeighbour { edge_id: edge.id.clone(), relation: edge.relation.clone(), slot_id: other.clone() })
        })
        .collect();
    found.sort_by(|left, right| (&left.relation, &left.slot_id, &left.edge_id).cmp(&(&right.relation, &right.slot_id, &right.edge_id)));
    found
}

/// 🕸️ Slot id → adjacent slot ids, for slots the document declares.
fn adjacency(document: &Wfc2dSnapshot) -> BTreeMap<&str, Vec<&str>> {
    let mut map: BTreeMap<&str, Vec<&str>> = document.slots.iter().map(|slot| (slot.id.as_str(), Vec::new())).collect();
    for edge in &document.edges {
        let (from, to) = (edge.from_slot_id.as_str(), edge.to_slot_id.as_str());
        if map.contains_key(from) && map.contains_key(to) {
            map.entry(from).or_default().push(to);
            map.entry(to).or_default().push(from);
        }
    }
    map
}

/// 🫧️ `selected` plus every slot one edge away, in document order.
pub fn with_neighbours(document: &Wfc2dSnapshot, selected: &[String]) -> Vec<String> {
    let map = adjacency(document);
    let mut grown: BTreeSet<&str> = BTreeSet::new();
    for id in selected {
        if let Some(around) = map.get(id.as_str()) {
            grown.insert(id.as_str());
            grown.extend(around.iter().copied());
        }
    }
    document.slots.iter().filter(|slot| grown.contains(slot.id.as_str())).map(|slot| slot.id.clone()).collect()
}

/// 🌐️ Every slot reachable from `selected` over edges, in document order.
pub fn connected(document: &Wfc2dSnapshot, selected: &[String]) -> Vec<String> {
    let map = adjacency(document);
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = selected.iter().map(String::as_str).filter(|id| map.contains_key(id)).collect();
    while let Some(id) = open.pop() {
        if seen.insert(id) {
            open.extend(map.get(id).into_iter().flatten().copied().filter(|next| !seen.contains(next)));
        }
    }
    document.slots.iter().filter(|slot| seen.contains(slot.id.as_str())).map(|slot| slot.id.clone()).collect()
}

/// 🤝️ The candidates of `theirs` that still have at least one compatible candidate among `mine` across a `relation` edge.
pub fn supported(document: &Wfc2dSnapshot, relation: &str, mine: &[String], theirs: &[String]) -> Vec<String> {
    theirs.iter().filter(|other| mine.iter().any(|own| compatible(document, relation, own, other))).cloned().collect()
}

/// 🟰️ The value every item shares, `None` when the list is empty or differs.
pub fn shared<T: PartialEq>(values: impl IntoIterator<Item = T>) -> Option<T> {
    let mut values = values.into_iter();
    let first = values.next()?;
    values.all(|value| value == first).then_some(first)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
