//! 🧩️ Admits a prepared atomic header while retaining its sealed original sections.
use super::{VerifiedAtomicBackbone,PREPARED_ATOMIC_EDIT_TAG};
use crate::binary::retained::RetainedCausalBatchReceiver;
use semio_framework_replication_wire_core::{OriginalWireSourceIdentity,RetainedWireByteSource};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits,retirement::controlled::ControlledRetirement};
use std::mem::size_of;

const MAX_ID:usize=super::super::DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES;
fn invalid(text:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,text)}

/// 🪪️ Checks a reborrow against one immutable section generation without owning its source.
pub struct PreparedAtomicReborrow {
 identity:super::AtomicSealedSourceIdentity,
 retired:bool,
}
impl PreparedAtomicReborrow {
 /// 🎟️ Admits a source identity under the caller's retained work grant.
 pub fn admit(source:&VerifiedAtomicBackbone<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let demand=RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}
  Ok(Some((Self{identity:source.sealed_identity(),retired:false},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
 }
 /// 🔎️ Reborrows only the exact source generation; the caller must retain its section owner.
 pub fn check(&self,source:&VerifiedAtomicBackbone<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}
  let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
  if self.retired||source.sealed_identity()!=self.identity{return Err(invalid("atomic reborrow source changed or retired").with_retained_progress(receipt))}
  Ok(Some(receipt))
 }
 /// 🧹️ Retires the inline identity without touching the separately held sections.
 pub fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
  if self.retired||!retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}
  self.retired=true;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 pub fn is_terminal(&self)->bool{self.retired}
}

/// 🔐️ Owns the sealed loan through every funded prefix step; no address-only loan may outlive it.
pub struct PreparedAtomicHeader<'a>{source:Option<VerifiedAtomicBackbone<'a>>,position:usize,phase:u8,length:usize,width:u8,used:usize,text:[u8;MAX_ID],remaining:u8,lower:u8,upper:u8,last_work:u64,receipt:Option<(RetainedCloneGrant,RetainedCloneProgress)>}
impl<'a> PreparedAtomicHeader<'a>{
 pub fn new(source:VerifiedAtomicBackbone<'a>)->Self{Self{source:Some(source),position:0,phase:0,length:0,width:0,used:0,text:[0;MAX_ID],remaining:0,lower:0x80,upper:0xbf,last_work:0,receipt:None}}
 pub fn demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:usize::from(self.phase<3),..Default::default()}}
 pub fn last_turn_work(&self)->u64{self.last_work}
 pub fn take_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.receipt.take()}
 pub fn is_ready(&self)->bool{self.phase==3&&self.receipt.is_none()}
 pub fn edit_id_bytes(&self)->Option<&[u8]>{self.is_ready().then_some(&self.text[..self.used])}
 /// ⏱️ Reads at most one original byte per granted turn, preserving every denied frontier.
 pub fn advance(&mut self,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
  self.last_work=0;if work==0||self.phase>=3||self.receipt.is_some(){return Ok(None)}
  let demand=self.demands();if !retained_clone_grant_admits(grant,demand){return Ok(None)}
  self.last_work=1;let source=self.source.as_ref().ok_or_else(||invalid("prepared source is absent"))?;
  let byte=RetainedWireByteSource::byte_at(source,self.position).ok_or_else(||invalid("truncated prepared atomic header"))?;
  match self.phase{
   0=>{if byte!=PREPARED_ATOMIC_EDIT_TAG[self.position]{return Err(invalid("foreign prepared atomic tag"))}if self.position+1==PREPARED_ATOMIC_EDIT_TAG.len(){self.phase=1}},
   1=>{
    if self.width==0{let length=usize::from(byte&127);if byte&128==0&&length==0{return Err(invalid("empty atomic edit identity"))}self.length=length;self.width=1;if byte&128==0{self.phase=2}}
    else{if byte==0||byte&128!=0{return Err(invalid("noncanonical atomic edit length"))}let length=self.length+usize::from(byte)*128;if length>MAX_ID{return Err(invalid("atomic edit identity exceeds bound"))}self.length=length;self.phase=2}
   },
   2=>{
    let (mut remaining,mut lower,mut upper)=(self.remaining,self.lower,self.upper);
    if remaining!=0{if byte<lower||byte>upper{return Err(invalid("atomic edit identity is not UTF-8"))}remaining-=1;lower=0x80;upper=0xbf;}
    else{match byte{0..=0x7f=>{},0xc2..=0xdf=>remaining=1,0xe0=>{remaining=2;lower=0xa0},0xe1..=0xec|0xee..=0xef=>remaining=2,0xed=>{remaining=2;upper=0x9f},0xf0=>{remaining=3;lower=0x90},0xf1..=0xf3=>remaining=3,0xf4=>{remaining=3;upper=0x8f},_=>return Err(invalid("atomic edit identity is not UTF-8"))}}
    if self.used+1==self.length&&(remaining!=0||self.position+1>=source.original_source_identity().extent){return Err(invalid("incomplete atomic identity or causal payload"))}
    self.text[self.used]=byte;self.used+=1;self.remaining=remaining;self.lower=lower;self.upper=upper;if self.used==self.length{self.phase=3}
   },_=>return Err(invalid("invalid prepared header state")),
  }
  self.position+=1;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.receipt=Some((grant,progress));Ok(Some(progress))
 }
 /// 🫴️ Moves the exact verified loan and bounded causal receiver together into one owner.
 pub fn take_payload(&mut self,out:&mut Option<PreparedAtomicPayload<'a>>,grant:RetainedCloneGrant,work:u64)->Result<bool,ValueError>{
  self.last_work=0;
  let demand=RetirementDemand{copy_bytes:size_of::<PreparedAtomicPayload<'a>>(),depth:1,..Default::default()};
  if work==0||!self.is_ready()||out.is_some()||!retained_clone_grant_admits(grant,demand){return Ok(false)}
  let source=self.source.as_ref().ok_or_else(||invalid("prepared source is absent"))?;
  self.last_work=1;let view=PayloadView{source,start:self.position};let receiver=RetainedCausalBatchReceiver::new(&view)?;
  let source=self.source.take().expect("checked sealed source");
  *out=Some(PreparedAtomicPayload{source,start:self.position,text:self.text,used:self.used,receiver:Some(receiver),retiring:None,cancelled:false});self.phase=4;
  self.receipt=Some((grant,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));Ok(true)
 }
}
struct PayloadView<'s,'a>{source:&'s VerifiedAtomicBackbone<'a>,start:usize}
impl RetainedWireByteSource for PayloadView<'_,'_>{
 fn original_source_identity(&self)->OriginalWireSourceIdentity{let source=self.source.original_source_identity();OriginalWireSourceIdentity{address:source.address,extent:source.extent-self.start,range_start:source.range_start+self.start,authority:source.authority}}
 fn byte_at(&self,index:usize)->Option<u8>{if index>=self.original_source_identity().extent{return None}RetainedWireByteSource::byte_at(self.source,self.start+index)}
}
/// 🧺️ Owns the receiver and its exact sealed source loan until funded retirement finishes.
pub struct PreparedAtomicPayload<'a>{source:VerifiedAtomicBackbone<'a>,start:usize,text:[u8;MAX_ID],used:usize,receiver:Option<RetainedCausalBatchReceiver>,retiring:Option<ControlledRetirement<RetainedCausalBatchReceiver>>,cancelled:bool}
impl PreparedAtomicPayload<'_>{
 pub fn edit_id_bytes(&self)->&[u8]{&self.text[..self.used]}
 pub fn byte_len(&self)->usize{self.source.original_source_identity().extent-self.start}
 pub fn first_byte(&self)->Option<u8>{PayloadView{source:&self.source,start:self.start}.byte_at(0)}
 pub fn is_complete(&self)->bool{self.receiver.as_ref().is_some_and(RetainedCausalBatchReceiver::is_complete)}
 pub fn row_ready(&self)->bool{self.receiver.as_ref().is_some_and(RetainedCausalBatchReceiver::row_ready)}
 pub fn next_turn_work(&self)->Result<u64,ValueError>{Ok(self.receiver.as_ref().ok_or_else(||invalid("atomic payload is closing"))?.next_turn_work())}
 pub fn last_turn_work(&self)->u64{self.receiver.as_ref().map_or(0,RetainedCausalBatchReceiver::last_turn_work)}
 pub fn next_turn_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.receiver.as_ref().ok_or_else(||invalid("atomic payload is closing"))?.next_turn_demand(&PayloadView{source:&self.source,start:self.start},body)}
 pub fn step(&mut self,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{self.receiver.as_mut().ok_or_else(||invalid("atomic payload is closing"))?.step(&PayloadView{source:&self.source,start:self.start},grant,work)}
 pub fn take_row(&mut self,out:&mut Option<crate::MutationEnvelope>,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{self.receiver.as_mut().ok_or_else(||invalid("atomic payload is closing"))?.take_row(&PayloadView{source:&self.source,start:self.start},out,grant,work)}
 pub fn cancel(&mut self){self.cancelled=true;if let Some(receiver)=self.receiver.as_mut(){receiver.cancel()}}
 pub fn terminal_is_empty(&self)->bool{self.receiver.is_none()&&self.retiring.is_none()}
 /// ♻️ Returns the actual receiver before releasing its sealed source loan.
 pub fn close(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if let Some(retiring)=self.retiring.as_mut(){if !retiring.terminal_is_empty(){return retiring.step(body,effect)}}
  let result=self.close_next(effect).map(RetainedCloneStep::Progress).map_err(Into::into);RetirementPollExit::settle(effect,result)
 }
 fn close_next(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.terminal_is_empty(){return Ok(Default::default())}let demand=RetirementDemand{copy_bytes:size_of::<Option<RetainedCausalBatchReceiver>>()+size_of::<Option<ControlledRetirement<RetainedCausalBatchReceiver>>>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(Default::default())}
  self.cancel();if self.retiring.is_some(){self.retiring=None}else{let receiver=self.receiver.take().expect("receiver remains owned");match ControlledRetirement::new(receiver){Ok(value)=>self.retiring=Some(value),Err((error,original))=>{self.receiver=Some(original);return Err(error)}}}
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
}
impl Drop for PreparedAtomicPayload<'_>{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"atomic payload still owns its causal receiver")}}

#[cfg(test)]
mod tests {
 use super::*;
 use crate::binary::atomic_group::{AtomicBackboneKey,AtomicBackbonePart,AtomicBackboneSections,ATOMIC_BACKBONE_HEADER_BYTES};
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetirementPollExit};
 use semio_framework_value_clone_source_testing::drive::drive;
 use sha2::{Digest,Sha256};
 const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 fn with_sealed(bytes:&[u8],body:impl FnOnce(VerifiedAtomicBackbone<'_>)) {
  let key=AtomicBackboneKey{digest:Sha256::digest(bytes).into(),extent:bytes.len() as u32};
  let part=AtomicBackbonePart{key,ordinal:0};let mut raw=part.encode_header().unwrap().to_vec();assert_eq!(raw.len(),ATOMIC_BACKBONE_HEADER_BYTES);raw.extend_from_slice(bytes);
  let mut owner=Some(crate::CausalPayload::try_from_slice(&raw).unwrap());let mut sections=AtomicBackboneSections::new(key).unwrap();
  drive(GRANT,1<<20,|effect|{let result=sections.admit(part,&mut owner,effect).map(|(_,progress)|RetainedCloneStep::Progress(progress)).map_err(Into::into);RetirementPollExit::settle(effect,result)}).result.unwrap();
  let mut digest=sections.complete().unwrap();let mut verified=None;
  drive(GRANT,1<<20,|effect|{let result=digest.advance(&sections,bytes.len(),effect).map(|(value,progress)|{verified=value;RetainedCloneStep::Progress(progress)}).map_err(Into::into);RetirementPollExit::settle(effect,result)}).result.unwrap();
  body(verified.take().expect("fully sealed group"));drop(verified);
  for _ in 0..10000 {if sections.terminal_is_empty(){return}drive(GRANT,1<<20,|effect|sections.close(4096,effect)).result.unwrap();}panic!("section retirement did not finish");
 }
 #[test]
 fn sealed_prepared_header_fixture_and_funding() {
  let rows:serde_json::Value=serde_json::from_str(include_str!("prepared-header.json")).unwrap();
  for row in rows.as_array().unwrap(){let bytes:Vec<u8>=row["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();with_sealed(&bytes,|source|{
   let mut header=PreparedAtomicHeader::new(source);assert!(header.advance(RetainedCloneGrant::default(),1).unwrap().is_none());assert_eq!(header.last_turn_work(),0);assert!(header.advance(GRANT,0).unwrap().is_none());assert_eq!(header.last_turn_work(),0);
   let mut failure=false;for _ in 0..512 {if header.is_ready(){break}match header.advance(GRANT,1){Ok(_)=>{header.take_receipt();},Err(_)=>{failure=true;break}}}
   match row["edit"].as_str(){Some(edit)=>{assert!(!failure,"{}",row["id"]);assert_eq!(header.edit_id_bytes(),Some(edit.as_bytes()));let mut payload=None;assert!(header.take_payload(&mut payload,GRANT,1).unwrap());header.take_receipt();let mut payload=payload.unwrap();assert_eq!(payload.byte_len(),1);assert_eq!(payload.first_byte(),Some(0));for _ in 0..10 {if payload.is_complete(){break}payload.step(GRANT,1<<20).unwrap();}assert!(payload.is_complete());payload.cancel();for _ in 0..10000 {if payload.terminal_is_empty(){break}drive(GRANT,1<<20,|effect|payload.close(4096,effect)).result.unwrap();}assert!(payload.terminal_is_empty());},None=>assert!(failure,"{}",row["id"])}
  });}
 }


 #[test]
 fn sealed_source_identity_survives_loan_move_cancel_and_retirement() {
  let bytes=[0x80,0,b'G',0,1,b'e',0];
  with_sealed(&bytes,|source|{
   let identity=source.sealed_identity();
   let header=PreparedAtomicHeader::new(source);
   let mut moved=header;
   assert_eq!(moved.source.as_ref().unwrap().sealed_identity(),identity);
   while !moved.is_ready(){moved.advance(GRANT,1).unwrap();moved.take_receipt();}
   let mut payload=None;assert!(moved.take_payload(&mut payload,GRANT,1).unwrap());moved.take_receipt();
   let mut payload=payload.unwrap();
   assert_eq!(payload.source.sealed_identity(),identity);
   payload.cancel();for _ in 0..10000{if payload.terminal_is_empty(){break}drive(GRANT,1<<20,|effect|payload.close(4096,effect)).result.unwrap();}
   assert!(payload.terminal_is_empty());
  });
 }

 #[test]
 fn paid_reborrow_rejects_replacement_and_retires_after_move() {
  fn funded<R>(operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
   semio_framework_value::AuthoringWallet::new(GRANT,1<<20).run_invoked(GRANT,1<<20,|outer|{let mut effect=outer.reborrow(GRANT,1<<20).unwrap();operation(&mut effect)}).unwrap().unwrap().output
  }
  let bytes=[0x80,0,b'G',0,1,b'e',0];
  with_sealed(&bytes,|source|{
   let (owner,_)=funded(|effect|PreparedAtomicReborrow::admit(&source,effect)).unwrap().unwrap();
   let mut moved=owner;
   assert!(funded(|effect|moved.check(&source,effect)).unwrap().is_some());
   with_sealed(&bytes,|replacement|assert!(funded(|effect|moved.check(&replacement,effect)).is_err()));
   assert!(funded(|effect|moved.cancel(effect)).unwrap().is_some());
   assert!(moved.is_terminal());
   assert!(funded(|effect|moved.check(&source,effect)).is_err());
  });
 }

 #[test]
 fn reborrowed_payload_decodes_rows_and_retires_incrementally() {
  use super::super::reborrowed_payload::ReborrowedAtomicPayload;
  fn funded<R>(operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
   semio_framework_value::AuthoringWallet::new(GRANT,1<<20).run_invoked(GRANT,1<<20,|outer|{let mut effect=outer.reborrow(GRANT,1<<20).unwrap();operation(&mut effect)}).unwrap().unwrap().output
  }
  let hex=include_str!("🛫️native/📬️.hex").trim();
  let body:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
  let expected=crate::binary::decode_envelopes(body.as_slice()).unwrap();
  let mut bytes=vec![0x80,0,b'G',0,1,b'e'];bytes.extend_from_slice(&body);
  with_sealed(&bytes,|source|{
   let (owner,_)=funded(|effect|ReborrowedAtomicPayload::admit(&source,effect)).unwrap().unwrap();
   let mut owner=owner;assert_eq!(owner.edit_id_bytes(),b"e");
   with_sealed(&bytes,|other|assert!(funded(|effect|owner.step(&other,effect)).is_err()));
   for _ in 0..100 {
    if owner.row_ready()||owner.is_complete(){break}
    let progress=semio_framework_value::AuthoringWallet::new(GRANT,32).run_invoked(GRANT,32,|outer|{let mut effect=outer.reborrow(GRANT,32).unwrap();owner.step(&source,&mut effect)}).unwrap().unwrap().output.unwrap().unwrap();
    assert!(progress.copied_bytes<=size_of::<AtomicSealedSourceIdentity>()+18);
   }
   let mut rows=Vec::new();let mut row=None;
   for _ in 0..100000 {
    if owner.is_complete(){break}
    if owner.row_ready(){funded(|effect|owner.take_row(&source,&mut row,effect)).unwrap();if let Some(row)=row.take(){rows.push(row)}}
    else{funded(|effect|owner.step(&source,effect)).unwrap();}
   }
   assert!(owner.is_complete());assert_eq!(rows,expected);
   for row in rows{let mut retirement=ControlledRetirement::retain(row);for _ in 0..100000{if retirement.terminal_is_empty(){break}drive(GRANT,1<<20,|effect|retirement.step(4096,effect)).result.unwrap();}assert!(retirement.terminal_is_empty());}
   for _ in 0..100000{if owner.terminal_is_empty(){break}drive(GRANT,1<<20,|effect|owner.close(4096,effect)).result.unwrap();}
   assert!(owner.terminal_is_empty());
  });
 }
}
