//! 🧭️ The one deterministic best-path search over the typed conversion graph; its TypeScript twin is `🎠️kernel/🚪️io-router`.

use crate::vocabulary::{IoEntryDescriptor, IoFidelity, IoRoute};
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_framework_artifact_reference::ArtifactDialect;
use std::collections::{BTreeMap, VecDeque};

/// 📏️ The longest route the graph resolves.
pub const IO_ROUTE_MAX_HOPS: u8 = 8;

struct Edge {
    source: String,
    target: String,
    entry: IoEntryDescriptor,
}

/// 🏆️ Resolves the best route `from -> into` of at most `max_hops` (clamped to [`IO_ROUTE_MAX_HOPS`]) hops, ranked by highest
/// minimum fidelity, then fewest hops, then the byte-wise smallest sequence of visited coordinates. One breadth-first search per
/// fidelity level, so the cost is linear in the graph size. `None` when no such route exists or `from == into`.
pub fn best_io_route(entries: impl IntoIterator<Item = IoEntryDescriptor>, from: &ArtifactDialect, into: &ArtifactDialect, max_hops: u8) -> Option<IoRoute> {
    let max_hops = usize::from(max_hops.min(IO_ROUTE_MAX_HOPS));
    let (start, goal) = (from.to_coordinate(), into.to_coordinate());
    if start == goal {
        return None;
    }
    let edges: Vec<Edge> = entries.into_iter().map(|entry| Edge { source: entry.from.to_coordinate(), target: entry.into.to_coordinate(), entry }).collect();
    [IoFidelity::Exact, IoFidelity::Canonical, IoFidelity::Semantic, IoFidelity::Lossy].into_iter().find_map(|floor| route_at(&edges, &start, &goal, floor, max_hops))
}

fn route_at(edges: &[Edge], start: &str, goal: &str, floor: IoFidelity, max_hops: usize) -> Option<IoRoute> {
    let mut outgoing: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
    let mut incoming: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for edge in edges.iter().filter(|edge| edge.entry.fidelity.rank() >= floor.rank()) {
        outgoing.entry(&edge.source).or_default().push(edge);
        incoming.entry(&edge.target).or_default().push(&edge.source);
    }
    let mut distance = BTreeMap::from([(goal, 0usize)]);
    let mut queue = VecDeque::from([goal]);
    while let Some(node) = queue.pop_front() {
        let next = distance[node] + 1;
        if next > max_hops {
            break;
        }
        for &source in incoming.get(node).into_iter().flatten() {
            distance.entry(source).or_insert_with(|| {
                queue.push_back(source);
                next
            });
        }
    }
    let length = *distance.get(start)?;
    let mut node = start;
    let mut hops = Vec::with_capacity(length);
    for remaining in (0..length).rev() {
        let edge = outgoing.get(node)?.iter().filter(|edge| distance.get(edge.target.as_str()) == Some(&remaining)).min_by(|left, right| left.target.cmp(&right.target).then_with(|| right.entry.fidelity.rank().cmp(&left.entry.fidelity.rank())))?;
        hops.push(edge.entry.clone());
        node = &edge.target;
    }
    let fidelity = hops.iter().map(|hop| hop.fidelity).min_by_key(|fidelity| fidelity.rank())?;
    Some(IoRoute { hops, fidelity })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
