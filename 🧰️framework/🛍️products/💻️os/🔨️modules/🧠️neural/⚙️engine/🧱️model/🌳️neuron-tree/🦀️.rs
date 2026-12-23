//! 🌳️ Neuron tree: the neuron and synapse tree with its channel contract constants.
//!
//! Holds the `🔖️Tree`, `🔖️Contract` regions of the module; the root re-exports its items.

use super::*;

// #region 🔖️Tree
/// 🌳️ Directed acyclic graph of neurons and synapses. `serde` is TEST-ONLY — see `Dictionary`'s
/// docstring; mutually recursive with `Neuron` via `Neuron.tree: Option<Box<Tree>>`, so both moved
/// off serde together.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize))]
pub struct Tree {
    pub neurons: Vec<Neuron>,
    pub synapses: Vec<Synapse>,
}

/// 🔵️ Neuron instance bound to a kind. `serde` is TEST-ONLY — see `Tree`'s docstring above.
#[derive(Clone, Debug, PartialEq, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(receive_recursive)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize))]
pub struct Neuron {
    pub id: String,
    pub kind: String,
    #[value(default)]
    #[cfg_attr(any(test, feature = "testkit"), serde(default))]
    pub params: Dictionary,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    pub tree: Option<Box<Tree>>,
}

impl Neuron {
    pub fn with_kind(id: impl Into<String>, kind: impl Into<String>, params: Dictionary) -> Self {
        Self { id: id.into(), kind: kind.into(), params, tree: None }
    }
}

impl Tree {
    /// 📜️ Derives contract input and output channels from boundary neurons, each side in the order its ports name.
    /// A channel is the stable id wires name; a `label` is what the port is shown as.
    pub fn contract(&self) -> (Vec<ChannelSpec>, Vec<ChannelSpec>) {
        let side = |kind: &str| {
            let mut ports: Vec<(f64, &Neuron)> = self.neurons.iter().filter(|neuron| neuron.kind == kind).enumerate().map(|(at, neuron)| (neuron.params.get("order").and_then(|value| value.as_atom()).and_then(|atom| atom.as_f64()).unwrap_or(at as f64), neuron)).collect();
            ports.sort_by(|left, right| left.0.total_cmp(&right.0).then_with(|| left.1.id.cmp(&right.1.id)));
            ports.into_iter().map(|(_, neuron)| boundary_channel(neuron, kind == INPUT_KIND)).collect::<Vec<_>>()
        };
        (side(INPUT_KIND), side(OUTPUT_KIND))
    }
}

fn default_from_port() -> String {
    String::new()
}

fn default_to_port() -> String {
    String::new()
}

/// 🔗️ Directed connection between two port endpoints.
#[derive(Clone, Debug, PartialEq, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct Synapse {
    pub id: String,
    pub from: String,
    pub to: String,
    #[value(default)]
    #[cfg_attr(any(test, feature = "testkit"), serde(default = "default_from_port"))]
    pub from_port: String,
    #[value(default)]
    #[cfg_attr(any(test, feature = "testkit"), serde(default = "default_to_port"))]
    pub to_port: String,
}

impl ToValue for Synapse {
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { native_controlled::encode_synapse(self, control) }
    fn to_value(&self) -> DslValue {
        DslValue::Object(vec![
            ("id".into(), self.id.to_value()),
            ("from".into(), self.from.to_value()),
            ("to".into(), self.to.to_value()),
            ("fromPort".into(), self.from_port.to_value()),
            ("toPort".into(), self.to_port.to_value()),
        ])
    }
}

impl FromValue for Synapse {
    fn from_value_controlled(value: &DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, ValueError> { native_controlled::decode_synapse(value, control) }
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let DslValue::Object(_) = &value else { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected an object for Synapse")) };
        Ok(Self {
            id: value.get("id").cloned().map(String::from_value).transpose()?.ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "id"))?,
            from: value.get("from").cloned().map(String::from_value).transpose()?.ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "from"))?,
            to: value.get("to").cloned().map(String::from_value).transpose()?.ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "to"))?,
            from_port: value.get("fromPort").cloned().map(String::from_value).transpose()?.unwrap_or_else(default_from_port),
            to_port: value.get("toPort").cloned().map(String::from_value).transpose()?.unwrap_or_else(default_to_port),
        })
    }
}

impl ToValue for Neuron {
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { native_controlled::encode_neuron(self, control) }
    fn to_value(&self) -> DslValue {
        DslValue::Object(vec![
            ("id".into(), self.id.to_value()),
            ("kind".into(), self.kind.to_value()),
            ("params".into(), self.params.to_value()),
            ("tree".into(), self.tree.to_value()),
        ])
    }
}

impl FromValue for Neuron {
    fn from_value_controlled(value: &DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, ValueError> { native_controlled::decode_neuron(value, control) }
    fn retire_decoded(self) { native_controlled::retire_neuron(self) }
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let DslValue::Object(_) = &value else { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected an object for Neuron")) };
        let id = value.get("id").cloned().map(String::from_value).transpose()?.ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "id"))?;
        let kind = value.get("kind").cloned().map(String::from_value).transpose()?.ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "kind"))?;
        let params = ColdOwner::new(value.get("params").cloned().map(Dictionary::from_value).transpose()?.unwrap_or_default());
        let tree = value.get("tree").cloned().map(Option::<Box<Tree>>::from_value).transpose()?.unwrap_or_default();
        Ok(Self { id, kind, params: params.into_inner(), tree })
    }
}

impl ToValue for Tree {
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { native_controlled::encode_tree(self, control) }
    fn to_value(&self) -> DslValue {
        DslValue::Object(vec![("neurons".into(), self.neurons.to_value()), ("synapses".into(), self.synapses.to_value())])
    }
}

impl FromValue for Tree {
    fn from_value_controlled(value: &DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, ValueError> { native_controlled::decode_tree(value, control) }
    fn retire_decoded(self) { native_controlled::retire_tree(self) }
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let DslValue::Object(_) = &value else { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected an object for Tree")) };
        let mut neurons = ColdOwner::new(Vec::new());
        if let Some(entries) = value.get("neurons") {
            let DslValue::Array(entries) = entries else { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected an array for neurons")); };
            for (index, entry) in entries.iter().enumerate() {
                neurons.push(Neuron::from_value(entry.clone()).map_err(|error| error.under(index))?);
            }
        }
        let synapses = value.get("synapses").cloned().map(Vec::<Synapse>::from_value).transpose()?.unwrap_or_default();
        Ok(Self { neurons: neurons.into_inner(), synapses })
    }
}
// #endregion 🔖️Tree
// #region 🔖️Contract
pub const INPUT_KIND: &str = "input";
pub const OUTPUT_KIND: &str = "output";
pub const CLUSTER_KIND: &str = "cluster";
/// 📞️ The kind of a node that runs the function its `function` param names.
pub const CALL_KIND: &str = "call";

pub fn contract_channel(neuron: &Neuron) -> (String, Vec<String>) {
    let channel_id = neuron.params.get("channel").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()).unwrap_or(neuron.id.as_str()).to_string();
    let operators = neuron.params.get("operators").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()).map(|raw| raw.split(',').map(str::trim).filter(|entry| !entry.is_empty()).map(str::to_string).collect()).unwrap_or_default();
    (channel_id, operators)
}

/// 🏷️ What the port of the boundary `neuron` is shown as: its `label`, else its channel.
pub fn boundary_label(neuron: &Neuron) -> &str {
    let text = |key: &str| neuron.params.get(key).and_then(|value| value.as_atom()).and_then(|atom| atom.as_str());
    text("label").or_else(|| text("channel")).unwrap_or(neuron.id.as_str())
}

fn boundary_channel(neuron: &Neuron, input: bool) -> ChannelSpec {
    let (channel, operators) = contract_channel(neuron);
    let list = operators.iter().any(|entry| entry == "list");
    let shown = boundary_label(neuron).to_string();
    let mut spec = match (input, list) {
        (true, false) => ChannelSpec::requires(shown.clone(), &operators),
        (true, true) => ChannelSpec::list(shown.clone(), &operators),
        (false, false) => ChannelSpec::provides(shown.clone(), operators),
        (false, true) => ChannelSpec::list_output(shown.clone(), operators),
    };
    if shown != channel {
        spec.label = Some(shown);
        spec.name = channel;
    }
    spec
}

/// 🧩️ Builds operator metadata for a cluster neuron from its inner contract.
pub fn cluster_operator_info(id: &str, name: &str, tree: &Tree) -> OperatorInfo {
    let (inputs, outputs) = tree.contract();
    OperatorInfo { id: id.into(), extension: "flow".into(), name: name.into(), abbreviation: name.into(), icon: "emoji:🧩️".into(), summary: "Nested tree operator".into(), inputs, outputs, ..Default::default() }
}

/// 🎛️ Operator metadata of a function node in `mode`: the ports that mode offers, then the optional `when` and `otherwise`.
pub fn function_operator_info(id: &str, name: &str, mode: &str, tree: &Tree) -> OperatorInfo {
    let mut info = cluster_operator_info(id, name, tree);
    let hidden: &[&str] = match mode {
        "filter" => &["items", "item", "index"],
        "fold" => &["items", "state", "item", "index"],
        _ => &[],
    };
    let without = |channels: &mut Vec<ChannelSpec>, names: &[&str]| {
        let (dropped, kept): (Vec<_>, Vec<_>) = std::mem::take(channels).into_iter().partition(|channel| names.contains(&channel.name.as_str()));
        dropped.retire_cold();
        *channels = kept;
    };
    let lead = |channels: &mut Vec<ChannelSpec>, mut leading: Vec<ChannelSpec>| {
        without(channels, hidden);
        leading.append(channels);
        *channels = leading;
    };
    let none: &[&str] = &[];
    match mode {
        "filter" => {
            lead(&mut info.inputs, vec![ChannelSpec::list("items", none)]);
            std::mem::replace(&mut info.outputs, vec![ChannelSpec::list_output("kept", Vec::new()), ChannelSpec::list_output("rejected", Vec::new())]).retire_cold();
        }
        "fold" => {
            lead(&mut info.inputs, vec![ChannelSpec::any("state"), ChannelSpec::list("items", none)]);
            std::mem::replace(&mut info.outputs, vec![ChannelSpec::provides("state", Vec::new()), ChannelSpec::list_output("history", Vec::new())]).retire_cold();
        }
        "repeat" => without(&mut info.outputs, &["again"]),
        _ => {}
    }
    info.inputs.push(ChannelSpec::any("when").with_value_types(&[VALUE_TYPE_BOOLEAN]).with_cardinality(Cardinality::ZeroOrOne));
    info.inputs.push(ChannelSpec::any("otherwise").with_cardinality(Cardinality::ZeroOrOne));
    info
}
// #endregion 🔖️Contract
