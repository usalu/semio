"""🧪 Compose the live retained removal and XLSX swap in one shaped transaction."""
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
physical=runpy.run_path(str(ticket / "audit-xlsx-sparse-swap.py"))
parts=runpy.run_path(str(ticket/'audit-xml-clone-removal.py'))
header=parts['header']
header=header.replace('#[derive(PartialEq,Eq)]pub enum OriginalConstructionAcceptStatus','#[derive(Clone,Copy,PartialEq,Eq)]pub enum OriginalConstructionAcceptStatus')

header=header.replace('issuer:u8,p:PhantomData', 'issuer:u8,stamp:u8,p:PhantomData').replace('done:0,issuer,p:PhantomData', 'done:0,issuer,stamp:1,p:PhantomData')
header=header.replace('Some(retained_clone::OriginalConstructionActionIdentity(1))','Some(retained_clone::OriginalConstructionActionIdentity(self.stamp))')
header=header.replace('->retained_clone::WorkIdentity{retained_clone::WorkIdentity}', '->retained_clone::WorkIdentity{retained_clone::WorkIdentity(self.stamp)}')
header=header.replace('pub struct WorkIdentity;','pub struct WorkIdentity(pub u8);').replace('OriginalWorkActionIdentity{OriginalWorkActionIdentity(1)}','OriginalWorkActionIdentity{OriginalWorkActionIdentity(self.0)}')

proof_source=Path('🧰️framework/🔨️modules/🌱️value/🛬️decode/📬️outcome/🛬️receiving/📦️effect/🦀️.rs').read_text()
proof_source=proof_source.split('/// 🛂️ Borrows',1)[1].split('/// 🧳️ Keeps',1)[0]
proof_source='/// 🛂️ Borrows'+proof_source
support=parts['law'].split('fn main(){',1)[0]
editor=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧩️sparse-apply').resolve()
law=r'''
extern crate self as semio_framework_value_control_contract;
pub use retained_clone::{OriginalConstructionAcceptStatus, OriginalConstructionActionIdentity, OriginalConstructionCompletion, OriginalConstructionLoan, OriginalWorkActionIdentity, OriginalWorkActionProof, OriginalWorkBindingIdentity, OriginalWorkBorrow};
#[derive(Clone,Copy,PartialEq,Eq)]pub enum OriginalConstructionPhase{Settled}
pub struct OriginalConstructionAction;
impl OriginalConstructionAction {
 pub fn phase(&self)->OriginalConstructionPhase{OriginalConstructionPhase::Settled}
 pub fn recorded_accept_status(&self)->Option<OriginalConstructionAcceptStatus>{None}
 pub fn identity(&self)->OriginalConstructionActionIdentity{OriginalConstructionActionIdentity(0)}
 pub fn work_binding(&self)->OriginalWorkBindingIdentity{OriginalWorkBindingIdentity}
}
impl OriginalConstructionLoan<'_>{pub fn validates_action(&self,_:&OriginalConstructionAction)->Result<bool,ValueError>{Ok(false)}}
pub mod native_decoding{
 use semio_framework_value_control_contract as control;
 use crate::ValueError;
 PROOF_SOURCE
}
extern crate self as semio_s_artifact_stdio_xlsx_base_model;extern crate self as semio_s_artifact_stdio_xml;
pub mod schema {pub mod snapshot {pub use crate::XmlNode;}}
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_edit;extern crate self as semio_plugin;
pub mod retained_command{pub mod __job{pub struct StepContext<'a>{pub retiring:bool,pub p:std::marker::PhantomData<&'a()>}impl StepContext<'_>{pub fn original_retirement_active(&self)->bool{self.retiring}}}}
pub struct Document{root:Option<XmlNode>}pub struct Part{document:Document}pub struct XlsxSnapshot{xml_parts:Vec<Part>}
pub struct OriginalWorksheetRead{snapshot:*const XlsxSnapshot,current:*const std::cell::Cell<bool>}impl OriginalWorksheetRead{fn lease(&self)->Option<(usize,u16,u64)>{Some((4,2,1))}fn current(&self)->bool{unsafe{(&*self.current).get()}}fn snapshot(&self)->&XlsxSnapshot{unsafe{&*self.snapshot}}fn scratch_issuer(&self,cx:&retained_command::__job::StepContext<'_>)->Result<(),ValueError>{if self.current()||cx.retiring{Ok(())}else{Err(ValueError)}}}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
 pub mod snapshot{pub use crate::XlsxSnapshot;}pub mod vocabulary{pub mod revision{pub use crate::XmlNode;}}
 pub mod diff{pub mod retained_parts{pub use crate::retained_splice::RetainedXmlChildRemoval;pub use crate::retained_children_clone::RetainedXmlChildrenClone;pub use crate::composition::RetainedXmlCloneRemoval;}}
}}}}}
impl<'a,T> retained_clone::RetainedCloneRef<'a,T>{pub fn source_identity(self)->u64{self.id.0}pub fn try_project<U,E,F>(self,d:usize,f:F)->Result<retained_clone::RetainedCloneRef<'a,U>,E> where F:for<'s> FnOnce(&'s T)->Result<&'s U,E>{let v=f(self.v)?;Ok(retained_clone::RetainedCloneRef{v,id:(self.id.0,self.id.2,v as *const U as usize,d)})}}
#[path="SWAP"] mod sparse_swap;
#[path="TRANSACTION"] mod swap_transaction;
STORAGE
#[path="UNDO"] mod sparse_undo;
fn element(children:Vec<XmlNode>)->XmlNode{XmlNode::Element{children}}
fn workbook()->XlsxSnapshot{XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(element(vec![element(vec![element(vec![text("a"),text("b"),text("c")])])]))}}]}}
fn row(s:&XlsxSnapshot)->&XmlNode{let XmlNode::Element{children}=s.xml_parts[0].document.root.as_ref().unwrap()else{panic!()};let XmlNode::Element{children}=&children[0]else{panic!()};&children[0]}
fn main(){use retained_clone::*;use retained_children_clone::RetainedXmlChildrenClone;use composition::RetainedXmlCloneRemoval as C;use sparse_undo::WorksheetSparseUndo as U;
 let original=workbook();let orig=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};let target=sparse_swap::WorksheetChildrenTarget::Row{part:0,sheet_data:0,row:0};let parent=sparse_swap::project_worksheet_parent(orig,target,&mut effect(sparse_swap::worksheet_parent_demand().copy_bytes,11,1)).result.unwrap().unwrap();
 let loan=OriginalConstructionLoan{p:PhantomData};let work=OriginalWorkBorrow{p:PhantomData};let proof=OriginalWorkActionProof{finished:true,id:1};let accepted=OriginalConstructionCompletion{accepted:true,id:1};let refused=OriginalConstructionCompletion{accepted:false,id:1};let normal=retained_command::__job::StepContext{retiring:false,p:PhantomData};let retiring=retained_command::__job::StepContext{retiring:true,p:PhantomData};
 use swap_transaction::WorksheetSwapTransaction as T;
 for completion in [&accepted,&refused] {
  let mut post=Box::new(workbook());let mut staged=Some(vec![text("a"),text("new"),text("b"),text("c")]);let mut owner=None;let mut held=None;
  T::receive(orig,parent,&mut *post,target,&mut staged,&mut owner,&mut effect(T::birth_demand().copy_bytes,3,1)).result.unwrap().unwrap();
  let current=owner.as_mut().unwrap();assert!(current.post_demand().is_none()&&!current.is_accepted());let (d,n)=current.application_demand(true);let mut short=effect(d.copy_bytes,n-1,1);
  assert!(current.set_applied(true,orig,parent,&mut *post,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);
  current.set_applied(true,orig,parent,&mut *post,&mut effect(d.copy_bytes,n,1)).result.unwrap().unwrap();
  assert!(current.post_pending());assert!(current.post_demand().is_some()&&!current.is_accepted());
  assert!(current.set_applied(false,orig,parent,&mut *post,&mut effect(d.copy_bytes,n,1)).result.unwrap().is_none());
  assert!(T::handback(&mut owner,orig,parent,&mut *post,&mut held,&mut effect(T::handback_demand().copy_bytes,3,1)).result.is_err());
  let current=owner.as_mut().unwrap();let foreign=OriginalWorkActionProof{finished:true,id:2};
  use native_decoding::OriginalConstructionPublishedProof as Receipt;
  let unfinished=OriginalWorkActionProof{finished:false,id:1};
  assert!(Receipt::authenticate(&loan,completion,&work,&unfinished).unwrap().is_none());
  let authenticated=Receipt::authenticate(&loan,completion,&work,&proof).unwrap().unwrap();
  let foreign=Receipt::authenticate(&loan,completion,&work,&foreign).unwrap().unwrap();
  let unrelated=OriginalConstructionCompletion{accepted:completion.accepted,id:2};
  let unrelated=Receipt::authenticate(&loan,&unrelated,&work,&proof).unwrap().unwrap();
  assert!(current.settle(orig,parent,&mut *post,unrelated.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.is_err());
  assert!(current.settle(orig,parent,&mut *post,foreign.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.is_err());
  let mut short=effect(T::settle_demand().copy_bytes,1,1);
  assert!(current.settle(orig,parent,&mut *post,authenticated.post(),&mut short).result.unwrap().is_none());assert_eq!(short.done,0);
  assert!(current.settle(orig,parent,&mut *post,authenticated.post(),&mut effect(T::settle_demand().copy_bytes,2,2)).result.is_err());
  current.settle(orig,parent,&mut *post,authenticated.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.unwrap().unwrap();
  assert!(!current.post_pending());
  let replay=current.recover_post(orig,parent,&mut *post,authenticated.post(),&mut effect(T::settle_demand().copy_bytes,0,1));
  assert_eq!(replay.work,0);
  assert_eq!(replay.result.unwrap().unwrap().copied_bytes,T::settle_demand().copy_bytes);
  assert!(current.recover_post(orig,parent,&mut *post,foreign.post(),&mut effect(T::settle_demand().copy_bytes,0,1)).result.is_err());
  assert!(current.recover_post(orig,parent,&mut *post,authenticated.post(),&mut effect(T::settle_demand().copy_bytes,0,2)).result.is_err());assert!(current.post_demand().is_none());assert_eq!(current.is_accepted(),completion.accepted);
  if !completion.accepted {
   assert!(T::handback(&mut owner,orig,parent,&mut *post,&mut held,&mut effect(T::handback_demand().copy_bytes,3,1)).result.is_err());
   let current=owner.as_mut().unwrap();let(d,n)=current.application_demand(false);
   let mut rollback_effect=effect(d.copy_bytes,n,1);rollback_effect.stamp=3;
   current.set_applied(false,orig,parent,&mut *post,&mut rollback_effect).result.unwrap().unwrap();
   assert!(current.settle(orig,parent,&mut *post,authenticated.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.is_err());
   assert!(current.recover_post(orig,parent,&mut *post,authenticated.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.is_err());
   let rollback_post=OriginalConstructionCompletion{accepted:false,id:3};let rollback_work=OriginalWorkActionProof{finished:true,id:3};
   let rollback_proof=Receipt::authenticate(&loan,&rollback_post,&work,&rollback_work).unwrap().unwrap();
   current.settle(orig,parent,&mut *post,rollback_proof.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.unwrap().unwrap();
  }
  T::handback(&mut owner,orig,parent,&mut *post,&mut held,&mut effect(T::handback_demand().copy_bytes,3,1)).result.unwrap().unwrap();
  let XmlNode::Element{children}=row(&post)else{panic!()};let before=["a","b","c"];let after=["a","new","b","c"];
  assert_eq!(labels(children),if completion.accepted{&after[..]}else{&before[..]});
  assert_eq!(labels(&held.unwrap()),if completion.accepted{&before[..]}else{&after[..]});
 }
 for applied in [false,true] {
  let mut post=Box::new(workbook());let mut staged=Some(vec![text("a"),text("new"),text("b"),text("c")]);let mut owner=None;let mut held=None;
  T::receive(orig,parent,&mut *post,target,&mut staged,&mut owner,&mut effect(T::birth_demand().copy_bytes,3,1)).result.unwrap().unwrap();
  let width=T::handback_demand().copy_bytes;
  if applied {
   let current=owner.as_mut().unwrap();let(d,n)=current.application_demand(true);
   current.set_applied(true,orig,parent,&mut *post,&mut effect(d.copy_bytes,n,1)).result.unwrap().unwrap();
   assert!(T::handback_for_close(&mut owner,&mut held,&mut effect(width,3,1)).result.is_err());
   let refusal=native_decoding::OriginalConstructionPublishedProof::authenticate(&loan,&refused,&work,&proof).unwrap().unwrap();
   owner.as_mut().unwrap().settle(orig,parent,&mut *post,refusal.post(),&mut effect(T::settle_demand().copy_bytes,2,1)).result.unwrap().unwrap();
  }
  let mut short=effect(width-1,3,1);
  assert!(T::handback_for_close(&mut owner,&mut held,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);
  assert!(T::handback_for_close(&mut owner,&mut held,&mut effect(width,3,2)).result.is_err());assert!(owner.is_some()&&held.is_none());
  T::handback_for_close(&mut owner,&mut held,&mut effect(width,3,1)).result.unwrap().unwrap();
  assert!(owner.is_none());
  let XmlNode::Element{children}=row(&post)else{panic!()};let before=["a","b","c"];let after=["a","new","b","c"];
  assert_eq!(labels(children),if applied{&after[..]}else{&before[..]});
  assert_eq!(labels(&held.unwrap()),if applied{&before[..]}else{&after[..]});
 }
 let mut ready_checks=0;let mut removed_checks=0;for cut in 0..10{for failure in [false,true]{if cut==9&&failure{continue}let mut vec=Vec::with_capacity(8);vec.extend([text("a"),text("b"),text("c")]);let mut clone=Some(RetainedXmlChildrenClone{id:parent.id,output:Some(vec)});let mut slot=Some(Box::new(None));let mut comp=None;
  let d=sparse_undo::removal_birth_demand().unwrap();let n=sparse_undo::removal_birth_work();let mut denied=effect(d.copy_bytes-1,n,1);assert!(sparse_undo::receive_removal(orig,target,&mut clone,&mut slot,&mut comp,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);assert!(clone.is_some()&&slot.is_some());let wrong=RetainedCloneRef{v:&original,id:(9,0,&original as *const _ as usize,0)};let mut foreign=effect(d.copy_bytes,n,1);assert!(sparse_undo::receive_removal(wrong,target,&mut clone,&mut slot,&mut comp,&mut foreign).result.is_err());assert!(clone.is_some()&&slot.is_some());let mut paid=effect(d.copy_bytes,n,1);assert!(sparse_undo::receive_removal(orig,target,&mut clone,&mut slot,&mut comp,&mut paid).result.unwrap().is_some());assert_eq!(paid.done,n as u128);comp.as_mut().unwrap().seat(parent,&mut effect(C::seat_demand().copy_bytes,3,1)).result.unwrap();
  let live=std::cell::Cell::new(true);let mut read=Some(OriginalWorksheetRead{snapshot:&original,current:&live});let mut post=Some(Box::new(workbook()));let target=sparse_swap::WorksheetChildrenTarget::Row{part:0,sheet_data:0,row:0};let mut owner=None;
  U::receive(orig,parent,target,1,&mut read,&mut post,&mut comp,&mut owner,&normal,&mut effect(U::birth_demand().copy_bytes,2,1)).result.unwrap();
  for _ in 0..cut{if owner.as_ref().unwrap().committed(&normal,&loan,&accepted,&work,&proof).unwrap(){break}let(d,n)=owner.as_ref().unwrap().demand().unwrap();owner.as_mut().unwrap().advance(orig,parent,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&normal,&mut effect(d.copy_bytes,n,1)).result.unwrap();let current=owner.as_ref().unwrap();let mut check=effect(0,U::removal_ready_work(),1);if current.removal_ready(orig,parent,&loan,&accepted,&work,&proof,&normal,&mut check).result.unwrap()==Some(true){ready_checks+=1;assert_eq!(check.done,3);let mut short=effect(0,2,1);assert!(current.removal_ready(orig,parent,&loan,&accepted,&work,&proof,&normal,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut rejected=effect(0,3,1);assert_eq!(current.removal_ready(orig,parent,&loan,&refused,&work,&proof,&normal,&mut rejected).result.unwrap(),Some(false));assert_eq!(rejected.done,2);let pending=OriginalWorkActionProof{finished:false,id:1};assert!(current.removal_ready(orig,parent,&loan,&accepted,&work,&pending,&normal,&mut effect(0,3,1)).result.is_err());let other=OriginalWorkActionProof{finished:true,id:2};assert!(current.removal_ready(orig,parent,&loan,&accepted,&work,&other,&normal,&mut effect(0,3,1)).result.is_err());live.set(false);assert!(current.removal_ready(orig,parent,&loan,&accepted,&work,&proof,&normal,&mut effect(0,3,1)).result.is_err());live.set(true);}let mut check=effect(0,U::removal_ready_work(),1);if current.removed_ready(orig,parent,&loan,&accepted,&work,&proof,&normal,&mut check).result.unwrap()==Some(true){removed_checks+=1;assert_eq!(check.done,3);let mut short=effect(0,2,1);assert!(current.removed_ready(orig,parent,&loan,&accepted,&work,&proof,&normal,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut denied=effect(0,3,1);assert_eq!(current.removed_ready(orig,parent,&loan,&refused,&work,&proof,&normal,&mut denied).result.unwrap(),Some(false));assert_eq!(denied.done,2);let wrong=OriginalWorkActionProof{finished:true,id:2};assert!(current.removed_ready(orig,parent,&loan,&accepted,&work,&wrong,&normal,&mut effect(0,3,1)).result.is_err());live.set(false);assert!(current.removed_ready(orig,parent,&loan,&accepted,&work,&proof,&normal,&mut effect(0,3,1)).result.is_err());live.set(true);}}
  let committed=owner.as_ref().unwrap().committed(&normal,&loan,&accepted,&work,&proof).unwrap();
  if cut==9{assert!(committed);assert!(!owner.as_ref().unwrap().committed(&normal,&loan,&refused,&work,&proof).unwrap());}
  else{if failure{if !committed{let(d,n)=owner.as_ref().unwrap().demand().unwrap();assert!(owner.as_mut().unwrap().advance(orig,parent,&loan,&refused,&work,&proof,&loan,&accepted,&work,&proof,&normal,&mut effect(d.copy_bytes,n,1)).result.is_err());live.set(false);assert!(owner.as_mut().unwrap().advance(orig,parent,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&normal,&mut effect(d.copy_bytes,n,1)).result.is_err());}else{live.set(false)}}let mut receipt=if failure{&refused}else{&accepted};for _ in 0..20{let(d,n)=owner.as_ref().unwrap().cancel_demand().unwrap();if n==0{break}owner.as_mut().unwrap().cancel(orig,parent,&loan,receipt,&work,&proof,&retiring,&mut effect(d.copy_bytes,n,1)).result.unwrap();receipt=&accepted;}}
  let mut out=None;let context=if cut==9{&normal}else{&retiring};U::handback(&mut owner,orig,parent,&loan,&accepted,&work,&proof,&mut out,context,&mut effect(U::handback_demand().copy_bytes,2,1)).result.unwrap();assert!(owner.is_none());let mut out=out.unwrap();assert_eq!(out.committed,cut==9);let XmlNode::Element{children}=row(out.post.as_ref().unwrap())else{panic!()};assert_eq!(labels(children),if out.committed{vec!["a","c"]}else{vec!["a","b","c"]});
  if let Some(mut pending)=out.removal.take(){let mut c=None;let mut s=None;C::handback(&mut Some(pending),parent,&mut c,&mut s,&mut effect(C::handback_demand().copy_bytes,2,1)).result.unwrap();}
  if out.swap.is_some(){let mut held=None;sparse_swap::WorksheetChildrenSwap::handback(&mut out.swap,orig,parent,out.post.as_mut().unwrap().as_mut(),&mut held,&mut effect(sparse_swap::WorksheetChildrenSwap::handback_demand().copy_bytes,2,1)).result.unwrap();}
  out.read.take();out.post.take();out.clone.take();out.slot.take();out.removed.take();out.swap.take();
 }}
 assert!(ready_checks>0&&removed_checks>0);println!("live XLSX undo facade composed real clone-removal and worksheet swap with cancellation at every tested phase");
}
'''.replace('SWAP',str(physical['source'])).replace('STORAGE',physical['projection']).replace('UNDO',str(editor/'sparse-undo.rs')).replace('TRANSACTION',str(physical['source'].with_name('swap-transaction.rs'))).replace('PROOF_SOURCE',proof_source)
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(header+support+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
