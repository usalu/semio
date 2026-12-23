//! 📊️ sequence -> `s.stdio.semio@v1/table`: one row per step in document order; `next` holds the step's outgoing edges.

use super::sequence_into_semio_flow::{host_snapshot, loss};
use crate::SequenceSnapshot;
use semio_framework_pack_json::to_json_string;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot, STDIO_SEMIOTABLE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

pub const SEMIO_TABLE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("table") };

/// 📋️ Column names and declared kinds, in order.
pub const SEQUENCE_COLUMNS: [(&str, SemioTableCellKind); 8] = [
    ("id", SemioTableCellKind::Str),
    ("kind", SemioTableCellKind::Str),
    ("params", SemioTableCellKind::Str),
    ("slot", SemioTableCellKind::Str),
    ("collapsed", SemioTableCellKind::Bool),
    ("x", SemioTableCellKind::Float),
    ("y", SemioTableCellKind::Float),
    ("next", SemioTableCellKind::Str),
];

/// 🔌️ One outgoing edge as stored in a `next` cell.
#[derive(semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct NextStep {
    pub id: String,
    pub to: String,
}

pub struct SequenceIntoSemioTable;

impl Serializer<SequenceSnapshot> for SequenceIntoSemioTable {
    const INTO: Dialect = SEMIO_TABLE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Canonical;
    async fn serialize(from: &SequenceSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let host = neural_engine::ColdOwner::new(host_snapshot(from)?);
        let columns = SEQUENCE_COLUMNS.iter().map(|(name, kind)| SemioTableColumn { name: (*name).into(), kind: *kind }).collect();
        let text = |value: String| SemioValue::Str { value };
        let number = |value: f64| SemioValue::Float { lexeme: value.to_string() };
        let mut rows = Vec::with_capacity(host.steps.len());
        for step in &host.steps {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let next = host.edges.iter().filter(|edge| edge.from == step.id).map(|edge| NextStep { id: edge.id.clone(), to: edge.to.clone() }).collect::<Vec<_>>();
            rows.push(SemioTableRow {
                cells: vec![
                    text(step.id.clone()),
                    text(step.kind.clone()),
                    text(to_json_string(&step.params.0)),
                    step.slot.as_ref().map_or(SemioValue::Null, |slot| text(to_json_string(slot))),
                    SemioValue::Bool { value: step.collapsed },
                    number(step.x),
                    number(step.y),
                    text(to_json_string(&next)),
                ],
            });
        }
        let dangling = host.edges.iter().filter(|edge| !host.steps.iter().any(|step| step.id == edge.from)).count();
        let diagnostics = (dangling > 0).then(|| loss("sequence.export.dangling-edges", format!("{dangling} edges start at no step and have no row"))).into_iter().collect();
        let hub = SemioTableSnapshot { schema: STDIO_SEMIOTABLE_DOCUMENT_SCHEMA.into(), columns, rows };
        Ok(IoOutcome { value: IoPayload::Binary(<SemioTableSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&hub)), diagnostics })
    }
}
