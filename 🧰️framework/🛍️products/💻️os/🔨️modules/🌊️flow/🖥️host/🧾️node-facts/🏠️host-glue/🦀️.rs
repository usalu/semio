//! 🏠️ Hands the node facts of this host to its canvas. See [`super`].

use super::error_words::flow_error_text;
use super::*;
use semio_os_flow_host_node_facts::{flow_apply_outcome, flow_carry_outcome, flow_node_names, FlowNodeCatalogue, FlowNodeOutcome, flow_evaluation_error};
use semio_framework_artifact_flow_flow::FlowGraphIndex;
use semio_os_flow_operators::catalogue::flow_text_surfaces;

impl FlowHost {
    /// 🌐️ Sets the language the canvas writes in and whether it may animate, then rewrites what it knows about every node.
    pub fn set_presentation(&mut self, locale: &str, reduced_motion: bool) {
        self.dag.viewport.reduced_motion = reduced_motion;
        self.dag.graph.scene.locale = Some(locale.to_string());
        self.refresh_node_facts();
    }

    /// 🧾️ Rewrites every node's facts after the graph or the language changed, keeping its values.
    pub fn refresh_node_facts(&mut self) {
        let surfaces = flow_text_surfaces();
        let infos = self.kind_infos.get();
        let wires = FlowGraphIndex::new(&self.host_snapshot.widgets, &self.host_snapshot.synapses);
        let catalogue = FlowNodeCatalogue { operators: &|kind: &str| infos.get(&kind.to_string()), surfaces: &surfaces, locale: self.dag.graph.scene.locale.as_deref(), wires: &wires };
        let channels = self.current_channels.as_deref().or(self.previous_channels.as_deref());
        let shown = |widget: &Widget| self.dag.graph.scene.slot_of(widget_id_for(widget)).and_then(|slot| self.dag.graph.host_snapshot.nodes.get(slot)).map_or_else(|| widget_id_for(widget).to_string(), |node| node.name.clone());
        let names = flow_node_names(&self.host_snapshot.widgets, &self.host_snapshot.synapses, &surfaces, self.dag.graph.scene.locale.as_deref(), &shown);
        let mut found = Vec::new();
        for (widget, name) in self.host_snapshot.widgets.iter().zip(names) {
            let id = widget_id_for(widget);
            let Some(node) = self.dag.graph.scene.slot_of(id).and_then(|slot| self.dag.graph.host_snapshot.nodes.get(slot)) else {
                continue;
            };
            let mut facts = catalogue.facts(widget, node);
            facts.title = (name != node.name).then_some(name);
            if let Some(previous) = self.dag.graph.scene.facts.get(id) {
                flow_carry_outcome(previous, &mut facts);
            }
            if let Some(channels) = channels.filter(|channels| channels.outputs.get(id).is_some()) {
                let params = if let Widget::Neuron { params, .. } = widget { Some(params) } else { None };
                flow_apply_outcome(&mut facts, node, FlowNodeOutcome { inputs: channels.inputs.get(id), outputs: channels.outputs.get(id), params, error: None, locale: self.dag.graph.scene.locale.as_deref() });
                if let Some((text, error)) = reworded(channels.outputs.get(id), self.dag.graph.scene.locale.as_deref()).zip(facts.error.as_mut().filter(|error| !error.persistent)) {
                    *error = flow_evaluation_error(&text);
                }
            }
            if facts != Default::default() {
                found.push((id.to_string(), facts));
            }
        }
        self.dag.graph.set_all_node_facts(found);
    }

    /// 🔁️ Tells the canvas the values and errors of one evaluation; only nodes whose outcome differs are touched.
    pub(super) fn publish_node_outcomes(&mut self, inputs: &HistoryFoldIndex<String, Dictionary>, outputs: &HistoryFoldIndex<String, Dictionary>, errors: &BTreeMap<String, String>) {
        for widget in &self.host_snapshot.widgets {
            let id = widget_id_for(widget);
            let Some(node) = self.dag.graph.scene.slot_of(id).and_then(|slot| self.dag.graph.host_snapshot.nodes.get(slot)) else {
                continue;
            };
            let previous = self.dag.graph.scene.facts.get(id);
            let mut facts = previous.cloned().unwrap_or_default();
            let params = if let Widget::Neuron { params, .. } = widget { Some(params) } else { None };
            flow_apply_outcome(&mut facts, node, FlowNodeOutcome { inputs: inputs.get(id), outputs: outputs.get(id), params, error: errors.get(&id.to_string()).map(String::as_str), locale: self.dag.graph.scene.locale.as_deref() });
            if let Some((text, error)) = reworded(outputs.get(id), self.dag.graph.scene.locale.as_deref()).zip(facts.error.as_mut().filter(|error| !error.persistent)) {
                *error = flow_evaluation_error(&text);
            }
            if previous.map_or(facts != Default::default(), |previous| *previous != facts) {
                self.dag.graph.set_node_facts(id, Some(facts));
            }
        }
    }

    /// 📤️ [`Self::publish_node_outcomes`] of the channels this host holds now.
    pub(super) fn publish_current_outcomes(&mut self) {
        if let Some(channels) = self.current_channels.take() {
            self.publish_node_outcomes(&channels.inputs, &channels.outputs, &BTreeMap::new());
            self.current_channels = Some(channels);
        }
    }

    /// 🧲️ Moves the named widgets together off every node they cover, as part of the edit in progress; call it after a paste or once a node has grown.
    pub fn settle_widgets(&mut self, ids: &[&str]) -> Result<(), FlowCoreError> {
        let moved: Vec<(usize, f64, f64)> = ids.iter().filter_map(|id| self.dag.graph.scene.slot_of(id)).filter_map(|slot| self.dag.graph.host_snapshot.nodes.get(slot).map(|node| (slot, node.x, node.y))).collect();
        let (dx, dy) = self.dag.graph.drop_offset(&moved);
        if (dx, dy) == (0.0, 0.0) {
            return Ok(());
        }
        for (slot, x, y) in moved {
            let Some(id) = self.dag.graph.host_snapshot.nodes.get(slot).map(|node| node.id.clone()) else {
                continue;
            };
            self.host_snapshot.layout.insert(id.clone(), WidgetLayout { x: x + dx, y: y + dy });
            self.dag.graph.set_widget_position(&id, x + dx, y + dy)?;
        }
        let placed = self.layout_leaf(ids.iter().copied());
        self.note_leaves(placed);
        Ok(())
    }

    /// 🚨️ Writes the messages of reported node failures and clears those of nodes reported as done.
    pub(super) fn publish_node_errors(&mut self, statuses: &DagNodeStatuses) {
        for (id, status) in statuses {
            let mut facts = self.dag.graph.scene.facts.get(id).cloned().unwrap_or_default();
            if facts.error.as_ref().is_some_and(|error| error.persistent) {
                continue;
            }
            let error = match status {
                DagNodeEvaluationStatus::Error { message } => Some(semio_os_flow_host_node_facts::flow_evaluation_error(message)),
                DagNodeEvaluationStatus::Ok {} | DagNodeEvaluationStatus::Disabled {} => None,
                _ => continue,
            };
            if facts.error != error {
                facts.error = error;
                self.dag.graph.set_node_facts(id, Some(facts));
            }
        }
    }
}

/// 🌐️ The sentence of the failed `output` in the canvas language, from the fault it carries; `None` for an operator's own words.
fn reworded(output: Option<&Dictionary>, locale: Option<&str>) -> Option<String> {
    let fault = output?.get(neural::FAULT_KEY).and_then(neural::Value::as_dictionary)?;
    flow_error_text(fault, locale?)
}
