//! 🔏️ Deterministic identity for the authored shape of a Type 5 evidence association.

use super::{BooleanOperator, GeometryCatalogue, GeometryNode, OccurrenceCountError, ShapeVisit, visit_shape};
use semio_framework_hash::Sha256;
use std::fmt::Write as _;

/// 🚧️ Conditions that prevent a reproducible fingerprint of the assessed 3D shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShapeFingerprintError {
    Traversal(OccurrenceCountError),
    ParameterBindings(String),
    NonFiniteNumber,
    EmptyBoolean,
}

impl From<OccurrenceCountError> for ShapeFingerprintError {
    fn from(error: OccurrenceCountError) -> Self {
        Self::Traversal(error)
    }
}

/// 🧾️ Hashes shape nodes, transforms and transitively referenced shapes in statement order.
/// Parameter maps use key order. Objects with unresolved parameter bindings require a resolved shape first.
pub fn shape_fingerprint(
    catalogue: &GeometryCatalogue,
    geometry_id: &str,
    max_nodes: usize,
    progress: impl FnMut(usize) -> bool,
) -> Result<String, ShapeFingerprintError> {
    let mut hash = Sha256::new();
    hash.update(b"iso16757-type5-shape-v1\0");
    let mut remaining_parameters = max_nodes;
    visit_shape(catalogue, geometry_id, max_nodes, progress, |event| {
        match event {
            ShapeVisit::Object(id, object) => {
                if !object.parameter_bindings.is_empty() {
                    return Err(ShapeFingerprintError::ParameterBindings(id.into()));
                }
                hash.update(b"O");
                hash_text(&mut hash, id);
            }
            ShapeVisit::Node(GeometryNode::Primitive { kind, parameters }) => {
                remaining_parameters = remaining_parameters.checked_sub(parameters.len()).ok_or(OccurrenceCountError::WorkLimit)?;
                hash.update(b"P");
                hash_text(&mut hash, kind);
                let mut entries = parameters.iter().collect::<Vec<_>>();
                entries.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
                hash.update(&(entries.len() as u64).to_le_bytes());
                for (key, value) in entries {
                    hash_text(&mut hash, key);
                    hash_number(&mut hash, *value)?;
                }
            }
            ShapeVisit::Node(GeometryNode::Transform { translation, rotation_deg, .. }) => {
                hash.update(b"T");
                for value in translation.iter().chain(rotation_deg) {
                    hash_number(&mut hash, *value)?;
                }
            }
            ShapeVisit::Node(GeometryNode::Boolean { operator, children }) => {
                if children.is_empty() {
                    return Err(ShapeFingerprintError::EmptyBoolean);
                }
                hash.update(match operator {
                    BooleanOperator::Union => b"U",
                    BooleanOperator::Intersection => b"I",
                    BooleanOperator::Difference => b"D",
                });
                hash.update(&(children.len() as u64).to_le_bytes());
            }
            ShapeVisit::Node(GeometryNode::Reference { .. }) => hash.update(b"R"),
        }
        Ok(())
    })?;
    let mut fingerprint = String::with_capacity(74);
    fingerprint.push_str("sha256:v1:");
    for byte in hash.finalize() {
        write!(&mut fingerprint, "{byte:02x}").expect("writing to a string cannot fail");
    }
    Ok(fingerprint)
}

fn hash_text(hash: &mut Sha256, value: &str) {
    hash.update(&(value.len() as u64).to_le_bytes());
    hash.update(value.as_bytes());
}

fn hash_number(hash: &mut Sha256, value: f64) -> Result<(), ShapeFingerprintError> {
    if !value.is_finite() {
        return Err(ShapeFingerprintError::NonFiniteNumber);
    }
    let bits = if value == 0.0 { 0 } else { value.to_bits() };
    hash.update(&bits.to_le_bytes());
    Ok(())
}
