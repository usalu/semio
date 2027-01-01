//! 📝️ Bounded, identity-bound reads of original UTF-8 diagnostic text.
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value_paged_text::paged_text::{TextReadCursor,TextReadView};
use std::{mem::size_of,task::Poll};

/// 📖️ A paid cursor owns only inline state and never retains its borrowed source.
#[derive(Default)]
pub(super) struct DiagnosticTextReader{cursor:TextReadCursor,identity:Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>,offset:usize,carry:[u8;4],carried:usize}

/// 📊️ The actual source bytes, work and completion of one admitted turn.
pub(super) struct DiagnosticTextStep{pub(super) copied:usize,pub(super) work:u64,pub(super) finished:bool}

impl DiagnosticTextReader{
 /// 🔄️ Clears inline state after the current source has completed.
 pub(super) fn reset(&mut self){*self=Self::default();}
 fn check(&self,view:TextReadView<'_>)->Result<(),ValueError>{if self.identity.is_some_and(|identity|identity!=view.identity())||self.offset>view.len(){return Err(ValueError::invariant("diagnostic text source changed"))}Ok(())}
 /// 📐️ Quotes inline cursor state and an upper bound on the next source window.
 pub(super) fn quote(&self,view:TextReadView<'_>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
  self.check(view)?;if maximum==0{return Ok((RetirementDemand::default(),0))}
  let count=view.len().saturating_sub(self.offset).min(body).min(2048).min(usize::try_from(maximum-1).unwrap_or(usize::MAX));
  if count==0&&self.offset<view.len(){return Ok((RetirementDemand::default(),0))}
  Ok((RetirementDemand{copy_bytes:size_of::<Self>()+count,depth:1,..Default::default()},1+count as u64))
 }
 /// ▶️ Advances one admitted window and reports actual bytes even when a chunk traversal is pending.
 pub(super) fn append(&mut self,view:TextReadView<'_>,body:usize,maximum:u64,output:&mut String)->Result<DiagnosticTextStep,ValueError>{
  self.check(view)?;let (_,work)=self.quote(view,body,maximum)?;if work==0{return Ok(DiagnosticTextStep{copied:0,work:0,finished:false})}
  let count=(work-1) as usize;self.identity=Some(view.identity());let mut bytes=[0u8;2052];bytes[..self.carried].copy_from_slice(&self.carry[..self.carried]);
  let copied=match self.cursor.copy_step(view,self.offset,&mut bytes[self.carried..self.carried+count])?{Poll::Pending=>0,Poll::Ready(n)=>n};
  let total=self.carried+copied;let valid=match std::str::from_utf8(&bytes[..total]){Ok(_)=>total,Err(error) if error.error_len().is_none()=>error.valid_up_to(),Err(_)=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"diagnostic text is not UTF-8"))};
  if output.len().checked_add(valid).is_none_or(|length|length>output.capacity()){return Err(ValueError::invariant("diagnostic text exceeded its admitted capacity"))}
  output.push_str(std::str::from_utf8(&bytes[..valid]).map_err(|_|ValueError::invariant("diagnostic UTF-8 prefix changed"))?);self.carried=total-valid;self.carry[..self.carried].copy_from_slice(&bytes[valid..total]);self.offset+=copied;
  let finished=self.offset==view.len();if finished&&self.carried!=0{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"diagnostic text ends inside a character"))}
  Ok(DiagnosticTextStep{copied,work:1+copied as u64,finished})
 }
}
