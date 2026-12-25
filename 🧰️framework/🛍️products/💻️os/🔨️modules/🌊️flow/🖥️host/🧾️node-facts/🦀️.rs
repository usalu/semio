//! 🧾️ Flow node facts: what a flow host tells the canvas about each node. Names, types and controls change with the graph or the language; values and errors change with an evaluation.

use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, OperatorInfo, Value};
use semio_framework_artifact_flow_flow::{artifact::*, function_mode, node_extension, widget_id_for, FlowGraphIndex};
use semio_os_flow_operators::extensions::schema::{FlowControlKind, FlowExtensionSurface, FlowText};
use semio_os_infinite_board_dag_model::{dag_extension_missing_error, dag_function_mode_word, dag_widget_kind_word, DagControlFact, DagControlKind, DagErrorFact, DagNodeFacts, DagNodeShape, DagPortFacts};
use semio_os_infinite_directed_presentation::{DagNodeSpec, IoPortSpec};
use std::collections::{BTreeMap, BTreeSet};

const PREVIEW_CHARS: usize = 80;
const SHORT_ERROR_CHARS: usize = 24;

/// 🔤️ The text of a scalar; `None` for null.
pub fn flow_atom_text(atom: &Atom) -> Option<String> {
    match atom {
        Atom::Null => None,
        Atom::Boolean(value) => Some(value.to_string()),
        Atom::Integer(value) => Some(value.to_string()),
        Atom::Decimal(value) => Some(value.to_string()),
        Atom::String(value) => Some(value.chars().take(PREVIEW_CHARS).collect()),
    }
}

/// 📊️ Writes the current value of one port: its text, or the item count of a list.
pub fn flow_port_value(port: &mut DagPortFacts, value: Option<&Value>) {
    (port.value, port.value_is_typed_text, port.item_count) = (None, false, None);
    let Some(value) = value else {
        return;
    };
    if let Some(atom) = value.as_atom() {
        port.value_is_typed_text = matches!(atom, Atom::String(_));
        port.value = flow_atom_text(atom);
    } else if let Some(dictionary) = value.as_dictionary() {
        if let Some(inner) = dictionary.get("value").and_then(Value::as_atom) {
            port.value_is_typed_text = matches!(inner, Atom::String(_));
            port.value = flow_atom_text(inner);
        } else {
            let items = dictionary.keys().filter(|key| key.parse::<usize>().is_ok()).count();
            port.item_count = (items > 0 || dictionary.len() == 0).then_some(items as u64);
        }
    }
}

/// 🚨️ The failure an evaluation reported, with a first line short enough for a narrow node.
pub fn flow_evaluation_error(message: &str) -> DagErrorFact {
    let short = message.lines().next().unwrap_or_default().chars().take(SHORT_ERROR_CHARS).collect();
    DagErrorFact { message: message.to_string(), short, persistent: false }
}

fn cardinality_text(cardinality: &Cardinality) -> String {
    match cardinality {
        Cardinality::ExactlyOne => "1".into(),
        Cardinality::ZeroOrOne => "0..1".into(),
        Cardinality::ZeroOrMore => "0..*".into(),
        Cardinality::OneOrMore => "1..*".into(),
        Cardinality::Exactly(count) => count.to_string(),
    }
}

fn typed_port(spec: &ChannelSpec) -> DagPortFacts {
    let types = if spec.value_types.is_empty() { &spec.item_types } else { &spec.value_types };
    DagPortFacts {
        type_label: (!types.is_empty()).then(|| types.join(" | ")),
        cardinality: Some(cardinality_text(&spec.cardinality)),
        default: spec.default.as_ref().and_then(Value::as_atom).and_then(flow_atom_text),
        ..Default::default()
    }
}

fn control_kind(kind: FlowControlKind) -> DagControlKind {
    match kind {
        FlowControlKind::Slider => DagControlKind::Slider,
        FlowControlKind::Number | FlowControlKind::Text => DagControlKind::Text,
        FlowControlKind::Toggle => DagControlKind::Toggle,
        FlowControlKind::Choice => DagControlKind::Choice,
        FlowControlKind::Color => DagControlKind::Colour,
        FlowControlKind::Date => DagControlKind::Date,
        FlowControlKind::Button | FlowControlKind::File => DagControlKind::Button,
    }
}

/// 🧩️ What the graph itself and the installed extensions say about nodes.
pub struct FlowNodeCatalogue<'a> {
    pub operators: &'a dyn Fn(&str) -> Option<&'a OperatorInfo>,
    pub surfaces: &'a [FlowExtensionSurface],
    pub locale: Option<&'a str>,
    pub wires: &'a FlowGraphIndex<'a>,
}

impl FlowNodeCatalogue<'_> {
    fn word(&self, text: &FlowText) -> Option<String> {
        match self.locale? {
            "en" => Some(text.en.clone()),
            "de" => Some(text.de.clone()),
            _ => None,
        }
    }

    fn mode_word(&self, params: &Dictionary) -> Option<String> {
        let mode = function_mode(params);
        (mode != "once").then(|| dag_function_mode_word(self.locale.unwrap_or_default(), mode))
    }

    /// 🏗️ Names, summary, category, port types, the declared control of the first unwired channel and a missing extension.
    pub fn facts(&self, widget: &Widget, node: &DagNodeSpec) -> DagNodeFacts {
        let (id, neuron_kind, params) = match widget {
            Widget::Neuron { id, neuron_kind, params, .. } => (id, neuron_kind, params),
            Widget::Cluster { params, .. } => return DagNodeFacts { mode: self.mode_word(params), ..Default::default() },
            Widget::Variable { .. } => return DagNodeFacts { shape: Some(DagNodeShape::Variable), ..Default::default() },
            _ => return DagNodeFacts::default(),
        };
        let translation = self.surfaces.iter().find_map(|surface| surface.translations.get(neuron_kind));
        let mut facts = DagNodeFacts {
            title: translation.and_then(|found| found.name.as_ref()).and_then(|text| self.word(text)),
            summary: translation.and_then(|found| found.summary.as_ref()).and_then(|text| self.word(text)),
            category: translation.and_then(|found| found.group.as_ref()).map(|group| group.en.clone()),
            ..Default::default()
        };
        let operator = (self.operators)(neuron_kind);
        let ports = |ports: &[IoPortSpec], specs: Option<&[ChannelSpec]>| -> BTreeMap<String, DagPortFacts> {
            ports
                .iter()
                .filter_map(|port| {
                    let mut found = specs.and_then(|specs| specs.iter().find(|spec| spec.name == port.id)).map(typed_port).unwrap_or_default();
                    found.name = translation.and_then(|words| words.channels.get(&port.id)).and_then(|text| self.word(text));
                    (found != DagPortFacts::default()).then(|| (port.id.clone(), found))
                })
                .collect()
        };
        facts.inputs = ports(node.inputs(), operator.map(|info| info.inputs.as_slice()));
        facts.outputs = ports(node.outputs(), operator.map(|info| info.outputs.as_slice()));
        let wired: BTreeSet<&str> = self.wires.inbound(id).map(|synapse| synapse.to_port.as_str()).collect();
        facts.control = self.surfaces.iter().flat_map(|surface| &surface.controls).find(|control| control.operator == *neuron_kind && !wired.contains(control.channel.as_str())).map(|control| {
            let held = params.get(&control.channel).and_then(Value::as_atom).and_then(flow_atom_text);
            let fallback = || facts.inputs.get(&control.channel).and_then(|port| port.default.clone());
            DagControlFact { kind: control_kind(control.kind), value: held.or_else(fallback).unwrap_or_default() }
        });
        if neuron_kind == neural_engine::CALL_KIND {
            facts.mode = self.mode_word(params);
        }
        facts.shape = match neuron_kind.as_str() {
            neural_engine::CALL_KIND => Some(DagNodeShape::Call),
            "artifact.read" => Some(DagNodeShape::ArtifactRead),
            "artifact.create" => Some(DagNodeShape::ArtifactCreate),
            "artifact.update" => Some(DagNodeShape::ArtifactUpdate),
            _ => (function_mode(params) != "once").then_some(DagNodeShape::Loop),
        };
        if operator.is_none() {
            facts.error = self.locale.and_then(|locale| node_extension(params).and_then(|origin| dag_extension_missing_error(locale, &origin.id)));
        }
        facts
    }
}

/// 🏷️ What one node is named from: the name a person gave it, the word for its operator or kind, and the nodes wired into it.
#[derive(Clone, Debug, Default)]
pub struct FlowNameSource {
    pub label: Option<String>,
    pub word: String,
    pub inputs: Vec<usize>,
}

/// 🪪️ One distinct name per node: the person's own label, else the word. Nodes sharing a name add the names of what is wired
/// into them (`Add · Radius`), and those still sharing one count up in document order (`Add · Radius 2`).
pub fn flow_distinct_names(sources: &[FlowNameSource]) -> Vec<String> {
    let bases: Vec<&str> = sources.iter().map(|source| source.label.as_deref().unwrap_or(&source.word)).collect();
    let counted = |names: &[String]| {
        names.iter().fold(BTreeMap::<String, usize>::new(), |mut counts, name| {
            *counts.entry(name.clone()).or_default() += 1;
            counts
        })
    };
    let plain: Vec<String> = bases.iter().map(|base| base.to_string()).collect();
    let shared = counted(&plain);
    let qualified: Vec<String> = sources
        .iter()
        .zip(&plain)
        .map(|(source, base)| {
            let mut named = BTreeSet::new();
            let wired: Vec<&str> = source.inputs.iter().filter_map(|index| bases.get(*index).copied()).filter(|input| named.insert(*input)).collect();
            if shared[base] > 1 && !wired.is_empty() { format!("{base} · {}", wired.join(", ")) } else { base.clone() }
        })
        .collect();
    let repeated = counted(&qualified);
    let mut ordinals = BTreeMap::<&str, usize>::new();
    let mut taken: BTreeSet<String> = qualified.iter().filter(|name| repeated[*name] == 1).cloned().collect();
    qualified
        .iter()
        .map(|name| {
            if repeated[name] == 1 {
                return name.clone();
            }
            let ordinal = ordinals.entry(name.as_str()).or_insert(1);
            loop {
                let numbered = format!("{name} {ordinal}");
                *ordinal += 1;
                if taken.insert(numbered.clone()) {
                    return numbered;
                }
            }
        })
        .collect()
}

/// 🌱️ Whether `id` is one a command minted from `stem`: the stem alone or followed by serials and replica tags.
fn minted_id(id: &str, stem: &str) -> bool {
    id.strip_prefix(stem).is_some_and(|rest| {
        rest.is_empty() || rest.strip_prefix('_').is_some_and(|serials| serials.split('_').all(|serial| !serial.is_empty() && (serial.bytes().all(|byte| byte.is_ascii_digit()) || (serial.len() == 10 && serial.bytes().all(|byte| byte.is_ascii_hexdigit())))))
    })
}

/// 🪪️ The distinct name of every widget, in the order of `widgets`, the same for the canvas, the outline and the inspector.
/// `shown` answers the name a host already has for a widget whose operator or kind has no word in `locale`.
pub fn flow_node_names(widgets: &[Widget], synapses: &[SynapseSpec], surfaces: &[FlowExtensionSurface], locale: Option<&str>, shown: &dyn Fn(&Widget) -> String) -> Vec<String> {
    let index: BTreeMap<&str, usize> = widgets.iter().enumerate().map(|(at, widget)| (widget_id_for(widget), at)).collect();
    let wires = FlowGraphIndex::new(widgets, synapses);
    let sources: Vec<FlowNameSource> = widgets
        .iter()
        .map(|widget| {
            let id = widget_id_for(widget);
            let (stem, own) = match widget {
                Widget::Neuron { neuron_kind, params, .. } => (neuron_kind.replace('.', "_"), matches!(neuron_kind.as_str(), "input" | "output").then(|| params.get("label").or_else(|| params.get("channel")).and_then(|value| value.as_atom()).and_then(|atom| atom.as_str())).flatten()),
                Widget::InputSlider { label, .. } => ("slider".into(), Some(label.as_str())),
                Widget::InputNote { .. } => ("note".into(), None),
                Widget::InputImage { .. } => ("image".into(), None),
                Widget::Variable { name, .. } => ("variable".into(), Some(name.as_str())),
                Widget::OutputPreview { .. } => ("preview".into(), None),
                Widget::OutputAction { .. } => ("action".into(), None),
                Widget::OutputExport { .. } => ("export".into(), None),
                Widget::Cluster { name, .. } => ("cluster".into(), Some(name.as_str())),
            };
            let translated = match widget {
                Widget::Neuron { neuron_kind, .. } => surfaces.iter().find_map(|surface| surface.translations.get(neuron_kind)).and_then(|found| found.name.as_ref()).and_then(|text| match locale? {
                    "en" => Some(text.en.clone()),
                    "de" => Some(text.de.clone()),
                    _ => None,
                }),
                _ => locale.and_then(|locale| dag_widget_kind_word(locale, &stem)),
            };
            FlowNameSource {
                label: own.filter(|label| !label.trim().is_empty()).map(str::to_string).or_else(|| (!minted_id(id, &stem)).then(|| id.to_string())),
                word: translated.unwrap_or_else(|| shown(widget)),
                inputs: wires.inbound(id).filter_map(|synapse| index.get(synapse.from.as_str()).copied()).collect(),
            }
        })
        .collect();
    flow_distinct_names(&sources)
}

/// 🏷️ Writes onto each scene node, given as its widget id and label, the name [`flow_node_names`] has for it in `locale`.
pub fn flow_label_nodes<'a>(nodes: impl IntoIterator<Item = (&'a str, &'a mut Option<String>)>, widgets: &[Widget], synapses: &[SynapseSpec], surfaces: &[FlowExtensionSurface], locale: &str) {
    let mut labels: BTreeMap<&str, &mut Option<String>> = nodes.into_iter().collect();
    let shown = |widget: &Widget| {
        let id = widget_id_for(widget);
        labels.get(id).and_then(|label| (**label).clone()).unwrap_or_else(|| id.to_string())
    };
    let names = flow_node_names(widgets, synapses, surfaces, Some(locale), &shown);
    for (widget, name) in widgets.iter().zip(names) {
        if let Some(label) = labels.get_mut(widget_id_for(widget)) {
            **label = Some(name);
        }
    }
}

/// 📥️ What one evaluation says about one node.
#[derive(Clone, Copy, Default)]
pub struct FlowNodeOutcome<'a> {
    pub inputs: Option<&'a Dictionary>,
    pub outputs: Option<&'a Dictionary>,
    pub params: Option<&'a Dictionary>,
    pub error: Option<&'a str>,
    pub locale: Option<&'a str>,
}

/// 🔁️ Replaces the values, the notices and the evaluation error in `facts`; a lasting error such as a missing extension stays.
pub fn flow_apply_outcome(facts: &mut DagNodeFacts, node: &DagNodeSpec, outcome: FlowNodeOutcome<'_>) {
    let write = |ports: &mut BTreeMap<String, DagPortFacts>, specs: &[IoPortSpec], values: Option<&Dictionary>, held: Option<&Dictionary>| {
        for port in specs {
            let value = values.and_then(|values| values.get(&port.id)).or_else(|| held.and_then(|held| held.get(&port.id)));
            let mut found = ports.remove(&port.id).unwrap_or_default();
            flow_port_value(&mut found, value);
            if found != DagPortFacts::default() {
                ports.insert(port.id.clone(), found);
            }
        }
    };
    let disabled = outcome.outputs.is_some_and(neural_engine::is_disabled_answer);
    write(&mut facts.inputs, node.inputs(), outcome.inputs, outcome.params);
    write(&mut facts.outputs, node.outputs(), outcome.outputs.filter(|_| !disabled), None);
    facts.notice = outcome.outputs.zip(outcome.locale).and_then(|(outputs, locale)| neural_engine::output_notice_line(outputs, locale));
    if !facts.error.as_ref().is_some_and(|error| error.persistent) {
        let reported = outcome.error.or_else(|| outcome.outputs.and_then(|outputs| outputs.get("error")).and_then(Value::as_atom).and_then(Atom::as_str));
        facts.error = reported.filter(|_| !disabled).map(flow_evaluation_error);
    }
}

/// 🧳️ Keeps the last values and evaluation error across a rebuild of the names and types.
pub fn flow_carry_outcome(previous: &DagNodeFacts, facts: &mut DagNodeFacts) {
    for (ports, old) in [(&mut facts.inputs, &previous.inputs), (&mut facts.outputs, &previous.outputs)] {
        for (id, port) in old {
            if port.value.is_some() || port.item_count.is_some() {
                let found = ports.entry(id.clone()).or_default();
                (found.value, found.value_is_typed_text, found.item_count) = (port.value.clone(), port.value_is_typed_text, port.item_count);
            }
        }
    }
    if facts.error.is_none() {
        facts.error = previous.error.clone().filter(|error| !error.persistent);
    }
    if facts.notice.is_none() {
        facts.notice = previous.notice.clone();
    }
}
