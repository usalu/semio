//! 🧩 Bounded traversal of retained diagnostic message fragments.
use super::{RetainedDiagnosticPart,RetainedDiagnosticSpec};
use semio_framework_value::ValueError;
use std::mem::ManuallyDrop;

/// 🧮 One borrowed fragment or a bounded decimal count.
pub(super) enum Piece<'a>{Text(&'a str),Count{bytes:[u8;20],start:usize},Skip,Done}
impl Piece<'_>{
 pub(super) fn text(&self)->Option<&str>{match self{Self::Text(text)=>Some(text),Self::Count{bytes,start}=>Some(std::str::from_utf8(&bytes[*start..]).expect("decimal digits are UTF-8")),Self::Skip|Self::Done=>None}}
}
fn count(mut value:usize)->Piece<'static>{let mut bytes=[0;20];let mut start=bytes.len();loop{start-=1;bytes[start]=b'0'+(value%10)as u8;value/=10;if value==0{return Piece::Count{bytes,start}}}}

/// 📍 Constant-size position in message parts and staged list values.
#[derive(Clone,Copy,Default)]
pub(super) struct PieceCursor{part:usize,list:usize,separator:bool}
impl PieceCursor{
 pub(super) fn current<'a,const N:usize>(&self,spec:&'a RetainedDiagnosticSpec,slots:&'a [ManuallyDrop<Option<String>>;N],list:&'a [String],total:usize)->Result<Piece<'a>,ValueError>{
  let parts=spec.parts().ok_or_else(||ValueError::invariant("diagnostic parts exceed their bound"))?;
  if parts.is_empty(){return Ok(if self.part==0{Piece::Text(spec.message)}else{Piece::Done})}
  let Some(part)=parts.get(self.part)else{return Ok(Piece::Done)};
  Ok(match part{
   RetainedDiagnosticPart::Text(text)=>Piece::Text(text),
   RetainedDiagnosticPart::Target(index)|RetainedDiagnosticPart::Detail(index)=>Piece::Text(slots.get(*index).and_then(|slot|slot.as_deref()).ok_or_else(||ValueError::invariant("diagnostic slot is not staged"))?),
   RetainedDiagnosticPart::ListCount=>count(list.len()),
   RetainedDiagnosticPart::TotalCount=>count(total),
   RetainedDiagnosticPart::ListJoined=>if self.list>=list.len(){Piece::Skip}else if self.separator{Piece::Text(", ")}else{Piece::Text(&list[self.list])},
  })
 }
 pub(super) fn advance(&mut self,spec:&RetainedDiagnosticSpec,list_len:usize)->Result<(),ValueError>{
  let parts=spec.parts().ok_or_else(||ValueError::invariant("diagnostic parts exceed their bound"))?;
  if parts.is_empty(){self.part=1;return Ok(())}
  match parts.get(self.part){
   Some(RetainedDiagnosticPart::ListJoined) if self.list<list_len=>{if self.separator{self.separator=false}else{self.list+=1;if self.list<list_len{self.separator=true}else{self.part+=1;self.list=0}}},
   Some(_)=>{self.part+=1;self.list=0;self.separator=false},
   None=>return Err(ValueError::invariant("diagnostic parts already complete")),
  }
  Ok(())
 }
}
