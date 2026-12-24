//! 🚪️ equation <- semio value: a `{graph, geometry, equation}` value tree; references are inlined and unknown fields
//! are reported as dropped.

use crate::standards::v1::subsets::any::io::{invalid_payload, io_warning, pack_decode_refusal};
use crate::{equation_carrier_snapshot, equation_snapshot_from_host_snapshot, EquationCarrierSnapshot, EquationSnapshot};
use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueNode, SemioValueSnapshot};

pub const VALUE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };

const MAXIMUM_DEPTH: usize = 128;

fn refused(message: &str) -> IoError {
    invalid_payload("ValueIntoEquation", message)
}

fn dsl_value(value: &SemioValue, nodes: &[SemioValueNode], depth: usize) -> Result<DslValue, IoError> {
    if depth > MAXIMUM_DEPTH {
        return Err(refused("the value nests too deeply or references itself"));
    }
    Ok(match value {
        SemioValue::Null => DslValue::Null,
        SemioValue::Bool { value } => DslValue::Bool(*value),
        SemioValue::Int { lexeme } => DslValue::Number(match lexeme.parse::<u64>() {
            Ok(number) => Number::UInt(number),
            Err(_) => Number::Int(lexeme.parse().map_err(|_| refused("an integer is out of range"))?),
        }),
        SemioValue::Float { lexeme } => DslValue::Number(Number::Float(lexeme.parse().map_err(|_| refused("a number is not a decimal"))?)),
        SemioValue::Str { value } => DslValue::String(value.clone()),
        SemioValue::Bytes { value } => DslValue::Bytes(value.clone()),
        SemioValue::List { items } => DslValue::Array(items.iter().map(|item| dsl_value(item, nodes, depth + 1)).collect::<Result<_, _>>()?),
        SemioValue::Map { entries } => DslValue::Object(entries.iter().map(|entry| Ok((entry.key.clone(), dsl_value(&entry.value, nodes, depth + 1)?))).collect::<Result<_, IoError>>()?),
        SemioValue::Ref { id } => dsl_value(&nodes.iter().find(|node| node.id == *id).ok_or_else(|| refused("a reference has no target"))?.value, nodes, depth + 1)?,
    })
}

fn drops(source: &DslValue, kept: &DslValue) -> bool {
    match (source, kept) {
        (DslValue::Object(source), DslValue::Object(kept)) => source.iter().any(|(key, value)| kept.iter().find(|(name, _)| name == key).map_or(!matches!(value, DslValue::Null), |(_, other)| drops(value, other))),
        (DslValue::Array(source), DslValue::Array(kept)) => source.len() != kept.len() || source.iter().zip(kept).any(|(value, other)| drops(value, other)),
        _ => false,
    }
}

pub struct ValueIntoEquation;

impl Deserializer<EquationSnapshot> for ValueIntoEquation {
    const FROM: Dialect = VALUE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(refused("expected a binary semio value payload"));
        };
        let value = <SemioValueSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| pack_decode_refusal("ValueIntoEquation", error))?;
        let source = dsl_value(&value.root, &value.nodes, 0)?;
        let carrier = EquationCarrierSnapshot::from_value(source.clone()).map_err(|error| IoError::from_value_error(error.under("ValueIntoEquation")))?;
        let snapshot = equation_snapshot_from_host_snapshot(carrier);
        let diagnostics = if drops(&source, &equation_carrier_snapshot(&snapshot).to_value()) { vec![io_warning("equation.value.fields", "fields that are not part of an equation were dropped")] } else { Vec::new() };
        Ok(IoOutcome { value: snapshot, diagnostics })
    }
}
