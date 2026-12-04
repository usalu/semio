"""🧪 Exercise actual issued worksheet-parent and XML child-source composition."""
import ast
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
physical=runpy.run_path(str(ticket / "audit-xlsx-sparse-swap.py"))
tree=ast.parse((ticket/'audit-xlsx-retained-part-index.py').read_text())
raw=next(n.value for n in ast.walk(tree) if isinstance(n,ast.Constant) and isinstance(n.value,str) and n.value.startswith('\n#![allow(dead_code'))
header=raw.split('#[path = "PROJECTION"] mod live;',1)[0]
header=header.replace("pub struct XmlDocument{pub name:&'static str}", 'pub use crate::XmlNode;pub struct XmlDocument{pub root:Option<crate::XmlNode>}')
header=header.replace(' use super::*;\n #[derive(Clone,Copy,PartialEq,Eq)]',' use super::*;\n pub struct RetainedCloneSelection; pub struct OriginalEffectAuthority<P>(P);impl<P> OriginalEffectAuthority<P>{pub fn new(p:P)->Self{Self(p)}}\n #[derive(Clone,Copy,PartialEq,Eq)]')
header=header.replace('  pub fn binding_demand(self,', "  pub fn source_identity(self)->u64{self.id.0}\n  pub fn try_project<U,E,F>(self,index:usize,f:F)->Result<RetainedCloneRef<'a,U>,E> where F:for<'s>FnOnce(&'s T)->Result<&'s U,E>{let v=f(self.v)?;Ok(RetainedCloneRef{v,id:(self.id.0,self.id.2,v as *const U as usize,index)})}\n  pub fn binding_demand(self,")
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧩️sparse-apply').resolve()
xml=next(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml').rglob('retained-children-source.rs')).resolve()
law=r"""
extern crate self as semio_s_artifact_stdio_xlsx_base_model;extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_edit;extern crate self as semio_os_kernel;pub struct RetainedFlight;impl RetainedFlight{pub fn idle(&self)->bool{true}}
pub struct OriginalRetirementFailure;
pub enum XmlNode{Element{children:Vec<XmlNode>},Text}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
 pub mod snapshot{pub use crate::XlsxSnapshot;} pub mod vocabulary{pub mod revision{pub use crate::XmlNode;}}
 pub mod diff{pub mod retained_parts{pub use crate::xml_source::RetainedXmlChildrenSource;pub struct RetainedXmlCaptureProducer;impl RetainedXmlCaptureProducer{pub fn new(_:RetainedXmlChildrenClone)->Self{Self}}pub struct RetainedXmlChildrenClone;impl RetainedXmlChildrenClone{
 pub fn birth_demand()->crate::RetirementDemand{crate::RetirementDemand{copy_bytes:8,depth:1}}
 pub fn birth_work()->Result<u64,crate::ValueError>{Ok(2)}
 pub fn clone_ready(&self)->bool{true}pub fn matches_original(&self,_:crate::retained_clone::RetainedCloneRef<'_,crate::XmlNode>,_:&crate::RetainedAllocationEffect<'_>)->Result<bool,crate::ValueError>{Ok(true)}
 pub fn selection(&self,_:usize,_:u64)->Result<crate::retained_clone::RetainedCloneSelection,crate::ValueError>{Err(crate::ValueError)}
 pub fn advance_into<'r>(&mut self,_:usize,_:u64,_:&mut crate::RetainedAllocationEffect<'_>,_:crate::retained_clone::OriginalEffectReply<'r,crate::RetainedCloneStep,crate::OriginalRetirementFailure>,_:bool)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,crate::RetainedCloneStep,crate::OriginalRetirementFailure>,crate::ValueError>{Err(crate::ValueError)}
 pub fn release(_:&mut Option<Self>,_:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<crate::RetainedCloneProgress>>{unreachable!()}
 pub fn receive(_:crate::retained_clone::RetainedCloneRef<'_,crate::XmlNode>,source:&mut Option<crate::retained_clone::RetainedOwnedProjectionAdmission<Vec<crate::XmlNode>>>,out:&mut Option<Self>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<crate::RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !effect.performed(2)?{return Ok(None)}source.take();*out=Some(Self);Ok(Some(crate::RetainedCloneProgress{copied_items:1,copied_bytes:8}))})();crate::RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}}}
}}}}}
#[path="XML"] mod xml_source;
#[path="SWAP"] mod sparse_swap;
STORAGE
#[path="PREFLIGHT"] mod sparse_preflight;
fn effect(copy:usize,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{copy,work,done:0,issued:1,p:PhantomData}}
fn main(){use retained_clone::*;use sparse_swap::{WorksheetChildrenTarget as Target,project_worksheet_parent,worksheet_parent_demand};
 let row=XmlNode::Element{children:vec![XmlNode::Text,XmlNode::Text]};let sheet=XmlNode::Element{children:vec![row]};let root=XmlNode::Element{children:vec![sheet]};
 let snapshot=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{document:schema::snapshot::XmlDocument{root:Some(root)}}]};let original=RetainedCloneRef{v:&snapshot,id:(7,0,&snapshot as *const _ as usize,0)};let target=Target::Row{part:0,sheet_data:0,row:0};let quote=sparse_preflight::children_source_demand().unwrap().copy_bytes;let work=sparse_preflight::children_source_work_demand();let mut owner=None;
 let mut e=effect(quote-1,work);assert!(sparse_preflight::receive_children_source(original,target,&mut owner,&mut e).result.unwrap().is_none());assert_eq!(e.done,0);let mut e=effect(quote,work-1);assert!(sparse_preflight::receive_children_source(original,target,&mut owner,&mut e).result.unwrap().is_none());assert_eq!(e.done,0);
 let mut e=effect(quote,work);assert!(sparse_preflight::receive_children_source(original,target,&mut owner,&mut e).result.unwrap().is_some());assert_eq!(e.done,work as u128);
 let parent=project_worksheet_parent(original,target,&mut effect(worksheet_parent_demand().copy_bytes,11)).result.unwrap().unwrap();let owner_ref=owner.as_ref().unwrap();let mut output=RetainedOwnedProjectionAdmission{value:None};let demand=owner_ref.demand(parent,&output).unwrap();let units=owner_ref.work_demand(parent,&output).unwrap();let mut reply=None;
 let mut e=effect(demand.copy_bytes,units);drop(owner_ref.admit_into(parent,&mut output,&mut e,OriginalEffectReply{slot:&mut reply}).unwrap());assert!(matches!(reply.take(),Some(Ok(RetainedCloneStep::Complete(_)))));let XmlNode::Element{children}=parent.get() else{panic!()};assert!(std::ptr::eq(unsafe{output.value.unwrap().as_ref()},children));
 let mut e=effect(xml_source::RetainedXmlChildrenSource::birth_demand().copy_bytes,2);e.issued=2;assert!(xml_source::RetainedXmlChildrenSource::retire(&mut owner,&mut e).result.is_err());assert!(owner.is_some());output.value=None;assert!(xml_source::RetainedXmlChildrenSource::retire(&mut owner,&mut effect(quote,2)).result.unwrap().is_some());assert!(owner.is_none());
 let mut bad=None;let mut e=effect(quote,work);assert!(sparse_preflight::receive_children_source(original,Target::Row{part:0,sheet_data:0,row:4},&mut bad,&mut e).result.is_err());assert_eq!(e.done,3);assert!(bad.is_none());
 println!("worksheet preflight projected the original XML child alias; denial, foreign issuer, invalid target and witness close passed");
}
""".replace('XML',str(xml)).replace('SWAP',str(physical['source'])).replace('STORAGE',physical['projection']).replace('PREFLIGHT',str(root/'sparse-preflight.rs'))
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);source=d/'law.rs';source.write_text(header+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(source),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
