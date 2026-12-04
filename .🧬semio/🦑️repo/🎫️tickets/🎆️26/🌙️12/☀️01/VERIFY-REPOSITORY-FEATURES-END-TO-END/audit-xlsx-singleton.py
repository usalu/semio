"""🧪 Exercise actual singleton witness with shaped Store and placement issuance."""
from pathlib import Path
import runpy,shutil,subprocess,tempfile
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/"audit-xlsx-reference-work.py"))
head,names,attrs,axis,shape,pure,worker,evaluator,work,cache=(prior[x] for x in ("head","names","attrs","axis","shape","pure","worker","evaluator","work","cache"))
cell=prior["cell"]
singleton=next(prior["prior"]["repo"].rglob("🧮️reference-work/singleton.rs")).read_text()
singleton=singleton[singleton.index("/// 🚦 Reports the paid placement"):]
singleton="mod singleton {use super::*;"+singleton+"}"
shape+="""
#[derive(Clone,Copy)]struct ArrayAnchorCoordinates{single:bool}
impl ArrayAnchorCoordinates{fn range(&self)->&str{if self.single{"A1"}else{"A1:B2"}}fn reference(&self)->&str{"A1"}}
struct Worksheet{node_path:[usize;1]}
struct ArrayAnchorPlacement<'a>{worksheet:&'a Worksheet,row_index:Option<usize>,child_index:usize,coordinates:ArrayAnchorCoordinates}
static SHEET:Worksheet=Worksheet{node_path:[0]};
impl NumericPreview{
 fn direct_formula_identity(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext)->Result<(usize,usize),ValueError>{Ok((self.formula,1))}
 fn anchor_placement_into_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<ArrayAnchorPlacement>>()+2*size_of::<bool>(),..Default::default()}}
 fn anchor_placement_into<'a>(&'a self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,out:&mut Option<ArrayAnchorPlacement<'a>>,settled:&mut bool,cx:&mut StepContext)->Result<bool,ValueError>{let demand=Self::anchor_placement_into_demand();if !cx.retained_work_can_enter(demand){return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,e|{e.performed(1).unwrap();*settled=false;*out=Some(ArrayAnchorPlacement{worksheet:&SHEET,row_index:None,child_index:0,coordinates:ArrayAnchorCoordinates{single:self.formula!=97}});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if out.is_some(){*settled=true}Ok(out.is_some())}
}
"""
law=r"""
fn main(){
 for formula in [91,97]{
  let root=element("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],vec![element("v",&[],vec![XmlNode::Text{text:"7".into()}])])])])]);
  let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root)}}]});let read=OriginalWorksheetRead{owner:owner.clone(),live:true};let preview=NumericPreview{part:0,formula};let mut work=DirectReferenceWork::default();let mut answer=None;
  for _ in 0..5000{if work.advance(&read,1,[0;32],&owner,&preview,&mut answer,&mut turn(usize::MAX,false)).unwrap()==DirectReferenceStep::Ready{break}}assert!(answer.is_some());
  for cut in 0..4 {
   let mut capture=None;let mut witness=None;
   if cut>0 {let mut short=turn(0,false);assert!(!singleton::SingletonCapture::receive(&work,&read,1,[0;32],&owner,&preview,&mut capture,&mut short).unwrap());assert_eq!(short.work,0);
    assert!(singleton::SingletonCapture::receive(&work,&read,1,[0;32],&owner,&preview,&mut capture,&mut turn(usize::MAX,false)).unwrap());}
   if cut>1 {let c=capture.as_mut().unwrap();let mut short=turn(0,false);assert!(!c.capture(&work,&read,1,[0;32],&owner,&preview,&mut short).unwrap());assert!(c.capture(&work,&read,1,[0;32],&owner,&preview,&mut turn(usize::MAX,false)).unwrap());assert_eq!(c.status(),if formula==97{singleton::SingletonStatus::Multiple}else{singleton::SingletonStatus::Singleton});}
   if cut>2 {let c=capture.as_mut().unwrap();if formula==97{assert!(c.issue(&work,&read,1,[0;32],&owner,&preview,&mut witness,&mut turn(usize::MAX,false)).is_err())}else{assert!(c.issue(&work,&read,1,[0;32],&owner,&preview,&mut witness,&mut turn(usize::MAX,false)).unwrap());assert!(witness.as_ref().unwrap().matches(&read,1,[0;32],&owner,&preview,&turn(usize::MAX,false)));let stale=OriginalWorksheetRead{owner:owner.clone(),live:false};assert!(!witness.as_ref().unwrap().matches(&stale,1,[0;32],&owner,&preview,&turn(usize::MAX,false)));}}
   assert!(singleton::SingletonCapture::close(&mut capture,&read,&mut turn(usize::MAX,true)).unwrap());assert!(singleton::SingletonDestination::close(&mut witness,&read,&mut turn(usize::MAX,true)).unwrap());
  }
  if formula==91{let mut capture=None;let mut issued=None;assert!(singleton::SingletonCapture::receive(&work,&read,1,[0;32],&owner,&preview,&mut capture,&mut turn(usize::MAX,false)).unwrap());assert!(capture.as_mut().unwrap().capture(&work,&read,1,[0;32],&owner,&preview,&mut turn(usize::MAX,false)).unwrap());let mut denied=turn(usize::MAX,false);denied.deny=true;assert!(capture.as_mut().unwrap().issue(&work,&read,1,[0;32],&owner,&preview,&mut issued,&mut denied).is_err());assert!(issued.is_some());assert!(!issued.as_ref().unwrap().matches(&read,1,[0;32],&owner,&preview,&turn(usize::MAX,false)));assert!(singleton::SingletonCapture::close(&mut capture,&read,&mut turn(usize::MAX,true)).unwrap());assert!(singleton::SingletonDestination::close(&mut issued,&read,&mut turn(usize::MAX,true)).unwrap());}
  let mut refused=None;let mut witness=None;assert!(singleton::SingletonCapture::receive(&work,&read,1,[0;32],&owner,&preview,&mut refused,&mut turn(usize::MAX,false)).unwrap());let mut denied=turn(usize::MAX,false);denied.deny=true;assert!(refused.as_mut().unwrap().capture(&work,&read,1,[0;32],&owner,&preview,&mut denied).is_err());assert_eq!(refused.as_ref().unwrap().status(),singleton::SingletonStatus::Pending);assert!(refused.as_mut().unwrap().issue(&work,&read,1,[0;32],&owner,&preview,&mut witness,&mut turn(usize::MAX,false)).is_err());assert!(singleton::SingletonCapture::close(&mut refused,&read,&mut turn(usize::MAX,true)).unwrap());
  for _ in 0..30{if work.is_empty(){break}work.close_step(&read,&mut turn(usize::MAX,true)).unwrap();}assert!(work.is_empty());
 }
 println!("singleton witness: paid capture, singleton/multiple, stale and cancellation cuts passed");
}
"""
with tempfile.TemporaryDirectory(prefix="singleton-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text("\n".join([head,names,attrs,axis,f'#[path="{cell.resolve()}"] mod worksheet_cells;',shape,pure,worker,evaluator,work,cache,singleton,law]));subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=20)
