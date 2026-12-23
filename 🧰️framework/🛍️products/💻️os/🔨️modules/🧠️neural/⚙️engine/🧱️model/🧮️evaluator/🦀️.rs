//! 🧮️ Evaluator: the evaluation channels and the input and output validation.
//!
//! Holds the `🔖️Evaluator` region of the module; the root re-exports its items.

use super::*;

// #region 🔖️Evaluator

/// 📡️ Resolved neuron inputs and outputs from one evaluation pass.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EvalChannels {
    pub outputs: HistoryFoldIndex<String, Dictionary>,
    pub inputs: HistoryFoldIndex<String, Dictionary>,
}

// #region 🔖️InputLaw
/// 🎰️ The slot entry that a wire into a variadic node fills: the port it names, `0` when it names none.
pub fn variadic_port_id(to_port: &str) -> &str {
    if to_port.is_empty() { "0" } else { to_port }
}

/// 📇️ The channels a neuron declares: a neuron with its own tree declares none, document metadata wins over the registry.
pub fn declared_operator_info<'a>(neuron: &Neuron, operator_infos: &'a HistoryFoldIndex<String, OperatorInfo>, registry_info: Option<&'a OperatorInfo>) -> Option<&'a OperatorInfo> {
    if neuron.tree.is_some() {
        return None;
    }
    operator_infos.get(&neuron.kind).or(registry_info)
}

/// 🪤️ Whether the input `port` of `neuron` receives the failure of its source. The registry is asked besides the document's
/// operator metadata, which a catalogue record can carry without this declaration.
pub fn accepts_errors(neuron: &Neuron, operator_infos: &HistoryFoldIndex<String, OperatorInfo>, registry_info: Option<&OperatorInfo>, port: &str) -> bool {
    neuron.tree.is_none() && [operator_infos.get(&neuron.kind), registry_info].into_iter().flatten().any(|info| info.variadic_input.is_none() && info.inputs.iter().any(|spec| spec.accepts_errors && spec.name == port))
}

/// 💉️ The declared default that channel `index` adds to `input`, `None` when the input holds the channel or it declares none.
pub fn missing_default<'a>(info: &'a OperatorInfo, index: usize, input: &Dictionary) -> Option<(&'a str, &'a Value)> {
    let spec = info.inputs.get(index)?;
    if spec.name == "*" || input.get(&spec.name).is_some() {
        return None;
    }
    spec.default.as_ref().map(|default| (spec.name.as_str(), default))
}

/// 🔍️ The position of one resumable channel check: one list item per advance.
#[derive(Clone, Copy, Debug, Default)]
struct ChannelScan {
    rank: usize,
    count: usize,
    first: Option<usize>,
    counted: bool,
}

/// 🔢️ The item a list entry stands for, read under the canonical spelling of its index.
fn list_item(list: &Dictionary, rank: usize) -> Option<(usize, Option<&Value>)> {
    let (key, value) = list.entry_at_rank(rank)?;
    let index = key.parse::<usize>().ok()?;
    let canonical = !key.starts_with('+') && (key.len() == 1 || !key.starts_with('0'));
    Some((index, if canonical { Some(value) } else { list.get(&index.to_string()) }))
}

impl ChannelScan {
    fn accept(channel: &ChannelSpec, count: usize) -> Result<bool, EvalError> {
        if !channel.cardinality.accepts(count) {
            return Err(EvalError::CardinalityViolation(format!("channel {} cardinality {} rejects count {count}", channel.name, channel.cardinality.symbol())));
        }
        Ok(true)
    }

    /// ⏱️ Advances one event and answers `true` once the channel is accepted.
    fn advance(&mut self, channel: &ChannelSpec, value: Option<&Value>) -> Result<bool, EvalError> {
        if channel.name == "*" || value.is_some_and(Value::is_null) {
            return Ok(true);
        }
        if !channel.cardinality.is_collection() {
            return Self::accept(channel, usize::from(value.is_some()));
        }
        let list = match value {
            None => return Self::accept(channel, 0),
            Some(Value::Dictionary(list)) if list.schema() == Some("list") => list,
            Some(_) => return Err(EvalError::CardinalityViolation(format!("channel {} expects a list dictionary", channel.name))),
        };
        if !self.counted {
            if let Some((key, _)) = list.entry_at_rank(self.rank) {
                self.count += usize::from(key.parse::<usize>().is_ok());
                self.rank += 1;
            } else {
                Self::accept(channel, self.count)?;
                self.counted = true;
                self.rank = 0;
            }
            return Ok(false);
        }
        if self.rank >= list.len() {
            return Ok(true);
        }
        if let Some((index, Some(value))) = list_item(list, self.rank) {
            if !value.is_null() {
                let Some(item) = value.as_dictionary() else {
                    return Err(EvalError::HeterogeneousList(format!("list item {index} is not a dictionary")));
                };
                let schema = item.schema().unwrap_or("");
                match self.first.and_then(|first| list_item(list, first)).and_then(|(_, first)| first?.as_dictionary()) {
                    None => self.first = Some(self.rank),
                    Some(first) if first.schema().unwrap_or("") == schema => {}
                    Some(first) => return Err(EvalError::HeterogeneousList(format!("list mixes schema {} and {schema}", first.schema().unwrap_or("")))),
                }
            }
        }
        self.rank += 1;
        Ok(false)
    }
}

fn validate_channel_value(channel: &ChannelSpec, value: Option<&Value>) -> Result<(), EvalError> {
    let mut scan = ChannelScan::default();
    while !scan.advance(channel, value)? {}
    Ok(())
}

/// ✅️ The resumable check of a node's assembled inputs against its declared channels, shared by every evaluator.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputValidation {
    channel: usize,
    scan: ChannelScan,
}

impl InputValidation {
    /// ⏱️ Advances at most `events` channels or list items; `None` while work remains.
    pub fn step(&mut self, input: &Dictionary, operator_info: Option<&OperatorInfo>, events: usize) -> Option<Result<(), EvalError>> {
        let Some(info) = operator_info.filter(|info| info.variadic_input.is_none()) else {
            return Some(Ok(()));
        };
        for _ in 0..events {
            let Some(channel) = info.inputs.get(self.channel) else {
                return Some(Ok(()));
            };
            let value = input.get(&channel.name);
            let done = if value.is_none() && channel.default.is_none() { Ok(true) } else { self.scan.advance(channel, value) };
            match done {
                Ok(true) => *self = Self { channel: self.channel + 1, scan: ChannelScan::default() },
                Ok(false) => {}
                Err(error) => return Some(Err(error)),
            }
        }
        (self.channel == info.inputs.len()).then_some(Ok(()))
    }
}

pub fn validate_neuron_inputs(acc: &Dictionary, operator_info: Option<&OperatorInfo>) -> Result<(), EvalError> {
    let mut validation = InputValidation::default();
    loop {
        if let Some(result) = validation.step(acc, operator_info, usize::MAX) {
            return result;
        }
    }
}
// #endregion 🔖️InputLaw

pub fn validate_operator_outputs(info: &OperatorInfo, output: &Dictionary) -> Result<(), EvalError> {
    if info.variadic_output.is_some() {
        return Ok(());
    }
    for channel in &info.outputs {
        validate_channel_value(channel, output.get(&channel.name))?;
    }
    Ok(())
}

fn channel_schema(input: &Dictionary, channel: &ChannelSpec) -> String {
    input
        .get(&channel.name)
        .and_then(|value| value.as_dictionary())
        .and_then(|dictionary| dictionary.schema())
        .map(str::to_string)
        .or_else(|| channel.default.as_ref().and_then(|value| value.as_dictionary()).and_then(|dictionary| dictionary.schema()).map(str::to_string))
        .unwrap_or_default()
}

pub fn operator_signature(info: &OperatorInfo, input: &Dictionary) -> Vec<String> {
    if let Some(variadic) = &info.variadic_input {
        return input
            .get(&variadic.slot_key)
            .and_then(|value| value.as_dictionary())
            .map(|items| {
                let mut keys: Vec<usize> = items.keys().filter_map(|key| key.parse::<usize>().ok()).collect();
                keys.sort_unstable();
                keys.into_iter().filter_map(|index| items.get(&index.to_string())).filter_map(|value| value.as_dictionary()).filter_map(|dictionary| dictionary.schema()).map(str::to_string).collect()
            })
            .unwrap_or_default();
    }
    info.inputs.iter().filter(|channel| channel.name != "*").map(|channel| channel_schema(input, channel)).collect()
}
// #endregion 🔖️Evaluator
