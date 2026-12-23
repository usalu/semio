//! 🗂️ The scene index of the DAG graph: which nodes, wires and ports lie where, the facts a host added, the laid out rows of each node and the counters of what a frame touched. See [`super`].

use super::*;
use std::cell::{Cell, RefCell};

const DAG_HIT_REACH_WORLD: f64 = DAG_HANDLE_WORLD_RADIUS * 3.0;

/// 🧮️ How much a host has painted and published since the counters were last taken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DagFrameWork {
    pub nodes: u64,
    pub edges: u64,
    pub handles: u64,
    pub layouts: u64,
    pub facts: u64,
    /// 🧱️ Engine nodes created, moved, reshaped or removed.
    pub engine_nodes: u64,
    /// 🪢️ Engine wires created, restyled or removed.
    pub engine_edges: u64,
    /// 📍️ Boxes filed anew in the spatial indices.
    pub filings: u64,
    /// 🚚️ Node positions copied from the engine into the document.
    pub positions: u64,
}

/// 🔑️ Everything the rows of one node depend on besides its position.
#[derive(Clone, PartialEq)]
struct RowKey {
    node: DagNodeSpec,
    zoom: u64,
    pinned: Option<DagDrawLod>,
    reduced_motion: bool,
    status: DagNodeEvalStatusKind,
    ghost: bool,
    attention: bool,
}

pub(super) struct CachedRows {
    key: RowKey,
    rows: Vec<DagTextRow>,
}

/// 🗂️ Spatial indices, adjacency, host facts and layout cache of one graph.
#[derive(Default)]
pub struct DagScene {
    pub facts: HashMap<String, DagNodeFacts>,
    /// 🌐️ The language the facts were written in; `None` until the host is told one.
    pub locale: Option<String>,
    pub(super) node_boxes: DagSpatialIndex,
    pub(super) edge_boxes: DagSpatialIndex,
    pub(super) nodes: HashMap<String, FiledNode>,
    pub(super) edges: HashMap<EdgeId, FiledEdge>,
    pub(super) node_slots: DagSlots,
    pub(super) edge_slots: DagSlots,
    pub(super) node_edges: HashMap<NodeId, Vec<EdgeId>>,
    pub(super) node_count: usize,
    pub(super) next_id: u64,
    pub(super) epoch: u64,
    pub(super) rows: RefCell<HashMap<String, CachedRows>>,
    pub(super) work: Cell<DagFrameWork>,
}

/// 🎰️ Small reusable keys for the spatial indices and where each one's item lies in the snapshot.
#[derive(Default)]
pub(super) struct DagSlots {
    pub(super) positions: Vec<usize>,
    free: Vec<usize>,
}

impl DagSlots {
    pub(super) fn claim(&mut self) -> usize {
        self.free.pop().unwrap_or_else(|| {
            self.positions.push(usize::MAX);
            self.positions.len() - 1
        })
    }

    pub(super) fn release(&mut self, key: usize) {
        self.positions[key] = usize::MAX;
        self.free.push(key);
    }

    fn resolve(&self, keys: &mut [usize]) {
        for key in keys.iter_mut() {
            *key = self.positions.get(*key).copied().unwrap_or(usize::MAX);
        }
        keys.sort_unstable();
    }
}

/// 🧷️ What the engine holds for one node.
pub(super) struct FiledNode {
    pub(super) nid: NodeId,
    pub(super) key: usize,
    pub(super) spec: Option<DagNodeSpec>,
    pub(super) facts: Option<DagNodeFacts>,
    pub(super) ports: Vec<(bool, String)>,
    pub(super) handles: Vec<HandleId>,
    pub(super) seen: u64,
}

/// 🧵️ What the engine holds for one wire.
pub(super) struct FiledEdge {
    pub(super) key: usize,
    pub(super) ends: [NodeId; 2],
    pub(super) seen: u64,
}

impl DagScene {
    /// 📇️ Snapshot index of a node, as filed at the last engine sync.
    pub fn slot_of(&self, widget_id: &str) -> Option<usize> {
        self.nodes.get(widget_id).and_then(|filed| self.node_slots.positions.get(filed.key).copied()).filter(|&idx| idx != usize::MAX)
    }

    pub(super) fn count(&self, change: impl FnOnce(&mut DagFrameWork)) {
        let mut work = self.work.get();
        change(&mut work);
        self.work.set(work);
    }
}

impl DagGraphState {
    /// 📍️ Files one node and the wires at its ports anew after it moved or changed size.
    pub fn reindex_node(&mut self, idx: usize) {
        self.file_node(idx);
        let Some(nid) = self.engine_node_id_for_index(idx) else {
            return;
        };
        for eid in self.scene.node_edges.get(&nid).cloned().unwrap_or_default() {
            self.file_edge(eid);
        }
    }

    pub(super) fn file_node(&mut self, idx: usize) {
        let Some(key) = self.host_snapshot.nodes.get(idx).and_then(|node| self.scene.nodes.get(&node.id)).map(|filed| filed.key) else {
            return;
        };
        let Some(node) = self.engine_node_id_for_index(idx).and_then(|nid| self.engine.nodes.get(&nid)) else {
            return;
        };
        let (half_w, half_h) = (node.width * 0.5 + DAG_HANDLE_WORLD_RADIUS * 3.0, node.height * 0.5);
        let rect = [node.center.x - half_w, node.center.y - half_h, node.center.x + half_w, node.center.y + half_h];
        if self.scene.node_boxes.item_box(key) != Some(rect) {
            self.scene.node_boxes.set(key, rect);
            self.scene.count(|work| work.filings += 1);
        }
    }

    pub(super) fn file_edge(&mut self, eid: EdgeId) {
        let Some(key) = self.scene.edges.get(&eid).map(|filed| filed.key) else {
            return;
        };
        let Some(curve) = self.engine.edge_curve(eid) else {
            self.scene.edge_boxes.remove(key);
            return;
        };
        let points = [curve.p0, curve.p1, curve.p2, curve.p3];
        let fold = |value: fn(&canvas::Point) -> f64| points.iter().map(value).fold((f64::INFINITY, f64::NEG_INFINITY), |found, next| (found.0.min(next), found.1.max(next)));
        let ((x0, x1), (y0, y1)) = (fold(|point| point.x), fold(|point| point.y));
        let pad = if self.edge_route_style.get(&eid) == Some(&EdgeRouteStyle::SharpSz) { DAG_INDEX_CELL * 0.5 } else { 2.0 };
        let rect = [x0 - pad, y0 - pad, x1 + pad, y1 + pad];
        if self.scene.edge_boxes.item_box(key) != Some(rect) {
            self.scene.edge_boxes.set(key, rect);
            self.scene.count(|work| work.filings += 1);
        }
    }

    pub(super) fn unfile_boxes(&mut self, node: Option<usize>, edge: Option<usize>) {
        if let Some(key) = node {
            self.scene.node_boxes.remove(key);
        }
        if let Some(key) = edge {
            self.scene.edge_boxes.remove(key);
        }
    }

    fn query_nodes(&self, rect: [f64; 4], out: &mut Vec<usize>) {
        self.scene.node_boxes.query(rect, out);
        self.scene.node_slots.resolve(out);
    }

    fn query_edges(&self, rect: [f64; 4], out: &mut Vec<usize>) {
        self.scene.edge_boxes.query(rect, out);
        self.scene.edge_slots.resolve(out);
    }

    /// 🔎️ Snapshot index of a node: looked up in the index, searched only while the index is behind the snapshot.
    pub fn node_index(&self, widget_id: &str) -> Option<usize> {
        let nodes = &self.host_snapshot.nodes;
        self.scene.slot_of(widget_id).filter(|&slot| nodes.get(slot).is_some_and(|node| node.id == widget_id)).or_else(|| nodes.iter().position(|node| node.id == widget_id))
    }

    /// 👁️ Indices of the nodes touching the world rect, in paint order; every node while the index is behind the snapshot.
    pub fn visible_nodes(&self, rect: [f64; 4], out: &mut Vec<usize>) {
        if self.scene.node_count != self.host_snapshot.nodes.len() {
            out.clear();
            out.extend(0..self.host_snapshot.nodes.len());
        } else {
            self.query_nodes(rect, out);
        }
        self.scene.count(|work| work.nodes += out.len() as u64);
    }

    /// 👁️ Snapshot indices of the wires touching the world rect.
    pub fn visible_edges(&self, rect: [f64; 4], out: &mut Vec<usize>) {
        self.query_edges(rect, out);
        self.scene.count(|work| work.edges += out.len() as u64);
    }

    /// 📍️ Indices of the nodes within `reach` world units of a point, in paint order; every node while the index is behind the snapshot.
    pub fn nodes_near(&self, world_x: f64, world_y: f64, reach: f64) -> Vec<usize> {
        if self.scene.node_count != self.host_snapshot.nodes.len() {
            return (0..self.host_snapshot.nodes.len()).collect();
        }
        let mut out = Vec::new();
        self.query_nodes([world_x - reach, world_y - reach, world_x + reach, world_y + reach], &mut out);
        out
    }

    /// 🎯️ Narrows the engine's pointer hit tests to what the index files around a point, until [`Self::unscope_hits`].
    pub fn scope_hits(&mut self, world_x: f64, world_y: f64) {
        if self.scene.node_count != self.host_snapshot.nodes.len() {
            self.unscope_hits();
            return;
        }
        let reach = self.engine.proximity_distance_world + DAG_HIT_REACH_WORLD;
        let rect = [world_x - reach, world_y - reach, world_x + reach, world_y + reach];
        let mut nodes = Vec::new();
        self.query_nodes(rect, &mut nodes);
        let mut edges = Vec::new();
        self.query_edges(rect, &mut edges);
        self.engine.hit_nodes = nodes.iter().filter_map(|&idx| self.engine_node_id_for_index(idx)).collect();
        self.engine.hit_handles = nodes.iter().flat_map(|&idx| self.filed_handles(idx).iter().copied()).collect();
        self.engine.hit_edges = edges.iter().filter_map(|&idx| self.edge_engine_ids.get(idx).copied().flatten()).collect();
        self.engine.hit_nodes.sort_unstable();
        self.engine.hit_handles.sort_unstable();
        self.engine.hit_edges.sort_unstable();
        self.engine.hit_scoped = true;
    }

    /// 🎯️ Lets pointer hit tests see the whole graph again.
    pub fn unscope_hits(&mut self) {
        self.engine.hit_scoped = false;
        self.engine.hit_nodes.clear();
        self.engine.hit_handles.clear();
        self.engine.hit_edges.clear();
    }

    /// 🪢️ The wire end within `reach` world units of a point and the side of the node it sits on.
    pub fn wire_end_hit(&self, world_x: f64, world_y: f64, reach: f64) -> Option<(usize, DagPortSide)> {
        let mut edges = Vec::new();
        self.query_edges([world_x - reach, world_y - reach, world_x + reach, world_y + reach], &mut edges);
        let mut best: Option<(f64, usize, DagPortSide)> = None;
        for edge_index in edges {
            let Some(curve) = self.edge_engine_ids.get(edge_index).copied().flatten().and_then(|eid| self.engine.edge_curve(eid)) else {
                continue;
            };
            for (end, side) in [(curve.p0, DagPortSide::Output), (curve.p3, DagPortSide::Input)] {
                let distance = (end.x - world_x).hypot(end.y - world_y);
                if distance <= reach && best.as_ref().is_none_or(|(found, _, _)| distance <= *found) {
                    best = Some((distance, edge_index, side));
                }
            }
        }
        best.map(|(_, edge_index, side)| (edge_index, side))
    }

    /// 🔌️ Engine handles of the node at `idx`.
    pub fn node_handles(&self, idx: usize) -> &[HandleId] {
        let handles = self.filed_handles(idx);
        self.scene.count(|work| work.handles += handles.len() as u64);
        handles
    }

    fn filed_handles(&self, idx: usize) -> &[HandleId] {
        self.host_snapshot.nodes.get(idx).and_then(|node| self.scene.nodes.get(&node.id)).map_or(&[][..], |filed| filed.handles.as_slice())
    }

    /// 🏷️ The rows of one node, laid out again only when something but its position changed.
    #[allow(clippy::too_many_arguments, reason = "one positional argument per input of a row layout")]
    pub fn node_rows(&self, node: &DagNodeSpec, zoom: f64, pinned: Option<DagDrawLod>, reduced_motion: bool, status: DagNodeEvalStatusKind, ghost: bool, attention: bool) -> Vec<DagTextRow> {
        let mut centred = node.clone();
        (centred.x, centred.y) = (0.0, 0.0);
        let key = RowKey { node: centred, zoom: zoom.to_bits(), pinned, reduced_motion, status, ghost, attention };
        let slot = if ghost { String::new() } else { node.id.clone() };
        let mut cache = self.scene.rows.borrow_mut();
        let found = match cache.get(&slot) {
            Some(found) if found.key == key => found,
            _ => {
                self.scene.count(|work| work.layouts += 1);
                let rows = dag_rows_at_zoom(DagRowInput { node: &key.node, facts: self.scene.facts.get(&node.id), level: DagDrawLod::Normal, zoom, status, ghost, attention }, pinned, reduced_motion);
                cache.insert(slot.clone(), CachedRows { key, rows });
                &cache[&slot]
            }
        };
        let mut rows = found.rows.clone();
        for row in &mut rows {
            row.x += node.x;
            row.y += node.y;
        }
        rows
    }

    /// 🧮️ Takes the counters of what was painted and published since the last call.
    pub fn take_frame_work(&self) -> DagFrameWork {
        self.scene.work.replace(DagFrameWork::default())
    }

    /// 🧾️ Sets or clears what the host knows about one node; the node takes its new size when the facts ask for another.
    pub fn set_node_facts(&mut self, widget_id: &str, facts: Option<DagNodeFacts>) {
        match facts {
            Some(facts) => {
                if self.scene.facts.get(widget_id) == Some(&facts) {
                    return;
                }
                self.scene.facts.insert(widget_id.to_string(), facts);
            }
            None => {
                if self.scene.facts.remove(widget_id).is_none() {
                    return;
                }
            }
        }
        self.scene.count(|work| work.facts += 1);
        self.scene.rows.borrow_mut().remove(widget_id);
        if let Some(idx) = self.scene.slot_of(widget_id).filter(|&idx| self.host_snapshot.nodes.get(idx).is_some_and(|node| node.id == widget_id)) {
            self.refit_node(idx);
        }
    }

    /// 🧾️ Replaces what the host knows about every node at once, resizing only the nodes whose facts ask for it.
    pub fn set_all_node_facts(&mut self, facts: impl IntoIterator<Item = (String, DagNodeFacts)>) {
        let before = std::mem::replace(&mut self.scene.facts, facts.into_iter().collect());
        let written = self.scene.facts.iter().filter(|(id, facts)| before.get(*id) != Some(*facts)).map(|(id, _)| id);
        let cleared = before.keys().filter(|id| !self.scene.facts.contains_key(*id));
        let mut changed = 0;
        for id in written.chain(cleared) {
            self.scene.rows.borrow_mut().remove(id);
            changed += 1;
        }
        self.scene.count(|work| work.facts += changed);
        self.sync_engine();
    }

    /// 🫳️ The one offset that moves a dropped group off every node it covers; zero when it covers none.
    pub fn drop_offset(&self, moved: &[(usize, f64, f64)]) -> (f64, f64) {
        let size = |idx: usize| self.host_snapshot.nodes.get(idx).map(|node| (node.width, node.height));
        let obstacles: Vec<(f64, f64, f64, f64)> = self.host_snapshot.nodes.iter().enumerate().filter(|(idx, _)| !moved.iter().any(|(other, _, _)| other == idx)).map(|(_, node)| (node.x, node.y, node.width, node.height)).collect();
        let boxes: Vec<(f64, f64, f64, f64)> = moved.iter().filter_map(|&(idx, x, y)| size(idx).map(|(w, h)| (x, y, w, h))).collect();
        let covers = |a: &(f64, f64, f64, f64), b: &(f64, f64, f64, f64)| (a.0 - b.0).abs() < (a.2 + b.2) * 0.5 && (a.1 - b.1).abs() < (a.3 + b.3) * 0.5;
        if !boxes.iter().any(|node| obstacles.iter().any(|other| covers(node, other))) {
            return (0.0, 0.0);
        }
        let x0 = boxes.iter().map(|b| b.0 - b.2 * 0.5).fold(f64::INFINITY, f64::min);
        let y0 = boxes.iter().map(|b| b.1 - b.3 * 0.5).fold(f64::INFINITY, f64::min);
        let x1 = boxes.iter().map(|b| b.0 + b.2 * 0.5).fold(f64::NEG_INFINITY, f64::max);
        let y1 = boxes.iter().map(|b| b.1 + b.3 * 0.5).fold(f64::NEG_INFINITY, f64::max);
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (x, y) = dag_nearest_free_position(&obstacles, cx, cy, x1 - x0, y1 - y0);
        (x - cx, y - cy)
    }

    /// 📍️ The position nearest to the node's own at which it covers no other node.
    pub fn free_position(&self, idx: usize, ignored: &[usize]) -> Option<(f64, f64)> {
        let node = self.host_snapshot.nodes.get(idx)?;
        let obstacles: Vec<(f64, f64, f64, f64)> = self.host_snapshot.nodes.iter().enumerate().filter(|(other, _)| *other != idx && !ignored.contains(other)).map(|(_, other)| (other.x, other.y, other.width, other.height)).collect();
        Some(dag_nearest_free_position(&obstacles, node.x, node.y, node.width, node.height))
    }
}
