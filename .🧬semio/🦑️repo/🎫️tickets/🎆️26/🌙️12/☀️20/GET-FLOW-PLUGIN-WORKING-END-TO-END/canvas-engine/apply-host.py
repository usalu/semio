"""🧭️ DAG host: culled painting, label frames from node rows, drop placement."""
from patch import *

H = DAG + "🧭️host/"
lib = H + "🦀️.rs"
for name in ("dag_label_layout_px, ", "dag_node_internal_chrome_stroke, ", "DAG_VARIADIC_PLUS_ZOOM_THRESHOLD, ", "label_overlay_rows_for_node, ", "node_caption_delegated_to_js_overlay, node_label_text, ", "paint_cluster_affordances, paint_computation_column_divider, paint_computation_node_name, ",
             "paint_io_widget_channel_borders, paint_io_widget_name, paint_node_name_horizontal, ", "paint_slider_name, paint_variadic_plus_controls, ", "should_paint_node_lod_icon, ", "truncate_label_to_fit_width, ", "select_control_bounds, ", "action_control_bounds, ", "preview_tree_rows, "):
    sub(lib, name, "")
sub(lib, "DAG_LABEL_COMPACT_SCREEN_PX, ", "")
sub(lib, "DAG_PREVIEW_PAD, DAG_PREVIEW_ROW_HEIGHT, DAG_PREVIEW_TOGGLE_WIDTH, DAG_PREVIEW_TREE_INDENT, ", "")
sub(lib, "handle_cap_fill_path, handle_cap_stroke_path, ", "dag_category_color, dag_control_bounds, dag_text_row_value, DagControlKind, DagRowRole, DagTextRow, DAG_HEADER_HEIGHT, dag_node_rows, DagRowInput, handle_cap_fill_path, handle_cap_stroke_path, ")
sub(lib, "DagGraphState, DagViewportState,", "DagGraphState, DagScene, DagViewportState,")

core = H + "🏠️host-core-impl/🦀️.rs"
sub(core, "        process_engine_events(&mut self.viewport, &mut self.graph);\n        sync_node_positions_from_engine(&mut self.viewport, &mut self.graph);\n        self.graph.sync_camera_from_engine();\n    }\n\n    pub fn pointer_cancel_screen",
    "        process_engine_events(&mut self.viewport, &mut self.graph);\n        sync_node_positions_from_engine(&mut self.viewport, &mut self.graph);\n        let (down_x, down_y) = self.pointer.last_pointer_down_world;\n        if dragged && (world.x - down_x).hypot(world.y - down_y) * self.graph.host_snapshot.camera.zoom > 4.0 {\n            self.drop_selection_onto_free_space();\n        }\n        self.graph.sync_camera_from_engine();\n    }\n\n    /// 🧲️ Moves the dragged nodes off any node they were dropped on, as part of the same gesture.\n    fn drop_selection_onto_free_space(&mut self) {\n        let moved: Vec<(usize, f64, f64)> = self.graph.engine.selection.node_ids.iter().filter_map(|nid| self.graph.node_id_map.get(nid)).filter_map(|&idx| self.graph.host_snapshot.nodes.get(idx).map(|node| (idx, node.x, node.y))).collect();\n        let (dx, dy) = self.graph.drop_offset(&moved);\n        if (dx, dy) == (0.0, 0.0) {\n            return;\n        }\n        for (idx, x, y) in moved {\n            if let Some(id) = self.graph.host_snapshot.nodes.get(idx).map(|node| node.id.clone()) {\n                let _ = self.graph.set_widget_position(&id, x + dx, y + dy);\n            }\n        }\n    }\n\n    pub fn pointer_cancel_screen")
sub(core, "        let world = screen_to_world_point(&self.viewport, &self.graph, sx, sy);\n        let (hit_x, hit_y) = connection_hit_world_while_wiring(&self.viewport, &self.graph, world.x, world.y);\n        self.graph.engine.pointer_up_screen", "        let world = screen_to_world_point(&self.viewport, &self.graph, sx, sy);\n        let (hit_x, hit_y) = connection_hit_world_while_wiring(&self.viewport, &self.graph, world.x, world.y);\n        let dragged = matches!(self.graph.engine.interaction, InteractionMode::DragNode { .. } | InteractionMode::DragNodes { .. });\n        self.graph.engine.pointer_up_screen")
cut(core, "    /// 🏷️ Camera, draw LOD, and node label anchors", None, """    /// 🏷️ The label frame of the visible nodes, the contract `semio.dag.node-rows/v1`.
    pub fn label_overlay_paint_state_json(&self) -> Result<String, DagError> {
        let lod = draw_lod_for_frame(&self.viewport, &self.graph);
        let cam = &self.graph.host_snapshot.camera;
        let mut visible = Vec::new();
        self.graph.visible_nodes(visible_world_rect(&self.viewport, &self.graph, self.viewport.width, self.viewport.height), &mut visible);
        let mut labels = Vec::new();
        for idx in visible {
            let node = self.graph.node_spec_for_paint(idx, &self.graph.host_snapshot.nodes[idx]);
            labels.extend(node_frame_rows(&self.viewport, &self.graph, &self.paint, node.as_ref(), false).iter().map(dag_text_row_value));
        }
        if let Some(ghost) = self.pointer.ghost_node.as_ref() {
            labels.extend(node_frame_rows(&self.viewport, &self.graph, &self.paint, ghost, true).iter().map(dag_text_row_value));
        }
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
        self.viewport.paint_lod_grid(scene, &cam, &viewport, lod);
        let rect = visible_world_rect(&self.viewport, &self.graph, viewport_w, viewport_h);
        let edge_stroke = dag_world_stroke(lod.edge_stroke_screen_px(), cam.zoom);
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
        for &idx in &visible {
            for &hid in self.graph.node_handles(idx) {
                if self.graph.handle_port_visible.get(&hid) == Some(&false) {
                    continue;
                }
                let shape = self.graph.handle_port_shape.get(&hid).copied().unwrap_or_default();
                if !lod.shows_handles() && shape != PortShape::Triangle {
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
                let fill = dag_handle_body_fill(theme, is_dimmed, is_selected, is_highlighted, is_hovered);
                let stroke_c = dag_handle_body_stroke(theme, is_dimmed, is_selected, is_highlighted, is_hovered);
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
        paint_minimap_widget(&self.viewport, &self.graph, &self.paint, &self.minimap, scene, viewport_w, viewport_h);
    }
}
""")
sub(lib, "handle_position, ", "") if "handle_position, " in read(lib) else None
sub(lib, "use semio_os_infinite_board_engine::{Camera, CanvasPalette, ", "use semio_os_infinite_board_engine::{handle_position, Camera, CanvasPalette, ")

paint_state = H + "🖍️paint-state-and-palette/🦀️.rs"
cut(paint_state, "impl DagPaintState {", "    pub(super) fn paint_computing_active_border", """/// 🔭️ The level a gesture, a forced choice or manual mode holds the frame at; `None` while the zoom decides.
fn pinned_level(viewport: &DagViewportState, graph: &DagGraphState) -> Option<DagDrawLod> {
    let lod = draw_lod_for_frame(viewport, graph);
    let automatic = DagDrawLod::from_scale_index(dag_lod_index(graph.host_snapshot.camera.zoom));
    (viewport.wheel_zoom_active || lod != automatic).then_some(lod)
}

/// 🌍️ The world rect a viewport shows, with a margin for what reaches over its rim.
pub(super) fn visible_world_rect(viewport: &DagViewportState, graph: &DagGraphState, width: u32, height: u32) -> [f64; 4] {
    let camera = &graph.host_snapshot.camera;
    let zoom = camera.zoom.max(ui_styling::metrics::camera::ZOOM_MIN);
    let half_w = (f64::from(width.max(viewport.width.min(1))) * 0.5 + 32.0) / zoom;
    let half_h = (f64::from(height.max(1)) * 0.5 + 32.0) / zoom;
    [camera.x - half_w, camera.y - half_h, camera.x + half_w, camera.y + half_h]
}

/// 🏷️ The rows of one node as this frame draws them.
pub(super) fn node_frame_rows(viewport: &DagViewportState, graph: &DagGraphState, paint: &DagPaintState, node: &DagNodeSpec, ghost: bool) -> Vec<DagTextRow> {
    let status = graph.node_id_for_widget_id_hint(&node.id).and_then(|nid| paint.node_eval_status.get(&nid).copied()).unwrap_or(DagNodeEvalStatusKind::Ok);
    let mut rows = graph.node_rows(node, graph.host_snapshot.camera.zoom, pinned_level(viewport, graph), viewport.reduced_motion, status, ghost);
    for row in &mut rows {
        if row.role == DagRowRole::Port && row.input && !row.text.is_empty() {
            let unresolved = graph.node_id_for_widget_id_hint(&node.id).zip(node.inputs().iter().position(|port| Some(&port.id) == row.port.as_ref())).is_some_and(|key| paint.unresolved_input_ports.contains(&key));
            if unresolved {
                row.tone = semio_os_infinite_board_dag_model::DagRowTone::Error;
            }
        }
    }
    rows
}

impl DagPaintState {
    pub(super) fn paint_preview_image_content(&self, scene: &mut canvas::Scene, center: canvas::Point, width: f64, height: f64, src: &str, fg: canvas::Color, bg: canvas::Color) {
        if !src.is_empty() {
            self.icon_paint_cache.append_icon_at_screen_rect(scene, src, semio_os_infinite_board_engine::IconScreenRect { center, width: width.max(1.0), height: height.max(1.0) }, fg, bg, true);
        }
    }

""")
cut(paint_state, "pub fn label_overlay_rows_for_node_spec", None, """/// 🏷️ The label rows of one node that need not be in the graph yet.
pub fn label_overlay_rows_for_node_spec(viewport: &DagViewportState, graph: &DagGraphState, paint: &DagPaintState, node: &DagNodeSpec, ghost: bool) -> Vec<Value> {
    node_frame_rows(viewport, graph, paint, node, ghost).iter().map(dag_text_row_value).collect()
}
""")

visual = H + "🎨️node-visual-paint/🦀️.rs"
files[visual] = open(__file__.replace("apply-host.py", "node-visual-paint.rs.in"), encoding="utf-8").read()

statuses = H + "📝️statuses-hits-and-note-editing/🦀️.rs"
sub(statuses, "    let lod_index = dag_lod_index(graph.host_snapshot.camera.zoom);\n    let font_px = dag_label_paint_px(graph.host_snapshot.camera.zoom, lod_index) * 1.05;\n    let origin_x = note_text_origin_x(node);\n",
    "    let zoom = graph.host_snapshot.camera.zoom;\n    let font_px = dag_label_paint_px(zoom) / zoom;\n    let origin_x = note_text_origin_x(node, text, font_px);\n")

projection_host = H + "👆️host-pointer-impl/🦀️.rs"
sub(projection_host, "            derive_projection_move(viewport, graph, minimap, &mut next, &mut moves, &mut move_len, &mut drag, intent)?;\n            next.gesture = DagProjectionGesture::Idle;",
    """            derive_projection_move(viewport, graph, minimap, &mut next, &mut moves, &mut move_len, &mut drag, intent)?;
            if let Some(offset) = drag.as_mut() {
                let dropped: Vec<(usize, f64, f64)> = moves[..usize::from(move_len)].iter().flatten().map(|delta| (usize::from(delta.index), delta.x, delta.y)).collect();
                let (dx, dy) = graph.drop_offset(&dropped);
                offset.dx += dx;
                offset.dy += dy;
                for delta in moves[..usize::from(move_len)].iter_mut().flatten() {
                    delta.x += dx;
                    delta.y += dy;
                }
            }
            next.gesture = DagProjectionGesture::Idle;""")
commit()
