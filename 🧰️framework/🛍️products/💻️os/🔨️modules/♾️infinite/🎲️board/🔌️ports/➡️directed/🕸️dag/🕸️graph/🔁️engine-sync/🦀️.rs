//! 🔁️ Engine sync of the DAG graph: makes the board engine and the spatial indices hold the snapshot by writing only what differs, keyed by widget and wire ids. See [`super`].

use super::*;
use std::collections::HashSet;

impl DagGraphState {
    /// 🧽️ Drops everything the engine and the indices hold, so the next sync builds them anew.
    pub(super) fn forget_engine(&mut self) {
        let shared_inputs = self.engine.shared_inputs;
        self.engine = DagBoardEngine::new();
        self.engine.shared_inputs = shared_inputs;
        self.node_id_map.clear();
        self.handle_key_map.clear();
        self.handle_port_shape.clear();
        self.handle_port_visible.clear();
        self.edge_id_map.clear();
        self.edge_engine_ids.clear();
        self.edge_route_style.clear();
        let (facts, locale, work) = (std::mem::take(&mut self.scene.facts), self.scene.locale.take(), self.take_frame_work());
        self.scene = DagScene { facts, locale, ..Default::default() };
        self.scene.count(|held| *held = work);
    }

    /// 🔀️ Declares whether wires may close a loop and share an input port; a graph that is no dataflow draws every wire it has.
    pub fn set_free_wiring(&mut self, free: bool) {
        if self.engine.shared_inputs != free {
            self.engine.shared_inputs = free;
            self.sync_engine();
        }
    }

    /// 🔁️ Writes the difference between the snapshot and what the engine holds; a node or wire that did not change is left alone.
    pub fn sync_engine(&mut self) {
        self.clear_hover_ports();
        self.unscope_hits();
        self.engine.enforce_acyclic = !self.engine.shared_inputs;
        self.scene.epoch += 1;
        let epoch = self.scene.epoch;
        let mut next = self.scene.next_id.max(1);
        let mut unclaimed: HashMap<String, EdgeId> = HashMap::new();
        let mut strays: Vec<EdgeId> = Vec::new();
        for &eid in self.engine.edges.keys() {
            next = next.max(eid + 1);
            match self.edge_id_map.get(&eid) {
                Some(id) if !unclaimed.contains_key(id) => {
                    unclaimed.insert(id.clone(), eid);
                }
                _ => strays.push(eid),
            }
        }
        let count = self.host_snapshot.nodes.len();
        for node in &self.host_snapshot.nodes {
            if let Some(filed) = self.scene.nodes.get_mut(&node.id) {
                filed.seen = epoch;
                continue;
            }
            let key = self.scene.node_slots.claim();
            self.scene.nodes.insert(node.id.clone(), FiledNode { nid: next, key, spec: None, facts: None, ports: Vec::new(), handles: Vec::new(), seen: epoch });
            next += 1;
        }
        self.drop_unseen_nodes(epoch);
        next = next.max(count as u64 + 1).max(10);
        let mut touched: HashSet<NodeId> = HashSet::new();
        let mut moved: Vec<usize> = Vec::new();
        for idx in 0..count {
            let Some((nid, key)) = self.scene.nodes.get(&self.host_snapshot.nodes[idx].id).map(|filed| (filed.nid, filed.key)) else {
                continue;
            };
            if self.scene.node_slots.positions[key] != idx {
                self.scene.node_slots.positions[key] = idx;
                self.node_id_map.insert(nid, idx);
            }
            if self.sync_node(idx, &mut next) {
                touched.insert(nid);
                moved.push(idx);
            }
        }
        self.scene.node_count = count;
        let (refiled, mut next) = self.sync_wires(epoch, next.max(100), unclaimed, &touched);
        for eid in strays {
            self.remove_engine_edge(eid);
        }
        next = next.max(100);
        self.engine.set_next_edge_id(next);
        self.scene.next_id = next;
        for idx in moved {
            self.file_node(idx);
        }
        for eid in refiled {
            self.file_edge(eid);
        }
    }

    /// 📐️ Fits one node to its facts and writes it to the engine and the indices when its place, size or ports differ.
    pub(super) fn refit_node(&mut self, idx: usize) {
        let mut next = self.scene.next_id.max(1);
        let changed = self.sync_node(idx, &mut next);
        self.scene.next_id = next;
        self.engine.set_next_edge_id(next.max(100));
        if changed {
            self.reindex_node(idx);
        }
    }

    fn sync_node(&mut self, idx: usize, next: &mut u64) -> bool {
        let node = &mut self.host_snapshot.nodes[idx];
        let Some(filed) = self.scene.nodes.get_mut(&node.id) else {
            return false;
        };
        let facts = self.scene.facts.get(&node.id);
        let same = match filed.spec.as_ref() {
            Some(spec) if filed.facts.as_ref() == facts => {
                let held = (node.x, node.y, node.width, node.height);
                (node.x, node.y, node.width, node.height) = (spec.x, spec.y, spec.width, spec.height);
                let same = *node == *spec;
                (node.x, node.y) = (held.0, held.1);
                if !same {
                    (node.width, node.height) = (held.2, held.3);
                }
                same
            }
            _ => false,
        };
        if !same {
            fit_node_size_with(node, facts);
        }
        let nid = filed.nid;
        let held = self.engine.nodes.get(&nid);
        let present = held.is_some();
        let mut changed = !held.is_some_and(|held| (held.center.x, held.center.y, held.width, held.height) == (node.x, node.y, node.width, node.height));
        if changed {
            self.engine.create_rect_node(nid, node.x, node.y, node.width, node.height, true);
        }
        if !same || !present {
            let before: HashMap<(bool, String), HandleId> = std::mem::take(&mut filed.ports).into_iter().zip(std::mem::take(&mut filed.handles)).collect();
            let mut kept: HashSet<HandleId> = HashSet::new();
            for (input, ports) in [(true, node.inputs()), (false, node.outputs())] {
                for (port_idx, port) in ports.iter().enumerate() {
                    let found = before.get(&(input, port.id.clone())).copied();
                    let hid = found.unwrap_or_else(|| {
                        *next += 1;
                        *next - 1
                    });
                    let angle = io_node_rect_port_angle_for_node(node, port_idx, input);
                    let types = port_value_types(port);
                    let unchanged = self.engine.handles.get(&hid).is_some_and(|handle| handle.node_id == nid && handle.angle == angle && handle.value_types == types) && self.handle_port_shape.get(&hid) == Some(&port.shape) && self.handle_port_visible.get(&hid) == Some(&port.visible);
                    if !unchanged {
                        changed = true;
                        self.handle_key_map.insert(hid, format!("{}@{}", node.id, port.id));
                        self.handle_port_shape.insert(hid, port.shape);
                        self.handle_port_visible.insert(hid, port.visible);
                        self.engine.create_handle(hid, nid, angle);
                        if let Some(handle) = self.engine.handles.get_mut(&hid) {
                            handle.radius = DAG_HANDLE_WORLD_RADIUS;
                        }
                        self.engine.set_handle_role(hid, if input { HandleRole::Target } else { HandleRole::Source });
                        self.engine.set_handle_value_types(hid, types);
                    }
                    kept.insert(hid);
                    filed.ports.push((input, port.id.clone()));
                    filed.handles.push(hid);
                }
            }
            for hid in before.into_values().filter(|hid| !kept.contains(hid)) {
                changed = true;
                self.engine.handles.remove(&hid);
                self.handle_key_map.remove(&hid);
                self.handle_port_shape.remove(&hid);
                self.handle_port_visible.remove(&hid);
            }
        }
        if !same {
            filed.spec = Some(node.clone());
            filed.facts = facts.cloned();
            self.scene.rows.borrow_mut().remove(&node.id);
        }
        if changed {
            self.scene.count(|work| work.engine_nodes += 1);
        }
        changed
    }

    fn drop_unseen_nodes(&mut self, epoch: u64) {
        let gone: Vec<String> = self.scene.nodes.iter().filter(|(_, filed)| filed.seen != epoch).map(|(id, _)| id.clone()).collect();
        for id in gone {
            let Some(filed) = self.scene.nodes.remove(&id) else {
                continue;
            };
            for hid in filed.handles {
                self.engine.handles.remove(&hid);
                self.handle_key_map.remove(&hid);
                self.handle_port_shape.remove(&hid);
                self.handle_port_visible.remove(&hid);
            }
            self.engine.nodes.remove(&filed.nid);
            self.engine.selection.node_ids.remove(&filed.nid);
            if self.engine.hover == Some(filed.nid) {
                self.engine.hover = None;
            }
            self.node_id_map.remove(&filed.nid);
            self.scene.node_edges.remove(&filed.nid);
            self.unfile_boxes(Some(filed.key), None);
            self.scene.node_slots.release(filed.key);
            self.scene.rows.borrow_mut().remove(&id);
            self.scene.count(|work| work.engine_nodes += 1);
        }
    }

    fn port_handle(&self, node: &str, input: bool, port: &str) -> Option<(NodeId, HandleId)> {
        let filed = self.scene.nodes.get(node)?;
        let found = filed.ports.iter().position(|(side, id)| *side == input && id == port)?;
        Some((filed.nid, filed.handles[found]))
    }

    fn sync_wires(&mut self, epoch: u64, mut next: u64, mut unclaimed: HashMap<String, EdgeId>, touched: &HashSet<NodeId>) -> (Vec<EdgeId>, u64) {
        let existing: Vec<(String, String)> = self.host_snapshot.edges.iter().map(|edge| (dag_port_endpoint_parts(&edge.source).0, dag_port_endpoint_parts(&edge.target).0)).collect();
        let every_wire = self.engine.shared_inputs || acyclic_endpoints(&existing);
        let mut refiled = Vec::new();
        self.edge_engine_ids.clear();
        self.edge_engine_ids.resize(self.host_snapshot.edges.len(), None);
        for index in 0..self.host_snapshot.edges.len() {
            let edge = &self.host_snapshot.edges[index];
            let (source_node, source_port) = dag_port_endpoint_parts(&edge.source);
            let (target_node, target_port) = dag_port_endpoint_parts(&edge.target);
            if !every_wire && would_create_cycle(&existing, &source_node, &target_node) {
                continue;
            }
            let (Some((from, source)), Some((to, target))) = (self.port_handle(&source_node, false, &source_port), self.port_handle(&target_node, true, &target_port)) else {
                continue;
            };
            let (id, style) = (edge.id.clone(), edge.route_style);
            let held = unclaimed.get(&id).copied().filter(|eid| self.engine.edges.get(eid).is_some_and(|edge| (edge.source, edge.target) == (source, target)));
            let eid = match held {
                Some(eid) => {
                    unclaimed.remove(&id);
                    eid
                }
                None => {
                    next += 1;
                    self.engine.create_edge(next - 1, source, target);
                    self.edge_id_map.insert(next - 1, id);
                    next - 1
                }
            };
            let restyled = self.edge_route_style.get(&eid) != Some(&style);
            if restyled {
                self.edge_route_style.insert(eid, style);
            }
            let fresh = !self.scene.edges.contains_key(&eid);
            if fresh {
                let key = self.scene.edge_slots.claim();
                self.scene.edges.insert(eid, FiledEdge { key, ends: [from, to], seen: epoch });
                for nid in [from, to] {
                    let wires = self.scene.node_edges.entry(nid).or_default();
                    if wires.last() != Some(&eid) {
                        wires.push(eid);
                    }
                }
            }
            if let Some(filed) = self.scene.edges.get_mut(&eid) {
                filed.seen = epoch;
                let key = filed.key;
                self.scene.edge_slots.positions[key] = index;
            }
            self.edge_engine_ids[index] = Some(eid);
            if fresh || restyled || touched.contains(&from) || touched.contains(&to) {
                self.scene.count(|work| work.engine_edges += u64::from(fresh || restyled));
                refiled.push(eid);
            }
        }
        for eid in unclaimed.into_values() {
            self.remove_engine_edge(eid);
        }
        let gone: Vec<EdgeId> = self.scene.edges.iter().filter(|(_, filed)| filed.seen != epoch).map(|(&eid, _)| eid).collect();
        for eid in gone {
            self.remove_engine_edge(eid);
        }
        (refiled, next)
    }

    fn remove_engine_edge(&mut self, eid: EdgeId) {
        let held = self.engine.edges.remove(&eid).is_some();
        self.engine.edge_semantics.remove(&eid);
        self.engine.selection.edge_ids.remove(&eid);
        if self.engine.hover == Some(eid) {
            self.engine.hover = None;
        }
        self.edge_id_map.remove(&eid);
        self.edge_route_style.remove(&eid);
        let filed = self.scene.edges.remove(&eid);
        if held || filed.is_some() {
            self.scene.count(|work| work.engine_edges += 1);
        }
        let Some(filed) = filed else {
            return;
        };
        for nid in filed.ends {
            if let Some(wires) = self.scene.node_edges.get_mut(&nid) {
                wires.retain(|wire| *wire != eid);
            }
        }
        self.unfile_boxes(None, Some(filed.key));
        self.scene.edge_slots.release(filed.key);
    }
}

/// 🚫️ Whether the wires as a whole hold no cycle, decided once in linear time.
fn acyclic_endpoints(edges: &[(String, String)]) -> bool {
    let mut incoming: HashMap<&str, usize> = HashMap::new();
    let mut outgoing: HashMap<&str, Vec<&str>> = HashMap::new();
    for (source, target) in edges {
        incoming.entry(source.as_str()).or_insert(0);
        *incoming.entry(target.as_str()).or_insert(0) += 1;
        outgoing.entry(source.as_str()).or_default().push(target.as_str());
    }
    let mut ready: Vec<&str> = incoming.iter().filter(|(_, count)| **count == 0).map(|(node, _)| *node).collect();
    let mut remaining = incoming.len();
    while let Some(node) = ready.pop() {
        remaining -= 1;
        for target in outgoing.get(node).map_or(&[][..], Vec::as_slice) {
            if let Some(count) = incoming.get_mut(target) {
                *count -= 1;
                if *count == 0 {
                    ready.push(target);
                }
            }
        }
    }
    remaining == 0
}
