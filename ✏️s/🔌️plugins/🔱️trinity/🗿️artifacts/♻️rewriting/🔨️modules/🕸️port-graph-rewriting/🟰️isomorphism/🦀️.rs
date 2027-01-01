//! 🟰️ A bounded, resumable isomorphism check of two port graphs that agree in size and structural hash.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::graph::PortGraph;
use crate::model::{Edge, Node, Port};

struct Level {
    node: String,
    parent: Option<String>,
    cursor: Option<(String, String)>,
    image: Option<String>,
}

enum Phase {
    Classes(Option<String>),
    Order { root: Option<String>, queue: VecDeque<String>, placed: BTreeSet<String>, link: Option<(String, String)> },
    Search,
}

pub(crate) struct Isomorphism {
    counted: u8,
    bound: usize,
    classes: BTreeMap<u64, BTreeSet<String>>,
    levels: Vec<Level>,
    depth: usize,
    map: BTreeMap<String, String>,
    used: BTreeSet<String>,
    phase: Phase,
}

/// 👯️ Whether two nodes agree in everything but their id, fields outside the `counted` mask ignored.
pub(crate) fn same_node(left: &Node, right: &Node, counted: u8) -> bool {
    let sorted = |ports: &[Port]| {
        let mut ports: Vec<&Port> = ports.iter().collect();
        ports.sort_by(|a, b| a.id.cmp(&b.id));
        ports.into_iter().cloned().collect::<Vec<_>>()
    };
    let skips = |field: u8| counted & (1 << field) == 0;
    left.kind == right.kind
        && (skips(0) || left.name == right.name)
        && (skips(1) || left.x == right.x)
        && (skips(2) || left.y == right.y)
        && (skips(3) || left.width == right.width)
        && (skips(4) || left.height == right.height)
        && left.properties == right.properties
        && sorted(&left.ports) == sorted(&right.ports)
}

fn between<'a>(graph: &'a PortGraph, from: &str, to: &str) -> Vec<&'a Edge> {
    let mut edges = Vec::new();
    let mut after = (to.to_string(), String::new());
    while let Some((other, id)) = graph.next_link(from, None, Some(&after)).filter(|(other, _)| *other == to) {
        after = (other.to_string(), id.to_string());
        edges.extend(graph.edge(id));
    }
    edges
}

impl Isomorphism {
    pub(crate) fn new(bound: u32, counted: u8) -> Self {
        Self { counted, bound: bound as usize, classes: BTreeMap::new(), levels: Vec::new(), depth: 0, map: BTreeMap::new(), used: BTreeSet::new(), phase: Phase::Classes(None) }
    }

    /// ⏱️ One unit of work: the answer once known, and the units spent. Running out of the bound answers `false`.
    pub(crate) fn tick(&mut self, left: &PortGraph, right: &PortGraph) -> (Option<bool>, usize) {
        if self.bound == 0 {
            return (Some(false), 1);
        }
        let (answer, cost) = self.work(left, right);
        self.bound = self.bound.saturating_sub(cost);
        (answer, cost)
    }

    fn work(&mut self, left: &PortGraph, right: &PortGraph) -> (Option<bool>, usize) {
        match &mut self.phase {
            Phase::Classes(cursor) => {
                match right.next_node(None, cursor.as_deref()).map(str::to_string) {
                    Some(id) => {
                        self.classes.entry(right.node_hash(&id)).or_default().insert(id.clone());
                        *cursor = Some(id);
                    }
                    None => self.phase = Phase::Order { root: None, queue: VecDeque::new(), placed: BTreeSet::new(), link: None },
                }
                (None, 1)
            }
            Phase::Order { root, queue, placed, link } => {
                if let Some(node) = queue.front().cloned() {
                    match left.next_link(&node, None, link.as_ref()).map(|(other, edge)| (other.to_string(), edge.to_string())) {
                        Some((other, edge)) => {
                            if placed.insert(other.clone()) {
                                self.levels.push(Level { node: other.clone(), parent: Some(node), cursor: None, image: None });
                                queue.push_back(other.clone());
                            }
                            *link = Some((other, edge));
                        }
                        None => {
                            queue.pop_front();
                            *link = None;
                        }
                    }
                } else if let Some(id) = left.next_node(None, root.as_deref()).map(str::to_string) {
                    if placed.insert(id.clone()) {
                        self.levels.push(Level { node: id.clone(), parent: None, cursor: None, image: None });
                        queue.push_back(id.clone());
                    }
                    *root = Some(id);
                } else {
                    self.phase = Phase::Search;
                }
                (None, 1)
            }
            Phase::Search => self.search(left, right),
        }
    }

    fn search(&mut self, left: &PortGraph, right: &PortGraph) -> (Option<bool>, usize) {
        if self.depth == self.levels.len() {
            return (Some(true), 1);
        }
        let level = &mut self.levels[self.depth];
        if let Some(image) = level.image.take() {
            self.used.remove(&image);
            self.map.remove(&level.node);
        }
        let hash = left.node_hash(&level.node);
        let candidate = match &level.parent {
            Some(parent) => right.next_link(&self.map[parent], None, level.cursor.as_ref()).map(|(other, edge)| (other.to_string(), edge.to_string())),
            None => self.classes.get(&hash).and_then(|class| {
                let after = level.cursor.as_ref().map_or(std::ops::Bound::Unbounded, |cursor| std::ops::Bound::Excluded(cursor.0.as_str()));
                class.range::<str, _>((after, std::ops::Bound::Unbounded)).next().map(|id| (id.clone(), String::new()))
            }),
        };
        let Some(candidate) = candidate else {
            level.cursor = None;
            if self.depth == 0 {
                return (Some(false), 1);
            }
            self.depth -= 1;
            return (None, 1);
        };
        level.cursor = Some(candidate.clone());
        let (node, image) = (level.node.clone(), candidate.0);
        let cost = 1 + left.degree(&node);
        if self.used.contains(&image) || right.node_hash(&image) != hash || left.degree(&node) != right.degree(&image) {
            return (None, 1);
        }
        if !left.node(&node).zip(right.node(&image)).is_some_and(|(a, b)| same_node(a, b, self.counted)) {
            return (None, cost);
        }
        self.map.insert(node.clone(), image.clone());
        if self.edges_agree(left, right, &node, &image) {
            self.levels[self.depth].image = Some(image.clone());
            self.used.insert(image);
            self.depth += 1;
        } else {
            self.map.remove(&node);
        }
        (None, cost)
    }

    fn edges_agree(&self, left: &PortGraph, right: &PortGraph, node: &str, image: &str) -> bool {
        let mut after: Option<(String, String)> = None;
        let mut checked = None;
        while let Some((other, edge)) = left.next_link(node, None, after.as_ref()).map(|(other, edge)| (other.to_string(), edge.to_string())) {
            after = Some((other.clone(), edge));
            if checked.as_ref() == Some(&other) {
                continue;
            }
            let Some(mapped) = self.map.get(&other) else { continue };
            let mine = between(left, node, &other);
            let mut theirs = between(right, image, mapped);
            if mine.len() != theirs.len() {
                return false;
            }
            for edge in mine {
                let found = theirs.iter().position(|candidate| {
                    candidate.kind == edge.kind
                        && candidate.label == edge.label
                        && candidate.properties == edge.properties
                        && candidate.source.port == edge.source.port
                        && candidate.target.port == edge.target.port
                        && (candidate.source.node == *image) == (edge.source.node == node)
                        && (candidate.target.node == *image) == (edge.target.node == node)
                });
                let Some(found) = found else { return false };
                theirs.swap_remove(found);
            }
            checked = Some(other);
        }
        true
    }
}
