//! 🏠️ Host core impl of the DAG host: the large host method block with construction, loading and graph access. See [`super`].

use super::*;
use crate::node_visual_paint::faded;
use crate::paint_state_and_palette::{frame_mix, level_share, node_frame_rows, visible_world_rect};

// #region 🔖️DagHost
impl DagHost {
    pub fn pointer_move(&mut self, x: f64, y: f64) {
        self.pointer_move_screen(x, y, false, false, false);
    }

    pub fn pointer_move_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.graph.clear_hover_ports();
        if let Some((ox, oy)) = self.minimap.minimap_widget_drag {
            if let Some(layout) = minimap_widget_layout(&self.graph, &self.minimap, self.viewport.width, self.viewport.height) {
                let (wx, wy) = minimap_widget_screen_to_world(&layout, sx, sy);
                let zoom = self.graph.host_snapshot.camera.zoom;
                self.graph.set_camera(wx + ox, wy + oy, zoom);
                self.viewport.last_screen_x = sx;
                self.viewport.last_screen_y = sy;
                return;
            }
        }
        if let Some((start_sx, start_sy, cam_x, cam_y)) = self.viewport.pan_anchor {
            let zoom = self.graph.host_snapshot.camera.zoom.max(1e-9);
            let dx = (sx - start_sx) / zoom;
            let dy = (sy - start_sy) / zoom;
            self.graph.set_camera(cam_x - dx, cam_y - dy, zoom);
            self.viewport.last_screen_x = sx;
            self.viewport.last_screen_y = sy;
            return;
        }
        let minimap_hovered = minimap_widget_pointer_hit(&self.viewport, &self.graph, &self.minimap, sx, sy).is_some();
        self.minimap.minimap_widget_hovered = minimap_hovered;
        if minimap_hovered {
            self.viewport.last_screen_x = sx;
            self.viewport.last_screen_y = sy;
            return;
        }
        sync_connection_hit_picking_for_lod(&mut self.viewport, &mut self.graph);
        self.viewport.last_screen_x = sx;
        self.viewport.last_screen_y = sy;
        let world = screen_to_world_point(&self.viewport, &self.graph, sx, sy);
        if let Some(idx) = self.pointer.widget_drag {
            set_slider_value_from_x(&mut self.graph.host_snapshot.nodes[idx], world.x);
            return;
        }
        let (hit_x, hit_y) = connection_hit_world_while_wiring(&self.viewport, &self.graph, world.x, world.y);
        self.graph.scope_hits(hit_x, hit_y);
        self.graph.engine.pointer_move_screen(sx, sy, hit_x, hit_y, shift, ctrl_or_meta, alt);
        self.graph.unscope_hits();
        sync_channel_row_pointer_hover(&mut self.viewport, &mut self.graph, world.x, world.y);
        sync_minimap_pointer_hover(&mut self.viewport, &mut self.graph, world.x, world.y);
        process_engine_events(&mut self.viewport, &mut self.graph);
        self.graph.sync_camera_from_engine();
    }

    pub fn pointer_up(&mut self, x: f64, y: f64) {
        self.pointer_up_screen(x, y, false, false, false);
    }

    pub fn pointer_up_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.viewport.pan_anchor = None;
        self.minimap.minimap_widget_drag = None;
        sync_connection_hit_picking_for_lod(&mut self.viewport, &mut self.graph);
        self.viewport.last_screen_x = sx;
        self.viewport.last_screen_y = sy;
        if let Some(index) = self.pointer.widget_drag.take() {
            if let Some(DagNodeSpec { id, kind: DagNodeKind::Slider { value, .. }, .. }) = self.graph.host_snapshot.nodes.get(index) {
                let edit = DagGraphEdit::SetSlider { node_id: id.clone(), value: *value };
                self.graph.push_graph_edit(edit);
            }
            return;
        }
        let world = screen_to_world_point(&self.viewport, &self.graph, sx, sy);
        let (hit_x, hit_y) = connection_hit_world_while_wiring(&self.viewport, &self.graph, world.x, world.y);
        let dragged = matches!(self.graph.engine.interaction, InteractionMode::DragNode { .. } | InteractionMode::DragNodes { .. });
        let wiring = match self.graph.engine.interaction {
            InteractionMode::DrawEdge { anchor_handle, reconnecting: None, .. } if !alt => Some((anchor_handle, self.graph.engine.edges.len())),
            _ => None,
        };
        self.graph.scope_hits(hit_x, hit_y);
        self.graph.engine.pointer_up_screen(sx, sy, hit_x, hit_y, shift, ctrl_or_meta, alt);
        self.graph.unscope_hits();
        if let Some((anchor, edges)) = wiring {
            if self.graph.engine.edges.len() == edges {
                let mut drop = self.wire_drop_at(anchor, world.x, world.y, sx, sy);
                if let (Some(wire), Some(insert)) = (&drop, &self.pointer.drop_rows.insert_wired) {
                    let port = match wire.direction {
                        DagPortSide::Output => &insert.input_port,
                        DagPortSide::Input => &insert.output_port,
                    };
                    if let Some(port) = port.as_ref().filter(|id| !id.is_empty()) {
                        self.graph.push_graph_edit(DagGraphEdit::InsertWired {
                            neuron_kind: insert.neuron_kind.clone(), x: wire.x, y: wire.y,
                            node_id: wire.node.clone(), port_id: wire.port.clone(),
                            direction: wire.direction, new_port_id: port.clone(),
                        });
                        drop = None;
                    }
                }
                self.pointer.pending_wire_drop = drop;
            }
        }
        process_engine_events(&mut self.viewport, &mut self.graph);
        sync_node_positions_from_engine(&mut self.viewport, &mut self.graph);
        let (down_x, down_y) = self.pointer.last_pointer_down_world;
        if dragged && (world.x - down_x).hypot(world.y - down_y) * self.graph.host_snapshot.camera.zoom > 4.0 {
            self.drop_selection_onto_free_space();
        }
        self.graph.sync_camera_from_engine();
    }

    /// 🛍️ Journals a declared palette insertion in graph coordinates.
    pub fn drop_palette_item(&mut self, payload: &str, sx: f64, sy: f64) -> bool {
        if !self.pointer.drop_rows.insert { return false; }
        let parsed = semio_framework_pack_json::parse(payload, JsonMemberPolicy::Reject).ok();
        let (kind, neuron_kind) = match parsed.as_ref() {
            Some(row @ Value::Object(_)) => (
                row.get("kind").and_then(Value::as_str).unwrap_or_default(),
                row.get("neuronKind").and_then(Value::as_str).unwrap_or_default(),
            ),
            _ => (payload.trim(), ""),
        };
        if kind.is_empty() { return false; }
        let world = screen_to_world_point(&self.viewport, &self.graph, sx, sy);
        self.graph.push_graph_edit(DagGraphEdit::Insert {
            kind: kind.into(), neuron_kind: neuron_kind.into(), x: world.x, y: world.y,
        });
        true
    }

    /// 🗑️ Requests deletion without mutating the graph before the app acknowledges it.
    pub fn delete_selection_row(&mut self) -> bool {
        if !self.pointer.drop_rows.delete { return false; }
        let node_ids = self.graph.selected_node_ids();
        let synapse_ids = self.graph.selected_edge_ids();
        if node_ids.is_empty() && synapse_ids.is_empty() { return false; }
        self.graph.push_graph_edit(DagGraphEdit::Delete { node_ids, synapse_ids });
        true
    }

    /// 🪢️ Takes the wire last released where there was nothing.
    pub fn take_wire_drop(&mut self) -> Option<DagWireDrop> {
        self.pointer.take_wire_drop()
    }

    /// 🪢️ [`Self::take_wire_drop`] as `semio.dag.wire-drop/v1`.
    pub fn take_wire_drop_json(&mut self) -> Option<String> {
        self.pointer.take_wire_drop_json()
    }

    /// 🪢️ What a wire from `anchor` asks for when it is released where there is neither a node nor a port.
    fn wire_drop_at(&self, anchor: HandleId, x: f64, y: f64, screen_x: f64, screen_y: f64) -> Option<DagWireDrop> {
        if world_hits_handle(&self.viewport, &self.graph, x, y) || self.graph.nodes_near(x, y, 0.0).iter().filter_map(|&idx| self.graph.host_snapshot.nodes.get(idx)).any(|node| (x - node.x).abs() <= node.width * 0.5 && (y - node.y).abs() <= node.height * 0.5) {
            return None;
        }
        let channel = self.graph.channel_view(anchor)?;
        let node = self.graph.host_snapshot.nodes.iter().find(|node| node.id == channel.widget_id)?;
        let (direction, ports) = match channel.direction {
            DagChannelDirection::In => (DagPortSide::Input, node.inputs()),
            DagChannelDirection::Out => (DagPortSide::Output, node.outputs()),
        };
        let value_types = ports.iter().find(|port| port.id == channel.port).and_then(|port| port.value_type.as_deref()).map(|joined| joined.split(',').map(str::trim).filter(|kind| !kind.is_empty()).map(str::to_string).collect()).unwrap_or_default();
        Some(DagWireDrop { node: node.id.clone(), port: channel.port.to_string(), direction, x, y, screen_x, screen_y, value_types })
    }

    /// 🧲️ Moves the dragged nodes off any node they were dropped on, as part of the same gesture.
    fn drop_selection_onto_free_space(&mut self) {
        let moved: Vec<(usize, f64, f64)> = self.graph.engine.selection.node_ids.iter().filter_map(|nid| self.graph.node_id_map.get(nid)).filter_map(|&idx| self.graph.host_snapshot.nodes.get(idx).map(|node| (idx, node.x, node.y))).collect();
        let (dx, dy) = self.graph.drop_offset(&moved);
        if (dx, dy) == (0.0, 0.0) {
            return;
        }
        for (idx, x, y) in moved {
            if let Some(id) = self.graph.host_snapshot.nodes.get(idx).map(|node| node.id.clone()) {
                let _ = self.graph.set_widget_position(&id, x + dx, y + dy);
            }
        }
    }

    pub fn pointer_cancel_screen(&mut self) -> bool {
        self.viewport.pan_anchor = None;
        self.minimap.minimap_widget_drag = None;
        self.pointer.widget_drag = None;
        self.pointer.pending_port_insert = None;
        self.pointer.pending_wire_drop = None;
        let cancelled = self.graph.engine.pointer_cancel_screen();
        self.graph.pending_graph_edits.clear();
        sync_node_positions_from_engine(&mut self.viewport, &mut self.graph);
        self.graph.sync_camera_from_engine();
        cancelled
    }

    /// 🏷️ The label frame of the visible nodes, the contract `semio.dag.node-rows/v1`.
    pub fn label_overlay_paint_state_json(&self) -> Result<String, DagError> {
        let lod = draw_lod_for_frame(&self.viewport, &self.graph);
        let cam = &self.graph.host_snapshot.camera;
        let mut visible = Vec::new();
        self.graph.visible_nodes(visible_world_rect(&self.viewport, &self.graph, self.viewport.width, self.viewport.height), &mut visible);
        let mut labels = Vec::new();
        for idx in visible {
            let node = self.graph.node_spec_for_paint(idx, &self.graph.host_snapshot.nodes[idx]);
            labels.extend(node_frame_rows(&self.viewport, &self.graph, &self.paint, node.as_ref(), false));
        }
        if let Some(ghost) = self.pointer.ghost_node.as_ref() {
            labels.extend(node_frame_rows(&self.viewport, &self.graph, &self.paint, ghost, true));
        }
        dag_declutter_titles(&mut labels, cam.zoom);
        labels.extend(self.mark_tip_row());
        let labels: Vec<Value> = labels.iter().map(dag_text_row_value).collect();
        let minimap_widget = minimap_widget_json(&self.viewport, &self.graph, &self.minimap);
        Ok(semio_framework_pack_json::to_string(&semio_framework_pack_json::object([
            ("camera".to_string(), semio_framework_pack_json::object([("x".to_string(), Value::from(cam.x)), ("y".to_string(), Value::from(cam.y)), ("zoom".to_string(), Value::from(cam.zoom))])),
            ("lod".to_string(), Value::from(lod.label())),
            ("width".to_string(), Value::from(self.viewport.width)),
            ("height".to_string(), Value::from(self.viewport.height)),
            ("glyphTable".to_string(), Value::from(canvas::text::GLYPH_ADVANCE_TABLE_ID)),
            ("labels".to_string(), Value::Array(labels)),
            ("minimapWidget".to_string(), Value::from(minimap_widget)),
        ])))
    }

    pub fn paint_scene(&self, scene: &mut canvas::Scene, viewport_w: u32, viewport_h: u32, dpr: f64) {
        use canvas::camera::{camera_content_affine, Camera as CanvasCamera, Viewport};
        use canvas::FillRule;
        use canvas::{Circle, Stroke};

        let theme = &self.viewport.canvas_theme;
        self.paint.tick_computing_animation();
        let cam = CanvasCamera { x: self.graph.host_snapshot.camera.x, y: self.graph.host_snapshot.camera.y, zoom: self.graph.host_snapshot.camera.zoom };
        let viewport = Viewport { width: viewport_w.max(1), height: viewport_h.max(1), dpr: dpr.max(1.0) };
        let aff = camera_content_affine(&cam, &viewport);
        let lod = draw_lod_for_frame(&self.viewport, &self.graph);
        let mix = frame_mix(&self.viewport, &self.graph);
        self.viewport.paint_lod_grid(scene, &cam, &viewport, lod);
        let rect = visible_world_rect(&self.viewport, &self.graph, viewport_w, viewport_h);
        let edge_stroke = dag_world_stroke(mix.iter().map(|(level, opacity)| level.edge_stroke_screen_px() * opacity).sum(), cam.zoom);
        let mut edges = Vec::new();
        self.graph.visible_edges(rect, &mut edges);
        for edge_index in edges {
            let Some(eid) = self.graph.edge_engine_ids.get(edge_index).copied().flatten() else {
                continue;
            };
            let (is_selected, is_highlighted, is_hovered) = self.graph.edge_interaction_chrome(eid);
            let stroke_c = dag_edge_body_stroke(theme, false, is_selected, is_highlighted, is_hovered);
            match self.graph.edge_route_style.get(&eid).copied().unwrap_or_default() {
                EdgeRouteStyle::Bezier => {
                    if let Some(curve) = self.graph.engine.edge_curve(eid) {
                        scene.stroke(&Stroke::new(edge_stroke), aff, stroke_c, None, &curve);
                    }
                }
                EdgeRouteStyle::SharpSz => {
                    if let Some(path) = self.graph.edge_sharp_path(eid) {
                        scene.stroke(&Stroke::new(edge_stroke), aff, stroke_c, None, &path);
                    }
                }
            }
        }
        let mut visible = Vec::new();
        self.graph.visible_nodes(rect, &mut visible);
        let grouped_nodes: std::collections::BTreeSet<_> = if lod.shows_handles() || self.graph.is_preselect_active() { Default::default() } else { self.graph.hover_port_owners().collect() };
        let chrome_of = |idx: usize| {
            let nid = self.graph.engine_node_id_for_index(idx);
            let is_dimmed = nid.is_some_and(|nid| self.paint.dimmed.contains(&nid));
            let (is_selected, is_highlighted, is_hovered) = nid.map_or((false, false, false), |nid| self.graph.node_interaction_chrome(nid));
            let eval_status = nid.and_then(|nid| self.paint.node_eval_status.get(&nid).copied()).unwrap_or(DagNodeEvalStatusKind::Ok);
            DagNodePaintChrome { is_dimmed, is_selected, is_highlighted, is_hovered: is_hovered || nid.is_some_and(|nid| grouped_nodes.contains(&nid)), eval_status, body_fill_alpha: 255, ghost_tint: false }
        };
        for &idx in &visible {
            let node = self.graph.node_spec_for_paint(idx, &self.graph.host_snapshot.nodes[idx]);
            let chrome = chrome_of(idx);
            let rows = node_frame_rows(&self.viewport, &self.graph, &self.paint, node.as_ref(), false);
            paint_node_visual(&self.viewport, &self.graph, &self.paint, &self.notes, scene, &aff, &cam, &viewport, lod, node.as_ref(), &rows, chrome);
        }
        if let Some(ghost) = self.pointer.ghost_node.as_ref() {
            let rows = node_frame_rows(&self.viewport, &self.graph, &self.paint, ghost, true);
            paint_node_visual(&self.viewport, &self.graph, &self.paint, &self.notes, scene, &aff, &cam, &viewport, lod, ghost, &rows, DagNodePaintChrome::ghost_preview());
        }
        let handle_stroke_px = dag_world_stroke(DAG_CHROME_STROKE_SCREEN_PX, cam.zoom);
        let handled = level_share(&mix, DagDrawLod::shows_handles);
        for &idx in &visible {
            for &hid in self.graph.node_handles(idx) {
                if self.graph.handle_port_visible.get(&hid) == Some(&false) {
                    continue;
                }
                let shape = self.graph.handle_port_shape.get(&hid).copied().unwrap_or_default();
                if handled <= 0.0 && shape != PortShape::Triangle {
                    continue;
                }
                let Some(handle) = self.graph.engine.handles.get(&hid) else {
                    continue;
                };
                let Some(node) = self.graph.engine.nodes.get(&handle.node_id) else {
                    continue;
                };
                let center = handle_position(node, handle);
                let is_dimmed = self.paint.dimmed.contains(&handle.node_id);
                let (is_selected, is_highlighted, is_hovered) = self.graph.handle_interaction_chrome(hid);
                let presence = if shape == PortShape::Triangle { 1.0 } else { handled };
                let fill = faded(dag_handle_body_fill(theme, is_dimmed, is_selected, is_highlighted, is_hovered), presence);
                let unresolved = self.graph.handle_key_map.get(&hid).and_then(|key| parse_dag_endpoint(key)).is_some_and(|(_, port)| {
                    let spec = &self.graph.host_snapshot.nodes[idx];
                    spec.inputs().iter().chain(spec.outputs()).any(|other| other.id == *port && other.resolved == Some(false))
                });
                let stroke_c = faded(if unresolved { theme.node_stroke_error } else { dag_handle_body_stroke(theme, is_dimmed, is_selected, is_highlighted, is_hovered) }, presence);
                if unresolved {
                    let reach = DAG_HANDLE_WORLD_RADIUS;
                    let mut cross = canvas::BezPath::new();
                    for side in [1.0, -1.0] {
                        cross.move_to(canvas::Point::new(center.x - reach, center.y - reach * side));
                        cross.line_to(canvas::Point::new(center.x + reach, center.y + reach * side));
                    }
                    scene.stroke(&Stroke::new(handle_stroke_px * 2.0), aff, stroke_c, None, &cross);
                }
                match handle_outward_at_node_rim(center, node.center, node.shape, node.radius, node.width, node.height) {
                    Some(out) => {
                        scene.fill(FillRule::NonZero, aff, fill, None, &handle_cap_fill_path(center, out, DAG_HANDLE_WORLD_RADIUS, shape));
                        scene.stroke(&Stroke::new(handle_stroke_px), aff, stroke_c, None, &handle_cap_stroke_path(center, out, DAG_HANDLE_WORLD_RADIUS, shape));
                    }
                    None => {
                        let circle = Circle::new(center, DAG_HANDLE_WORLD_RADIUS);
                        scene.fill(FillRule::NonZero, aff, fill, None, &circle);
                        scene.stroke(&Stroke::new(handle_stroke_px), aff, stroke_c, None, &circle);
                    }
                }
            }
        }
        if let Some(ghost) = self.pointer.ghost_node.as_ref() {
            let paint_ghost_handles = lod.shows_handles() || ghost.inputs().iter().any(|port| port.shape == PortShape::Triangle) || ghost.outputs().iter().any(|port| port.shape == PortShape::Triangle);
            if paint_ghost_handles {
                self.viewport.paint_node_handles_for_spec(scene, &aff, &cam, ghost, &DagNodePaintChrome::ghost_preview());
            }
        }
        if matches!(self.graph.engine.interaction, InteractionMode::DrawEdge { .. } | InteractionMode::DragNode { .. } | InteractionMode::DragNodes { .. }) {
            if let Some(preview) = self.graph.engine.render_snapshot().pending_edge {
                scene.stroke(&Stroke::new(edge_stroke), aff, dag_edge_body_stroke(theme, false, true, false, false), None, &preview);
            }
        }
        self.paint_marks(scene, &aff, rect);
        paint_minimap_widget(&self.viewport, &self.graph, &self.paint, &self.minimap, scene, viewport_w, viewport_h);
    }
}
