# Actual scalar close source against shaped native framework; native XML retirement needs the mounted gate.
from pathlib import Path
import tempfile,subprocess,shutil
root=Path("/Users/ueli/Documents/semio")
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧳️retained-insert/♻️numeric-close.rs"
code=r"""
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema {pub mod snapshot {#[derive(Debug)]pub struct XmlNode(pub u32);}}
use schema::snapshot::XmlNode;
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
pub type RetainedCloneGrant=Grant;pub type OriginalRetirementPoll=RetainedWorkOutcome<RetainedCloneStep>;
#[derive(Clone,Copy)]pub struct Grant{pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize}
#[derive(Clone,Copy,Default,Debug,PartialEq)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub released_bytes:usize,pub retained_capacity_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}impl RetainedCloneStep{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}}}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn invariant(_:&str)->Self{Self}}
pub type OriginalRetirementFailure=ValueError;
pub struct RetainedAllocationEffect<'a>{g:Grant,work:u64,_p:std::marker::PhantomData<&'a()>}impl RetainedAllocationEffect<'_>{pub fn grant(&self)->Grant{self.g}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.work<n{return Ok(false)}self.work-=n;Ok(true)}}
fn effect(d:RetirementDemand,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{g:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},work,_p:std::marker::PhantomData}}
pub struct OriginalRetirementCloseLoan<'a>{id:u32,_p:std::marker::PhantomData<&'a()>}
pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
pub mod retained_clone{
 use super::*;
 pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}
 pub struct OriginalEffectReply<'a,T,E>{slot:&'a mut Option<Result<T,E>>,progress:bool}
 pub struct OriginalEffectReplyComplete<'a,T,E>{_p:std::marker::PhantomData<&'a mut Option<Result<T,E>>>}
 impl<'a> OriginalEffectReply<'a,RetainedCloneStep,ValueError>{pub fn borrow(slot:&'a mut Option<Result<RetainedCloneStep,ValueError>>)->Self{Self{slot,progress:false}}pub fn progress(mut self)->Self{self.progress=true;self}pub fn pending(self)->OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>{OriginalEffectReplyComplete{_p:std::marker::PhantomData}}pub fn complete(self,result:Result<RetainedCloneStep,ValueError>)->OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>{*self.slot=Some(if self.progress{result.map(|s|RetainedCloneStep::Progress(s.progress()))}else{result});OriginalEffectReplyComplete{_p:std::marker::PhantomData}}}
 #[derive(Default)]pub struct RetainedCloneClose{node:Option<XmlNode>,loan:Option<u32>}
 impl RetainedCloneClose{
  pub fn is_empty(&self)->bool{self.node.is_none()}
  pub fn step_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:Grant)->OriginalRetirementPoll{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}pub fn requires_original_birth(&self)->bool{false}pub fn requires_original_control(&self)->bool{self.node.is_some()}
  pub fn next_owner_demands<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:8,depth:1,..Default::default()})}
  pub fn next_owner_work<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<u64,ValueError>{Ok(1)}
  pub fn begin_granted(&mut self,slot:&mut Option<XmlNode>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{e.performed(1).unwrap();self.node=slot.take();RetainedWorkOutcome{result:Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_bytes:8,..Default::default()}))),work:1}}
  fn go<'a>(&mut self,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,e:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,ValueError>,recover:bool)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{if e.remaining_work_units()?<1||e.grant().maximum_copy_bytes<8{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let id=loan.map(|l|l.id);if recover&&self.loan!=id{return Err(ValueError)}e.performed(1)?;if !recover&&id.is_some()&&self.loan.is_none(){self.loan=id;return Ok(reply.pending())}self.loan=None;self.node.take();Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:8,..Default::default()}))))}
  pub fn step_into<'a>(&mut self,_:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.go(None,e,r,false)}
  pub fn recover_step_into<'a>(&mut self,_:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.go(None,e,r,true)}
  pub fn step_original_into<'a>(&mut self,l:&mut OriginalRetirementCloseLoan<'_>,_:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.go(Some(l),e,r,false)}
  pub fn recover_step_original_into<'a>(&mut self,l:&mut OriginalRetirementCloseLoan<'_>,_:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.go(Some(l),e,r,true)}
 }
}
pub struct Input{pending:bool}
impl Input{pub fn close_demand(&self)->RetirementDemand{if self.pending{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}else{Default::default()}}pub fn close(&mut self,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{e.performed(1)?;self.pending=false;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:1,..Default::default()}))}}
pub struct Row{pub input:Option<Input>,pub row:Option<XmlNode>}
pub struct Inputs{pub node:Option<XmlNode>}
pub struct ScalarNumericStage{pub node:Option<XmlNode>}
pub struct ScalarNumericStageReturn{pub node:Option<XmlNode>}
impl ScalarNumericStageReturn{pub fn close_non_node_demand(&self)->Result<Option<RetirementDemand>,ValueError>{Ok(None)}pub fn close_non_node(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{unreachable!()}}
impl ScalarNumericStage{pub fn return_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}pub fn take_state(&mut self,out:&mut Option<ScalarNumericStageReturn>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{e.performed(1)?;*out=Some(ScalarNumericStageReturn{node:self.node.take()});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:1,..Default::default()}))}}
pub struct ScalarNumericDecisionReturn{pub stage:ScalarNumericStage,pub row:Option<Row>,pub inputs:Inputs}
impl ScalarNumericDecisionReturn{pub fn close_non_node_demand(&self)->Result<Option<RetirementDemand>,ValueError>{Ok(None)}pub fn close_non_node(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{unreachable!()}}
#[path="PATH"]mod numeric_close;
fn main(){
 let mut state=Some(ScalarNumericDecisionReturn{inputs:Inputs{node:Some(XmlNode(1))},row:Some(Row{input:Some(Input{pending:true}),row:Some(XmlNode(2))}),stage:ScalarNumericStage{node:Some(XmlNode(3))}});
 let mut owner=None;let mut denied=effect(RetirementDemand::default(),0);numeric_close::ScalarNumericClose::receive(&mut state,&mut owner,&mut denied).unwrap();assert!(state.is_some());
 let d=numeric_close::ScalarNumericClose::receive_demand();numeric_close::ScalarNumericClose::receive(&mut state,&mut owner,&mut effect(d,1)).unwrap();let mut owner=owner.unwrap();
 let mut actions=0;
 while !owner.terminal_is_empty(){let(d,w)=owner.next_demand(1).unwrap();let mut slot=None;owner.close_into(None,1,&mut effect(RetirementDemand::default(),0),retained_clone::OriginalEffectReply::borrow(&mut slot),false).unwrap();assert_eq!(slot.unwrap().unwrap().progress(),RetainedCloneProgress::default());let mut slot=None;let mut loan=OriginalRetirementCloseLoan{id:42,_p:std::marker::PhantomData};let use_loan=owner.requires_original_control();owner.close_into(if use_loan{Some(&mut loan)}else{None},1,&mut effect(d,w),retained_clone::OriginalEffectReply::borrow(&mut slot),false).unwrap();if slot.is_none(){let mut wrong=OriginalRetirementCloseLoan{id:99,_p:std::marker::PhantomData};let mut other=None;assert!(owner.close_into(Some(&mut wrong),1,&mut effect(d,w),retained_clone::OriginalEffectReply::borrow(&mut other),true).is_err());assert!(other.is_none());owner.close_into(Some(&mut loan),1,&mut effect(d,w),retained_clone::OriginalEffectReply::borrow(&mut slot),true).unwrap();}let result=slot.unwrap().unwrap();if !owner.terminal_is_empty(){assert!(matches!(result,RetainedCloneStep::Progress(_)));}actions+=1;assert!(actions<30);}
 assert_eq!(actions,9);println!("Native-close composition: three nodes, row input, stage custody, empty grants and wrong-loan recovery passed (shaped native child)");
}
""".replace("PATH",str(source))
with tempfile.TemporaryDirectory(prefix="numeric-close-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(code);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
