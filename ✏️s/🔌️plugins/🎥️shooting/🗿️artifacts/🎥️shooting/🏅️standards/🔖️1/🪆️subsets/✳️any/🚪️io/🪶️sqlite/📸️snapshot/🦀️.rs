//! 🎥️ Handwritten scene, geometry, ordered collections and optional literal emblem ownership.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use crate::standards::v1::subsets::any::schema::snapshot::ShootingSnapshot;
use crate::{ShootingAsset,ShootingCamera,ShootingSavedCamera,ShootingSceneLighting,ShootingSun,ShootingAmbient,ShootingShadow,ShootingMaterial,ShootingShot,ShootingDrawing,ShootingLayerMapping,ShootingSection,ShootingShotSource,ShootingEmblemChild};
use std::collections::BTreeSet;
use store::{os_store::serialization::ArtifactSqliteSnapshotHost,sqlite_snapshot::{SqliteDatabase,SqliteRow,SqliteValue,SqliteSnapshotControl,SqliteSnapshotPhase,SnapshotEncoding,validate_sqlite_database_schema,artifact::{RowWriter,Cell,NativeEncodingBound,FloatColumn,read_binary64,ieee754_is_null}}};
use semio_framework_value::{ValueError,ValueRefusalKind};
fn invalid(message:impl Into<String>)->ValueError{ValueError::new(ValueRefusalKind::InvalidValue,message)}

const SCENE:&[FloatColumn]=&[FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(8),FloatColumn::Binary64(11),FloatColumn::Binary64(12),FloatColumn::Binary64(14),FloatColumn::Binary64(15),FloatColumn::Binary64(17)];
const ASSET:&[FloatColumn]=&[FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(9),FloatColumn::Binary64(10),FloatColumn::Binary64(11),FloatColumn::Binary64(12),FloatColumn::Binary64(13),FloatColumn::Binary64(14),FloatColumn::Binary64(15),FloatColumn::Binary64(16)];
const CAMERA:&[FloatColumn]=&[FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(9),FloatColumn::Binary64(10),FloatColumn::Binary64(11),FloatColumn::Binary64(12),FloatColumn::Binary64(13),FloatColumn::Binary64(14),FloatColumn::Binary64(15)];
const SHOT:&[FloatColumn]=&[FloatColumn::Binary64(14),FloatColumn::Binary64(21),FloatColumn::Binary64(22),FloatColumn::Binary64(23),FloatColumn::Binary64(24),FloatColumn::Binary64(25),FloatColumn::Binary64(29),FloatColumn::Binary64(31),FloatColumn::Binary64(32)];
const SOURCE:&[FloatColumn]=&[FloatColumn::Binary64(5)];
const MAPPING:&[FloatColumn]=&[FloatColumn::Binary64(7),FloatColumn::Binary64(10)];
const SECTION:&[FloatColumn]=&[FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8)];
fn identity(row:&SqliteRow,columns:usize)->Result<(),ValueError>{if row.values.len()!=columns||row.rowid<=0||row.integer(0)?!=row.rowid||row.integer(1)?!=1{return Err(invalid("Shooting requires positive aliased entities and complete fields attached to its document"))}Ok(())}
fn workload(snapshot:&ShootingSnapshot)->Result<usize,ValueError>{2usize.checked_add(snapshot.assets.len()).and_then(|n|n.checked_add(snapshot.saved_cameras.len())).and_then(|n|n.checked_add(snapshot.shots.len())).and_then(|n|n.checked_add(usize::from(snapshot.emblem.is_some()))).and_then(|n|snapshot.shots.iter().filter_map(|shot|shot.sources.as_ref()).try_fold(n,|n,sources|n.checked_add(1)?.checked_add(sources.len()))).and_then(|n|n.checked_add(snapshot.shots.iter().filter(|shot|shot.section.is_some()).count())).and_then(|n|snapshot.shots.iter().filter_map(|shot|shot.drawing.as_ref()).try_fold(n,|n,drawing|n.checked_add(drawing.layer_mappings.len()))).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Shooting row count overflow"))}
fn ordered<'a>(rows:&'a[SqliteRow],columns:usize,native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Vec<&'a SqliteRow>,ValueError>{
 native.scoped_stage(|native|{native.begin_stage(rows.len())?;native.charge(rows.len().checked_mul(48).ok_or_else(||invalid("Shooting identity workspace overflow"))?)?;let mut ids=BTreeSet::new();let mut ordered=native.allocate_vec::<Option<&SqliteRow>>(rows.len())?;ordered.resize(rows.len(),None);
 for row in rows{native.step()?;identity(row,columns)?;let ordinal=usize::try_from(row.integer(2)?).map_err(|e|invalid(e.to_string()))?;if !ids.insert(row.rowid)||ordinal>=ordered.len()||ordered[ordinal].replace(row).is_some(){return Err(invalid("Shooting collections require unique positive entities and dense ordinals"))}}
 let mut result=native.allocate_vec::<&SqliteRow>(ordered.len())?;for row in ordered{result.push(row.ok_or_else(||invalid("Shooting collection missing ordinal"))?)}Ok(result)})
}
fn geometry<const N:usize>(row:&SqliteRow,start:usize,columns:&[FloatColumn])->Result<[f64;N],ValueError>{let mut result=[0.0;N];for(i,value)in result.iter_mut().enumerate(){*value=read_binary64(row,start+i,columns)?}Ok(result)}
fn optional_geometry<const N:usize>(row:&SqliteRow,start:usize,columns:&[FloatColumn])->Result<Option<[f64;N]>,ValueError>{let absent=ieee754_is_null(row,start,columns)?;for i in 1..N{if ieee754_is_null(row,start+i,columns)?!=absent{return Err(invalid("Shooting optional geometry requires complete absence or presence"))}}if absent{Ok(None)}else{geometry(row,start,columns).map(Some)}}
fn flag(row:&SqliteRow,index:usize)->Result<bool,ValueError>{match row.integer(index)?{0=>Ok(false),1=>Ok(true),_=>Err(invalid("Shooting flags require zero or one"))}}
fn optional_text(row:&SqliteRow,index:usize,native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Option<String>,ValueError>{if row.values.get(index)==Some(&SqliteValue::Null){Ok(None)}else{native.copy_text(row.text(index)?).map(Some)}}
fn optional_real<const N:usize>(values:&Option<[f64;N]>,index:usize)->Cell<'static>{values.map_or(Cell::Null,|values|Cell::Real(values[index]))}
fn restore_scene(row:&SqliteRow,native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<ShootingSceneLighting,ValueError>{Ok(ShootingSceneLighting{
 background:native.copy_text(row.text(2)?)?,
 sun:ShootingSun{enabled:flag(row,3)?,azimuth:read_binary64(row,4,SCENE)?,elevation:read_binary64(row,5,SCENE)?,intensity:read_binary64(row,6,SCENE)?,color:native.copy_text(row.text(7)?)?},
 ambient:ShootingAmbient{intensity:read_binary64(row,8,SCENE)?,color:native.copy_text(row.text(9)?)?},
 shadow:ShootingShadow{enabled:flag(row,10)?,opacity:read_binary64(row,11,SCENE)?,softness:read_binary64(row,12,SCENE)?},
 material:ShootingMaterial{color:native.copy_text(row.text(13)?)?,metalness:read_binary64(row,14,SCENE)?,roughness:read_binary64(row,15,SCENE)?,emissive:native.copy_text(row.text(16)?)?,emissive_intensity:read_binary64(row,17,SCENE)?,stroke:native.copy_text(row.text(18)?)?}
})}
fn restore_sources(owners: &[SqliteRow], rows: &[SqliteRow], shot: i64, native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Option<Vec<ShootingShotSource>>, ValueError> {
    let Some(owner) = owners.iter().find(|row| row.integer(2).ok() == Some(shot)) else { return Ok(None) };
    native.step()?;
    let count = rows.iter().filter(|row| row.integer(2).ok() == Some(owner.rowid)).count();
    let mut ordered = native.allocate_vec::<Option<&SqliteRow>>(count)?;
    ordered.resize(count, None);
    for row in rows.iter().filter(|row| row.integer(2).ok() == Some(owner.rowid)) {
        native.step()?;
        let ordinal = usize::try_from(row.integer(3)?).map_err(|error| invalid(error.to_string()))?;
        if ordinal >= count || ordered[ordinal].replace(row).is_some() { return Err(invalid("Shooting sources require dense unique ordinals")); }
    }
    let mut sources = native.allocate_vec::<ShootingShotSource>(count)?;
    for row in ordered {
        let row = row.ok_or_else(|| invalid("Shooting source missing ordinal"))?;
        sources.push(ShootingShotSource { asset_id: native.copy_text(row.text(4)?)?, opacity: if ieee754_is_null(row, 5, SOURCE)? { None } else { Some(read_binary64(row, 5, SOURCE)?) }, role: optional_text(row, 6, native)? });
    }
    if !crate::shooting_sources_valid(&sources) { return Err(invalid("Shooting sources require distinct asset IDs and valid opacity")); }
    Ok(Some(sources))
}
fn restore_layer_mapping(row: &SqliteRow, native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<ShootingLayerMapping, ValueError> {
    Ok(ShootingLayerMapping {
        source: native.copy_text(row.text(4)?)?,
        target: optional_text(row, 5, native)?,
        color: optional_text(row, 6, native)?,
        width: if ieee754_is_null(row, 7, MAPPING)? { None } else { Some(read_binary64(row, 7, MAPPING)?) },
        fill_color: optional_text(row, 8, native)?,
        visible: flag(row, 9)?,
        opacity: if ieee754_is_null(row, 10, MAPPING)? { None } else { Some(read_binary64(row, 10, MAPPING)?) },
    })
}
/// 🗂️ Restores one shot's mappings from its rows, which carry unique entity identities and dense ordinals.
fn restore_layer_mappings(rows: &[SqliteRow], shot: i64, native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Vec<ShootingLayerMapping>, ValueError> {
    let count = rows.iter().try_fold(0usize, |count, row| Ok::<_, ValueError>(count + usize::from(row.integer(2)? == shot)))?;
    let mut ordered = native.allocate_vec::<Option<&SqliteRow>>(count)?;
    ordered.resize(count, None);
    for row in rows {
        if row.integer(2)? != shot {
            continue;
        }
        native.step()?;
        let ordinal = usize::try_from(row.integer(3)?).map_err(|e| invalid(e.to_string()))?;
        if ordinal >= count || ordered[ordinal].replace(row).is_some() {
            return Err(invalid("Shooting layer mappings require dense unique ordinals"));
        }
    }
    let mut mappings = native.allocate_vec::<ShootingLayerMapping>(count)?;
    for row in ordered {
        mappings.push(restore_layer_mapping(row.ok_or_else(|| invalid("Shooting layer mapping missing ordinal"))?, native)?);
    }
    Ok(mappings)
}
fn restore_drawing(row: &SqliteRow, mapping_rows: &[SqliteRow], native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Option<ShootingDrawing>, ValueError> {
    if row.values[11..30].iter().chain(&row.values[33..47]).all(|value| *value == SqliteValue::Null) {
        if mapping_rows.iter().try_fold(false, |found, mapping| Ok::<_, ValueError>(found || mapping.integer(2)? == row.rowid))? {
            return Err(invalid("Shooting layer mappings require drawing settings"));
        }
        return Ok(None);
    }
    let drawing = ShootingDrawing {
        background: flag(row, 11)?,
        fill: flag(row, 12)?,
        fill_color: optional_text(row, 13, native)?,
        fill_opacity: read_binary64(row, 14, SHOT)?,
        visible_lines: flag(row, 15)?,
        hidden_lines: flag(row, 16)?,
        outline_lines: flag(row, 17)?,
        visible_color: native.copy_text(row.text(18)?)?,
        hidden_color: native.copy_text(row.text(19)?)?,
        outline_color: native.copy_text(row.text(20)?)?,
        visible_width: read_binary64(row, 21, SHOT)?,
        hidden_width: read_binary64(row, 22, SHOT)?,
        outline_width: read_binary64(row, 23, SHOT)?,
        section_width: if ieee754_is_null(row, 29, SHOT)? { None } else { Some(read_binary64(row, 29, SHOT)?) },
        line_easing: read_binary64(row, 24, SHOT)?,
        crease_angle: read_binary64(row, 25, SHOT)?,
        intersection_lines: flag(row, 26)?,
        fill_style: native.copy_text(row.text(27)?)?,
        fill_tones: u32::try_from(row.integer(28)?).map_err(|e| invalid(e.to_string()))?,
        layer_mappings: restore_layer_mappings(mapping_rows, row.rowid, native)?,
    };
    if !drawing.is_valid() {
        return Err(invalid("Shooting requires valid drawing settings"));
    }
    Ok(Some(drawing))
}
fn drawing_cells(drawing: Option<&ShootingDrawing>) -> Result<[Cell<'_>; 19], ValueError> {
    let Some(drawing) = drawing else {
        return Ok([const { Cell::Null }; 19]);
    };
    if !drawing.is_valid() {
        return Err(invalid("Shooting requires valid drawing settings"));
    }
    Ok([
        Cell::Integer(i64::from(drawing.background)), Cell::Integer(i64::from(drawing.fill)),
        drawing.fill_color.as_deref().map_or(Cell::Null, Cell::Text), Cell::Real(drawing.fill_opacity),
        Cell::Integer(i64::from(drawing.visible_lines)), Cell::Integer(i64::from(drawing.hidden_lines)),
        Cell::Integer(i64::from(drawing.outline_lines)),
        Cell::Text(&drawing.visible_color), Cell::Text(&drawing.hidden_color), Cell::Text(&drawing.outline_color),
        Cell::Real(drawing.visible_width), Cell::Real(drawing.hidden_width), Cell::Real(drawing.outline_width), Cell::Real(drawing.line_easing),
        Cell::Real(drawing.crease_angle), Cell::Integer(i64::from(drawing.intersection_lines)),
        Cell::Text(&drawing.fill_style), Cell::Integer(i64::from(drawing.fill_tones)),
        drawing.section_width.map_or(Cell::Null, Cell::Real),
    ])
}
/// 📏️ Restores one shot's optional sheet resolution and drawing scale.
fn restore_sheet(row: &SqliteRow) -> Result<(Option<f64>, Option<f64>), ValueError> {
    let resolution = if ieee754_is_null(row, 31, SHOT)? { None } else { Some(read_binary64(row, 31, SHOT)?) };
    let scale = if ieee754_is_null(row, 32, SHOT)? { None } else { Some(read_binary64(row, 32, SHOT)?) };
    if !ShootingShot::is_sheet_valid(resolution, scale) {
        return Err(invalid("Shooting requires a valid resolution and drawing scale"));
    }
    Ok((resolution, scale))
}
/// ✂️ Restores one shot's optional cut plane from its single row.
fn restore_section(rows: &[SqliteRow], shot: i64, native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Option<ShootingSection>, ValueError> {
    let mut found = None;
    for row in rows {
        if row.integer(2)? != shot {
            continue;
        }
        native.step()?;
        let section = ShootingSection { origin: geometry(row, 3, SECTION)?, normal: geometry(row, 6, SECTION)?, hatch: native.copy_text(row.text(9)?)?, fill: optional_text(row, 10, native)? };
        if !section.is_valid() || found.replace(section).is_some() {
            return Err(invalid("Shooting requires at most one valid section per shot"));
        }
    }
    Ok(found)
}
fn restore_emblem(row:&SqliteRow,native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<ShootingEmblemChild,ValueError>{native.scoped_stage(|native|{native.begin_stage(5)?;let child_id=native.copy_text(row.text(2)?)?;native.step()?;let artifact_id=native.copy_text(row.text(3)?)?;native.step()?;let artifact_kind=native.copy_text(row.text(4)?)?;native.step()?;let standard=native.copy_text(row.text(5)?)?;native.step()?;let subset=native.copy_text(row.text(6)?)?;native.step()?;Ok(store::os_store::artifact_child::ArtifactChild::new(child_id,semio_framework_artifact_reference::ArtifactRef{artifact_id,dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind,standard,subset}}))})}
impl ArtifactSqliteSnapshotHost for ShootingSnapshot{
 
 fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {if let Err(error)=(||->Result<(),semio_framework_value::ValueError>{
  self.admit_sqlite_values(control,SqliteSnapshotPhase::EncodeNative)?;Ok(())})(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}store::encode_sqlite_snapshot_record_native(encoding,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(), &mut |native|self.__dsl_to_record_controlled(native),control,native_owner,output)}
 fn decode_sqlite_snapshot_native(payload:&store::io_schema::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_control:&mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {
  if let Err(error)=control.check_rows(2){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}
  let maximum=control.limits().max_rows;
  store::decode_sqlite_snapshot_record_receiving(payload,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(),&mut |record,snapshot_output,owner,sql|store::native_snapshot_turn(|work|{
   let value=work.measured(owner.native(),|native|{
    let mut count=2usize;for index in[1,2,4]{let n=match record.get(index){Some(semio_framework_dsl_record::FieldValue::List(values))=>values.len(),None|Some(semio_framework_dsl_record::FieldValue::Absent)=>0,_=>return Err(invalid("Shooting collections require literal lists"))};count=count.checked_add(n).ok_or_else(||invalid("Shooting row count overflow"))?}
    if !matches!(record.get(7),None|Some(semio_framework_dsl_record::FieldValue::Absent)){count=count.checked_add(1).ok_or_else(||invalid("Shooting row count overflow"))?}
    if count>maximum{return Err(invalid("Shooting native snapshot exceeds row limit"))}Self::__dsl_from_record_controlled(record,native)
   })?;
   value.admit_sqlite_values(sql,SqliteSnapshotPhase::DecodeNative)?;*snapshot_output=Some(value);Ok(())
  }),control,native_control,output)
 }
 fn preflight_sqlite_snapshot_encoding(&self,_:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{
  control.check_rows(workload(self)?)?;let mut bound=NativeEncodingBound::new(control)?;bound.add(8192)?;for text in[&self.schema,&self.active_shot_id,&self.active_asset_id,&self.scene.background,&self.scene.sun.color,&self.scene.ambient.color,&self.scene.material.color,&self.scene.material.emissive,&self.scene.material.stroke]{bound.repeated(text.len(),24)?}
  for asset in &self.assets{bound.add(2048)?;for text in[&asset.id,&asset.name,&asset.url,&asset.format]{bound.repeated(text.len(),24)?}}
  for camera in &self.saved_cameras{bound.add(2048)?;for text in[&camera.id,&camera.label]{bound.repeated(text.len(),24)?}if let Some(text)=&camera.camera.projection{bound.repeated(text.len(),24)?}}
  for shot in &self.shots{bound.add(1024)?;for text in[&shot.id,&shot.label,&shot.format,&shot.shape]{bound.repeated(text.len(),24)?}for text in[shot.background.as_ref(),shot.camera_id.as_ref()].into_iter().flatten(){bound.repeated(text.len(),24)?}if let Some(drawing)=&shot.drawing{bound.add(1024)?;for text in [&drawing.visible_color,&drawing.hidden_color,&drawing.outline_color,&drawing.fill_style].into_iter().chain(drawing.fill_color.iter()){bound.repeated(text.len(),24)?}for mapping in &drawing.layer_mappings{bound.add(1024)?;for text in [Some(&mapping.source),mapping.target.as_ref(),mapping.color.as_ref(),mapping.fill_color.as_ref()].into_iter().flatten(){bound.repeated(text.len(),24)?}}}if let Some(sources)=&shot.sources{bound.add(1024)?;for source in sources{bound.add(1024)?;bound.repeated(source.asset_id.len(),24)?;if let Some(role)=&source.role{bound.repeated(role.len(),24)?}}}if let Some(section)=&shot.section{bound.add(1024)?;for text in [Some(&section.hatch),section.fill.as_ref()].into_iter().flatten(){bound.repeated(text.len(),24)?}}}
  if let Some(child)=&self.emblem{let target=&child.target;for text in[&child.child_id,&target.artifact_id,&target.dialect.artifact_kind,&target.dialect.standard,&target.dialect.subset]{bound.repeated(text.len(),24)?}}
  bound.finish()
 }
 
 
}
impl pack::snapshot::ArtifactSqliteSnapshot for ShootingSnapshot {
const SQLITE_SCHEMA:&'static str=include_str!("🗄️.sql");
fn to_sqlite_database(&self,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{let mut out=RowWriter::new(Self::SQLITE_SCHEMA,control)?;self.write_sqlite_rows(&mut out)?;out.finish()}
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError>{
  validate_sqlite_database_schema(database,Self::SQLITE_SCHEMA,control.limits()).map_err(|e|invalid(e.to_string()))?;control.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;
  let documents=&database.table("shooting_document")?.rows;let scenes=&database.table("shooting_scene")?.rows;let asset_rows=&database.table("shooting_asset")?.rows;let camera_rows=&database.table("shooting_saved_camera")?.rows;let shot_rows=&database.table("shooting_shot")?.rows;let children=&database.table("shooting_emblem")?.rows;let mapping_rows=&database.table("shooting_layer_mapping")?.rows;let section_rows=&database.table("shooting_section")?.rows;let source_owners=&database.table("shooting_shot_sources")?.rows;let source_rows=&database.table("shooting_shot_source")?.rows;
  if documents.len()!=1||documents[0].rowid!=1||documents[0].values.len()!=4||documents[0].integer(0)?!=1||scenes.len()!=1||scenes[0].rowid!=1||children.len()>1{return Err(invalid("Shooting requires one document and scene and at most one emblem"))}identity(&scenes[0],37)?;for child in children{identity(child,7)?;}
  let mut mapping_ids=BTreeSet::new();for row in mapping_rows{identity(row,15)?;let shot=row.integer(2)?;if !mapping_ids.insert(row.rowid)||!shot_rows.iter().any(|owner|owner.rowid==shot){return Err(invalid("Shooting layer mappings require unique entities owned by a shot"))}}
  let mut section_ids=BTreeSet::new();for row in section_rows{identity(row,23)?;let shot=row.integer(2)?;if !section_ids.insert(row.rowid)||!shot_rows.iter().any(|owner|owner.rowid==shot){return Err(invalid("Shooting sections require unique entities owned by a shot"))}}
  let mut owners=BTreeSet::new();let mut owner_shots=BTreeSet::new();for row in source_owners{identity(row,3)?;let shot=row.integer(2)?;if !owners.insert(row.rowid)||!owner_shots.insert(shot)||!shot_rows.iter().any(|owner|owner.rowid==shot){return Err(invalid("Shooting selections require unique owning shots"))}}
  let mut source_ids=BTreeSet::new();for row in source_rows{identity(row,9)?;if !source_ids.insert(row.rowid)||!owners.contains(&row.integer(2)?){return Err(invalid("Shooting sources require an owning selection"))}}
  let count=asset_rows.len().checked_add(camera_rows.len()).and_then(|n|n.checked_add(shot_rows.len())).and_then(|n|n.checked_add(children.len())).and_then(|n|n.checked_add(mapping_rows.len())).and_then(|n|n.checked_add(section_rows.len())).and_then(|n|n.checked_add(source_owners.len())).and_then(|n|n.checked_add(source_rows.len())).and_then(|n|n.checked_add(2)).ok_or_else(||invalid("Shooting reconstruction workload overflow"))?;
  let maximum=control.limits().max_value_bytes;let mut progress=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,event.completed,event.total).is_ok();let mut native=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut progress);
  let asset_rows=ordered(asset_rows,37,&mut native)?;let camera_rows=ordered(camera_rows,39,&mut native)?;let shot_rows=ordered(shot_rows,51,&mut native)?;native.begin_stage(count)?;native.charge(size_of::<Self>())?;
  let document=&documents[0];let schema=native.copy_text(document.text(1)?)?;let active_shot_id=native.copy_text(document.text(2)?)?;let active_asset_id=native.copy_text(document.text(3)?)?;native.step()?;let scene=restore_scene(&scenes[0],&mut native)?;native.step()?;
  let mut assets=native.allocate_vec::<ShootingAsset>(asset_rows.len())?;for row in asset_rows{native.step()?;assets.push(ShootingAsset{id:native.copy_text(row.text(3)?)?,name:native.copy_text(row.text(4)?)?,url:native.copy_text(row.text(5)?)?,format:native.copy_text(row.text(6)?)?,origin:geometry(row,7,ASSET)?,orientation:optional_geometry(row,10,ASSET)?,scale:optional_geometry(row,14,ASSET)?});}
  let mut saved_cameras=native.allocate_vec::<ShootingSavedCamera>(camera_rows.len())?;for row in camera_rows{native.step()?;saved_cameras.push(ShootingSavedCamera{id:native.copy_text(row.text(3)?)?,label:native.copy_text(row.text(4)?)?,camera:ShootingCamera{position:geometry(row,5,CAMERA)?,target:geometry(row,8,CAMERA)?,zoom:read_binary64(row,11,CAMERA)?,fov:read_binary64(row,12,CAMERA)?,up:optional_geometry(row,13,CAMERA)?,projection:optional_text(row,16,&mut native)?}});}
  let mut shots=native.allocate_vec::<ShootingShot>(shot_rows.len())?;for row in shot_rows{native.step()?;let (resolution,scale)=restore_sheet(row)?;shots.push(ShootingShot{id:native.copy_text(row.text(3)?)?,label:native.copy_text(row.text(4)?)?,width:u32::try_from(row.integer(5)?).map_err(|e|invalid(e.to_string()))?,height:u32::try_from(row.integer(6)?).map_err(|e|invalid(e.to_string()))?,format:native.copy_text(row.text(7)?)?,shape:native.copy_text(row.text(8)?)?,background:optional_text(row,9,&mut native)?,camera_id:optional_text(row,10,&mut native)?,drawing:restore_drawing(row,mapping_rows,&mut native)?,auto_fit:if row.values[30]==SqliteValue::Null{None}else{Some(flag(row,30)?)},resolution,scale,sources:restore_sources(source_owners,source_rows,row.rowid,&mut native)?,section:restore_section(section_rows,row.rowid,&mut native)?});}
  let emblem=children.first().map(|row|restore_emblem(row,&mut native)).transpose()?;if emblem.is_some(){native.step()?}native.checkpoint()?;let snapshot=Self{schema,assets,saved_cameras,scene,shots,active_shot_id,active_asset_id,emblem};if !snapshot.sources_are_valid(){return Err(invalid("Shooting source selections must resolve to document assets"))}Ok(snapshot)
 }
}

impl ShootingSnapshot{
 fn write_sqlite_rows(&self,out:&mut RowWriter<'_,'_>)->Result<(),ValueError>{
  if !self.sources_are_valid(){return Err(invalid("Shooting source selections must resolve to document assets"))}
  out.check_rows(workload(self)?)?;
  out.insert_key("shooting_document",1,&[Cell::Text(&self.schema),Cell::Text(&self.active_shot_id),Cell::Text(&self.active_asset_id)])?;
  let s=&self.scene;out.insert_key_float("shooting_scene",1,&[Cell::Integer(1),Cell::Text(&s.background),Cell::Integer(i64::from(s.sun.enabled)),Cell::Real(s.sun.azimuth),Cell::Real(s.sun.elevation),Cell::Real(s.sun.intensity),Cell::Text(&s.sun.color),Cell::Real(s.ambient.intensity),Cell::Text(&s.ambient.color),Cell::Integer(i64::from(s.shadow.enabled)),Cell::Real(s.shadow.opacity),Cell::Real(s.shadow.softness),Cell::Text(&s.material.color),Cell::Real(s.material.metalness),Cell::Real(s.material.roughness),Cell::Text(&s.material.emissive),Cell::Real(s.material.emissive_intensity),Cell::Text(&s.material.stroke)],SCENE)?;
  for(ordinal,a)in self.assets.iter().enumerate(){out.insert_float("shooting_asset",&[Cell::Integer(1),Cell::Integer(i64::try_from(ordinal).map_err(|e|invalid(e.to_string()))?),Cell::Text(&a.id),Cell::Text(&a.name),Cell::Text(&a.url),Cell::Text(&a.format),Cell::Real(a.origin[0]),Cell::Real(a.origin[1]),Cell::Real(a.origin[2]),optional_real(&a.orientation,0),optional_real(&a.orientation,1),optional_real(&a.orientation,2),optional_real(&a.orientation,3),optional_real(&a.scale,0),optional_real(&a.scale,1),optional_real(&a.scale,2)],ASSET)?;}
  for(ordinal,camera)in self.saved_cameras.iter().enumerate(){let c=&camera.camera;out.insert_float("shooting_saved_camera",&[Cell::Integer(1),Cell::Integer(i64::try_from(ordinal).map_err(|e|invalid(e.to_string()))?),Cell::Text(&camera.id),Cell::Text(&camera.label),Cell::Real(c.position[0]),Cell::Real(c.position[1]),Cell::Real(c.position[2]),Cell::Real(c.target[0]),Cell::Real(c.target[1]),Cell::Real(c.target[2]),Cell::Real(c.zoom),Cell::Real(c.fov),optional_real(&c.up,0),optional_real(&c.up,1),optional_real(&c.up,2),c.projection.as_deref().map_or(Cell::Null,Cell::Text)],CAMERA)?;}
  for(ordinal,s)in self.shots.iter().enumerate(){if !ShootingShot::is_sheet_valid(s.resolution,s.scale){return Err(invalid("Shooting requires a valid resolution and drawing scale"))}let [background,fill,fill_color,fill_opacity,visible_lines,hidden_lines,outline_lines,visible_color,hidden_color,outline_color,visible_width,hidden_width,outline_width,line_easing,crease_angle,intersection_lines,fill_style,fill_tones,section_width]=drawing_cells(s.drawing.as_ref())?;let shot=out.insert_float("shooting_shot",&[Cell::Integer(1),Cell::Integer(i64::try_from(ordinal).map_err(|e|invalid(e.to_string()))?),Cell::Text(&s.id),Cell::Text(&s.label),Cell::Integer(i64::from(s.width)),Cell::Integer(i64::from(s.height)),Cell::Text(&s.format),Cell::Text(&s.shape),s.background.as_deref().map_or(Cell::Null,Cell::Text),s.camera_id.as_deref().map_or(Cell::Null,Cell::Text),background,fill,fill_color,fill_opacity,visible_lines,hidden_lines,outline_lines,visible_color,hidden_color,outline_color,visible_width,hidden_width,outline_width,line_easing,crease_angle,intersection_lines,fill_style,fill_tones,section_width,s.auto_fit.map_or(Cell::Null,|value|Cell::Integer(i64::from(value))),s.resolution.map_or(Cell::Null,Cell::Real),s.scale.map_or(Cell::Null,Cell::Real)],SHOT)?;
   for(ordinal,m)in s.drawing.iter().flat_map(|drawing|&drawing.layer_mappings).enumerate(){out.insert_float("shooting_layer_mapping",&[Cell::Integer(1),Cell::Integer(shot),Cell::Integer(i64::try_from(ordinal).map_err(|e|invalid(e.to_string()))?),Cell::Text(&m.source),m.target.as_deref().map_or(Cell::Null,Cell::Text),m.color.as_deref().map_or(Cell::Null,Cell::Text),m.width.map_or(Cell::Null,Cell::Real),m.fill_color.as_deref().map_or(Cell::Null,Cell::Text),Cell::Integer(i64::from(m.visible)),m.opacity.map_or(Cell::Null,Cell::Real)],MAPPING)?;}
   if let Some(sources)=&s.sources{if !crate::shooting_sources_valid(sources){return Err(invalid("Shooting sources require distinct asset IDs and valid opacity"))}let owner=out.insert("shooting_shot_sources",&[Cell::Integer(1),Cell::Integer(shot)])?;for(ordinal,source)in sources.iter().enumerate(){out.insert_float("shooting_shot_source",&[Cell::Integer(1),Cell::Integer(owner),Cell::Integer(i64::try_from(ordinal).map_err(|e|invalid(e.to_string()))?),Cell::Text(&source.asset_id),source.opacity.map_or(Cell::Null,Cell::Real),source.role.as_deref().map_or(Cell::Null,Cell::Text)],SOURCE)?;}}
   if let Some(c)=&s.section{if !c.is_valid(){return Err(invalid("Shooting requires at most one valid section per shot"))}out.insert_float("shooting_section",&[Cell::Integer(1),Cell::Integer(shot),Cell::Real(c.origin[0]),Cell::Real(c.origin[1]),Cell::Real(c.origin[2]),Cell::Real(c.normal[0]),Cell::Real(c.normal[1]),Cell::Real(c.normal[2]),Cell::Text(&c.hatch),c.fill.as_deref().map_or(Cell::Null,Cell::Text)],SECTION)?;}}
  if let Some(c)=&self.emblem{let t=&c.target;out.insert("shooting_emblem",&[Cell::Integer(1),Cell::Text(&c.child_id),Cell::Text(&t.artifact_id),Cell::Text(&t.dialect.artifact_kind),Cell::Text(&t.dialect.standard),Cell::Text(&t.dialect.subset)])?;}Ok(())
 }
 fn admit_sqlite_values(&self,control:&mut SqliteSnapshotControl<'_>,phase:SqliteSnapshotPhase)->Result<(),ValueError>{let mut out=RowWriter::borrowed(control,phase)?;self.write_sqlite_rows(&mut out)?;out.finish_borrowed()}
}

