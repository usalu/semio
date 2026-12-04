"""🧪 Exercise the actual bound owner clone wrapper with a shaped resumable cursor."""
from pathlib import Path
import json,subprocess
ticket=Path(__file__).parent
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
s=r'''
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_zip_opc;
#[derive(Clone,Copy,Debug)] pub struct ValueError;
#[derive(Clone,Copy,Debug)] pub struct OriginalRetirementFailure;
impl From<ValueError> for OriginalRetirementFailure {fn from(_:ValueError)->Self{Self}}
impl ValueError{fn invariant(_:&str)->Self{Self}}
#[derive(Default,Clone,Copy)] pub struct RetirementDemand{copy_bytes:usize,depth:usize}
pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
pub enum RetainedWorkPoll<T>{Complete(T)}
type OriginalRetirementPoll=RetainedWorkPoll<RetainedWorkOutcome<RetainedCloneStep>>;
struct Binding(u64);impl Binding{fn source_turn(&self)->Option<Turn>{Some(Turn(self.0))}}
struct Work(u64);impl Work{fn binding_identity(&self)->Result<Binding,ValueError>{Ok(Binding(self.0))}}
pub struct OriginalRetirementCloseLoan<'a>{issuer:u64,phantom:std::marker::PhantomData<&'a()>}
impl OriginalRetirementCloseLoan<'_>{fn original_work(&mut self)->Work{Work(self.issuer)}}
#[derive(Clone,Copy)] struct Turn(u64);impl Turn{fn issuer(self)->retained_clone::OriginalSourceTurnIssuerIdentity{retained_clone::OriginalSourceTurnIssuerIdentity(self.0)}}
pub struct RetainedAllocationEffect<'a>{grant:usize,remaining:u64,done:u128,issuer:u64,phantom:std::marker::PhantomData<&'a()>}
impl RetainedAllocationEffect<'_>{fn grant(&self)->usize{self.grant}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}fn performed_work(&self)->u128{self.done}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.remaining<n{return Ok(false)}self.remaining-=n;self.done+=n as u128;Ok(true)}fn work_source_turn(&self)->Option<Turn>{Some(Turn(self.issuer))}}
#[derive(Default)] pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize} pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub mod opc{pub mod diff{pub struct OpcOwnerRow{pub key:String,pub ids:Vec<String>}}}
pub mod retained_clone {
 use super::*; pub use super::RetainedCloneStep;
 #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64);
 pub struct RetainedCloneRef<'a,T>{pub data:&'a T,pub id:(u64,usize,usize,usize)}
 impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<T> RetainedCloneRef<'_,T>{pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}}
 pub struct OriginalEffectReply<'a,T,E>{pub slot:&'a mut Option<Result<T,E>>}
 pub struct OriginalEffectReplyComplete<'a,T,E>(pub std::marker::PhantomData<(&'a (),T,E)>);
 impl<'a,T,E> OriginalEffectReply<'a,T,E>{pub fn done(self,value:Result<T,E>)->OriginalEffectReplyComplete<'a,T,E>{*self.slot=Some(value);OriginalEffectReplyComplete(std::marker::PhantomData)}}
 #[derive(Clone,Copy)]pub struct RetainedCloneGrant;
 pub struct RetainedCloneSelection;
 pub fn retained_clone_grant_admits(g:usize,d:RetirementDemand)->bool{g>=d.copy_bytes}
 pub trait RetainedClone:Sized{type Cursor:RetainedCloneCursor<Self>;fn retained_clone_cursor()->Self::Cursor;}
 pub trait RetainedCloneCursor<T>{
  fn advance_selection(&self,_:RetainedCloneRef<'_,T>,_:usize,_:u64)->Result<RetainedCloneSelection,ValueError>{Ok(RetainedCloneSelection)}
  fn advance_into<'r>(&mut self,_:RetainedCloneRef<'_,T>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
  fn recover_advance_into<'r>(&mut self,s:RetainedCloneRef<'_,T>,b:usize,m:u64,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.advance_into(s,b,m,e,r)}
  fn output_ready(&self)->bool;fn take_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand::default())}fn take_work_demand(&self)->Result<u64,ValueError>{Ok(1)}
  fn take<'r>(&mut self,_:&mut Option<T>,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>;
  fn recover_take<'r>(&mut self,o:&mut Option<T>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.take(o,e,r)}
  fn close_started(&self)->bool;fn terminal_is_empty(&self)->bool;fn requires_original_control(&self)->bool{true}fn requires_original_birth(&self)->bool{true}
  fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand::default())}fn begin_close_work_demand(&self)->Result<u64,ValueError>{Ok(1)}
  fn begin_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
  fn recover_begin_close_into<'r>(&mut self,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.begin_close_into(e,r)}
  fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand::default())}fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
  fn close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
  fn recover_close_into<'r>(&mut self,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_into(b,e,r)}
  fn close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_into(b,e,r)}
  fn recover_close_original_into<'r>(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_original_into(o,b,e,r)}
  fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
 }
}
use retained_clone::*;use opc::diff::OpcOwnerRow;
pub struct FakeCursor{copied:usize,closing:bool,empty:bool}
impl RetainedClone for OpcOwnerRow{type Cursor=FakeCursor;fn retained_clone_cursor()->FakeCursor{FakeCursor{copied:0,closing:false,empty:false}}}
impl RetainedCloneCursor<OpcOwnerRow> for FakeCursor {
 fn advance_into<'r>(&mut self,s:RetainedCloneRef<'_,OpcOwnerRow>,_:usize,_:u64,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if e.performed(1)?{self.copied+=1;}Ok(r.done(Ok(if self.copied>=s.data.ids.len()+1{RetainedCloneStep::Complete(Default::default())}else{RetainedCloneStep::Progress(Default::default())})))}
 fn output_ready(&self)->bool{self.copied>=3}
 fn take<'r>(&mut self,o:&mut Option<OpcOwnerRow>,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{*o=Some(OpcOwnerRow{key:"copy".into(),ids:vec![]});Ok(r.done(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn close_started(&self)->bool{self.closing}fn terminal_is_empty(&self)->bool{self.empty}
 fn begin_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.closing=true;Ok(r.done(Ok(RetainedCloneStep::Progress(Default::default()))))}
 fn close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.empty=true;Ok(r.done(Ok(RetainedCloneStep::Complete(Default::default()))))}
}
mod relationship_owner_authored{
 use super::*;
 pub struct AuthoredRelationshipOwner<'a>{pub rank:usize,pub row:RetainedCloneRef<'a,OpcOwnerRow>}
 impl<'a> AuthoredRelationshipOwner<'a>{pub fn rank(&self)->usize{self.rank}pub fn row(&self)->RetainedCloneRef<'a,OpcOwnerRow>{self.row}}
}
#[path=CLONE] mod relationship_owner_clone;
fn effect(grant:usize,work:u64,issuer:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant,remaining:work,done:0,issuer,phantom:Default::default()}}
fn main(){
 let row=OpcOwnerRow{key:"owner".into(),ids:vec!["r1".into(),"r2".into()]};
 let source=relationship_owner_authored::AuthoredRelationshipOwner{rank:3,row:RetainedCloneRef{data:&row,id:(1,0,0,0)}};
 assert!(relationship_owner_clone::OpcAuthoredOwnerClone::begin(&source,&mut effect(0,1,1)).result.unwrap().is_none());
 let mut owner=relationship_owner_clone::OpcAuthoredOwnerClone::begin(&source,&mut effect(usize::MAX,1,1)).result.unwrap().unwrap();assert_eq!(owner.rank(),3);
 let foreign=relationship_owner_authored::AuthoredRelationshipOwner{rank:3,row:RetainedCloneRef{data:&row,id:(2,0,0,0)}};assert!(owner.advance_selection(&foreign,1,1).is_err());
 let mut answer=None;assert!(owner.advance_into(&source,1,1,&mut effect(usize::MAX,1,2),OriginalEffectReply{slot:&mut answer}).is_err());
 for i in 0..3{let mut answer=None;if i==1{owner.recover_advance_into(&source,1,1,&mut effect(usize::MAX,1,1),OriginalEffectReply{slot:&mut answer}).unwrap();}else{owner.advance_into(&source,1,1,&mut effect(usize::MAX,1,1),OriginalEffectReply{slot:&mut answer}).unwrap();}assert!(answer.unwrap().is_ok())}assert!(owner.output_ready());
 let mut output=None;let mut answer=None;owner.take(&mut output,&mut effect(usize::MAX,1,1),OriginalEffectReply{slot:&mut answer}).unwrap();assert_eq!(output.unwrap().key,"copy");
 let mut answer=None;owner.begin_close_into(&mut effect(usize::MAX,1,1),OriginalEffectReply{slot:&mut answer}).unwrap();assert!(owner.close_started());assert!(owner.requires_original_control());assert!(owner.requires_original_birth());
 let mut wrong=OriginalRetirementCloseLoan{issuer:2,phantom:Default::default()};assert!(matches!(owner.close_original_birth_step(&mut wrong,RetainedCloneGrant),RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(_),..})));
 let mut original=OriginalRetirementCloseLoan{issuer:1,phantom:Default::default()};let mut answer=None;owner.recover_close_original_into(&mut original,1,&mut effect(usize::MAX,1,1),OriginalEffectReply{slot:&mut answer}).unwrap();assert!(owner.terminal_is_empty());let mut owner=Some(owner);assert!(relationship_owner_clone::OpcAuthoredOwnerClone::retire(&mut owner,&mut effect(usize::MAX,1,2)).result.is_err());relationship_owner_clone::OpcAuthoredOwnerClone::retire(&mut owner,&mut effect(0,1,1)).result.unwrap();assert!(owner.is_some());relationship_owner_clone::OpcAuthoredOwnerClone::retire(&mut owner,&mut effect(usize::MAX,1,1)).result.unwrap();assert!(owner.is_none());
}
'''
s=s.replace('CLONE',json.dumps(str(root.parent/'🧳️owner-retained'/'relationship-owner-clone.rs'),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True);path=generated/'relationship-owner-clone-law.rs';path.write_text(s);exe=generated/'relationship-owner-clone-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('owner clone wrapper: shaped native cursor, issuer, direct replies and close loan passed')
