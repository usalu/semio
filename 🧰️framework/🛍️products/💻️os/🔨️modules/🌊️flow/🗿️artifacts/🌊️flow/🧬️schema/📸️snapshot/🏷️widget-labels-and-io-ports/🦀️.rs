//! 🏷️ Widget labels and IO ports of the flow snapshot: the widget label and display meta, the variable and cluster layouts and the default neuron and widget IO ports. See [`super`].

use super::*;

// #region 🔖️Document
pub fn widget_label(widget: &Widget) -> String {
    match widget {
        Widget::Neuron { neuron_kind, .. } => neuron_kind.clone(),
        Widget::InputSlider { label, .. } => label.clone(),
        Widget::InputNote { .. } => "Note".into(),
        Widget::InputImage { .. } => "Image".into(),
        Widget::Variable { name, .. } => name.clone(),
        Widget::OutputPreview { .. } => "Preview".into(),
        Widget::OutputAction { action, .. } => action.clone(),
        Widget::OutputExport { format, .. } => format.to_uppercase(),
        Widget::Cluster { name, .. } => {
            if name.is_empty() {
                "Cluster".into()
            } else {
                name.clone()
            }
        }
    }
}

pub fn widget_display_meta(widget: &Widget, kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> (String, String, String) {
    match widget {
        Widget::Neuron { neuron_kind, params, .. } => kind_infos.get(neuron_kind).map_or_else(
            || {
                if let Some(function) = params.get(CALL_NAME).and_then(NeuralValue::as_atom).and_then(Atom::as_str).filter(|function| neuron_kind == neural::CALL_KIND && !function.is_empty()) {
                    let (name, abbreviation) = normalize_node_display(function, function);
                    return (name, abbreviation, "emoji:📞️".into());
                }
                let label = node_extension(params).map_or_else(|| neuron_kind.clone(), |extension| extension.label);
                let (name, abbreviation) = normalize_node_display(&label, &label);
                (name, abbreviation, String::new())
            },
            |info| (info.name.clone(), info.abbreviation.clone(), info.icon.clone()),
        ),
        Widget::InputSlider { label, .. } => (label.clone(), label.clone(), "emoji:🎚️".into()),
        Widget::InputNote { .. } => ("Note".into(), "Note".into(), "emoji:📝️".into()),
        Widget::InputImage { .. } => ("Image".into(), "Image".into(), "emoji:🖼️".into()),
        Widget::Variable { name, .. } => (name.clone(), name.chars().take(3).collect::<String>(), "emoji:🔣️".into()),
        Widget::OutputPreview { .. } => ("Preview".into(), "Preview".into(), "emoji:👁️".into()),
        Widget::OutputAction { action, .. } => {
            let title = if action.is_empty() { "Action" } else { action.as_str() };
            let (name, abbreviation) = normalize_node_display(title, title);
            (name, abbreviation, "emoji:⚡️".into())
        }
        Widget::OutputExport { format, .. } => export_widget_display_meta(format),
        Widget::Cluster { name, .. } => {
            let title = if name.is_empty() { "Cluster" } else { name.as_str() };
            let (display_name, abbreviation) = normalize_node_display(title, title);
            (display_name, abbreviation, "emoji:🧩️".into())
        }
    }
}

fn variable_port_label(name: &str) -> (String, String, String) {
    let code: String = name.chars().take(1).collect::<String>().to_uppercase();
    let abbrev: String = if name.len() <= 3 { name.to_string() } else { name.chars().take(3).collect() };
    let code = if code.is_empty() { "V".into() } else { code };
    let abbrev = if abbrev.is_empty() { "val".into() } else { abbrev };
    (code, abbrev, name.to_string())
}

pub fn variable_io_ports(name: &str, schema: &str) -> (Vec<IoPortSpec>, Vec<IoPortSpec>) {
    let (code, abbrev, full_name) = variable_port_label(name);
    let mut input = IoPortSpec::named(&code, &abbrev, name, &full_name);
    input.value_type = Some(schema.to_string());
    let mut output = IoPortSpec::named(&code, &abbrev, name, &full_name);
    output.value_type = Some(schema.to_string());
    (vec![input], vec![output])
}

/// 🎚️ The mode a function node's parameters name; absent means `once`.
pub fn function_mode(params: &Dictionary) -> &str {
    params.get("mode").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()).unwrap_or("once")
}

/// 📞️ The port names a `call` node takes from the function it names, in the order of its mode.
pub fn call_port_names(function_id: &str, mode: &str, tree: &Tree) -> (Vec<String>, Vec<String>) {
    let info = neural::ColdOwner::new(function_operator_info(function_id, function_id, mode, tree));
    (info.inputs.iter().map(|spec| spec.name.clone()).collect(), info.outputs.iter().map(|spec| spec.name.clone()).collect())
}

/// 🗃️ Every function of the document, one per cluster at any depth, as its id, its name and its body.
pub fn document_functions(widgets: &[Widget]) -> Vec<(&str, &str, &Tree)> {
    fn inner<'a>(tree: &'a Tree, found: &mut Vec<(&'a str, &'a str, &'a Tree)>) {
        for neuron in &tree.neurons {
            let Some(body) = neuron.tree.as_deref() else { continue };
            found.push((neuron.id.as_str(), neuron.params.get("name").and_then(NeuralValue::as_atom).and_then(Atom::as_str).unwrap_or_default(), body));
            inner(body, found);
        }
    }
    let mut found = Vec::new();
    for widget in widgets {
        let Widget::Cluster { id, name, tree, .. } = widget else { continue };
        found.push((id.as_str(), name.as_str(), tree));
        inner(tree, &mut found);
    }
    found
}

/// 🤝️ What a `call` node takes from the function it names.
struct CallContract {
    name: String,
    inputs: Vec<(String, String)>,
    outputs: Vec<(String, String)>,
}

/// 📜️ The contract of the function `params` names among `functions`; `None` for a function that is gone.
fn call_contract(functions: &[(&str, &str, &Tree)], params: &Dictionary) -> Option<CallContract> {
    let function = params.get("function").and_then(NeuralValue::as_atom).and_then(Atom::as_str)?;
    let (id, name, tree) = functions.iter().find(|(id, ..)| *id == function)?;
    let named = |specs: &[ChannelSpec]| specs.iter().map(|spec| (spec.name.clone(), spec.label.clone().unwrap_or_else(|| spec.name.clone()))).collect::<Vec<_>>();
    let info = neural::ColdOwner::new(function_operator_info(id, name, function_mode(params), tree));
    Some(CallContract { name: (*name).to_string(), inputs: named(&info.inputs), outputs: named(&info.outputs) })
}

/// ✍️ Writes `contract` on the `call` node `widget`.
fn apply_call_contract(widget: &mut Widget, contract: CallContract) {
    let Widget::Neuron { params, input_ports, output_ports, .. } = widget else { return };
    let labels = |ports: &[(String, String)]| NeuralValue::Dictionary(ports.iter().fold(Dictionary::new(), |labels, (port, label)| labels.insert(port.clone(), NeuralValue::Atom(Atom::String(label.clone())))));
    let next = params.clone().insert(CALL_NAME, NeuralValue::Atom(Atom::String(contract.name))).insert(CALL_INPUT_LABELS, labels(&contract.inputs)).insert(CALL_OUTPUT_LABELS, labels(&contract.outputs));
    neural::ColdRetire::retire_cold(std::mem::replace(params, next));
    *input_ports = contract.inputs.into_iter().map(|(port, _)| port).collect();
    *output_ports = contract.outputs.into_iter().map(|(port, _)| port).collect();
}

/// 📞️ Gives every `call` node the ports, port names and title of the function it names, so a change of the function reaches its callers without an edit of them.
/// A call of a function that is gone keeps what it had, so its wires stay visible.
pub fn derive_call_contracts(widgets: &mut [Widget]) {
    if !widgets.iter().any(|widget| matches!(widget, Widget::Neuron { neuron_kind, .. } if neuron_kind == neural::CALL_KIND)) {
        return;
    }
    let functions = document_functions(widgets);
    let contracts: Vec<(usize, CallContract)> = widgets
        .iter()
        .enumerate()
        .filter_map(|(at, widget)| match widget {
            Widget::Neuron { neuron_kind, params, .. } if neuron_kind == neural::CALL_KIND => call_contract(&functions, params).map(|contract| (at, contract)),
            _ => None,
        })
        .collect();
    for (at, contract) in contracts {
        apply_call_contract(&mut widgets[at], contract);
    }
}

/// 📚️ [`derive_call_contracts`] for the body of one level, whose functions are those of the whole document `library`.
pub fn derive_call_contracts_from(widgets: &mut [Widget], library: &[Widget]) {
    let functions = document_functions(library);
    for widget in widgets {
        let contract = match widget {
            Widget::Neuron { neuron_kind, params, .. } if neuron_kind == neural::CALL_KIND => call_contract(&functions, params),
            _ => None,
        };
        if let Some(contract) = contract {
            apply_call_contract(widget, contract);
        }
    }
}

/// ☎️ A new node `id` that calls `function`, carrying the contract the function has among `widgets`.
pub fn call_widget(widgets: &[Widget], function: &str, id: String) -> Widget {
    let params = Dictionary::new().insert("function", NeuralValue::Atom(Atom::String(function.to_string())));
    let contract = call_contract(&document_functions(widgets), &params);
    let mut widget = Widget::Neuron { id, neuron_kind: neural::CALL_KIND.to_string(), params, input_ports: Vec::new(), output_ports: Vec::new(), preview: true };
    if let Some(contract) = contract {
        apply_call_contract(&mut widget, contract);
    }
    widget
}

/// 🏷️ Writes on the ports of a `call` node the names its function gives them.
fn name_call_ports(ports: &mut [IoPortSpec], params: &Dictionary, key: &str) {
    let Some(labels) = params.get(key).and_then(NeuralValue::as_dictionary) else { return };
    for port in ports {
        if let Some(label) = labels.get(&port.id).and_then(NeuralValue::as_atom).and_then(Atom::as_str) {
            port.label = label.to_string();
        }
    }
}

const CALL_NAME: &str = "$name";
const CALL_INPUT_LABELS: &str = "$inputLabels";
const CALL_OUTPUT_LABELS: &str = "$outputLabels";

pub fn cluster_io_layout(cluster_id: &str, name: &str, tree: &Tree, params: &Dictionary, synapses: &[SynapseSpec]) -> (Vec<IoPortSpec>, Vec<IoPortSpec>) {
    let info = neural::ColdOwner::new(function_operator_info(cluster_id, name, function_mode(params), tree));
    let wired = connected_ports(synapses, cluster_id);
    let mut inputs: Vec<IoPortSpec> = info.inputs.iter().map(|spec| input_spec_to_port(spec, params, wired.contains(spec.name.as_str()))).collect();
    let mut outputs: Vec<IoPortSpec> = info.outputs.iter().map(channel_spec_to_output_port).collect();
    let mut known_inputs: std::collections::BTreeSet<String> = inputs.iter().map(|port| port.id.clone()).collect();
    let mut known_outputs: std::collections::BTreeSet<String> = outputs.iter().map(|port| port.id.clone()).collect();
    for synapse in synapses {
        if synapse.to == cluster_id && known_inputs.insert(synapse.to_port.clone()) {
            inputs.push(unresolved_port(&synapse.to_port));
        }
        if synapse.from == cluster_id && known_outputs.insert(synapse.from_port.clone()) {
            outputs.push(unresolved_port(&synapse.from_port));
        }
    }
    (inputs, outputs)
}

/// ❓️ The port a wire still names after the cluster lost that input or output, so the wire stays visible until it is moved or removed.
fn unresolved_port(name: &str) -> IoPortSpec {
    let mut port = IoPortSpec::named(name, name, name, name);
    port.label = format!("{name} ?");
    port
}

fn neural_value_to_dsl_value(value: &NeuralValue) -> semio_framework_value::DslValue {
    semio_framework_value::ToValue::to_value(value)
}

/// 🔤️ The port type a node-graph surface publishes for a channel: the DECLARED value schemas,
/// comma-joined, never the operator-id list `operators` holds. `None` is an undeclared port, which
/// `Registry::channel_compatible` leaves connectable.
fn channel_spec_value_type(spec: &ChannelSpec) -> Option<String> {
    if spec.value_types.is_empty() {
        None
    } else {
        Some(spec.value_types.join(","))
    }
}

/// 🔌️ The input ports of `neuron_id` a wire ends on.
fn connected_ports<'w>(synapses: &'w [SynapseSpec], neuron_id: &str) -> std::collections::BTreeSet<&'w str> {
    synapses.iter().filter(|syn| syn.to == neuron_id).map(|syn| syn.to_port.as_str()).collect()
}

/// 🔤️ Stamps a port type onto a hand-built widget port, so a slider, a note or an image declares the
/// same value schema a registered operator channel would.
pub(super) fn io_port_typed(mut port: IoPortSpec, value_type: &str) -> IoPortSpec {
    port.value_type = Some(value_type.to_string());
    port
}

fn channel_spec_to_output_port(spec: &ChannelSpec) -> IoPortSpec {
    let mut port = IoPortSpec::named(&spec.code, &spec.abbreviation, &spec.name, &spec.full_name);
    port.label = spec.label.clone().unwrap_or_else(|| spec.code.clone());
    port.value_type = channel_spec_value_type(spec);
    port.default = spec.default.as_ref().map(neural_value_to_dsl_value);
    port.cardinality = spec.cardinality.symbol();
    port
}

fn input_spec_to_port(spec: &ChannelSpec, params: &Dictionary, connected: bool) -> IoPortSpec {
    let value = params.get(&spec.name).or(spec.default.as_ref()).map(neural_value_to_dsl_value);
    let mut port = IoPortSpec::named(&spec.code, &spec.abbreviation, &spec.name, &spec.full_name);
    port.label = spec.label.clone().unwrap_or_else(|| spec.code.clone());
    port.value_type = channel_spec_value_type(spec);
    port.default = spec.default.as_ref().map(neural_value_to_dsl_value);
    port.value = value;
    port.connected = Some(connected);
    port.cardinality = spec.cardinality.symbol();
    port
}

pub fn default_neuron_input_ports(kind: &str, input_ports: &[String], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> Vec<String> {
    default_neuron_input_ports_from_info(input_ports, kind_infos.get(kind))
}

pub(super) fn default_neuron_input_ports_from_info(input_ports: &[String], kind_info: Option<&OperatorInfo>) -> Vec<String> {
    if !input_ports.is_empty() {
        return input_ports.to_vec();
    }
    if let Some(spec) = kind_info.and_then(|info| info.variadic_input.as_ref()) {
        return (0..spec.min).map(|index| index.to_string()).collect();
    }
    if let Some(info) = kind_info {
        if !info.inputs.is_empty() && info.inputs[0].name != "*" {
            return info.inputs.iter().map(|entry| entry.name.clone()).collect();
        }
    }
    vec![]
}

fn variadic_output_label(index: usize) -> String {
    if index == 0 {
        "i".into()
    } else {
        format!("i+{index}")
    }
}

pub fn default_neuron_output_ports(kind: &str, output_ports: &[String], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> Vec<String> {
    default_neuron_output_ports_from_info(output_ports, kind_infos.get(kind))
}

pub(super) fn default_neuron_output_ports_from_info(output_ports: &[String], kind_info: Option<&OperatorInfo>) -> Vec<String> {
    if !output_ports.is_empty() {
        return output_ports.to_vec();
    }
    if let Some(spec) = kind_info.and_then(|info| info.variadic_output.as_ref()) {
        return (0..spec.min).map(|index| index.to_string()).collect();
    }
    vec![]
}

fn build_variadic_output_ports(neuron_kind: &str, output_ports: &[String], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> Vec<IoPortSpec> {
    let ports = default_neuron_output_ports(neuron_kind, output_ports, kind_infos);
    let output_spec = kind_infos.get(neuron_kind).and_then(|info| info.outputs.first());
    ports
        .iter()
        .enumerate()
        .map(|(index, port_id)| {
            let label = variadic_output_label(index);
            let mut port = if let Some(spec) = output_spec {
                let mut entry = channel_spec_to_output_port(spec);
                entry.id = port_id.clone();
                entry.label = label.clone();
                entry.code = label.clone();
                entry.abbreviation = label;
                entry.full_name = if index == 0 { "IndexValue".into() } else { format!("IndexValuePlus{index}") };
                entry
            } else {
                IoPortSpec::simple(&label, &label)
            };
            port.id = port_id.clone();
            port
        })
        .collect()
}

fn neuron_output_ports(neuron_kind: &str, output_ports: &[String], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> (Vec<IoPortSpec>, bool) {
    let info = kind_infos.get(neuron_kind);
    let has_variadic_output = info.and_then(|entry| entry.variadic_output.as_ref()).is_some();
    let outputs = if has_variadic_output { build_variadic_output_ports(neuron_kind, output_ports, kind_infos) } else { info.map(|entry| entry.outputs.iter().map(channel_spec_to_output_port).collect::<Vec<_>>()).unwrap_or_default() };
    (outputs, has_variadic_output)
}

/// 🧷️ Keeps every wired port that the operator no longer declares, marked unresolved, so no wire is dropped or moved.
/// An empty or default name selects the first declared port and is unresolved only when the node has none.
fn keep_unresolved_ports<'w>(ports: &mut Vec<IoPortSpec>, input: bool, wired: impl Iterator<Item = &'w String>) {
    let mut known: std::collections::BTreeSet<String> = ports.iter().map(|port| port.id.clone()).collect();
    for name in wired {
        if name.is_empty() || (!ports.is_empty() && selects_default_port(name, input)) || !known.insert(name.clone()) {
            continue;
        }
        let mut port = IoPortSpec::simple(name, name);
        port.connected = Some(true);
        port.resolved = Some(false);
        ports.push(port);
    }
}

pub fn neuron_io_layout(
    neuron_id: &str,
    neuron_kind: &str,
    input_ports: &[String],
    output_ports: &[String],
    params: &Dictionary,
    synapses: &[SynapseSpec],
    kind_infos: &HistoryFoldIndex<String, OperatorInfo>,
) -> (Vec<IoPortSpec>, Vec<IoPortSpec>, bool, bool) {
    let (mut inputs, mut outputs, variadic_inputs, variadic_outputs) = declared_neuron_io_layout(neuron_id, neuron_kind, input_ports, output_ports, params, synapses, kind_infos);
    if neuron_kind == neural::CALL_KIND {
        name_call_ports(&mut inputs, params, CALL_INPUT_LABELS);
        name_call_ports(&mut outputs, params, CALL_OUTPUT_LABELS);
    }
    let info = kind_infos.get(neuron_kind);
    if !variadic_inputs && (neuron_kind.starts_with(ARTIFACT_OPERATOR_PREFIX) || !info.is_some_and(|info| info.inputs.iter().any(|channel| channel.name == "*"))) {
        keep_unresolved_ports(&mut inputs, true, synapses.iter().filter(|wire| wire.to == neuron_id).map(|wire| &wire.to_port));
    }
    if !variadic_outputs && (neuron_kind.starts_with(ARTIFACT_OPERATOR_PREFIX) || !info.is_some_and(|info| info.outputs.iter().any(|channel| channel.name == "*"))) {
        keep_unresolved_ports(&mut outputs, false, synapses.iter().filter(|wire| wire.from == neuron_id).map(|wire| &wire.from_port));
    }
    (inputs, outputs, variadic_inputs, variadic_outputs)
}

fn declared_neuron_io_layout(
    neuron_id: &str,
    neuron_kind: &str,
    input_ports: &[String],
    output_ports: &[String],
    params: &Dictionary,
    synapses: &[SynapseSpec],
    kind_infos: &HistoryFoldIndex<String, OperatorInfo>,
) -> (Vec<IoPortSpec>, Vec<IoPortSpec>, bool, bool) {
    let info = kind_infos.get(neuron_kind);
    if let Some(entry) = info.filter(|_| neuron_kind.starts_with(ARTIFACT_OPERATOR_PREFIX)) {
        let (inputs, outputs) = artifact_io_layout(neuron_id, entry, input_ports, output_ports, params, synapses);
        return (inputs, outputs, false, false);
    }
    let (outputs, has_variadic_output) = neuron_output_ports(neuron_kind, output_ports, kind_infos);
    let wired = connected_ports(synapses, neuron_id);
    if let Some(_spec) = info.and_then(|entry| entry.variadic_input.as_ref()) {
        let ports = default_neuron_input_ports(neuron_kind, input_ports, kind_infos);
        let inputs = ports
            .iter()
            .map(|port_id| {
                let connected = wired.contains(port_id.as_str());
                IoPortSpec { id: port_id.clone(), label: port_id.clone(), connected: Some(connected), ..Default::default() }
            })
            .collect();
        return (inputs, outputs, true, has_variadic_output);
    }
    if let Some(entry) = info {
        if !entry.inputs.is_empty() && entry.inputs[0].name != "*" {
            let inputs = entry.inputs.iter().map(|spec| input_spec_to_port(spec, params, wired.contains(spec.name.as_str()))).collect();
            return (inputs, outputs, false, has_variadic_output);
        }
    }
    if !input_ports.is_empty() {
        let inputs = input_ports
            .iter()
            .map(|port_id| {
                let connected = wired.contains(port_id.as_str());
                if let Some(spec) = info.and_then(|entry| entry.inputs.iter().find(|channel| channel.name == *port_id)) {
                    return input_spec_to_port(spec, params, connected);
                }
                let mut port = IoPortSpec::simple(port_id, port_id);
                port.connected = Some(connected);
                port
            })
            .collect();
        return (inputs, outputs, false, has_variadic_output);
    }
    (vec![], outputs, false, has_variadic_output)
}

const ARTIFACT_OPERATOR_PREFIX: &str = "artifact.";
const ARTIFACT_HIDDEN_PORTS: [&str; 5] = ["*", "@apply", "@appliedArtifact", "@appliedRevision", "intent"];

/// 🗿️ Ports of an artifact node: the ones stamped from the chosen target's schema, else the ones every node of its kind has.
fn artifact_io_layout(neuron_id: &str, info: &OperatorInfo, input_ports: &[String], output_ports: &[String], params: &Dictionary, synapses: &[SynapseSpec]) -> (Vec<IoPortSpec>, Vec<IoPortSpec>) {
    let shown = |stamped: &[String], declared: &[ChannelSpec]| -> Vec<String> {
        let names: Vec<String> = if stamped.is_empty() { declared.iter().map(|spec| spec.name.clone()).collect() } else { stamped.to_vec() };
        names.into_iter().filter(|name| !ARTIFACT_HIDDEN_PORTS.contains(&name.as_str())).collect()
    };
    let wired = connected_ports(synapses, neuron_id);
    let inputs = shown(input_ports, &info.inputs)
        .iter()
        .map(|name| {
            let connected = wired.contains(name.as_str());
            info.inputs.iter().find(|spec| spec.name == *name).map(|spec| input_spec_to_port(spec, params, connected)).unwrap_or_else(|| {
                let mut port = IoPortSpec::simple(name, name);
                port.connected = Some(connected);
                port
            })
        })
        .collect();
    let outputs = shown(output_ports, &info.outputs).iter().map(|name| info.outputs.iter().find(|spec| spec.name == *name).map(channel_spec_to_output_port).unwrap_or_else(|| IoPortSpec::simple(name, name))).collect();
    (inputs, outputs)
}

/// 🚏️ The one default-port rule of an edge end that names no declared port: an empty name, or `in` on the input side and
/// `out` on the output side, selects the first declared port. A declared port of the requested name always wins and any
/// other name stays unresolved.
///
/// @see `🖥️host/📥️evaluation-source/🧪️tests/🧫️fixtures/🔣️.json` — the `default-port-` cases
pub fn selects_default_port(requested: &str, input: bool) -> bool {
    requested.is_empty() || requested == if input { "in" } else { "out" }
}

/// 🗂️ Whether the neuron `node` runs once per item of a list, see [`FlowGraphIndex::list_mapped`]; a caller asking about
/// many neurons asks the index once.
pub fn runs_over_list(widgets: &[Widget], synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>, node: &str) -> bool {
    FlowGraphIndex::new(widgets, synapses).list_mapped(kind_infos).contains(node)
}

/// 📤️ Adds `list` to the declared types an output of a mapped neuron publishes. An undeclared output stays undeclared.
pub fn publish_list_type(value_type: &mut Option<String>) {
    if let Some(declared) = value_type.as_mut().filter(|declared| declared.split(',').all(|entry| entry != "list")) {
        declared.push_str(",list");
    }
}

pub fn widget_io_ports(widget: &Widget, synapses: &[SynapseSpec], kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> (Vec<IoPortSpec>, Vec<IoPortSpec>, bool, bool) {
    match widget {
        Widget::Neuron { id, neuron_kind, params, input_ports, output_ports, .. } => neuron_io_layout(id, neuron_kind, input_ports, output_ports, params, synapses, kind_infos),
        Widget::InputSlider { .. } => (vec![], vec![io_port_typed(IoPortSpec::named("N", "Num", "number", "Number"), neural::VALUE_TYPE_NUMBER)], false, false),
        Widget::InputNote { .. } => (vec![], vec![io_port_typed(IoPortSpec::named("T", "Txt", "text", "Text"), neural::VALUE_TYPE_TEXT)], false, false),
        Widget::InputImage { .. } => (vec![], vec![IoPortSpec::named("I", "Img", "image", "Image")], false, false),
        Widget::Variable { name, schema, .. } => {
            let (inputs, outputs) = variable_io_ports(name, schema);
            (inputs, outputs, false, false)
        }
        Widget::OutputPreview { .. } => (vec![IoPortSpec::named("", "", "", "PreviewInput")], vec![], false, false),
        Widget::OutputAction { .. } => (vec![IoPortSpec::named("", "", "", "ActionInput")], vec![], false, false),
        Widget::OutputExport { .. } => (vec![IoPortSpec::named("", "", "", "ExportInput")], vec![], false, false),
        Widget::Cluster { id, name, tree, params, .. } => {
            let (inputs, outputs) = cluster_io_layout(id, name, tree, params, synapses);
            (inputs, outputs, false, false)
        }
    }
}
// #endregion 🔖️Document
