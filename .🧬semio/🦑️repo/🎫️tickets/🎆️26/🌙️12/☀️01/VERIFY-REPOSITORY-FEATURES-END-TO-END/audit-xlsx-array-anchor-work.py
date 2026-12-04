"""🧪 Exercise actual anchor orchestration against shaped one-action Store owners."""
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
owner = next(xlsx.rglob("array-anchor-work.rs"))
source = owner.read_text()
start = source.index("use semio_framework_value")
end = source.index("use std::sync::Arc;", start)
source = source[:start] + "use super::*;" + source[end + len("use std::sync::Arc;"):]
shape = r'''
#![allow(dead_code)]
use std::sync::Arc;
type OriginalTurnFailure = &'static str;
struct StepContext<'a>(&'a mut usize, bool, bool);
impl StepContext<'_> {
 fn pay(&mut self) -> bool {
  if std::mem::replace(&mut self.1, false) { *self.0 += 1; true } else { false }
 }
}
#[derive(Debug)]
struct ValueError(&'static str);
impl ValueError { fn invariant(text: &'static str) -> Self { Self(text) } }
impl From<ValueError> for &'static str { fn from(error:ValueError)->Self{error.0} }
struct Parent;
impl Parent { fn validate_borrowed_context(&self,_:&StepContext<'_>) -> Result<(),OriginalTurnFailure> { Ok(()) } }
#[derive(Default)]
struct RetirementDemand { copy_bytes:usize, maximum_copy_bytes:usize }
type Demand=RetirementDemand;
fn quote(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,maximum_copy_bytes:0}}
impl StepContext<'_> {
 fn original_source_parent(&self) -> Result<Parent,OriginalTurnFailure> { Ok(Parent) }
 fn original_retirement_active(&self) -> bool { self.2 }
 fn retained_grant(&self) -> Demand { Demand{copy_bytes:0,maximum_copy_bytes:usize::MAX} }
}
struct XlsxSnapshot;
struct OriginalWorksheetRead;
impl OriginalWorksheetRead { fn matches_turn(&self,_:&StepContext<'_>) -> bool { true } }
struct ArrayAnchorInput(usize);
impl ArrayAnchorInput { fn is_ready(&self) -> bool { self.0 == 3 } fn close_demand(&self)->Demand { Demand{copy_bytes:self.0,maximum_copy_bytes:0} } }
struct ArrayAnchorParts { expression:String }
struct XmlNode(String);
struct InsertionRevisionTarget(bool);
impl InsertionRevisionTarget { fn demand()->RetirementDemand{quote(1)} fn creates_row(&self) -> bool { self.0 } }
#[derive(Default)]
struct OriginalAnchorStaging { row: Option<bool>, cursor: Option<String>, node: Option<XmlNode> }
impl OriginalAnchorStaging {
 fn receive_demand()->RetirementDemand{quote(1)}
 fn demand(&self)->Result<Option<Demand>,ValueError>{Ok(self.node.is_none().then_some(quote(1)))}

 fn staged_node(&self)->Option<&XmlNode>{self.node.as_ref()}
 fn close_demand(&self)->Result<Option<Demand>,ValueError> {
  Ok(self.row.map(|_| Demand{copy_bytes:1,maximum_copy_bytes:0}))
 }
 fn close(&mut self,_:&OriginalWorksheetRead,parts:&mut Option<ArrayAnchorParts>,row:&mut Option<XmlNode>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure> {
  assert!(cx.2 && self.row.is_some());
  if !cx.pay() { return Ok(()); }
  if let Some(node)=self.node.take() {
   assert!(parts.is_none());
   *parts=Some(ArrayAnchorParts{expression:node.0});
   if self.row==Some(true) { *row=Some(XmlNode(String::new())); }
  } else if let Some(expression)=self.cursor.take() {
   assert!(parts.is_none());
   *parts=Some(ArrayAnchorParts{expression});
  } else { self.row=None; }
  Ok(())
 }
 fn is_admitted(&self) -> bool { self.row.is_some() }
 fn has_started(&self) -> bool { self.cursor.is_some() || self.node.is_some() }
 fn receive(&mut self,t:&InsertionRevisionTarget,_:&OriginalWorksheetRead,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  assert!(self.row.is_none());
  if !cx.pay() { return Ok(false); }
  self.row=Some(t.0);
  Ok(true)
 }
 fn advance(&mut self,_:&OriginalWorksheetRead,parts:&mut Option<ArrayAnchorParts>,row:&mut Option<XmlNode>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  if self.node.is_some() { return Ok(true); }
  if !cx.pay() { return Ok(false); }
  if let Some(expression)=self.cursor.take() {
   assert_eq!(row.take().is_some(),self.row.unwrap());
   self.node=Some(XmlNode(expression));
   return Ok(true);
  }
  self.cursor=Some(parts.take().ok_or("lost parts")?.expression);
  Ok(false)
 }
}
struct NumericPreview { row:bool, formula:Option<String>, loan:Option<String>, assembly:bool }
struct Loan<'a>(&'a mut NumericPreview);
type ArrayAnchorFormulaLoan<'a>=Loan<'a>;
impl NumericPreview {
 fn anchor_formula_demand()->RetirementDemand{quote(1)}
 fn anchor_assembly_demand()->RetirementDemand{quote(1)}
 fn anchor_input_demand(&self,_:&OriginalWorksheetRead,_:&ArrayAnchorInput)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn anchor_assembly_for_close(&mut self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->Result<Loan<'_>,OriginalTurnFailure>{
  assert!(cx.2);
  self.anchor_assembly(read,1,[2;32],&Arc::new(XlsxSnapshot),cx)
 }

 fn receive_insertion_target(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,out:&mut Option<InsertionRevisionTarget>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  if !cx.pay() { return Ok(false); }
  *out=Some(InsertionRevisionTarget(self.row));
  Ok(true)
 }
 fn has_anchor_formula(&self)->bool { self.loan.is_some() }
 fn has_anchor_assembly(&self)->bool { self.assembly }
 fn take_anchor_formula(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  if !cx.pay() { return Ok(false); }
  self.loan=Some(self.formula.take().ok_or("formula taken twice")?);
  Ok(true)
 }
 fn prepare_anchor_assembly(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  if !cx.pay() { return Ok(false); }
  assert!(self.loan.is_some());
  self.assembly=true;
  Ok(true)
 }
 fn restore_anchor_formula(&mut self,_:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
  assert!(cx.2 && self.formula.is_none());
  if !cx.pay() { return Ok(false); }
  self.formula=self.loan.take();
  Ok(true)
 }
 fn restore_anchor_payload(&mut self,_:&OriginalWorksheetRead,_:&InsertionRevisionTarget,payload:&mut ArrayAnchorPayloadClose,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
  assert!(cx.2 && self.formula.is_none());
  if !cx.pay() { return Ok(false); }
  self.formula=payload.0.take();
  Ok(true)
 }
 fn anchor_assembly(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&StepContext<'_>) -> Result<Loan<'_>,OriginalTurnFailure> {
  assert!(self.assembly && (cx.2 || self.loan.is_some()));
  Ok(Loan(self))
 }
}
impl Loan<'_> {
 fn input_demand()->RetirementDemand{quote(1)}
 fn take_demand()->RetirementDemand{quote(1)}
 fn take_row_demand()->RetirementDemand{quote(1)}
 fn close_input_demand(input:&ArrayAnchorInput)->RetirementDemand{input.close_demand()}

 fn close_input(&mut self,input:&mut ArrayAnchorInput,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
  assert!(cx.2 && input.0 > 0);
  if cx.pay() { input.0-=1; }
  Ok(input.0==0)
 }
 fn begin_input(&mut self,out:&mut Option<ArrayAnchorInput>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  assert!(out.is_none());
  if !cx.pay() { return Ok(false); }
  *out=Some(ArrayAnchorInput(1));
  Ok(true)
 }
 fn begin_row_input(&mut self,out:&mut Option<ArrayAnchorInput>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  assert!(self.0.row);
  self.begin_input(out,cx)
 }
 fn advance_input(&mut self,input:&mut ArrayAnchorInput,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  if !cx.pay() { return Ok(false); }
  input.0+=1;
  Ok(input.is_ready())
 }
 fn take_row(&mut self,input:&mut ArrayAnchorInput,out:&mut Option<XmlNode>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  assert!(input.is_ready() && self.0.row);
  if !cx.pay() { return Ok(false); }
  input.0=0;
  *out=Some(XmlNode(String::new()));
  Ok(true)
 }
 fn take_parts(&mut self,input:&mut ArrayAnchorInput,out:&mut Option<ArrayAnchorParts>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
  assert!(input.is_ready());
  if !cx.pay() { return Ok(false); }
  input.0=0;
  *out=Some(ArrayAnchorParts{expression:self.0.loan.take().ok_or("lost original")?});
  Ok(true)
 }
}
#[derive(Default)]
struct ArrayAnchorPayloadClose(Option<String>);
impl ArrayAnchorPayloadClose {
 fn formula_demand()->RetirementDemand{quote(1)}
 fn return_formula_demand(&self)->RetirementDemand{quote(1)}

 fn is_empty(&self)->bool{self.0.is_none()}
 fn has_formula_handback(&self)->bool { self.0.is_some() }
 fn take_formula(&mut self,_:&InsertionRevisionTarget,_:&OriginalWorksheetRead,parts:&mut ArrayAnchorParts,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
  assert!(cx.2 && self.0.is_none() && !parts.expression.is_empty());
  if !cx.pay() { return Ok(false); }
  self.0=Some(std::mem::take(&mut parts.expression));
  Ok(true)
 }
 fn demand(&self,parts:&Option<ArrayAnchorParts>,row:&Option<XmlNode>,_:usize)->Result<Option<Demand>,ValueError> {
  assert!(self.0.is_none() && parts.as_ref().is_none_or(|parts|parts.expression.is_empty()));
  Ok((parts.is_some()||row.is_some()).then_some(Demand{copy_bytes:1,maximum_copy_bytes:0}))
 }
 fn close(&mut self,_:&InsertionRevisionTarget,_:&OriginalWorksheetRead,parts:&mut Option<ArrayAnchorParts>,row:&mut Option<XmlNode>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure> {
  assert!(cx.2 && (parts.is_some()||row.is_some()));
  if cx.pay() && parts.take().is_none() { row.take(); }
  Ok(())
 }
}
fn cancellation_at_every_cut(row:bool) {
 let full=if row {14} else {10};
 for cut in 0..=full {
  let formula=String::from("SUM(A1:A3)");
  let address=formula.as_ptr();
  let mut numeric=NumericPreview{row,formula:Some(formula),loan:None,assembly:false};
  let mut work=work::ArrayAnchorWork::default();
  let mut paid=0;
  let owner=Arc::new(XlsxSnapshot);
  for step in 0..cut {
   assert_eq!(work.advance(&mut numeric,&OriginalWorksheetRead,1,[2;32],&owner,&mut StepContext(&mut paid,true,false)).unwrap(),step+1==full);
  }
  assert!(work.close(&mut numeric,&OriginalWorksheetRead,&mut StepContext(&mut paid,true,false)).is_err());
  let mut closed=false;
  for _ in 0..24 {
   let before=paid;
   let quote=work.close_demand(&numeric,usize::MAX).unwrap();
   let denied=work.close(&mut numeric,&OriginalWorksheetRead,&mut StepContext(&mut paid,false,true)).unwrap();
   assert_eq!(paid,before);
   closed=work.close(&mut numeric,&OriginalWorksheetRead,&mut StepContext(&mut paid,true,true)).unwrap();
   assert_eq!(denied,closed);
   assert_eq!(quote.copy_bytes!=0,!closed);
   assert_eq!(paid,before+usize::from(!closed));
   if closed { break; }
  }
  assert!(closed && numeric.loan.is_none());
  assert_eq!(numeric.formula.unwrap().as_ptr(),address);
  let (staging,_,parts,row)=work.insertion_slots();
  assert!(staging.close_demand().unwrap().is_none() && parts.is_none() && row.is_none());
 }
}
fn main() {
 for row in [false,true] {
  let formula=String::from("SUM(A1:A3)");
  let address=formula.as_ptr();
  let mut numeric=NumericPreview{row,formula:Some(formula),loan:None,assembly:false};
  let mut owner=work::ArrayAnchorWork::default();
  let mut paid=0;
  let mut done=false;
  for _ in 0..24 {
   let before=paid;
   assert_eq!(owner.demand(&numeric,&OriginalWorksheetRead).unwrap().copy_bytes,1);
   assert!(!owner.advance(&mut numeric,&OriginalWorksheetRead,1,[2;32],&Arc::new(XlsxSnapshot),&mut StepContext(&mut paid,false,false)).unwrap());
   assert_eq!(paid,before);
   done=owner.advance(&mut numeric,&OriginalWorksheetRead,1,[2;32],&Arc::new(XlsxSnapshot),&mut StepContext(&mut paid,true,false)).unwrap();
   assert_eq!(paid,before+1);
   if done {break;}
  }
  assert!(done);
  assert_eq!(paid,if row {14} else {10});
  let (staging,target,parts,row_node)=owner.insertion_slots();
  assert_eq!(target.as_ref().unwrap().0,row);
  assert!(parts.is_none()&&row_node.is_none());
  assert_eq!(staging.node.as_ref().unwrap().0.as_ptr(),address);
 }
 cancellation_at_every_cut(false);
 cancellation_at_every_cut(true);
 println!("Verified both anchor placements, denied grants, and exact formula restoration at all 26 forward cuts.");
}
'''
with tempfile.TemporaryDirectory(prefix="anchor-work-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    shaped = root / "main.rs"
    binary = root / "law"
    shaped.write_text(shape + "\nmod work {\n" + source + "\n}\n")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(shaped), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
