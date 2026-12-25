//! 🔌️ Port value types: side, declared types, compatibility and synapse port resolution.

use super::*;

/// 📥️ Load normalization of a freshly decoded document: the first widget of every identity stays and each later duplicate is retired cold.
pub fn deduplicated_loaded_widgets(mut loaded: FlowHostSnapshot) -> FlowHostSnapshot {
    let mut seen = BTreeSet::new();
    let (kept, duplicates): (Vec<_>, Vec<_>) = loaded.widgets.into_iter().partition(|widget| seen.insert(widget_id_for(widget).to_string()));
    loaded.widgets = kept;
    duplicates.into_iter().for_each(|widget| widget.retire_cold());
    loaded
}



/// 🔌️ Which side of a node a port sits on — the ONE thing that decides whether a port id is looked
/// up in a widget's inputs or its outputs, since `"{nodeId}@{portId}"` carries no direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortSide {
    Input,
    Output,
}

/// 🔤️ The value schemas one endpoint declares, read straight off the port the operator catalogue
/// published — an untyped declared port answers with an empty list; connection admission separately checks exact endpoint identity.
/// An output of a neuron that runs over a list also carries `list`.
pub fn widget_port_value_types(widget_id: &str, port_id: &str, side: PortSide, widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> Vec<String> {
    let Some(widget) = widgets.iter().find(|widget| widget_id_for(widget) == widget_id) else {
        return Vec::new();
    };
    let (inputs, outputs, _, _) = widget_io_ports(widget, synapses, kind_infos);
    let ports = if side == PortSide::Output { outputs } else { inputs };
    let mapped = side == PortSide::Output && semio_framework_artifact_flow_flow::runs_over_list(widgets, synapses, kind_infos, widget_id);
    ports.iter().find(|port| port.id == port_id).and_then(|port| { let mut value_type = port.value_type.clone(); if mapped { semio_framework_artifact_flow_flow::publish_list_type(&mut value_type) } value_type }).map(|declared| declared.split(',').filter(|entry| !entry.is_empty()).map(str::to_string).collect()).unwrap_or_default()
}

/// 🔌️ The ONE port-compatibility rule the flow graph enforces, over the value schemas both ends
/// declare: a pair is refused only when both sides declare and the sets are disjoint. A list output is
/// always accepted, because a single input runs once per item of it.
///
/// @see `🧫️fixtures/🔌️port-types/🔣️.json` — the fixture that owns the pairs
/// @see `neural_engine::Registry::channel_compatible` — the same rule over two `ChannelSpec`s
pub fn port_value_types_compatible(source: &[String], target: &[String]) -> bool {
    if source.is_empty() || target.is_empty() || source.iter().any(|provided| provided == "list") {
        return true;
    }
    source.iter().any(|provided| target.iter().any(|accepted| accepted == provided))
}

/// 🔎️ Whether the widget declares exactly this port on this side.
pub fn widget_has_declared_port(widget_id: &str, port_id: &str, side: PortSide, widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> bool {
    widgets.iter().find(|widget| widget_id_for(widget) == widget_id).is_some_and(|widget| {
        let (inputs, outputs, _, _) = widget_io_ports(widget, synapses, kind_infos);
        (if side == PortSide::Output { outputs } else { inputs }).iter().any(|port| port.id == port_id)
    })
}

/// 📤️ Whether the widget declares any output port.
pub fn widget_has_output(widget_id: &str, widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> bool {
    widgets.iter().any(|w| widget_id_for(w) == widget_id && !widget_io_ports(w, synapses, kind_infos).1.is_empty())
}

/// 🔌️ The port ids one projected node declares, side by side, as the board keys its handles.
pub struct NodePorts<'n> {
    inputs: (BTreeSet<&'n str>, Option<&'n str>),
    outputs: (BTreeSet<&'n str>, Option<&'n str>),
}

impl<'n> NodePorts<'n> {
    /// 🧮️ Indexes the ports of one projected node.
    pub fn of(node: &'n DagNodeSpec) -> Self {
        fn side(ports: &[IoPortSpec]) -> (BTreeSet<&str>, Option<&str>) {
            (ports.iter().map(|port| port.id.as_str()).collect(), ports.first().map(|port| port.id.as_str()))
        }
        Self { inputs: side(node.inputs()), outputs: side(node.outputs()) }
    }

    /// 🚏️ Maps a wire end onto a declared port. An exact id is kept. A default name
    /// ([`semio_framework_artifact_flow_flow::selects_default_port`]) selects the first port on that side.
    /// An unknown port stays unresolved so the canvas draws no wire.
    pub fn resolve(&self, requested: &str, side: PortSide) -> Option<String> {
        let (declared, first) = if side == PortSide::Output { &self.outputs } else { &self.inputs };
        if declared.contains(requested) {
            return Some(requested.to_string());
        }
        if semio_framework_artifact_flow_flow::selects_default_port(requested, side == PortSide::Input) { first.map(str::to_string) } else { None }
    }
}

/// 🥇️ The first output port of a widget, empty when it has none.
pub fn first_output_port(widget_id: &str, widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> String {
    widgets.iter().find(|w| widget_id_for(w) == widget_id).and_then(|w| widget_io_ports(w, synapses, kind_infos).1.first().map(|port| port.id.clone())).unwrap_or_default()
}

/// 🚪️ The first input port of a widget, empty for sinks and unknown widgets.
pub fn first_input_port(widget_id: &str, widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> String {
    widgets
        .iter()
        .find(|w| widget_id_for(w) == widget_id)
        .map(|w| match w {
            Widget::OutputPreview { .. } | Widget::OutputAction { .. } | Widget::OutputExport { .. } => String::new(),
            _ => widget_io_ports(w, synapses, kind_infos).0.first().map(|port| port.id.clone()).unwrap_or_default(),
        })
        .unwrap_or_default()
}

/// 📥️ Whether the widget can take an incoming wire.
pub fn widget_has_input(widget_id: &str, widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> bool {
    widgets.iter().any(|w| {
        if widget_id_for(w) != widget_id {
            return false;
        }
        matches!(w, Widget::OutputPreview { .. } | Widget::OutputAction { .. } | Widget::OutputExport { .. }) || !widget_io_ports(w, synapses, kind_infos).0.is_empty()
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
