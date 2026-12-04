"""Exercise typed anchor alias owner against shaped original projection admissions."""
import runpy, subprocess, shutil, tempfile
from pathlib import Path
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/'audit-xlsx-anchor-attributes.py'))
header=base['header']
header=header.replace('#[derive(Clone,Copy,Default)]pub struct RetainedCloneStep;', '#[derive(Clone,Copy)]pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}')
header=header.replace("fn invariant(_:&'static str)->Self{Self}", "fn invariant(_:&'static str)->Self{Self}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}")
header=header.replace("grant:RetainedCloneGrant,remaining:u64,work:u128,", "grant:RetainedCloneGrant,remaining:u64,work:u128,issuer:u8,")
header=header.replace("impl RetainedAllocationEffect<'_>{", "pub struct Turn(u8);impl Turn{pub fn issuer(&self)->retained_clone::OriginalSourceTurnIssuerIdentity{retained_clone::OriginalSourceTurnIssuerIdentity(self.0)}}impl RetainedAllocationEffect<'_>{pub fn work_source_turn(&self)->Option<Turn>{Some(Turn(self.issuer))}")
header=header.replace("remaining:work,work:0,_p:PhantomData", "remaining:work,work:0,issuer:1,_p:PhantomData")
header=header.replace("pub struct OriginalEffectReply<'a,T,E>{_p:PhantomData<(&'a (),T,E)>}pub struct OriginalEffectReplyComplete<'a,T,E>{_p:PhantomData<(&'a (),T,E)>}", r"""
 #[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity(pub u8);
 pub struct OriginalEffectReply<'a,T,E>{slot:&'a mut Option<Result<T,E>>}pub struct OriginalEffectReplyComplete<'a,T,E>{p:PhantomData<(&'a (),T,E)>}
 impl<'a,T,E> OriginalEffectReply<'a,T,E>{pub fn borrow(slot:&'a mut Option<Result<T,E>>)->Result<Self,ValueError>{Ok(Self{slot})}pub fn complete(self,value:Result<T,E>)->OriginalEffectReplyComplete<'a,T,E>{*self.slot=Some(value);OriginalEffectReplyComplete{p:PhantomData}}}
 """)
header=header.replace(" pub fn retained_clone_grant_admits(",r"""
 pub struct RetainedOwnedProjectionAdmission<T>{ptr:Option<*const T>,id:(u64,usize,usize,usize)}
 impl<T> Default for RetainedOwnedProjectionAdmission<T>{fn default()->Self{Self{ptr:None,id:(0,0,0,0)}}}
 impl<T> RetainedOwnedProjectionAdmission<T>{
  pub fn terminal_is_empty(&self)->bool{self.ptr.is_none()}pub fn demand(&self,_:RetainedCloneRef<'_,T>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:8,depth:1})}pub fn work_demand(&self,_:RetainedCloneRef<'_,T>)->Result<u64,ValueError>{Ok(1)}
  pub fn admit<'r>(&mut self,s:RetainedCloneRef<'_,T>,e:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{e.performed(1)?;self.ptr=Some(s.value as *const T);self.id=s.id();Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:8}))))}
  pub fn borrow(&self)->Result<RetainedCloneRef<'_,T>,ValueError>{let p=self.ptr.ok_or(ValueError)?;Ok(RetainedCloneRef{value:unsafe{&*p},identity:self.id})}
  pub fn requires_original_birth(&self)->bool{false}pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{OriginalRetirementPoll}pub fn close(&mut self){self.ptr=None}
 }
 pub fn retained_clone_grant_admits(""")
header=header.replace("pub fn reference_identity(self)->(u64,usize,usize,usize){self.identity}", "pub fn id(&self)->(u64,usize,usize,usize){self.identity}pub fn reference_identity(self)->(u64,usize,usize,usize){self.identity}")
module=Path(base['frame']).with_name('anchor-commit-sources.rs').resolve()
law=r'''
pub mod authored_insertion{pub mod compound_anchor{
 use crate::{XmlNode,XmlNodeDiff,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef}};
 pub struct BoundCompoundWorksheetAnchor<'a,'b>{pub successor:RetainedCloneRef<'a,XmlNode>,pub anchor:RetainedCloneRef<'b,XmlNodeDiff>,pub part_index:usize,pub sheet_data_index:usize,pub row_index:usize,pub successor_index:usize,pub issuer:OriginalSourceTurnIssuerIdentity}
}}
#[path="MODULE"] mod owner;
use owner::{WorksheetAnchorCommitSources as Owner,WorksheetAnchorAlias,WorksheetAnchorAliasMut};
fn main(){
 let node=XmlNode::Text;let patch=XmlNodeDiff::Text;let successor=RetainedCloneRef{value:&node,identity:(1,0,0,0)};let anchor=RetainedCloneRef{value:&patch,identity:(2,0,0,0)};
 let mut source=authored_insertion::compound_anchor::BoundCompoundWorksheetAnchor{successor,anchor,part_index:3,sheet_data_index:4,row_index:5,successor_index:6,issuer:retained_clone::OriginalSourceTurnIssuerIdentity(1)};
 let mut slot=None;assert!(Owner::receive(&source,&mut slot,&mut effect(99999,0)).result.unwrap().is_none());
 let mut wrong=effect(99999,2);wrong.issuer=2;assert!(Owner::receive(&source,&mut slot,&mut wrong).result.is_err());assert!(slot.is_none());
 Owner::receive(&source,&mut slot,&mut effect(99999,2)).result.unwrap().unwrap();let owner=slot.as_mut().unwrap();assert_eq!(owner.target(),(3,4,5));assert_eq!(owner.successor_index(),6);
 source.row_index=7;assert!(owner.demand(&source).is_err());source.row_index=5;
 let mut foreign=effect(99999,10);foreign.issuer=2;assert!(owner.admit(&source,&mut foreign).result.is_err());assert!(owner.borrow(&effect(99999,1)).is_err());
 assert_eq!(owner.admission_lane(),owner::WorksheetAnchorAdmissionLane::Successor);assert!(!owner.is_closing());assert!(owner.admit(&source,&mut effect(0,20)).result.unwrap().is_none());owner.admit(&source,&mut effect(99999,20)).result.unwrap().unwrap();assert_eq!(owner.admission_lane(),owner::WorksheetAnchorAdmissionLane::Patch);owner.admit(&source,&mut effect(99999,20)).result.unwrap().unwrap();assert_eq!(owner.admission_lane(),owner::WorksheetAnchorAdmissionLane::Complete);
 assert!(owner.demand(&source).unwrap().is_none());let (original,authored)=owner.borrow(&effect(99999,1)).unwrap();assert_eq!(original.reference_identity(),(1,0,0,0));assert_eq!(authored.reference_identity(),(2,0,0,0));
 owner.begin_close(&mut effect(99999,2)).result.unwrap().unwrap();assert!(owner.is_closing());assert!(owner.borrow(&effect(99999,1)).is_err());assert!(matches!(owner.retirement_alias(),Some(WorksheetAnchorAlias::Patch(_))));match owner.retirement(&effect(99999,1)).unwrap().unwrap(){WorksheetAnchorAliasMut::Patch(a)=>a.close(),_=>panic!()};assert!(matches!(owner.retirement_alias(),Some(WorksheetAnchorAlias::Successor(_))));match owner.retirement(&effect(99999,1)).unwrap().unwrap(){WorksheetAnchorAliasMut::Successor(a)=>a.close(),_=>panic!()};assert!(owner.terminal_is_empty());Owner::retire(&mut slot,&mut effect(99999,1)).result.unwrap().unwrap();assert!(slot.is_none());
 let mut canceled=None;Owner::receive(&source,&mut canceled,&mut effect(99999,2)).result.unwrap().unwrap();let owner=canceled.as_mut().unwrap();owner.admit(&source,&mut effect(99999,20)).result.unwrap().unwrap();owner.begin_close(&mut effect(99999,2)).result.unwrap().unwrap();assert!(matches!(owner.retirement_alias(),Some(WorksheetAnchorAlias::Successor(_))));match owner.retirement(&effect(99999,1)).unwrap().unwrap(){WorksheetAnchorAliasMut::Successor(a)=>a.close(),_=>panic!()};Owner::retire(&mut canceled,&mut effect(99999,1)).result.unwrap().unwrap();assert!(canceled.is_none());
}
'''
with tempfile.TemporaryDirectory(dir=ticket/('\U0001f5d1\ufe0fgenerated')) as d:
 d=Path(d);src=d/'law.rs';src.write_text(header+'\n'+law.replace('MODULE',str(module)))
 subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
 subprocess.run([str(d/'law')],check=True,timeout=10)
print('typed anchor alias owner preserved exact source, denial and patch-first closure')
