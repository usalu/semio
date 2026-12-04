"""🧪 Exercise actual bounded calculation child selection against real name cursors."""
from pathlib import Path
import subprocess, tempfile, shutil
T=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
a=(base/"🧬️schema/📘️workbook-selection/workbook-children.rs").resolve()
retained=base/"🧬️schema/🧬️mutations/🧳️retained-calculation"
b=(base/"🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs").resolve()
s=r'''
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub mod schema { pub mod snapshot {
 #[derive(Clone)] pub struct XmlAttr {pub name:String,pub value:String}
 #[derive(Clone)] pub enum XmlNode { Element {name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>}, Text(String) }
}}
use schema::snapshot::{XmlNode,XmlAttr};
pub const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
pub const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
#[path="VOCAB"] mod vocab;
pub use vocab::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};
#[path="SOURCE"] mod actual;
use actual::{CalculationChildrenCursor,CalculationChildren};
fn e(n:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode { XmlNode::Element{name:n.into(),attrs,children} }
fn a(n:&str,v:&str)->XmlAttr { XmlAttr{name:n.into(),value:v.into()} }
fn run(root:&XmlNode,budget:usize)->Result<CalculationChildren,&'static str> {let mut c=CalculationChildrenCursor::default();for _ in 0..10000 {let (used,r)=c.advance(root,budget)?;assert!(used<=budget);if let Some(r)=r{return Ok(r)}}panic!("cursor did not terminate")}
fn main(){
 for uri in [SML_NS,SML_NS_STRICT] {for budget in [1,2,3,7,128] {
  let root=e("x:workbook",vec![a("xmlns:x",uri)],vec![e("x:sheets",vec![],vec![]),e("x:calcPr",vec![],vec![]),e("x:extLst",vec![],vec![])]);
  assert_eq!(run(&root,budget),Ok(CalculationChildren{existing:Some(1),insertion:2,count:3}));
  let absent=e("workbook",vec![a("xmlns",uri)],vec![e("sheets",vec![],vec![]),e("extLst",vec![],vec![])]);
  assert_eq!(run(&absent,budget),Ok(CalculationChildren{existing:None,insertion:1,count:2}));
  let overridden=e("workbook",vec![a("xmlns",uri)],vec![e("calcPr",vec![a("xmlns","urn:other")],vec![]),e("extLst",vec![],vec![])]);
  assert_eq!(run(&overridden,budget),Ok(CalculationChildren{existing:None,insertion:1,count:2}));
  let duplicate=e("workbook",vec![a("xmlns",uri)],vec![e("calcPr",vec![],vec![]),e("calcPr",vec![],vec![])]);
  assert_eq!(run(&duplicate,budget),Err("duplicate workbook calculation properties"));
 }}
 for uri in [SML_NS,SML_NS_STRICT] {for budget in [1,2,7] {let root=e("x:workbook",vec![a("xmlns:x",uri)],vec![]);let good=e("x:calcPr",vec![],vec![]);let mut c=workbook_children::CalculationAuthoredNameCursor::new(&root,&good,uri).unwrap();let mut ok=false;for _ in 0..1000{let(w,done)=c.advance(&root,&good,budget).unwrap();assert!(w<=budget);if done{ok=true;break}}assert!(ok);let bad=e("x:calcPr",vec![a("xmlns:x","urn:wrong")],vec![]);let mut c=workbook_children::CalculationAuthoredNameCursor::new(&root,&bad,uri).unwrap();let mut denied=false;for _ in 0..1000{if c.advance(&root,&bad,budget).is_err(){denied=true;break}}assert!(denied);}}
 use workbook_children::CalculationCandidate as C;let old=CalculationChildren{existing:Some(1),insertion:2,count:3};let empty=CalculationChildren{existing:None,insertion:1,count:2};assert_eq!(old.candidate(true,None),Ok(C::Compare(1)));assert_eq!(old.candidate(false,None),Ok(C::Remove(1)));assert_eq!(empty.candidate(true,None),Ok(C::Insert(1)));assert_eq!(empty.candidate(false,None),Ok(C::NoChange));assert!(empty.candidate(true,Some(3)).is_err());assert_eq!(old.candidate(true,Some(999)),Ok(C::Compare(1)));
 let bad=e("workbook",vec![a("xmlns","urn:wrong")],vec![]);assert_eq!(run(&bad,2),Err("invalid workbook element"));
 let one=e("workbook",vec![a("xmlns",SML_NS)],vec![]);let two=one.clone();let mut c=CalculationChildrenCursor::default();c.advance(&one,1).unwrap();assert_eq!(c.advance(&two,1),Err("workbook source changed"));
 println!("actual workbook calculation child cursor: dialect, namespace, duplicate and bounded cuts passed");
}
'''.replace("VOCAB",str(b)).replace("SOURCE",str(a))

fixture=Path(__file__).with_name("audit-xlsx-relationship-selection.py").read_text()
prefix=fixture.split('rust=r"""',1)[1].split('#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum OpcTargetMode',1)[0]
s=prefix+s
selection=(retained/"workbook-selection.rs").resolve()
s=s.replace('#[path="'+str(a)+'"] mod actual;', '#[path="'+str(a)+'"] mod workbook_children; #[path="'+str(selection)+'"] mod workbook_selection;').replace('use actual::{','use workbook_children::{')
paid=r'''
fn effect(bytes:usize,units:u64,issuer:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{bytes,units,work:0,issuer,_p:std::marker::PhantomData}}
fn paid(){
 use retained_clone::RetainedCloneRef;use workbook_selection::{StoreCalculationChildren as Owner,CalculationSelectionStep};
 let root=e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])]);let r=RetainedCloneRef{value:&root,id:(1,2,3,4)};let wrong=RetainedCloneRef{value:&root,id:(1,2,3,5)};
 let mut owner=None;Owner::receive(r,&mut owner,&mut effect(0,1,7)).unwrap();assert!(owner.is_none());Owner::receive(r,&mut owner,&mut effect(usize::MAX,1,7)).unwrap();
 assert!(owner.as_mut().unwrap().advance(wrong,2,&mut effect(usize::MAX,3,7)).result.is_err());assert!(owner.as_mut().unwrap().advance(r,2,&mut effect(usize::MAX,3,8)).result.is_err());
 let mut done=false;for _ in 0..1000 {let(q,w)=owner.as_ref().unwrap().next_demand(2);let denied=owner.as_mut().unwrap().advance(r,2,&mut effect(q.copy_bytes.saturating_sub(1),w,7));assert_eq!(denied.work,0);let step=owner.as_mut().unwrap().advance(r,2,&mut effect(q.copy_bytes,w,7));if let CalculationSelectionStep::Ready(_,v)=step.result.unwrap(){assert_eq!(v.existing,Some(0));done=true;break}}assert!(done);
 let node=e("calcPr",vec![],vec![]);let nr=RetainedCloneRef{value:&node,id:(1,3,3,3)};let other=RetainedCloneRef{value:&node,id:(1,3,3,4)};assert!(owner.as_mut().unwrap().receive_authored(r,nr,&mut effect(0,1,7)).result.unwrap().is_none());owner.as_mut().unwrap().receive_authored(r,nr,&mut effect(usize::MAX,1,7)).result.unwrap().unwrap();assert!(owner.as_mut().unwrap().advance_authored(r,other,1,&mut effect(usize::MAX,2,7)).result.is_err());let mut authored_done=false;for _ in 0..1000{let(q,w)=owner.as_ref().unwrap().authored_demand(1);assert!(owner.as_mut().unwrap().advance_authored(r,nr,1,&mut effect(q.copy_bytes,w-1,7)).result.unwrap().is_none());if let Some((_,true))=owner.as_mut().unwrap().advance_authored(r,nr,1,&mut effect(q.copy_bytes,w,7)).result.unwrap(){authored_done=true;break}}assert!(authored_done);
 let(q,w)=Owner::previous_quote().unwrap();assert!(owner.as_ref().unwrap().previous(r,&mut effect(q.copy_bytes,w-1,7)).result.unwrap().is_none());assert!(owner.as_ref().unwrap().previous(wrong,&mut effect(q.copy_bytes,w,7)).result.is_err());let(selected,_)=owner.as_ref().unwrap().previous(r,&mut effect(q.copy_bytes,w,7)).result.unwrap().unwrap();let XmlNode::Element{children,..}=&root else{panic!()};assert!(std::ptr::eq(selected.get(),&children[0]));
 assert!(Owner::retire(&mut owner,&mut effect(usize::MAX,1,8)).result.is_err());assert!(Owner::retire(&mut owner,&mut effect(0,1,7)).result.unwrap().is_none());assert!(Owner::retire(&mut owner,&mut effect(usize::MAX,1,7)).result.unwrap().is_some());assert!(owner.is_none());
 let empty=e("workbook",vec![a("xmlns",SML_NS)],vec![]);let er=RetainedCloneRef{value:&empty,id:(1,9,8,7)};let mut absent=None;Owner::receive(er,&mut absent,&mut effect(usize::MAX,1,7)).unwrap();for _ in 0..100 {let(q,w)=absent.as_ref().unwrap().next_demand(7);let step=absent.as_mut().unwrap().advance(er,7,&mut effect(q.copy_bytes,w,7));if matches!(step.result.unwrap(),CalculationSelectionStep::Ready(..)){break}}let(q,w)=Owner::previous_quote().unwrap();let none=absent.as_ref().unwrap().previous(er,&mut effect(q.copy_bytes,w,7));assert_eq!(none.work,0);assert!(none.result.unwrap().is_none());Owner::retire(&mut absent,&mut effect(usize::MAX,1,7)).result.unwrap();
 for cut in 0..40 {let mut partial=None;Owner::receive(r,&mut partial,&mut effect(usize::MAX,1,7)).unwrap();for _ in 0..1000{let(q,w)=partial.as_ref().unwrap().next_demand(7);let step=partial.as_mut().unwrap().advance(r,7,&mut effect(q.copy_bytes,w,7));if matches!(step.result.unwrap(),CalculationSelectionStep::Ready(..)){break}}partial.as_mut().unwrap().receive_authored(r,nr,&mut effect(usize::MAX,1,7)).result.unwrap().unwrap();for _ in 0..cut{let(q,w)=partial.as_ref().unwrap().authored_demand(1);if w==0{break}partial.as_mut().unwrap().advance_authored(r,nr,1,&mut effect(q.copy_bytes,w,7)).result.unwrap();}assert!(Owner::retire(&mut partial,&mut effect(usize::MAX,1,7)).result.unwrap().is_some());}
 for cut in 0..40 {let mut partial=None;Owner::receive(r,&mut partial,&mut effect(usize::MAX,1,7)).unwrap();for _ in 0..cut {let(q,w)=partial.as_ref().unwrap().next_demand(1);if w==0{break}let idle=partial.as_mut().unwrap().advance(r,1,&mut effect(q.copy_bytes,w-1,7));assert_eq!(idle.work,0);partial.as_mut().unwrap().advance(r,1,&mut effect(q.copy_bytes,w,7)).result.unwrap();}assert!(Owner::retire(&mut partial,&mut effect(usize::MAX,1,7)).result.unwrap().is_some());assert!(partial.is_none());}

}
'''
s=s.replace("fn main(){",paid+"\nfn main(){paid();",1)

with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:
 p=Path(d)/"main.rs"; out=Path(d)/"law";p.write_text(s)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(p),"-o",str(out)],check=True)
 subprocess.run([str(out)],check=True)
