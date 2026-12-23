//! 🧲️ Graph state selection and engine rebuild of the DAG graph: widget positions, selection, hover, port insert hits, layout rebuilds and the engine edge sync. See [`super`].

use super::*;

impl DagGraphState {
    /// 📍️ Sets a snapshot widget position in both the snapshot and engine snapshots.
    pub fn set_widget_position(&mut self, widget_id: &str, x: f64, y: f64) -> Result<(), DagError> {
        let idx = self.node_index(widget_id).ok_or_else(|| DagError::UnknownWidget(widget_id.to_string()))?;
        self.host_snapshot.nodes[idx].x = x;
        self.host_snapshot.nodes[idx].y = y;
        let Some(nid) = self.engine_node_id_for_index(idx) else {
            return Ok(());
        };
        if let Some(node) = self.engine.nodes.get_mut(&nid) {
            node.center = canvas::Point::new(x, y);
        }
        self.reindex_node(idx);
        Ok(())
    }

    /// 🗑️ Deletes the current selection from the snapshot.
    pub fn delete_selected(&mut self) {
        let widget_ids = self.selected_node_ids();
        self.engine.delete_selection();
        self.host_snapshot.nodes.retain(|node| !widget_ids.contains(&node.id));
        self.sync_edges_from_engine();
        self.sync_engine();
    }

    /// ⌨️ Selects every snapshot node id.
    pub fn select_all_node_ids(&self) -> Vec<String> {
        self.host_snapshot.nodes.iter().map(|node| node.id.clone()).collect()
    }

    pub fn select_all(&mut self) {
        self.engine.select_all();
    }

    /// 🖱️ Sets hover to a snapshot widget id, or clears hover.
    pub fn set_hover(&mut self,widget_id:Option<&str>) {
        self.clear_hover_ports();
        self.engine.hover=widget_id.and_then(|id|self.node_id_for_widget_id(id).or_else(||self.hover_edge_engine_id(id)));
    }

    /// 🪢️ Applies a wire hover independently of the widget id namespace.
    pub fn set_hover_edge(&mut self,edge_id:Option<&str>) {
        self.clear_hover_ports();
        self.engine.hover=edge_id.and_then(|id|self.hover_edge_engine_id(id));
    }

    fn hover_edge_engine_id(&self,id:&str) -> Option<EdgeId> {
        let index=self.host_snapshot.edges.iter().position(|edge|edge.id==id)?;
        self.edge_engine_ids.get(index).copied().flatten()
    }

    /// 🎯️ Hit-tests variadic `+` controls; returns side, node id, and insert index.
    pub fn port_insert_hit(&self, world_x: f64, world_y: f64, zoom: f64) -> Option<(DagPortSide, String, usize)> {
        if zoom < DAG_VARIADIC_PLUS_ZOOM_THRESHOLD {
            return None;
        }
        for node in self.nodes_near(world_x, world_y, DAG_HANDLE_WORLD_RADIUS * 3.0).into_iter().rev().filter_map(|idx| self.host_snapshot.nodes.get(idx)) {
            if node.variadic_inputs() {
                let inputs = node.inputs();
                let hw = node.width * 0.5;
                let row = inputs.len() + DAG_COMPUTATION_HEADER_ROWS;
                let (x0, y0, hit_x1, y1) = {
                    let (x0, y0, _x1, y1) = channel_row_bounds(node, row);
                    (x0, y0, node.x - hw * 0.5, y1)
                };
                if point_in_rect(world_x, world_y, x0, y0, hit_x1, y1) {
                    return Some((DagPortSide::Input, node.id.clone(), inputs.len()));
                }
            }
            if node.variadic_outputs() {
                let outputs = node.outputs();
                let row = outputs.len() + DAG_COMPUTATION_HEADER_ROWS;
                let (x0, y0, x1, y1) = channel_row_bounds(node, row);
                let hit_x0 = computation_output_column_x_bounds(node).map_or(x0, |(left, _)| left);
                if point_in_rect(world_x, world_y, hit_x0, y0, x1, y1) {
                    return Some((DagPortSide::Output, node.id.clone(), outputs.len()));
                }
            }
        }
        None
    }

    /// 🔗️ World-space proximity radius for channel auto-connect; `0` disables snapping.
    pub fn set_proximity_distance(&mut self, world: f64) {
        self.engine.proximity_distance_world = world.max(0.0);
    }

    pub fn host_snapshot_json(&self) -> Result<String, DagError> {
        Ok(semio_framework_pack_json::to_json_string(&self.host_snapshot))
    }

    /// 🌳️ Recomputes node positions from the current graph using layered tree layout.
    pub fn reorganize(&mut self, opts: &DagLayoutOptions,control:&mut LayoutControl<'_>) -> Result<(), DagError> {
        apply_dag_layout(&mut self.host_snapshot,opts,control)?;
        self.sync_engine();
        Ok(())
    }

    /// 🏗️ Builds the engine anew from the snapshot, for opening a graph; edits use [`Self::sync_engine`].
    pub fn rebuild_engine_with_layout(&mut self, apply_layout: bool) {
        self.forget_engine();
        if apply_layout {
            for node in &mut self.host_snapshot.nodes {
                fit_node_size_with(node, self.scene.facts.get(&node.id));
            }
            let mut progress=|_|true;let mut control=LayoutControl::new(100_000_000,&mut progress);
            let _=apply_dag_layout(&mut self.host_snapshot,&DagLayoutOptions::default(),&mut control);
        }
        self.sync_engine();
        self.engine.set_camera(self.host_snapshot.camera.x, self.host_snapshot.camera.y, self.host_snapshot.camera.zoom);
    }

    pub fn node_spec_for_paint<'a>(&'a self, idx: usize, node: &'a DagNodeSpec) -> std::borrow::Cow<'a, DagNodeSpec> {
        let Some(nid) = self.engine_node_id_for_index(idx) else {
            return std::borrow::Cow::Borrowed(node);
        };
        let Some(engine_node) = self.engine.nodes.get(&nid) else {
            return std::borrow::Cow::Borrowed(node);
        };
        if (engine_node.center.x - node.x).abs() < 1e-9 && (engine_node.center.y - node.y).abs() < 1e-9 {
            return std::borrow::Cow::Borrowed(node);
        }
        let mut synced = node.clone();
        synced.x = engine_node.center.x;
        synced.y = engine_node.center.y;
        std::borrow::Cow::Owned(synced)
    }

    pub fn sync_edges_from_engine(&mut self) {
        let existing_ids = std::cell::LazyCell::new(|| self.host_snapshot.edges.iter().map(|edge| edge.id.as_str()).collect::<std::collections::HashSet<_>>());
        let mut edges = Vec::with_capacity(self.engine.edges.len());
        let mut edge_engine_ids = Vec::with_capacity(self.engine.edges.len());
        let mut order: Vec<EdgeId> = self.edge_engine_ids.iter().flatten().copied().filter(|eid| self.engine.edges.get(eid).is_some()).collect();
        let filed: std::collections::HashSet<EdgeId> = order.iter().copied().collect();
        order.extend(self.engine.edges.keys().copied().filter(|eid| !filed.contains(eid)));
        for (eid, edge) in order.iter().filter_map(|eid| self.engine.edges.get(eid).map(|edge| (eid, edge))) {
            let Some(source) = self.channel_view(edge.source).map(|channel| semio_os_infinite_directed_presentation::dag_endpoint(channel.widget_id, channel.port)) else {
                continue;
            };
            let Some(target) = self.channel_view(edge.target).map(|channel| semio_os_infinite_directed_presentation::dag_endpoint(channel.widget_id, channel.port)) else {
                continue;
            };
            let id = self.edge_id_map.get(eid).cloned().unwrap_or_else(|| {
                let mut id = format!("e{eid}");
                while existing_ids.contains(id.as_str()) { id.push('-'); }
                id
            });
            self.edge_id_map.insert(*eid, id.clone());
            edges.push(DagHostSnapshotEdge { id, source, target, ..Default::default() });
            edge_engine_ids.push(Some(*eid));
        }
        drop(existing_ids);
        self.host_snapshot.edges = edges;
        self.edge_engine_ids = edge_engine_ids;
    }

    pub fn set_camera(&mut self, x: f64, y: f64, zoom: f64) {
        let zoom = if zoom.is_finite() { zoom.clamp(ui_styling::metrics::camera::ZOOM_MIN, ui_styling::metrics::camera::FLOW_ZOOM_MAX) } else { 1.0 };
        self.host_snapshot.camera = DagCamera { x, y, zoom };
        self.engine.set_camera(x, y, zoom);
    }
}
