#![allow(dead_code,private_bounds,private_interfaces)]
extern crate self as semio_framework_value;
extern crate self as semio_os_spr;
use std::marker::PhantomData;
#[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default,PartialEq,Eq)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
impl RetainedCloneProgress{pub fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items.saturating_add(o.copied_items),copied_bytes:self.copied_bytes.saturating_add(o.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(o.retained_capacity_bytes),released_bytes:self.released_bytes.saturating_add(o.released_bytes)}}pub fn fits(self,g:RetainedCloneGrant)->bool{self.copied_items<=g.maximum_items&&self.copied_bytes<=g.maximum_copy_bytes&&self.retained_capacity_bytes<=g.maximum_capacity_bytes&&self.released_bytes<=g.maximum_release_bytes}}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{pub fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
pub struct ValueError;pub enum ValueRefusalKind{InvariantViolated}
impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}pub fn retained_progress(&self)->RetainedCloneProgress{RetainedCloneProgress::default()}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub struct RetainedAllocationEffect<'a>{grant:RetainedCloneGrant,remaining:u64,_marker:PhantomData<&'a mut ()>}
impl RetainedAllocationEffect<'_>{fn fresh()->Self{Self{grant:RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8},remaining:32,_marker:PhantomData}}pub fn grant(&self)->RetainedCloneGrant{self.grant}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining{return Ok(false)}self.remaining-=n;Ok(true)}pub fn performed_work(&self)->u128{0}pub fn nested_within<'b>(&'b mut self,grant:RetainedCloneGrant,work:u64)->RetainedAllocationEffect<'b>{RetainedAllocationEffect{grant,remaining:work,_marker:PhantomData}}}
pub mod retained_clone{use super::*;pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth}}
pub const DOCUMENT_BACKBONE_BATCH_MAXIMUM_ENVELOPES:usize=8192;pub const DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES:usize=256;
pub struct MutationId(pub String);pub struct MutationEnvelope{pub mutation_id:MutationId}
pub struct VerifiedAtomicEdit{edit:String,events:Vec<MutationEnvelope>}
impl VerifiedAtomicEdit{pub fn edit_id(&self)->&str{&self.edit}pub fn events(&self)->&[MutationEnvelope]{&self.events}}
pub struct MutationMeta{pub mutation_id:Option<MutationId>}
pub struct Edit<M>{pub id:String,pub mutation_meta:Vec<MutationMeta>,pub forwards:Vec<M>}
#[path = "atomic-drafts/store/atomic-candidate.rs"]mod candidate;
fn main(){
 use candidate::{AtomicGroupCandidate,AtomicIdResult,CandidateEpoch};
 let original=VerifiedAtomicEdit{edit:"edit".into(),events:vec![MutationEnvelope{mutation_id:MutationId("z".into())},MutationEnvelope{mutation_id:MutationId("a".into())}]};
 let committed=Edit{id:"edit".into(),mutation_meta:vec![MutationMeta{mutation_id:Some(MutationId("z".into()))},MutationMeta{mutation_id:Some(MutationId("a".into()))}],forwards:vec![(),()]};
 let epoch=CandidateEpoch{issuance:1,authority:2,revision:3};let mut slot:Option<AtomicGroupCandidate<'_,()>>=None;
 AtomicGroupCandidate::begin(&original,&committed,epoch,&mut slot,&mut RetainedAllocationEffect::fresh()).unwrap_or_else(|_|panic!("birth"));
 let mut gate=slot.unwrap();for _ in 0..1000{if !gate.pending(){break}gate.step(epoch,&mut RetainedAllocationEffect::fresh()).unwrap_or_else(|_|panic!("step"));}
 assert!(!gate.pending());assert!(gate.result(epoch).is_none());gate.retire(epoch,&mut RetainedAllocationEffect::fresh()).unwrap_or_else(|_|panic!("return"));assert_eq!(gate.result(epoch),Some(AtomicIdResult::MatchedIdsOnly));
}
