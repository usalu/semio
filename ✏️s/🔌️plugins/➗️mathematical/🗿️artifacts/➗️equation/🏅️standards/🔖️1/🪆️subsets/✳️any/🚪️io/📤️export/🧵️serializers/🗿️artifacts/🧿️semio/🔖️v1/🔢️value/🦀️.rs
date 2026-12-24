//! 🚪️ equation -> semio value: the `{graph, geometry, equation}` carrier as one value tree.

use crate::{equation_carrier_snapshot, EquationSnapshot};
use semio_framework_value::{DslValue, Number, ToValue};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, SemioValueSnapshot, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};

pub const VALUE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };

/// 🌳️ A framework value as a semio value; numbers keep their integer or decimal lexeme.
pub(crate) fn semio_value(value: &DslValue) -> SemioValue {
    match value {
        DslValue::Null => SemioValue::Null,
        DslValue::Bool(value) => SemioValue::Bool { value: *value },
        DslValue::Number(Number::UInt(number)) => SemioValue::Int { lexeme: number.to_string() },
        DslValue::Number(Number::Int(number)) => SemioValue::Int { lexeme: number.to_string() },
        DslValue::Number(Number::Float(number)) => SemioValue::Float { lexeme: format!("{number:?}") },
        DslValue::String(value) => SemioValue::Str { value: value.clone() },
        DslValue::Bytes(value) => SemioValue::Bytes { value: value.clone() },
        DslValue::Array(items) => SemioValue::List { items: items.iter().map(semio_value).collect() },
        DslValue::Object(entries) => SemioValue::Map { entries: entries.iter().map(|(key, value)| SemioValueEntry { key: key.clone(), value: semio_value(value) }).collect() },
    }
}

pub struct EquationIntoValue;

impl Serializer<EquationSnapshot> for EquationIntoValue {
    const INTO: Dialect = VALUE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let root = semio_value(&equation_carrier_snapshot(from).to_value());
        let value = SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root, nodes: Vec::new() };
        Ok(IoOutcome::clean(IoPayload::Binary(<SemioValueSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&value))))
    }
}
