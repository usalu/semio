//! 🧭️ Borrowed bounded observation of one identity in the exact causal DAG.
use super::{MutationDag,MutationDagFixedSlotsIter,MUTATION_DAG_IDENTIFIER_BYTES,MUTATION_DAG_SLOT_NONE};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};

/// 🚦️ DAG application is causal readiness, not proof of durable Store publication.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CausalIdentityObservation { CausallyApplied, Pending, Absent }
/// 🪢️ Holds immutable borrows of the exact DAG and incoming identity through every scan turn.
pub struct RetainedDagObservation<'a>{id:&'a str,applied:MutationDagFixedSlotsIter<'a,String>,remaining:usize,pending:MutationDagFixedSlotsIter<'a,String>,phase:u8,result:Option<CausalIdentityObservation>,faulted:bool}
impl<'a> RetainedDagObservation<'a>{
 pub fn new(dag:&'a MutationDag,id:&'a str)->Result<Self,ValueError>{if dag.original_seed_stage.is_some(){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"causal observation awaits the original seed transaction"))}if id.len()>MUTATION_DAG_IDENTIFIER_BYTES{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"causal observation identity exceeds its bound"))}Ok(Self{id,applied:dag.applied.iter(),remaining:dag.visible_applied_len(),pending:dag.pending.iter(),phase:0,result:None,faulted:false})}
 pub fn demands()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 pub fn result(&self)->Option<CausalIdentityObservation>{self.result}
 /// ⏭️ Inspects at most one original applied or pending identity per funded turn.
 pub fn advance(&mut self,grant:RetainedCloneGrant,fuel:u64)->RetainedWorkOutcome<(Option<CausalIdentityObservation>,RetainedCloneProgress)>{
  if self.faulted{return RetainedWorkOutcome{result:Err(ValueError::invariant("causal observation is faulted")),work:0}}if let Some(result)=self.result{return RetainedWorkOutcome{result:Ok((Some(result),Default::default())),work:0}}let d=Self::demands();if !retained_clone_grant_admits(grant,d){return RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
  let phase_end=if self.phase==0{self.remaining==0}else{self.pending.next==MUTATION_DAG_SLOT_NONE};let quote=if phase_end{1}else{1+MUTATION_DAG_IDENTIFIER_BYTES as u64};if fuel<quote{return RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
  let mut work=1u128;if phase_end{if self.phase==0{self.phase=1}else{self.result=Some(CausalIdentityObservation::Absent)}}else{
   let known=if self.phase==0{self.remaining-=1;self.applied.next()}else{self.pending.next()};let Some(known)=known else{self.faulted=true;return RetainedWorkOutcome{result:Err(ValueError::invariant("causal identity frontier changed")),work}};
   if known.len()==self.id.len(){let mut mismatch=false;for (a,b) in known.as_bytes().iter().zip(self.id.as_bytes()){mismatch|=a!=b}work+=known.len() as u128;if !mismatch{self.result=Some(if self.phase==0{CausalIdentityObservation::CausallyApplied}else{CausalIdentityObservation::Pending})}}
  }
  RetainedWorkOutcome{result:Ok((self.result,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})),work}
 }
}

impl MutationDag {
 /// ⛽️ Bounds a fixed-slot binary lookup and its final identifier comparison.
 pub fn duplicate_readiness_work()->u64 {
  (u64::from(super::MUTATION_DAG_CAPACITY.ilog2())+2)*(MUTATION_DAG_IDENTIFIER_BYTES as u64+1)+1
 }
 /// 🧭️ Checks the live settled DAG without retaining a borrow; this is not durable coverage.
 pub fn duplicate_readiness(&self,id:&str,fuel:u64)->RetainedWorkOutcome<Option<bool>> {
  let work=Self::duplicate_readiness_work();
  if fuel<work{return RetainedWorkOutcome{result:Ok(None),work:0}}
  if id.is_empty()||id.len()>MUTATION_DAG_IDENTIFIER_BYTES||self.original_seed_stage.is_some()||!self.pending.is_empty(){return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"duplicate readiness requires a bounded identity and settled causal DAG")),work:u128::from(work)}}
  RetainedWorkOutcome{result:Ok(Some(self.applied.find(id).is_some())),work:u128::from(work)}
 }
}
