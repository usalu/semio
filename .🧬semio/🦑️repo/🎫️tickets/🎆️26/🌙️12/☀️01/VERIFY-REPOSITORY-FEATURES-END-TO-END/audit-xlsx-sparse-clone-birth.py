"""🧪 Exercise actual worksheet and XML clone birth on a shaped original source."""
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
physical=runpy.run_path(str(ticket / "audit-xlsx-sparse-swap.py"))
parts=runpy.run_path(str(ticket/'audit-xml-retained-children-clone.py'))
header=parts['header']
header=header.replace('pub fn get(self)',"pub fn source_identity(self)->u64{self.identity.0}pub fn try_project<U,E,F>(self,d:usize,f:F)->Result<RetainedCloneRef<'a,U>,E> where F:for<'s>FnOnce(&'s T)->Result<&'s U,E>{let value=f(self.value)?;Ok(RetainedCloneRef{value,identity:(self.identity.0,self.identity.2,value as *const U as usize,d)})}pub fn get(self)")
header=header.replace('pub fn output_ready(&self)->bool{false}','pub fn output_ready(&self)->bool{crate::READY.load(std::sync::atomic::Ordering::SeqCst)}')
header=header.replace('pub struct OriginalEffectAuthority<P>{pub p:PhantomData<P>}','pub struct OriginalEffectAuthority<P>{pub p:PhantomData<P>,pub producer:Option<P>} impl<P> OriginalEffectAuthority<P>{pub fn new(producer:P)->Self{Self{p:PhantomData,producer:Some(producer)}}}')
needle="pub fn advance_into<'r>(&mut self,_:RetainedCloneRef<'_,T>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Err(ValueError)}"
assert header.count(needle)==1
header=header.replace(needle,needle.replace('{Err(ValueError)}','{crate::ADV.fetch_add(1,std::sync::atomic::Ordering::SeqCst);Err(ValueError)}'))
needle='{self.advance_into(s,b,w,e,r)}'
assert header.count(needle)==1
header=header.replace(needle,'{crate::REC.fetch_add(1,std::sync::atomic::Ordering::SeqCst);let _=(s,b,w,e,r);Err(ValueError)}')
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧩️sparse-apply').resolve()
xml=next(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml').rglob('retained-children-clone.rs')).resolve()
law=r"""
extern crate self as semio_s_artifact_stdio_xlsx_base_model;extern crate self as semio_s_artifact_stdio_xml;
pub mod schema {pub mod snapshot {pub use crate::XmlNode;}}
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_edit;extern crate self as semio_os_kernel;pub struct RetainedFlight{pub idle:bool}impl RetainedFlight{pub fn idle(&self)->bool{self.idle}}static READY:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static ADV:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);static REC:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
pub struct Document{root:Option<XmlNode>}pub struct Part{document:Document}pub struct XlsxSnapshot{xml_parts:Vec<Part>}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
 pub mod snapshot{pub use crate::XlsxSnapshot;} pub mod vocabulary{pub mod revision{pub use crate::XmlNode;}}
 pub mod diff{pub mod retained_parts{pub use crate::xml_clone::{RetainedXmlCaptureProducer,RetainedXmlChildrenClone};
 pub struct RetainedXmlChildrenSource;impl RetainedXmlChildrenSource{
 pub fn birth_demand()->crate::RetirementDemand{crate::RetirementDemand{copy_bytes:8,depth:1}}
 pub fn receive(_:crate::retained_clone::RetainedCloneRef<'_,crate::XmlNode>,_:&mut Option<Self>,_:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<crate::RetainedCloneProgress>>{unreachable!()}
 }}}
}}}}}
#[path="XML"] mod xml_clone;
#[path="SWAP"] mod sparse_swap;
STORAGE
#[path="PREFLIGHT"] mod sparse_preflight;
fn node(children:Vec<XmlNode>)->XmlNode{XmlNode::Element{children}}
fn main(){use retained_clone::*;use sparse_swap::{WorksheetChildrenTarget as Target,project_worksheet_parent,worksheet_parent_demand};
 let snapshot=XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(node(vec![node(vec![node(vec![XmlNode::Text])])]))}}]};let original=RetainedCloneRef{value:&snapshot,identity:(7,0,&snapshot as *const _ as usize,0)};let target=Target::Row{part:0,sheet_data:0,row:0};let parent=project_worksheet_parent(original,target,&mut effect(worksheet_parent_demand().copy_bytes,11)).result.unwrap().unwrap();let XmlNode::Element{children}=parent.get()else{panic!()};let id=(7,parent.identity.2,children as *const _ as usize,0);let mut alias=Some(RetainedOwnedProjectionAdmission{value:Some(children as *const _),id});let mut owner=None;let demand=sparse_preflight::children_clone_demand().unwrap();let work=sparse_preflight::children_clone_work_demand().unwrap();
 let mut e=effect(demand.copy_bytes-1,work);assert!(sparse_preflight::receive_children_clone(original,target,&mut alias,&mut owner,&mut e).result.unwrap().is_none());assert_eq!(e.work,0);assert!(alias.is_some());
 let mut e=effect(demand.copy_bytes,work-1);assert!(sparse_preflight::receive_children_clone(original,target,&mut alias,&mut owner,&mut e).result.unwrap().is_none());assert_eq!(e.work,0);assert!(alias.is_some());
 let wrong=RetainedCloneRef{value:&snapshot,identity:(8,0,&snapshot as *const _ as usize,0)};let mut e=effect(demand.copy_bytes,work);assert!(sparse_preflight::receive_children_clone(wrong,target,&mut alias,&mut owner,&mut e).result.is_err());assert!(owner.is_none()&&alias.is_some());assert_eq!(e.work,12);
 let mut e=effect(demand.copy_bytes,work);assert!(sparse_preflight::receive_children_clone(original,target,&mut alias,&mut owner,&mut e).result.unwrap().is_some());assert_eq!(e.work,work as u128);assert!(alias.is_none());
 let native=owner.as_mut().unwrap();assert!(native.matches_original(parent,&effect(demand.copy_bytes,1)).unwrap());native.source_retirement().unwrap().value=None;assert!(native.terminal_is_empty());assert!(xml_clone::RetainedXmlChildrenClone::release(&mut owner,&mut effect(demand.copy_bytes,1)).result.unwrap().is_some());
 let mut alias=Some(RetainedOwnedProjectionAdmission{value:Some(children as *const _),id});let mut stage=sparse_preflight::WorksheetChildrenCloneStage::default();assert!(stage.receive(original,target,&mut alias,&mut effect(demand.copy_bytes,work)).result.unwrap().is_some());assert!(stage.selection(128,8).is_err());assert!(stage.advance_into(128,8,&mut effect(demand.copy_bytes,8),OriginalEffectReply::new(),false).is_err());assert!(stage.advance_into(128,8,&mut effect(demand.copy_bytes,8),OriginalEffectReply::new(),true).is_err());assert_eq!(ADV.load(std::sync::atomic::Ordering::SeqCst),1);assert_eq!(REC.load(std::sync::atomic::Ordering::SeqCst),1);let quote=sparse_preflight::WorksheetChildrenCloneStage::capture_authority_demand().unwrap();let mut authority=None;let mut e=effect(quote.copy_bytes,13);assert!(stage.capture_authority(original,target,&RetainedFlight{idle:false},&mut authority,&mut e).result.is_err());assert!(stage.native_mut().is_some());let mut e=effect(quote.copy_bytes-1,13);assert!(stage.capture_authority(original,target,&RetainedFlight{idle:true},&mut authority,&mut e).result.unwrap().is_none());assert_eq!(e.work,0);let mut e=effect(quote.copy_bytes,13);assert!(stage.capture_authority(original,target,&RetainedFlight{idle:true},&mut authority,&mut e).result.is_err());assert_eq!(e.work,12);READY.store(true,std::sync::atomic::Ordering::SeqCst);let mut e=effect(quote.copy_bytes,13);assert!(stage.capture_authority(original,target,&RetainedFlight{idle:true},&mut authority,&mut e).result.unwrap().is_some());assert_eq!(e.work,13);assert!(stage.native_mut().is_none());let mut producer=authority.as_mut().unwrap().producer.take();drop(authority);let mut native=None;assert!(xml_clone::RetainedXmlCaptureProducer::handback(&mut producer,parent,&mut native,&mut effect(usize::MAX,2)).result.unwrap().is_some());native.as_mut().unwrap().source_retirement().unwrap().value=None;assert!(xml_clone::RetainedXmlChildrenClone::release(&mut native,&mut effect(usize::MAX,1)).result.unwrap().is_some());assert!(stage.release(&mut effect(demand.copy_bytes,1)).result.unwrap().is_none());
 println!("actual XML clone birth retains the worksheet child alias; denial and wrong source preserve custody");
}
""".replace('XML',str(xml)).replace('SWAP',str(physical['source'])).replace('STORAGE',physical['projection']).replace('PREFLIGHT',str(root/'sparse-preflight.rs'))
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);source=d/'law.rs';source.write_text(header+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(source),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
