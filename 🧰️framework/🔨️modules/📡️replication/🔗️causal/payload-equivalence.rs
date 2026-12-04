//! 🧮️ Bounded borrowed comparison of a member row against one established causal payload.
use crate::MutationEnvelope;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};

/// 🔍️ Borrows both exact rows and the caller’s target document until comparison is complete.
/// The result compares target document, mutation ID, forward schema and canonical forward payload;
/// it is not a Store commit or acknowledgement witness.
pub struct RetainedMutationPayloadComparison<'a>{incoming:&'a MutationEnvelope,established:&'a MutationEnvelope,target:&'a str,phase:u8,offset:usize,result:Option<bool>}
impl<'a> RetainedMutationPayloadComparison<'a>{
 pub fn new(incoming:&'a MutationEnvelope,established:&'a MutationEnvelope,target:&'a str)->Self{Self{incoming,established,target,phase:0,offset:0,result:None}}
 pub fn result(&self)->Option<bool>{self.result}
 pub fn demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:usize::from(self.result.is_none()),..Default::default()}}
 fn progress(&self)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}}
 /// ⏭️ Inspects at most 64 contiguous text bytes or one paged payload byte per funded turn.
 pub fn advance(&mut self,grant:RetainedCloneGrant,fuel:u64)->RetainedWorkOutcome<(Option<bool>,RetainedCloneProgress)>{
  let none=||RetainedWorkOutcome{result:Ok((None,Default::default())),work:0};if let Some(result)=self.result{return RetainedWorkOutcome{result:Ok((Some(result),Default::default())),work:0}}if !retained_clone_grant_admits(grant,self.demands()){return none()}
  if self.phase<3{
   let (left,right)=match self.phase{0=>(self.incoming.document_id.0.as_bytes(),self.target.as_bytes()),1=>(self.incoming.mutation_id.0.as_bytes(),self.established.mutation_id.0.as_bytes()),_=>(self.incoming.diff.schema.0.as_bytes(),self.established.diff.schema.0.as_bytes())};
   if left.len()!=right.len(){if fuel<1{return none()}self.result=Some(false);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}
   let end=self.offset.saturating_add(64).min(left.len());let count=end-self.offset;let work=1+count as u64;if fuel<work{return none()}let mut mismatch=false;for index in self.offset..end{mismatch|=left[index]!=right[index]}self.offset=end;
   if mismatch{self.result=Some(false)}else if end==left.len(){self.phase+=1;self.offset=0}return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:u128::from(work)}
  }
  let left=self.incoming.diff.payload.retained_bytes();let right=self.established.diff.payload.retained_bytes();
  if left.len()!=right.len(){if fuel<1{return none()}self.result=Some(false);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}
  if self.offset==left.len(){if fuel<1{return none()}self.result=Some(true);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}
  let left_quote=match left.get_source_work_demand(self.offset){Ok(work)=>work,Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:0}};let right_quote=match right.get_source_work_demand(self.offset){Ok(work)=>work,Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:0}};let Some(quote)=left_quote.checked_add(right_quote).and_then(|work|work.checked_add(1))else{return RetainedWorkOutcome{result:Err(ValueError::invariant("payload comparison work overflow")),work:0}};if fuel<quote{return none()}
  let left_turn=left.get_source_step(self.offset,left_quote);let left_value=match left_turn.result{Ok(Some(value))=>value,Ok(None)=>return RetainedWorkOutcome{result:Err(ValueError::invariant("quoted left payload read did not run")),work:left_turn.work},Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:left_turn.work}};
  let right_turn=right.get_source_step(self.offset,right_quote);let right_value=match right_turn.result{Ok(Some(value))=>value,Ok(None)=>return RetainedWorkOutcome{result:Err(ValueError::invariant("quoted right payload read did not run")),work:left_turn.work+right_turn.work},Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:left_turn.work+right_turn.work}};
  let work=1+left_turn.work+right_turn.work;if left_value!=right_value{self.result=Some(false)}else{self.offset+=1;if self.offset==left.len(){self.result=Some(true)}}RetainedWorkOutcome{result:Ok((self.result,self.progress())),work}
 }
}


#[cfg(test)]
mod tests {
 use super::*;
 use sha2::{Digest,Sha256};
 fn retire<T:semio_framework_value::retirement::RetireOwned>(value:T){let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);for _ in 0..100000{if close.terminal_is_empty(){return}let outcome=semio_framework_value_clone_source_testing::drive::drive(grant,1<<20,|effect|close.step(4096,effect));outcome.result.unwrap();}panic!("fixture owner did not retire")}
 #[test]
 fn neutral_payload_comparison_matches_independent_sha256_fixture(){
  let law:serde_json::Value=serde_json::from_str(include_str!("payload-equivalence.json")).unwrap();let hex=include_str!("../🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();let wire:Vec<_>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&wire).unwrap();let rows=crate::binary::decode_envelopes(&source).unwrap();
  let mut incoming=rows[0].clone();let bytes:Vec<_>=(0..8197).map(|i|(i%251)as u8).collect();let old=std::mem::replace(&mut incoming.diff.payload,crate::CausalPayload::try_from_slice(&bytes).unwrap());retire(old);
  for case in law["cases"].as_array().unwrap(){let change=case["change"].as_str().unwrap();let mut established=incoming.clone();let mut target=incoming.document_id.0.clone();match change{"document"=>target.push_str("-other"),"mutation"=>established.mutation_id.0.push_str("-other"),"schema"=>established.diff.schema.0.push_str("-other"),"payload"=>{let mut altered=bytes.clone();*altered.last_mut().unwrap()^=1;let old=std::mem::replace(&mut established.diff.payload,crate::CausalPayload::try_from_slice(&altered).unwrap());retire(old)},_=>{}}
   let oracle=incoming.document_id.0==target&&incoming.mutation_id==established.mutation_id&&incoming.diff.schema==established.diff.schema&&Sha256::digest(incoming.diff.payload.iter().collect::<Vec<_>>())==Sha256::digest(established.diff.payload.iter().collect::<Vec<_>>());assert_eq!(oracle,case["equal"].as_bool().unwrap());
   let mut cursor=RetainedMutationPayloadComparison::new(&incoming,&established,&target);let demand=cursor.demands();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};let blocked=cursor.advance(denied,4096);assert_eq!(blocked.result.unwrap(),(None,Default::default()));assert_eq!(blocked.work,0);assert_eq!(cursor.advance(grant,0).work,0);
   for turn in 0..20000{if cursor.result().is_some(){break}let step=cursor.advance(grant,4096);let (_,receipt)=step.result.unwrap();assert!(receipt.fits(grant));assert!(step.work>0&&step.work<=4096);assert!(turn<19999);}assert_eq!(cursor.result(),Some(oracle));drop(cursor);retire(established);
  }
  retire(incoming);for row in rows{retire(row)}
 }
}
