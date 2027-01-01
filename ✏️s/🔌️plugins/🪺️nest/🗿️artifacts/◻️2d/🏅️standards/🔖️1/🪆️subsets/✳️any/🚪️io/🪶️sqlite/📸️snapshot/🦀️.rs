//! 🪶️ Normalised relational snapshot of a nesting document; every binary64 keeps its exact bits.

use crate::schema::snapshot::*;
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::{
    os_store::serialization::ArtifactSqliteSnapshotHost,
    sqlite_snapshot::{artifact::{Cell, FloatColumn, FloatRow, NativeEncodingBound, Reconstruction, RowWriter}, validate_sqlite_database_schema, SnapshotEncoding, SqliteDatabase, SqliteSnapshotControl, SqliteSnapshotPhase},
};
use std::collections::{BTreeMap, BTreeSet};

fn invalid(message: impl Into<String>) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message)
}

fn overflow() -> ValueError {
    ValueError::new(ValueRefusalKind::WorkLimit, "nest2d row count overflows / die nest2d-Zeilenzahl läuft über")
}

fn ordinal(n: usize) -> Result<i64, ValueError> {
    i64::try_from(n).map_err(|_| overflow())
}

const fn b(index: usize) -> FloatColumn {
    FloatColumn::Binary64(index)
}

fn floats(table: &str) -> &'static [FloatColumn] {
    const RULES: &[FloatColumn] = &[b(2), b(3), b(12), b(13)];
    const LINEAR_VERTEX: &[FloatColumn] = &[b(3), b(4)];
    const LINEAR_ELEMENT: &[FloatColumn] = &[b(5), b(6), b(7), b(8), b(9)];
    const LINEAR_RESULT_PLACEMENT: &[FloatColumn] = &[b(5), b(6), b(7), b(8)];
    const PART: &[FloatColumn] = &[b(7), b(9), b(11), b(13), b(14)];
    const ANGLE: &[FloatColumn] = &[b(3)];
    const STOCK: &[FloatColumn] = &[b(6), b(7), b(9), b(11), b(12), b(14), b(15), b(16), b(17)];
    const CONTOUR: &[FloatColumn] = &[b(4), b(5)];
    const SEGMENT: &[FloatColumn] = &[b(4), b(5), b(6), b(7), b(8), b(9), b(10)];
    const PLACEMENT: &[FloatColumn] = &[b(7), b(8), b(9)];
    match table {
        "nest2d_linear_result_placement" => LINEAR_RESULT_PLACEMENT,
        "nest2d_rules" => RULES,
        "nest2d_linear_vertex" => LINEAR_VERTEX,
        "nest2d_linear_element" => LINEAR_ELEMENT,
        "nest2d_part" => PART,
        "nest2d_part_angle" => ANGLE,
        "nest2d_stock" => STOCK,
        "nest2d_contour" => CONTOUR,
        "nest2d_segment" => SEGMENT,
        "nest2d_placement" => PLACEMENT,
        _ => &[],
    }
}

fn text_cell(value: &Option<String>) -> Cell<'_> {
    value.as_deref().map_or(Cell::Null, Cell::Text)
}

fn real_cell(value: Option<f64>) -> Cell<'static> {
    value.map_or(Cell::Null, Cell::Real)
}

fn flag_cell(value: bool) -> Cell<'static> {
    Cell::Integer(i64::from(value))
}

fn word(row: &FloatRow<'_>, index: usize) -> Result<u32, ValueError> {
    u32::try_from(row.integer(index)?).map_err(|_| invalid("nest2d unsigned32 differs / vorzeichenlose 32-Bit-Zahl von nest2d weicht ab"))
}

fn flag(row: &FloatRow<'_>, index: usize) -> Result<bool, ValueError> {
    match row.integer(index)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(invalid("nest2d boolean differs / nest2d-Wahrheitswert weicht ab")),
    }
}

fn optional_real(row: &FloatRow<'_>, index: usize) -> Result<Option<f64>, ValueError> {
    if row.is_null(index)? {
        Ok(None)
    } else {
        row.real(index).map(Some)
    }
}

fn decimal(text: &str) -> Result<u64, ValueError> {
    let value = text.parse::<u64>().map_err(|_| invalid("nest2d integer exceeds unsigned64 / nest2d-Zahl überschreitet 64 Bit"))?;
    if value.to_string() != text {
        return Err(invalid("nest2d integer requires canonical decimal / nest2d-Zahl braucht eine kanonische Dezimalzahl"));
    }
    Ok(value)
}

fn table_rows<'a>(database: &'a SqliteDatabase, table: &str, control: &mut SqliteSnapshotControl<'_>) -> Result<Vec<FloatRow<'a>>, ValueError> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, row) in database.table(table)?.rows.iter().enumerate() {
        if index % 256 == 0 {
            control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot, index, 0)?;
        }
        let row = FloatRow::new(row, floats(table))?;
        if row.rowid <= 0 || row.integer(0)? != row.rowid || !seen.insert(row.rowid) {
            return Err(invalid("nest2d row identity differs / Identität einer nest2d-Zeile weicht ab"));
        }
        result.push(row);
    }
    Ok(result)
}

fn ordered<'a>(mut rows: Vec<FloatRow<'a>>, column: usize) -> Result<Vec<FloatRow<'a>>, ValueError> {
    rows.sort_by_key(|row| row.integer(column).unwrap_or(-1));
    for (index, row) in rows.iter().enumerate() {
        if row.integer(column)? != ordinal(index)? {
            return Err(invalid("nest2d ordinals must be contiguous / nest2d-Ordnungszahlen müssen lückenlos sein"));
        }
    }
    Ok(rows)
}

fn grouped<'a>(rows: Vec<FloatRow<'a>>, column: usize) -> Result<BTreeMap<i64, Vec<FloatRow<'a>>>, ValueError> {
    let mut map = BTreeMap::<i64, Vec<FloatRow<'a>>>::new();
    for row in rows {
        map.entry(row.integer(column)?).or_default().push(row);
    }
    Ok(map)
}

type Contours = BTreeMap<(&'static str, i64), Vec<Nest2dContour>>;

fn contours(database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> Result<Contours, ValueError> {
    let mut segments = grouped(table_rows(database, "nest2d_segment", control)?, 1)?;
    let mut owners = BTreeMap::<(&'static str, i64), Vec<FloatRow<'_>>>::new();
    for row in table_rows(database, "nest2d_contour", control)? {
        let owner = match row.text(1)? {
            "part-outline" => "part-outline",
            "part-hole" => "part-hole",
            "stock-outline" => "stock-outline",
            "stock-hole" => "stock-hole",
            "zone" => "zone",
            _ => return Err(invalid("nest2d contour owner differs / Besitzer einer nest2d-Kontur weicht ab")),
        };
        owners.entry((owner, row.integer(2)?)).or_default().push(row);
    }
    let mut result = BTreeMap::new();
    for (key, rows) in owners {
        let mut list = Vec::new();
        for row in ordered(rows, 3)? {
            let mut contour = Nest2dContour { start: [row.real(4)?, row.real(5)?], segments: Vec::new() };
            for segment in ordered(segments.remove(&row.rowid).unwrap_or_default(), 2)? {
                let to = [segment.real(4)?, segment.real(5)?];
                contour.segments.push(match segment.text(3)? {
                    "Line" => Nest2dSegment::Line(Nest2dLineSegment { to }),
                    "Arc" => Nest2dSegment::Arc(Nest2dArcSegment { to, bulge: segment.real(10)? }),
                    "Cubic" => Nest2dSegment::Cubic(Nest2dCubicSegment { control1: [segment.real(6)?, segment.real(7)?], control2: [segment.real(8)?, segment.real(9)?], to }),
                    _ => return Err(invalid("nest2d segment kind differs / Art eines nest2d-Segments weicht ab")),
                });
                control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot, contour.segments.len(), 0)?;
            }
            list.push(contour);
        }
        result.insert(key, list);
    }
    if !segments.is_empty() {
        return Err(invalid("nest2d segments without a contour / nest2d-Segmente ohne Kontur"));
    }
    Ok(result)
}

fn single(contours: &mut Contours, owner: &'static str, id: i64) -> Result<Nest2dContour, ValueError> {
    match contours.remove(&(owner, id)).as_deref() {
        Some([contour]) => Ok(contour.clone()),
        _ => Err(invalid("nest2d outline needs exactly one contour / ein nest2d-Umriss braucht genau eine Kontur")),
    }
}

fn write_linear_result(writer: &mut RowWriter<'_, '_>, kind: &str, source: &str, run_id: &str, stage: Option<&Nest2dLinearResultStage>, result: &Nest2dLinearResult) -> Result<(), ValueError> {
    let placements = stage.map_or(Cell::Null, |v| Cell::Integer(i64::from(v.placement_total)));
    let unplaced = stage.map_or(Cell::Null, |v| Cell::Integer(i64::from(v.unplaced_total)));
    let id = writer.insert("nest2d_linear_result", &[Cell::Integer(1), Cell::Text(kind), Cell::Text(source), Cell::Text(run_id), placements, unplaced])?;
    for (index, item) in result.placements.iter().enumerate() {
        writer.insert_float("nest2d_linear_result_placement", &[Cell::Integer(id), Cell::Integer(ordinal(index)?), Cell::Text(&item.instance.part_id), Cell::Integer(i64::from(item.instance.copy)), Cell::Real(item.distance), Cell::Real(item.translation[0]), Cell::Real(item.translation[1]), Cell::Real(item.angle)], floats("nest2d_linear_result_placement"))?;
    }
    for (index, item) in result.unplaced.iter().enumerate() {
        writer.insert("nest2d_linear_result_unplaced", &[Cell::Integer(id), Cell::Integer(ordinal(index)?), Cell::Text(&item.part_id), Cell::Integer(i64::from(item.copy))])?;
    }
    Ok(())
}

fn write_contour(writer: &mut RowWriter<'_, '_>, owner: &str, owner_id: i64, index: usize, contour: &Nest2dContour) -> Result<(), ValueError> {
    let id = writer.insert_float("nest2d_contour", &[Cell::Text(owner), Cell::Integer(owner_id), Cell::Integer(ordinal(index)?), Cell::Real(contour.start[0]), Cell::Real(contour.start[1])], floats("nest2d_contour"))?;
    for (index, segment) in contour.segments.iter().enumerate() {
        let to = segment.to();
        let (first, second, bulge) = match segment {
            Nest2dSegment::Line(_) => (None, None, None),
            Nest2dSegment::Arc(arc) => (None, None, Some(arc.bulge)),
            Nest2dSegment::Cubic(cubic) => (Some(cubic.control1), Some(cubic.control2), None),
        };
        let cells = [Cell::Integer(id), Cell::Integer(ordinal(index)?), Cell::Text(segment.kind()), Cell::Real(to[0]), Cell::Real(to[1]), real_cell(first.map(|p| p[0])), real_cell(first.map(|p| p[1])), real_cell(second.map(|p| p[0])), real_cell(second.map(|p| p[1])), real_cell(bulge)];
        writer.insert_float("nest2d_segment", &cells, floats("nest2d_segment"))?;
    }
    writer.checkpoint()
}

impl Nest2dSnapshot {
    fn write_sqlite_rows(&self, writer: &mut RowWriter<'_, '_>) -> Result<(), ValueError> {
        writer.insert_key("nest2d_document", 1, &[Cell::Text(NEST_2D_DOCUMENT_SCHEMA)])?;
        if let Some(value) = &self.linear_result { write_linear_result(writer, "sealed", &value.source, &value.run_id, None, &value.result)?; }
        if let Some(value) = &self.linear_stage { write_linear_result(writer, "stage", &value.source, &value.run_id, Some(value), &value.result)?; }
        let rules = &self.rules;
        let work_limit = rules.work_limit.map(|value| value.to_string());
        let search_lanes = rules.search_lanes.map_or(Cell::Null, |value| Cell::Integer(i64::from(value)));
        let seed = rules.seed.to_string();
        let cells = [Cell::Integer(1), Cell::Real(rules.spacing), Cell::Real(rules.kerf), Cell::Text(rules.objective.as_str()), flag_cell(rules.part_in_hole), flag_cell(rules.common_line), flag_cell(rules.guillotine), Cell::Text(rules.start_corner.as_str()), text_cell(&work_limit), Cell::Text(&seed), search_lanes, real_cell(rules.curve_tolerance), real_cell(rules.linear.as_ref().map(|plan| plan.gap)), rules.linear.as_ref().map_or(Cell::Null, |plan| Cell::Text(plan.priority.as_str()))];
        let rules_id = writer.insert_float("nest2d_rules", &cells, floats("nest2d_rules"))?;
        if let Some(plan) = &rules.linear {
            for (index, point) in plan.curve.iter().enumerate() {
                writer.insert_float("nest2d_linear_vertex", &[Cell::Integer(rules_id), Cell::Integer(ordinal(index)?), Cell::Real(point[0]), Cell::Real(point[1])], floats("nest2d_linear_vertex"))?;
            }
            for (index, element) in plan.elements.iter().enumerate() {
                let cells = [Cell::Integer(rules_id), Cell::Integer(ordinal(index)?), Cell::Text(&element.part_id), Cell::Integer(i64::from(element.copy)), Cell::Real(element.start[0]), Cell::Real(element.start[1]), Cell::Real(element.end[0]), Cell::Real(element.end[1]), real_cell(element.pinned_distance)];
                writer.insert_float("nest2d_linear_element", &cells, floats("nest2d_linear_element"))?;
            }
        }
        for (index, part) in self.parts.iter().enumerate() {
            let (orientation, step, angles): (&str, Option<f64>, &[f64]) = match &part.orientation {
                Nest2dOrientation::Fixed => ("Fixed", None, &[]),
                Nest2dOrientation::Step(step) => ("Step", Some(step.degrees), &[]),
                Nest2dOrientation::List(list) => ("List", None, &list.degrees),
                Nest2dOrientation::Free => ("Free", None, &[]),
            };
            let cells = [Cell::Integer(1), Cell::Integer(ordinal(index)?), Cell::Text(&part.id), text_cell(&part.label), Cell::Integer(i64::from(part.quantity)), Cell::Integer(i64::from(part.priority)), Cell::Real(part.value), Cell::Text(orientation), real_cell(step), flag_cell(part.mirrorable), real_cell(part.grain_degrees), text_cell(&part.material), real_cell(part.thickness), real_cell(part.spacing), text_cell(&part.group), part.minimum_grade.map_or(Cell::Null, |grade| Cell::Integer(i64::from(grade)))];
            let id = writer.insert_float("nest2d_part", &cells, floats("nest2d_part"))?;
            for (index, degrees) in angles.iter().enumerate() {
                writer.insert_float("nest2d_part_angle", &[Cell::Integer(id), Cell::Integer(ordinal(index)?), Cell::Real(*degrees)], floats("nest2d_part_angle"))?;
            }
            for (index, stock) in part.allowed_stock_ids.iter().enumerate() {
                writer.insert("nest2d_part_stock", &[Cell::Integer(id), Cell::Integer(ordinal(index)?), Cell::Text(stock)])?;
            }
            write_contour(writer, "part-outline", id, 0, &part.outline)?;
            for (index, hole) in part.holes.iter().enumerate() {
                write_contour(writer, "part-hole", id, index, hole)?;
            }
        }
        for (index, stock) in self.stock.iter().enumerate() {
            let (outline, width, height) = match &stock.outline {
                Nest2dStockOutline::Rectangle(rectangle) => ("Rectangle", Some(rectangle.width), Some(rectangle.height)),
                Nest2dStockOutline::Contour(_) => ("Contour", None, None),
            };
            let cells = [Cell::Integer(1), Cell::Integer(ordinal(index)?), Cell::Text(&stock.id), text_cell(&stock.label), Cell::Text(outline), real_cell(width), real_cell(height), Cell::Integer(i64::from(stock.quantity)), Cell::Real(stock.cost), text_cell(&stock.material), real_cell(stock.thickness), real_cell(stock.grain_degrees), flag_cell(stock.remnant), Cell::Real(stock.margin.left), Cell::Real(stock.margin.right), Cell::Real(stock.margin.top), Cell::Real(stock.margin.bottom)];
            let id = writer.insert_float("nest2d_stock", &cells, floats("nest2d_stock"))?;
            if let Nest2dStockOutline::Contour(contour) = &stock.outline {
                write_contour(writer, "stock-outline", id, 0, contour)?;
            }
            for (index, hole) in stock.holes.iter().enumerate() {
                write_contour(writer, "stock-hole", id, index, hole)?;
            }
            for (index, zone) in stock.zones.iter().enumerate() {
                let (kind, grade) = match zone.kind {
                    Nest2dZoneKind::Defect => ("Defect", Cell::Null),
                    Nest2dZoneKind::Quality(quality) => ("Quality", Cell::Integer(i64::from(quality.grade))),
                };
                let zone_id = writer.insert("nest2d_zone", &[Cell::Integer(id), Cell::Integer(ordinal(index)?), Cell::Text(&zone.id), Cell::Text(kind), grade])?;
                write_contour(writer, "zone", zone_id, 0, &zone.outline)?;
            }
        }
        for (index, key) in self.waiting_reservations.iter().enumerate() {
            writer.insert("nest2d_waiting_reservation", &[Cell::Integer(1), Cell::Integer(ordinal(index)?), Cell::Text(&key.part_id), Cell::Integer(i64::from(key.copy))])?;
        }
        for (index, placement) in self.placements.iter().enumerate() {
            let pose = placement.pose;
            let cells = [Cell::Integer(1), Cell::Integer(ordinal(index)?), Cell::Text(&placement.part_id), Cell::Integer(i64::from(placement.copy)), Cell::Text(&placement.stock_id), Cell::Integer(i64::from(placement.stock_copy)), Cell::Real(pose.x), Cell::Real(pose.y), Cell::Real(pose.angle), flag_cell(pose.mirrored), flag_cell(placement.pinned)];
            writer.insert_float("nest2d_placement", &cells, floats("nest2d_placement"))?;
        }
        Ok(())
    }

    /// 🔢️ The rows the projection writes, counted with overflow checks.
    fn sqlite_row_count(&self) -> Result<usize, ValueError> {
        let contour = |contour: &Nest2dContour| contour.segments.len() + 1;
        let mut count = 2usize.checked_add(self.placements.len()).and_then(|n| n.checked_add(self.waiting_reservations.len())).ok_or_else(overflow)?;
        if let Some(plan) = &self.rules.linear {
            count = count.checked_add(plan.curve.len()).and_then(|n| n.checked_add(plan.elements.len())).ok_or_else(overflow)?;
        }
        for result in self.linear_result.iter().map(|v| &v.result).chain(self.linear_stage.iter().map(|v| &v.result)) {
            count = count.checked_add(1).and_then(|n| n.checked_add(result.placements.len())).and_then(|n| n.checked_add(result.unplaced.len())).ok_or_else(overflow)?;
        }
        for part in &self.parts {
            let angles = match &part.orientation {
                Nest2dOrientation::List(list) => list.degrees.len(),
                _ => 0,
            };
            count = count.checked_add(1 + angles + part.allowed_stock_ids.len() + contour(&part.outline) + part.holes.iter().map(contour).sum::<usize>()).ok_or_else(overflow)?;
        }
        for stock in &self.stock {
            let outline = match &stock.outline {
                Nest2dStockOutline::Contour(outline) => contour(outline),
                Nest2dStockOutline::Rectangle(_) => 0,
            };
            count = count.checked_add(1 + outline + stock.holes.iter().map(contour).sum::<usize>() + stock.zones.iter().map(|zone| 1 + contour(&zone.outline)).sum::<usize>()).ok_or_else(overflow)?;
        }
        Ok(count)
    }
}

impl ArtifactSqliteSnapshotHost for Nest2dSnapshot {
    fn decode_sqlite_snapshot_native(payload: &store::io_schema::IoPayload, control: &mut SqliteSnapshotControl<'_>, native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>, output: &mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>) -> store::os_store::serialization::SnapshotReceivingOutcome {
        crate::standards::v1::subsets::any::io::text::snapshot::decode_sqlite_snapshot_native(payload, control, native_control, output)
    }

    fn encode_sqlite_snapshot_native(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>, output: &mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>) -> store::os_store::serialization::SnapshotReceivingOutcome {
        crate::standards::v1::subsets::any::io::text::snapshot::encode_sqlite_snapshot_native(self, encoding, control, native_owner, output)
    }

    fn preflight_sqlite_snapshot_encoding(&self, _encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>) -> Result<(), ValueError> {
        let mut bound = NativeEncodingBound::new(control)?;
        let rows = self.sqlite_row_count()?;
        bound.check_rows(rows)?;
        bound.add(16384)?;
        bound.repeated(rows, 1024)?;
        if let Some(plan) = &self.rules.linear {
            for element in &plan.elements {
                bound.repeated(element.part_id.len(), 16)?;
            }
        }
        for (source, result) in self.linear_result.iter().map(|v| (&v.source, &v.result)).chain(self.linear_stage.iter().map(|v| (&v.source, &v.result))) {
            bound.repeated(source.len(), 16)?;
            for id in result.placements.iter().map(|v| &v.instance.part_id).chain(result.unplaced.iter().map(|v| &v.part_id)) { bound.repeated(id.len(), 16)?; }
        }
        if let Some(value) = &self.linear_result { bound.repeated(value.run_id.len(), 16)?; }
        if let Some(stage) = &self.linear_stage { bound.repeated(stage.run_id.len(), 16)?; }
        for part in &self.parts {
            for text in [Some(&part.id), part.label.as_ref(), part.material.as_ref(), part.group.as_ref()].into_iter().flatten().chain(&part.allowed_stock_ids) {
                bound.repeated(text.len(), 16)?;
            }
        }
        for stock in &self.stock {
            for text in [Some(&stock.id), stock.label.as_ref(), stock.material.as_ref()].into_iter().flatten().chain(stock.zones.iter().map(|zone| &zone.id)) {
                bound.repeated(text.len(), 16)?;
            }
        }
        for placement in &self.placements {
            bound.repeated(placement.part_id.len() + placement.stock_id.len(), 16)?;
        }
        for key in &self.waiting_reservations { bound.repeated(key.part_id.len(), 16)?; }
        bound.finish()
    }

    fn validate_sqlite_snapshot_subset(&self, dialect: &semio_framework_artifact_reference::ArtifactDialect, database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> semio_os_kernel::io_schema::IoResult<()> {
        let refuse = semio_os_kernel::io_schema::IoError::from_value_error;
        control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, 0, 1).map_err(refuse)?;
        if dialect.artifact_kind != NEST_2D_DOCUMENT_SCHEMA || dialect.standard != "1" || dialect.subset != "*" {
            return Err(refuse(invalid("nest2d dialect differs from its owned wildcard / nest2d-Dialekt weicht von seinem Platzhalter ab")));
        }
        let document = database.table("nest2d_document").map_err(refuse)?.single_row().map_err(refuse)?;
        if document.text(1).map_err(refuse)? != NEST_2D_DOCUMENT_SCHEMA {
            return Err(refuse(invalid("nest2d projected schema differs / projiziertes nest2d-Schema weicht ab")));
        }
        control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, 1, 1).map_err(refuse)?;
        Ok(semio_os_kernel::io_schema::IoOutcome::clean(()))
    }
}

impl pack::snapshot::ArtifactSqliteSnapshot for Nest2dSnapshot {
    const SQLITE_SCHEMA: &'static str = include_str!("🗄️.sql");

    fn to_sqlite_database(&self, control: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> {
        validate_snapshot(self).map_err(|refusal| invalid(refusal.to_string()))?;
        let mut writer = RowWriter::new(Self::SQLITE_SCHEMA, control)?;
        writer.check_rows(self.sqlite_row_count()?)?;
        self.write_sqlite_rows(&mut writer)?;
        writer.finish()
    }

    fn from_sqlite_database(database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> Result<Self, ValueError> {
        validate_sqlite_database_schema(database, Self::SQLITE_SCHEMA, control.limits())?;
        control.check_database(database, SqliteSnapshotPhase::ReconstructSnapshot)?;
        let document = database.table("nest2d_document")?.single_row()?;
        if document.text(1)? != NEST_2D_DOCUMENT_SCHEMA {
            return Err(invalid("nest2d schema differs / nest2d-Schema weicht ab"));
        }
        let mut contours = contours(database, control)?;
        let mut angles = grouped(table_rows(database, "nest2d_part_angle", control)?, 1)?;
        let mut allowed = grouped(table_rows(database, "nest2d_part_stock", control)?, 1)?;
        let mut zones = grouped(table_rows(database, "nest2d_zone", control)?, 1)?;
        let part_rows = ordered(table_rows(database, "nest2d_part", control)?, 2)?;
        let stock_rows = ordered(table_rows(database, "nest2d_stock", control)?, 2)?;
        let placement_rows = ordered(table_rows(database, "nest2d_placement", control)?, 2)?;
        let reservation_rows = ordered(table_rows(database, "nest2d_waiting_reservation", control)?, 2)?;
        let rules_rows = table_rows(database, "nest2d_rules", control)?;
        let [rules] = rules_rows.as_slice() else { return Err(invalid("nest2d needs one rules row / nest2d braucht eine Regelzeile")) };
        let mut owned = Reconstruction::new(control)?;
        owned.scalar()?;
        let vertices = ordered(table_rows(database, "nest2d_linear_vertex", owned.control())?, 2)?;
        let elements = ordered(table_rows(database, "nest2d_linear_element", owned.control())?, 2)?;
        let priority = rules.optional_text(14)?;
        let linear = if let Some(gap) = optional_real(rules, 13)? {
            let priority = priority.and_then(Nest2dLinearPriority::from_token).ok_or_else(|| invalid("invalid Curve processing order / Ungültige Kurven-Sortierung"))?;
            let mut curve = Vec::new();
            for vertex in vertices {
                if vertex.integer(1)? != rules.rowid {
                    return Err(invalid("linear vertex has no rules owner / linearer Kurvenpunkt ohne Regelbezug"));
                }
                owned.scalar()?;
                curve.push([vertex.real(3)?, vertex.real(4)?]);
            }
            let mut rows = Vec::new();
            for item in elements {
                if item.integer(1)? != rules.rowid {
                    return Err(invalid("linear segment has no rules owner / lineares Segment ohne Regelbezug"));
                }
                rows.push(Nest2dLinearElement { part_id: owned.text(item.text(3)?)?, copy: word(&item, 4)?, start: [item.real(5)?, item.real(6)?], end: [item.real(7)?, item.real(8)?], pinned_distance: optional_real(&item, 9)? });
            }
            Some(Nest2dLinearSnapshot { priority, curve, elements: rows, gap })
        } else if priority.is_none() && vertices.is_empty() && elements.is_empty() {
            None
        } else {
            return Err(invalid("linear rows without a target / lineare Zeilen ohne Ziel"));
        };
        let rules = Nest2dRules {
            spacing: rules.real(2)?,
            kerf: rules.real(3)?,
            objective: Nest2dObjective::from_token(rules.text(4)?).ok_or_else(|| invalid("nest2d objective differs / nest2d-Ziel weicht ab"))?,
            part_in_hole: flag(rules, 5)?,
            common_line: flag(rules, 6)?,
            guillotine: flag(rules, 7)?,
            start_corner: Nest2dCorner::from_token(rules.text(8)?).ok_or_else(|| invalid("nest2d corner differs / nest2d-Ecke weicht ab"))?,
            work_limit: rules.optional_text(9)?.map(decimal).transpose()?,
            seed: decimal(rules.text(10)?)?,
            search_lanes: if rules.is_null(11)? { None } else { Some(word(rules, 11)?) },
            curve_tolerance: optional_real(rules, 12)?,
            linear,
        };
        let mut parts = Vec::new();
        for row in part_rows {
            let orientation = match row.text(8)? {
                "Fixed" => Nest2dOrientation::Fixed,
                "Free" => Nest2dOrientation::Free,
                "Step" => Nest2dOrientation::Step(Nest2dStepOrientation { degrees: row.real(9)? }),
                "List" => {
                    let mut degrees = Vec::new();
                    for angle in ordered(angles.remove(&row.rowid).unwrap_or_default(), 2)? {
                        degrees.push(angle.real(3)?);
                        owned.scalar()?;
                    }
                    Nest2dOrientation::List(Nest2dListOrientation { degrees })
                }
                _ => return Err(invalid("nest2d orientation differs / nest2d-Ausrichtung weicht ab")),
            };
            let mut allowed_stock_ids = Vec::new();
            for stock in ordered(allowed.remove(&row.rowid).unwrap_or_default(), 2)? {
                allowed_stock_ids.push(owned.text(stock.text(3)?)?);
            }
            parts.push(Nest2dPart {
                id: owned.text(row.text(3)?)?,
                label: row.optional_text(4)?.map(|text| owned.text(text)).transpose()?,
                outline: single(&mut contours, "part-outline", row.rowid)?,
                holes: contours.remove(&("part-hole", row.rowid)).unwrap_or_default(),
                quantity: word(&row, 5)?,
                priority: i32::try_from(row.integer(6)?).map_err(|_| invalid("nest2d priority differs / nest2d-Priorität weicht ab"))?,
                value: row.real(7)?,
                orientation,
                mirrorable: flag(&row, 10)?,
                grain_degrees: optional_real(&row, 11)?,
                material: row.optional_text(12)?.map(|text| owned.text(text)).transpose()?,
                thickness: optional_real(&row, 13)?,
                spacing: optional_real(&row, 14)?,
                allowed_stock_ids,
                group: row.optional_text(15)?.map(|text| owned.text(text)).transpose()?,
                minimum_grade: if row.is_null(16)? { None } else { Some(word(&row, 16)?) },
            });
        }
        let mut stock = Vec::new();
        for row in stock_rows {
            let outline = match row.text(5)? {
                "Rectangle" => Nest2dStockOutline::Rectangle(Nest2dRectangle { width: row.real(6)?, height: row.real(7)? }),
                "Contour" => Nest2dStockOutline::Contour(single(&mut contours, "stock-outline", row.rowid)?),
                _ => return Err(invalid("nest2d stock outline differs / nest2d-Materialumriss weicht ab")),
            };
            let mut list = Vec::new();
            for zone in ordered(zones.remove(&row.rowid).unwrap_or_default(), 2)? {
                let kind = match zone.text(4)? {
                    "Defect" => Nest2dZoneKind::Defect,
                    "Quality" => Nest2dZoneKind::Quality(Nest2dQualityZone { grade: word(&zone, 5)? }),
                    _ => return Err(invalid("nest2d zone kind differs / Art einer nest2d-Zone weicht ab")),
                };
                list.push(Nest2dZone { id: owned.text(zone.text(3)?)?, kind, outline: single(&mut contours, "zone", zone.rowid)? });
            }
            stock.push(Nest2dStock {
                id: owned.text(row.text(3)?)?,
                label: row.optional_text(4)?.map(|text| owned.text(text)).transpose()?,
                outline,
                holes: contours.remove(&("stock-hole", row.rowid)).unwrap_or_default(),
                zones: list,
                quantity: word(&row, 8)?,
                cost: row.real(9)?,
                material: row.optional_text(10)?.map(|text| owned.text(text)).transpose()?,
                thickness: optional_real(&row, 11)?,
                grain_degrees: optional_real(&row, 12)?,
                remnant: flag(&row, 13)?,
                margin: Nest2dMargin { left: row.real(14)?, right: row.real(15)?, top: row.real(16)?, bottom: row.real(17)? },
            });
        }
        let mut placements = Vec::new();
        for row in placement_rows {
            owned.scalar()?;
            placements.push(Nest2dPlacement {
                part_id: owned.text(row.text(3)?)?,
                copy: word(&row, 4)?,
                stock_id: owned.text(row.text(5)?)?,
                stock_copy: word(&row, 6)?,
                pose: Nest2dPose { x: row.real(7)?, y: row.real(8)?, angle: row.real(9)?, mirrored: flag(&row, 10)? },
                pinned: flag(&row, 11)?,
            });
        }
        if !contours.is_empty() || !angles.is_empty() || !allowed.is_empty() || !zones.is_empty() {
            return Err(invalid("nest2d rows without an owner / nest2d-Zeilen ohne Besitzer"));
        }
        owned.checkpoint()?;
        let mut linear_result = None;
        let mut linear_stage = None;
        let mut result_placements = grouped(table_rows(database, "nest2d_linear_result_placement", owned.control())?, 1)?;
        let mut result_unplaced = grouped(table_rows(database, "nest2d_linear_result_unplaced", owned.control())?, 1)?;
        for row in table_rows(database, "nest2d_linear_result", owned.control())? {
            if row.integer(1)? != 1 { return Err(invalid("linear result has no document owner / lineares Ergebnis ohne Dokumentbezug")); }
            let mut result = Nest2dLinearResult::default();
            for item in ordered(result_placements.remove(&row.rowid).unwrap_or_default(), 2)? {
                result.placements.push(Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: owned.text(item.text(3)?)?, copy: word(&item, 4)? }, distance: item.real(5)?, translation: [item.real(6)?, item.real(7)?], angle: item.real(8)? });
            }
            for item in ordered(result_unplaced.remove(&row.rowid).unwrap_or_default(), 2)? {
                result.unplaced.push(Nest2dInstanceKey { part_id: owned.text(item.text(3)?)?, copy: word(&item, 4)? });
            }
            let source = owned.text(row.text(3)?)?;
            match row.text(2)? {
                "sealed" if linear_result.is_none() => linear_result = Some(Nest2dStoredLinearResult { run_id: owned.text(row.text(4)?)?, source, result }),
                "stage" if linear_stage.is_none() => linear_stage = Some(Nest2dLinearResultStage { run_id: owned.text(row.text(4)?)?, source, placement_total: word(&row, 5)?, unplaced_total: word(&row, 6)?, result }),
                _ => return Err(invalid("invalid linear result kind / ungültige Art eines linearen Ergebnisses")),
            }
        }
        if !result_placements.is_empty() || !result_unplaced.is_empty() { return Err(invalid("linear result rows without an owner / lineare Ergebniszeilen ohne Besitzer")); }
        let mut waiting_reservations = Vec::new();
        for row in reservation_rows {
            if row.integer(1)? != 1 { return Err(invalid("reservation has no document owner / Reservierung ohne Dokumentbezug")); }
            owned.scalar()?;
            waiting_reservations.push(Nest2dInstanceKey { part_id: owned.text(row.text(3)?)?, copy: word(&row, 4)? });
        }
        let snapshot = Self { parts, stock, rules, placements, linear_result, linear_stage, waiting_reservations };
        validate_snapshot(&snapshot).map_err(|refusal| invalid(refusal.to_string()))?;
        Ok(snapshot)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
