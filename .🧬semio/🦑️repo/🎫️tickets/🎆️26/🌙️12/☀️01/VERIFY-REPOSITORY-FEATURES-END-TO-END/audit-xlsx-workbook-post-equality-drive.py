"""🧪 Exercise actual Post equality outer receipt with real shaped equality driver."""
from pathlib import Path
import runpy,re,subprocess,tempfile,shutil
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-replacement-equality.py"))
h=base["rust"].split("fn main(){",1)[0]
h=h.replace("pub copy_bytes:usize,pub depth:usize","pub copy_bytes:usize,pub depth:usize,pub capacity_bytes:usize,pub release_bytes:usize")
h=re.sub(r"(?<!struct )RetirementDemand\{([^{}]*?)\}",lambda m:m.group(0) if ".." in m.group(1) else "RetirementDemand{"+m.group(1)+",..Default::default()}",h)
h=h.replace("impl ValueError{pub fn invariant(_: &str)->Self{Self}}","impl ValueError{pub fn invariant(_: &str)->Self{Self}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}pub fn retained_progress(&self)->RetainedCloneProgress{Default::default()}}")
h=h.replace("pub struct OriginalRetirementFailure;","pub struct OriginalRetirementFailure;impl OriginalRetirementFailure{fn retained_progress(&self)->RetainedCloneProgress{Default::default()}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}")
h+="\nimpl RetainedCloneProgress{fn saturating_add(self,b:Self)->Self{Self{copied_items:self.copied_items+b.copied_items,copied_bytes:self.copied_bytes+b.copied_bytes}}fn checked_add(self,b:Self)->Result<Self,ValueError>{Ok(self.saturating_add(b))}}\n"
h+=r'''
extern crate self as semio_os_kernel;
extern crate self as semio_framework_value_native_storage;
pub struct NativeSeedTemplate<T>{
 count:usize,
 size:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->Option<usize>,
 write:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->bool,
}
impl<T> NativeSeedTemplate<T>{
 pub unsafe fn fields(count:usize,size:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->Option<usize>,write:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->bool)->Self{Self{count,size,write}}
 pub fn part_count(&self)->usize{self.count}
 pub unsafe fn part_size(&self,target:*mut std::mem::MaybeUninit<T>,i:usize)->Option<usize>{unsafe{(self.size)(target,i)}}
 pub unsafe fn write_part(&self,target:*mut std::mem::MaybeUninit<T>,i:usize)->bool{unsafe{(self.write)(target,i)}}
}

extern crate self as semio_s_artifact_stdio_xlsx_base_workbook_selection;
pub use retained::conclude as retained_conclude;
pub mod workbook_source{
 use super::*;
 pub trait WorkbookPartStorage{type Part;fn original_root(&self)->&schema::snapshot::XmlNode;}
 pub struct WorkbookPart<'a,P>{pub left:retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,pub marker:PhantomData<P>}
#[derive(Clone,Copy)]pub struct WorkbookProjectionReceipt{source:(u64,usize,usize,usize),invocation:u64,issuer:OriginalSourceTurnIdentity}
#[derive(Default)]pub struct StoreWorkbookSource{pub fresh_calls:std::cell::Cell<usize>}
impl StoreWorkbookSource{
 fn part<'a,S:WorkbookPartStorage>(&self,s:retained_clone::RetainedCloneRef<'a,S>)->WorkbookPart<'a,S::Part>{
  WorkbookPart{left:retained_clone::RetainedCloneRef{data:s.data.original_root(),id:(1,0,0,0)},marker:PhantomData}
 }
 pub fn projection_action_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{
  Ok((RetirementDemand{copy_bytes:3,depth:1,..Default::default()},2))
 }
 pub fn with_quote_part<S:WorkbookPartStorage,R>(&self,s:retained_clone::RetainedCloneRef<'_,S>,quote:impl for<'a> FnOnce(WorkbookPart<'a,S::Part>)->Result<R,ValueError>)->Result<R,ValueError>{
  quote(self.part(s))
 }
 pub fn project_action<'a,S:WorkbookPartStorage>(&self,s:retained_clone::RetainedCloneRef<'a,S>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(WorkbookPart<'a,S::Part>,WorkbookProjectionReceipt,RetainedCloneProgress)>>{
  assert!(!e.state.recover);e.performed(2).unwrap();self.fresh_calls.set(self.fresh_calls.get()+1);
  RetainedWorkOutcome{result:Ok(Some((self.part(s),WorkbookProjectionReceipt{source:s.id,invocation:e.state.invocation,issuer:e.state.issuer},RetainedCloneProgress{copied_items:1,copied_bytes:3}))),work:2}
 }
 pub fn recover_project_action<'a,S:WorkbookPartStorage>(&self,s:retained_clone::RetainedCloneRef<'a,S>,receipt:WorkbookProjectionReceipt,e:&RetainedAllocationEffect)->Result<WorkbookPart<'a,S::Part>,ValueError>{
  if !e.state.recover||s.id!=receipt.source||e.state.invocation!=receipt.invocation||e.state.issuer!=receipt.issuer{return Err(ValueError)}
  Ok(self.part(s))
 }
}
}
pub mod post_path_proof{
 use super::*;use workbook_source::*;
 pub struct WorkbookPostPathProof<'a>{pub right:retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>}
 impl WorkbookPostPathProof<'_>{
  pub fn roots_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:2,depth:1,..Default::default()},1))}
  pub fn with_quote_roots<S:WorkbookPartStorage,R>(&self,_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<S>,w:&WorkbookPart<S::Part>,f:impl FnOnce(retained_clone::RetainedCloneRef<schema::snapshot::XmlNode>,retained_clone::RetainedCloneRef<schema::snapshot::XmlNode>)->Result<R,ValueError>)->Result<R,ValueError>{f(w.left,self.right)}
  pub fn borrow_roots<'a,S:WorkbookPartStorage>(&'a self,_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<'a,S>,w:&WorkbookPart<'a,S::Part>)->Result<(retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>),ValueError>{Ok((w.left,self.right))}
  pub fn project_roots<'a,S:WorkbookPartStorage>(&'a self,_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<'a,S>,w:&WorkbookPart<'a,S::Part>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,retained_clone::RetainedCloneRef<'a,schema::snapshot::XmlNode>,RetainedCloneProgress)>>{e.performed(1).unwrap();RetainedWorkOutcome{result:Ok(Some((w.left,self.right,RetainedCloneProgress{copied_items:1,copied_bytes:2}))),work:1}}
 }
}
pub mod post_equality{
 use super::*;use retained::{Reply,Done};use retained_clone::RetainedCloneRef;use schema::snapshot::XmlNode;
 #[derive(Default)]pub struct WorkbookPostEquality{pub inner:Option<StoreReplacementEquality>}
 impl WorkbookPostEquality{
  pub fn seed_template()->NativeSeedTemplate<Self>{
   unsafe{NativeSeedTemplate::fields(1,|_,i|(i==0).then_some(std::mem::size_of::<Self>()),|t,i|{
    if i!=0{return false}
    t.write(std::mem::MaybeUninit::new(Self::default()));true
   })}
  }

  pub fn birth_quote()->Result<(RetirementDemand,u64),ValueError>{StoreReplacementEquality::receive_quote()}
  pub fn advance_quote(&self,l:RetainedCloneRef<XmlNode>,r:RetainedCloneRef<XmlNode>,b:usize,m:u64)->Result<(RetirementDemand,u64),ValueError>{self.inner.as_ref().unwrap().advance_quote(l,r,b,m)}
  pub fn advance_into<'r>(&mut self,l:RetainedCloneRef<XmlNode>,r:RetainedCloneRef<XmlNode>,b:usize,m:u64,e:&mut RetainedAllocationEffect,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{self.inner.as_mut().unwrap().advance_into(l,r,b,m,e,reply,recover)}
  pub fn terminal_is_empty(&self)->bool{self.inner.as_ref().is_none_or(StoreReplacementEquality::terminal_is_empty)}
 }
}
#[path="SOURCE"] mod post_equality_drive;
use post_equality_drive::WorkbookPostCompare;
struct Snapshot(XmlNode);
impl workbook_source::WorkbookPartStorage for Snapshot{type Part=();fn original_root(&self)->&XmlNode{&self.0}}
fn comparison(refuse_final_work:bool){
 let snap=Snapshot(XmlNode(1));let staged=Snapshot(XmlNode(1));
 let left=RetainedCloneRef{data:&snap.0,id:(1,0,0,0)};let right=RetainedCloneRef{data:&staged.0,id:(2,0,0,0)};
 let before=RetainedCloneRef{data:&snap,id:(4,0,0,0)};let post=RetainedCloneRef{data:&staged,id:(5,0,0,0)};
 let workbook=workbook_source::StoreWorkbookSource::default();let path=post_path_proof::WorkbookPostPathProof{right};
 let mut state=State{left:1000,done:0,issuer:OriginalSourceTurnIdentity(5),invocation:42,recover:false,decision:true};
 let seed=WorkbookPostCompare::seed_template();let mut state_storage=std::mem::MaybeUninit::uninit();
 for i in 0..seed.part_count(){unsafe{
  assert!(seed.part_size(&mut state_storage,i).unwrap()<=4096);
  assert!(seed.write_part(&mut state_storage,i));
 }}
 let mut compare=unsafe{state_storage.assume_init()};assert!(compare.terminal_is_empty());StoreReplacementEquality::receive(left,right,&mut compare.equality_mut().unwrap().inner,&mut effect(&mut state,100_000)).result.unwrap();
 let(d,w)=compare.quote(&path,before,post,&workbook,4096,100).unwrap();assert!(d.copy_bytes>0&&w>0);
 let mut result=None;drop(compare.advance_into(&path,before,post,&workbook,4096,100,&mut effect(&mut state,100_000),Reply(&mut result),false).unwrap());assert!(result.is_none()&&compare.pending());
 let paid=state.done;state.recover=true;state.invocation=43;let mut wrong=None;drop(compare.advance_into(&path,before,post,&workbook,4096,100,&mut effect(&mut state,100_000),Reply(&mut wrong),true).unwrap());assert!(matches!(wrong,Some(Err(_))));assert_eq!(state.done,paid);
 state.invocation=42;let foreign_snapshot=RetainedCloneRef{data:&snap,id:(99,0,0,0)};
 let mut wrong=None;
 drop(compare.advance_into(&path,foreign_snapshot,post,&workbook,4096,100,&mut effect(&mut state,100_000),Reply(&mut wrong),true).unwrap());
 assert!(matches!(wrong,Some(Err(_))));assert_eq!(state.done,paid);
 state.left=if refuse_final_work{2}else{1000};
 let mut recovered=None;
 drop(compare.advance_into(&path,before,post,&workbook,4096,100,&mut effect(&mut state,100_000),Reply(&mut recovered),true).unwrap());
 assert!(!compare.pending());
 if refuse_final_work{
  assert!(matches!(recovered,Some(Err(_))));assert_eq!(state.done-paid,2);
  let (quote,work)=compare.projection_close_quote().unwrap();
  state.left=work;state.issuer=OriginalSourceTurnIdentity(6);
  assert!(compare.close_projection(&mut effect(&mut state,quote.copy_bytes)).result.is_err());
  state.issuer=OriginalSourceTurnIdentity(5);
  assert!(compare.close_projection(&mut effect(&mut state,quote.copy_bytes-1)).result.unwrap().is_none());
  let retired=compare.close_projection(&mut effect(&mut state,quote.copy_bytes));
  assert_eq!(retired.work,1);assert_eq!(retired.result.unwrap().unwrap().copied_bytes,quote.copy_bytes);
 }else{
  assert!(matches!(recovered,Some(Ok(RetainedCloneStep::Progress(_)))));assert_eq!(state.done-paid,3);
 }
 assert!(compare.projection_close_quote().is_none());
 assert_eq!(workbook.fresh_calls.get(),1);
}
fn main(){
 comparison(false);comparison(true);
 println!("actual Post comparison preserved both paid projections over recovery and retired a settled receipt after final Work refusal");
}
'''.replace("SOURCE",str(next(Path("✏️s").rglob("🧳️workbook-commit/post-equality-drive.rs")).resolve()))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(h)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
