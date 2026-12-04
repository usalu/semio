"""🧪 Exercise actual Post gate lifecycle with shaped Store and native equality."""
from pathlib import Path
import runpy,re,subprocess,tempfile,shutil
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-workbook-post-equality-drive.py"))
h=base["h"].split("fn comparison(",1)[0]
h=h.replace("if n>self.state.left{return Ok(false)}self.state.left-=n","if FAIL_AT.load(std::sync::atomic::Ordering::SeqCst)==self.state.done as u64{FAIL_AT.store(u64::MAX,std::sync::atomic::Ordering::SeqCst);return Ok(false)}if n>self.state.left{return Ok(false)}self.state.left-=n",1)
h+="\nstatic FAIL_AT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);\n"

h+="\nimpl<'a> retained::Reply<'a>{fn progress(self)->Self{self}}\n"
h=h.replace("pub fn projection_action_quote<S:WorkbookPartStorage>()","pub fn projection_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:1,depth:1,..Default::default()},1))}\n pub fn project<'a,S:WorkbookPartStorage>(&self,s:retained_clone::RetainedCloneRef<'a,S>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(WorkbookPart<'a,S::Part>,RetainedCloneProgress)>>{e.performed(1).unwrap();RetainedWorkOutcome{result:Ok(Some((self.part(s),RetainedCloneProgress{copied_items:1,copied_bytes:1}))),work:1}}\n pub fn projection_action_quote<S:WorkbookPartStorage>()",1)
a=h.index("pub mod post_path_proof{");b=h.index("pub mod post_equality{",a)
pathstub=r'''
pub mod post_path_proof{
 use super::*;use workbook_source::*;
 #[derive(Default)]pub struct WorkbookPostPathProof{equal:Option<bool>}
 impl WorkbookPostPathProof{
  pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
  pub fn receive<S:WorkbookPartStorage>(_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<S>,_:&WorkbookPart<S::Part>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(2).unwrap();*out=Some(Self::default());RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:1})),work:2}}
  pub fn advance_demand()->RetirementDemand{Self::birth_demand()}
  pub fn advance<S:WorkbookPartStorage>(&mut self,_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<S>,_:&WorkbookPart<S::Part>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(2).unwrap();self.equal=Some(true);RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:1})),work:2}}
  pub fn result<S:WorkbookPartStorage>(&self,_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<S>,_:&WorkbookPart<S::Part>,_:&RetainedAllocationEffect)->Result<Option<bool>,ValueError>{Ok(self.equal)}
  pub fn issued_by(&self,_:OriginalSourceTurnIssuerIdentity)->bool{true}
  pub fn roots_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:2,depth:1,..Default::default()},1))}
  pub fn with_quote_roots<S:WorkbookPartStorage,R>(&self,_:retained_clone::RetainedCloneRef<S>,post:retained_clone::RetainedCloneRef<S>,w:&WorkbookPart<S::Part>,f:impl FnOnce(retained_clone::RetainedCloneRef<schema::snapshot::XmlNode>,retained_clone::RetainedCloneRef<schema::snapshot::XmlNode>)->Result<R,ValueError>)->Result<R,ValueError>{f(w.left,retained_clone::RetainedCloneRef{data:post.data.original_root(),id:(2,0,0,0)})}
  pub fn borrow_roots<'a,S:WorkbookPartStorage>(&self,_:retained_clone::RetainedCloneRef<S>,post:retained_clone::RetainedCloneRef<'a,S>,w:&WorkbookPart<'a,S::Part>)->Result<(retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>),ValueError>{Ok((w.left,retained_clone::RetainedCloneRef{data:post.data.original_root(),id:(2,0,0,0)}))}
  pub fn project_roots<'a,S:WorkbookPartStorage>(&self,_:retained_clone::RetainedCloneRef<S>,post:retained_clone::RetainedCloneRef<'a,S>,w:&WorkbookPart<'a,S::Part>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,RetainedCloneProgress)>>{e.performed(1).unwrap();RetainedWorkOutcome{result:Ok(Some((w.left,retained_clone::RetainedCloneRef{data:post.data.original_root(),id:(2,0,0,0)},RetainedCloneProgress{copied_items:1,copied_bytes:2}))),work:1}}
  pub fn close_demand()->RetirementDemand{Self::birth_demand()}
  pub fn close(owner:&mut Option<Self>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*owner=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:1})),work:1}}
 }
}
'''
h=h[:a]+pathstub+h[b:]
a=h.index("pub mod post_equality{");b=h.index('#[path=',a)
eqstub=r'''
pub mod post_equality{
 use super::*;use retained::{Reply,Done};use retained_clone::RetainedCloneRef;use schema::snapshot::XmlNode;use workbook_source::*;use post_path_proof::*;
 #[derive(Default)]pub struct WorkbookPostEquality{pub inner:Option<StoreReplacementEquality>}
 impl WorkbookPostEquality{
  pub fn seed_template()->NativeSeedTemplate<Self>{unsafe{NativeSeedTemplate::fields(1,|_,i|(i==0).then_some(std::mem::size_of::<Self>()),|t,i|{if i!=0{return false}unsafe{t.write(std::mem::MaybeUninit::new(Self::default()))};true})}}
  pub fn birth_quote()->Result<(RetirementDemand,u64),ValueError>{StoreReplacementEquality::receive_quote()}
  pub fn receive<S:WorkbookPartStorage>(&mut self,_:&WorkbookPostPathProof,_:RetainedCloneRef<S>,_:RetainedCloneRef<S>,_:&WorkbookPart<S::Part>,l:RetainedCloneRef<XmlNode>,r:RetainedCloneRef<XmlNode>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{StoreReplacementEquality::receive(l,r,&mut self.inner,e)}
  pub fn started(&self)->bool{self.inner.is_some()}
  pub fn close_started(&self)->bool{self.inner.as_ref().is_some_and(StoreReplacementEquality::close_started)}
  pub fn advance_quote(&self,l:RetainedCloneRef<XmlNode>,r:RetainedCloneRef<XmlNode>,b:usize,m:u64)->Result<(RetirementDemand,u64),ValueError>{self.inner.as_ref().unwrap().advance_quote(l,r,b,m)}
  pub fn advance_into<'r>(&mut self,l:RetainedCloneRef<XmlNode>,r:RetainedCloneRef<XmlNode>,b:usize,m:u64,e:&mut RetainedAllocationEffect,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{self.inner.as_mut().unwrap().advance_into(l,r,b,m,e,reply,recover)}
  pub fn ready(&self)->bool{self.inner.as_ref().is_some_and(StoreReplacementEquality::ready)}
  pub fn result_quote()->RetirementDemand{StoreReplacementEquality::result_quote()}
  pub fn result(&self,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(bool,RetainedCloneProgress)>>{self.inner.as_ref().unwrap().result(e)}
  pub fn begin_close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((self.inner.as_ref().unwrap().begin_close_quote(),self.inner.as_ref().unwrap().begin_close_work_demand()))}
  pub fn close_quote(&self,b:usize)->Result<(RetirementDemand,u64),ValueError>{self.inner.as_ref().unwrap().close_quote(b)}
  pub fn close_control(&self)->(bool,bool){let o=self.inner.as_ref().unwrap();(o.requires_original_birth(),o.requires_original_control())}
  pub fn begin_close_into<'r>(&mut self,e:&mut RetainedAllocationEffect,r:Reply<'r,RetainedCloneStep>)->Result<Done<'r,RetainedCloneStep>,ValueError>{self.inner.as_mut().unwrap().begin_close_into(e,r)}
  pub fn close_original_birth(&mut self,l:&mut OriginalRetirementCloseLoan,g:RetainedCloneGrant)->Option<OriginalRetirementPoll>{Some(self.inner.as_mut().unwrap().close_original_birth_step(l,g))}
  pub fn close_into<'r>(&mut self,l:Option<&mut OriginalRetirementCloseLoan>,b:usize,e:&mut RetainedAllocationEffect,r:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{self.inner.as_mut().unwrap().close_into(l,b,e,r,recover)}
  pub fn finish_quote()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
  pub fn finish(&mut self,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();self.inner=None;RetainedWorkOutcome{result:Ok(Some(Default::default())),work:1}}
  pub fn child_is_empty(&self)->bool{self.inner.as_ref().is_none_or(StoreReplacementEquality::terminal_is_empty)}
  pub fn terminal_is_empty(&self)->bool{self.inner.is_none()}
 }
}
'''
h=h[:a]+eqstub+h[b:]
h=h.replace('#[path="'+str(next(Path("✏️s").rglob("🧳️workbook-commit/post-equality-drive.rs")).resolve())+'"] mod post_equality_drive;','#[path="'+str(next(Path("✏️s").rglob("🧳️workbook-commit/post-equality-drive.rs")).resolve())+'"] mod post_equality_drive;\n#[path="'+str(next(Path("✏️s").rglob("🧳️workbook-commit/post-gate.rs")).resolve())+'"] mod post_gate;')
h+='''
fn run(decision:bool){
 let root=XmlNode(1);let postroot=XmlNode(1);let original=Snapshot(root);let post=Snapshot(postroot);
 let before=RetainedCloneRef{data:&original,id:(4,0,0,0)};let after=RetainedCloneRef{data:&post,id:(5,0,0,0)};
 let workbook=workbook_source::StoreWorkbookSource::default();let mut state=State{left:1000,done:0,issuer:OriginalSourceTurnIdentity(5),invocation:42,recover:false,decision};let mut gate=post_gate::WorkbookPostGate::default();assert!(!gate.admitted());
 let(d,w)=gate.local_quote(before,after,&workbook,1).unwrap();gate.local_advance(before,after,&workbook,1,&mut effect(&mut state,d.copy_bytes.max(w as usize))).result.unwrap();
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Path);
 FAIL_AT.store(state.done as u64+1,std::sync::atomic::Ordering::SeqCst);
 let(d,w)=gate.local_quote(before,after,&workbook,1).unwrap();assert!(gate.local_advance(before,after,&workbook,1,&mut effect(&mut state,d.copy_bytes.max(w as usize))).result.is_err());
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Path);
 let(d,w)=gate.local_quote(before,after,&workbook,1).unwrap();gate.local_advance(before,after,&workbook,1,&mut effect(&mut state,d.copy_bytes.max(w as usize))).result.unwrap();
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::EqualityBirth);
 let(d,w)=post_gate::WorkbookPostGate::equality_birth_quote::<Snapshot>().unwrap();state.left=1000;gate.begin_equality(before,after,&workbook,&mut effect(&mut state,d.copy_bytes.max(w as usize))).result.unwrap();
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Equality);
 let mut result=None;drop(gate.comparison_into(before,after,&workbook,4096,100,&mut effect(&mut state,100_000),Reply(&mut result),false).unwrap());assert!(result.is_none());
 state.recover=true;let mut result=None;drop(gate.comparison_into(before,after,&workbook,4096,100,&mut effect(&mut state,100_000),Reply(&mut result),true).unwrap());assert!(result.is_some());assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Result);
 state.recover=false;state.left=1000;
 let(d,_)=gate.local_quote(before,after,&workbook,1).unwrap();gate.local_advance(before,after,&workbook,1,&mut effect(&mut state,d.copy_bytes)).result.unwrap();
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Seal);
 drop(gate.equality_close_into(None,4096,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Close);
 drop(gate.equality_close_into(None,4096,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());
 let mut loan=OriginalRetirementCloseLoan(PhantomData);
 drop(gate.equality_close_into(Some(&mut loan),4096,&mut effect(&mut state,100_000),Reply(&mut None),false).unwrap());
 state.recover=true;drop(gate.equality_close_into(Some(&mut loan),4096,&mut effect(&mut state,100_000),Reply(&mut None),true).unwrap());
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Finish);
 state.recover=false;state.left=1000;let(d,_)=gate.local_quote(before,after,&workbook,1).unwrap();gate.local_advance(before,after,&workbook,1,&mut effect(&mut state,d.copy_bytes)).result.unwrap();
 assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Ready);
 let ready=gate.ready(before,after,&workbook,&mut effect(&mut state,100_000)).result.unwrap().unwrap();assert_eq!(ready.0,decision);assert_eq!(gate.admitted(),decision);
 FAIL_AT.store(state.done as u64,std::sync::atomic::Ordering::SeqCst);
 assert!(gate.finish(&mut effect(&mut state,100_000)).result.unwrap().is_none());assert_eq!(gate.stage(),post_gate::WorkbookPostGateStage::Ready);
 gate.finish(&mut effect(&mut state,100_000)).result.unwrap();assert!(gate.terminal_is_empty());assert!(!gate.admitted());
 println!("actual workbook Post gate completed equality, original-loan close and Ready");
}
fn main(){run(true);run(false)}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(h)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
