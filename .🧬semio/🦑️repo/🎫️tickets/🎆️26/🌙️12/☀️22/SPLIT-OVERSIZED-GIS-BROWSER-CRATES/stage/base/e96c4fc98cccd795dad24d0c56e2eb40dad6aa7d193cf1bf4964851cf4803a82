//! 🔄️ Seeds, outputs and DAG sync of the flow host: the compiled wire literal, the evaluation seeds, preview and export outputs and the DAG display, ghost and rebuild synchronisation. See [`super`].

use super::*;

/// 📥️ The first wire into every widget that has one.
fn first_wires_into(synapses: &[SynapseSpec]) -> BTreeMap<&str, &SynapseSpec> {
    let mut first = BTreeMap::new();
    for synapse in synapses {
        first.entry(synapse.to.as_str()).or_insert(synapse);
    }
    first
}

impl FlowHost {
    /// 📝️ Renders the compiled DAG fixture as wire-literal text.
    pub fn compiled_wire_literal(&self) -> String {
        dag_host_snapshot_to_wire_literal(&self.build_dag_host_snapshot_v1())
    }

    pub fn build_seeds(&self) -> HashMap<String, Dictionary> {Self::project_seeds(&self.host_snapshot)}

    /// 🌱️ Borrows input widgets to construct exactly the evaluator seed rows.
    pub fn project_seeds(host_snapshot:&dyn FlowSnapshotSource)->HashMap<String,Dictionary>{
        let mut seeds = HashMap::new();let mut seen=BTreeSet::new();
        for widget in host_snapshot.widgets().iter().filter(|widget|seen.insert(widget_id_for(widget))) {
            match widget {
                Widget::InputSlider { id, value, .. } => {
                    seeds.insert(id.clone(), channel_output("number", Dictionary::with_schema("number").insert("value", NeuralValue::Atom(Atom::Decimal(*value)))));
                }
                Widget::InputNote { id, text } => {
                    seeds.insert(id.clone(), channel_output("text", Dictionary::with_schema("text").insert("value", NeuralValue::Atom(Atom::String(text.clone())))));
                }
                Widget::InputImage { id, src } => {
                    seeds.insert(id.clone(), channel_output("image", Dictionary::with_schema("image").insert("dataUrl", NeuralValue::Atom(Atom::String(src.clone())))));
                }
                _ => {}
            }
        }
        seeds
    }

    pub(in super::super) fn apply_preview_outputs(&mut self, outputs: &HistoryFoldIndex<String, Dictionary>) {
        let feeding = first_wires_into(&self.host_snapshot.synapses);
        let mut touched = BTreeSet::new();
        for widget in &mut self.host_snapshot.widgets {
            if let Widget::OutputPreview { id, preview, .. } = widget {
                let next = match (outputs.get(id), feeding.get(id.as_str())) {
                    (Some(out), _) if preview != out => out.clone(),
                    (Some(_), _) => continue,
                    (None, Some(syn)) => match outputs.get(&syn.from) {
                        Some(src) => preview_dict_from_connection(src, &syn.from_port, &syn.to_port),
                        None => continue,
                    },
                    (None, None) => continue,
                };
                if *preview == next {
                    next.retire_cold();
                } else {
                    std::mem::replace(preview, next).retire_cold();
                    touched.insert(id.clone());
                }
            }
        }
        self.sync_dag_display(&touched);
    }

    pub(in super::super) fn apply_export_outputs(&mut self, outputs: &HistoryFoldIndex<String, Dictionary>) {
        let mut current = HistoryFoldIndex::new();
        let feeding = first_wires_into(&self.host_snapshot.synapses);
        for widget in &self.host_snapshot.widgets {
            let Widget::OutputExport { id, .. } = widget else { continue };
            let payload = outputs.get(id).cloned().or_else(|| {
                let connection = feeding.get(id.as_str())?;
                let source = outputs.get(&connection.from)?;
                Some(preview_dict_from_connection(source, &connection.from_port, &connection.to_port))
            });
            if let Some(payload) = payload {
                if let Some(displaced) = current.insert(id.clone(), payload) {
                    displaced.retire_cold();
                }
            }
        }
        std::mem::replace(&mut self.export_payloads, current).retire_cold();
    }

    pub fn export_payload_json(&self, widget_id: &str) -> Result<String, FlowCoreError> {
        let payload = self.export_payloads.get(widget_id).cloned().unwrap_or_default();
        let json = semio_framework_pack_json::to_json_string(&payload);
        payload.retire_cold();
        Ok(json)
    }

    /// 📤️ Returns and clears a pending export control click from the last pointer hit.
    pub fn take_pending_export_click(&mut self) -> Option<String> {
        self.dag.pointer.take_pending_export_click()
    }

    /// 🩹️ Re-projects only the touched widgets onto their canvas nodes and returns how many were written; every other node stays as it is.
    pub(in super::super) fn sync_dag_display(&mut self, touched: &BTreeSet<String>) -> usize {
        if touched.is_empty() {
            return 0;
        }
        let mut written = 0;
        for widget in &self.host_snapshot.widgets {
            let id = widget_id_for(widget);
            if !touched.contains(id) {
                continue;
            }
            let Some(slot) = self.dag.graph.node_index(id) else {
                continue;
            };
            let node = &mut self.dag.graph.host_snapshot.nodes[slot];
            match (widget, &mut node.kind) {
                (Widget::InputSlider { value, .. }, DagNodeKind::Slider { value: dag_value, .. }) => {
                    *dag_value = *value;
                }
                (Widget::InputNote { text, .. }, DagNodeKind::Note { text: dag_text, .. }) => {
                    *dag_text = text.clone();
                }
                (Widget::InputImage { src, .. }, DagNodeKind::Image { src: dag_src, .. }) => {
                    *dag_src = src.clone();
                }
                (Widget::OutputPreview { preview, expanded, .. }, DagNodeKind::Preview { content, expanded: dag_expanded, .. }) => {
                    *content = dag_preview_content_from_dict(preview);
                    *dag_expanded = expanded.iter().cloned().collect();
                }
                (Widget::OutputAction { action, .. }, DagNodeKind::Action { label, .. }) => {
                    *label = action.clone();
                }
                (Widget::OutputExport { format, .. }, DagNodeKind::Export { label, format: dag_format, .. }) => {
                    *label = format.to_uppercase();
                    *dag_format = format.clone();
                }
                _ => continue,
            }
            self.dag.graph.fit_content_size(slot);
            written += 1;
        }
        written
    }

    #[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
    pub fn sync_dag_ghost(&mut self) {
        self.dag.pointer.set_ghost_node(self.ghost_node.clone());
    }

    /// 🔁️ Brings the canvas up to the document after an edit, writing only the nodes and wires that differ.
    pub fn rebuild_dag(&mut self) {
        let fixture = self.project_edited_dag();
        self.dag.sync_host_snapshot(fixture);
        self.dag.viewport.set_viewport(self.viewport_w, self.viewport_h, self.viewport_dpr);
        self.settle_dag();
    }

    /// 🏗️ Builds the canvas anew for a document that was just opened.
    pub fn rebuild_dag_anew(&mut self) {
        let fixture = self.project_edited_dag();
        let theme = self.dag.viewport.canvas_theme;
        let automatic_lod = self.dag.viewport.automatic_lod();
        let forced_draw_lod = self.dag.viewport.forced_draw_lod_label().map(str::to_string);
        let (locale, reduced_motion) = (self.dag.graph.scene.locale.take(), self.dag.viewport.reduced_motion);
        let facts = std::mem::take(&mut self.dag.graph.scene.facts);
        self.dag.replace_host_snapshot_without_layout(fixture);
        self.dag.graph.scene.locale = locale;
        self.dag.graph.scene.facts = facts;
        self.dag.viewport.reduced_motion = reduced_motion;
        self.dag.viewport.canvas_theme = theme;
        self.dag.viewport.set_viewport(self.viewport_w, self.viewport_h, self.viewport_dpr);
        self.dag.viewport.set_automatic_lod(automatic_lod);
        if let Some(label) = forced_draw_lod {
            self.dag.viewport.set_forced_draw_lod_label(&label);
        }
        self.settle_dag();
    }

    fn project_edited_dag(&mut self) -> DagHostSnapshot {
        let fixture = self.build_dag_host_snapshot_v1();
        if self.pending_change || self.gesture_active {
            let kept: BTreeSet<&str> = fixture.edges.iter().map(|edge| edge.id.as_str()).collect();
            let dropped: Vec<FlowMutation> = self.host_snapshot.synapses.iter().filter(|synapse| !kept.contains(synapse.id.as_str())).map(|synapse| FlowMutation::RemoveSynapse(RemoveSynapse { id: synapse.id.clone() })).collect();
            self.pending_leaves.extend(dropped);
        }
        fixture
    }

    fn settle_dag(&mut self) {
        self.dag.pointer.set_ghost_node(self.ghost_node.clone());
        self.dag.minimap.set_minimap_widget_visible(true);
        self.dag.graph.fit_preview_sizes();
        self.refresh_node_facts();
        self.sync_preview_dimmed();
        self.sync_from_dag();
    }

    pub(super) fn sync_preview_dimmed(&mut self) {
        let off = self.preview_off_widget_ids();
        set_dimmed(&mut self.dag.graph, &mut self.dag.paint, &off);
    }
}
