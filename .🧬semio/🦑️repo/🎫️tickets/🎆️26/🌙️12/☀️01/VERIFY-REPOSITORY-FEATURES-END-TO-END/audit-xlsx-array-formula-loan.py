"""🧪 Exercise the actual formula loan and preview guard with shaped Store effects."""
import runpy
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-array-anchor-placement.py"))
helpers=base["helpers"]+'\nimpl ArrayCreationPreview {fn matches_snapshot_ref(&self,owner:&XlsxSnapshot)->bool{std::ptr::eq(self.snapshot.as_ref(),owner)}}\n'
helpers=helpers.replace("last_col:u32 }","last_col:u32, formula:String }")
helpers=helpers.replace("part_index:usize, scratch:usize}","part_index:usize, scratch:usize, anchor_formula:Option<(usize,usize,usize)>}")
host=base["host"]
host=host.replace("#[derive(Default)] struct RetainedCloneProgress", "#[derive(Clone, Copy, Debug, Default)] struct RetainedCloneProgress")
host=host.replace("fn invariant(value:&'static str)->Self{Self(value)}}","fn invariant(value:&'static str)->Self{Self(value)}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}")
host=host.replace("receipt_refused:bool,marker:","receipt_refused:bool,retiring:bool,marker:")
host=host.replace("receipt_refused:false,marker:","receipt_refused:false,retiring:false,marker:")
host=host.replace("overlap_growth:Option<()>}","overlap_growth:Option<()>,anchor_formula:Option<String>,terminal:bool,anchor_site:Option<loan::ArrayAssemblySite>}")
host=host.replace("if cx.cancelled||cx.items==0", "if cx.cancelled||cx.retiring||cx.items==0")
host=host.replace("struct Effect(u64)","struct Effect(u128)").replace("self.0+=work", "self.0+=u128::from(work)").replace("fn performed_work(&self)->u64","fn performed_work(&self)->u128")
host=host.replace("work:u64}","work:u128}").replace("work:u64,cancelled", "work:u128,cancelled")
host=host.replace("struct ValueError(&'static str);","struct ValueError(&'static str,RetainedCloneProgress);")
host=host.replace("Self{Self(value)}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}","Self{Self(value,Default::default())}fn with_retained_progress(self,p:RetainedCloneProgress)->Self{Self(self.0,p)}fn retained_progress(&self)->RetainedCloneProgress{self.1}")
host=host.replace("owner:Arc<XlsxSnapshot>}","owner:Arc<XlsxSnapshot>,live:std::cell::Cell<bool>}")
host=host.replace("generation==1&&revision==","self.live.get()&&generation==1&&revision==")
stub=r'''
type RetainedAllocationEffect<'a> = Effect;
extern crate self as semio_plugin;
mod retained_command {pub mod __job{pub use crate::Binding as OriginalSourceBinding;}}
impl OriginalWorksheetRead {fn snapshot(&self)->&XlsxSnapshot{self.owner.as_ref()}}
struct Parent;
impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn retirement_should_yield(&self)->bool{false}
 fn retained_grant(&self)->usize{self.cap}
 fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.cap>=d.copy_bytes&&self.items>0)}
 fn with_original_source_effect<R>(&mut self,_:usize,f:impl FnOnce(&mut StepContext<'_>,&mut Effect)->R)->Result<Option<(R,u128)>,ValueError>{
  let mut effect=Effect(0);let result=f(self,&mut effect);Ok(Some((result,effect.0)))
 }
}
fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{
 cx.work+=turn.work;if cx.receipt_refused{return Err(ValueError::invariant("receipt refused"))}turn.result
}
mod array_input{
 use super::*;
 pub fn paid_input_step(cx:&mut StepContext<'_>,d:RetirementDemand,_:u64,f:impl FnOnce())->Result<bool,OriginalTurnFailure>{
  if !cx.admit_work_step(d)?{return Ok(false)} f();cx.work+=1;Ok(true)
 }
}
mod lexer{pub enum LexerStatus{Complete}}
struct ArrayAnchorParts{expression:String}
struct ArrayAnchorInput{parent:usize,coordinates:ArrayAnchorCoordinates,state:u8}
impl ArrayAnchorInput{
 fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:44,depth:1}}
 fn receive(parent:&str,coordinates:&ArrayAnchorCoordinates,output:&mut Option<Self>,effect:&mut Effect)->Result<RetainedCloneStep,ValueError>{
  if output.is_some(){return Err(ValueError::invariant("occupied input"))}
  assert!(effect.performed(1)?);
  *output=Some(Self{parent:parent.as_ptr() as usize,coordinates:*coordinates,state:0});
  Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:44}))
 }
 fn receive_row(parent:&str,coordinates:&ArrayAnchorCoordinates,output:&mut Option<Self>,effect:&mut Effect)->Result<RetainedCloneStep,ValueError>{
  Self::receive(parent,coordinates,output,effect)
 }
 fn take_row_demand()->RetirementDemand{RetirementDemand{copy_bytes:20,depth:1}}
 fn take_row(&mut self,output:&mut Option<XmlNode>,effect:&mut Effect)->Result<RetainedCloneStep,ValueError>{
  assert!(self.is_ready()&&output.is_none());
  assert!(effect.performed(1)?);
  *output=Some(element("row",vec![]));
  Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:20}))
 }
 fn is_ready(&self)->bool{self.state==2}
 fn next_demand(&self,_:&str)->Option<RetirementDemand>{(self.state<2).then_some(RetirementDemand{copy_bytes:12,depth:1})}
 fn advance(&mut self,_:&str,effect:&mut Effect)->Result<RetainedCloneStep,ValueError>{
  assert!(effect.performed(1)?);
  self.state+=1;
  let p=RetainedCloneProgress{copied_items:1,copied_bytes:12};
  Ok(RetainedCloneStep::Progress(p))
 }
 fn close_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:if self.state<3{4}else{0},depth:1}}
 fn close(&mut self,effect:&mut Effect)->Result<RetainedCloneStep,ValueError>{
  assert!(effect.performed(1)?);
  self.state=3;
  Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:4}))
 }
 fn take_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<String>>(),depth:1}}
 fn matches_placement(&self,parent:&str,coordinates:&ArrayAnchorCoordinates)->bool{self.parent==parent.as_ptr() as usize&&&self.coordinates==coordinates}
 fn take_parts(&mut self,formula:&mut Option<String>,output:&mut Option<ArrayAnchorParts>,effect:&mut Effect)->Result<RetainedCloneStep,ValueError>{
  if output.is_some(){return Err(ValueError::invariant("occupied parts"))}
  assert!(effect.performed(1)?);
  *output=Some(ArrayAnchorParts{expression:formula.take().unwrap()});
  Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:Self::take_demand().copy_bytes}))
 }
}
impl ArrayCreationPreview{
 fn next_release_bytes(&self)->usize{self.scratch}
 fn retirement_ready(&self)->bool{true}
 fn anchor_formula_transferred(&self)->bool{self.anchor_formula.is_some()}
}
impl NumericPreview{fn anchor_formula_demand()->RetirementDemand{RetirementDemand{copy_bytes:120,depth:1}}}
'''
def method(source,name):
    start=source.index("    pub fn "+name)
    return source[start:source.index("\n    }",start)+7]
module=next(Path("✏️s").glob("**/📕️xlsx/**/🎮️commands/array-formula-loan.rs")).read_text()
loan_source=module[module.index("pub(crate) struct ArrayAssemblySite"):]
start=loan_source.index("    /// 🔐 Retains a published staged revision")
end=loan_source.index("    /// 📏 Quotes capturing",start)
loan_source=loan_source[:start]+loan_source[end:]
start=loan_source.index("    /// 🫴 Restores the formula from its typed payload holder")
end=loan_source.index("    /// ♻️ Returns the unwound original formula",start)
loan="mod loan{use super::*;\n"+loan_source[:start]+loan_source[end:]+ "}\n"
canonical=base["module"]
formula="impl ArrayCreationPreview{\n"+"\n".join(method(canonical,name) for name in ("matches_transferred_anchor_formula(", "restore_anchor_formula("))+"}\n"
preview=base["preview"]
state="impl NumericPreview{\n"+next(line for line in preview.splitlines() if "pub fn return_preview_demand(" in line)+"\n"+"\n".join(method(preview,name) for name in ("finish_preview(", "return_preview("))+"}\n"
settling=preview[preview.index("fn pay_formula_return"):]
host=host.replace("struct Binding(u8)","pub struct Binding(u8)")
host=host.replace("assert_eq!(p.copied_items,0);false","assert!(p.copied_items<=1);false")
main=r'''
fn main(){
 for (existing,refused) in [(true,false),(true,true),(false,false)]{
  let original=String::from("SUM(A1:A3)");
  let marker=(original.as_ptr() as usize,original.len(),original.capacity());
  let snapshot=Arc::new(Snapshot{xml_parts:vec![Part{document:Document{root:Some(element("worksheet",vec![
   element("other",vec![]),element("sheetData",vec![element("s:row",vec![element("s:c",vec![])])])
  ]))}}]});
  let preview=ArrayCreationPreview{
   refused:false,vacancy:Vacancy{site:1,row:existing.then_some(0),probe:Default::default()},creation:Some(Creation{
    worksheet:cell_address::XlsxWorksheetAddress{node_path:vec![1]},first_row:2,first_col:1,last_row:4,last_col:1,formula:String::new()
   }),snapshot:Arc::clone(&snapshot),part_index:0,scratch:0,anchor_formula:Some(marker)
  };
  let mut numeric=NumericPreview{anchor_site:None,preview:Some(preview),settled:true,binding:Binding(1),lease:(11,2,7),overlap_growth:None,anchor_formula:Some(original),terminal:true};
  let read=OriginalWorksheetRead{source:1,lease:(11,2,7),owner:Arc::clone(&snapshot),live:std::cell::Cell::new(true)};
  let foreign=OriginalWorksheetRead{source:1,lease:(11,2,8),owner:Arc::clone(&snapshot),live:std::cell::Cell::new(true)};
  let demand=NumericPreview::anchor_assembly_demand();
  assert!(numeric.prepare_anchor_assembly(&foreign,1,[2;32],&snapshot,&mut StepContext::new(1,demand.copy_bytes)).is_err());
  assert!(!numeric.prepare_anchor_assembly(&read,1,[2;32],&snapshot,&mut StepContext::new(1,demand.copy_bytes-1)).unwrap());
  let mut admission=StepContext::new(1,demand.copy_bytes);
  assert!(numeric.prepare_anchor_assembly(&read,1,[2;32],&snapshot,&mut admission).unwrap());
  assert_eq!(admission.work,1);
  let mut output=None;
  {
   let mut reopen=StepContext::new(1,0);
   let mut formula=numeric.anchor_assembly(&read,1,[2;32],&snapshot,&reopen).unwrap();
   assert_eq!(reopen.work,0);
   let equal_parent=String::from(if existing{"s:row"}else{"sheetData"});
   let mut input=ArrayAnchorInput{parent:equal_parent.as_ptr() as usize,coordinates:ArrayAnchorCoordinates::new(2,1,4,1).unwrap(),state:2};
   let pay=loan::ArrayAnchorFormulaLoan::take_demand();
   assert!(formula.take_parts(&mut input,&mut output,&mut StepContext::new(1,pay.copy_bytes)).is_err());
   let mut live=None;
   if existing{
    assert!(formula.begin_row_input(&mut live,&mut StepContext::new(1,45)).is_err());
   }else{
    assert!(!formula.begin_row_input(&mut live,&mut StepContext::new(1,44)).unwrap());
    assert!(formula.begin_row_input(&mut live,&mut StepContext::new(1,45)).unwrap());
    let mut row_input=live.take().unwrap();
    assert!(!formula.advance_input(&mut row_input,&mut StepContext::new(1,13)).unwrap());
    assert!(!formula.advance_input(&mut row_input,&mut StepContext::new(1,13)).unwrap());
    let mut row=None;
    assert!(!formula.take_row(&mut row_input,&mut row,&mut StepContext::new(1,20)).unwrap());
    assert!(formula.take_row(&mut row_input,&mut row,&mut StepContext::new(1,21)).unwrap());
    assert!(row.is_some());
   }
   assert!(!formula.begin_input(&mut live,&mut StepContext::new(1,44)).unwrap());
   assert!(live.is_none());
   assert!(formula.begin_input(&mut live,&mut StepContext::new(1,45)).unwrap());
   let mut input=live.unwrap();
   let mut turn=StepContext::new(1,13);
   assert!(!formula.advance_input(&mut input,&mut turn).unwrap());
   assert_eq!(turn.work,1);
   drop(formula);
   read.live.set(false);
   assert!(numeric.anchor_assembly(&read,1,[2;32],&snapshot,&turn).is_err());
   turn.retiring=true;
   let mut formula=numeric.anchor_assembly_for_close(&read,&turn).unwrap();
   turn.cap=4;
   assert!(!formula.close_input(&mut input,&mut turn).unwrap());
   turn.cap=5;
   assert!(formula.close_input(&mut input,&mut turn).unwrap());
   read.live.set(true);
   assert!(formula.begin_input(&mut None,&mut StepContext::new(1,45)).is_err());
   drop(formula);
   let mut formula=numeric.anchor_assembly(&read,1,[2;32],&snapshot,&StepContext::new(1,0)).unwrap();
   let mut live=None;
   assert!(formula.begin_input(&mut live,&mut StepContext::new(1,45)).unwrap());
   let mut input=live.unwrap();
   assert!(!formula.advance_input(&mut input,&mut StepContext::new(1,13)).unwrap());
   assert!(!formula.advance_input(&mut input,&mut StepContext::new(1,13)).unwrap());
   assert!(formula.advance_input(&mut input,&mut StepContext::new(1,0)).unwrap());
   assert!(formula.take_parts(&mut input,&mut output,&mut StepContext::new(2,pay.copy_bytes)).is_err());
   assert!(!formula.take_parts(&mut input,&mut output,&mut StepContext::new(1,pay.copy_bytes-1)).unwrap());
   assert!(output.is_none());
   let mut cx=StepContext::new(1,pay.copy_bytes);cx.receipt_refused=refused;
   assert_eq!(formula.take_parts(&mut input,&mut output,&mut cx).is_err(),refused);
   assert_eq!(output.as_ref().unwrap().expression.as_ptr() as usize,marker.0);
  }
  let mut returned=None;
  let mut cx=StepContext::new(1,usize::MAX);cx.retiring=true;
  assert!(numeric.finish_preview(&read,1,[2;32],&snapshot,&None,&mut returned,&mut cx).is_err());
  assert!(numeric.return_preview(&read,&mut returned,&mut cx).is_err());
  let mut forged=Some(String::from("SUM(A1:A3)"));
  assert!(numeric.restore_assembled_formula(&read,&mut forged,&mut cx).is_err());
  assert!(forged.is_some());
  let mut expression=Some(output.take().unwrap().expression);
  assert!(numeric.restore_assembled_formula(&foreign,&mut expression,&mut cx).is_err());
  let copy=cx.cap;cx.cap=NumericPreview::anchor_formula_demand().copy_bytes-1;
  assert!(!numeric.restore_assembled_formula(&read,&mut expression,&mut cx).unwrap());cx.cap=copy;
  assert!(numeric.restore_assembled_formula(&read,&mut expression,&mut cx).unwrap());
  assert!(expression.is_none());
  assert!(numeric.return_preview(&read,&mut returned,&mut cx).unwrap());
  let original=returned.unwrap().creation.unwrap().formula;
  assert_eq!(original.as_ptr() as usize,marker.0);
 }
 println!("Verified source-bound assembly steps, stale close, exact formula loan, grant and receipt refusal, and original handback.");
}
'''
with tempfile.TemporaryDirectory(prefix="anchor-formula-loan-",dir=ticket/"🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    exe=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    code.write_text(helpers+host+base["probe"]+base["coordinates"]+base["site"]+
        "impl ArrayCreationPreview{"+base["methods"]+"}\n"+
        stub+formula+state+base["placed"]+settling+loan+main)
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe)],check=True,timeout=10)
