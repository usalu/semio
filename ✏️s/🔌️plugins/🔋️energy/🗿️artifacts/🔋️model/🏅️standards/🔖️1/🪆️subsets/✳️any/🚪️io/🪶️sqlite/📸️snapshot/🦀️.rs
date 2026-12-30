//! 🔋️ Handcrafted Energy model entities and ordered structural ownership.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use crate::reference::EnergyModelSnapshot;
use crate::model::*;
use crate::schedule::ScheduleId;
use store::sqlite_snapshot::{SqliteDatabase,SqliteSnapshotControl,SqliteSnapshotPhase,validate_sqlite_database_schema,artifact::{Cell,FloatColumn,FloatRow,RowWriter,reconstruct_text}};
use std::collections::BTreeMap;
use semio_framework_value::ValueError;
fn invalid(message:impl Into<String>)->ValueError{ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,message)}
#[path="🏘️envelope/🦀️.rs"]mod envelope;
#[path="⚙️systems/🦀️.rs"]mod systems;
#[path="🗓️schedules/🦀️.rs"]mod schedules;
use semio_s_artifact_energy_model_snapshot_sqlite_admission as semantic_cells;
pub const SCHEMA:&str=include_str!("🗄️.sql");
impl store::os_store::serialization::ArtifactSqliteSnapshotHost for EnergyModelSnapshot{
 
 fn preflight_sqlite_snapshot_encoding(&self,_encoding:store::sqlite_snapshot::SnapshotEncoding,c:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{admit(self,c)}
 fn decode_sqlite_snapshot_native(payload:&store::io_schema::IoPayload,c:&mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {native::decode(payload,c,native_control,output)}
 fn encode_sqlite_snapshot_native(&self,encoding:store::sqlite_snapshot::SnapshotEncoding,c:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {native::encode(self,encoding,c,native_owner,output)}
 
 
 fn validate_sqlite_snapshot_subset(&self,dialect:&semio_framework_artifact_reference::ArtifactDialect,_database:&SqliteDatabase,c:&mut SqliteSnapshotControl<'_>)->store::io_schema::IoResult<()>{c.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,0,1).map_err(store::io_schema::IoError::from_value_error)?;if dialect.artifact_kind!="s.energy.model"||dialect.standard!="1"||dialect.subset!="*"{return Err(store::io_schema::IoError::from_value_error(invalid("Energy snapshot dialect differs")))}c.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,1,1).map_err(store::io_schema::IoError::from_value_error)?;Ok(store::io_schema::IoOutcome::clean(()))}
}
impl pack::snapshot::ArtifactSqliteSnapshot for EnergyModelSnapshot {
const SQLITE_SCHEMA:&'static str=SCHEMA;
fn to_sqlite_database(&self,c:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{project(self,c)}
fn from_sqlite_database(database:&SqliteDatabase,c:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError>{reconstruct(database,c)}
}
const DOCUMENT:&[FloatColumn]=&[FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(9)];
const MONTH:&[FloatColumn]=&[FloatColumn::Binary64(3),FloatColumn::Binary64(4)];
const VERTEX:&[FloatColumn]=&[FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5)];
fn i(v:u32)->Cell<'static>{Cell::Integer(i64::from(v))}
fn b(v:bool)->Cell<'static>{Cell::Integer(i64::from(v))}
fn optional_id(v:Option<EntityId>)->Cell<'static>{v.map_or(Cell::Null,|v|i(v.0))}
fn optional_schedule(v:Option<ScheduleId>)->Cell<'static>{v.map_or(Cell::Null,|v|i(v.0))}
fn ordinal(n:usize)->Result<Cell<'static>,ValueError>{Ok(Cell::Integer(i64::try_from(n).map_err(|_|invalid("Energy ordinal exceeds signed64"))?))}
fn emit(p:&mut RowWriter<'_,'_>,table:&str,n:usize,fields:&[Cell<'_>],floats:&[FloatColumn])->Result<i64,ValueError>{let mut cells=p.allocate_frontier::<Cell<'_>>(fields.len().checked_add(2).ok_or_else(||invalid("Energy row cell extent overflow"))?)?;cells.push(Cell::Integer(1));cells.push(ordinal(n)?);cells.extend_from_slice(fields);p.insert_float(table,&cells,floats)}
fn edge(p:&mut RowWriter<'_,'_>,table:&str,parent:i64,n:usize,fields:&[Cell<'_>],floats:&[FloatColumn])->Result<i64,ValueError>{let mut cells=p.allocate_frontier::<Cell<'_>>(fields.len().checked_add(2).ok_or_else(||invalid("Energy row cell extent overflow"))?)?;cells.push(Cell::Integer(parent));cells.push(ordinal(n)?);cells.extend_from_slice(fields);p.insert_float(table,&cells,floats)}
fn vertices(p:&mut RowWriter<'_,'_>,table:&str,parent:i64,vertices:&[[f64;3]])->Result<(),ValueError>{for(n,v)in vertices.iter().enumerate(){edge(p,table,parent,n,&[Cell::Real(v[0]),Cell::Real(v[1]),Cell::Real(v[2])],VERTEX)?;}Ok(())}
fn ids(p:&mut RowWriter<'_,'_>,table:&str,parent:i64,ids:&[EntityId])->Result<(),ValueError>{for(n,id)in ids.iter().enumerate(){edge(p,table,parent,n,&[i(id.0)],&[])?;}Ok(())}
fn literal_child<S>(p:&mut RowWriter<'_,'_>,table:&str,child:&store::os_store::artifact_child::ArtifactChild<S>)->Result<(),ValueError>{let target=&child.target;p.insert_key(table,1,&[Cell::Text(&child.child_id),Cell::Text(&target.artifact_id),Cell::Text(&target.dialect.artifact_kind),Cell::Text(&target.dialect.standard),Cell::Text(&target.dialect.subset)])}
fn literal_link(p:&mut RowWriter<'_,'_>,table:&str,link:&store::ArtifactLink)->Result<(),ValueError>{let target=&link.target;let(pin,id,hash,high,low,media)=match &link.pin{store::LinkPin::Head=>("head",Cell::Null,Cell::Null,Cell::Null,Cell::Null,Cell::Null),store::LinkPin::Checkpoint{id}=>("checkpoint",Cell::Text(id),Cell::Null,Cell::Null,Cell::Null,Cell::Null),store::LinkPin::Snapshot{blob}=>("snapshot",Cell::Null,Cell::Text(&blob.hash),i((blob.size>>32)as u32),i(blob.size as u32),Cell::Text(&blob.media_type))};p.insert_key(table,1,&[Cell::Text(&target.artifact_id),Cell::Text(&target.dialect.artifact_kind),Cell::Text(&target.dialect.standard),Cell::Text(&target.dialect.subset),Cell::Text(&link.role),Cell::Text(pin),id,hash,high,low,media])}
fn visit_rows(s:&EnergyModelSnapshot,p:&mut RowWriter<'_ ,'_>)->Result<(),ValueError>{let m=&s.model; p.insert_key_float("energy_document",1,&[Cell::Text(&s.schema),Cell::Text(&m.name),Cell::Text(&m.version),Cell::Real(m.site.latitude_deg),Cell::Real(m.site.longitude_deg),Cell::Real(m.site.elevation_m),Cell::Real(m.site.time_zone_hours),Cell::Real(m.site.north_axis_deg),Cell::Real(m.ground_temperature.deep_c),i(u32::from(m.run_period.start_month)),i(u32::from(m.run_period.start_day)),i(u32::from(m.run_period.end_month)),i(u32::from(m.run_period.end_day)),i(u32::from(m.run_period.year))],DOCUMENT)?;
 literal_child(p,"energy_structure_child",&s.structure)?;literal_child(p,"energy_zones_child",&s.zones)?;
 if let Some(link)=&s.referenced_model{literal_link(p,"energy_referenced_model_link",link)?;}if let Some(link)=&s.weather_link{literal_link(p,"energy_weather_link",link)?;}
 if let Some(weather)=&s.portable_weather{
  if !weather.is_capture_eligible(){return Err(invalid("Energy portable weather requires an exact pinned EPW link"))}
  literal_link(p,"energy_portable_weather_link",&weather.link)?;
  let mut chunk=[0u8;semio_framework_value::paged::PAGED_UTF8_CHUNK_BYTES];let mut len=0usize;let mut ordinal=0usize;
  for character in weather.source.chars(){let mut utf8=[0u8;4];let text=character.encode_utf8(&mut utf8);if len+text.len()>chunk.len(){let value=std::str::from_utf8(&chunk[..len]).map_err(|_|invalid("Energy portable weather UTF-8 differs"))?;edge(p,"energy_portable_weather_chunk",1,ordinal,&[Cell::Text(value)],&[])?;ordinal+=1;len=0;}chunk[len..len+text.len()].copy_from_slice(text.as_bytes());len+=text.len();}
  if len>0{let value=std::str::from_utf8(&chunk[..len]).map_err(|_|invalid("Energy portable weather UTF-8 differs"))?;edge(p,"energy_portable_weather_chunk",1,ordinal,&[Cell::Text(value)],&[])?;}
 }
 for n in 0..12{emit(p,"energy_ground_month",n,&[Cell::Real(m.ground_temperature.building_surface_c[n]),Cell::Real(m.ground_temperature.shallow_c[n])],MONTH)?;}
 envelope::project(m,p)?;systems::project(m,p)?;schedules::project(&m.schedules,p)?;Ok(())}
pub fn project(s:&EnergyModelSnapshot,c:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{semantic_cells::admit_extent(c.limits(),SCHEMA.len())?;let mut p=RowWriter::new(SCHEMA,c)?;visit_rows(s,&mut p)?;p.finish()}
pub(super) fn admit(s:&EnergyModelSnapshot,c:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{semantic_cells::admit_extent(c.limits(),SCHEMA.len())?;let mut p=RowWriter::borrowed(c,SqliteSnapshotPhase::ProjectSnapshot)?;visit_rows(s,&mut p)?;p.finish_borrowed()}

struct Reader<'d,'c,'p>{database:&'d SqliteDatabase,control:&'c mut SqliteSnapshotControl<'p>,groups:BTreeMap<&'static str,BTreeMap<i64,Vec<FloatRow<'d>>>>,used:usize,visits:usize}
impl<'d,'c,'p> Reader<'d,'c,'p>{
 fn tick(&mut self)->Result<(),ValueError>{self.visits=self.visits.checked_add(1).ok_or_else(||ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit,"Energy traversal overflow"))?;if self.visits%256==0{self.control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,self.visits,0)?;}Ok(())}
 fn rows(&mut self,table:&'static str,parent:i64,columns:usize,floats:&'static[FloatColumn])->Result<Vec<FloatRow<'d>>,ValueError>{
  if !self.groups.contains_key(table){let mut grouped=BTreeMap::<i64,BTreeMap<i64,FloatRow<'d>>>::new();let mut identities=std::collections::BTreeSet::new();for row in &self.database.table(table)?.rows{self.tick()?;let r=FloatRow::new(row,floats)?;if r.values.len()!=columns||r.rowid<=0||r.integer(0)?!=r.rowid||!identities.insert(r.rowid){return Err(invalid("Energy entity shape or identity differs"))}let ordinal=r.integer(2)?;if ordinal<0||grouped.entry(r.integer(1)?).or_default().insert(ordinal,r).is_some(){return Err(invalid("Energy relationship ordinal differs"))}}let mut groups=BTreeMap::new();for(parent,rows)in grouped{for(n,index)in rows.keys().enumerate(){self.tick()?;if i64::try_from(n).ok()!=Some(*index){return Err(invalid("Energy relationship order is not dense"))}}groups.insert(parent,rows.into_values().collect());}self.groups.insert(table,groups);}
  let rows=self.groups.get_mut(table).and_then(|groups|groups.remove(&parent)).unwrap_or_default();self.used=self.used.checked_add(rows.len()).ok_or_else(||ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit,"Energy entity count overflow"))?;Ok(rows)
 }
 fn one(&mut self,table:&str,columns:usize,floats:&'static[FloatColumn],required:bool)->Result<Option<FloatRow<'d>>,ValueError>{let rows=&self.database.table(table)?.rows;if rows.is_empty()&&!required{return Ok(None)}if rows.len()!=1{return Err(invalid("Energy singleton presence differs"))}self.tick()?;let r=FloatRow::new(&rows[0],floats)?;if r.rowid!=1||r.integer(0)?!=1||r.values.len()!=columns{return Err(invalid("Energy singleton shape differs"))}self.used+=1;Ok(Some(r))}
 fn optional(&mut self,table:&'static str,parent:i64,columns:usize,floats:&'static[FloatColumn])->Result<Option<FloatRow<'d>>,ValueError>{let row=self.database.table(table)?.rows.iter().find(|row|row.rowid==parent);if let Some(row)=row{self.tick()?;let r=FloatRow::new(row,floats)?;if r.values.len()!=columns||r.integer(0)?!=parent{return Err(invalid("Energy optional relationship shape differs"))}self.used+=1;Ok(Some(r))}else{Ok(None)}}
 fn text(&mut self,r:FloatRow<'_>,index:usize)->Result<String,ValueError>{reconstruct_text(self.control,r.text(index)?)}
 fn finish(self)->Result<(),ValueError>{if self.groups.values().any(|groups|!groups.is_empty())||self.database.tables.iter().map(|table|table.rows.len()).sum::<usize>()!=self.used{return Err(invalid("Energy has unowned or multiply owned entities"))}Ok(())}
}
fn u32_value(r:FloatRow<'_>,n:usize)->Result<u32,ValueError>{u32::try_from(r.integer(n)?).map_err(|_|invalid("Energy unsigned32 value differs"))}
fn entity(r:FloatRow<'_>,n:usize)->Result<EntityId,ValueError>{u32_value(r,n).map(EntityId)}
fn schedule(r:FloatRow<'_>,n:usize)->Result<ScheduleId,ValueError>{u32_value(r,n).map(ScheduleId)}
fn boolean(r:FloatRow<'_>,n:usize)->Result<bool,ValueError>{match r.integer(n)?{0=>Ok(false),1=>Ok(true),_=>Err(invalid("Energy boolean differs"))}}
fn optional_entity(r:FloatRow<'_>,n:usize)->Result<Option<EntityId>,ValueError>{if matches!(r.values.get(n),Some(store::sqlite_snapshot::SqliteValue::Null)){Ok(None)}else{entity(r,n).map(Some)}}
fn optional_schedule_value(r:FloatRow<'_>,n:usize)->Result<Option<ScheduleId>,ValueError>{optional_entity(r,n).map(|id|id.map(|id|ScheduleId(id.0)))}
fn read_vertices(r:&mut Reader<'_,'_,'_>,table:&'static str,parent:i64)->Result<Vec<[f64;3]>,ValueError>{r.rows(table,parent,6,VERTEX)?.into_iter().map(|v|Ok([v.real(3)?,v.real(4)?,v.real(5)?])).collect()}
fn read_ids(r:&mut Reader<'_,'_,'_>,table:&'static str,parent:i64)->Result<Vec<EntityId>,ValueError>{r.rows(table,parent,4,&[])?.into_iter().map(|v|entity(v,3)).collect()}
fn read_reference(r:&mut Reader<'_,'_,'_>,row:FloatRow<'_>,start:usize)->Result<semio_framework_artifact_reference::ArtifactRef,ValueError>{Ok(semio_framework_artifact_reference::ArtifactRef{artifact_id:r.text(row,start)?,dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:r.text(row,start+1)?,standard:r.text(row,start+2)?,subset:r.text(row,start+3)?}})}
fn read_child<S>(r:&mut Reader<'_,'_,'_>,table:&str)->Result<store::os_store::artifact_child::ArtifactChild<S>,ValueError>{let row=r.one(table,6,&[],true)?.ok_or_else(||invalid("missing Energy child"))?;Ok(store::os_store::artifact_child::ArtifactChild::new(r.text(row,1)?,read_reference(r,row,2)?))}
fn read_link(r:&mut Reader<'_,'_,'_>,table:&str)->Result<Option<store::ArtifactLink>,ValueError>{let Some(row)=r.one(table,12,&[],false)?else{return Ok(None)};let target=read_reference(r,row,1)?;let role=r.text(row,5)?;let pin=match row.text(6)?{"head"=>{if row.values[7..12].iter().any(|v|!matches!(v,store::sqlite_snapshot::SqliteValue::Null)){return Err(invalid("Energy head pin has extra payload"))}store::LinkPin::Head},"checkpoint"=>{if row.values[8..12].iter().any(|v|!matches!(v,store::sqlite_snapshot::SqliteValue::Null)){return Err(invalid("Energy checkpoint pin has extra payload"))}store::LinkPin::Checkpoint{id:r.text(row,7)?}},"snapshot"=>{if !matches!(row.values[7],store::sqlite_snapshot::SqliteValue::Null){return Err(invalid("Energy snapshot pin has checkpoint payload"))}store::LinkPin::Snapshot{blob:store::BlobRef{hash:r.text(row,8)?,size:(u64::from(u32_value(row,9)?)<<32)|u64::from(u32_value(row,10)?),media_type:r.text(row,11)?}}},_=>return Err(invalid("Energy pin tag differs"))};Ok(Some(store::ArtifactLink{target,pin,role}))}
fn read_portable_weather(r:&mut Reader<'_,'_,'_>)->Result<Option<crate::portable_weather::PortableWeather>,ValueError>{
 let link=read_link(r,"energy_portable_weather_link")?;
 let chunks=r.rows("energy_portable_weather_chunk",1,4,&[])?;
 let Some(link)=link else{if chunks.is_empty(){return Ok(None)}return Err(invalid("Energy portable weather chunks lack their source link"))};
 let mut total=0usize;
 for row in &chunks{let chunk=row.text(3)?;if chunk.is_empty()||chunk.len()>semio_framework_value::paged::PAGED_UTF8_CHUNK_BYTES{return Err(invalid("Energy portable weather chunk exceeds its UTF-8 envelope"))}total=total.checked_add(chunk.len()).filter(|bytes|*bytes<=crate::portable_weather::MAXIMUM_WEATHER_SOURCE_BYTES).ok_or_else(||invalid("Energy portable weather exceeds its UTF-8 bound"))?;}
 r.control.reserve_reconstruction(total)?;
 let source=r.control.allocation_stage(SqliteSnapshotPhase::ReconstructSnapshot,|remaining,progress,allocation|{
  let mut callback=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|progress(event.completed,event.total);
  let mut native=allocation.decode(remaining,&mut callback);
  let result=native.scoped_stage(|native|->Result<_,ValueError>{native.begin_stage(total)?;let mut source=semio_framework_value::paged::PagedUtf8::default();for row in &chunks{let chunk=row.text(3)?;source.try_push_str_controlled(chunk,native)?;native.advance(chunk.len())?;}Ok(source)});
  (result,native.owned_bytes())
 })??;
 let weather=crate::portable_weather::PortableWeather{link,source};
 if !weather.is_capture_eligible(){return Err(invalid("Energy portable weather requires an exact pinned EPW link"))}
 Ok(Some(weather))
}
pub fn reconstruct(database:&SqliteDatabase,c:&mut SqliteSnapshotControl<'_>)->Result<EnergyModelSnapshot,ValueError>{
 c.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;validate_sqlite_database_schema(database,SCHEMA,c.limits())?;
 let mut r=Reader{database,control:c,groups:BTreeMap::new(),used:0,visits:0};let root=r.one("energy_document",15,DOCUMENT,true)?.ok_or_else(||invalid("missing Energy document"))?;
 let mut m=Model{name:r.text(root,2)?,version:r.text(root,3)?,site:Site{latitude_deg:root.real(4)?,longitude_deg:root.real(5)?,elevation_m:root.real(6)?,time_zone_hours:root.real(7)?,north_axis_deg:root.real(8)?},ground_temperature:GroundTemperatureConfig{building_surface_c:[0.0;12],shallow_c:[0.0;12],deep_c:root.real(9)?},run_period:crate::calendar::RunPeriod{start_month:u8::try_from(u32_value(root,10)?).map_err(|_|invalid("Energy month exceeds unsigned8"))?,start_day:u8::try_from(u32_value(root,11)?).map_err(|_|invalid("Energy day exceeds unsigned8"))?,end_month:u8::try_from(u32_value(root,12)?).map_err(|_|invalid("Energy month exceeds unsigned8"))?,end_day:u8::try_from(u32_value(root,13)?).map_err(|_|invalid("Energy day exceeds unsigned8"))?,year:u16::try_from(u32_value(root,14)?).map_err(|_|invalid("Energy year exceeds unsigned16"))?},..Model::default()};
 let months=r.rows("energy_ground_month",1,5,MONTH)?;if months.len()!=12{return Err(invalid("Energy ground temperature has exactly12months"))}for(n,row)in months.into_iter().enumerate(){m.ground_temperature.building_surface_c[n]=row.real(3)?;m.ground_temperature.shallow_c[n]=row.real(4)?;}
 envelope::reconstruct(&mut m,&mut r)?;systems::reconstruct(&mut m,&mut r)?;m.schedules=schedules::reconstruct(&mut r)?;
 let snapshot=EnergyModelSnapshot{schema:r.text(root,1)?,model:m,structure:read_child(&mut r,"energy_structure_child")?,zones:read_child(&mut r,"energy_zones_child")?,referenced_model:read_link(&mut r,"energy_referenced_model_link")?,weather_link:read_link(&mut r,"energy_weather_link")?,portable_weather:read_portable_weather(&mut r)?};r.finish()?;Ok(snapshot)
}



#[path = "🛬️native/🦀️.rs"]
pub(crate) mod native;
