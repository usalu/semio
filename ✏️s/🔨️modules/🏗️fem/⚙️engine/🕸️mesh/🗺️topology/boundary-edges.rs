//! 🧭️ Unique directed boundary edge correspondence across polygon edits.

use std::collections::HashMap;

type EdgeKey = ([u64; 2], [u64; 2]);

/// 🧭️ Whether matching an edge must also preserve the endpoints' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeDirection {
    Directed,
    Undirected,
}

fn key(a: [f64; 2], b: [f64; 2], direction: EdgeDirection) -> Option<EdgeKey> {
    let coordinate_bits = |value: f64| if value == 0.0 { 0 } else { value.to_bits() };
    if !a.into_iter().chain(b).all(f64::is_finite) {
        return None;
    }
    let (a, b) = (a.map(coordinate_bits), b.map(coordinate_bits));
    Some(if direction == EdgeDirection::Undirected && a > b { (b, a) } else { (a, b) })
}

fn keys<'a>(rings: impl IntoIterator<Item = &'a [[f64; 2]]>, direction: EdgeDirection) -> Vec<Option<EdgeKey>> {
    rings.into_iter().flat_map(|ring| (0..ring.len()).map(move |i| key(ring[i], ring[(i + 1) % ring.len()], direction))).collect()
}

/// 🎯️ Maps old flattened edge ordinals to uniquely matching edges in the new rings.
pub fn unique_edge_map<'a, 'b>(old: impl IntoIterator<Item = &'a [[f64; 2]]>, new: impl IntoIterator<Item = &'b [[f64; 2]]>, direction: EdgeDirection) -> Vec<Option<usize>> {
    let old = keys(old, direction);
    let new = keys(new, direction);
    let mut old_counts = HashMap::new();
    let mut new_positions = HashMap::new();
    for edge in old.iter().flatten() { *old_counts.entry(*edge).or_insert(0usize) += 1; }
    for (index, edge) in new.iter().enumerate().filter_map(|(index, edge)| edge.map(|edge| (index, edge))) {
        new_positions.entry(edge).and_modify(|position| *position = None).or_insert(Some(index));
    }
    old.into_iter().map(|edge| {
        let edge = edge?;
        if old_counts[&edge] == 1 { new_positions.get(&edge).copied().flatten() } else { None }
    }).collect()
}
