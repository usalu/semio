//! 🫴️ Original Record tokens build retained generic fields, one caller item per funded batch of actions.
use super::{RetainedRecordBodyCursor,RetainedRecordBodyToken,RetainedValueToken as Token,RetainedValueContainer as Container,RetainedValueRole as Role,FieldValue,RecordValue,PackLimits,PackRefusal};
use semio_framework_dsl_record::{BorrowedRecordSpec,BorrowedShape,RecordFields};
use semio_framework_value::{DslValue, Number, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,OriginalReceivingPrimary};
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_replication_wire_core::{RetainedWireByteSource,OriginalWireSourceIdentity};
use crate::{RetainedDocumentDriver,RetainedValueDriver};
#[path="📦️document/🦀️.rs"]
mod document_cursor;
use document_cursor::RecordCursor;
#[derive(Clone,Copy)]
enum CopyPhase{None,Inline(usize),Bytes(usize),Symbol{symbol:u64,index:usize,count:usize},Ready}
struct Table{rows:usize,row:usize,columns:usize,phase:u8,dense:bool,bitmap:Vec<u8>,element:u8,bits:u8,bit_count:u8}
semio_framework_value::artifact_retire_struct!(Table{rows,row,columns,phase,dense,bitmap,element,bits,bit_count});
struct Frame{value:FieldValue,shape:Option<BorrowedShape>,record:Option<BorrowedRecordSpec>,remaining:usize,id:Option<u16>,last_id:Option<u16>,key:Option<String>,flags:u8,nodeflags:u8,field:u8,table:Option<Table>}
semio_framework_value::artifact_retire_struct!(Frame{value,shape,record,remaining,id,last_id,key,flags,nodeflags,field,table});
struct Owned{frames:Vec<Frame>,scalar:FieldValue,output:Option<RecordValue>,scratch:Vec<u8>}
semio_framework_value::artifact_retire_struct!(Owned{frames,scalar,output,scratch});
impl Default for Owned{fn default()->Self{Self{frames:Vec::new(),scalar:FieldValue::Absent,output:None,scratch:Vec::new()}}}
pub struct RetainedRecordReceiving{
 source:OriginalWireSourceIdentity,range:(usize,usize),cursor:RecordCursor,spec:BorrowedRecordSpec,
 owned:ManuallyDrop<Owned>,retiring:Option<ControlledRetirement<Owned>>,maximum:usize,allocated:usize,frames:usize,position:usize,sealed:bool,
 pending:Option<Token>,copy:CopyPhase,dynamic:Option<usize>,complete:bool,closing:bool,closed:bool,failed:bool,checkpoint_refused:bool,
}
fn invalid(text:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,text)}
fn dynamic_scalar(value:&FieldValue)->bool{matches!(value,FieldValue::Bool(_)|FieldValue::Int(_)|FieldValue::UInt(_)|FieldValue::Float(_)|FieldValue::Text(_)|FieldValue::Value(_))}
fn into_dynamic(value:FieldValue)->DslValue{match value{FieldValue::Bool(value)=>DslValue::Bool(value),FieldValue::Int(value)=>DslValue::Number(Number::Int(value)),FieldValue::UInt(value)=>DslValue::Number(Number::UInt(value)),FieldValue::Float(value)=>DslValue::Number(Number::Float(value)),FieldValue::Text(value)=>DslValue::String(value),FieldValue::Value(value)=>value,_=>unreachable!()}}
fn table_present(table:&Table)->bool{table.dense||table.bitmap[table.row/8]&(1<<(table.row%8))!=0}
fn empty_field_box()->Result<Box<FieldValue>,ValueError>{let raw=unsafe{std::alloc::alloc(std::alloc::Layout::new::<FieldValue>())}.cast::<FieldValue>();if raw.is_null(){return Err(allocation())}unsafe{raw.write(FieldValue::Absent);Ok(Box::from_raw(raw))}}
fn allocation()->ValueError{ValueError::literal(ValueRefusalKind::AllocationFailed,"original record receiving allocation failed")}
fn pack(error:PackRefusal)->ValueError{error.into_value_error()}
/// ⛽️ No single receiving action records more Work than this, so a batch starts a further action only while it can pay one in full.
const ACTION_WORK_CEILING:u64=64;
/// 🧵️ The most payload bytes one batched action copies before the batch checks cancellation and its slice again.
const BYTE_RUN_PAGE:usize=65_536;
fn funded(grant:RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
impl RetainedRecordReceiving{
 /// ⛽️ Maximum Work for one original Record receiving action.
 pub const fn action_work_ceiling()->u64{ACTION_WORK_CEILING}
 /// 📍️ Monotone original source bytes read, including Document verification and replay.
 pub fn diagnostic_position(&self)->usize{self.cursor.diagnostic_position(self.position)}
 /// 🎟️ A cold Body header moves original custody without copying its owned payload.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{depth:1,..Default::default()}}
 /// 🪪️ Retains source identity and immutable authored metadata without creating owned copies.
 pub fn admit<S:RetainedWireByteSource+?Sized>(source:&S,range:(usize,usize),spec:BorrowedRecordSpec,limits:PackLimits,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>>{let mut work=0;let result=(||{
  if range.0>range.1||range.1>source.original_source_identity().extent{return Err(invalid("original Record range escaped its source"))}if (range.1-range.0)as u64>limits.max_file_len{return Err(invalid("original Record range exceeds declared maximum"))}if !funded(grant,Self::birth_demand()){return Ok(None)}
  work=1;let maximum=limits.max_total_alloc.min(isize::MAX as u64) as usize;let frames=usize::from(limits.max_depth)+1;let length=range.1-range.0;let symbols=length.min(limits.max_symbols as usize);let cursor=RecordCursor::Body(RetainedRecordBodyCursor::try_new(limits,symbols,length,length,maximum).map_err(pack)?);
  Ok(Some((Self{source:source.original_source_identity(),range,cursor,spec,owned:ManuallyDrop::new(Owned::default()),retiring:None,maximum,allocated:0,frames,position:0,sealed:false,pending:None,copy:CopyPhase::None,dynamic:None,complete:false,closing:false,closed:false,failed:false,checkpoint_refused:false},RetainedCloneProgress{copied_items:1,copied_bytes:Self::birth_demand().copy_bytes,..Default::default()})))
 })();RetainedWorkOutcome{result,work}}
 /// 🎟️ A cold Document header retains its declaration before separately funded fallible driver backing.
 pub fn document_birth_demand()->RetirementDemand{Self::birth_demand()}
 /// 📦️ Reuses complete Pack anchor, catalog, verified body and referenced-chunk receiving under one original source.
 pub fn admit_document<S:RetainedWireByteSource+?Sized>(source:&S,range:(usize,usize),spec:BorrowedRecordSpec,limits:PackLimits,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>>{let mut work=0;let result=(||{
  if range.0>range.1||range.1>source.original_source_identity().extent{return Err(invalid("original Pack Record range escaped its source"))}if (range.1-range.0)as u64>limits.max_file_len{return Err(invalid("original Pack Record exceeds declared file maximum"))}if !funded(grant,Self::document_birth_demand()){return Ok(None)}
  work=1;let maximum=limits.max_total_alloc.min(isize::MAX as u64) as usize;let frames=usize::from(limits.max_depth)+1;let cursor=RecordCursor::Document(document_cursor::DocumentOwner::new(limits,range.1-range.0,maximum));
  Ok(Some((Self{source:source.original_source_identity(),range,cursor,spec,owned:ManuallyDrop::new(Owned::default()),retiring:None,maximum,allocated:0,frames,position:0,sealed:false,pending:None,copy:CopyPhase::None,dynamic:None,complete:false,closing:false,closed:false,failed:false,checkpoint_refused:false},RetainedCloneProgress{copied_items:1,copied_bytes:Self::birth_demand().copy_bytes,..Default::default()})))
 })();RetainedWorkOutcome{result,work}}
 fn validate<S:RetainedWireByteSource+?Sized>(&self,source:&S)->Result<(),ValueError>{if self.source!=source.original_source_identity(){return Err(invalid("original Record source identity changed"))}Ok(())}
 fn shape(&self)->Option<BorrowedShape>{self.owned.frames.last().and_then(|frame|if frame.table.is_some(){frame.id.and_then(|id|frame.record.and_then(|spec|spec.fields.iter().find(|field|field.id==id).map(|field|field.shape)))}else{match &frame.value{FieldValue::Record(_)=>frame.id.and_then(|id|frame.record.and_then(|spec|spec.fields.iter().find(|field|field.id==id).map(|field|field.shape))),FieldValue::List(_)|FieldValue::Tuple(_)=>match frame.shape{Some(BorrowedShape::List(item)|BorrowedShape::Tuple(item,_))=>Some(item()),Some(BorrowedShape::Table(record))=>Some(BorrowedShape::Record(record)),_=>None},FieldValue::Map(_)=>match frame.shape{Some(BorrowedShape::Map(item))=>Some(item()),_=>None},FieldValue::Block(_)=>match frame.shape{Some(BorrowedShape::Block(item))=>Some(item()),_=>None},FieldValue::Statements(_)=>match frame.shape{Some(BorrowedShape::Statements(variants))=>frame.key.as_deref().and_then(|key|variants.iter().find(|(keyword,_)|*keyword==key).map(|(_,make)|BorrowedShape::Record(*make))),_=>None},_=>None}})}
 /// 📏️ Quotes the next real parser, allocation, payload copy or output movement.
 pub fn demands<S:RetainedWireByteSource+?Sized>(&self,source:&S)->Result<RetirementDemand,ValueError>{
  self.validate(source)?;let mut demand=RetirementDemand{depth:self.owned.frames.len()+2,..Default::default()};if self.complete||self.closing{return Ok(demand)}if self.owned.scratch.capacity()>0{demand.release_bytes=self.owned.scratch.capacity();return Ok(demand)}
  if self.owned.frames.capacity()==0{demand.capacity_bytes=self.frames.checked_mul(size_of::<Frame>()).ok_or_else(||invalid("original Record frame extent overflow"))?;return Ok(demand)}
  if let Some(frame)=self.owned.frames.last(){if let Some(table)=&frame.table{if table.phase==6{demand.capacity_bytes=table.rows.div_ceil(8);return Ok(demand)}if table.phase==0{demand.capacity_bytes=frame.record.map_or(0,|spec|spec.fields.len())*size_of::<(u16,FieldValue)>();return Ok(demand)}if table.phase==4&&table.row<table.rows&&(table.element==super::ELEM_BOOL&&table.bit_count>0||table.element!=super::ELEM_BOOL&&!table_present(table)){return Ok(demand)}}}
  if self.owned.frames.last().is_some_and(|frame|matches!(frame.value,FieldValue::Block(_))&&frame.remaining==0){return Ok(demand)}
  match self.copy{CopyPhase::Ready=>{return Ok(demand)},CopyPhase::Symbol{symbol,index,..}=>{demand.copy_bytes=self.cursor.symbol_char(symbol,index).map_err(pack)?.ok_or_else(||invalid("original symbol scalar absent"))?.len_utf8();return Ok(demand)},_=>{}}
  if matches!(self.pending,Some(Token::Byte(_)))&&matches!(self.copy,CopyPhase::Bytes(_)){if let FieldValue::Bytes64(bytes)=&self.owned.scalar{let backing=bytes.byte_backing_demand()?;if backing.capacity_bytes!=0{return Ok(RetirementDemand{depth:demand.depth.max(backing.depth),..backing})}}}
  if let Some(token)=self.pending{
   match token{
    Token::Begin{kind:Container::Record,count}=>{let count=usize::try_from(count).map_err(|_|invalid("original Record count overflow"))?;let declared=match self.shape(){Some(BorrowedShape::Record(make))=>make().fields.len(),_ if self.owned.frames.is_empty()=>self.spec.fields.len(),_=>0};demand.capacity_bytes=count.max(declared).checked_mul(size_of::<(u16,FieldValue)>()).ok_or_else(||invalid("original Record field extent overflow"))?},
    Token::Begin{kind:Container::Table,count}=>{let rows=usize::try_from(count).map_err(|_|invalid("original table rows overflow"))?;demand.capacity_bytes=rows.checked_mul(size_of::<FieldValue>()).and_then(|bytes|bytes.checked_add(rows.div_ceil(8))).ok_or_else(||invalid("original table backing overflow"))?},
    Token::Begin{kind:Container::List|Container::Tuple|Container::PackedF64|Container::PackedVarint,count}=>demand.capacity_bytes=usize::try_from(count).map_err(|_|invalid("original sequence count overflow"))?.checked_mul(if self.dynamic.is_some(){size_of::<DslValue>()}else{size_of::<FieldValue>()}).ok_or_else(||invalid("original sequence extent overflow"))?,
    Token::Begin{kind:Container::Map,count}=>demand.capacity_bytes=usize::try_from(count).map_err(|_|invalid("original map count overflow"))?.checked_mul(if self.dynamic.is_some(){size_of::<(String,DslValue)>()}else{size_of::<(String,FieldValue)>()}).ok_or_else(||invalid("original map extent overflow"))?,
    Token::Begin{kind:Container::Statements,count}=>demand.capacity_bytes=usize::try_from(count).map_err(|_|invalid("original statements count overflow"))?.checked_mul(size_of::<(String,RecordValue)>()).ok_or_else(||invalid("original statements extent overflow"))?,
    Token::Tag{value:super::TAG_BLOCK,..}=>demand.capacity_bytes=size_of::<FieldValue>(),
    Token::Unsigned{role:Role::StringLength,value}=>demand.capacity_bytes=usize::try_from(value).map_err(|_|invalid("original scalar extent overflow"))?,
    Token::Unsigned{role:Role::BytesLength,value}=>{if self.dynamic.is_some(){demand.capacity_bytes=usize::try_from(value).map_err(|_|invalid("original scalar extent overflow"))?}},
    Token::Unsigned{role:Role::Symbol,value}=>demand.capacity_bytes=self.cursor.symbol_utf8_bytes(value).map_err(pack)?,
    Token::StringChar(character)=>demand.copy_bytes=character.len_utf8(),Token::Byte(_)|Token::TableBitmap{..}=>demand.copy_bytes=1,
    Token::End(_)=>{},_=>{}
   }return Ok(demand)
  }
  let parser=self.cursor.source_step_demands().map_err(pack)?;demand.capacity_bytes=parser.capacity_bytes;demand.copy_bytes=parser.copy_bytes;demand.depth=demand.depth.max(parser.depth+1);Ok(demand)
 }
 fn add_capacity(&mut self,before:usize,after:usize)->Result<usize,ValueError>{let born=after.checked_sub(before).ok_or_else(||invalid("original Record capacity regressed"))?;self.allocated=self.allocated.checked_add(born).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Record allocation extent overflow"))?;if self.allocated>self.maximum{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Record allocation maximum exceeded").with_retained_progress(RetainedCloneProgress{retained_capacity_bytes:born,..Default::default()}))}Ok(born)}
 fn attach(&mut self)->Result<(),ValueError>{
  if self.dynamic==Some(self.owned.frames.len()){if !dynamic_scalar(&self.owned.scalar){return Err(invalid("original dynamic scalar is invalid"))}self.owned.scalar=FieldValue::Value(into_dynamic(std::mem::replace(&mut self.owned.scalar,FieldValue::Absent)));self.dynamic=None;}let owned=&mut *self.owned;let frame=owned.frames.last_mut().ok_or_else(||invalid("original Record has no receiving parent"))?;
  if let Some(table)=&mut frame.table{if table.phase!=4||table.row>=table.rows||!table_present(table){return Err(invalid("original table payload has no present row"))}let id=frame.id.ok_or_else(||invalid("original table column absent"))?;let FieldValue::List(rows)=&mut frame.value else{unreachable!()};let FieldValue::Record(row)=&mut rows[table.row]else{unreachable!()};row.fields.insert(id,std::mem::replace(&mut owned.scalar,FieldValue::Absent));table.row+=1;if table.row==table.rows{table.phase=5}self.copy=CopyPhase::None;return Ok(())}
  match &mut frame.value{
   FieldValue::Record(record)=>{let id=frame.id.ok_or_else(||invalid("original Record field id absent"))?;if record.fields.contains_key(&id){return Err(invalid("original Record repeated a field id"))}if frame.remaining==0{return Err(invalid("original Record received excess field"))}let value=std::mem::replace(&mut owned.scalar,FieldValue::Absent);record.fields.insert(id,value);frame.id=None;frame.remaining-=1;},
   FieldValue::List(values)|FieldValue::Tuple(values)=>{if frame.remaining==0{return Err(invalid("original sequence received excess item"))}values.push(std::mem::replace(&mut owned.scalar,FieldValue::Absent));frame.remaining-=1},
   FieldValue::Map(values)=>{if frame.key.is_some(){if frame.remaining==0{return Err(invalid("original map received excess item"))}let key=frame.key.take().unwrap();values.push((key,std::mem::replace(&mut owned.scalar,FieldValue::Absent)));frame.remaining-=1}else{let FieldValue::Text(_)=owned.scalar else{return Err(invalid("original map key is not text"))};let FieldValue::Text(key)=std::mem::replace(&mut owned.scalar,FieldValue::Absent)else{unreachable!()};frame.key=Some(key)}},
   FieldValue::Block(value)=>{if frame.remaining!=1{return Err(invalid("original block received excess item"))}**value=std::mem::replace(&mut owned.scalar,FieldValue::Absent);frame.remaining=0},
   FieldValue::Statements(values)=>{if frame.key.is_none(){let FieldValue::Text(_)=owned.scalar else{return Err(invalid("original statement keyword is not text"))};let FieldValue::Text(key)=std::mem::replace(&mut owned.scalar,FieldValue::Absent)else{unreachable!()};frame.key=Some(key)}else{if frame.remaining==0||!matches!(owned.scalar,FieldValue::Record(_)){return Err(invalid("original statement Record is absent"))}let key=frame.key.take().unwrap();let FieldValue::Record(record)=std::mem::replace(&mut owned.scalar,FieldValue::Absent)else{unreachable!()};values.push((key,record));frame.remaining-=1}},
   FieldValue::Value(DslValue::Array(values))=>{if frame.remaining==0||!dynamic_scalar(&owned.scalar){return Err(invalid("original dynamic array value is invalid"))}values.push(into_dynamic(std::mem::replace(&mut owned.scalar,FieldValue::Absent)));frame.remaining-=1},
   FieldValue::Value(DslValue::Object(values))=>{if frame.key.is_some(){if frame.remaining==0||!dynamic_scalar(&owned.scalar){return Err(invalid("original dynamic map value is invalid"))}let key=frame.key.take().unwrap();values.push((key,into_dynamic(std::mem::replace(&mut owned.scalar,FieldValue::Absent))));frame.remaining-=1}else{let FieldValue::Text(_)=owned.scalar else{return Err(invalid("original dynamic map key is not text"))};let FieldValue::Text(key)=std::mem::replace(&mut owned.scalar,FieldValue::Absent)else{unreachable!()};frame.key=Some(key)}},
   FieldValue::Wire(wire)=>{if frame.field==8{let FieldValue::Value(_)=owned.scalar else{return Err(invalid("original wire properties are not dynamic"))};let FieldValue::Value(value)=std::mem::replace(&mut owned.scalar,FieldValue::Absent)else{unreachable!()};wire.properties=value;frame.remaining=0;}else{let FieldValue::Text(_)=owned.scalar else{return Err(invalid("original wire identity is not text"))};let FieldValue::Text(text)=std::mem::replace(&mut owned.scalar,FieldValue::Absent)else{unreachable!()};match frame.field{0=>wire.from.id=text,1=>wire.from.kind=Some(text),2=>wire.from.port=Some(text),3=>wire.edge.as_mut().unwrap().1.id=text,4=>wire.edge.as_mut().unwrap().1.kind=Some(text),5=>wire.edge.as_mut().unwrap().1.port=Some(text),6=>wire.edge_label.id=Some(text),7=>wire.edge_label.kind=Some(text),_=>unreachable!()};frame.field=match frame.field{0|3 if frame.nodeflags&1!=0=>frame.field+1,0|3 if frame.nodeflags&2!=0=>frame.field+2,1|4 if frame.nodeflags&2!=0=>frame.field+1,0..=2=>if frame.flags&1!=0{3}else if frame.flags&4!=0{6}else{8},3..=5=>if frame.flags&4!=0{6}else{8},6 if frame.nodeflags&2!=0=>7,_=>8};if frame.field==8{self.dynamic=Some(owned.frames.len())}}},
   _=>return Err(invalid("original receiving parent shape is unsupported")),
  }self.copy=CopyPhase::None;Ok(())
 }
 fn token(&mut self,token:Token)->Result<(),ValueError>{
  if let Some(frame)=self.owned.frames.last_mut(){if let Some(table)=&mut frame.table{if let Token::Tag{value,..}=token{if table.phase==3{table.element=value;table.phase=if table.rows==0{5}else{4};return Ok(())}}}}
  match token{
   Token::Begin{kind,count}=>{
    let count=usize::try_from(count).map_err(|_|invalid("original container count overflow"))?;if self.owned.frames.len()==self.owned.frames.capacity(){return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original Record depth exceeds declared frames"))}let shape=self.shape();let record=if kind==Container::Record{if self.owned.frames.is_empty(){Some(self.spec)}else{match shape{Some(BorrowedShape::Record(make))=>Some(make()),_=>None}}}else{None};
    let table=if kind==Container::Table{Some(Table{rows:count,row:0,columns:0,phase:6,dense:true,bitmap:Vec::new(),element:0,bits:0,bit_count:0})}else{None};let record=if kind==Container::Table{match shape{Some(BorrowedShape::Table(make))=>Some(make()),_=>return Err(invalid("original table requires its borrowed column schema"))}}else{record};
    let tuple_shape = matches!(shape, Some(BorrowedShape::Tuple(..) | BorrowedShape::Coord(_) | BorrowedShape::Dir | BorrowedShape::Dim(_) | BorrowedShape::Range));
    let value=match kind{Container::Table=>FieldValue::List(Vec::new()),Container::Record=>FieldValue::Record(RecordValue::default()),Container::List if self.dynamic.is_some()=>FieldValue::Value(DslValue::Array(Vec::new())),Container::Map if self.dynamic.is_some()=>FieldValue::Value(DslValue::Object(Vec::new())),Container::List|Container::PackedF64|Container::PackedVarint=>if tuple_shape{FieldValue::Tuple(Vec::new())}else{FieldValue::List(Vec::new())},Container::Tuple=>FieldValue::Tuple(Vec::new()),Container::Map=>FieldValue::Map(Vec::new()),Container::Statements=>FieldValue::Statements(Vec::new()),Container::Wire=>FieldValue::Wire(semio_framework_dsl_record::WireValue{from:Default::default(),edge:None,edge_label:Default::default(),properties:DslValue::Null}),_=>return Err(invalid("original Record container requires a receiving implementation"))};
    self.owned.frames.push(Frame{value,shape,record,remaining:count,id:None,last_id:None,key:None,flags:0,nodeflags:0,field:0,table});let frame=self.owned.frames.last_mut().ok_or_else(||ValueError::invariant("last_mut target absent"))?;let actual=match &mut frame.value{FieldValue::Record(value)=>{let mut slots=Vec::new();slots.try_reserve_exact(count.max(record.map_or(0,|spec|spec.fields.len()))).map_err(|_|allocation())?;let actual=slots.capacity()*size_of::<(u16,FieldValue)>();value.fields=RecordFields::from_empty_slots(slots);actual},FieldValue::List(values)|FieldValue::Tuple(values)=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size_of::<FieldValue>()},FieldValue::Map(values)=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size_of::<(String,FieldValue)>()},FieldValue::Statements(values)=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size_of::<(String,RecordValue)>()},FieldValue::Wire(_)=>0,FieldValue::Value(DslValue::Array(values))=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size_of::<DslValue>()},FieldValue::Value(DslValue::Object(values))=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size_of::<(String,DslValue)>()},_=>return Err(ValueError::invariant("state invariant violated").into())};self.add_capacity(0,actual)?;
   },
   Token::Unsigned{role:Role::TableRows,..}=>{},
   Token::Unsigned{role:Role::TableField,value}=>{let frame=self.owned.frames.last_mut().ok_or_else(||invalid("original table column frame absent"))?;let table=frame.table.as_mut().ok_or_else(||invalid("original table column outside table"))?;if !matches!(table.phase,1|5){return Err(invalid("original table previous column incomplete"))}let id=u16::try_from(value).map_err(|_|invalid("original table column id overflow"))?;if frame.last_id.is_some_and(|last|last>=id)||!frame.record.unwrap().fields.iter().any(|field|field.id==id){return Err(invalid("original table column is unknown or not canonical"))}frame.last_id=Some(id);frame.id=Some(id);table.columns+=1;table.row=0;table.bitmap.clear();table.phase=2;},
   Token::TablePresence{rows,value}=>{let table=self.owned.frames.last_mut().and_then(|frame|frame.table.as_mut()).ok_or_else(||invalid("original table presence frame absent"))?;if rows!=table.rows as u64{return Err(invalid("original table presence rows differ"))}table.dense=value==0;if table.dense||table.rows==0{table.phase=3}},
   Token::TableBitmap{first_row,value}=>{let table=self.owned.frames.last_mut().and_then(|frame|frame.table.as_mut()).ok_or_else(||invalid("original table bitmap frame absent"))?;if first_row!=table.bitmap.len()as u64*8||table.bitmap.len()==table.bitmap.capacity(){return Err(invalid("original table bitmap extent differs"))}table.bitmap.push(value);if table.bitmap.len()==table.rows.div_ceil(8){table.phase=3}},
   Token::Byte(value)if self.owned.frames.last().and_then(|frame|frame.table.as_ref()).is_some_and(|table|table.phase==4&&table.element==super::ELEM_BOOL)=>{let table=self.owned.frames.last_mut().unwrap().table.as_mut().unwrap();if table.bit_count!=0{return Err(invalid("original table bool byte is unconsumed"))}let count=(table.rows-table.row).min(8)as u8;if count<8&&value>>count!=0{return Err(invalid("original table bool padding is not canonical"))}table.bits=value;table.bit_count=count;},
   Token::WirePresence(value)=>{let frame=self.owned.frames.last_mut().ok_or_else(||invalid("original wire frame absent"))?;let FieldValue::Wire(wire)=&mut frame.value else{return Err(invalid("original wire frame differs"))};if value&!7!=0{return Err(invalid("original wire flags are invalid"))}frame.flags=value;if value&1!=0{wire.edge=Some((value&2!=0,Default::default()))}},
   Token::WireNodePresence(value)=>{let frame=self.owned.frames.last_mut().ok_or_else(||invalid("original wire node absent"))?;if value&!3!=0{return Err(invalid("original wire node flags are invalid"))}frame.nodeflags=value;},
   Token::WireLabelPresence(value)=>{let frame=self.owned.frames.last_mut().ok_or_else(||invalid("original wire label absent"))?;if value&!3!=0{return Err(invalid("original wire label flags are invalid"))}frame.nodeflags=value;frame.field=if value&1!=0{6}else if value&2!=0{7}else{8};if frame.field==8{self.dynamic=Some(self.owned.frames.len())}},
   Token::Unsigned{role:Role::FieldId,value}=>{let frame=self.owned.frames.last_mut().ok_or_else(||invalid("original Record field has no frame"))?;let id=u16::try_from(value).map_err(|_|invalid("original Record field id overflow"))?;if frame.last_id.is_some_and(|previous|previous>=id){return Err(invalid("original terminal Record fields are not in canonical order"))}frame.last_id=Some(id);if frame.record.is_some_and(|record|!record.fields.iter().any(|field|field.id==id)){return Err(invalid("original terminal Record contains an unknown field"))}frame.id=Some(id);},
   Token::Tag{value,..}=>match value{super::TAG_VALUE=>{if self.dynamic.is_some(){return Err(invalid("nested original dynamic marker"))}self.dynamic=Some(self.owned.frames.len());},super::TAG_NULL if self.dynamic.is_some()=>{self.owned.scalar=FieldValue::Value(DslValue::Null);self.copy=CopyPhase::Ready},super::TAG_ABSENT=>{self.owned.scalar=FieldValue::Absent;self.copy=CopyPhase::Ready},super::TAG_FALSE|super::TAG_TRUE=>{self.owned.scalar=FieldValue::Bool(value==super::TAG_TRUE);self.copy=CopyPhase::Ready},super::TAG_INT|super::TAG_UINT|super::TAG_F64|super::TAG_STR|super::TAG_STR_INLINE|super::TAG_BYTES|super::TAG_ENUM|super::TAG_TUPLE|super::TAG_LIST|super::TAG_RECORD|super::TAG_MAP|super::TAG_PACKED_F64|super::TAG_PACKED_VARINT|super::TAG_STATEMENTS|super::TAG_TABLE_SOA=>{},super::TAG_BLOCK=>{if self.owned.frames.len()==self.owned.frames.capacity(){return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original block exceeds declared frames"))}let shape=self.shape();self.owned.frames.push(Frame{value:FieldValue::Block(empty_field_box()?),shape,record:None,remaining:1,id:None,last_id:None,key:None,flags:0,nodeflags:0,field:0,table:None});self.add_capacity(0,size_of::<FieldValue>())?;},_=>return Err(invalid("original Record value tag requires a receiving implementation"))},
   Token::Signed(value)=>{self.owned.scalar=match self.shape(){Some(BorrowedShape::UInt)=>FieldValue::UInt(u64::try_from(value).map_err(|_|invalid("negative packed unsigned"))?),Some(BorrowedShape::Enum(_))=>FieldValue::Enum(u32::try_from(value).map_err(|_|invalid("packed enum exceeds u32"))?),_=>FieldValue::Int(value)};self.copy=CopyPhase::Ready},
   Token::F64(bits)=>{self.owned.scalar=FieldValue::Float(f64::from_bits(bits));self.copy=CopyPhase::Ready},
   Token::Unsigned{role:Role::Unsigned,value}=>{self.owned.scalar=FieldValue::UInt(value);self.copy=CopyPhase::Ready},
   Token::Unsigned{role:Role::Enum,value}=>{self.owned.scalar=FieldValue::Enum(u32::try_from(value).map_err(|_|invalid("original enum exceeds u32"))?);self.copy=CopyPhase::Ready},
   Token::Unsigned{role:Role::StringLength,value}=>{let count=usize::try_from(value).map_err(|_|invalid("original text length overflow"))?;self.owned.scalar=FieldValue::Text(String::new());let FieldValue::Text(text)=&mut self.owned.scalar else{unreachable!()};text.try_reserve_exact(count).map_err(|_|allocation())?;let actual=text.capacity();self.add_capacity(0,actual)?;self.copy=if count==0{CopyPhase::Ready}else{CopyPhase::Inline(count)}},
   Token::Unsigned{role:Role::BytesLength,value}=>{let count=usize::try_from(value).map_err(|_|invalid("original byte length overflow"))?;self.owned.scalar=if self.dynamic.is_some(){let mut bytes=Vec::new();bytes.try_reserve_exact(count).map_err(|_|allocation())?;self.add_capacity(0,bytes.capacity())?;FieldValue::Value(DslValue::Bytes(bytes))}else{FieldValue::Bytes64(Default::default())};self.copy=if count==0{CopyPhase::Ready}else{CopyPhase::Bytes(count)}},
   Token::Unsigned{role:Role::Symbol,value}=>{let count=self.cursor.symbol_chars(value).map_err(pack)?;let bytes=self.cursor.symbol_utf8_bytes(value).map_err(pack)?;self.owned.scalar=FieldValue::Text(String::new());let FieldValue::Text(text)=&mut self.owned.scalar else{unreachable!()};text.try_reserve_exact(bytes).map_err(|_|allocation())?;let actual=text.capacity();self.add_capacity(0,actual)?;self.copy=if count==0{CopyPhase::Ready}else{CopyPhase::Symbol{symbol:value,index:0,count}}},
   Token::StringChar(character)=>{let CopyPhase::Inline(remaining)=self.copy else{return Err(invalid("original text copy phase is absent"))};let FieldValue::Text(text)=&mut self.owned.scalar else{return Err(invalid("original text owner absent"))};let width=character.len_utf8();if width>remaining||text.len()+width>text.capacity(){return Err(invalid("original text exceeds admitted capacity"))}text.push(character);self.copy=if width==remaining{CopyPhase::Ready}else{CopyPhase::Inline(remaining-width)}},
   Token::Byte(byte)=>{let CopyPhase::Bytes(remaining)=self.copy else{return Err(invalid("original byte phase is absent"))};if remaining==0{return Err(invalid("original byte exceeds its declared extent"))}match &mut self.owned.scalar{FieldValue::Bytes64(bytes)=>bytes.push_reserved_byte(byte)?,FieldValue::Value(DslValue::Bytes(bytes))=>{if bytes.len()==bytes.capacity(){return Err(invalid("original intrinsic octet exceeds its admitted backing"))}bytes.push(byte)},_=>return Err(invalid("original byte owner absent"))};self.copy=if remaining==1{CopyPhase::Ready}else{CopyPhase::Bytes(remaining-1)}},
   Token::End(_)=>{let frame=self.owned.frames.last().ok_or_else(||invalid("original container close is unmatched"))?;if let Some(table)=&frame.table{if !matches!(table.phase,1|5)||table.columns!=frame.record.unwrap().fields.len(){return Err(invalid("original table columns are incomplete"))}}else if frame.remaining!=0||frame.id.is_some()||frame.key.is_some(){return Err(invalid("original container is incomplete"))}let mut frame=self.owned.frames.pop().unwrap();if let Some(table)=&mut frame.table{self.owned.scratch=std::mem::take(&mut table.bitmap);}self.owned.scalar=frame.value;if self.owned.frames.is_empty(){let FieldValue::Record(record)=std::mem::replace(&mut self.owned.scalar,FieldValue::Absent)else{return Err(invalid("original root is not a Record"))};self.owned.output=Some(record)}else{self.copy=CopyPhase::Ready}},
   Token::Complete{..}=>{if self.owned.output.is_none()||!self.owned.frames.is_empty(){return Err(invalid("original Record output is incomplete"))}self.complete=true},
   _=>return Err(invalid("original Record token requires a receiving implementation")),
  }Ok(())
 }
 /// ⏱️ Performs one genuine parser or materialization action under the original supplied currencies.
 pub fn step<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{let turn=self.act(source,native,effect,true,false);RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work}}
 /// 🧺️ Repeats genuine actions under one shared grant and Work ceiling, so decoding scales with the granted budget instead of the caller's call count; the whole batch is one retained item.
 pub fn advance<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>,units:u64)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{
  let grant=effect.grant();let mut total=RetainedCloneProgress::default();let mut work:u128=0;let mut first=true;
  loop{
   let budget=u64::try_from(u128::from(units).saturating_sub(work)).unwrap_or(u64::MAX);
   if !first&&(self.complete||budget<ACTION_WORK_CEILING||native.checkpoint().is_err()){break}
   let left=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),..grant};
   let turn=self.act(source,native,&mut effect.nested_within(left,budget),first,true);work=work.saturating_add(turn.work);
   let p=match turn.result{Ok(p)=>p,Err(error)=>{let merged=total.checked_add(error.retained_progress()).map(|p|RetainedCloneProgress{copied_items:1,..p});return RetainedWorkOutcome{result:Err(match merged{Ok(p)=>error.with_retained_progress(p),Err(overflow)=>overflow}.into()),work}}};
   if p==RetainedCloneProgress::default(){break}
   total=match total.checked_add(p){Ok(sum)=>RetainedCloneProgress{copied_items:1,..sum},Err(error)=>{self.failed=true;return RetainedWorkOutcome{result:Err(error.into()),work}}};
   first=false;
   if effect.actual().is_some(){break}
  }
  RetainedWorkOutcome{result:Ok(total),work}
 }
 /// 🎬️ One action; a batch checks cancellation between actions itself, and may consume a whole byte payload run at once.
  fn act<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>,checked:bool,runs:bool)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
   self.checkpoint_refused=false;
  let grant=effect.grant();let demand=match self.demands(source){Ok(d)=>d,Err(e)=>return RetainedWorkOutcome{result:Err(e),work:0}};
  if self.failed{return RetainedWorkOutcome{result:Err(invalid("failed original Record receiver requires paid close")),work:0}}
  if self.complete||self.closing||!funded(grant,demand){return RetainedWorkOutcome{result:Ok(Default::default()),work:0}}
  if demand.capacity_bytes>self.maximum.saturating_sub(self.allocated)||native.owned_bytes().checked_add(demand.capacity_bytes).is_none_or(|n|n>native.maximum_bytes()){return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Record allocation maximum exhausted")),work:0}}
   if checked{if let Err(error)=native.checkpoint(){self.checkpoint_refused=true;return RetainedWorkOutcome{result:Err(error),work:0}}}
  let recorded=effect.performed_work();
  let before=self.allocated;let mut work:u128=0;let mut copied_bytes=0;
  if self.owned.scratch.capacity()>0{let released_bytes=self.owned.scratch.capacity();drop(std::mem::take(&mut self.owned.scratch));let progress=RetainedCloneProgress{copied_items:1,released_bytes,..Default::default()};return match effect.performed(1){Ok(true)=>RetainedWorkOutcome{result:Ok(progress),work:effect.performed_work()-recorded},Ok(false)=>{self.failed=true;RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Record scratch release exceeded its original work")),work:effect.performed_work()-recorded}},Err(error)=>{self.failed=true;RetainedWorkOutcome{result:Err(error),work:effect.performed_work()-recorded}}}}
  let result=(||{if self.owned.frames.capacity()==0{work=1;self.owned.frames.try_reserve_exact(self.frames).map_err(|_|allocation())?;let actual=self.owned.frames.capacity()*size_of::<Frame>();self.add_capacity(0,actual)?;return Ok(())}
   if let Some(frame)=self.owned.frames.last_mut(){if let Some(table)=&mut frame.table{if table.phase==6{work=1;let bytes=table.rows.div_ceil(8);table.bitmap.try_reserve_exact(bytes).map_err(|_|allocation())?;let actual=table.bitmap.capacity();table.phase=if table.rows==0{1}else{0};self.add_capacity(0,actual)?;return Ok(())}if table.phase==0{work=1;let FieldValue::List(rows)=&mut frame.value else{return Err(ValueError::invariant("state invariant violated"))};let mut slots=Vec::new();slots.try_reserve_exact(frame.record.unwrap().fields.len()).map_err(|_|allocation())?;let actual=slots.capacity()*size_of::<(u16,FieldValue)>();rows.push(FieldValue::Record(RecordValue{fields:RecordFields::from_empty_slots(slots)}));if rows.len()==table.rows{table.phase=1}self.add_capacity(0,actual)?;return Ok(())}if table.phase==4&&table.row<table.rows&&(table.element==super::ELEM_BOOL&&table.bit_count>0||table.element!=super::ELEM_BOOL&&!table_present(table)){work=1;let value=if table_present(table)&&table.element==super::ELEM_BOOL{FieldValue::Bool(table.bits&1!=0)}else{FieldValue::Absent};let FieldValue::List(rows)=&mut frame.value else{return Err(ValueError::invariant("state invariant violated"))};let FieldValue::Record(row)=&mut rows[table.row]else{return Err(ValueError::invariant("state invariant violated"))};row.fields.insert(frame.id.unwrap(),value);table.row+=1;if table.element==super::ELEM_BOOL{table.bits>>=1;table.bit_count-=1}if table.row==table.rows{table.phase=5}return Ok(())}}}
   if self.owned.frames.last().is_some_and(|frame|matches!(frame.value,FieldValue::Block(_))&&frame.remaining==0){work=1;let frame=self.owned.frames.pop().ok_or_else(||ValueError::invariant("pop target absent"))?;self.owned.scalar=frame.value;self.copy=CopyPhase::Ready;return Ok(())}
   match self.copy{CopyPhase::Ready=>{work=1;return self.attach()},CopyPhase::Symbol{symbol,index,count}=>{work=1;let character=self.cursor.symbol_char(symbol,index).map_err(pack)?.ok_or_else(||invalid("original symbol scalar absent"))?;let FieldValue::Text(text)=&mut self.owned.scalar else{return Err(invalid("original symbol owner absent"))};if text.len()+character.len_utf8()>text.capacity(){return Err(invalid("original symbol exceeds its capacity"))}text.push(character);copied_bytes=character.len_utf8();self.copy=if index+1==count{CopyPhase::Ready}else{CopyPhase::Symbol{symbol,index:index+1,count}};return Ok(())},_=>{}}
   if matches!(self.pending,Some(Token::Byte(_)))&&matches!(self.copy,CopyPhase::Bytes(_)){if let FieldValue::Bytes64(bytes)=&mut self.owned.scalar{if bytes.byte_backing_demand()?.capacity_bytes!=0{work=1;let progress=bytes.reserve_byte_backing(grant)?;self.add_capacity(0,progress.retained_capacity_bytes)?;return Ok(())}}}
   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Bytes64(bytes)=&mut self.owned.scalar{
    let budget=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
    let limit=remaining.min(BYTE_RUN_PAGE).min(grant.maximum_copy_bytes).min(budget);
    let (mut taken,mut born,mut spare)=(0,0usize,None);
    while taken<limit&&spare.is_none(){
     if bytes.reserved_byte_slots()==0{let capacity=bytes.byte_backing_demand()?.capacity_bytes;if capacity==0||capacity>grant.maximum_capacity_bytes.saturating_sub(born){break}born+=bytes.reserve_byte_backing(grant)?.retained_capacity_bytes;continue}
     let page=(limit-taken).min(bytes.reserved_byte_slots());
     let run=self.cursor.take_byte_run(page.min(self.range.1-self.range.0-self.position));
     let moved=if run>0{
      let start=self.range.0+self.position;
      match source.contiguous(start,run){Some(slice)=>{bytes.cold_push_slice(slice);},None=>for index in start..start+run{bytes.push_reserved_byte(source.byte_at(index).ok_or_else(||invalid("original record source byte is absent"))?)?}}
      self.position+=run;run
     }else{let (count,token)=self.cursor.replay_bytes(source,self.range,page,effect,&mut |byte|bytes.push_reserved_byte(byte)).map_err(pack)?;spare=token;count};
     if moved==0{break}
     taken+=moved;
    }
    if born>0{self.add_capacity(0,born)?;}
    if spare.is_some(){self.pending=spare;}
    if taken>0||born>0{work=(taken as u128).max(1);copied_bytes=taken;if taken>0{self.copy=if taken==remaining{CopyPhase::Ready}else{CopyPhase::Bytes(remaining-taken)};}return Ok(())}
   }}}
   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Value(DslValue::Bytes(bytes))=&mut self.owned.scalar{
    let budget=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
    let limit=remaining.min(BYTE_RUN_PAGE).min(grant.maximum_copy_bytes).min(budget).min(bytes.capacity()-bytes.len());
    let run=self.cursor.take_byte_run(limit.min(self.range.1-self.range.0-self.position));
    let (taken,spare)=if run>0{
     let start=self.range.0+self.position;
     match source.contiguous(start,run){Some(slice)=>bytes.extend_from_slice(slice),None=>for index in start..start+run{bytes.push(source.byte_at(index).ok_or_else(||invalid("original record source byte is absent"))?)}}
     self.position+=run;(run,None)
    }else{self.cursor.replay_bytes(source,self.range,limit,effect,&mut |byte|{bytes.push(byte);Ok(())}).map_err(pack)?};
    if spare.is_some(){self.pending=spare;}
    if taken>0{work=taken as u128;copied_bytes=taken;self.copy=if taken==remaining{CopyPhase::Ready}else{CopyPhase::Bytes(remaining-taken)};return Ok(())}
   }}}
   if let Some(token)=self.pending.take(){work=1;let bytes=match token{Token::StringChar(c)=>c.len_utf8(),Token::Byte(_)|Token::TableBitmap{..}=>1,_=>0};let result=self.token(token);if result.is_ok(){copied_bytes=bytes}return result}
   let parser_before=self.cursor.allocated_bytes();let turn=self.cursor.advance(source,self.range,&mut self.position,&mut self.sealed,demand.capacity_bytes,&mut effect.nested(grant));work=turn.work;let after=self.cursor.allocated_bytes();self.add_capacity(parser_before,after)?;if turn.result.is_ok(){copied_bytes=demand.copy_bytes}if let Some(token)=turn.result.map_err(pack)?{self.pending=Some(token)}Ok(())})();
  let born=self.allocated-before;let progress=RetainedCloneProgress{copied_items:usize::from(result.is_ok()&&work>0||born>0||copied_bytes>0),copied_bytes,retained_capacity_bytes:born,..Default::default()};
  let owed=work.saturating_sub(effect.performed_work()-recorded);
  let recorded_owed=match u64::try_from(owed){Ok(0)=>Ok(true),Ok(owed)=>effect.performed(owed),Err(_)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Record work does not fit one effect"))};
  let result=result.and_then(|()|match recorded_owed{Ok(true)=>Ok(()),Ok(false)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Record action exceeded its original work")),Err(error)=>Err(error)});
  let result=result.and_then(|()|if born>0{native.charge(born)}else{Ok(())}).map(|()|progress).map_err(|error|error.with_retained_progress(progress));
  if result.is_err(){self.failed=true}
  RetainedWorkOutcome{result,work:effect.performed_work()-recorded}
 }
  /// ⏱️ Confirms the last refusal happened at the checkpoint before any action mutation.
  pub fn checkpoint_refused_before_action(&self)->bool{self.checkpoint_refused&&!self.failed&&!self.closing&&!self.closed}
  /// 🧹️ Clears the proof before a caller begins a new scoped attempt.
  pub fn clear_checkpoint_refusal(&mut self){self.checkpoint_refused=false;}
  pub fn is_ready(&self)->bool{self.complete&&!self.closing&&self.owned.output.is_some()}
 pub fn take_into(&mut self,output:&mut Option<RecordValue>,grant:RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneProgress>{let mut work=0;let result=(||{let demand=RetirementDemand{depth:1,..Default::default()};if !self.is_ready()||output.is_some()||!funded(grant,demand){return Ok(Default::default())}work=1;*output=self.owned.output.take();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work}}
 /// 🪶️ Moves the one exact dynamic payload while retaining empty Record backing for paid close.
 pub fn take_value_into(&mut self,field:u16,output:&mut Option<DslValue>,grant:RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneProgress>{let mut work=0;let result=(||{
  let demand=RetirementDemand{depth:1,..Default::default()};
  if !self.is_ready()||output.is_some()||!funded(grant,demand){return Ok(Default::default())}
  work=1;let record=self.owned.output.as_mut().ok_or_else(||invalid("original dynamic Record output is absent"))?;
  if record.fields.len()!=1{return Err(invalid("original dynamic Record must contain exactly its declared field"))}
  let value=record.fields.get_mut(&field).ok_or_else(||invalid("original dynamic Record field changed"))?;
  if !matches!(value,FieldValue::Value(_)){return Err(invalid("original dynamic Record payload is absent or already moved"))}
  let FieldValue::Value(value)=std::mem::replace(value,FieldValue::Absent)else{unreachable!()};
  *output=Some(value);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 })();RetainedWorkOutcome{result,work}}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.closed{return Ok(Default::default())}if !self.closing{return Ok(RetirementDemand{depth:1,..Default::default()})}if let Some(owned)=&self.retiring{if !owned.terminal_is_empty(){return owned.next_demand(body)}return Ok(RetirementDemand{depth:1,..Default::default()})}if !self.cursor.terminal_is_empty(){return self.cursor.source_close_demands().map_err(pack)}Ok(RetirementDemand{depth:1,..Default::default()})}
 /// ⛽️ Quotes the resident record retirement action and its retained child.
 pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
  if self.closed { return Ok(0); }
  if self.closing {
   if let Some(owned) = &self.retiring {
    if !owned.terminal_is_empty() { return owned.next_computational_work(body); }
   }
  }
  Ok(1)
 }
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  use semio_framework_value::RetainedWorkPoll::Complete;
  let grant=effect.grant();let done=|result:Result<RetainedCloneStep,ValueError>,work:u128|Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work});
  if self.closed{return done(Ok(RetainedCloneStep::Complete(Default::default())),0)}
  let demand=match self.close_demands(grant.maximum_copy_bytes){Ok(d)=>d,Err(error)=>return done(Err(error),0)};
  if !funded(grant,demand){return done(Ok(RetainedCloneStep::Progress(Default::default())),0)}
   match self.close_work_demand(body).and_then(|work| effect.remaining_work_units().map(|remaining| remaining >= work)) {
    Ok(true) => {}
    Ok(false) => return done(Ok(RetainedCloneStep::Progress(Default::default())), 0),
    Err(error) => return done(Err(error), 0),
   }
  if !self.closing{let original=std::mem::take(&mut*self.owned);let result=match ControlledRetirement::new(original){Ok(owned)=>{self.retiring=Some(owned);self.pending=None;self.closing=true;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))},Err((error,original))=>{*self.owned=original;Err(error)}};let recorded=match effect.performed(1){Ok(true)=>Ok(()),Ok(false)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Record close exceeded its original work")),Err(error)=>Err(error)};return done(result.and(recorded.map(|()|RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))),1)}
  if let Some(owned)=&mut self.retiring{if !owned.terminal_is_empty(){return owned.step(body,effect)}self.retiring=None;let recorded=match effect.performed(1){Ok(true)=>Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),Ok(false)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Record close exceeded its original work")),Err(error)=>Err(error)};return done(recorded,1)}
  if !self.cursor.terminal_is_empty(){let turn=self.cursor.close_step(effect);return Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(|error|pack(error).into()),work:turn.work})}
  self.closed=true;let recorded=match effect.performed(1){Ok(true)=>Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()})),Ok(false)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Record close exceeded its original work")),Err(error)=>Err(error)};done(recorded,1)
 }
 pub fn terminal_is_empty(&self)->bool{self.closed&&self.cursor.terminal_is_empty()&&self.retiring.is_none()}
}
impl Drop for RetainedRecordReceiving{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original Record receiver abandoned its paid partial owners");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.owned)}}}}
pub struct ReceivingRetirement(ManuallyDrop<RetainedRecordReceiving>);
impl semio_framework_value::retirement::RetireOwned for RetainedRecordReceiving{
 type RetirementCursor=ReceivingRetirement;
 fn retirement_seed(self)->Self::RetirementCursor{ReceivingRetirement(ManuallyDrop::new(self))}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<ReceivingRetirement>())}
 fn controlled_retirement_supported()->bool{true}
}
impl ReceivingRetirement{
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::retirement::RetirementStep{use semio_framework_value::retirement::RetirementStep;match self.0.close_step(body,effect){semio_framework_value::RetainedWorkPoll::Pending{work}=>RetirementStep::Pending(work),semio_framework_value::RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress))=>RetirementStep::Progress(progress,turn.work),Err(error)=>RetirementStep::Failure(error,turn.work)}}}
}
impl semio_framework_value::retirement::RetirementCursor for ReceivingRetirement{
 fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.0.close_demands(body)}
 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.0.close_work_demand(body)}
 semio_framework_value::native_retirement_reply!();
 fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.0.close_demands(usize::MAX)?.depth)}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(self.0.close_demands(usize::MAX)?.copy_bytes)}
 fn next_selected_work_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.0.close_demands(body)?.copy_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{self.0.close_demands(usize::MAX).ok().map(|demand|demand.release_bytes)}
 fn next_birth_bytes(&self,body:usize)->Option<usize>{self.0.close_demands(body).ok().map(|demand|demand.capacity_bytes)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
impl Drop for ReceivingRetirement{fn drop(&mut self){assert!(std::thread::panicking()||self.0.terminal_is_empty(),"original Record retirement lost its partial owners");if self.0.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.0)}}}}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
