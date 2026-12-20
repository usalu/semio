//! 📜 Finite measurement and copying of staged diagnostic fragments.
use super::{pieces::{Piece,PieceCursor},RetainedDiagnosticSpec};
use semio_framework_replication_mutation::MUTATION_MESSAGE_ENTRY_BYTES;
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
use semio_framework_replication_retained_field::retained_mutation_demand_fits;
use std::mem::{ManuallyDrop,size_of};

const WINDOW:usize=1024;
fn invalid()->ValueError{ValueError::invariant("diagnostic message custody changed")}

/// 📏 Measures one piece at a time, then copies the same pieces into funded text.
#[derive(Default)]
pub(super) struct DiagnosticMessage{measure:PieceCursor,render:PieceCursor,length:usize,offset:usize,carry:[u8;3],carry_len:usize,measured:bool,done:bool}
impl DiagnosticMessage{
 pub(super) fn is_done(&self)->bool{self.done}
 pub(super) fn demand<const N:usize>(&self,spec:&RetainedDiagnosticSpec,slots:&[ManuallyDrop<Option<String>>;N],list:&[String],total:usize,has_list:bool,text:&Option<String>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  if self.done{return Err(invalid())}
  let fixed=size_of::<Self>()+size_of::<String>();
  if !self.measured{let piece=self.measure.current(spec,slots,list,total)?;let n=piece.text().map_or(0,str::len);if self.length.checked_add(n).ok_or_else(invalid)?>if has_list{usize::MAX}else{MUTATION_MESSAGE_ENTRY_BYTES}{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic message exceeds its row bound"))}return Ok(RetirementDemand{copy_bytes:fixed,depth:1,..Default::default()})}
  if text.is_none(){return Ok(RetirementDemand{copy_bytes:fixed,capacity_bytes:self.length,depth:1,..Default::default()})}
  let piece=self.render.current(spec,slots,list,total)?;let n=piece.text().map_or(0,|part|part.len().saturating_sub(self.offset)).min(body.max(1)).min(WINDOW).min(usize::try_from(max.saturating_sub(1)).unwrap_or(usize::MAX));
  Ok(RetirementDemand{copy_bytes:fixed+n,depth:1,..Default::default()})
 }
 pub(super) fn work_demand<const N:usize>(&self,spec:&RetainedDiagnosticSpec,slots:&[ManuallyDrop<Option<String>>;N],list:&[String],total:usize,has_list:bool,text:&Option<String>,body:usize,max:u64)->Result<u64,ValueError>{
  let demand=self.demand(spec,slots,list,total,has_list,text,body,max)?;let work=if self.measured&&text.is_some(){1+(demand.copy_bytes-size_of::<Self>()-size_of::<String>()) as u64}else{1};Ok(if work<=max{work}else{0})
 }
 pub(super) fn step<const N:usize>(&mut self,spec:&RetainedDiagnosticSpec,slots:&[ManuallyDrop<Option<String>>;N],list:&[String],total:usize,has_list:bool,text:&mut Option<String>,body:usize,max:u64,grant:RetainedCloneGrant)->Result<(RetainedCloneProgress,u128),ValueError>{
  let demand=self.demand(spec,slots,list,total,has_list,text,body,max)?;if !retained_mutation_demand_fits(demand,grant)||self.work_demand(spec,slots,list,total,has_list,text,body,max)?==0{return Ok((Default::default(),0))}
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let mut work=1;
  if !self.measured{let piece=self.measure.current(spec,slots,list,total)?;match piece{Piece::Done=>self.measured=true,_=>{self.length+=piece.text().map_or(0,str::len);self.measure.advance(spec,list.len())?}}}
  else if text.is_none(){let mut result=String::new();result.try_reserve_exact(self.length).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic message allocation refused"))?;progress.retained_capacity_bytes=result.capacity();*text=Some(result)}
  else{let piece=self.render.current(spec,slots,list,total)?;match piece{
   Piece::Done=>{if self.carry_len!=0||text.as_ref().ok_or_else(invalid)?.len()!=self.length{return Err(invalid())}self.done=true},
   Piece::Skip=>self.render.advance(spec,list.len())?,
   _=>{let part=piece.text().ok_or_else(invalid)?;if self.offset==part.len(){self.offset=0;self.render.advance(spec,list.len())?}else{
    let n=demand.copy_bytes-size_of::<Self>()-size_of::<String>();if n==0{return Ok((Default::default(),0))}let end=self.offset.checked_add(n).ok_or_else(invalid)?;let source=part.as_bytes().get(self.offset..end).ok_or_else(invalid)?;let mut bytes=[0u8;WINDOW+3];bytes[..self.carry_len].copy_from_slice(&self.carry[..self.carry_len]);bytes[self.carry_len..self.carry_len+n].copy_from_slice(source);let received=&bytes[..self.carry_len+n];let valid=match std::str::from_utf8(received){Ok(value)=>value,Err(error) if error.error_len().is_none()=>std::str::from_utf8(&received[..error.valid_up_to()]).map_err(|_|invalid())?,Err(_)=>return Err(invalid())};let rest=&received[valid.len()..];self.carry.get_mut(..rest.len()).ok_or_else(invalid)?.copy_from_slice(rest);self.carry_len=rest.len();let target=text.as_mut().ok_or_else(invalid)?;if target.capacity()-target.len()<valid.len(){return Err(invalid())}target.push_str(valid);self.offset=end;work+=n as u128;
   }}
  }}
  if !progress.fits(grant){return Err(invalid().with_retained_progress(progress))}Ok((progress,work))
 }
}
