//! 🧊️ Authored graph-native frontier and cumulative literal ownership.
use super::*;
use semio_framework_value::DslValue;
use semio_framework_dsl_record::FieldValue;
use semio_framework_dsl_record::RecordValue;
use semio_framework_diagnostic::TextError;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value::NativeEncodeControl;
use semio_framework_value::{FromValue,ToValue};
use store::sqlite_snapshot::{SqliteSnapshotControl,SqliteSnapshotPhase,SnapshotEncoding};
use semio_framework_value::ValueError;
fn invalid(message:impl Into<String>)->ValueError{ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,message)}
fn error(error:ValueError)->TextError{TextError::from_value_error(error,semio_framework_diagnostic::TextSpan::at(1,1))}
fn add(rows:&mut usize,count:usize,maximum:usize)->Result<(),ValueError>{*rows=rows.checked_add(count).filter(|n|*n<=maximum).ok_or_else(||invalid("wfc3d native rows exceed caller limit / native wfc3d-Zeilen überschreiten die Grenze des Aufrufers"))?;Ok(())}
fn field<'a>(v:&'a DslValue,key:&str,c:&mut NativeDecodeControl<'_>)->Result<Option<&'a DslValue>,ValueError>{
 let DslValue::Object(items)=v else{return Err(invalid("wfc3d native media object differs / natives wfc3d-Medienobjekt weicht ab"))};let mut found=None;
 for(name,value)in items{c.step()?;if name==key{if found.is_some(){return Err(invalid("wfc3d native media has duplicate fields / native wfc3d-Medien haben doppelte Felder"))}found=Some(value)}}Ok(found)
}
fn array(v:Option<&DslValue>)->Result<&[DslValue],ValueError>{match v{Some(DslValue::Array(items))=>Ok(items),None=>Ok(&[]),_=>Err(invalid("wfc3d native media collection differs / native wfc3d-Mediensammlung weicht ab"))}}
fn table(record:&RecordValue,id:u16)->Result<&[FieldValue],ValueError>{match record.get(id){Some(FieldValue::List(items))=>Ok(items),None|Some(FieldValue::Absent)=>Ok(&[]),_=>Err(invalid("wfc3d native table shape differs / Form der nativen wfc3d-Tabelle weicht ab"))}}
fn admit_record(record:&RecordValue,c:&mut NativeDecodeControl<'_>,maximum:usize)->Result<(),ValueError>{
 c.scoped_stage(|c|{c.begin_stage(0)?;let mut rows=1usize;add(&mut rows,0,maximum)?;for id in[2,3,4,5]{add(&mut rows,table(record,id)?.len(),maximum)?;}
 for slot in table(record,2)?{c.step()?;let FieldValue::Record(slot)=slot else{return Err(invalid("wfc3d native slot row differs / native wfc3d-Slotzeile weicht ab"))};add(&mut rows,table(slot,8)?.len(),maximum)?;}
 for tile in table(record,4)?{c.step()?;let FieldValue::Record(tile)=tile else{return Err(invalid("wfc3d native tile row differs / native wfc3d-Kachelzeile weicht ab"))};add(&mut rows,1,maximum)?;
  let media=match tile.get(3){None|Some(FieldValue::Absent)|Some(FieldValue::Value(DslValue::Null))=>continue,Some(FieldValue::Value(v))=>v,_=>return Err(invalid("wfc3d native media field differs / natives wfc3d-Medienfeld weicht ab"))};
  match field(media,"kind",c)?{Some(DslValue::String(kind))if kind=="mesh"=>{add(&mut rows,array(field(media,"positions",c)?)?.len(),maximum)?;add(&mut rows,array(field(media,"indices",c)?)?.len(),maximum)?;if field(media,"color",c)?.is_some_and(|v|!matches!(v,DslValue::Null)){add(&mut rows,1,maximum)?;}},Some(DslValue::String(kind))if kind=="meshChild"=>{},_=>return Err(invalid("wfc3d native media kind differs / native wfc3d-Medienart weicht ab"))}
 }c.checkpoint()})
}
fn construct(record:&RecordValue,c:&mut NativeDecodeControl<'_>,maximum:usize)->Result<Wfc3dSnapshot,ValueError>{
 admit_record(record,c,maximum)?;let parsed=Wfc3dSnapshotDsl::__dsl_from_record_controlled(record,c)?;
 let slots=c.scoped_stage(|c|->Result<Vec<Slot3d>,ValueError>{c.begin_stage(parsed.slots.len())?;let mut values=c.allocate_vec::<Slot3d>(parsed.slots.len())?;for slot in parsed.slots{values.push(Slot3d{id:slot.id,x:slot.x,y:slot.y,z:slot.z,width:slot.width,height:slot.height,depth:slot.depth,pinned_tile_id:slot.pinned_tile_id,restricted_tile_ids:slot.restricted_tile_ids.unwrap_or_default()});c.step()?;}c.checkpoint()?;Ok(values)})?;
 let edges=c.scoped_stage(|c|->Result<Vec<SlotEdge>,ValueError>{c.begin_stage(parsed.edges.len())?;let mut values=c.allocate_vec::<SlotEdge>(parsed.edges.len())?;for edge in parsed.edges{values.push(SlotEdge{id:edge.id,from_slot_id:edge.from_slot_id,to_slot_id:edge.to_slot_id,relation:edge.relation});c.step()?;}c.checkpoint()?;Ok(values)})?;
 let tiles=c.scoped_stage(|c|->Result<Vec<Tile>,ValueError>{c.begin_stage(parsed.tiles.len())?;let mut values=c.allocate_vec::<Tile>(parsed.tiles.len())?;for tile in parsed.tiles{let media=if matches!(tile.media,DslValue::Null){TileMedia3d::default()}else{TileMedia3d::from_value_controlled(&tile.media,c)?};values.push(Tile{id:tile.id,label:tile.label,weight:tile.weight,media});c.step()?;}c.checkpoint()?;Ok(values)})?;
 let rules=c.scoped_stage(|c|->Result<Vec<GraphRule>,ValueError>{c.begin_stage(parsed.rules.len())?;let mut values=c.allocate_vec::<GraphRule>(parsed.rules.len())?;for rule in parsed.rules{values.push(GraphRule{id:rule.id,tile_a_id:rule.tile_a_id,tile_b_id:rule.tile_b_id,relation:rule.relation,allowed:rule.allowed});c.step()?;}c.checkpoint()?;Ok(values)})?;
 Ok(Wfc3dSnapshot{schema:parsed.schema,seed:parsed.seed,solver:solver_from_dsl(parsed.solver.as_deref()).map_err(|error|invalid(error.message))?,slots,edges,tiles,rules})
}
pub(crate)fn decode_sqlite_snapshot_native(payload:&store::io_schema::IoPayload,c:&mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Wfc3dSnapshot>>)->store::os_store::serialization::SnapshotReceivingOutcome {let maximum=c.limits().max_rows;let outcome=store::decode_sqlite_snapshot_record_native(payload,<Wfc3dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(),Wfc3dSnapshotDsl::__dsl_spec_producer(),&mut |record,snapshot_output,native| { *snapshot_output = Some(construct(record,native,maximum)?); Ok(()) },c,native_control,output);
 if outcome.result.is_ok() {if let Some(Ok(snapshot))=output.as_ref() {if let Err(error)=snapshot.admit_sqlite_values(c,SqliteSnapshotPhase::DecodeNative){output.take();return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:outcome.work};}}}
 outcome}
fn rows(s:&Wfc3dSnapshot,c:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{
 let maximum=c.limits().max_rows;let mut rows=1usize;add(&mut rows,0,maximum)?;for count in[s.slots.len(),s.edges.len(),s.tiles.len(),s.rules.len()]{add(&mut rows,count,maximum)?;}for slot in &s.slots{add(&mut rows,slot.restricted_tile_ids.len(),maximum)?;}
 c.checkpoint(SqliteSnapshotPhase::EncodeNative,0,s.tiles.len())?;for(i,tile)in s.tiles.iter().enumerate(){add(&mut rows,1,maximum)?;if let TileMedia3d::Mesh{positions,indices,color}=&tile.media{add(&mut rows,positions.len(),maximum)?;add(&mut rows,indices.len(),maximum)?;add(&mut rows,usize::from(color.is_some()),maximum)?;}if i%256==0{c.checkpoint(SqliteSnapshotPhase::EncodeNative,i,s.tiles.len())?;}}c.checkpoint(SqliteSnapshotPhase::EncodeNative,s.tiles.len(),s.tiles.len())
}
fn optional_text(v:&Option<String>,c:&mut NativeEncodeControl<'_>)->Result<Option<String>,ValueError>{v.as_deref().map(|s|c.copy_text(s)).transpose()}
fn project(s:&Wfc3dSnapshot,c:&mut NativeEncodeControl<'_>)->Result<RecordValue,ValueError>{
 let schema=c.copy_text(&s.schema)?;
 let slots=c.scoped_stage(|c|->Result<Vec<Slot3dDsl>,ValueError>{c.begin_stage(s.slots.len())?;let mut values=c.allocate_vec::<Slot3dDsl>(s.slots.len())?;for slot in &s.slots{values.push(Slot3dDsl{id:c.copy_text(&slot.id)?,x:slot.x,y:slot.y,z:slot.z,width:slot.width,height:slot.height,depth:slot.depth,pinned_tile_id:optional_text(&slot.pinned_tile_id,c)?,restricted_tile_ids:if slot.restricted_tile_ids.is_empty(){None}else{let mut ids=c.allocate_vec::<String>(slot.restricted_tile_ids.len())?;for id in &slot.restricted_tile_ids{ids.push(c.copy_text(id)?);}Some(ids)}});c.step()?;}c.checkpoint()?;Ok(values)})?;
 let edges=c.scoped_stage(|c|->Result<Vec<SlotEdgeDsl>,ValueError>{c.begin_stage(s.edges.len())?;let mut values=c.allocate_vec::<SlotEdgeDsl>(s.edges.len())?;for edge in &s.edges{values.push(SlotEdgeDsl{id:c.copy_text(&edge.id)?,from_slot_id:c.copy_text(&edge.from_slot_id)?,to_slot_id:c.copy_text(&edge.to_slot_id)?,relation:c.copy_text(&edge.relation)?});c.step()?;}c.checkpoint()?;Ok(values)})?;
 let tiles=c.scoped_stage(|c|->Result<Vec<TileDsl>,ValueError>{c.begin_stage(s.tiles.len())?;let mut values=c.allocate_vec::<TileDsl>(s.tiles.len())?;for tile in &s.tiles{let id=c.copy_text(&tile.id)?;let label=optional_text(&tile.label,c)?;let media=tile.media.to_value_controlled(c)?;values.push(TileDsl{id,label,weight:tile.weight,media});c.step()?;}c.checkpoint()?;Ok(values)})?;
 let rules=c.scoped_stage(|c|->Result<Vec<GraphRuleDsl>,ValueError>{c.begin_stage(s.rules.len())?;let mut values=c.allocate_vec::<GraphRuleDsl>(s.rules.len())?;for rule in &s.rules{values.push(GraphRuleDsl{id:c.copy_text(&rule.id)?,tile_a_id:c.copy_text(&rule.tile_a_id)?,tile_b_id:c.copy_text(&rule.tile_b_id)?,relation:optional_text(&rule.relation,c)?,allowed:rule.allowed});c.step()?;}c.checkpoint()?;Ok(values)})?;
  let solver=solver_to_dsl(&s.solver).map(|text|c.copy_text(&text)).transpose()?;
 Wfc3dSnapshotDsl{schema,seed:s.seed,slots,edges,tiles,rules,solver}.__dsl_to_record_controlled(c)
}
pub(crate)fn encode_sqlite_snapshot_native(s:&Wfc3dSnapshot,encoding:SnapshotEncoding,c:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {if let Err(error)=(||->Result<(),semio_framework_value::ValueError>{rows(s,c)?;s.admit_sqlite_values(c,SqliteSnapshotPhase::EncodeNative)?;Ok(())})(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}store::encode_sqlite_snapshot_record_native(encoding,<Wfc3dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(),Wfc3dSnapshotDsl::__dsl_spec_producer(), &mut |native|project(s,native),c,native_owner,output)}
