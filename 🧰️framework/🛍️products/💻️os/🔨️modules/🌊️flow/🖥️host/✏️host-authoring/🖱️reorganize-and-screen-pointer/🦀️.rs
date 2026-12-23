//! 🖱️ Reorganize and screen pointer of the flow host: the tree layout reorganize, the screen pointer down, move, up and cancel, the graph edits drain and the selection. See [`super`].

use super::*;

/// 🖱️ The tree layout reorganize, the screen pointer, the graph edits drain and the selection.
pub trait FlowHostScreenPointer {
    /// 🌳️ Recomputes widget positions from the current graph using layered tree layout.
    fn reorganize(&mut self,opts:&DagLayoutOptions,control:&mut semio_os_infinite::board::schema::layout::LayoutControl<'_>)->Result<(),FlowCoreError>;

    /// 🌳️ Lays out the selected widgets among themselves and leaves the others where they are.
    fn reorganize_selection(&mut self,opts:&DagLayoutOptions,control:&mut semio_os_infinite::board::schema::layout::LayoutControl<'_>)->Result<(),FlowCoreError>;

    /// 🪟️ The eased camera move that brings the selection out from under the floating controls, given as a JSON list of surface rectangles `[x0, y0, x1, y1]`; `null` when nothing covers it.
    fn view_shift_clearing_json(&self, obscured_json: &str) -> String;

    #[allow(
        clippy::too_many_arguments,
        reason = "pointer-event handler mirroring this file's other screen-space input methods (pointer_move_screen/pointer_up_screen/wheel_screen) — position + button + modifier-key flags is the natural shape for this UI event, not a bundling candidate on its own without also restructuring its siblings"
    )]
    fn pointer_down_screen(&mut self, sx: f64, sy: f64, button: u8, shift: bool, ctrl_or_meta: bool, alt: bool, pan: bool);

    fn pointer_move_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool);

    fn widget_drag_active(&self) -> bool;

    /// 🪢️ The new wire last released where there was nothing, as `semio.dag.wire-drop/v1`; `null` when there is none.
    fn take_wire_drop_json(&mut self) -> String;

    fn pointer_up_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool);

    fn pointer_cancel_screen(&mut self);

    /// 🔗️ Drains the graph edits the last gesture performed as the `nodeGraphEdit` arguments the renderer dispatches
    /// (`dag::dag_graph_edit_rows_json`: `connect`, `disconnect`, `move` — the node-graph gesture record of design §13.3 —
    /// `setSlider`, `insertPort`). The journal narrates EVERY content change a gesture makes, so the renderer never
    /// re-publishes the whole fixture; a plain click, a marquee, a pan and a press that grabbed nothing journal nothing
    /// and are owed no dispatch at all.
    fn take_graph_edits_json(&mut self) -> String;

    fn set_selection_options(&mut self, method: &str, mode: &str);

    fn selection_preview_points_json(&self) -> String;

    fn selection_preview_crossing(&self) -> bool;

    fn selection_preview_method(&self) -> &str;

    fn preselect_widget_ids_json(&self) -> String;

    fn cancel_area_select(&mut self) -> bool;

    fn delete_selection(&mut self) -> Result<(), FlowCoreError>;

    /// ✅️ Whether the canvas has any committed node, edge, or handle selection.
    fn has_selection(&self) -> bool;

    fn select_all(&mut self);
}

impl FlowHostScreenPointer for FlowHost {
    /// 🌳️ Recomputes widget positions from the current graph using layered tree layout.
    fn reorganize(&mut self,opts:&DagLayoutOptions,control:&mut semio_os_infinite::board::schema::layout::LayoutControl<'_>)->Result<(),FlowCoreError>{
        let mut dag=DagHost::from_host_snapshot_without_layout(self.build_dag_host_snapshot_v1());dag.viewport.canvas_theme=self.dag.viewport.canvas_theme;
        dag.viewport.reduced_motion=self.dag.viewport.reduced_motion;dag.graph.scene.locale=self.dag.graph.scene.locale.clone();
        dag.graph.reorganize(opts,control)?;self.begin_change();self.dag=dag;self.refresh_node_facts();self.sync_from_dag();
        let placed: Vec<String> = self.host_snapshot.layout.keys().cloned().collect();
        let moved = self.layout_leaf(placed.iter().map(String::as_str));
        self.note_leaves(moved);
        self.checked_change()?;
        Ok(())
    }

    /// 🌳️ Lays out the selected widgets among themselves and leaves the others where they are.
    fn reorganize_selection(&mut self,opts:&DagLayoutOptions,control:&mut semio_os_infinite::board::schema::layout::LayoutControl<'_>)->Result<(),FlowCoreError>{
        self.begin_change();
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        let baseline = self.dag.graph.node_positions();
        if self.dag.graph.reorganize_selection(opts,control)?>0{
            if self.dag.graph.journal_moves_since(&dag::dag_drag_gesture_id(self.interaction_revision), &baseline).is_err() {
                self.dag.graph.restore_node_positions(&baseline);
                self.sync_from_dag();
            } else {
                self.sync_from_dag();
                let arranged = self.dag.graph.selected_node_ids();
                let moved = self.layout_leaf(arranged.iter().map(String::as_str));
                self.note_leaves(moved);
            }
        }
        self.checked_change()?;
        Ok(())
    }

    /// 🪟️ The eased camera move that brings the selection out from under the floating controls, given as a JSON list of surface rectangles `[x0, y0, x1, y1]`; `null` when nothing covers it.
    fn view_shift_clearing_json(&self, obscured_json: &str) -> String {
        let rects: Vec<Vec<f64>> = semio_framework_pack_json::from_json_str(obscured_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default();
        let obscured: Vec<[f64; 4]> = rects.iter().filter_map(|rect| <[f64; 4]>::try_from(rect.as_slice()).ok()).collect();
        self.dag.graph.view_shift_clearing(&self.dag.viewport, &obscured).map_or_else(|| "null".to_string(), |shift| format!("{{\"x\":{},\"y\":{},\"zoom\":{},\"durationMs\":{}}}", shift.to.0, shift.to.1, shift.zoom, shift.duration_ms))
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "pointer-event handler mirroring this file's other screen-space input methods (pointer_move_screen/pointer_up_screen/wheel_screen) — position + button + modifier-key flags is the natural shape for this UI event, not a bundling candidate on its own without also restructuring its siblings"
    )]
    fn pointer_down_screen(&mut self, sx: f64, sy: f64, button: u8, shift: bool, ctrl_or_meta: bool, alt: bool, pan: bool) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        if pan {
            self.pan_anchor = Some((sx, sy, self.host_snapshot.camera.x, self.host_snapshot.camera.y));
            return;
        }
        self.clear_ghost_widget();
        self.dag.viewport.set_viewport(self.viewport_w, self.viewport_h, self.viewport_dpr);
        self.begin_gesture();
        self.dag.pointer_down_screen(sx, sy, button, shift, ctrl_or_meta, alt, false);
        if let Some((side, widget_id, index)) = self.dag.pointer.take_pending_port_insert() {
            let inserted = match side {
                dag::DagPortSide::Input => self.add_input_port(&widget_id, index),
                dag::DagPortSide::Output => self.add_output_port(&widget_id, index),
            };
            if inserted.is_ok() {
                self.dag.graph.journal_port_insert(widget_id, side, index);
            }
            return;
        }
        self.sync_from_dag();
    }

    fn pointer_move_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        if let Some((start_sx, start_sy, cam_x, cam_y)) = self.pan_anchor {
            let zoom = self.host_snapshot.camera.zoom;
            let dx = (sx - start_sx) / zoom;
            let dy = (sy - start_sy) / zoom;
            self.set_camera(cam_x - dx, cam_y - dy, zoom);
            return;
        }
        self.dag.viewport.set_viewport(self.viewport_w, self.viewport_h, self.viewport_dpr);
        self.dag.pointer_move_screen(sx, sy, shift, ctrl_or_meta, alt);
        self.sync_from_dag();
    }

    fn widget_drag_active(&self) -> bool {
        self.dag.pointer.widget_drag_active()
    }

    /// 🪢️ The new wire last released where there was nothing, as `semio.dag.wire-drop/v1`; `null` when there is none.
    fn take_wire_drop_json(&mut self) -> String {
        self.dag.pointer.take_wire_drop_json().unwrap_or_else(|| "null".to_string())
    }

    fn pointer_up_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.pan_anchor = None;
        self.dag.viewport.set_viewport(self.viewport_w, self.viewport_h, self.viewport_dpr);
        self.dag.pointer_up_screen(sx, sy, shift, ctrl_or_meta, alt);
        self.sync_from_dag();
        self.commit_gesture_history();
    }

    fn pointer_cancel_screen(&mut self) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.pan_anchor = None;
        self.dag.pointer_cancel_screen();
        if !self.gesture_active {
            return;
        }
        self.gesture_active = false;
        self.discard_pending_leaves();
        self.edited_note = None;
        let Some(mut baseline) = self.pending_history_baseline.take() else {
            return;
        };
        baseline.camera = self.host_snapshot.camera.clone();
        let stale = std::mem::replace(&mut self.host_snapshot, baseline);
        stale.retire_cold();
        self.rebuild_dag();
    }

    /// 🔗️ Drains the graph edits the last gesture performed as the `nodeGraphEdit` arguments the renderer dispatches
    /// (`dag::dag_graph_edit_rows_json`: `connect`, `disconnect`, `move` — the node-graph gesture record of design §13.3 —
    /// `setSlider`, `insertPort`). The journal narrates EVERY content change a gesture makes, so the renderer never
    /// re-publishes the whole fixture; a plain click, a marquee, a pan and a press that grabbed nothing journal nothing
    /// and are owed no dispatch at all.
    fn take_graph_edits_json(&mut self) -> String {
        let edits = self.dag.graph.take_graph_edits();
        let refusal = self.dag.graph.take_journal_refusal();
        dag::dag_graph_edit_rows_json(&edits, refusal)
    }

    fn set_selection_options(&mut self, method: &str, mode: &str) {
        self.dag.graph.set_selection_options(method, mode, true, true, true);
    }

    fn selection_preview_points_json(&self) -> String {
        self.dag.graph.selection_preview_points_json()
    }

    fn selection_preview_crossing(&self) -> bool {
        self.dag.graph.selection_preview_crossing()
    }

    fn selection_preview_method(&self) -> &str {
        self.dag.graph.selection_preview_method()
    }

    fn preselect_widget_ids_json(&self) -> String {
        semio_framework_pack_json::to_string(&semio_framework_pack_json::object([
            ("ids".to_string(), semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&self.dag.graph.preselect_widget_ids()))),
            ("removedIds".to_string(), semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&self.dag.graph.preselect_removed_widget_ids()))),
        ]))
    }

    fn cancel_area_select(&mut self) -> bool {
        let cancelled = self.dag.graph.cancel_area_select();
        if cancelled {
            self.sync_from_dag();
        }
        cancelled
    }

    fn delete_selection(&mut self) -> Result<(), FlowCoreError> {
        if !self.dag.graph.has_selection() {
            return Ok(());
        }
        self.begin_change();
        let nodes: Vec<String> = self.dag.graph.selected_node_ids().into_iter().filter(|id| self.host_snapshot.widgets.iter().any(|widget| widget_id_for(widget) == id)).collect();
        let edges = self.dag.graph.selected_edge_ids();
        let severed: Vec<String> = self.host_snapshot.synapses.iter().filter(|synapse| edges.contains(&synapse.id) || nodes.contains(&synapse.from) || nodes.contains(&synapse.to)).map(|synapse| synapse.id.clone()).collect();
        let unplaced: Vec<FlowLayoutEntry> = nodes.iter().filter(|id| self.host_snapshot.layout.contains_key(id.as_str())).map(|id| FlowLayoutEntry { id: id.clone(), layout: None }).collect();
        self.dag.graph.delete_selected();
        self.sync_from_dag();
        let unplaced = (!unplaced.is_empty()).then(|| FlowMutation::ChangeLayout(ChangeLayout { entries: unplaced }));
        self.note_leaves(severed.into_iter().map(|id| FlowMutation::RemoveSynapse(RemoveSynapse { id })).chain(unplaced).chain(nodes.into_iter().map(|id| FlowMutation::RemoveWidget(RemoveWidget { id }))));
        self.checked_change()?;
        Ok(())
    }

    /// ✅️ Whether the canvas has any committed node, edge, or handle selection.
    fn has_selection(&self) -> bool {
        self.dag.graph.has_selection()
    }

    fn select_all(&mut self) {
        self.dag.graph.select_all();
        self.sync_from_dag();
    }
}
