"""🧪 Exercise actual clone/removal ownership handoff with the real retained splice body."""
import ast
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff').resolve()
tree=ast.parse((ticket/'audit-xml-retained-splice.py').read_text())
raw=next(n.value for n in ast.walk(tree) if isinstance(n,ast.Constant) and isinstance(n.value,str) and n.value.startswith('\n#![allow(dead_code'))
header=raw.split('fn main(){',1)[0].replace('#[path="PROJECTION"] mod live;',f'#[path="{root / "retained-splice.rs"}"] mod retained_splice;')
header=header.replace('pub mod retained_clone{\n use super::*;', '''
impl RetainedAllocationEffect<'_>{fn construction_action(&self)->Option<retained_clone::OriginalConstructionActionIdentity>{Some(retained_clone::OriginalConstructionActionIdentity(1))}fn work_identity(&self)->retained_clone::WorkIdentity{retained_clone::WorkIdentity}}
pub mod retained_clone{
 use super::*;
 #[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalConstructionActionIdentity(pub u8);
 #[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalWorkActionIdentity(pub u8);
 #[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalWorkBindingIdentity;impl OriginalWorkBindingIdentity{pub fn from_effect(_:&RetainedAllocationEffect<'_>)->Self{Self}}
 pub struct WorkIdentity;impl WorkIdentity{pub fn action_identity(self)->OriginalWorkActionIdentity{OriginalWorkActionIdentity(1)}}
 #[derive(PartialEq,Eq)]pub enum OriginalConstructionAcceptStatus{Accepted,Refused}
 pub struct OriginalConstructionCompletion{pub accepted:bool,pub id:u8}impl OriginalConstructionCompletion{pub fn is_published(&self)->bool{true}pub fn status(&self)->Option<OriginalConstructionAcceptStatus>{Some(if self.accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused})}pub fn action_identity(&self)->Option<OriginalConstructionActionIdentity>{Some(OriginalConstructionActionIdentity(self.id))}pub fn work_binding(&self)->Option<OriginalWorkBindingIdentity>{Some(OriginalWorkBindingIdentity)}}
 pub struct OriginalConstructionLoan<'a>{pub p:PhantomData<&'a()>}impl OriginalConstructionLoan<'_>{pub fn validates_completion(&self,_:&OriginalConstructionCompletion)->Result<bool,ValueError>{Ok(true)}}
 pub struct OriginalWorkBorrow<'a>{pub p:PhantomData<&'a()>}impl OriginalWorkBorrow<'_>{pub fn binding_identity(&self)->Result<OriginalWorkBindingIdentity,ValueError>{Ok(OriginalWorkBindingIdentity)}pub fn validates_finished(&self,_:&OriginalWorkActionProof,_:u64)->Result<bool,ValueError>{Ok(true)}}
 pub struct OriginalWorkActionProof{pub finished:bool,pub id:u8}impl OriginalWorkActionProof{pub fn is_finished(&self)->bool{self.finished}pub fn action_identity(&self)->OriginalWorkActionIdentity{OriginalWorkActionIdentity(self.id)}pub fn actual_work(&self)->u64{1}}
''')
law=r'''
pub mod retained_children_clone{
 use super::*;use retained_clone::RetainedCloneRef;
 pub struct RetainedXmlChildrenClone{pub id:(u64,usize,usize,usize),pub output:Option<Vec<XmlNode>>}
 impl RetainedXmlChildrenClone{
  pub fn matches_original(&self,s:RetainedCloneRef<'_,XmlNode>,e:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{Ok(e.issuer==1&&s.id==self.id)}
  pub fn handback_ready(&self)->bool{self.output.is_some()}
  pub fn output_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<Vec<XmlNode>>>(),depth:1}}
  pub fn take_output(&mut self,out:&mut Option<Vec<XmlNode>>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=e.done;let result=(||{if out.is_some(){return Err(ValueError)}if e.work==0{return Ok(None)}e.performed(1)?;*out=self.output.take();Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:Self::output_demand().copy_bytes}))})();RetainedWorkOutcome{result,work:e.done-before}}
 }
}
#[path="COMPOSITION"] mod composition;
fn main(){use retained_clone::RetainedCloneRef;use retained_children_clone::RetainedXmlChildrenClone;use composition::RetainedXmlCloneRemoval as C;
 let original=XmlNode::Element{children:vec![text("a"),text("b"),text("c")]};let source=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};
 for cut in 0..6{let mut vec=Vec::with_capacity(8);vec.extend([text("a"),text("modified"),text("c")]);let backing=vec.as_ptr();let old=vec.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();let mut clone=Some(RetainedXmlChildrenClone{id:source.id,output:Some(vec)});let mut slot=Some(Box::new(None));let mut owner=None;
  assert!(C::receive(source,&mut clone,&mut slot,&mut owner,&mut effect(C::birth_demand().copy_bytes,1,1)).result.unwrap().is_none());assert!(clone.is_some()&&slot.is_some());
  assert!(C::receive(source,&mut clone,&mut slot,&mut owner,&mut effect(C::birth_demand().copy_bytes,2,1)).result.unwrap().is_some());assert!(clone.is_none()&&slot.is_none());
  assert!(owner.as_mut().unwrap().seat(source,&mut effect(C::seat_demand().copy_bytes,3,1)).result.unwrap().is_some());
  let loan=retained_clone::OriginalConstructionLoan{p:PhantomData};let work=retained_clone::OriginalWorkBorrow{p:PhantomData};let proof=retained_clone::OriginalWorkActionProof{finished:true,id:1};let pending=retained_clone::OriginalWorkActionProof{finished:false,id:1};let foreign_work=retained_clone::OriginalWorkActionProof{finished:true,id:2};let denied=retained_clone::OriginalConstructionCompletion{accepted:false,id:1};let foreign_post=retained_clone::OriginalConstructionCompletion{accepted:true,id:2};let accepted=retained_clone::OriginalConstructionCompletion{accepted:true,id:1};
  let d=C::removal_birth_demand();for (receipt,workproof) in [(&denied,&proof),(&foreign_post,&proof),(&accepted,&pending),(&accepted,&foreign_work)]{assert!(owner.as_mut().unwrap().begin_removal(source,1,&loan,receipt,&work,workproof,&mut effect(d.copy_bytes,4,1)).result.is_err());}assert!(owner.as_mut().unwrap().begin_removal(source,1,&loan,&accepted,&work,&proof,&mut effect(d.copy_bytes,4,1)).result.unwrap().is_some());
  for _ in 0..cut{if owner.as_ref().unwrap().removal_ready(){break}owner.as_mut().unwrap().advance(source,&mut effect(usize::MAX,2,1)).result.unwrap();}
  let mut removed=None;if cut==5{assert!(owner.as_ref().unwrap().removal_ready());owner.as_mut().unwrap().finish_removal(source,&mut removed,&mut effect(usize::MAX,2,1)).result.unwrap();}else{for _ in 0..10{let turn=owner.as_mut().unwrap().cancel_removal(source,&mut effect(usize::MAX,2,1));if turn.result.unwrap().is_none(){break}}}
  assert!(C::handback(&mut owner,source,&mut clone,&mut slot,&mut effect(C::handback_demand().copy_bytes,2,1)).result.unwrap().is_some());assert!(owner.is_none());let target=slot.unwrap().unwrap();assert_eq!(target.as_ptr(),backing);
  if cut==5{assert_eq!(labels(&target),vec!["a","c"]);assert_eq!(match removed.unwrap(){XmlNode::Text{text}=>text.as_ptr(),_=>panic!()},old[1]);}else{assert_eq!(labels(&target),vec!["a","modified","c"]);let ptrs=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();assert_eq!(ptrs,old);}
 }
 println!("live clone-removal owner and real splice preserved stable vector and cancellation cuts with shaped clone effects");
}
'''.replace('COMPOSITION',str(root/'retained-clone-removal.rs'))
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(header+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
