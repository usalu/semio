//! 🛬️ Native payload encoding and decoding of the sqlite snapshot channel under the caller's control.

use super::*;
use semio_framework_dsl_record::{FieldValue, RecordValue};
use semio_framework_value::NativeEncodeControl;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use store::sqlite_snapshot::{SnapshotEncoding, SqliteSnapshotControl};

fn rows_within(count: usize, maximum: usize) -> Result<(), ValueError> {
    if count > maximum {
        return Err(invalid("nest2d native rows exceed the caller limit / native nest2d-Zeilen überschreiten die Grenze des Aufrufers"));
    }
    Ok(())
}

/// 🏗️ Builds the document from a parsed record under the caller's control, one staged collection at a time.
pub(crate) fn construct(record: &RecordValue, control: &mut NativeDecodeControl<'_>, maximum: usize) -> Result<Nest2dSnapshot, ValueError> {
    let tables = [1u16, 2, 3].iter().map(|id| match record.get(*id) {
        Some(FieldValue::List(items)) => items.len(),
        _ => 0,
    });
    rows_within(tables.sum(), maximum)?;
    let parsed = Nest2dSnapshotDsl::__dsl_from_record_controlled(record, control)?;
    let rules = Nest2dRules::from_value_controlled(&parsed.rules, control)?;
    let parts = control.scoped_stage(|control| -> Result<Vec<Nest2dPart>, ValueError> {
        control.begin_stage(parsed.parts.len())?;
        let mut parts = control.allocate_vec::<Nest2dPart>(parsed.parts.len())?;
        for row in parsed.parts {
            parts.push(Nest2dPart::from_value_controlled(&value_of(row)?, control)?);
            control.step()?;
        }
        control.checkpoint()?;
        Ok(parts)
    })?;
    let stock = control.scoped_stage(|control| -> Result<Vec<Nest2dStock>, ValueError> {
        control.begin_stage(parsed.stock.len())?;
        let mut stock = control.allocate_vec::<Nest2dStock>(parsed.stock.len())?;
        for row in parsed.stock {
            stock.push(Nest2dStock::from_value_controlled(&value_of(row)?, control)?);
            control.step()?;
        }
        control.checkpoint()?;
        Ok(stock)
    })?;
    let placements = control.scoped_stage(|control| -> Result<Vec<Nest2dPlacement>, ValueError> {
        control.begin_stage(parsed.placements.len())?;
        let mut placements = control.allocate_vec::<Nest2dPlacement>(parsed.placements.len())?;
        for row in parsed.placements {
            placements.push(placement_of_row(row)?);
            control.step()?;
        }
        control.checkpoint()?;
        Ok(placements)
    })?;
    let linear_result = Option::<Nest2dStoredLinearResult>::from_value_controlled(&parsed.linear_result, control)?;
    let linear_stage = Option::<Nest2dLinearResultStage>::from_value_controlled(&parsed.linear_stage, control)?;
    let waiting_reservations = Vec::<Nest2dInstanceKey>::from_value_controlled(&parsed.waiting_reservations, control)?;
    let result_rows = linear_result.iter().map(|v| &v.result).chain(linear_stage.iter().map(|v| &v.result)).fold(0usize, |n, v| n.saturating_add(1).saturating_add(v.placements.len()).saturating_add(v.unplaced.len()));
    rows_within(parts.len().saturating_add(stock.len()).saturating_add(placements.len()).saturating_add(waiting_reservations.len()).saturating_add(result_rows), maximum)?;
    admit(Nest2dSnapshot { parts, stock, rules, placements, linear_result, linear_stage, waiting_reservations })
}

/// 🛬️ Moves the text grammar into persisted fields under one native ownership control.
pub(crate) fn decode_sqlite_snapshot_native(payload: &store::io_schema::IoPayload, control: &mut SqliteSnapshotControl<'_>, native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>, output: &mut Option<store::os_store::serialization::SnapshotReceivingOutput<Nest2dSnapshot>>) -> store::os_store::serialization::SnapshotReceivingOutcome {
    let maximum = control.limits().max_rows;
    store::decode_sqlite_snapshot_record_native(
        payload,
        <Nest2dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(),
        Nest2dSnapshotDsl::__dsl_spec_producer(),
        &mut |record, snapshot_output, native| {
            *snapshot_output = Some(construct(record, native, maximum)?);
            Ok(())
        },
        control,
        native_control,
        output,
    )
}

/// 📤️ Projects the document into its record under the caller's control.
pub(crate) fn project(document: &Nest2dSnapshot, control: &mut NativeEncodeControl<'_>) -> Result<RecordValue, ValueError> {
    let rules = document.rules.to_value_controlled(control)?;
    let parts = control.scoped_stage(|control| -> Result<Vec<Nest2dRecordRowDsl>, ValueError> {
        control.begin_stage(document.parts.len())?;
        let mut parts = control.allocate_vec::<Nest2dRecordRowDsl>(document.parts.len())?;
        for part in &document.parts {
            parts.push(row_of(part.to_value_controlled(control)?)?);
            control.step()?;
        }
        control.checkpoint()?;
        Ok(parts)
    })?;
    let stock = control.scoped_stage(|control| -> Result<Vec<Nest2dRecordRowDsl>, ValueError> {
        control.begin_stage(document.stock.len())?;
        let mut stock = control.allocate_vec::<Nest2dRecordRowDsl>(document.stock.len())?;
        for piece in &document.stock {
            stock.push(row_of(piece.to_value_controlled(control)?)?);
            control.step()?;
        }
        control.checkpoint()?;
        Ok(stock)
    })?;
    let placements = control.scoped_stage(|control| -> Result<Vec<Nest2dPlacementRowDsl>, ValueError> {
        control.begin_stage(document.placements.len())?;
        let mut placements = control.allocate_vec::<Nest2dPlacementRowDsl>(document.placements.len())?;
        for placement in &document.placements {
            placements.push(placement_row(placement));
            control.step()?;
        }
        control.checkpoint()?;
        Ok(placements)
    })?;
    let linear_result = document.linear_result.to_value_controlled(control)?;
    let linear_stage = document.linear_stage.to_value_controlled(control)?;
    let waiting_reservations = document.waiting_reservations.to_value_controlled(control)?;
    Nest2dSnapshotDsl { rules, parts, stock, placements, linear_result, linear_stage, waiting_reservations }.__dsl_to_record_controlled(control)
}

/// 🛫️ Encodes a document into the native payload of the sqlite snapshot channel.
pub(crate) fn encode_sqlite_snapshot_native(document: &Nest2dSnapshot, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>, output: &mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>) -> store::os_store::serialization::SnapshotReceivingOutcome {
    let result_rows = document.linear_result.iter().map(|v| &v.result).chain(document.linear_stage.iter().map(|v| &v.result)).fold(0usize, |n, v| n.saturating_add(1).saturating_add(v.placements.len()).saturating_add(v.unplaced.len()));
    let rows = document.parts.len().saturating_add(document.stock.len()).saturating_add(document.placements.len()).saturating_add(result_rows);
    if let Err(error) = rows_within(rows, control.limits().max_rows) {
        return semio_framework_value::RetainedWorkOutcome { result: Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)), work: 0 };
    }
    store::encode_sqlite_snapshot_record_native(encoding, <Nest2dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(), Nest2dSnapshotDsl::__dsl_spec_producer(), &mut |native| project(document, native), control, native_owner, output)
}
