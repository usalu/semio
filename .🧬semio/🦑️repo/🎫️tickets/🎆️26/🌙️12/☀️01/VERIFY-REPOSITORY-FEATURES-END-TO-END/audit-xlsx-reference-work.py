"""🧪 Compose the actual direct-reference owner with real scanner/decoder/evaluator and shaped issuance."""
from pathlib import Path
import runpy,shutil,subprocess,tempfile
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/"audit-xlsx-reference-lookup.py"))
head,names,attrs,axis,shape,pure,worker,evaluator=(prior[x] for x in ("head","names","attrs","axis","shape","pure","worker","evaluator_module"))
cell=prior["cell"]
shape=shape.replace("enum ReferenceStatus{Reference","enum ReferenceStatus{Progress,General,Reference")
shape=shape.replace("retire:bool,cancel:bool,phantom","retire:bool,cancel:bool,deny:bool,phantom")
shape=shape.replace("retire,cancel:false,phantom","retire,cancel:false,deny:false,phantom")
shape=shape.replace("cx.work+=turn.work;turn.result","cx.work+=turn.work;if cx.deny{return Err(ValueError)}turn.result")

shape=shape.replace("struct ReferenceCursor{row:u32,col:u32}","struct ReferenceCursor{row:u32,col:u32,general:bool}")
shape=shape.replace("ReferenceStatus::Reference{row:self.row,col:self.col,absolute_row:false,absolute_col:false}","if self.general{ReferenceStatus::General}else{ReferenceStatus::Reference{row:self.row,col:self.col,absolute_row:false,absolute_col:false}}")
key="mod retained_source{pub mod reference_membership{"
extra=r"""
impl ReferenceCursor {
 fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,..Default::default()}}
 fn demand()->RetirementDemand{RetirementDemand{copy_bytes:1,..Default::default()}}
 fn receive(_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,p:&NumericPreview,out:&mut Option<Self>,cx:&mut StepContext)->Result<bool,ValueError>{array_input::paid_input_step(cx,Self::birth_demand(),1,||*out=Some(Self{row:if p.formula==94{2}else{1},col:if p.formula==94{1}else{0},general:p.formula==93}))}
 fn advance(&mut self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&NumericPreview,_:&mut StepContext)->Result<bool,ValueError>{Ok(false)}
 fn receive_membership(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,p:&NumericPreview,out:&mut Option<retained_source::reference_membership::ReferenceMembership>,cx:&mut StepContext)->Result<bool,ValueError>{array_input::paid_input_step(cx,RetirementDemand{copy_bytes:1,..Default::default()},1,||*out=Some(retained_source::reference_membership::ReferenceMembership{row:self.row,col:self.col,member:None,wanted:p.formula==92}))}
 fn advance_membership(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&NumericPreview,m:&mut retained_source::reference_membership::ReferenceMembership,cx:&mut StepContext)->Result<bool,ValueError>{array_input::paid_input_step(cx,RetirementDemand{copy_bytes:1,..Default::default()},1,||m.member=Some(m.wanted))}
 fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,..Default::default()}}
 fn retire(out:&mut Option<Self>,_:&OriginalWorksheetRead,cx:&mut StepContext)->Result<bool,ValueError>{array_input::paid_input_step(cx,Self::retirement_demand(),1,||*out=None)}
}
"""
assert key in shape;shape=shape.replace(key,extra+key)
shape=shape.replace("pub member:Option<bool>}","pub member:Option<bool>,pub wanted:bool}")
shape=shape.replace("impl ReferenceMembership{pub fn result", """impl ReferenceMembership{
pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,..Default::default()}}
pub fn is_complete(&self)->bool{self.member.is_some()}
pub fn demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,..Default::default()})}
pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,..Default::default()})}
pub fn close(out:&mut Option<Self>,_:&OriginalWorksheetRead,cx:&mut StepContext)->Result<bool,ValueError>{array_input::paid_input_step(cx,RetirementDemand{copy_bytes:1,..Default::default()},1,||*out=None)}
pub fn result""")
work=next(prior["repo"].rglob("🧮️reference-work/🦀️.rs")).read_text()
work=work[work.index("/// 🚦 Reports one reference work"):]
work=work.replace('#[path = "cache.rs"]\npub mod cache;','').replace('#[path = "singleton.rs"]\npub mod singleton;','').replace('#[path = "cell-revision.rs"]\npub mod cell_revision;','').replace('#[path = "cache-mutation.rs"]\npub mod cache_mutation;','')
cache=next(prior["repo"].rglob("🧮️reference-work/cache.rs")).read_text()
cache=cache[cache.index("/// 📦 Exact cache field"):]
cache="mod cache {use super::*;use parser::NumericValue;"+cache+"}"
shape=shape.replace("#[derive(Default)]struct RetainedCloneProgress","#[derive(Default,Clone,Copy)]struct RetainedCloneProgress")
shape=shape.replace("copied_bytes:usize,released_bytes:usize}","copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}")
shape=shape.replace("copy_bytes:usize,release_bytes:usize,depth:usize}","copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}")
shape=shape.replace("source:u8,copy:usize,work:u64,retire:bool,cancel:bool,deny:bool,phantom","source:u8,copy:usize,capacity:usize,release:usize,allocation:Option<usize>,work:u64,retire:bool,cancel:bool,deny:bool,phantom")
shape=shape.replace("source:1,copy,work:0,retire,cancel:false,deny:false,phantom","source:1,copy,capacity:usize::MAX,release:usize::MAX,allocation:None,work:0,retire,cancel:false,deny:false,phantom")
shape=shape.replace("self.copy>=d.copy_bytes}fn retirement_should_yield","self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes}fn retirement_should_yield")
shape=shape.replace("Ok(self.copy>=d.copy_bytes)}fn retained_grant","Ok(self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes)}fn retained_grant")
shape=shape.replace("let mut e=Effect(0);let r=f(self,&mut e);Ok(Some((r,e.0)))","let mut e=Effect{work:0,actual:None};let r=f(self,&mut e);self.allocation=e.actual;Ok(Some((r,e.work)))")
shape=shape.replace("struct Effect(u64);impl Effect{fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.0+=n;Ok(true)}}","struct Effect{work:u64,actual:Option<usize>}impl Effect{fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.work+=n;Ok(true)}fn actual(&mut self)->&mut Option<usize>{&mut self.actual}}")
shape=shape.replace("cx.work+=turn.work;if cx.deny{return Err(ValueError)}turn.result","cx.work+=turn.work;if let Some(actual)=cx.allocation.take(){let progress=match &turn.result{Ok(RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p))=>p,Err(_)=>panic!()};assert_eq!(actual,progress.retained_capacity_bytes)}if cx.deny{return Err(ValueError)}turn.result")

shape=shape.replace("impl ValueError{fn invariant(_:&'static str)->Self{Self}}","enum ValueRefusalKind{AllocationFailed}impl ValueError{fn invariant(_:&'static str)->Self{Self}fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}")
shape+='\n#[derive(Debug,PartialEq)]enum XlsxCellValue{Number(f64),Boolean(bool),Error(String)}\n'

work="use numeric_evaluator::{NumericEvaluator,NumericEvaluationStatus,NumericDirectSource};use retained_source::reference_membership::ReferenceMembership;\n"+work
law=r"""
fn main(){
 for &(formula,expected) in &[(91,Some(numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Number(-25.0)))),(92,Some(numeric_evaluator::NumericEvaluationStatus::Failure(NumericScalarFailure::Unresolved))),(94,Some(numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Empty))),(95,Some(numeric_evaluator::NumericEvaluationStatus::Failure(NumericScalarFailure::Excel("#DIV/0!")))),(96,Some(numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Boolean(true)))),(93,None)] {
  for cut in [0,1,3,10,50,5000] {
   let (kind,text)=if formula==95{("e","#DIV/0!")}else if formula==96{("b","1")}else{("n","-25")};let root=element("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1"),("t",kind)],vec![element("v",&[],vec![XmlNode::Text{text:text.into()}])])])])]);
   let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root)}}]});let read=OriginalWorksheetRead{owner:owner.clone(),live:true};let preview=NumericPreview{part:0,formula};let mut work=DirectReferenceWork::default();let mut answer=None;let mut terminal=false;
   for _ in 0..cut {
    let mut no=turn(0,false);let paused=work.advance(&read,1,[0;32],&owner,&preview,&mut answer,&mut no).unwrap();assert_eq!(no.work,0);if matches!(paused,DirectReferenceStep::NeedGeneral|DirectReferenceStep::Ready){assert_eq!(answer,expected);terminal=true;break}assert_eq!(paused,DirectReferenceStep::Waiting);
    let mut one=turn(usize::MAX,false);let step=work.advance(&read,1,[0;32],&owner,&preview,&mut answer,&mut one).unwrap();assert!(one.work<=1);if matches!(step,DirectReferenceStep::NeedGeneral|DirectReferenceStep::Ready){assert_eq!(answer,expected);terminal=true;break}
   }
   if cut==5000{assert!(terminal,"work did not terminate")}
   if terminal&&expected.is_some(){
    let expected_cache=match expected.unwrap(){numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Number(n))=>Some(vec![XlsxCellValue::Number(n)]),numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Boolean(b))=>Some(vec![XlsxCellValue::Boolean(b)]),numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Empty)=>Some(vec![XlsxCellValue::Number(0.0)]),numeric_evaluator::NumericEvaluationStatus::Failure(NumericScalarFailure::Excel(e))=>Some(vec![XlsxCellValue::Error(e.into())]),_=>None};
    for cache_cut in [0,1,2,3,4,5,6,7,8,9,10,12,50]{
     let mut cache=None;assert!(cache::ScalarCacheRows::receive(&work,&read,1,[0;32],&owner,&preview,&mut cache,&mut turn(usize::MAX,false)).unwrap());let mut rows=None;let mut births=0;let stale=OriginalWorksheetRead{owner:owner.clone(),live:false};let mut no_stale=turn(usize::MAX,false);assert!(cache.as_mut().unwrap().advance(&work,&stale,1,[0;32],&owner,&preview,&mut rows,&mut no_stale).is_err());assert_eq!(no_stale.work,0);
     for _ in 0..cache_cut{if rows.is_some(){break}let demand=cache.as_ref().unwrap().demand().unwrap();if demand.capacity_bytes>0{let mut short=turn(usize::MAX,false);short.capacity=demand.capacity_bytes-1;assert!(!cache.as_mut().unwrap().advance(&work,&read,1,[0;32],&owner,&preview,&mut rows,&mut short).unwrap());assert_eq!(short.work,0)}let mut no=turn(0,false);assert!(!cache.as_mut().unwrap().advance(&work,&read,1,[0;32],&owner,&preview,&mut rows,&mut no).unwrap());assert_eq!(no.work,0);let mut one=turn(usize::MAX,false);cache.as_mut().unwrap().advance(&work,&read,1,[0;32],&owner,&preview,&mut rows,&mut one).unwrap();assert_eq!(one.work,1);if demand.capacity_bytes>0{births+=1}}
     if cache_cut==50{assert_eq!(rows.as_ref(),Some(&expected_cache));assert_eq!(births,if formula==95{2}else if formula==92{0}else{1});}
     for _ in 0..20{if cache.is_none(){break}let demand=cache.as_ref().unwrap().close_demand().unwrap();if demand.release_bytes>0{let mut short=turn(usize::MAX,true);short.release=demand.release_bytes-1;assert!(!cache::ScalarCacheRows::close(&mut cache,&read,&mut short).unwrap());assert_eq!(short.work,0)}let mut one=turn(usize::MAX,true);cache::ScalarCacheRows::close(&mut cache,&read,&mut one).unwrap();assert!(one.work<=1)}assert!(cache.is_none());
    }
   }


   if terminal&&formula==95&&cut==5000{
    for fault_cut in 0..15{
     let mut cache=None;assert!(cache::ScalarCacheRows::receive(&work,&read,1,[0;32],&owner,&preview,&mut cache,&mut turn(usize::MAX,false)).unwrap());let mut rows=None;
     for _ in 0..fault_cut{if rows.is_some(){break}cache.as_mut().unwrap().advance(&work,&read,1,[0;32],&owner,&preview,&mut rows,&mut turn(usize::MAX,false)).unwrap();}
     if rows.is_none(){let mut denied=turn(usize::MAX,false);denied.deny=true;assert!(cache.as_mut().unwrap().advance(&work,&read,1,[0;32],&owner,&preview,&mut rows,&mut denied).is_err());assert_eq!(denied.work,1);assert!(cache.as_ref().unwrap().demand().is_err());}
     for _ in 0..20{if cache.is_none(){break}cache::ScalarCacheRows::close(&mut cache,&read,&mut turn(usize::MAX,true)).unwrap();}assert!(cache.is_none());
    }
   }
   if terminal{let stale=OriginalWorksheetRead{owner:owner.clone(),live:false};assert!(work.advance(&stale,1,[0;32],&owner,&preview,&mut answer,&mut turn(usize::MAX,false)).is_err())}
   for _ in 0..30 {if work.is_empty(){break}let mut close=turn(usize::MAX,true);work.close_step(&read,&mut close).unwrap();assert!(close.work<=1)}
   assert!(work.is_empty());
  }
 }

 let root=element("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],vec![element("v",&[],vec![XmlNode::Text{text:"7".into()}])])])])]);
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root)}}]});let read=OriginalWorksheetRead{owner:owner.clone(),live:true};let preview=NumericPreview{part:0,formula:91};let mut work=DirectReferenceWork::default();let mut answer=None;
 for _ in 0..5000{if work.evaluator.is_some(){break}work.advance(&read,1,[0;32],&owner,&preview,&mut answer,&mut turn(usize::MAX,false)).unwrap();}
 assert!(work.evaluator.is_some());let mut denied=turn(usize::MAX,false);denied.deny=true;assert!(work.advance(&read,1,[0;32],&owner,&preview,&mut answer,&mut denied).is_err());assert!(answer.is_some());assert!(work.demand().is_err());assert!(work.advance(&read,1,[0;32],&owner,&preview,&mut answer,&mut turn(usize::MAX,false)).is_err());
 for _ in 0..30{if work.is_empty(){break}work.close_step(&read,&mut turn(usize::MAX,true)).unwrap();}assert!(work.is_empty());
 println!("direct reference work: number, array, blank, general fallback and cancellation cuts passed");
}
"""
with tempfile.TemporaryDirectory(prefix="reference-work-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text("\n".join([head,names,attrs,axis,f'#[path="{cell.resolve()}"] mod worksheet_cells;',shape,pure,worker,evaluator,work,cache,law]));subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=20)
