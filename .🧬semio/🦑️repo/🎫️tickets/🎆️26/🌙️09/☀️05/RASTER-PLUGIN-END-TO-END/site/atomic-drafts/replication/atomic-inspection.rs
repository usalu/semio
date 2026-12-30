//! 🧮️ Paid inspection of one sealed atomic causal row at a time.
use super::{is_atomic_backbone_tool,prepared_header::PreparedAtomicPayload,ATOMIC_BACKBONE_MAXIMUM_BYTES};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits,retirement::controlled::ControlledRetirement};
use std::mem::size_of;

const ROWS:usize=super::super::DOCUMENT_BACKBONE_BATCH_MAXIMUM_ENVELOPES;
const IDENT:usize=super::super::DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES;
fn invalid(text:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,text)}

/** 🧷️ A borrowed inspection only; no row or partial group establishes archive coverage. */
pub struct AtomicGroupInspection<'a>{
 payload:Option<PreparedAtomicPayload<'a>>,document:&'a str,actor:Option<&'a str>,
 row:Option<crate::MutationEnvelope>,retiring:Option<ControlledRetirement<crate::MutationEnvelope>>,
 spans:[u32;ROWS],count:usize,current:(usize,usize),scan:usize,byte:usize,
 author:[u8;IDENT],author_len:usize,transaction:[u8;IDENT],transaction_len:usize,tool:[u8;IDENT],tool_len:usize,
 phase:u8,cancelled:bool,last_work:u64,
}
impl<'a> AtomicGroupInspection<'a>{
 /// 📥️ Moves the exact verified source and paid receiver into one funded inspection owner.
 pub fn birth_work()->u64{ROWS as u64}
 pub fn birth(input:&mut Option<PreparedAtomicPayload<'a>>,out:&mut Option<Self>,document:&'a str,actor:Option<&'a str>,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
  let demand=RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()};
  if work<Self::birth_work()||out.is_some()||!retained_clone_grant_admits(grant,demand){return Ok(None)}
  if document.is_empty()||input.as_ref().is_none_or(|value|value.byte_len()>ATOMIC_BACKBONE_MAXIMUM_BYTES){return Err(invalid("atomic inspection has no bounded original"))}
  let payload=input.take().expect("checked original");
  *out=Some(Self{payload:Some(payload),document,actor,row:None,retiring:None,spans:[0;ROWS],count:0,current:(0,0),scan:0,byte:0,author:[0;IDENT],author_len:0,transaction:[0;IDENT],transaction_len:0,tool:[0;IDENT],tool_len:0,phase:0,cancelled:false,last_work:Self::birth_work()});
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 pub fn last_turn_work(&self)->u64{self.last_work}
 pub fn row(&self)->Option<&crate::MutationEnvelope>{(self.phase==3&&!self.cancelled).then_some(self.row.as_ref()).flatten()}
 pub fn row_ordinal(&self)->Option<usize>{self.row().map(|_|self.count-1)}
 pub fn row_retirement_pending(&self)->bool{self.phase==3&&!self.cancelled}
 pub fn inspected_rows(&self)->usize{self.count}
 pub fn is_complete(&self)->bool{self.phase==4&&!self.cancelled}
 pub fn terminal_is_empty(&self)->bool{self.payload.is_none()&&self.row.is_none()&&self.retiring.is_none()}
 pub fn cancel(&mut self){self.cancelled=true;if let Some(payload)=self.payload.as_mut(){payload.cancel()}}
 fn payload(&self)->Result<&PreparedAtomicPayload<'a>,ValueError>{self.payload.as_ref().ok_or_else(||invalid("atomic inspection is closing"))}
 fn own_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<usize>()*4+size_of::<u32>()+1,depth:1,..Default::default()}}
 /// ⚖️ Quotes bounded comparison work independently of the physical grant.
 pub fn next_turn_work(&self)->Result<u64,ValueError>{
  if self.cancelled||self.phase>=3{return Ok(0)}
  if self.phase==0{let payload=self.payload()?;return if payload.is_complete()||payload.row_ready(){Ok(1)}else{payload.next_turn_work()}}
  if self.phase==1{let row=self.row.as_ref().ok_or_else(||invalid("atomic row is absent"))?;let tx=row.transaction.as_ref().ok_or_else(||invalid("atomic transaction is absent"))?;return Ok((4*(row.document_id.0.len()+row.actor.0.len()+tx.id.len()+tx.tool.len()+row.mutation_id.0.len()+1)) as u64)}
  if self.scan<self.count{let len=((self.spans[self.scan]&255)+1) as usize;if len==self.current.1-self.current.0{return Ok(2)}}
  Ok(1)
 }
 pub fn next_turn_demand(&self,_body:usize)->Result<RetirementDemand,ValueError>{
  if self.cancelled||self.phase>=3{return Ok(Default::default())}
  if self.phase==0 {let payload=self.payload()?;if payload.is_complete(){return Ok(Self::own_demand())}let mut d=payload.next_turn_demand(4096)?;if payload.row_ready(){d.copy_bytes+=size_of::<(usize,usize)>();}return Ok(d)}
  if self.phase==1{return Ok(RetirementDemand{copy_bytes:3*IDENT+size_of::<usize>()*4,depth:1,..Default::default()})}
  Ok(Self::own_demand())
 }
 /// ⏱️ Advances the source receiver or compares at most one pair of original identity bytes.
 pub fn step(&mut self,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
  self.last_work=0;if work==0||self.cancelled||self.phase>=3{return Ok(None)}
  let demand=self.next_turn_demand(4096)?;if !retained_clone_grant_admits(grant,demand){return Ok(None)}
  if self.phase==0 {
   let payload=self.payload.as_mut().ok_or_else(||invalid("atomic inspection is closing"))?;
   if payload.is_complete(){if self.count==0{self.last_work=1;return Err(invalid("atomic group is empty"))}self.phase=4;self.last_work=1;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
   if payload.row_ready(){let span=payload.current_mutation_span()?.ok_or_else(||invalid("atomic row lacks original identity"))?;let mut p=payload.take_row(&mut self.row,grant,work)?;self.last_work=payload.last_turn_work();if let Some(value)=p.as_mut(){value.copied_bytes+=size_of::<(usize,usize)>();self.current=span;self.phase=1;}return Ok(p)}
   let result=payload.step(grant,work);self.last_work=payload.last_turn_work();return result
  }
  if self.phase==1 {
   let row=self.row.as_ref().ok_or_else(||invalid("atomic row is absent"))?;let tx=row.transaction.as_ref().ok_or_else(||invalid("atomic transaction is absent"))?;
   let author=row.actor.0.as_bytes();let transaction=tx.id.as_bytes();let tool=tx.tool.as_bytes();let cost=4*(row.document_id.0.len()+author.len()+transaction.len()+tool.len()+row.mutation_id.0.len()+1);
   if work<(cost as u64){return Ok(None)}self.last_work=cost as u64;
   if row.document_id.0!=self.document||author.is_empty()||self.actor.is_some_and(|expected|author!=expected.as_bytes())||transaction.is_empty()||!is_atomic_backbone_tool(&tx.tool)||row.mutation_id.0.is_empty()||author.len()>IDENT||transaction.len()>IDENT||tool.len()>IDENT||self.current.1-self.current.0!=row.mutation_id.0.len()||self.current.1>ATOMIC_BACKBONE_MAXIMUM_BYTES{return Err(invalid("atomic row does not match its group"))}
   if self.count==0{self.author[..author.len()].copy_from_slice(author);self.author_len=author.len();self.transaction[..transaction.len()].copy_from_slice(transaction);self.transaction_len=transaction.len();self.tool[..tool.len()].copy_from_slice(tool);self.tool_len=tool.len();}
   else if author!=&self.author[..self.author_len]||transaction!=&self.transaction[..self.transaction_len]||tool!=&self.tool[..self.tool_len]{return Err(invalid("atomic group identity changed"))}
   self.scan=0;self.byte=0;self.phase=2;self.last_work=cost as u64;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
  }
  if self.scan==self.count {
   let (start,end)=self.current;let len=end-start;if len==0||len>IDENT||start>=ATOMIC_BACKBONE_MAXIMUM_BYTES||self.count>=ROWS{return Err(invalid("atomic identity range exceeds bound"))}
   self.spans[self.count]=((start as u32)<<8)|((len-1) as u32);self.count+=1;self.phase=3;
  }else{
   let encoded=self.spans[self.scan];let start=(encoded>>8) as usize;let len=((encoded&255)+1) as usize;let current_len=self.current.1-self.current.0;
   if len!=current_len{self.scan+=1;self.byte=0;self.last_work=1;}else{
    if work<2{return Ok(None)}self.last_work=2;
    let source=self.payload()?;let left=source.original_byte(start+self.byte).ok_or_else(||invalid("atomic prior identity source disappeared"))?;let right=source.original_byte(self.current.0+self.byte).ok_or_else(||invalid("atomic current identity source disappeared"))?;
    if left!=right{self.scan+=1;self.byte=0;}else{self.byte+=1;if self.byte==len{return Err(invalid("atomic mutation identity is duplicated"))}}
   }
  }
  if self.last_work==0{self.last_work=1}Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 /// ♻️ Returns the inspected original row before a later row may be read.
 pub fn retire_row(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if let Some(retiring)=self.retiring.as_mut(){if !retiring.terminal_is_empty(){return retiring.step(body,effect)}}
  let result=self.retire_row_next(effect).map(RetainedCloneStep::Progress).map_err(Into::into);RetirementPollExit::settle(effect,result)
 }
 fn retire_row_next(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.row.is_none()&&self.retiring.is_none(){return Ok(Default::default())}
  if !self.cancelled&&self.phase!=3{return Err(invalid("atomic row is not ready for retirement"))}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<crate::MutationEnvelope>>()+size_of::<Option<ControlledRetirement<crate::MutationEnvelope>>>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(Default::default())}
  if self.retiring.is_some(){self.retiring=None;if !self.cancelled{self.phase=0}}else{let row=self.row.take().expect("original row");match ControlledRetirement::new(row){Ok(value)=>self.retiring=Some(value),Err((error,original))=>{self.row=Some(original);return Err(error)}}}
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
 /// 🧹️ Retires the row and receiver before relinquishing the sealed source.
 pub fn close(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  self.cancel();if self.row.is_some()||self.retiring.is_some(){return self.retire_row(body,effect)}
  if let Some(payload)=self.payload.as_mut(){if !payload.terminal_is_empty(){return payload.close(body,effect)}}
  let result=self.close_next(effect).map(RetainedCloneStep::Progress).map_err(Into::into);RetirementPollExit::settle(effect,result)
 }
 fn close_next(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.payload.is_none(){return Ok(Default::default())}let demand=RetirementDemand{copy_bytes:size_of::<Option<PreparedAtomicPayload<'_>>>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(Default::default())}
  self.payload=None;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
}
impl Drop for AtomicGroupInspection<'_>{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"atomic inspection still owns its source or row")}}

#[cfg(test)]
#[path = "atomic-inspection-test.rs"]
mod tests;
