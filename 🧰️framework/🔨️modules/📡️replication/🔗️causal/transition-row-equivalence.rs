//! 🧮️ Funded whole-row comparison for retained transition evidence.
use crate::MutationEnvelope;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};

/// 🔍️ Compares reborrowed rows only; the caller must preserve and revalidate their actual owners.
/// The result is neither a unique-ledger candidate nor an archive receipt.
pub struct RetainedTransitionRowComparison{incoming:usize,established:usize,phase:u8,index:usize,offset:usize,result:Option<bool>}
impl RetainedTransitionRowComparison{
 pub fn new(incoming:&MutationEnvelope,established:&MutationEnvelope)->Self{Self{incoming:incoming as *const _ as usize,established:established as *const _ as usize,phase:0,index:0,offset:0,result:None}}
 pub fn result(&self)->Option<bool>{self.result}
 pub fn demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:usize::from(self.result.is_none()),..Default::default()}}
 fn progress(&self)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}}
 fn finish_field(&mut self,list:bool){self.offset=0;if list{self.index+=1}else{self.phase+=1;self.index=0}}
 /// ⏭️ Inspects at most 64 text bytes, one list boundary or one paged byte per funded turn.
 pub fn advance(&mut self,incoming:&MutationEnvelope,established:&MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->RetainedWorkOutcome<(Option<bool>,RetainedCloneProgress)>{
  let none=||RetainedWorkOutcome{result:Ok((None,Default::default())),work:0};if self.incoming!=incoming as *const _ as usize||self.established!=established as *const _ as usize{return RetainedWorkOutcome{result:Err(ValueError::invariant("transition row comparison source changed")),work:0}}if let Some(result)=self.result{return RetainedWorkOutcome{result:Ok((Some(result),Default::default())),work:0}}if !retained_clone_grant_admits(grant,self.demands())||fuel<1{return none()}
  if self.phase==15{self.result=Some(incoming.timestamp==established.timestamp);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}
  if self.phase==7||self.phase==9{
   let(left,right)=if self.phase==7{(incoming.diff.payload.retained_bytes(),established.diff.payload.retained_bytes())}else{(incoming.inverse.payload.retained_bytes(),established.inverse.payload.retained_bytes())};
   if left.len()!=right.len(){self.result=Some(false);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}if self.offset==left.len(){self.finish_field(false);return RetainedWorkOutcome{result:Ok((None,self.progress())),work:1}}
   let l=match left.get_source_work_demand(self.offset){Ok(work)=>work,Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:0}};let r=match right.get_source_work_demand(self.offset){Ok(work)=>work,Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:0}};let Some(quote)=l.checked_add(r).and_then(|work|work.checked_add(1))else{return RetainedWorkOutcome{result:Err(ValueError::invariant("transition payload work overflow")),work:0}};if fuel<quote{return none()}
   let a=left.get_source_step(self.offset,l);let av=match a.result{Ok(Some(value))=>value,Ok(None)=>return RetainedWorkOutcome{result:Err(ValueError::invariant("quoted transition byte unavailable")),work:a.work},Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:a.work}};let b=right.get_source_step(self.offset,r);let bv=match b.result{Ok(Some(value))=>value,Ok(None)=>return RetainedWorkOutcome{result:Err(ValueError::invariant("quoted transition byte unavailable")),work:a.work+b.work},Err(error)=>return RetainedWorkOutcome{result:Err(ValueError::from(error)),work:a.work+b.work}};if av!=bv{self.result=Some(false)}else{self.offset+=1}return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1+a.work+b.work}
  }
  let list=self.phase==3||self.phase==5;if list{let(a,b)=if self.phase==3{(incoming.dependencies.len(),established.dependencies.len())}else{(incoming.target.len(),established.target.len())};if a!=b{self.result=Some(false);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}if self.index==a{self.phase+=1;self.index=0;return RetainedWorkOutcome{result:Ok((None,self.progress())),work:1}}}
  let(left,right)=match self.phase{
   0=>(Some(incoming.document_id.0.as_str()),Some(established.document_id.0.as_str())),1=>(Some(incoming.mutation_id.0.as_str()),Some(established.mutation_id.0.as_str())),2=>(Some(incoming.actor.0.as_str()),Some(established.actor.0.as_str())),
   3=>(Some(incoming.dependencies[self.index].0.as_str()),Some(established.dependencies[self.index].0.as_str())),4=>(incoming.observed.as_ref().map(|x|x.0.as_str()),established.observed.as_ref().map(|x|x.0.as_str())),5=>(Some(incoming.target[self.index].as_str()),Some(established.target[self.index].as_str())),
   6=>(Some(incoming.diff.schema.0.as_str()),Some(established.diff.schema.0.as_str())),8=>(Some(incoming.inverse.schema.0.as_str()),Some(established.inverse.schema.0.as_str())),
   10=>(incoming.transaction.as_ref().map(|x|x.id.as_str()),established.transaction.as_ref().map(|x|x.id.as_str())),11=>(incoming.transaction.as_ref().map(|x|x.tool.as_str()),established.transaction.as_ref().map(|x|x.tool.as_str())),12=>(incoming.verb.as_deref(),established.verb.as_deref()),13=>(incoming.line.as_deref(),established.line.as_deref()),14=>(incoming.references.as_deref(),established.references.as_deref()),_=>return RetainedWorkOutcome{result:Err(ValueError::invariant("transition comparison phase invalid")),work:0}};
  let(left,right)=match(left,right){(None,None)=>{self.finish_field(list);return RetainedWorkOutcome{result:Ok((None,self.progress())),work:1}},(Some(a),Some(b))=>(a.as_bytes(),b.as_bytes()),_=>{self.result=Some(false);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}};if left.len()!=right.len(){self.result=Some(false);return RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:1}}let end=self.offset.saturating_add(64).min(left.len());let work=1+(end-self.offset) as u64;if fuel<work{return none()}let mut mismatch=false;for index in self.offset..end{mismatch|=left[index]!=right[index]}self.offset=end;if mismatch{self.result=Some(false)}else if end==left.len(){self.finish_field(list)}RetainedWorkOutcome{result:Ok((self.result,self.progress())),work:u128::from(work)}
 }
}
#[cfg(test)]
#[path="transition-row-equivalence-test.rs"]
mod tests;
