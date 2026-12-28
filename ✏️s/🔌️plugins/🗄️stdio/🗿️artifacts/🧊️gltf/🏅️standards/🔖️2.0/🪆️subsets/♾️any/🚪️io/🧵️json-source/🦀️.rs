//! 🌳️ Borrowed glTF JSON values for the bounded JSON sink.

use crate::standards::v2_0::subsets::any::schema::snapshot::GltfJson;
use semio_framework_pack_json::{JsonWriteNode, JsonWriteSource};
use semio_framework_value::{Number, ValueError, ValueRefusalKind};

pub(super) struct JsonSubtree<'a>(pub(super) &'a GltfJson);

fn absent() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "glTF JSON source path is absent")
}

fn value_at<'a>(mut current: &'a GltfJson, path: &[usize]) -> Result<&'a GltfJson, ValueError> {
    for &index in path {
        current = match current {
            GltfJson::Array(values) => values.get(index),
            GltfJson::Object(values) => values.get(index).map(|(_, value)| value),
            _ => None,
        }.ok_or_else(absent)?;
    }
    Ok(current)
}

fn node_at<'a>(value: &'a GltfJson, path: &[usize]) -> Result<JsonWriteNode<'a>, ValueError> {
    Ok(match value_at(value, path)? {
        GltfJson::Null => JsonWriteNode::Null,
        GltfJson::Bool(value) => JsonWriteNode::Bool(*value),
        GltfJson::Number(value) => JsonWriteNode::Number(Number::Float(*value)),
        GltfJson::String(value) => JsonWriteNode::String(value),
        GltfJson::Array(values) => JsonWriteNode::Array(values.len()),
        GltfJson::Object(values) => JsonWriteNode::Object(values.len()),
    })
}

fn key_at<'a>(value: &'a GltfJson, path: &[usize], index: usize) -> Result<&'a str, ValueError> {
    match value_at(value, path)? {
        GltfJson::Object(values) => values.get(index).map(|(key, _)| key.as_str()).ok_or_else(absent),
        _ => Err(absent()),
    }
}

impl JsonWriteSource for JsonSubtree<'_> {
    fn node_at_path(&self, path: &[usize]) -> Result<JsonWriteNode<'_>, ValueError> {
        node_at(self.0, path)
    }

    fn object_key_at_path(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        key_at(self.0, path, index)
    }
}

#[path = "🌐️data-uri/🦀️.rs"]
mod data_uri;

#[path = "🪪️asset/🦀️.rs"]
mod asset;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
