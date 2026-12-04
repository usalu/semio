"""🧪 Exercise the live vacancy scheduler with deterministic shaped Store effects."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
path = next(root.rglob("array-preview.rs"))
source = path.read_text()
driver = source[source.index("type VacancyOutcome"):source.index("fn paid_anchor_placement")].replace("pub(super) fn advance", "fn advance")
host = r'''
use std::{marker::PhantomData,mem::size_of,sync::Arc};
#[derive(Clone,Copy,Default)]
pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy)]
enum ArrayGroupStatus{Progress,NeedBudget(usize),NeedStorage(OverlapStorage),Complete}
type OverlapStorage=u64;
#[derive(Debug)]
pub struct ValueError(&'static str);
impl ValueError{fn invariant(e:&'static str)->Self{Self(e)}}
pub type OriginalTurnFailure=ValueError;
struct Parent;
impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
struct OriginalWorksheetRead{source:u64,live:bool}
impl OriginalWorksheetRead{
 fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.source==cx.source}
 fn lease(&self)->Option<u64>{Some(self.source)}
 fn matches(&self,generation:u64,_:[u8;32],_:&Arc<XlsxSnapshot>)->bool{self.live&&generation==5}
}
struct Binding(u64);
impl Binding{fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.source}}
#[derive(Default)]
struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u64}
#[derive(Default)]
struct StepContext<'a>{source:u64,copy_bytes:usize,retiring:bool,work:u64,mark:PhantomData<&'a()>}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn retirement_should_yield(&self)->bool{self.work>0}
 fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.copy_bytes>=d.copy_bytes&&self.work==0)}
 fn retained_grant(&self)->usize{self.copy_bytes}
 fn with_original_source_effect<R>(&self,_:usize,f:impl FnOnce((),&mut Effect)->R)->Result<Option<(R,u64)>,ValueError>{
  let mut effect=Effect(self.work);
  let result=f((),&mut effect);
  Ok(Some((result,effect.0-self.work)))
 }
}
struct Effect(u64);
impl Effect{
 fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.0!=0||n!=1{return Ok(false);}self.0+=n;Ok(true)}
}
fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,ValueError>{cx.work+=turn.work;turn.result}
mod array_input{
 use super::*;
 pub fn paid_input_step(cx:&mut StepContext<'_>,d:RetirementDemand,work:u64,f:impl FnOnce())->Result<bool,ValueError>{
  if !cx.admit_work_step(d)?{return Ok(false);}
  cx.work+=work;f();Ok(true)
 }
}
struct XlsxSnapshot;
struct ArrayCreationPreview(bool);
impl ArrayCreationPreview{fn vacancy_complete(&self)->bool{self.0}}
pub struct NumericPreview{settled:bool,binding:Binding,lease:u64,preview:Option<ArrayCreationPreview>,overlap_growth:Option<u64>,scans:u64,releases:u64}
impl NumericPreview{
 fn new()->Self{Self{settled:true,binding:Binding(1),lease:1,preview:Some(ArrayCreationPreview(false)),overlap_growth:None,scans:0,releases:1}}
 fn scan_demand()->RetirementDemand{RetirementDemand{copy_bytes:44,depth:1}}
 fn overlap_growth_slot_demand()->RetirementDemand{RetirementDemand{copy_bytes:39,depth:1}}
 fn overlap_growth_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:3,depth:1})}
 fn scan_backing_release_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:7,depth:1})}
 fn scan(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,out:&mut Option<VacancyOutcome>,cx:&mut StepContext<'_>)->Result<bool,ValueError>{
  array_input::paid_input_step(cx,Self::scan_demand(),1,||{
   assert!(out.is_none());
   *out=Some(Ok(match self.scans {0=>ArrayGroupStatus::NeedBudget(1),1=>ArrayGroupStatus::NeedStorage(7),2=>ArrayGroupStatus::Progress,3=>{self.preview.as_mut().unwrap().0=true;ArrayGroupStatus::Complete},_=>panic!("scanned after completion")}));
   self.scans+=1;
  })
 }
 fn select_overlap_growth(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,amount:u64,cx:&mut StepContext<'_>)->Result<bool,ValueError>{
  array_input::paid_input_step(cx,Self::overlap_growth_slot_demand(),1,||{assert!(self.overlap_growth.is_none());self.overlap_growth=Some(amount)})
 }
 fn advance_overlap_growth(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,ValueError>{
  let d=self.overlap_growth_demand()?;
  array_input::paid_input_step(cx,d,1,||{self.overlap_growth=self.overlap_growth.and_then(|n|(n>1).then_some(n-1));})
 }
 fn release_scan_backing(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,ValueError>{
  let d=self.scan_backing_release_demand()?;
  array_input::paid_input_step(cx,d,1,||{assert_eq!(self.releases,1);self.releases=0})
 }
}
'''
law = r'''
fn main(){
 let owner=Arc::new(XlsxSnapshot);
 let current=OriginalWorksheetRead{source:1,live:true};
 for cut in 0..=17{
  let mut numeric=NumericPreview::new();
  let mut state=ArrayVacancyScan::default();
  let mut done=false;
  for _ in 0..cut {
   let d=state.demand(&numeric).unwrap();
   let mut short=StepContext{source:1,copy_bytes:d.copy_bytes-1,..Default::default()};
   assert!(!state.advance(&mut numeric,&current,5,[0;32],&owner,&mut short).unwrap());
   assert_eq!(short.work,0);
   let mut turn=StepContext{source:1,copy_bytes:d.copy_bytes,..Default::default()};
   done=state.advance(&mut numeric,&current,5,[0;32],&owner,&mut turn).unwrap();
   assert_eq!(turn.work,1);
   if done{break;}
  }
  if done{
   assert_eq!((numeric.scans,numeric.releases),(4,0));
   assert_eq!(numeric.overlap_growth,None);
   assert!(state.outcome.is_none());
  }else if state.outcome.is_some(){
   let stale=OriginalWorksheetRead{source:1,live:false};
   let mut wrong=StepContext{source:2,copy_bytes:usize::MAX,retiring:true,..Default::default()};
   assert!(state.close(&numeric,&stale,&mut wrong).is_err());
   let d=state.close_demand();
   let mut short=StepContext{source:1,copy_bytes:d.copy_bytes-1,retiring:true,..Default::default()};
   assert!(!state.close(&numeric,&stale,&mut short).unwrap());
   let mut full=StepContext{source:1,copy_bytes:d.copy_bytes,retiring:true,..Default::default()};
   assert!(state.close(&numeric,&stale,&mut full).unwrap());
   assert_eq!(full.work,1);
  }
  if cut==17{assert!(done);}
 }
 println!("Verified vacancy action sequencing, grant refusal and original stale status retirement.");
}
'''
with tempfile.TemporaryDirectory(prefix="array-vacancy-", dir=ticket / "🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    binary=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    code.write_text(host + driver + law)
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(binary)],check=True,timeout=30)
    subprocess.run([str(binary)],check=True,timeout=10)
