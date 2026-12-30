//! 🪢️ Lacing: a list wired to an item port runs the operator once per item.
//!
//! An item port is a fixed input that declares value types without `list` and whose cardinality is not a collection.
//! The longest wired list decides the number of runs, shorter lists repeat their last item, one empty list means no run,
//! every output becomes a list, and lists of lists are laced level by level. Collection, undeclared and wildcard ports take a list whole.

use super::*;

/// 🚧️ Most runs one node may take.
pub const MAXIMUM_LACED_ITEMS: usize = 100_000;

fn is_item_port(channel: &ChannelSpec) -> bool {
    channel.name != "*" && !channel.cardinality.is_collection() && !channel.value_types.is_empty() && !channel.value_types.iter().any(|value_type| value_type == VALUE_TYPE_LIST)
}

fn list_items(value: &Value) -> Option<Vec<&Value>> {
    let list = value.as_dictionary().filter(|dictionary| dictionary.schema() == Some(VALUE_TYPE_LIST))?;
    let mut indices: Vec<usize> = list.keys().filter_map(|key| key.parse().ok()).collect();
    indices.sort_unstable();
    Some(indices.into_iter().filter_map(|index| list.get(&index.to_string())).collect())
}

/// 🧾️ The runs of one node, each input built only when its run is due.
pub struct Lacing<'a> {
    input: &'a Dictionary,
    lists: Vec<(&'a str, Vec<&'a Value>)>,
    runs: usize,
}

impl Lacing<'_> {
    pub fn runs(&self) -> usize {
        self.runs
    }

    pub fn input(&self, run: usize) -> Dictionary {
        self.lists.iter().fold(self.input.clone(), |single, (name, items)| single.insert(*name, items[run.min(items.len() - 1)].clone()))
    }
}

/// ✂️ How a node runs item by item, or `None` when no list is wired to an item port.
pub fn lacing<'a>(info: Option<&'a OperatorInfo>, input: &'a Dictionary) -> Result<Option<Lacing<'a>>, EvalError> {
    let Some(info) = info.filter(|info| info.variadic_input.is_none()) else {
        return Ok(None);
    };
    let lists: Vec<(&str, Vec<&Value>)> = info.inputs.iter().filter(|channel| is_item_port(channel)).filter_map(|channel| Some((channel.name.as_str(), list_items(input.get(&channel.name)?)?))).collect();
    if lists.is_empty() {
        return Ok(None);
    }
    let runs = if lists.iter().any(|(_, items)| items.is_empty()) { 0 } else { lists.iter().map(|(_, items)| items.len()).max().unwrap_or(0) };
    if runs > MAXIMUM_LACED_ITEMS {
        return Err(EvalError::InvalidInput(format!("a list of {runs} items exceeds {MAXIMUM_LACED_ITEMS}")));
    }
    Ok(Some(Lacing { input, lists, runs }))
}

/// 📇️ Every output channel the runs must answer, so that no run at all still gives an empty list per output.
fn output_channels(info: Option<&OperatorInfo>, input: &Dictionary, runs: &[Dictionary]) -> Vec<String> {
    let mut channels: Vec<String> = match info {
        Some(info) if info.variadic_output.is_some() => {
            let count = input.get("count").and_then(|value| value.as_atom()).and_then(|atom| atom.as_f64()).map_or(info.variadic_output.as_ref().map_or(0, |spec| spec.min), |count| count as usize);
            (0..count).map(|index| index.to_string()).collect()
        }
        Some(info) => info.outputs.iter().filter(|channel| channel.name != "*").map(|channel| channel.name.clone()).collect(),
        None => Vec::new(),
    };
    for run in runs {
        for key in run.keys() {
            if !channels.contains(key) {
                channels.push(key.clone());
            }
        }
    }
    channels
}

/// 🧵️ Gathers the outputs of the finished runs into one list per output channel.
pub fn gathered_outputs(info: Option<&OperatorInfo>, input: &Dictionary, runs: Vec<Dictionary>) -> Dictionary {
    let mut gathered = ColdDictionaryBuilder::new();
    for channel in output_channels(info, input, &runs) {
        let mut list = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema(VALUE_TYPE_LIST));
        for (index, run) in runs.iter().enumerate() {
            list.insert(index.to_string(), run.get(&channel).cloned().unwrap_or_else(Value::null));
        }
        gathered.insert(channel, Value::Dictionary(list.finish()));
    }
    for run in runs {
        run.retire_cold();
    }
    gathered.finish()
}
