//! 🧪️ Shared scene-law fixture helpers.

use super::GltfSnapshot;
use serde_json::Value;
use std::path::PathBuf;
use super::parse_gltf_document;

pub(super) fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures")
}

pub(super) fn fixture(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(folder().join(name)).expect(name)).expect(name)
}

pub(super) fn close(left: &Value, right: &Value, tolerance: f64) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= tolerance,
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(a, b, tolerance)),
        _ => left == right,
    }
}

pub(super) fn document() -> GltfSnapshot {
    parse_gltf_document(fixture("assembly.json")["document"].to_string().as_bytes()).expect("parse")
}
