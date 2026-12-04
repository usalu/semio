"""🧪 Verify the actual placement-into method with shaped original issuer receipts."""
from pathlib import Path
import shutil,subprocess,tempfile
ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
source=next(repo.rglob("array-preview.rs")).read_text()
start=source.index("    pub fn anchor_placement_demand()")
end=source.index("    /// 📏 Quotes the next completed-scan backing release",start)
actual=source[start:end]
a=actual.index("    /// 📍 Borrows the exact insertion site")
b=actual.index("    /// 📏 Quotes the destination slot",a)
actual=actual[:a]+actual[b:]
actual=actual.replace("crate::lookup::scratch::run_work","run_work")
shape=r"""
use std::{mem::size_of,sync::Arc,marker::PhantomData};
#[derive(Clone,Copy,Default)]struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Clone,Copy,Default)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u64}
#[derive(Debug)]struct ValueError;
impl ValueError{fn invariant(_:&'static str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
type OriginalTurnFailure=ValueError;
struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext)->Result<(),ValueError>{Ok(())}}
struct Effect(u64);impl Effect{fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.0+=n;Ok(true)}fn performed_work(&self)->u64{self.0}}
struct StepContext<'a>{source:u8,copy:usize,deny:bool,work:u64,phantom:PhantomData<&'a()>}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}}
fn run_work(cx:&mut StepContext,d:RetirementDemand,f:impl FnOnce(&mut Effect)->RetainedWorkOutcome)->Result<bool,ValueError>{if cx.copy<d.copy_bytes{return Ok(false)}let mut e=Effect(0);let t=f(&mut e);cx.work+=t.work;if cx.deny{return Err(ValueError)}match t.result?{RetainedCloneStep::Complete(_)=>Ok(true),_=>Ok(false)}}
#[derive(Clone,Copy)]struct Binding(u8);impl Binding{fn matches(&self,c:&StepContext)->bool{self.0==c.source}}
struct XlsxSnapshot;
struct OriginalWorksheetRead{owner:Arc<XlsxSnapshot>}
impl OriginalWorksheetRead{fn matches_turn(&self,c:&StepContext)->bool{c.source==1}fn lease(&self)->Option<(usize,u16,u64)>{Some((1,2,3))}fn matches(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>)->bool{g==7&&r==[8;32]&&Arc::ptr_eq(&self.owner,o)}}
struct ArrayAnchorPlacement<'a>{_reference:&'a ()}
struct ArrayCreationPreview{owner:Arc<XlsxSnapshot>,valid:bool}
impl ArrayCreationPreview{fn matches_snapshot(&self,o:&Arc<XlsxSnapshot>)->bool{Arc::ptr_eq(&self.owner,o)}fn anchor_placement(&self)->Result<ArrayAnchorPlacement<'_>,&'static str>{if self.valid{Ok(ArrayAnchorPlacement{_reference:&()})}else{Err("bad")}}}
struct NumericPreview{preview:Option<ArrayCreationPreview>,settled:bool,binding:Binding,lease:(usize,u16,u64),overlap_growth:Option<()>}
fn cx(copy:usize,deny:bool)->StepContext<'static>{StepContext{source:1,copy,deny,work:0,phantom:PhantomData}}
"""
law=r"""
fn main(){
 let owner=Arc::new(XlsxSnapshot);let read=OriginalWorksheetRead{owner:owner.clone()};let numeric=NumericPreview{preview:Some(ArrayCreationPreview{owner:owner.clone(),valid:true}),settled:true,binding:Binding(1),lease:(1,2,3),overlap_growth:None};
 let mut slot=None;let mut settled=true;let mut no=cx(0,false);assert!(!numeric.anchor_placement_into(&read,7,[8;32],&owner,&mut slot,&mut settled,&mut no).unwrap());assert!(slot.is_none()&&settled);assert_eq!(no.work,0);
 let mut one=cx(usize::MAX,false);assert!(numeric.anchor_placement_into(&read,7,[8;32],&owner,&mut slot,&mut settled,&mut one).unwrap());assert!(slot.is_some()&&settled);assert_eq!(one.work,1);
 let mut slot=None;let mut settled=true;let mut deny=cx(usize::MAX,true);assert!(numeric.anchor_placement_into(&read,7,[8;32],&owner,&mut slot,&mut settled,&mut deny).is_err());assert!(slot.is_some()&&!settled);assert_eq!(deny.work,1);
 let bad=NumericPreview{preview:Some(ArrayCreationPreview{owner:owner.clone(),valid:false}),settled:true,binding:Binding(1),lease:(1,2,3),overlap_growth:None};let mut slot=None;let mut settled=true;assert!(bad.anchor_placement_into(&read,7,[8;32],&owner,&mut slot,&mut settled,&mut cx(usize::MAX,false)).is_err());assert!(slot.is_none()&&!settled);
 println!("actual placement into-slot: denial, funded receipt and post-effect refusal passed");
}
"""
with tempfile.TemporaryDirectory(prefix="placement-into-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(shape+"impl NumericPreview{"+actual+"}"+law);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
