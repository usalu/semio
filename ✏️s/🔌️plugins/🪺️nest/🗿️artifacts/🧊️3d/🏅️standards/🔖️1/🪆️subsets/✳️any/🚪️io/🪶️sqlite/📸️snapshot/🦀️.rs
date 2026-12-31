//! 🪶️ Relational snapshot: one row per part, container and placement, so a packing list is a plain query.

use crate::io::text::snapshot::{parse_dsl, print_dsl};
use crate::schema::snapshot::{validate_waiting_reservations, Container3d, ContainerShape3d, Nest3dSnapshot, Part3d, Placement3d, PlacementKey, Pose3d, Rules3d, Shape3d, NEST3D_DOCUMENT_SCHEMA};
use pack::snapshot::ArtifactSqliteSnapshot;
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_framework_value::ValueError;
use semio_os_kernel::os_store::serialization::{ArtifactSqliteSnapshotHost, SnapshotReceivingOutcome, SnapshotReceivingOutput};
use semio_os_kernel::sqlite_snapshot::artifact::{Cell, FloatColumn, FloatRow, NativeEncodingBound, RowWriter};
use semio_os_kernel::sqlite_snapshot::{validate_sqlite_database_schema, SnapshotEncoding, SqliteDatabase, SqliteSnapshotControl, SqliteSnapshotPhase, SqliteStageFailure};

const FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(7), FloatColumn::Binary64(8), FloatColumn::Binary64(9), FloatColumn::Binary64(10), FloatColumn::Binary64(11), FloatColumn::Binary64(12), FloatColumn::Binary64(13)];

fn invalid(message: impl Into<String>) -> ValueError {
    ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.into())
}

fn word(value: i64) -> Result<u32, ValueError> {
    u32::try_from(value).map_err(|_| invalid("nest3d unsigned32 differs"))
}

fn ordered<'a>(database: &'a SqliteDatabase, table: &str, floats: &'static [FloatColumn]) -> Result<Vec<FloatRow<'a>>, ValueError> {
    let mut rows = database.table(table)?.rows.iter().map(|row| FloatRow::new(row, floats)).collect::<Result<Vec<_>, _>>()?;
    rows.sort_by_key(|row| row.integer(2).unwrap_or(-1));
    for (index, row) in rows.iter().enumerate() {
        if row.integer(2)? != index as i64 || row.integer(1)? != 1 {
            return Err(invalid(format!("{table} ordinals must be contiguous under one document")));
        }
    }
    Ok(rows)
}

impl ArtifactSqliteSnapshot for Nest3dSnapshot {
    const SQLITE_SCHEMA: &'static str = include_str!("🗄️.sql");

    fn to_sqlite_database(&self, control: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> {
        validate_waiting_reservations(&self.parts, &self.placements, &self.waiting_reservations).map_err(invalid)?;
        let mut writer = RowWriter::new(Self::SQLITE_SCHEMA, control)?;
        writer.insert_key("nest3d_document", 1, &[Cell::Text(NEST3D_DOCUMENT_SCHEMA), Cell::Text(&to_json_string(&self.rules))])?;
        for (index, part) in self.parts.iter().enumerate() {
            writer.insert("nest3d_part", &[Cell::Integer(1), Cell::Integer(index as i64), Cell::Text(&part.id), Cell::Integer(part.quantity.into()), Cell::Text(&to_json_string(part))])?;
        }
        for (index, container) in self.containers.iter().enumerate() {
            writer.insert("nest3d_container", &[Cell::Integer(1), Cell::Integer(index as i64), Cell::Text(&container.id), Cell::Integer(container.quantity.into()), Cell::Text(&to_json_string(container))])?;
        }
        for (index, row) in self.placements.iter().enumerate() {
            let p = row.pose;
            writer.insert_float("nest3d_placement", &[Cell::Integer(1), Cell::Integer(index as i64), Cell::Text(&row.part_id), Cell::Integer(row.copy.into()), Cell::Text(&row.container_id), Cell::Integer(row.container_copy.into()), Cell::Real(p.x), Cell::Real(p.y), Cell::Real(p.z), Cell::Real(p.qx), Cell::Real(p.qy), Cell::Real(p.qz), Cell::Real(p.qw), Cell::Integer(row.pinned.into())], FLOATS)?;
        }
        for (index, key) in self.waiting_reservations.iter().enumerate() {
            writer.insert("nest3d_waiting_reservation", &[Cell::Integer(1), Cell::Integer(index as i64), Cell::Text(&key.part_id), Cell::Integer(key.copy.into())])?;
        }
        writer.finish()
    }

    fn from_sqlite_database(database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> Result<Self, ValueError> {
        validate_sqlite_database_schema(database, Self::SQLITE_SCHEMA, control.limits())?;
        let document = FloatRow::new(database.table("nest3d_document")?.single_row()?, &[])?;
        if document.text(1)? != NEST3D_DOCUMENT_SCHEMA {
            return Err(invalid("nest3d schema id differs"));
        }
        let rules: Rules3d = from_json_str(document.text(2)?, JsonMemberPolicy::Reject)?;
        let mut parts = Vec::new();
        for row in ordered(database, "nest3d_part", &[])? {
            let part: Part3d = from_json_str(row.text(5)?, JsonMemberPolicy::Reject)?;
            if part.id != row.text(3)? || part.quantity != word(row.integer(4)?)? {
                return Err(invalid("nest3d part columns differ from its body"));
            }
            parts.push(part);
        }
        let mut containers = Vec::new();
        for row in ordered(database, "nest3d_container", &[])? {
            let container: Container3d = from_json_str(row.text(5)?, JsonMemberPolicy::Reject)?;
            if container.id != row.text(3)? || container.quantity != word(row.integer(4)?)? {
                return Err(invalid("nest3d container columns differ from its body"));
            }
            containers.push(container);
        }
        let mut placements = Vec::new();
        for row in ordered(database, "nest3d_placement", FLOATS)? {
            let pinned = match row.integer(14)? {
                0 => false,
                1 => true,
                _ => return Err(invalid("nest3d boolean differs")),
            };
            let pose = Pose3d { x: row.real(7)?, y: row.real(8)?, z: row.real(9)?, qx: row.real(10)?, qy: row.real(11)?, qz: row.real(12)?, qw: row.real(13)? };
            placements.push(Placement3d { part_id: row.text(3)?.to_string(), copy: word(row.integer(4)?)?, container_id: row.text(5)?.to_string(), container_copy: word(row.integer(6)?)?, pose, pinned });
        }
        let mut waiting_reservations = Vec::new();
        for row in ordered(database, "nest3d_waiting_reservation", &[])? { waiting_reservations.push(PlacementKey { part_id: row.text(3)?.to_string(), copy: word(row.integer(4)?)? }); }
        validate_waiting_reservations(&parts, &placements, &waiting_reservations).map_err(invalid)?;
        Ok(Self { parts, containers, rules, placements, waiting_reservations })
    }
}

impl Nest3dSnapshot {
    /// 🔢️ The entity rows the projection writes.
    fn sqlite_row_count(&self) -> usize {
        1usize.saturating_add(self.parts.len()).saturating_add(self.containers.len()).saturating_add(self.placements.len()).saturating_add(self.waiting_reservations.len())
    }
}

/// 🛬️ The native payload is the `.nest3d` text in both encodings.
impl ArtifactSqliteSnapshotHost for Nest3dSnapshot {
    fn decode_sqlite_snapshot_native(payload: &store::io_schema::IoPayload, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>, output: &mut Option<SnapshotReceivingOutput<Self>>) -> SnapshotReceivingOutcome {
        let maximum_rows = control.limits().max_rows;
        store::decode_sqlite_snapshot_raw_native(
            payload,
            &mut |text, slot, owner| {
                store::native_snapshot_turn(|work| {
                    work.measured(owner.native(), |native| {
                        native.scoped_stage(|native| {
                            native.begin_stage(text.len())?;
                            native.charge(text.len())?;
                            let document = parse_dsl(text).map_err(|error| invalid(error.to_string()))?;
                            if document.sqlite_row_count() > maximum_rows {
                                return Err(invalid("nest3d rows exceed the caller limit / nest3d-Zeilen überschreiten die Grenze des Aufrufers"));
                            }
                            native.advance(text.len())?;
                            *slot = Some(document);
                            Ok::<(), ValueError>(())
                        })
                    })
                })
            },
            control,
            native_owner,
            output,
        )
    }

    fn encode_sqlite_snapshot_native(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>, output: &mut Option<SnapshotReceivingOutput<store::io_schema::IoPayload>>) -> SnapshotReceivingOutcome {
        if let Err(error) = control.check_rows(self.sqlite_row_count()).and_then(|()| self.preflight_sqlite_snapshot_encoding(encoding, control)) {
            return semio_framework_value::RetainedWorkOutcome { result: Err(SqliteStageFailure::NotStarted(error)), work: 0 };
        }
        store::encode_sqlite_snapshot_raw_native(
            encoding,
            &mut |_, slot, owner| {
                store::native_snapshot_turn(|work| {
                    work.measured_encode(owner.native(), |native| {
                        let text = print_dsl(self);
                        native.begin_stage(text.len())?;
                        native.charge(text.len())?;
                        native.advance(text.len())?;
                        *slot = Some(text);
                        Ok::<(), ValueError>(())
                    })
                })
            },
            control,
            native_owner,
            output,
        )
    }

    fn preflight_sqlite_snapshot_encoding(&self, _encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>) -> Result<(), ValueError> {
        let mut bound = NativeEncodingBound::new(control)?;
        bound.check_rows(self.sqlite_row_count())?;
        bound.add(4096)?;
        bound.repeated(self.sqlite_row_count(), 1024)?;
        for part in &self.parts {
            for text in [Some(&part.id), part.label.as_ref(), part.material.as_ref(), part.group.as_ref()].into_iter().flatten().chain(&part.allowed_container_ids) {
                bound.repeated(text.len(), 16)?;
            }
            if let Shape3d::Mesh { positions, indices } = &part.shape {
                bound.repeated(positions.len(), 32)?;
                bound.repeated(indices.len(), 16)?;
            }
        }
        for container in &self.containers {
            for text in [Some(&container.id), container.label.as_ref(), container.material.as_ref()].into_iter().flatten().chain(container.obstacles.iter().map(|obstacle| &obstacle.id)) {
                bound.repeated(text.len(), 16)?;
            }
            bound.repeated(container.obstacles.len(), 256)?;
            if let ContainerShape3d::Mesh { positions, indices, source_id, .. } = &container.shape {
                bound.repeated(source_id.len(), 16)?;
                bound.repeated(positions.len(), 32)?;
                bound.repeated(indices.len(), 16)?;
            }
        }
        for placement in &self.placements {
            bound.repeated(placement.part_id.len() + placement.container_id.len(), 16)?;
        }
        bound.finish()
    }

    fn validate_sqlite_snapshot_subset(&self, dialect: &semio_framework_artifact_reference::ArtifactDialect, database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> semio_os_kernel::io_schema::IoResult<()> {
        let refuse = semio_os_kernel::io_schema::IoError::from_value_error;
        control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, 0, 1).map_err(refuse)?;
        if dialect.artifact_kind != NEST3D_DOCUMENT_SCHEMA || dialect.standard != "1" || dialect.subset != "*" {
            return Err(refuse(invalid("nest3d dialect differs from its owned wildcard / nest3d-Dialekt weicht von seinem Platzhalter ab")));
        }
        let document = database.table("nest3d_document").map_err(refuse)?.single_row().map_err(refuse)?;
        if document.text(1).map_err(refuse)? != NEST3D_DOCUMENT_SCHEMA {
            return Err(refuse(invalid("nest3d projected schema differs / projiziertes nest3d-Schema weicht ab")));
        }
        control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, 1, 1).map_err(refuse)?;
        Ok(semio_os_kernel::io_schema::IoOutcome::clean(()))
    }
}
