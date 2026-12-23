//! 🪪️ The origin a neuron records in its parameters: the extension id, version and operator label, so a node whose extension is missing can still be shown. See [`super`].

use super::*;
use neural::Atom;

/// 🏷️ The reserved parameter holding a node's origin; it travels with the node into clusters, copies and every codec.
pub const NODE_EXTENSION_PARAM: &str = "$extension";

/// 🧩️ Which extension a node's operator comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeExtension {
    pub id: String,
    pub version: String,
    pub label: String,
}

/// 🔎️ Reads the origin recorded in a node's parameters.
pub fn node_extension(params: &Dictionary) -> Option<NodeExtension> {
    let record = params.get(NODE_EXTENSION_PARAM)?.as_dictionary()?;
    let text = |key: &str| record.get(key).and_then(NeuralValue::as_atom).and_then(Atom::as_str).map(str::to_owned);
    Some(NodeExtension { id: text("id")?, version: text("version")?, label: text("label")? })
}

/// 🖊️ Records the origin of a node in its parameters.
pub fn with_node_extension(params: Dictionary, extension: &NodeExtension) -> Dictionary {
    let record = [("id", &extension.id), ("version", &extension.version), ("label", &extension.label)].into_iter().fold(Dictionary::new(), |record, (key, value)| record.insert(key, NeuralValue::Atom(Atom::String(value.clone()))));
    params.insert(NODE_EXTENSION_PARAM, NeuralValue::Dictionary(record))
}
