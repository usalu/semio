"""🧪 Exercise actual retained replacement trait scheduling with shaped lower native owners."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-inverse-drive.py"
scope={"__file__":str(fixture),"__name__":"replacement_preparation_fixture"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory",1)[0],str(fixture),"exec"),scope)
support=scope["support"]
support=support.replace("pub enum RetainedWorkPoll{Complete(RetainedWorkOutcome<RetainedCloneStep>)}","pub enum RetainedWorkPoll{Pending{work:u128},Complete(RetainedWorkOutcome<RetainedCloneStep>)}")
support=support.replace("Ok(Scope{resident,slot:Default::default(),map})","Ok(Scope{resident,slot:Default::default(),map,parent_progress:self.progress})")
support=support.replace("slot:std::rc::Rc<std::cell::RefCell<Option<Result<RetainedCloneStep,ValueError>>>>,map:F}","slot:std::rc::Rc<std::cell::RefCell<Option<Result<RetainedCloneStep,ValueError>>>>,map:F,parent_progress:bool}")
support=support.replace("Some((self.map)(value))}else{None}","Some((self.map)(value).map(|s|if self.parent_progress{RetainedCloneStep::Progress(s.progress())}else{s}))}else{None}")
support += r"""
extern crate self as semio_framework_replication_mutation;
extern crate self as semio_framework_value_factory;
pub trait Mutation<P>{type Diff;}
impl Mutation<XlsxSnapshot> for AuthoredDraft{type Diff=XlsxDiff;}
pub use replacement_decision::ReplacementDecision;
pub use revision_driver::ReplacementRevisionDrive;
pub use inverse_driver::ReplacementInverseDrive;
pub struct RetainedMutationCloseContext<'a,M>{pub mutations:&'a (),marker:std::marker::PhantomData<M>} impl<M> Copy for RetainedMutationCloseContext<'_,M>{} impl<M> Clone for RetainedMutationCloseContext<'_,M>{fn clone(&self)->Self{*self}}
pub trait RetainedMutationPreparation<P,M:Mutation<P>>:Send+'static{
 fn new()->Self;fn birth_work()->Result<u64,ValueError>;
 fn decision_demand(&self,m:Ref<'_,M>,p:Ref<'_,P>,body:usize,max:u64)->Result<RetirementDemand,ValueError>;
 fn decision_work_demand(&self,m:Ref<'_,M>,p:Ref<'_,P>,body:usize,max:u64)->Result<u64,ValueError>;
 fn decide_reply<'r>(&mut self,m:Ref<'_,M>,p:Ref<'_,P>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>;
 fn take_decision(&mut self)->RetainedMutationDecision<M::Diff>;
 fn inverse_demand(&self,m:Ref<'_,M>,p:Ref<'_,P>,d:Ref<'_,M::Diff>,body:usize,max:u64)->Result<RetirementDemand,ValueError>;
 fn inverse_work_demand(&self,m:Ref<'_,M>,p:Ref<'_,P>,d:Ref<'_,M::Diff>,body:usize,max:u64)->Result<u64,ValueError>;
 fn inverse_reply<'r>(&mut self,m:Ref<'_,M>,p:Ref<'_,P>,d:Ref<'_,M::Diff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>;
 fn take_inverse(&mut self)->Vec<M>;fn begin_close(&mut self);fn close_started(&self)->bool;
 fn begin_close_demand(&self)->RetirementDemand;fn begin_close_work_demand(&self)->u64;
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>;
 fn close_demand(&self,c:RetainedMutationCloseContext<'_,M>,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,M>,body:usize)->Result<u64,ValueError>;
 fn requires_original_birth(&self)->bool;fn requires_original_control(&self)->bool;
 fn close_original_birth_step(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll;
 fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,M>,o:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>;
 fn terminal_is_empty(&self)->bool;
}
pub mod vector{
 use super::*;
 pub struct FactoryVectorRetirement<M>{rows:Option<Vec<M>>,closed:bool}
 impl<M> FactoryVectorRetirement<M>{
  pub fn constructor_demand()->RetirementDemand{base_quote()}
  pub fn admit(rows:&mut Option<Vec<M>>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll{assert!(effect.performed(1).unwrap());*out=Some(Self{rows:rows.take(),closed:false});RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})}
  pub fn terminal_is_empty(&self)->bool{self.closed}
  pub fn demands(&self,_:&(),_:usize)->Result<RetirementDemand,ValueError>{Ok(base_quote())}
  pub fn close_work_demand(&self,_:&(),_:usize)->Result<u64,ValueError>{Ok(1)}
  pub fn requires_original_birth(&self)->bool{false}
  pub fn requires_original_control(&self)->bool{false}
  pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{unreachable!()}
  pub fn close_step(&mut self,_:&(),_:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{assert!(effect.performed(1).unwrap());self.rows=None;self.closed=true;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1})}
  pub fn close_original_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{unreachable!()}
 }
}
pub fn polled(_:&mut Flight,effect:&mut RetainedAllocationEffect<'_>,_:bool,_:u8,_:usize,work:&mut u128,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<Result<RetainedCloneStep,ValueError>,RetirementPollExit>{
 let before=effect.performed_work();let turn=f(effect);*work+=effect.performed_work()-before;match turn{RetainedWorkPoll::Complete(t)=>Ok(t.result),RetainedWorkPoll::Pending{..}=>Err(RetirementPollExit::Pending)}
}
"""
support=support.replace("pub mod retained{pub use crate::RetainedMutationDecision;","pub mod retained{pub use crate::{RetainedMutationDecision,RetainedMutationCloseContext,RetainedMutationPreparation,polled};")
root=scope["root"].with_name("replacement-preparation.rs")
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod retained_replacement;'
law=r"""
fn run(authored:bool,unchanged:bool,cut:Option<usize>,leave_rows:bool){
 use retained_replacement::RetainedReplacement as Owner;
 let snapshot_value=XlsxSnapshot{root: ROOT};
 let mutation=AuthoredDraft{address:XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:XlsxCellValue::Number(if unchanged{7.0}else{9.0}),node:if authored {Some(if unchanged {OLD}else{NODE})}else{None}};
 let snapshot=Ref{value:&snapshot_value,id:2};let source=Ref{value:&mutation,id:3};let mut used=0;let mut actual=None;let mut owner=Owner::<AuthoredDraft>::new();let mut diff=None;let mut decision_done=false;let mut inverse_done=false;let mut actions=0;
 for action in 1..1600{
  if cut==Some(actions){break}actions+=1;actual=None;RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(action as u64));
  if !decision_done{
   let(q,w)=(owner.decision_demand(source,snapshot,4096,4096).unwrap(),owner.decision_work_demand(source,snapshot,4096,4096).unwrap());assert!(w>0);
   let before=used;assert!(owner.decide_reply(source,snapshot,4096,4096,&mut issued(&mut used,&mut actual,q,w-1),Reply::new(),false).unwrap().is_some());assert_eq!(used,before);
   let turn=owner.decide_reply(source,snapshot,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap();
   let step=match turn{Some(v)=>v.unwrap(),None=>{RECOVER.with(|v|v.set(true));owner.decide_reply(source,snapshot,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).unwrap().unwrap().unwrap()}};
   if matches!(step,RetainedCloneStep::Complete(_)){match owner.take_decision(){RetainedMutationDecision::Admitted(d,_)=>{diff=Some(d);decision_done=true},_=>panic!("refused")}}
  }else if !inverse_done{
   let patch=Ref{value:diff.as_ref().unwrap(),id:55};let(q,w)=(owner.inverse_demand(source,snapshot,patch,4096,4096).unwrap(),owner.inverse_work_demand(source,snapshot,patch,4096,4096).unwrap());assert!(w>0);
   let before=used;assert!(owner.inverse_reply(source,snapshot,patch,4096,4096,&mut issued(&mut used,&mut actual,q,w-1),Reply::new(),false).unwrap().is_some());assert_eq!(used,before);
   if unchanged {let foreign=XlsxDiff{opc:Some(()),xml_parts:None};let foreign=Ref{value:&foreign,id:55};assert!(owner.inverse_reply(source,snapshot,foreign,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).is_err());}
   let turn=owner.inverse_reply(source,snapshot,patch,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap();
   let step=match turn{Some(v)=>v.unwrap(),None=>{RECOVER.with(|v|v.set(true));owner.inverse_reply(source,snapshot,patch,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).unwrap().unwrap().unwrap()}};
   if matches!(step,RetainedCloneStep::Complete(_)){inverse_done=true;if !leave_rows{drop(owner.take_inverse());}break}
  }
 }
 if cut.is_none(){assert!(decision_done&&inverse_done);}
 RECOVER.with(|v|v.set(false));let q=owner.begin_close_demand();owner.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.unwrap();
 for _ in 0..1000{if owner.terminal_is_empty(){break}let context=RetainedMutationCloseContext{mutations:&(),marker:Default::default()};let q=owner.close_demand(context,4096).unwrap();let w=owner.close_work_demand(context,4096).unwrap();actual=None;owner.close_reply(context,None,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap().unwrap().unwrap();}
 assert!(owner.terminal_is_empty());
}
fn main(){run(true,false,None,false);run(true,true,None,false);run(false,false,None,false);run(false,true,None,false);run(true,false,None,true);for cut in [0,1,5,12,16,30,80,300]{run(true,false,Some(cut),false);run(false,false,Some(cut),false);}}
""".replace("ROOT",scope["scope"]["scope"]["scope"]["rootxml"] and scope["scope"]["scope"]["scope"]["encode"](scope["scope"]["scope"]["scope"]["rootxml"])).replace("NODE",scope["scope"]["scope"]["scope"]["encode"](scope["scope"]["scope"]["scope"]["node"])).replace("OLD",scope["scope"]["scope"]["scope"]["encode"](scope["scope"]["scope"]["scope"]["rootxml"].getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main","c")[0]))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["scope"]["scope"]["scope"]["scope"]["checks"]+scope["scope"]["scope"]["glue"]+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual retained replacement trait: changed/no-op, pending recovery and paid cancellation passed with shaped lower owners")
