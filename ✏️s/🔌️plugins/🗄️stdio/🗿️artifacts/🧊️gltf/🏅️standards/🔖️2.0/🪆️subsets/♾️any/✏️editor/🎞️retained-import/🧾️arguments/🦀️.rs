//! 🧾️ Bounded lookup of an original glTF file-command object.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,ValueError,ValueRefusalKind};

const ROW_WORK:u64=128;
const MAXIMUM_FILES:usize=4096;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}

/// 🏷️ Fields used by the retained file work.
#[derive(Clone,Copy)]
pub enum Field{Index,Total,Name,Payload,Sequence,Mode,Id,Slot}
impl Field{fn index(self)->usize{self as usize}}
fn field(key:&str)->Option<Field>{match key{"index"=>Some(Field::Index),"total"=>Some(Field::Total),"name"=>Some(Field::Name),"payload"=>Some(Field::Payload),"pickSequence"=>Some(Field::Sequence),"mode"=>Some(Field::Mode),"id"=>Some(Field::Id),"slot"=>Some(Field::Slot),_=>None}}

/// 🔎️ Retains only indices into the same owned command, preserving first-member semantics.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct Arguments{rows:[Option<usize>;8],next:usize,source:Option<(usize,usize,u64,u64)>,ready:bool}
impl Arguments{
 pub fn ready(&self)->bool{self.ready}
 fn entries<'a>(&self,args:&'a DslValue)->Result<&'a [(String,DslValue)],ValueError>{let DslValue::Object(entries)=args else{return Err(invalid("file arguments are invalid"))};if self.source.is_some_and(|(address,length,_,_)|address!=entries.as_ptr() as usize||length!=entries.len()){return Err(ValueError::invariant("file argument source changed"))}Ok(entries)}
 /// ⏱️ Examines whole rows under a fixed work charge and yields between bounded batches.
 pub fn scan(&mut self,args:&DslValue,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"the file import was cancelled").into())}
  let entries=self.entries(args)?;let binding=(entries.as_ptr() as usize,entries.len(),cx.operation().0,cx.generation().0);if self.source.is_some_and(|source|source!=binding){return Err(ValueError::invariant("file argument caller changed").into())}
  if self.ready{return Ok(true)}let count=usize::try_from(cx.fuel_remaining()/ROW_WORK).unwrap_or(usize::MAX).min(256);if count==0{return Ok(false)}self.source=Some(binding);let start=self.next;let end=start.saturating_add(count).min(entries.len());
  while self.next<end{let index=self.next;if let Some(field)=field(&entries[index].0){let slot=&mut self.rows[field.index()];if slot.is_none(){*slot=Some(index)}}self.next+=1;}cx.consume_work(((end-start) as u128)*u128::from(ROW_WORK));
  self.ready=self.next==entries.len();Ok(self.ready)
 }
 /// 📖️ Borrows a string field from the same original command.
 pub fn text<'a>(&self,args:&'a DslValue,field:Field)->Option<&'a str>{if !self.ready{return None}let entries=self.entries(args).ok()?;self.rows[field.index()].and_then(|index|entries[index].1.as_str())}
 /// 🔢️ Validates the ordered file index and total.
 pub fn counts(&self,args:&DslValue)->Result<(usize,usize),ValueError>{
  if !self.ready{return Err(ValueError::invariant("file arguments are not scanned"))}let entries=self.entries(args)?;let number=|field:Field,default:f64|->Result<usize,ValueError>{let value=self.rows[field.index()].and_then(|index|entries[index].1.as_f64()).unwrap_or(default);if !value.is_finite()||value<0.0||value.fract()!=0.0||value>MAXIMUM_FILES as f64{return Err(invalid("the file count is invalid"))}Ok(value as usize)};let index=number(Field::Index,0.0)?;let total=number(Field::Total,1.0)?;if total==0||index>=total{return Err(invalid("the file count is invalid"))}Ok((index,total))
 }
 /// 📥️ Lends the original payload String without cloning its allocation.
 pub fn payload_mut<'a>(&self,args:&'a mut DslValue)->Result<&'a mut String,ValueError>{
  if !self.ready{return Err(ValueError::invariant("file arguments are not scanned"))}self.entries(args)?;let index=self.rows[Field::Payload.index()].ok_or_else(||invalid("a file is required"))?;let DslValue::Object(entries)=args else{unreachable!()};match &mut entries[index].1{DslValue::String(text)=>Ok(text),_=>Err(invalid("a file is required"))}
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
