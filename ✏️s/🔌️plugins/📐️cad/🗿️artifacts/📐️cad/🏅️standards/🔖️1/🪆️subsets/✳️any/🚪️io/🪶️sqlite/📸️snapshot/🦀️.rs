//! 🏗️ Complete CAD relational ownership under the actual caller ledger.
use pack::snapshot::ArtifactSqliteSnapshot as _;
pub use crate::{snapshot::CadSnapshot, snapshot::CadReference, snapshot::CadNode, snapshot::CadLayer, snapshot::CadModelChild};
use crate::snapshot::{CadAnnotation, CadAnnotationAnchor, CadConstructionPlane};
use crate::CadReferenceIndex;
use crate::{references::close, references::invalid};
use crate::references::frontiers as semantic_frontiers;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use store::{os_store::serialization::ArtifactSqliteSnapshotHost, sqlite_snapshot::{SqliteDatabase, SqliteRow, SqliteSnapshotControl, SqliteSnapshotPhase, SnapshotEncoding, validate_sqlite_database_schema_controlled, artifact::{Projection, Cell, FloatColumn, insert_ieee754, read_binary64, ieee754_is_null}}};

const NUMBERS: &[FloatColumn] = &[FloatColumn::Binary64(6), FloatColumn::Binary64(7), FloatColumn::Binary64(8), FloatColumn::Binary64(10), FloatColumn::Binary64(11), FloatColumn::Binary64(12), FloatColumn::Binary64(13), FloatColumn::Binary64(14), FloatColumn::Binary64(15), FloatColumn::Binary64(18)];


fn slots(value: &CadSnapshot) -> [(&'static str, Option<&CadModelChild>); 4] {
    [("shapeModel", value.shape_model.as_ref()), ("buildingModel", value.building_model.as_ref()), ("energyModel", value.energy_model.as_ref()), ("structureClassicModel", value.structure_classic_model.as_ref())]
}
fn ordinal(value: usize) -> Result<Cell<'static>, ValueError> { i64::try_from(value).map(Cell::Integer).map_err(|_| ValueError::new(ValueRefusalKind::WorkLimit, "CAD ordinal exceeds signed SQL identity")) }
fn optional(value: Option<f64>) -> Cell<'static> { value.map(Cell::Real).unwrap_or(Cell::Null) }
fn validate_child<S>(value: &store::os_store::artifact_child::ArtifactChild<S>, subset: &str) -> Result<(), ValueError> {
    let dialect = &value.target.dialect;
    if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != subset { return Err(invalid("CAD composed child has another model/drawing/topology domain")); }
    Ok(())
}
fn child_cells<S>(value: &store::os_store::artifact_child::ArtifactChild<S>) -> [Cell<'_>; 5] {
    let target = &value.target;
    let dialect = &target.dialect;
    [Cell::Text(&value.child_id), Cell::Text(&target.artifact_id), Cell::Text(&dialect.artifact_kind), Cell::Text(&dialect.standard), Cell::Text(&dialect.subset)]
}
fn forecast(value: &CadSnapshot, mut checkpoint: impl FnMut(usize) -> Result<(), ValueError>) -> Result<usize, ValueError> {
    let mut count = 1usize;
    for size in [value.drawings.len(), value.breps.len(), value.nodes.len(), value.layers.len(), slots(value).iter().filter(|(_, child)| child.is_some()).count(), value.references_by_model_definition_id.len()] {
        count = count.checked_add(size).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "CAD semantic row count overflow"))?;
    }
    for annotation in &value.annotations {
        count = count.checked_add(1 + annotation.anchors.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "CAD annotation row count overflow"))?;
    }
    count = count.checked_add(value.construction_planes.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "CAD construction plane row count overflow"))?;
    checkpoint(count)?;
    for rows in value.references_by_model_definition_id.values() {
        count = count.checked_add(rows.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "CAD reference row count overflow"))?;
        checkpoint(count)?;
    }
    Ok(count)
}
trait Rows {
    fn insert(&mut self,table:&str,cells:&[Cell<'_>])->Result<i64,ValueError>;
    fn insert_reference(&mut self,cells:&[Cell<'_>])->Result<(),ValueError>;
    fn check_rows(&self,count:usize)->Result<(),ValueError>;
    fn checkpoint_total(&mut self,total:usize)->Result<(),ValueError>;
}
impl Rows for Projection<'_,'_>{
    fn insert(&mut self,table:&str,cells:&[Cell<'_>])->Result<i64,ValueError>{Projection::insert(self,table,cells)}
    fn insert_reference(&mut self,cells:&[Cell<'_>])->Result<(),ValueError>{insert_ieee754(self,"cad_reference",cells,NUMBERS).map(|_|())}
    fn check_rows(&self,count:usize)->Result<(),ValueError>{Projection::check_rows(self,count)}
    fn checkpoint_total(&mut self,total:usize)->Result<(),ValueError>{Projection::checkpoint_total(self,total)}
}
pub struct Census<'c,'p>{pub control:&'c mut SqliteSnapshotControl<'p>,pub count:usize,pub bytes:usize,pub phase:SqliteSnapshotPhase}
impl Census<'_,'_>{
    pub fn row(&mut self,cells:&[Cell<'_>],columns:&[FloatColumn])->Result<i64,ValueError>{
        let mut bytes=8usize;
        for cell in cells{let size=match cell{Cell::Null=>0,Cell::Integer(_)|Cell::Real(_)|Cell::Float32(_)=>8,Cell::Text(value)=>value.len(),Cell::PagedText(value)=>value.text_bytes(),Cell::Blob(value)=>value.len()};bytes=bytes.checked_add(size).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"CAD semantic cell byte count overflow"))?;}
        for column in columns{let index=match column{FloatColumn::Binary64(index)|FloatColumn::Binary32(index)=>*index};let cell=cells.get(index.checked_sub(1).ok_or_else(||invalid("CAD IEEE identity column is invalid"))?).ok_or_else(||invalid("CAD IEEE field is missing"))?;let value=match cell{Cell::Null=>continue,Cell::Real(value)=>*value,_=>return Err(invalid("CAD IEEE field has an invalid storage class"))};let class=if value.is_nan(){bytes-=8;"nan"}else if value==f64::INFINITY{"positiveInfinity"}else if value==f64::NEG_INFINITY{"negativeInfinity"}else{"finite"};bytes=bytes.checked_add(8+class.len()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"CAD IEEE semantic byte count overflow"))?;}
        let total=self.bytes.checked_add(bytes).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"CAD semantic byte count overflow"))?;self.control.check_value_bytes(total)?;let count=self.count.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"CAD row count overflow"))?;self.control.check_rows(count)?;self.bytes=total;self.count=count;i64::try_from(count).map_err(|_|ValueError::new(ValueRefusalKind::WorkLimit,"CAD row identity exceeds i64"))
    }
}
impl Rows for Census<'_,'_>{
    fn insert(&mut self,_table:&str,cells:&[Cell<'_>])->Result<i64,ValueError>{self.row(cells,&[])}
    fn insert_reference(&mut self,cells:&[Cell<'_>])->Result<(),ValueError>{self.row(cells,NUMBERS).map(|_|())}
    fn check_rows(&self,count:usize)->Result<(),ValueError>{self.control.check_rows(count)}
    fn checkpoint_total(&mut self,total:usize)->Result<(),ValueError>{self.control.checkpoint(self.phase,self.count,total)}
}
fn semantic(value:&CadSnapshot,control:&mut SqliteSnapshotControl<'_>,phase:SqliteSnapshotPhase)->Result<(),ValueError>{
    control.checkpoint(phase,0,0)?;let mut output=Census{control,count:0,bytes:0,phase};write_rows(value,&mut output)
}
fn write_rows(value:&CadSnapshot,output:&mut impl Rows)->Result<(),ValueError>{
    let total = forecast(value, |count| output.check_rows(count))?;
    output.checkpoint_total(total)?;
    output.insert("cad_document", &[Cell::Text(&value.schema), Cell::Text(&value.id)])?;
    for (slot, child) in slots(value) {
        if let Some(child) = child {
            validate_child(child, "model")?;
            let cells = child_cells(child);
            output.insert("cad_model_child", &[Cell::Integer(1), Cell::Text(slot), cells[0], cells[1], cells[2], cells[3], cells[4]])?;
            output.checkpoint_total(total)?;
        }
    }
    for (index, child) in value.drawings.iter().enumerate() {
        validate_child(child, "drawing")?;
        let cells = child_cells(child);
        output.insert("cad_drawing_child", &[Cell::Integer(1), ordinal(index)?, cells[0], cells[1], cells[2], cells[3], cells[4]])?;
        output.checkpoint_total(total)?;
    }
    for (index, child) in value.breps.iter().enumerate() {
        validate_child(child, "brep")?;
        let cells = child_cells(child);
        output.insert("cad_brep_child", &[Cell::Integer(1), ordinal(index)?, cells[0], cells[1], cells[2], cells[3], cells[4]])?;
        output.checkpoint_total(total)?;
    }
    for (key, rows) in &value.references_by_model_definition_id {
        let group = output.insert("cad_reference_group", &[Cell::Integer(1), Cell::Text(key)])?;
        output.checkpoint_total(total)?;
        for (index, row) in rows.iter().enumerate() {
            let orientation = row.orientation.map(|values| values.map(|value| optional(Some(value)))).unwrap_or([Cell::Null; 4]);
            let cells = [Cell::Integer(group), ordinal(index)?, Cell::Text(&row.id), Cell::Text(&row.source_url), Cell::Text(&row.media_kind), Cell::Real(row.origin[0]), Cell::Real(row.origin[1]), Cell::Real(row.origin[2]), Cell::Integer(i64::from(row.orientation.is_some())), orientation[0], orientation[1], orientation[2], orientation[3], optional(row.scale), Cell::Real(row.width_world), Cell::Integer(i64::from(row.hidden)), Cell::Integer(i64::from(row.locked)), optional(row.opacity)];
            output.insert_reference(&cells)?;
            output.checkpoint_total(total)?;
        }
    }
    for (index, row) in value.nodes.iter().enumerate() {
        output.insert("cad_node", &[Cell::Integer(1), ordinal(index)?, Cell::Text(&row.id), Cell::Text(&row.label), Cell::Text(&row.kind)])?;
        output.checkpoint_total(total)?;
    }
    for (index, row) in value.annotations.iter().enumerate() {
        let (offset, axis) = (row.offset.map(Cell::Real), row.axis.map(Cell::Real));
        let annotation = output.insert("cad_annotation", &[Cell::Integer(1), ordinal(index)?, Cell::Text(&row.id), Cell::Text(&row.model_definition_id), Cell::Text(&row.kind), offset[0], offset[1], offset[2], axis[0], axis[1], axis[2], Cell::Text(&row.text), Cell::Text(&row.layer)])?;
        output.checkpoint_total(total)?;
        for (position, anchor) in row.anchors.iter().enumerate() {
            let (fraction, point) = (anchor.fraction.map(Cell::Real), anchor.point.map(Cell::Real));
            output.insert("cad_annotation_anchor", &[Cell::Integer(annotation), ordinal(position)?, Cell::Text(&anchor.object_id), fraction[0], fraction[1], fraction[2], point[0], point[1], point[2]])?;
            output.checkpoint_total(total)?;
        }
    }
    for (index, row) in value.construction_planes.iter().enumerate() {
        let (origin, x_axis, y_axis) = (row.origin.map(Cell::Real), row.x_axis.map(Cell::Real), row.y_axis.map(Cell::Real));
        output.insert("cad_construction_plane", &[Cell::Integer(1), ordinal(index)?, Cell::Text(&row.id), Cell::Text(&row.label), origin[0], origin[1], origin[2], x_axis[0], x_axis[1], x_axis[2], y_axis[0], y_axis[1], y_axis[2], Cell::Text(&row.layer)])?;
        output.checkpoint_total(total)?;
    }
    for (index, row) in value.layers.iter().enumerate() {
        output.insert("cad_layer", &[Cell::Integer(1), ordinal(index)?, Cell::Text(&row.id), Cell::Text(&row.name), Cell::Text(row.color.as_deref().unwrap_or("")), Cell::Text(row.material.as_deref().unwrap_or("")), Cell::Integer(i64::from(row.hidden)), Cell::Integer(i64::from(row.locked))])?;
        output.checkpoint_total(total)?;
    }
    Ok(())
}
fn project(value:&CadSnapshot,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{
    let mut output=Projection::new(<CadSnapshot as pack::snapshot::ArtifactSqliteSnapshot>::SQLITE_SCHEMA,control)?;write_rows(value,&mut output)?;output.finish()
}
fn flag(row: &SqliteRow, index: usize) -> Result<bool, ValueError> {
    match row.integer(index)? { 0 => Ok(false), 1 => Ok(true), _ => Err(invalid("CAD boolean is undeclared")) }
}
fn vector(row: &SqliteRow, start: usize) -> Result<[f64; 3], ValueError> {
    Ok([row.real(start)?, row.real(start + 1)?, row.real(start + 2)?])
}
fn optional_number(row: &SqliteRow, index: usize) -> Result<Option<f64>, ValueError> {
    if ieee754_is_null(row, index, NUMBERS)? { Ok(None) } else { read_binary64(row, index, NUMBERS).map(Some) }
}
fn child<S: Send + 'static>(row: &SqliteRow, start: usize, subset: &str, control: &mut NativeDecodeControl<'_>) -> Result<store::os_store::artifact_child::ArtifactChild<S>, ValueError> {
    let mut value = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(store::os_store::artifact_child::ArtifactChild::new(String::new(), semio_framework_artifact_reference::ArtifactRef {
        artifact_id: String::new(),
        dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: String::new(), standard: String::new(), subset: String::new() },
    }), close::<store::os_store::artifact_child::ArtifactChild<S>>);
    value.as_mut().child_id = control.copy_text(row.text(start)?)?;
    value.as_mut().target.artifact_id = control.copy_text(row.text(start + 1)?)?;
    value.as_mut().target.dialect.artifact_kind = control.copy_text(row.text(start + 2)?)?;
    value.as_mut().target.dialect.standard = control.copy_text(row.text(start + 3)?)?;
    value.as_mut().target.dialect.subset = control.copy_text(row.text(start + 4)?)?;
    validate_child(value.as_mut(), subset)?;
    Ok(value.take())
}
fn reference(row: &SqliteRow, control: &mut NativeDecodeControl<'_>) -> Result<CadReference, ValueError> {
    let present = flag(row, 9)?;
    let orientation = [optional_number(row, 10)?, optional_number(row, 11)?, optional_number(row, 12)?, optional_number(row, 13)?];
    if orientation.iter().any(|value| value.is_some() != present) { return Err(invalid("CAD orientation presence must match all four numeric fields")); }
    let mut value = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadReference {
        id: String::new(), source_url: String::new(), media_kind: String::new(),
        origin: [read_binary64(row, 6, NUMBERS)?, read_binary64(row, 7, NUMBERS)?, read_binary64(row, 8, NUMBERS)?],
        orientation: if present { Some([orientation[0].unwrap(), orientation[1].unwrap(), orientation[2].unwrap(), orientation[3].unwrap()]) } else { None },
        scale: optional_number(row, 14)?, width_world: read_binary64(row, 15, NUMBERS)?,
        hidden: flag(row, 16)?, locked: flag(row, 17)?, opacity: optional_number(row, 18)?,
    }, close::<CadReference>);
    value.as_mut().id = control.copy_text(row.text(3)?)?;
    value.as_mut().source_url = control.copy_text(row.text(4)?)?;
    value.as_mut().media_kind = control.copy_text(row.text(5)?)?;
    Ok(value.take())
}
fn reconstruct(database: &SqliteDatabase, control: &mut NativeDecodeControl<'_>) -> Result<CadSnapshot, ValueError> {
    let documents = frontiers::keyed(&database.table("cad_document")?.rows, 3, None, control)?;
    if documents.len() != 1 || documents[0].rowid != 1 { return Err(invalid("CAD requires one document")); }
    let models = frontiers::keyed(&database.table("cad_model_child")?.rows, 8, Some(1), control)?;
    let drawings = frontiers::keyed(&database.table("cad_drawing_child")?.rows, 8, Some(1), control)?;
    let breps = frontiers::keyed(&database.table("cad_brep_child")?.rows, 8, Some(1), control)?;
    let groups = frontiers::keyed(&database.table("cad_reference_group")?.rows, 3, Some(1), control)?;
    let references = frontiers::keyed(&database.table("cad_reference")?.rows, 39, None, control)?;
    let nodes = frontiers::keyed(&database.table("cad_node")?.rows, 6, Some(1), control)?;
    let layers = frontiers::keyed(&database.table("cad_layer")?.rows, 9, Some(1), control)?;
    let annotations = frontiers::keyed(&database.table("cad_annotation")?.rows, 14, Some(1), control)?;
    let anchors = frontiers::keyed(&database.table("cad_annotation_anchor")?.rows, 10, None, control)?;
    let planes = frontiers::keyed(&database.table("cad_construction_plane")?.rows, 15, Some(1), control)?;
    let mut value = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadSnapshot {
        schema: String::new(), id: String::new(),
        shape_model: None, building_model: None, energy_model: None, structure_classic_model: None,
        drawings: Vec::new(), breps: Vec::new(), references_by_model_definition_id: CadReferenceIndex::new(), nodes: Vec::new(), annotations: Vec::new(), construction_planes: Vec::new(), layers: Vec::new(),
    }, close::<CadSnapshot>);
    value.as_mut().schema = control.copy_text(documents[0].text(1)?)?;
    value.as_mut().id = control.copy_text(documents[0].text(2)?)?;
    let mut occupied = [false; 4];
    control.begin_stage(models.len())?;
    for row in models {
        let slot = match row.text(2)? { "shapeModel" => 0, "buildingModel" => 1, "energyModel" => 2, "structureClassicModel" => 3, _ => return Err(invalid("CAD model slot is undeclared")) };
        if std::mem::replace(&mut occupied[slot], true) { return Err(invalid("CAD model slots must be unique")); }
        let owned: CadModelChild = control.scoped_stage(|control| child(row, 3, "model", control))?;
        match slot { 0 => value.as_mut().shape_model = Some(owned), 1 => value.as_mut().building_model = Some(owned), 2 => value.as_mut().energy_model = Some(owned), 3 => value.as_mut().structure_classic_model = Some(owned), _ => unreachable!() }
        control.step()?;
    }
    let drawings = frontiers::dense(&drawings, control)?;
    value.as_mut().drawings = semantic_frontiers::collect(drawings.len(), control, |index, control| child(drawings[index], 3, "drawing", control))?;
    let breps = frontiers::dense(&breps, control)?;
    value.as_mut().breps = semantic_frontiers::collect(breps.len(), control, |index, control| child(breps[index], 3, "brep", control))?;
    let references = frontiers::references(&references, &groups, control)?;
    let mut index = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadReferenceIndex::owned_slots(groups.len(), control)?, close::<CadReferenceIndex>);
    let mut position = 0;
    control.begin_stage(groups.len())?;
    for group in groups {
        let key = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(control.copy_text(group.text(2)?)?, close::<String>);
        let start = position;
        while position < references.len() && references[position].integer(1)? == group.rowid { position += 1; control.scoped_stage(|control| { control.begin_stage(1)?; control.step() })?; }
        let rows = semantic_frontiers::collect(position - start, control, |offset, control| reference(references[start + offset], control))?;
        index.as_mut().append(key.take(), rows)?;
        control.step()?;
    }
    if position != references.len() { return Err(invalid("CAD has unconsumed references")); }
    value.as_mut().references_by_model_definition_id = index.take().finish(control)?;
    let nodes = frontiers::dense(&nodes, control)?;
    value.as_mut().nodes = semantic_frontiers::collect(nodes.len(), control, |index, control| {
        let row = nodes[index];
        let mut node = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadNode { id: String::new(), label: String::new(), kind: String::new() }, close::<CadNode>);
        node.as_mut().id = control.copy_text(row.text(3)?)?;
        node.as_mut().label = control.copy_text(row.text(4)?)?;
        node.as_mut().kind = control.copy_text(row.text(5)?)?;
        Ok(node.take())
    })?;
    let annotations = frontiers::dense(&annotations, control)?;
    let mut consumed = 0;
    value.as_mut().annotations = semantic_frontiers::collect(annotations.len(), control, |index, control| {
        let row = annotations[index];
        let owned: Vec<&SqliteRow> = anchors.iter().copied().filter(|anchor| anchor.integer(1).ok() == Some(row.rowid)).collect();
        if owned.iter().enumerate().any(|(position, anchor)| anchor.integer(2).ok() != i64::try_from(position).ok()) { return Err(invalid("CAD annotation anchors must be densely ordered")); }
        consumed += owned.len();
        let mut annotation = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadAnnotation { id: String::new(), model_definition_id: String::new(), kind: String::new(), anchors: Vec::new(), offset: vector(row, 6)?, axis: vector(row, 9)?, text: String::new(), layer: String::new() }, close::<CadAnnotation>);
        annotation.as_mut().id = control.copy_text(row.text(3)?)?;
        annotation.as_mut().model_definition_id = control.copy_text(row.text(4)?)?;
        annotation.as_mut().kind = control.copy_text(row.text(5)?)?;
        annotation.as_mut().text = control.copy_text(row.text(12)?)?;
        annotation.as_mut().layer = control.copy_text(row.text(13)?)?;
        annotation.as_mut().anchors = semantic_frontiers::collect(owned.len(), control, |position, control| {
            let anchor = owned[position];
            let mut value = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadAnnotationAnchor { object_id: String::new(), fraction: vector(anchor, 4)?, point: vector(anchor, 7)? }, close::<CadAnnotationAnchor>);
            value.as_mut().object_id = control.copy_text(anchor.text(3)?)?;
            Ok(value.take())
        })?;
        Ok(annotation.take())
    })?;
    if consumed != anchors.len() { return Err(invalid("CAD has unconsumed annotation anchors")); }
    let planes = frontiers::dense(&planes, control)?;
    value.as_mut().construction_planes = semantic_frontiers::collect(planes.len(), control, |index, control| {
        let row = planes[index];
        let mut plane = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadConstructionPlane { id: String::new(), label: String::new(), origin: vector(row, 5)?, x_axis: vector(row, 8)?, y_axis: vector(row, 11)?, layer: String::new() }, close::<CadConstructionPlane>);
        plane.as_mut().id = control.copy_text(row.text(3)?)?;
        plane.as_mut().label = control.copy_text(row.text(4)?)?;
        plane.as_mut().layer = control.copy_text(row.text(14)?)?;
        Ok(plane.take())
    })?;
    let layers = frontiers::dense(&layers, control)?;
    value.as_mut().layers = semantic_frontiers::collect(layers.len(), control, |index, control| {
        let row = layers[index];
        let mut layer = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(CadLayer { id: String::new(), name: String::new(), color: None, material: None, hidden: flag(row, 7)?, locked: flag(row, 8)? }, close::<CadLayer>);
        layer.as_mut().id = control.copy_text(row.text(3)?)?;
        layer.as_mut().name = control.copy_text(row.text(4)?)?;
        layer.as_mut().color = Some(control.copy_text(row.text(5)?)?).filter(|color| !color.is_empty());
        layer.as_mut().material = Some(control.copy_text(row.text(6)?)?).filter(|material| !material.is_empty());
        Ok(layer.take())
    })?;
    Ok(value.take())
}
fn restore(database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> Result<CadSnapshot, ValueError> {
    validate_sqlite_database_schema_controlled(database, <CadSnapshot as pack::snapshot::ArtifactSqliteSnapshot>::SQLITE_SCHEMA, SqliteSnapshotPhase::ReconstructSnapshot, control)?;
    control.check_database(database, SqliteSnapshotPhase::ReconstructSnapshot)?;
    control.allocation_stage(SqliteSnapshotPhase::ReconstructSnapshot, |remaining, callback,allocation|{
        let mut progress = |event: semio_framework_value_native_owned::native_decoding::NativeDecodeProgress| callback(event.completed, event.total);
        let mut native=allocation.decode(remaining,&mut progress);
        let result = reconstruct(database, &mut native);
        (result, native.owned_bytes())
    })?
}
fn native_list(value: Option<&semio_framework_dsl_record::FieldValue>) -> Result<&[semio_framework_dsl_record::FieldValue],ValueError> {
    match value { None | Some(semio_framework_dsl_record::FieldValue::Absent) => Ok(&[]), Some(semio_framework_dsl_record::FieldValue::List(value)) => Ok(value), _ => Err(invalid("CAD requires an ordered native collection")) }
}
fn native_rows(record: &semio_framework_dsl_record::RecordValue, native: &mut NativeDecodeControl<'_>, maximum: usize) -> Result<(),ValueError> {
    let mut count = 1usize;
    let mut add = |size: usize| {
        count = count.checked_add(size).filter(|count| *count <= maximum).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "CAD native semantic rows exceed caller limit"))?;
        Ok::<(),ValueError>(())
    };
    for id in [2, 3, 4, 5] { if !matches!(record.fields.get(&id), None | Some(semio_framework_dsl_record::FieldValue::Absent)) { add(1)?; } }
    add(native_list(record.fields.get(&6))?.len())?;
    add(native_list(record.fields.get(&7))?.len())?;
    add(native_list(record.fields.get(&9))?.len())?;
    for id in [10, 11, 12] { add(native_list(record.fields.get(&id))?.len())?; }
    let groups = match record.fields.get(&8) { None | Some(semio_framework_dsl_record::FieldValue::Absent) => &[][..], Some(semio_framework_dsl_record::FieldValue::Map(groups)) => groups.as_slice(), _ => return Err(invalid("CAD requires its literal native reference map")) };
    add(groups.len())?;
    native.scoped_stage(|native| {
        native.begin_stage(groups.len())?;
        for (_, value) in groups { add(native_list(Some(value))?.len())?; native.step()?; }
        native.checkpoint()
    })
}
fn validate_owned(value: &CadSnapshot, mut checkpoint: impl FnMut() -> Result<(), ValueError>) -> Result<(), ValueError> {
    checkpoint()?;
    for (_, child) in slots(value) { if let Some(child) = child { validate_child(child, "model")?; } }
    for child in &value.drawings { checkpoint()?; validate_child(child, "drawing")?; }
    for child in &value.breps { checkpoint()?; validate_child(child, "brep")?; }
    checkpoint()
}
impl ArtifactSqliteSnapshotHost for CadSnapshot {
    
    fn retire_sqlite_snapshot(self) { close(self); }

    
    
    fn decode_sqlite_snapshot_native(payload: &store::io_schema::IoPayload, control: &mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {
        if let Err(error)=control.check_rows(1){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}
        let maximum = control.limits().max_rows;
        store::decode_sqlite_snapshot_record_receiving(payload, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), &mut |record,snapshot_output,owner,sql| store::native_snapshot_turn(|work|{
            let value=work.measured(owner.native(),|native|{
                native_rows(record, native, maximum)?;
                let mut value = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(Self::__dsl_from_record_controlled(record, native)?, close::<Self>);
                validate_owned(value.as_mut(), || native.scoped_stage(|native| { native.begin_stage(1)?; native.step() }))?;
                Ok::<_,ValueError>(value.take())
            })?;
            let mut value=semio_framework_dsl_record::__rt::DecodedFieldOwner::new(value,close::<Self>);
            semantic(value.as_mut(),sql,SqliteSnapshotPhase::DecodeNative)?;
            *snapshot_output=Some(value.take());Ok(())
        }), control,native_control,output)
    }
    fn encode_sqlite_snapshot_native(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {if let Err(error)=(||->Result<(),semio_framework_value::ValueError>{
        control.checkpoint(SqliteSnapshotPhase::EncodeNative, 0, 0)?;
        forecast(self, |count| control.check_rows(count))?;
        validate_owned(self, || control.checkpoint(SqliteSnapshotPhase::EncodeNative, 0, 0))?;
        semantic(self,control,SqliteSnapshotPhase::EncodeNative)?;Ok(())})(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}store::encode_sqlite_snapshot_record_native(encoding, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), &mut |native| self.__dsl_to_record_controlled(native), control,native_owner,output)}
}
impl pack::snapshot::ArtifactSqliteSnapshot for CadSnapshot {
const SQLITE_SCHEMA: &'static str = include_str!("🗄️.sql");
fn to_sqlite_database(&self, control: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> { project(self, control) }
fn from_sqlite_database(database: &SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> Result<Self, ValueError> { restore(database, control) }
}
semio_framework_value::artifact_retire_struct!(CadNode { id, label, kind });
semio_framework_value::artifact_retire_struct!(CadAnnotationAnchor { object_id, fraction, point });
semio_framework_value::artifact_retire_struct!(CadAnnotation { id, model_definition_id, kind, anchors, offset, axis, text, layer });
semio_framework_value::artifact_retire_struct!(CadConstructionPlane { id, label, origin, x_axis, y_axis, layer });
semio_framework_value::artifact_retire_struct!(crate::snapshot::CadLayer { id, name, color, material, hidden, locked });
semio_framework_value::artifact_retire_struct!(CadSnapshot { schema, id, shape_model, building_model, energy_model, structure_classic_model, drawings, breps, references_by_model_definition_id, nodes, annotations, construction_planes, layers });
semio_framework_value::artifact_retire_struct!(crate::CadArtifact { schema, id, shape_model, building_model, energy_model, structure_classic_model, drawings, breps, references_by_model_definition_id, nodes, annotations, construction_planes, layers });




#[path="🚦️frontiers/🦀️.rs"]
pub(crate) mod frontiers;
