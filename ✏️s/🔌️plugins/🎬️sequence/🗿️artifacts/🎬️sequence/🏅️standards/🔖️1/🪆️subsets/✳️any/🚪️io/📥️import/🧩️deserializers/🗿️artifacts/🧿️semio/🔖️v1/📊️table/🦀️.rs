//! 📊️ sequence <- `s.stdio.semio@v1/table`: one step per row in row order. `kind` is required; edges come only from `next`.

use super::semio_flow_into_sequence::child_content_loss;
use super::sequence_into_semio_flow::loss;
use super::sequence_into_semio_table::{NextStep, SEMIO_TABLE_DIALECT, SEQUENCE_COLUMNS};
use crate::{SequenceEdge, SequenceHostSnapshot, SequenceSnapshot, SequenceStep, SlotRef, StepParams, SEQUENCE_DOCUMENT_SCHEMA};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use semio_framework_artifact_reference::Dialect;

fn invalid(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}

fn text(cell: &SemioValue) -> Option<&str> {
    match cell {
        SemioValue::Str { value } => Some(value),
        _ => None,
    }
}

fn number(cell: &SemioValue) -> Option<f64> {
    match cell {
        SemioValue::Float { lexeme } | SemioValue::Int { lexeme } => lexeme.parse().ok(),
        SemioValue::Str { value } => value.parse().ok(),
        _ => None,
    }
}

pub struct SemioTableIntoSequence;

impl Deserializer<SequenceSnapshot> for SemioTableIntoSequence {
    const FROM: Dialect = SEMIO_TABLE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<SequenceSnapshot> {
        let IoPayload::Binary(bytes) = payload else { return Err(invalid("sequence import expects a binary table snapshot".into())) };
        let hub = <SemioTableSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(format!("sequence import: {error}")))?;
        let column = |name: &str| hub.columns.iter().position(|column| column.name == name);
        let Some(kind) = column("kind") else { return Err(invalid("sequence import: the table has no kind column".into())) };
        let mut diagnostics = vec![child_content_loss()];
        let missing = SEQUENCE_COLUMNS.iter().map(|(name, _)| *name).filter(|name| column(name).is_none()).collect::<Vec<_>>();
        if !missing.is_empty() {
            diagnostics.push(loss("sequence.import.missing-columns", format!("no {} column; defaults are used", missing.join(", "))));
        }
        let extra = hub.columns.iter().filter(|column| !SEQUENCE_COLUMNS.iter().any(|(name, _)| *name == column.name)).map(|column| column.name.as_str()).collect::<Vec<_>>();
        if !extra.is_empty() {
            diagnostics.push(loss("sequence.import.extra-columns", format!("columns {} are dropped", extra.join(", "))));
        }
        let mut host = neural_engine::ColdOwner::new(SequenceHostSnapshot { schema: SEQUENCE_DOCUMENT_SCHEMA.into(), steps: Vec::new(), edges: Vec::new() });
        for (index, row) in hub.rows.iter().enumerate() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let cell = |name: &str| column(name).and_then(|at| row.cells.get(at));
            let json = |name: &str| cell(name).and_then(text).filter(|value| !value.is_empty());
            let fail = |what: &str| invalid(format!("sequence import: row {index} has no readable {what}"));
            let id = cell("id").and_then(text).filter(|id| !id.is_empty()).map_or_else(|| format!("step-{}", index + 1), str::to_string);
            let step = SequenceStep {
                kind: row.cells.get(kind).and_then(text).filter(|kind| !kind.is_empty()).ok_or_else(|| fail("kind"))?.to_string(),
                params: match json("params") {
                    Some(params) => StepParams(from_json_str(params, JsonMemberPolicy::Reject).map_err(|_| fail("params"))?),
                    None => StepParams::new(),
                },
                slot: match json("slot") {
                    Some(slot) => Some(from_json_str::<SlotRef>(slot, JsonMemberPolicy::Reject).map_err(|_| fail("slot"))?),
                    None => None,
                },
                collapsed: matches!(cell("collapsed"), Some(SemioValue::Bool { value: true })),
                x: cell("x").and_then(number).unwrap_or_default(),
                y: cell("y").and_then(number).unwrap_or_default(),
                id,
            };
            if let Some(next) = json("next") {
                let next: Vec<NextStep> = from_json_str(next, JsonMemberPolicy::Reject).map_err(|_| fail("next"))?;
                host.edges.extend(next.into_iter().map(|edge| SequenceEdge { id: edge.id, from: step.id.clone(), to: edge.to }));
            }
            host.steps.push(step);
        }
        Ok(IoOutcome { value: SequenceSnapshot::from_host_snapshot(host.into_inner()), diagnostics })
    }
}
