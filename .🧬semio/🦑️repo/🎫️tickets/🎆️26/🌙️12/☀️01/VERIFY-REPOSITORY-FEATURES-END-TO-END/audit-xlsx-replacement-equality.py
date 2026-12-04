"""🧪 Exercise actual Store equality wrapper and framework routing with shaped native children."""
from pathlib import Path
import subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/↩️retained-inverse/replacement-equality.rs"
framework=(root/"🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🪢️routing/🦀️.rs").read_text();i=framework.index('macro_rules! retained_routed');j=framework.index('/// 🔁️ Runs one poll-shaped child',i);macro='#[macro_export]\n'+framework[i:j]
rust=r"""
extern crate self as semio_framework_replication_retained;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xml;
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OriginalSourceTurnIdentity(pub u8);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity(pub u8); impl OriginalSourceTurnIdentity {pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0 % 10)}}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self}}
#[derive(Debug)]pub struct OriginalRetirementFailure;impl From<ValueError> for OriginalRetirementFailure{fn from(_:ValueError)->Self{Self}}
#[derive(Debug)]pub enum RetirementPollExit{Pending(u128),Failed(OriginalRetirementFailure)}impl From<ValueError> for RetirementPollExit{fn from(_:ValueError)->Self{Self::Failed(OriginalRetirementFailure)}}impl From<OriginalRetirementFailure> for RetirementPollExit{fn from(e:OriginalRetirementFailure)->Self{Self::Failed(e)}}
#[derive(Clone,Copy,Debug,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}impl RetainedCloneStep{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}}}
#[derive(Clone,Copy)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
pub struct RetainedWorkOutcome<T,E=ValueError>{pub result:Result<T,E>,pub work:u128}pub enum RetainedWorkPoll<T,E>{Complete(RetainedWorkOutcome<T,E>),Pending{work:u128}}
pub type OriginalRetirementPoll=RetainedWorkPoll<RetainedCloneStep,OriginalRetirementFailure>;pub struct OriginalRetirementCloseLoan<'a>(PhantomData<&'a ()>);
pub struct State{left:u64,done:u128,issuer:OriginalSourceTurnIdentity,invocation:u64,recover:bool,decision:bool}
pub struct RetainedAllocationEffect<'a>{state:&'a mut State,grant:RetainedCloneGrant}
impl<'a> RetainedAllocationEffect<'a>{pub fn grant(&self)->RetainedCloneGrant{self.grant}pub fn work_source_turn(&self)->Option<OriginalSourceTurnIdentity>{Some(self.state.issuer)}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.state.left)}pub fn performed_work(&self)->u128{self.state.done}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.state.left{return Ok(false)}self.state.left-=n;self.state.done+=u128::from(n);Ok(true)}pub fn nested(&mut self,g:RetainedCloneGrant)->RetainedAllocationEffect<'_>{RetainedAllocationEffect{state:self.state,grant:g}}}
pub mod retained_clone{
 pub use super::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};use super::*;
 pub struct RetainedCloneRef<'a,T>{pub data:&'a T,pub id:(u64,usize,usize,usize)}impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}impl<T> RetainedCloneRef<'_,T>{pub fn reference_identity(&self)->(u64,usize,usize,usize){self.id}}
 pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth}
 pub fn admit_retained_clone_progress(g:RetainedCloneGrant,p:RetainedCloneProgress,_:&str)->Result<RetainedCloneProgress,ValueError>{if p.copied_items<=g.maximum_items&&p.copied_bytes<=g.maximum_copy_bytes{Ok(p)}else{Err(ValueError)}}
}
pub mod value{pub use crate::{ValueError,RetirementPollExit};}
pub mod retained{
 use super::*;
 pub struct Reply<'a,T=RetainedCloneStep,E=OriginalRetirementFailure>(pub &'a mut Option<Result<T,E>>);pub struct Done<'a,T=RetainedCloneStep,E=OriginalRetirementFailure>(PhantomData<&'a(T,E)>);
 impl<'a,T,E> Reply<'a,T,E>{pub fn complete(self,value:Result<T,E>)->Done<'a,T,E>{*self.0=Some(value);Done(PhantomData)}pub fn pending(self)->Done<'a,T,E>{Done(PhantomData)}}
 pub fn slot<T,E>(x:&mut Option<Result<T,E>>)->Result<Reply<'_,T,E>,ValueError>{Ok(Reply(x))}
 #[derive(Default)]pub struct Flight{key:Option<(u64,u8,usize,u64)>}
 impl Flight{pub fn idle(&self)->bool{self.key.is_none()}pub fn start(&mut self,e:&RetainedAllocationEffect<'_>,route:u8,body:usize,max:u64,_:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<(),ValueError>{if self.key.is_some()||e.state.recover{return Err(ValueError)}self.key=Some((e.state.invocation,route,body,max));Ok(())}pub fn resume(&self,e:&RetainedAllocationEffect<'_>,body:usize,max:u64,_:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<u8,ValueError>{let k=self.key.ok_or(ValueError)?;if !e.state.recover||(e.state.invocation,body,max)!=(k.0,k.2,k.3){return Err(ValueError)}Ok(k.1)}pub fn settle<T>(&mut self,s:&mut Option<T>)->Option<T>{let v=s.take();if v.is_some(){self.key=None}v}}
 pub fn conclude<'a>(_:&mut RetainedAllocationEffect<'_>,_:u128,r:Result<RetainedCloneStep,RetirementPollExit>,_:u128,_:impl FnOnce(&RetainedCloneStep)->RetainedCloneProgress,reply:Reply<'a>)->Result<Done<'a>,ValueError>{Ok(match r{Ok(v)=>reply.complete(Ok(v)),Err(RetirementPollExit::Pending(_))=>reply.pending(),Err(RetirementPollExit::Failed(e))=>reply.complete(Err(e))})}
}
pub mod schema {pub mod snapshot{
 use super::super::*;#[derive(Debug)]pub struct XmlNode(pub u8);
 pub mod retained_equality{
  use super::*;use crate::retained::{Reply,Done};use crate::retained_clone::RetainedCloneRef;
  pub struct EqualityStep{pub equal:Option<bool>,pub progress:RetainedCloneProgress}
  pub struct RetainedEqualityOwner<T>{closing:bool,empty:bool,route:bool,marker:PhantomData<T>}
  impl<T> RetainedEqualityOwner<T>{pub fn new()->Self{Self{closing:false,empty:false,route:false,marker:PhantomData}}pub fn birth_work()->Result<u64,ValueError>{Ok(3)}pub fn close_started(&self)->bool{self.closing}pub fn terminal_is_empty(&self)->bool{self.empty}pub fn requires_original_birth(&self)->bool{false}pub fn requires_original_control(&self)->bool{self.closing&&!self.empty}pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(OriginalRetirementFailure),work:0})}
   pub fn demand(&self,_:RetainedCloneRef<'_,T>,_:RetainedCloneRef<'_,T>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:3,depth:1})}pub fn work_demand(&self,_:RetainedCloneRef<'_,T>,_:RetainedCloneRef<'_,T>,_:usize,_:u64)->Result<u64,ValueError>{Ok(3)}
   pub fn advance_into<'r>(&mut self,_:RetainedCloneRef<'_,T>,_:RetainedCloneRef<'_,T>,_:usize,_:u64,e:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,EqualityStep>)->Result<Done<'r,EqualityStep>,ValueError>{self.route=true;e.performed(1)?;Ok(reply.pending())}
   pub fn recover_advance_into<'r>(&mut self,_:RetainedCloneRef<'_,T>,_:RetainedCloneRef<'_,T>,_:usize,_:u64,e:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,EqualityStep>)->Result<Done<'r,EqualityStep>,ValueError>{if !self.route{return Err(ValueError)}self.route=false;e.performed(1)?;Ok(reply.complete(Ok(EqualityStep{equal:Some(e.state.decision),progress:RetainedCloneProgress{copied_items:1,copied_bytes:3}})))}
   pub fn begin_close_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}pub fn begin_close_into<'r>(&mut self,e:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.closing=true;e.performed(1)?;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:1}))))}
   pub fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,depth:1})}pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
   pub fn close_into<'r>(&mut self,_:usize,e:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.route=true;e.performed(1)?;Ok(reply.pending())}pub fn recover_close_into<'r>(&mut self,_:usize,e:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{if !self.route{return Err(ValueError)}self.route=false;self.empty=true;e.performed(1)?;Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
   pub fn close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_into(b,e,r)}pub fn recover_close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>)->Result<Done<'r>,ValueError>{self.recover_close_into(b,e,r)}
  }
 }
}}
pub use retained::slot;
MACRO
SOURCE
use producer::StoreReplacementEquality;use retained_clone::RetainedCloneRef;use schema::snapshot::XmlNode;use retained::Reply;
fn effect<'a>(s:&'a mut State,copy:usize)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{state:s,grant:RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_depth:8}}}
fn main(){let (a,b)=(XmlNode(1),XmlNode(1));let left=RetainedCloneRef{data:&a,id:(1,0,0,0)};let right=RetainedCloneRef{data:&b,id:(2,0,0,0)};let foreign=RetainedCloneRef{data:&b,id:(3,0,0,0)};let mut state=State{left:100,done:0,issuer:OriginalSourceTurnIdentity(5),invocation:42,recover:false,decision:true};let mut owner=None;
 assert!(StoreReplacementEquality::receive(left,right,&mut owner,&mut effect(&mut state,0)).result.unwrap().is_none());assert!(owner.is_none());
 assert!(StoreReplacementEquality::receive(left,right,&mut owner,&mut effect(&mut state,100_000)).result.unwrap().is_some());let owner=owner.as_mut().unwrap();let mut result=None;
 let mut denied=None;drop(owner.advance_into(left,right,100,20,&mut effect(&mut state,0),Reply(&mut denied),false).unwrap());assert!(matches!(denied,Some(Ok(RetainedCloneStep::Progress(p))) if p==Default::default()));assert!(!owner.ready());
 drop(owner.advance_into(left,right,100,20,&mut effect(&mut state,100_000),Reply(&mut result),false).unwrap());assert!(result.is_none()&&!owner.ready());assert!(owner.begin_close_into(&mut effect(&mut state,100_000),Reply(&mut None)).is_err());
 state.recover=true;assert!(owner.advance_into(left,foreign,100,20,&mut effect(&mut state,100_000),Reply(&mut None),true).is_err());state.recover=false;let mut wrong_mode=None;drop(owner.advance_into(left,right,100,20,&mut effect(&mut state,100_000),Reply(&mut wrong_mode),true).unwrap());assert!(matches!(wrong_mode,Some(Err(_))));state.recover=true;state.invocation=43;let mut wrong=None;drop(owner.advance_into(left,right,100,20,&mut effect(&mut state,100_000),Reply(&mut wrong),true).unwrap());assert!(matches!(wrong,Some(Err(_))));state.invocation=42;
 drop(owner.advance_into(left,right,100,20,&mut effect(&mut state,100_000),Reply(&mut result),true).unwrap());assert!(matches!(result,Some(Ok(RetainedCloneStep::Complete(_))))&&owner.ready());
 state.issuer=OriginalSourceTurnIdentity(9);assert!(owner.result(&mut effect(&mut state,100_000)).result.is_err());state.issuer=OriginalSourceTurnIdentity(15);
 assert!(owner.result(&mut effect(&mut state,0)).result.unwrap().is_none());assert!(owner.result(&mut effect(&mut state,100_000)).result.unwrap().unwrap().0);
 state.recover=false;drop(owner.begin_close_into(&mut effect(&mut state,100_000),Reply(&mut None)).unwrap());drop(owner.close_into(None,100,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());assert!(owner.requires_original_control());
 let mut loan=OriginalRetirementCloseLoan(PhantomData);let mut out=None;drop(owner.close_into(Some(&mut loan),100,&mut effect(&mut state,100_000),Reply(&mut out),false).unwrap());assert!(out.is_none());state.recover=true;drop(owner.close_into(Some(&mut loan),100,&mut effect(&mut state,100_000),Reply(&mut out),true).unwrap());assert!(out.is_some()&&owner.terminal_is_empty());
 state.recover=false;state.decision=false;state.left=100;state.invocation=55;let mut second=None;assert!(StoreReplacementEquality::receive(left,right,&mut second,&mut effect(&mut state,100_000)).result.unwrap().is_some());let second=second.as_mut().unwrap();drop(second.advance_into(left,right,100,20,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());state.recover=true;drop(second.advance_into(left,right,100,20,&mut effect(&mut state,100_000),Reply(&mut None),true).unwrap());assert!(second.ready());assert!(!second.result(&mut effect(&mut state,100_000)).result.unwrap().unwrap().0);state.recover=false;drop(second.begin_close_into(&mut effect(&mut state,100_000),Reply(&mut None)).unwrap());drop(second.close_into(None,100,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());drop(second.close_into(Some(&mut loan),100,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());state.recover=true;drop(second.close_into(Some(&mut loan),100,&mut effect(&mut state,100_000),Reply(&mut None),true).unwrap());assert!(second.terminal_is_empty());
 println!("actual equality wrapper: both results, source binding, pending recovery, paid result and source-free original-loan close passed");}
""".replace("MACRO",macro).replace("SOURCE",'#[path="'+str(source)+'"] mod producer;')
with tempfile.TemporaryDirectory(prefix="replacement-equality-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
