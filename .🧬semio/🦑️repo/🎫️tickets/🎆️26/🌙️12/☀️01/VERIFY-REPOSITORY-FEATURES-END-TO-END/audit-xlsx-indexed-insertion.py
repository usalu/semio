'''🧪 Exercise actual source-authorized worksheet insertion over the shared indexed planner.'''
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree as ET

ticket = Path(__file__).parent
swap = runpy.run_path(str(ticket / "audit-xlsx-sparse-swap.py"))
host = swap["law"].split('#[path=', 1)[0].replace("pub struct RetirementDemand{copy_bytes:usize,depth:usize}", "pub struct RetirementDemand{copy_bytes:usize,depth:usize,capacity_bytes:usize}")
host = host.replace("pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}", "pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize}")
host = host.replace("fn grant(&self)->usize{self.copy}", "fn grant(&self)->Grant{Grant{maximum_copy_bytes:self.copy,maximum_depth:4,maximum_capacity_bytes:usize::MAX}}")
host = host.replace("impl RetainedAllocationEffect<'_>{", "impl RetainedAllocationEffect<'_>{fn nested_within(&mut self,grant:Grant,maximum:u64)->RetainedAllocationEffect<'_>{RetainedAllocationEffect{copy:grant.maximum_copy_bytes,work:maximum,done:0,issuer:self.issuer,p:PhantomData}}")
host = host.replace("pub mod retained_clone{", "pub mod retained_clone{pub use crate::RetainedCloneGrant;pub use std::clone::Clone as RetainedClone;")
host = host.replace("fn retained_clone_grant_admits(g:usize,d:RetirementDemand)->bool{g>=d.copy_bytes}", "fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_depth>=d.depth}")
host = host.replace("pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}", "pub mod schema{pub mod snapshot{pub use crate::XmlNode;}pub mod diff{pub mod retained_children_clone{pub use crate::RetainedXmlChildrenClone;}}}")
root = ET.fromstring("<row><c>a</c><c>b</c></row>")
root.insert(1, ET.fromstring("<c>new</c>"))
replacement_root = ET.fromstring("<row><c>a</c><c>b</c><c>c</c></row>")
replacement_root[1] = ET.fromstring("<c>new</c>")
replacement_expected = [child.text for child in replacement_root]
expected = [child.text for child in root]
removal_oracle=ET.fromstring('<row><c>a</c><c>b</c></row>')
removal_oracle.remove(removal_oracle[1])
removed_expected=[cell.text for cell in removal_oracle]
xlsx = next(Path("✏️s").glob("*/🗄️stdio/🗿️artifacts/📕️xlsx"))
source = swap["source"].parent
host = host.replace("pub enum XmlNode{Element{children:Vec<XmlNode>}", "pub enum XmlNode{Element{attrs:Vec<XmlAttr>,children:Vec<XmlNode>}")
host = host.replace("pub use crate::XmlNode;","pub use crate::{XmlAttr, XmlNode};",1)
host = host.replace("pub mod diff{pub mod retained_children_clone", "pub mod diff{pub use crate::{XmlAttributesDiff,XmlNodeDiff};pub mod retained_children_clone")
host = host.replace("pub mod retained_clone{", "pub mod retained_clone{"+r'''
 impl<'a,T> RetainedCloneRef<'a,T> {
    pub fn projection_demand<U: 'a>()->RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<RetainedCloneRef<'a,U>>(), depth:1, ..Default::default() } }
    pub fn projection_work_demand(work:u64)->Result<u64,ValueError>{Ok(work+5)}
    pub fn project<U,F>(self,d:usize,f:F)->RetainedCloneRef<'a,U> where F:for<'s> FnOnce(&'s T)->&'s U {
        self.try_project(d, |value| Ok::<_,ValueError>(f(value))).unwrap()
    }
    pub fn project_paid<U,F>(self,d:usize,work:u64,max:u64,grant:Grant,f:F)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,U>,RetainedCloneProgress)>>
    where U: 'a, F:FnOnce(&'a T)->RetainedWorkOutcome<&'a U> {
        let demand=Self::projection_demand::<U>();
        if work+5>max || !retained_clone_grant_admits(grant,demand){return RetainedWorkOutcome{result:Ok(None),work:0}}
        let result=f(self.v).result.map(|v|Some((RetainedCloneRef{v,id:(self.id.0,self.id.2,v as *const U as usize,d)},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})));
        RetainedWorkOutcome { result, work: u128::from(work+5) }
    }
 }
''' + ' ',1)
program = r'''
#[derive(Clone, Debug)]
pub struct XmlAttr { name: String, value: String }
pub struct XmlAttributesDiff { order: Vec<String>, added: Vec<XmlAttr>, removed: Vec<String>, modified: Vec<()> }
pub struct XmlElementDiff { name: Option<String>, attributes: Option<XmlAttributesDiff>, children: Option<()> }
pub enum XmlNodeDiff { Element(XmlElementDiff), Replacement }
pub mod authored_insertion {
    pub mod compound_anchor {
        use crate::{XmlNode, XmlNodeDiff, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef}};
        pub enum BoundCompoundWorksheetCell<'original, 'authored> {
            Insert(RetainedCloneRef<'authored, XmlNode>),
            Remove(RetainedCloneRef<'original, XmlNode>),
        }
        pub struct BoundCompoundWorksheetAnchor<'original, 'authored> {
            pub parent: RetainedCloneRef<'original, XmlNode>,
            pub structural: BoundCompoundWorksheetCell<'original, 'authored>,
            pub successor: RetainedCloneRef<'original, XmlNode>,
            pub anchor: RetainedCloneRef<'authored, XmlNodeDiff>,
            pub structural_index: usize,
            pub successor_index: usize,
            pub issuer: OriginalSourceTurnIssuerIdentity,
        }
    }
}

extern crate self as semio_framework_value_edit;
pub mod candidate_slot{
 use super::*;
 pub struct WorksheetCandidateAllocation{issuer:retained_clone::OriginalSourceTurnIssuerIdentity,slot:Box<Option<Vec<XmlNode>>>}
 impl WorksheetCandidateAllocation{
  pub fn new(issuer:u8)->Self{Self{issuer:retained_clone::Turn(issuer).issuer(),slot:Box::new(None)}}
  pub fn vacant_for(&self,issuer:retained_clone::OriginalSourceTurnIssuerIdentity)->bool{self.issuer==issuer&&self.slot.is_none()}
  pub fn children_mut(&mut self)->&mut Option<Vec<XmlNode>>{self.slot.as_mut()}
  pub fn into_box(self)->Box<Option<Vec<XmlNode>>>{self.slot}
 }
}
pub struct RetainedXmlChildrenClone{parent:(u64,usize,usize,usize),output:Option<Vec<XmlNode>>}
impl RetainedXmlChildrenClone{
 pub fn output_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<Vec<XmlNode>>>(),depth:1,..Default::default()}}
 pub fn matches_original(&self,p:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{Ok(p.reference_identity()==self.parent)}
 pub fn handback_ready(&self)->bool{self.output.is_some()}
 pub fn take_output(&mut self,out:&mut Option<Vec<XmlNode>>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  assert!(out.is_none()&&e.performed(1).unwrap());*out=self.output.take();
  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:Self::output_demand().copy_bytes,..Default::default()})),work:1}
 }
}

#[derive(Clone,Copy)]pub struct Grant { maximum_copy_bytes:usize,maximum_depth:usize,maximum_capacity_bytes:usize }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum IndexedEditKind{Added,Removed}
#[derive(Clone,Copy)]pub struct IndexedEditShape{pub base_len:usize,pub removed:usize,pub modified:usize,pub added:usize}
pub enum IndexedEditStep{Progress(RetainedCloneProgress),Admitted(RetainedCloneProgress)}
pub struct IndexedEditPlan{shape:IndexedEditShape,position:Option<usize>,removed_position:Option<usize>,closing:bool,closed:bool}
impl IndexedEditPlan{
 pub fn new(shape:IndexedEditShape)->Self{Self{shape,position:None,removed_position:None,closing:false,closed:false}}
 pub fn ready(&self)->bool{self.position.is_some()&&!self.closing}
 pub fn shape(&self)->IndexedEditShape{self.shape}
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn terminal_is_empty(&self)->bool{self.closing&&(self.position.is_none()||self.closed)}
 pub fn requires_original_birth(&self)->bool{false}
 pub fn requires_original_control(&self)->bool{false}
 pub fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,copy_bytes:19,..Default::default()})}
 pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(4)}
 pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:Grant)->OriginalRetirementOutcome{unreachable!()}
 pub fn close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,r:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert!(!self.closed);self.closed=true;*r.0=Some(RetainedCloneStep::Complete);Ok(indexed_edit::Done(r))
 }
 pub fn recover_close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{unreachable!()}
 pub fn close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{unreachable!()}
 pub fn recover_close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{unreachable!()}
 pub fn demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,copy_bytes:1,..Default::default()})}
 pub fn work_demand(&self)->u64{2}
 pub fn advance(&mut self,_:&mut RetainedAllocationEffect<'_>,coordinate:impl FnOnce(IndexedEditKind,usize)->RetainedWorkOutcome<usize>)->RetainedWorkOutcome<IndexedEditStep>{
  let kind=if self.shape.removed==1&&self.removed_position.is_none(){IndexedEditKind::Removed}else{IndexedEditKind::Added};let result=coordinate(kind,0);assert_eq!(result.work,1);
  let index=result.result.unwrap();assert!(index<=self.shape.base_len);
  if self.shape.removed==1&&self.shape.added==1&&self.removed_position.is_none(){self.removed_position=Some(index);return RetainedWorkOutcome{result:Ok(IndexedEditStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})),work:2}}
  if let Some(removed)=self.removed_position{assert_eq!(removed,index)}self.position=Some(index);
  RetainedWorkOutcome{result:Ok(IndexedEditStep::Admitted(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})),work:2}
 }
}
pub struct OriginalRetirementCloseLoan<'a>(pub u8,pub PhantomData<&'a ()>);
pub type OriginalRetirementOutcome=RetainedWorkOutcome<RetainedCloneStep>;
pub enum RetainedWorkPoll{Complete(OriginalRetirementOutcome)}
pub type OriginalRetirementPoll=RetainedWorkPoll;
pub type RetainedCloneGrant=Grant;
pub enum RetainedCloneStep{Progress,Complete}
pub mod indexed_edit {
 pub struct Reply<'r>(pub &'r mut Option<super::RetainedCloneStep>);
 pub struct Done<'r>(pub Reply<'r>);
}
pub struct IndexedCollectionCommit<T>{selected:bool,started:bool,closing:bool,closed:bool,complete:bool,marker:std::marker::PhantomData<T>}
impl<T: Clone> IndexedCollectionCommit<T>{
 pub fn new()->Self{Self{selected:false,started:false,closing:false,closed:false,complete:false,marker:std::marker::PhantomData}}
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn complete(&self)->bool{self.complete}
 pub fn started(&self)->bool{self.started}
 pub fn advance_pending(&self)->bool{self.selected&&!self.closing}
 pub fn terminal_is_empty(&self)->bool{self.closing&&(!self.started||self.closed)}
 pub fn requires_original_birth(&self)->bool{false}
 pub fn requires_original_control(&self)->bool{self.closing&&self.started&&!self.closed}
 pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:Grant)->OriginalRetirementPoll{unreachable!()}
 pub fn advance_original_into<'r>(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,p:&IndexedEditPlan,d:&mut Option<Vec<T>>,a:Option<retained_clone::RetainedCloneRef<'_,T>>,b:usize,m:u64,e:&mut RetainedAllocationEffect<'_>,r:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert_eq!(loan.0,1);self.advance_into(p,d,a,b,m,e,r)
 }
 pub fn recover_advance_original_into<'r>(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,p:&IndexedEditPlan,d:&mut Option<Vec<T>>,a:Option<retained_clone::RetainedCloneRef<'_,T>>,b:usize,m:u64,e:&mut RetainedAllocationEffect<'_>,r:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert_eq!(loan.0,1);self.recover_advance_into(p,d,a,b,m,e,r)
 }
 pub fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,copy_bytes:17,..Default::default()})}
 pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(3)}
 pub fn close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{unreachable!()}
 pub fn recover_close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{unreachable!()}
 pub fn close_original_into<'r>(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,r:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert_eq!(loan.0,1);assert!(!self.closed&&!self.selected);self.selected=true;Ok(indexed_edit::Done(r))
 }
 pub fn recover_close_original_into<'r>(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,r:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert_eq!(loan.0,1);assert!(!self.closed&&self.selected);self.selected=false;self.closed=true;
  *r.0=Some(RetainedCloneStep::Complete);Ok(indexed_edit::Done(r))
 }
 pub fn advance_work_demand(&self,_:&IndexedEditPlan,_:&Option<Vec<T>>,_:Option<retained_clone::RetainedCloneRef<'_,T>>,_:usize,work:u64)->Result<u64,ValueError>{Ok(u64::from(work>0))}
 pub fn demand(&self,_:&IndexedEditPlan,_:&Option<Vec<T>>,_:Option<retained_clone::RetainedCloneRef<'_,T>>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,copy_bytes:2,..Default::default()})}
 pub fn advance_into<'r>(&mut self,_:&IndexedEditPlan,_:&mut Option<Vec<T>>,_:Option<retained_clone::RetainedCloneRef<'_,T>>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert!(!self.selected);self.started=true;self.selected=true;Ok(indexed_edit::Done(reply))
 }
 pub fn recover_advance_into<'r>(&mut self,plan:&IndexedEditPlan,post:&mut Option<Vec<T>>,addition:Option<retained_clone::RetainedCloneRef<'_,T>>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
  assert!(self.selected);self.selected=false;self.complete=true;
  let children=post.as_mut().unwrap();let index=plan.position.unwrap();if plan.shape.removed==1{children.remove(index);}if plan.shape.added==1{children.insert(index,addition.unwrap().get().clone());}else{assert!(addition.is_none());}
  *reply.0=Some(RetainedCloneStep::Complete);Ok(indexed_edit::Done(reply))
 }
}
#[path="SWAP"] mod sparse_swap;
STORAGE
#[path="SOURCE"] mod indexed_insertion;
use indexed_insertion as insertion;
#[path="ATTRIBUTE_SOURCE"] mod indexed_attributes;
#[path="PROOF_SOURCE"] mod retained_attributes;
fn effect(copy:usize,work:u64,issuer:u8)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{copy,work,done:0,issuer,p:PhantomData}}

fn compound_candidate(insert: bool, cancel: bool) {
    use authored_insertion::compound_anchor::{BoundCompoundWorksheetAnchor, BoundCompoundWorksheetCell as Structural};
    use indexed_attributes::WorksheetIndexedAttributes;
    use insertion::WorksheetIndexedEdit;
    use retained_attributes::RetainedXmlAttributeEdit;
    use retained_clone::RetainedCloneRef;
    let item = |value: &str| XmlNode::Text { text: value.into() };
    let cell = |text, with_anchor| XmlNode::Element { attrs: if with_anchor { vec![XmlAttr { name: "r".into(), value: "B1".into() }] } else { Vec::new() }, children: vec![item(text)] };
    let cells = if insert { vec![cell("b", true)] } else { vec![cell("a", false), cell("b", false)] };
    let root = XmlNode::Element { attrs: vec![], children: cells };
    let parent = RetainedCloneRef { v: &root, id: (70, 0, std::ptr::from_ref(&root) as usize, 0) };
    let added = cell("a", false);
    let insert_ref = RetainedCloneRef { v: &added, id: (80, 0, std::ptr::from_ref(&added) as usize, 1) };
    let XmlNode::Element { children, .. } = parent.get() else { unreachable!() };
    let removed = parent.project(1, |node| match node { XmlNode::Element { children, .. } => &children[0], _ => unreachable!() });
    let successor_index = usize::from(!insert);
    let sibling = parent.project(2, |node| match node { XmlNode::Element { children, .. } => &children[successor_index], _ => unreachable!() });
    let patch = XmlNodeDiff::Element(XmlElementDiff { name: None, children: None, attributes: Some(XmlAttributesDiff {
        added: if insert { vec![] } else { vec![XmlAttr { name: "r".into(), value: "B1".into() }] },
        removed: if insert { vec!["r".into()] } else { vec![] },
        order: if insert { vec![] } else { vec!["r".into()] },
        modified: vec![],
    }) });
    let anchor = RetainedCloneRef { v: &patch, id: (80, 0, std::ptr::from_ref(&patch) as usize, 2) };
    let bound = BoundCompoundWorksheetAnchor {
        parent, structural: if insert { Structural::Insert(insert_ref) } else { Structural::Remove(removed) },
        successor: sibling, anchor, structural_index: 0, successor_index, issuer: retained_clone::Turn(1).issuer(),
    };
    let mut capture = RetainedXmlChildrenClone { parent: parent.reference_identity(), output: Some(children.clone()) };
    let mut slot = Some(candidate_slot::WorksheetCandidateAllocation::new(1));
    let mut edit = None;
    let birth = WorksheetIndexedEdit::birth_demand().copy_bytes;
    let structural_node = if insert { insert_ref } else { removed };
    if insert {
        WorksheetIndexedEdit::receive(parent, insert_ref, &mut capture, &mut slot, 0, &mut edit, &mut effect(birth, 3, 1)).result.unwrap().unwrap();
    } else {
        WorksheetIndexedEdit::receive_removal(parent, removed, &mut capture, &mut slot, 0, &mut edit, &mut effect(birth, 3, 1)).result.unwrap().unwrap();
    }
    let mut edit = edit.unwrap();
    let mut proof = None;
    RetainedXmlAttributeEdit::receive(sibling, anchor, "r", &mut proof, &mut effect(4096, 1, 1)).result.unwrap().unwrap();
    let proof = proof.as_mut().unwrap();
    while !proof.is_complete() {
        proof.step(sibling, anchor, &mut effect(4096, 1, 1)).result.unwrap().unwrap();
    }
    let mut attrs = None;
    let custody = WorksheetIndexedEdit::successor_attribute_birth_demand().copy_bytes;
    assert!(edit.receive_successor_attributes(&bound, proof, &mut attrs, &mut effect(custody, 2, 1)).result.unwrap().is_none());
    assert!(edit.receive_successor_attributes(&bound, proof, &mut attrs, &mut effect(custody, 3, 2)).result.is_err());
    edit.receive_successor_attributes(&bound, proof, &mut attrs, &mut effect(custody, 3, 1)).result.unwrap().unwrap();
    let plan = edit.prepare_demand().unwrap();
    let plan_work = edit.prepare_work_demand();
    edit.prepare(parent, structural_node, &mut effect(plan.copy_bytes, plan_work, 1)).result.unwrap();
    assert!(edit.commit_parts(parent, structural_node, &effect(4096, 3, 1)).is_err());
    let owner = attrs.as_mut().unwrap();
    let mut reply = None;
    let mut loan = OriginalRetirementCloseLoan(1, PhantomData);
    if !cancel {
        let (quote, work) = owner.prepare_quote().unwrap();
        owner.prepare(&bound, &mut effect(quote.copy_bytes, work, 1)).result.unwrap();
        assert!(owner.ready());
        let append = if insert { None } else {
            let demand = RetainedXmlAttributeEdit::appended_attribute_demand().copy_bytes;
            let work = RetainedXmlAttributeEdit::appended_attribute_work().unwrap();
            Some(proof.appended_attribute(anchor, &mut effect(demand, work, 1)).result.unwrap().unwrap().0)
        };
        owner.commit_quote(&bound, proof, 1024, 3).unwrap();
        if append.is_some() {
            assert!(owner.commit_parts(&bound, proof, None, &effect(4096, 3, 1)).is_err());
        }
        for recover in [false, true] {
            owner.commit_parts(&bound, proof, append, &effect(4096, 3, 1)).unwrap()
                .advance_into(1024, 3, &mut effect(4096, 3, 1), indexed_edit::Reply(&mut reply), recover, None).unwrap();
        }
        assert!(matches!(reply.take(), Some(RetainedCloneStep::Complete)));
    }
    owner.begin_close(&bound, &mut effect(WorksheetIndexedAttributes::close_begin_demand().copy_bytes, 2, 1)).result.unwrap().unwrap();
    if !cancel {
        for recover in [false, true] {
            owner.retirement(&bound, &effect(4096, 3, 1)).unwrap().unwrap().close_into(
                1024, &mut effect(4096, 3, 1), indexed_edit::Reply(&mut reply), recover, Some(&mut loan)
            ).unwrap();
        }
    }
    if let Some(mut retirement) = owner.retirement(&bound, &effect(4096, 3, 1)).unwrap() {
        retirement.close_into(1024, &mut effect(4096, 3, 1), indexed_edit::Reply(&mut reply), false, None).unwrap();
    }
    assert!(owner.retirement_quote(1024).unwrap().is_none());
    assert_eq!(edit.handback_successor_attributes(&bound, &mut attrs, &mut effect(custody, 3, 1)).result.unwrap().unwrap().0, !cancel);
    assert!(attrs.is_none());
    if !cancel {
        reply = None;
        for recover in [false, true] {
            edit.commit_parts(parent, structural_node, &effect(4096, 3, 1)).unwrap().advance_into(
                1024, 3, &mut effect(4096, 3, 1), indexed_edit::Reply(&mut reply), recover, None,
            ).unwrap();
        }
        assert!(matches!(reply.take(), Some(RetainedCloneStep::Complete)));
    } else {
        assert!(edit.commit_parts(parent, structural_node, &effect(4096, 3, 1)).is_err());
    }
    edit.begin_close(parent, &mut effect(4096, 2, 1)).result.unwrap().unwrap();
    if !cancel {
        for recover in [false, true] {
            edit.retirement(parent, &effect(4096, 3, 1)).unwrap().unwrap().close_into(
                1024, &mut effect(4096, 3, 1), indexed_edit::Reply(&mut reply), recover, Some(&mut loan),
            ).unwrap();
        }
    }
    edit.retirement(parent, &effect(4096, 3, 1)).unwrap().unwrap().close_into(
        1024, &mut effect(4096, 3, 1), indexed_edit::Reply(&mut reply), false, None,
    ).unwrap();
    let mut returned = None;
    edit.handback_candidate(parent, &mut returned, &mut effect(4096, 2, 1)).result.unwrap().unwrap();
    let returned = returned.unwrap();
    let new_children = returned.as_ref().as_ref().unwrap();
    let XmlNode::Element { attrs: old, .. } = sibling.get() else { unreachable!() };
    assert_eq!(old.first().map(|attribute| attribute.value.as_str()), insert.then_some("B1"));
    let index = if cancel { successor_index } else { usize::from(insert) };
    let XmlNode::Element { attrs: new, .. } = &new_children[index] else { unreachable!() };
    assert_eq!(new.first().map(|attribute| attribute.value.as_str()), (insert == cancel).then_some("B1"));
    assert_eq!(new_children.len(), if insert == cancel { 1 } else { 2 });
}

fn main(){
 for insert in [false,true] { for cancel in [false,true] { compound_candidate(insert,cancel); } }
 use insertion::WorksheetIndexedEdit;
 use retained_clone::RetainedCloneRef;
 let leaf=|value:&str| XmlNode::Text{text:value.to_owned()};
 let book=|| XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(XmlNode::Element{children:vec![XmlNode::Element{children:vec![XmlNode::Element{children:vec![leaf("a"),leaf("b")]}]}]})}}]};
 let original=book();
 let snapshot=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};
 let target=sparse_swap::WorksheetChildrenTarget::Row{part:0,sheet_data:0,row:0};
 let parent=sparse_swap::project_worksheet_parent(snapshot,target,&mut effect(1024,11,1)).result.unwrap().unwrap();
 let mut post=book();
 let mut swap=None;
 let added=XmlNode::Element{children:vec![leaf("new")]};
 let foreign=XmlNode::Element{children:vec![leaf("other")]};
 let addition=RetainedCloneRef{v:&added,id:(9,0,&added as *const _ as usize,0)};
 let wrong=RetainedCloneRef{v:&foreign,id:(9,0,&foreign as *const _ as usize,0)};
 let mut candidate=Some(candidate_slot::WorksheetCandidateAllocation::new(1));
 let mut capture=RetainedXmlChildrenClone{parent:parent.reference_identity(),output:Some(vec![leaf("a"),leaf("b")])};
 let mut foreign_capture=RetainedXmlChildrenClone{parent:wrong.reference_identity(),output:Some(vec![leaf("a"),leaf("b")])};
 let mut slot=None;
 let birth=WorksheetIndexedEdit::birth_demand().copy_bytes;
 assert!(WorksheetIndexedEdit::receive(parent,addition,&mut capture,&mut candidate,1,&mut slot,&mut effect(birth-1,3,1)).result.unwrap().is_none());
 assert!(WorksheetIndexedEdit::receive(parent,addition,&mut capture,&mut candidate,3,&mut slot,&mut effect(birth,3,1)).result.is_err());
 assert!(WorksheetIndexedEdit::receive(parent,addition,&mut capture,&mut candidate,1,&mut slot,&mut effect(birth,3,1)).result.unwrap().is_some());
 assert!(capture.output.is_none()&&candidate.is_none());
 assert!(WorksheetIndexedEdit::receive(parent,addition,&mut foreign_capture,&mut Some(candidate_slot::WorksheetCandidateAllocation::new(1)),1,&mut None,&mut effect(birth,3,1)).result.is_err());
 assert!(foreign_capture.output.is_some());
 let mut alien_slot=Some(candidate_slot::WorksheetCandidateAllocation::new(2));
 let mut other_capture=RetainedXmlChildrenClone{parent:parent.reference_identity(),output:Some(vec![leaf("a"),leaf("b")])};
 let mut other_owner=None;
 assert!(WorksheetIndexedEdit::receive(parent,addition,&mut other_capture,&mut alien_slot,1,&mut other_owner,&mut effect(birth,3,1)).result.is_err());
 assert!(other_owner.is_none()&&alien_slot.is_some()&&other_capture.output.is_some());
 let mut slot={let moved=slot;moved};
 let owner=slot.as_mut().unwrap();let demand=owner.prepare_demand().unwrap();
 assert!(owner.commit_parts(parent,addition,&effect(1024,3,1)).is_err());
 assert!(owner.commit_demand(parent,addition,1024,3).is_err());
 assert!(matches!(owner.prepare(parent,addition,&mut effect(demand.copy_bytes-1,owner.prepare_work_demand(),1)).result.unwrap(),IndexedEditStep::Progress(p) if p.copied_items==0));
 assert!(owner.prepare(parent,addition,&mut effect(demand.copy_bytes,owner.prepare_work_demand(),2)).result.is_err());
 assert!(owner.prepare(parent,wrong,&mut effect(demand.copy_bytes,owner.prepare_work_demand(),1)).result.is_err());
 assert!(matches!(owner.prepare(parent,addition,&mut effect(demand.copy_bytes,owner.prepare_work_demand(),1)).result.unwrap(),IndexedEditStep::Admitted(_)));
 assert!(owner.commit_parts(parent,wrong,&effect(1024,3,1)).is_err());
 assert!(owner.commit_demand(parent,wrong,1024,3).is_err());
 assert!(owner.commit_demand(wrong,addition,1024,3).is_err());
 assert_eq!(owner.commit_demand(parent,addition,1024,3).unwrap().copy_bytes,2);
 assert_eq!(owner.commit_work_demand(parent,addition,1024,3).unwrap(),1);
 assert_eq!(owner.commit_work_demand(parent,addition,1024,0).unwrap(),0);
 let close=WorksheetIndexedEdit::begin_close_demand().copy_bytes;
 let mut reply=None;

 {
  let mut session=owner.commit_parts(parent,addition,&effect(1024,3,1)).unwrap();
  assert_eq!(session.demand(1024,3).unwrap().copy_bytes,2);
  assert!(session.advance_into(1024,3,&mut effect(1024,3,2),indexed_edit::Reply(&mut reply),false,None).is_err());
  assert!(reply.is_none());
  session.advance_into(1024,3,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),false,None).ok().unwrap();
  assert!(reply.is_none());
 }
 assert!(owner.begin_close(parent,&mut effect(close,2,1)).result.unwrap().is_none());
 {
  let mut session=owner.commit_parts(parent,addition,&effect(1024,3,1)).unwrap();

  assert!(!session.requires_original_control());
  assert!(session.advance_into(1024,3,&mut effect(1024,3,2),indexed_edit::Reply(&mut reply),true,None).is_err());
  assert!(reply.is_none());
  session.advance_into(1024,3,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),true,None).ok().unwrap();
  assert!(matches!(reply,Some(RetainedCloneStep::Complete)));
 }
 assert!(owner.commit_complete());
 assert!(owner.commit_demand(parent,addition,1024,3).is_err());
 let demand=WorksheetIndexedEdit::stage_swap_demand().copy_bytes;
 let work=WorksheetIndexedEdit::stage_swap_work();
 assert!(owner.stage_swap(snapshot,parent,&mut post,target,&mut swap,&mut effect(demand,work,1)).result.is_err());
 assert!(swap.is_none());
 assert!(owner.retirement(parent,&effect(1024,3,1)).is_err());
 assert!(owner.retirement_demands(1024).is_err());
 let close=WorksheetIndexedEdit::begin_close_demand().copy_bytes;
 assert!(owner.begin_close(parent,&mut effect(close-1,2,1)).result.unwrap().is_none());
 assert!(owner.begin_close(parent,&mut effect(close,2,2)).result.is_err());
 assert!(owner.begin_close(parent,&mut effect(close,2,1)).result.unwrap().is_some());
 let (quote,work)=owner.retirement_demands(1024).unwrap().unwrap();assert_eq!((quote.copy_bytes,work),(17,3));
 {
  let mut cursor=owner.retirement(parent,&effect(1024,3,1)).unwrap().unwrap();
  assert_eq!(cursor.demand(1024).unwrap().copy_bytes,17);
  assert_eq!(cursor.work_demand(1024).unwrap(),3);
  let mut reply=None;let mut loan=OriginalRetirementCloseLoan(1,PhantomData);
  assert!(cursor.requires_original_control());
  assert!(cursor.close_into(1024,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),false,None).is_err());
  cursor.close_into(1024,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),false,Some(&mut loan)).ok().unwrap();
  assert!(reply.is_none());
 }
 {
  let mut cursor=owner.retirement(parent,&effect(1024,3,1)).unwrap().unwrap();
  let mut reply=None;let mut loan=OriginalRetirementCloseLoan(1,PhantomData);
  assert!(cursor.close_into(1024,&mut effect(1024,3,2),indexed_edit::Reply(&mut reply),true,Some(&mut loan)).is_err());
  cursor.close_into(1024,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),true,Some(&mut loan)).ok().unwrap();
  assert!(matches!(reply,Some(RetainedCloneStep::Complete)));
 }
 {
  let mut cursor=owner.retirement(parent,&effect(1024,3,1)).unwrap().unwrap();
  assert_eq!(cursor.demand(1024).unwrap().copy_bytes,19);
  assert_eq!(cursor.work_demand(1024).unwrap(),4);
  assert!(!cursor.requires_original_control());
  let mut reply=None;
  cursor.close_into(1024,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),false,None).ok().unwrap();
  assert!(matches!(reply,Some(RetainedCloneStep::Complete)));
 }
 assert!(owner.retirement(parent,&effect(1024,3,1)).unwrap().is_none());
 assert!(owner.retirement_demands(1024).unwrap().is_none());
 assert!(owner.commit_parts(parent,addition,&effect(1024,3,1)).is_err());
 assert!(owner.commit_demand(parent,addition,1024,3).is_err());
 assert!(!owner.terminal_is_empty());
 assert!(owner.stage_swap(snapshot,parent,&mut post,target,&mut swap,&mut effect(demand-1,work,1)).result.unwrap().is_none());
 assert!(owner.stage_swap(snapshot,parent,&mut post,target,&mut swap,&mut effect(demand,work,2)).result.is_err());
 let wrong_target=sparse_swap::WorksheetChildrenTarget::SheetData{part:0,sheet_data:0};
 assert!(owner.stage_swap(snapshot,parent,&mut post,wrong_target,&mut swap,&mut effect(demand,work,1)).result.is_err());
 assert!(swap.is_none());
 let mut exact=effect(demand,work,1);
 assert_eq!(owner.stage_swap(snapshot,parent,&mut post,target,&mut swap,&mut exact).result.unwrap().unwrap().copied_bytes,demand);
 assert_eq!(exact.done,work as u128);
 assert!(owner.stage_swap(snapshot,parent,&mut post,target,&mut None,&mut effect(demand,work,1)).result.is_err());
 let mut shell=None;
 let quote=WorksheetIndexedEdit::candidate_handback_demand().copy_bytes;
 assert!(owner.handback_candidate(parent,&mut shell,&mut effect(quote-1,2,1)).result.unwrap().is_none());
 assert!(owner.handback_candidate(parent,&mut shell,&mut effect(quote,2,2)).result.is_err());
 assert!(owner.handback_candidate(parent,&mut shell,&mut effect(quote,2,1)).result.unwrap().is_some());
 assert!(shell.unwrap().is_none());assert!(owner.terminal_is_empty());
 let width=sparse_swap::WorksheetChildrenSwap::swap_demand().copy_bytes;
 fn label(value:&XmlNode)->&str{match value{XmlNode::Text{text}=>text,XmlNode::Element{children}=>label(&children[0])}}
 fn labels(post:&XlsxSnapshot)->Vec<&str>{
  let XmlNode::Element{children}=post.xml_parts[0].document.root.as_ref().unwrap()else{panic!()};
  let XmlNode::Element{children}=&children[0]else{panic!()};
  let XmlNode::Element{children}=&children[0]else{panic!()};
  children.iter().map(label).collect()
 }
 let active=swap.as_mut().unwrap();
 assert!(active.set_applied(true,snapshot,parent,&mut post,&mut effect(width,2,1)).result.unwrap().is_some());
 assert_eq!(labels(&post),EXPECTED);
 assert!(active.set_applied(false,snapshot,parent,&mut post,&mut effect(width,2,1)).result.unwrap().is_some());
 assert_eq!(labels(&post),vec!["a","b"]);
 let mut rolled_back=None;
 let width=sparse_swap::WorksheetChildrenSwap::handback_demand().copy_bytes;
 assert!(sparse_swap::WorksheetChildrenSwap::handback(&mut swap,snapshot,parent,&mut post,&mut rolled_back,&mut effect(width,2,1)).result.unwrap().is_some());
 assert_eq!(rolled_back.unwrap().iter().map(label).collect::<Vec<_>>(),EXPECTED);
 let mut slot=Some(candidate_slot::WorksheetCandidateAllocation::new(1));
 let mut returned=None;
 let mut cancelled=None;
 let mut capture=RetainedXmlChildrenClone{parent:parent.reference_identity(),output:Some(vec![leaf("a"),leaf("b")])};
 assert!(WorksheetIndexedEdit::receive(parent,addition,&mut capture,&mut slot,1,&mut cancelled,&mut effect(birth,3,1)).result.unwrap().is_some());
 let owner=cancelled.as_mut().unwrap();
 assert!(owner.handback_candidate(parent,&mut returned,&mut effect(quote,2,1)).result.is_err());
 assert!(owner.begin_close(parent,&mut effect(close,2,1)).result.unwrap().is_some());
 assert!(owner.retirement(parent,&effect(1024,3,1)).unwrap().is_none());
 assert!(owner.retirement_demands(1024).unwrap().is_none());
 assert!(owner.stage_swap(snapshot,parent,&mut post,target,&mut swap,&mut effect(demand,work,1)).result.is_err());
 assert!(owner.handback_candidate(parent,&mut returned,&mut effect(quote,2,1)).result.unwrap().is_some());
 assert!(owner.terminal_is_empty());
 assert_eq!(returned.unwrap().as_ref().as_ref().unwrap().iter().map(label).collect::<Vec<_>>(),vec!["a","b"]);
 assert_eq!(labels(&post),vec!["a","b"]);
 let original_row=XmlNode::Element{children:vec![XmlNode::Element{children:vec![leaf("a")]},XmlNode::Element{children:vec![leaf("b")]}]};
 let parent=RetainedCloneRef{v:&original_row,id:(33,0,&original_row as *const _ as usize,0)};
 let XmlNode::Element{children}=parent.get()else{unreachable!()};
 let original_child=&children[1];
 let removed=RetainedCloneRef{v:original_child,id:(33,0,original_child as *const _ as usize,1)};
 let mut capture=RetainedXmlChildrenClone{parent:parent.reference_identity(),output:Some(children.clone())};
 let mut slot=Some(candidate_slot::WorksheetCandidateAllocation::new(1));let mut removal=None;
 assert!(WorksheetIndexedEdit::receive_removal(parent,removed,&mut capture,&mut slot,1,&mut removal,&mut effect(birth,2,1)).result.unwrap().is_none());
 assert!(WorksheetIndexedEdit::receive_removal(parent,wrong,&mut capture,&mut slot,1,&mut removal,&mut effect(birth,3,1)).result.is_err());
 assert!(WorksheetIndexedEdit::receive_removal(parent,removed,&mut capture,&mut slot,1,&mut removal,&mut effect(birth,3,1)).result.unwrap().is_some());
 let mut removal=removal.unwrap();let d=removal.prepare_demand().unwrap();let w=removal.prepare_work_demand();
 assert!(matches!(removal.prepare(parent,removed,&mut effect(d.copy_bytes,w,1)).result.unwrap(),IndexedEditStep::Admitted(_)));
 let mut reply=None;
 for recover in [false,true]{
     removal.commit_parts(parent,removed,&effect(1024,3,1)).unwrap().advance_into(1024,3,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),recover,None).unwrap();
 }
 assert!(matches!(reply.take(),Some(RetainedCloneStep::Complete)));
 removal.begin_close(parent,&mut effect(close,2,1)).result.unwrap().unwrap();
 let mut loan=OriginalRetirementCloseLoan(1,PhantomData);
 for recover in [false,true]{
    removal.retirement(parent,&effect(1024,3,1)).unwrap().unwrap().close_into(1024,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),recover,Some(&mut loan)).unwrap();
 }
 removal.retirement(parent,&effect(1024,3,1)).unwrap().unwrap().close_into(1024,&mut effect(1024,3,1),indexed_edit::Reply(&mut reply),false,None).unwrap();
 let mut escaped=None;removal.handback_candidate(parent,&mut escaped,&mut effect(quote,2,1)).result.unwrap().unwrap();
 assert!(removal.terminal_is_empty());assert_eq!(children.len(),2);
 assert_eq!(escaped.unwrap().as_ref().as_ref().unwrap().iter().map(label).collect::<Vec<_>>(),REMOVED_ORACLE);


}
'''.replace("ATTRIBUTE_SOURCE", str((source / "indexed-attributes.rs").resolve())).replace("PROOF_SOURCE", str((source / "retained-attributes.rs").resolve())).replace("SOURCE", str((source / "indexed-insertion.rs").resolve())).replace("SWAP", str((source / "sparse-swap.rs").resolve())).replace("STORAGE",swap["projection"]).replace("REMOVED_ORACLE",repr(removed_expected).replace(chr(39),chr(34))).replace("EXPECTED",repr(expected).replace("'", '"'))
# The production anchor forwards native Complete as parent Progress while its children remain.
host = host.replace("fn invariant(_:&str)->Self{Self}", "fn invariant(_:&str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}")
program = program.replace("pub enum IndexedEditStep{Progress(RetainedCloneProgress),Admitted(RetainedCloneProgress)}", "pub enum IndexedEditStep{Progress(RetainedCloneProgress),Admitted(RetainedCloneProgress),Refused(ValueError,RetainedCloneProgress)}")
program = program.replace("pub enum RetainedCloneStep{Progress,Complete}", "pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}\nimpl RetainedCloneStep{fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}")
program = program.replace("pub struct Reply<'r>(pub &'r mut Option<super::RetainedCloneStep>);", "pub struct Reply<'r>(pub &'r mut Option<super::RetainedCloneStep>,pub bool);\n impl<'r> Reply<'r>{pub fn progress(mut self)->Self{self.1=true;self}pub fn complete(self,value:Result<super::RetainedCloneStep,super::ValueError>)->Done<'r>{let step=value.unwrap();let step=if self.1{super::RetainedCloneStep::Progress(step.progress())}else{step};*self.0=Some(step);Done(self)}}")
program = program.replace("*r.0=Some(RetainedCloneStep::Complete);Ok(indexed_edit::Done(r))", "Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))")
program = program.replace("*reply.0=Some(RetainedCloneStep::Complete);Ok(indexed_edit::Done(reply))", "Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))")
program = program.replace("indexed_edit::Reply(&mut reply)", "indexed_edit::Reply(&mut reply,false)")
program = program.replace("Some(RetainedCloneStep::Complete)", "Some(RetainedCloneStep::Complete(_))")
program = program.replace("fn effect(copy:", "#[path=\"" + str((source / "anchor-drive.rs").resolve()) + "\"] mod anchor_drive;\nfn effect(copy:", 1)
# Keep the original callback identity and mode across a suspended mapped reply.
host = host.replace("#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress", "#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]pub struct RetainedCloneProgress")
host = host.replace("issuer:u8,p:PhantomData", "issuer:u8,recover:bool,p:PhantomData")
host = host.replace("issuer:self.issuer,p:PhantomData", "issuer:self.issuer,recover:self.recover,p:PhantomData")
host = host.replace("impl RetainedAllocationEffect<'_>{", "impl RetainedAllocationEffect<'_>{fn invocation(&self)->Option<retained_clone::Invocation>{Some(retained_clone::Invocation{issuer:self.issuer,recover:self.recover})}")
host = host.replace("pub mod retained_clone{", "pub mod retained_clone{#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OriginalEffectInvocationIdentity(pub u8);#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum OriginalEffectCallbackMode{Receive,Recover}pub struct Invocation{pub issuer:u8,pub recover:bool}impl Invocation{pub fn identity(&self)->OriginalEffectInvocationIdentity{OriginalEffectInvocationIdentity(self.issuer)}pub fn mode(&self)->OriginalEffectCallbackMode{if self.recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}}}", 1)
host += "\nimpl RetainedCloneProgress{fn checked_add(self,other:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items.checked_add(other.copied_items).ok_or(ValueError)?,copied_bytes:self.copied_bytes.checked_add(other.copied_bytes).ok_or(ValueError)?,retained_capacity_bytes:self.retained_capacity_bytes.checked_add(other.retained_capacity_bytes).ok_or(ValueError)?})}fn saturating_add(self,other:Self)->Self{Self{copied_items:self.copied_items.saturating_add(other.copied_items),copied_bytes:self.copied_bytes.saturating_add(other.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(other.retained_capacity_bytes)}}}\nimpl ValueError{fn retained_progress(&self)->RetainedCloneProgress{Default::default()}}\n"
program = program.replace("issuer,p:PhantomData", "issuer,recover:false,p:PhantomData")
program = program.replace("pub struct Done<'r>(pub Reply<'r>);", r"""pub struct Done<'r>(pub Reply<'r>);
 pub struct Scope<'s,'r,K,F>{original:Option<Reply<'r>>,resident:&'s mut Option<K>,mapped:F,slot:Option<super::RetainedCloneStep>}
 impl<'r> Reply<'r>{pub fn scope_mapped<'s,K:Copy+Eq,F:FnMut(Result<super::RetainedCloneStep,super::ValueError>)->Result<super::RetainedCloneStep,super::ValueError>>(self,resident:&'s mut Option<K>,key:K,mapped:F)->Result<Scope<'s,'r,K,F>,super::ValueError>{if resident.is_some_and(|old|old!=key){return Err(super::ValueError)}*resident=Some(key);Ok(Scope{original:Some(self),resident,mapped,slot:None})}}
 impl<'s,'r,K,F:FnMut(Result<super::RetainedCloneStep,super::ValueError>)->Result<super::RetainedCloneStep,super::ValueError>> Scope<'s,'r,K,F>{pub fn borrow(&mut self)->Result<Reply<'_>,super::ValueError>{Ok(Reply(&mut self.slot,false))}pub fn forwarded(mut self)->Done<'r>{let reply=self.original.take().unwrap();if let Some(step)=self.slot.take(){*self.resident=None;reply.complete((self.mapped)(Ok(step)))}else{Done(reply)}}}
""")
# The original ceiling stays fixed even after its remaining Work is exhausted.
host = host.replace("issuer:u8,recover:bool,p:PhantomData", "issuer:u8,recover:bool,maximum:u64,p:PhantomData")
host = host.replace("work:maximum,done:0,issuer:self.issuer,recover:self.recover,p:PhantomData", "work:maximum.min(self.work),done:0,issuer:self.issuer,recover:self.recover,maximum:maximum.min(self.work),p:PhantomData")
host = host.replace("impl RetainedAllocationEffect<'_>{", "impl RetainedAllocationEffect<'_>{fn maximum_work_units(&self)->u64{self.maximum}")
program = program.replace("issuer,recover:false,p:PhantomData", "issuer,recover:false,maximum:work,p:PhantomData")
program = program.replace("complete:bool,marker:std::marker::PhantomData<T>", "complete:bool,selected_max:Option<u64>,marker:std::marker::PhantomData<T>")
program = program.replace("complete:false,marker:std::marker::PhantomData", "complete:false,selected_max:None,marker:std::marker::PhantomData")
program = program.replace("_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{\n  assert!(!self.selected);self.started=true;self.selected=true;", "_:usize,maximum:u64,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{\n  assert!(!self.selected);self.started=true;self.selected=true;self.selected_max=Some(maximum);")
program = program.replace("_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{\n  assert!(self.selected);self.selected=false;self.complete=true;", "_:usize,maximum:u64,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{\n  assert_eq!(self.selected_max,Some(maximum));assert!(self.selected);self.selected=false;self.complete=true;")
program += "\nfn recovery(copy:usize,work:u64,issuer:u8)->RetainedAllocationEffect<'static>{let mut e=effect(copy,work,issuer);e.recover=true;e}\n"
program += "\nfn exhausted_recovery(copy:usize,issuer:u8)->RetainedAllocationEffect<'static>{let mut e=recovery(copy,100,issuer);e.work=0;e}\n"
# Two invocations from the same issuer remain distinct during recovery.
host = host.replace("issuer:u8,recover:bool,maximum:u64,p:PhantomData", "issuer:u8,recover:bool,maximum:u64,invoke:u8,p:PhantomData")
host = host.replace("issuer:self.issuer,recover:self.recover,maximum:maximum.min(self.work),p:PhantomData", "issuer:self.issuer,recover:self.recover,maximum:maximum.min(self.work),invoke:self.invoke,p:PhantomData")
host = host.replace("Invocation{issuer:self.issuer,recover:self.recover}", "Invocation{issuer:self.issuer,recover:self.recover,invoke:self.invoke}")
host = host.replace("Invocation{pub issuer:u8,pub recover:bool}", "Invocation{pub issuer:u8,pub recover:bool,pub invoke:u8}")
host = host.replace("OriginalEffectInvocationIdentity(self.issuer)", "OriginalEffectInvocationIdentity(self.invoke)")
program = program.replace("issuer,recover:false,maximum:work,p:PhantomData", "issuer,recover:false,maximum:work,invoke:7,p:PhantomData")
program += "\nfn other_recovery(copy:usize,work:u64,issuer:u8)->RetainedAllocationEffect<'static>{let mut e=recovery(copy,work,issuer);e.invoke=8;e}\n"
driver_law = r'''
fn driver_candidate(insert: bool, cancel_at: u8) {
 use authored_insertion::compound_anchor::{BoundCompoundWorksheetAnchor,BoundCompoundWorksheetCell as Structural};
 use indexed_insertion::WorksheetIndexedEdit;
 use retained_clone::RetainedCloneRef;
 let leaf=|s:&str| XmlNode::Text{text:s.into()};
 let cell=|s:&str,r:bool|XmlNode::Element{attrs:if r{vec![XmlAttr{name:"r".into(),value:"B1".into()}]}else{vec![]},children:vec![leaf(s)]};
 let root=XmlNode::Element{attrs:vec![],children:if insert{vec![cell("b",true)]}else{vec![cell("a",false),cell("b",false)]}};
 let parent=RetainedCloneRef{v:&root,id:(31,0,std::ptr::from_ref(&root) as usize,0)};
 let added=cell("a",false);let authored=RetainedCloneRef{v:&added,id:(32,0,std::ptr::from_ref(&added) as usize,1)};
 let XmlNode::Element{children,..}=parent.get()else{unreachable!()};
 let removed=parent.project(1,|node|match node{XmlNode::Element{children,..}=>&children[0],_=>unreachable!()});
 let index=usize::from(!insert);let successor=parent.project(2,|node|match node{XmlNode::Element{children,..}=>&children[index],_=>unreachable!()});
 let patch=XmlNodeDiff::Element(XmlElementDiff{name:None,children:None,attributes:Some(XmlAttributesDiff{added:if insert{vec![]}else{vec![XmlAttr{name:"r".into(),value:"B1".into()}]},removed:if insert{vec!["r".into()]}else{vec![]},order:if insert{vec![]}else{vec!["r".into()]},modified:vec![]})});
 let anchor=RetainedCloneRef{v:&patch,id:(32,0,std::ptr::from_ref(&patch) as usize,2)};
 let mut sources=BoundCompoundWorksheetAnchor{parent,structural:if insert{Structural::Insert(authored)}else{Structural::Remove(removed)},successor,anchor,structural_index:0,successor_index:index,issuer:retained_clone::Turn(1).issuer()};
 let structural=if insert{authored}else{removed};let mut clone=RetainedXmlChildrenClone{parent:parent.reference_identity(),output:Some(children.clone())};let mut allocation=Some(candidate_slot::WorksheetCandidateAllocation::new(1));let mut edit=None;
 if insert{WorksheetIndexedEdit::receive(parent,authored,&mut clone,&mut allocation,0,&mut edit,&mut effect(65536,100,1)).result.unwrap().unwrap();}else{WorksheetIndexedEdit::receive_removal(parent,removed,&mut clone,&mut allocation,0,&mut edit,&mut effect(65536,100,1)).result.unwrap().unwrap();}
 let mut edit=edit.unwrap();edit.prepare(parent,structural,&mut effect(65536,100,1)).result.unwrap();
 let mut driver=anchor_drive::WorksheetAnchorDrive::default();
 let (quote,_)=driver.preflight_quote().unwrap();assert!(driver.preflight(&sources,&mut edit,&mut effect(quote.copy_bytes.saturating_sub(1),100,1)).result.is_ok());assert!(driver.terminal_is_empty());assert!(driver.preflight(&sources,&mut edit,&mut effect(65536,100,2)).result.is_err());
 if cancel_at==1 { driver.preflight(&sources,&mut edit,&mut effect(65536,100,1)).result.unwrap(); }
 else {let mut ready=false;for _ in 0..64{let turn=driver.preflight(&sources,&mut edit,&mut effect(65536,100,1)).result.unwrap();if matches!(turn,RetainedCloneStep::Complete(_)){ready=true;break}}assert!(ready);}
 let mut answer=None;let mut loan=OriginalRetirementCloseLoan(1,PhantomData);
 if cancel_at!=1&&cancel_at!=3{
  let (_,work)=driver.commit_quote(&sources,65536,100).unwrap();assert!(work<=100);
  let mut initial=effect(65536,100,1);driver.drive_into(&sources,&mut edit,65536,100,&mut initial,indexed_edit::Reply(&mut answer,false),false,false,None).unwrap();assert!(answer.is_none());if !insert{assert_eq!(initial.done,u128::from(retained_attributes::RetainedXmlAttributeEdit::appended_attribute_work().unwrap()+1));}
  if cancel_at==2 { driver.drive_into(&sources,&mut edit,1,100,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),false,true,None).unwrap();assert!(matches!(answer.take(),Some(RetainedCloneStep::Progress(_)))); }
  if !insert{assert!(driver.drive_into(&sources,&mut edit,65536,100,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),true,false,None).is_err());assert!(answer.is_none());assert!(driver.drive_into(&sources,&mut edit,65536,100,&mut other_recovery(65536,100,1),indexed_edit::Reply(&mut answer,false),true,false,None).is_err());assert!(answer.is_none());}
  let original_anchor=sources.anchor;sources.anchor=RetainedCloneRef{v:&patch,id:(99,0,std::ptr::from_ref(&patch) as usize,2)};assert!(driver.drive_into(&sources,&mut edit,65536,100,&mut recovery(65536,100,1),indexed_edit::Reply(&mut answer,false),true,false,None).is_err());assert!(answer.is_none());sources.anchor=original_anchor;
  assert!(driver.drive_into(&sources,&mut edit,65536,100,&mut recovery(65536,100,2),indexed_edit::Reply(&mut answer,false),true,false,None).is_err());
  let mut resumed=if insert{recovery(65536,100,1)}else{exhausted_recovery(65536,1)};if !insert{assert_eq!(resumed.maximum_work_units(),100);assert_eq!(resumed.remaining_work_units().unwrap(),0)}driver.drive_into(&sources,&mut edit,65536,100,&mut resumed,indexed_edit::Reply(&mut answer,false),true,false,None).unwrap();match answer.take(){Some(RetainedCloneStep::Progress(p))=>if !insert{let projected=retained_attributes::RetainedXmlAttributeEdit::appended_attribute_demand().copy_bytes;let header=std::mem::size_of::<Option<(retained_clone::OriginalEffectInvocationIdentity,RetainedCloneProgress,u64)>>();assert_eq!(p.copied_bytes,projected+header);assert_eq!(resumed.done,0)},_=>panic!("native completion was not normalized")};
 }
 let closing=cancel_at!=0;let mut finished=false;
 for _ in 0..64{
  let (_,control)=driver.control(closing).unwrap();
  let selected=if control{Some(&mut loan)}else{None};
  let body=if closing{1}else{65536};
  driver.drive_into(&sources,&mut edit,body,100,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),false,closing,selected).unwrap();
  if answer.is_none(){assert!(control);driver.drive_into(&sources,&mut edit,body,100,&mut recovery(65536,100,1),indexed_edit::Reply(&mut answer,false),true,closing,Some(&mut loan)).unwrap();}
  match answer.take(){Some(RetainedCloneStep::Complete(_))=>{finished=true;break},Some(RetainedCloneStep::Progress(_))=>{},None=>panic!("pending reply was not recovered")}
 }
 assert!(finished&&driver.terminal_is_empty());assert_eq!(driver.applied(),cancel_at==0||cancel_at==2);
 edit.begin_close(parent,&mut effect(65536,100,1)).result.unwrap().unwrap();
 while let Some(mut close)=edit.retirement(parent,&effect(65536,100,1)).unwrap(){close.close_into(65536,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),false,None).unwrap();answer=None;}
 let mut returned=None;edit.handback_candidate(parent,&mut returned,&mut effect(65536,100,1)).result.unwrap().unwrap();
 let candidate=returned.unwrap();let candidate=candidate.as_ref().as_ref().unwrap();
 let XmlNode::Element{attrs,..}=&candidate[index]else{unreachable!()};
 let old=if insert{Some("B1")}else{None};let new=if insert{None}else{Some("B1")};
 assert_eq!(attrs.first().map(|attribute|attribute.value.as_str()),if cancel_at==0||cancel_at==2{new}else{old});
}
'''
# The real indexed output traversal, separate from the shaped native committer.
framework_cursor = Path("🧰️framework/🔨️modules/🌱️value/📋️list/🔺️edit/🦀️.rs").read_text()
framework_cursor = framework_cursor[framework_cursor.index("/// 🚚️ One original survivor/removal"):]
real_cursor = r'''
mod real_output_cursor {
 #[derive(Debug)]pub struct ValueError;fn invalid()->ValueError{ValueError}
 #[derive(Clone,Copy)]pub enum IndexedEditKind{Removed,Added}
 pub struct Entry{pub index:usize,pub ordinal:usize}
 pub struct Shape{pub base_len:usize}
 pub struct IndexedEditPlan{pub shape:Shape,pub removed:Vec<Entry>,pub added:Vec<Entry>}
 impl IndexedEditPlan{pub fn entries(&self,kind:IndexedEditKind)->Result<&[Entry],ValueError>{Ok(match kind{IndexedEditKind::Removed=>&self.removed,IndexedEditKind::Added=>&self.added})}pub fn output_len(&self)->Result<usize,ValueError>{Ok(self.shape.base_len-self.removed.len()+self.added.len())}}
 CURSOR_SOURCE
 pub fn check(index:usize,expected:&[&str]){let plan=IndexedEditPlan{shape:Shape{base_len:3},removed:vec![Entry{index,ordinal:0}],added:vec![Entry{index,ordinal:0}]};let original=["a","b","c"];let mut result=Vec::new();let mut cursor=IndexedOutputCursor::default();let(mut removed,mut added)=(0,0);loop{match cursor.next(&plan).unwrap(){IndexedOutputWork::Original{index}=>result.push(original[index]),IndexedOutputWork::Removed{index:actual}=>{assert_eq!(actual,index);removed+=1},IndexedOutputWork::Added{ordinal}=>{assert_eq!(ordinal,0);added+=1;result.push("new")},IndexedOutputWork::Complete=>break}cursor.advance(&plan).unwrap()}assert_eq!((removed,added),(1,1));assert_eq!(result,expected)}
}
'''.replace("CURSOR_SOURCE", framework_cursor)
for index in range(3):
    oracle = ET.fromstring("<row><c>a</c><c>b</c><c>c</c></row>")
    oracle[index] = ET.fromstring("<c>new</c>")
    values = repr([child.text for child in oracle]).replace(chr(39), chr(34))
    driver_law += f"\nfn real_replacement_oracle_{index}(){{real_output_cursor::check({index}, &{values});}}\n"
driver_law += real_cursor
replacement_law = r'''
fn replacement_candidate(index:usize,cancel_at:u8){
 use indexed_insertion::WorksheetIndexedEdit;
 use retained_clone::RetainedCloneRef;
 let cell=|text:&str|XmlNode::Element{attrs:vec![],children:vec![XmlNode::Text{text:text.into()}]};
 let root=XmlNode::Element{attrs:vec![],children:vec![cell("a"),cell("b"),cell("c")]};
 let parent=RetainedCloneRef{v:&root,id:(41,0,std::ptr::from_ref(&root) as usize,0)};
 let authored=cell("new");let addition=RetainedCloneRef{v:&authored,id:(42,0,std::ptr::from_ref(&authored) as usize,0)};
 let other=cell("foreign");let wrong=RetainedCloneRef{v:&other,id:(42,0,std::ptr::from_ref(&other) as usize,0)};
 let XmlNode::Element{children,..}=parent.get()else{unreachable!()};
 let mut capture=RetainedXmlChildrenClone{parent:parent.reference_identity(),output:Some(children.clone())};let mut allocation=Some(candidate_slot::WorksheetCandidateAllocation::new(1));let mut output=None;
 let birth=WorksheetIndexedEdit::birth_demand().copy_bytes;
 assert!(WorksheetIndexedEdit::receive_replacement(parent,addition,&mut capture,&mut allocation,index,&mut output,&mut effect(birth.saturating_sub(1),3,1)).result.unwrap().is_none());
 assert!(WorksheetIndexedEdit::receive_replacement(parent,addition,&mut capture,&mut allocation,children.len(),&mut output,&mut effect(birth,3,1)).result.is_err());assert!(WorksheetIndexedEdit::receive_replacement(parent,addition,&mut capture,&mut allocation,index,&mut output,&mut effect(birth,3,2)).result.is_err());let leaf=XmlNode::Text{text:"not-a-cell".into()};let leaf_ref=RetainedCloneRef{v:&leaf,id:(43,0,std::ptr::from_ref(&leaf) as usize,0)};assert!(WorksheetIndexedEdit::receive_replacement(parent,leaf_ref,&mut capture,&mut allocation,index,&mut output,&mut effect(birth,3,1)).result.is_err());let invalid=XmlNode::Element{attrs:vec![],children:vec![leaf.clone()]};let invalid_parent=RetainedCloneRef{v:&invalid,id:(44,0,std::ptr::from_ref(&invalid) as usize,0)};let mut invalid_clone=RetainedXmlChildrenClone{parent:invalid_parent.reference_identity(),output:Some(vec![leaf])};let mut invalid_slot=Some(candidate_slot::WorksheetCandidateAllocation::new(1));assert!(WorksheetIndexedEdit::receive_replacement(invalid_parent,addition,&mut invalid_clone,&mut invalid_slot,0,&mut None,&mut effect(birth,3,1)).result.is_err());assert!(output.is_none()&&capture.output.is_some());
 WorksheetIndexedEdit::receive_replacement(parent,addition,&mut capture,&mut allocation,index,&mut output,&mut effect(birth,3,1)).result.unwrap().unwrap();let mut edit=output.unwrap();
 assert!(edit.prepare(parent,wrong,&mut effect(65536,100,1)).result.is_err());
 assert!(matches!(edit.prepare(parent,addition,&mut effect(65536,100,1)).result.unwrap(),IndexedEditStep::Progress(_)));
 assert!(edit.commit_parts(parent,addition,&effect(65536,100,1)).is_err());
 assert!(matches!(edit.prepare(parent,addition,&mut effect(65536,100,1)).result.unwrap(),IndexedEditStep::Admitted(_)));
 let mut answer=None;let mut loan=OriginalRetirementCloseLoan(1,PhantomData);
 if cancel_at!=1{
  edit.commit_parts(parent,addition,&effect(65536,100,1)).unwrap().advance_into(65536,100,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),false,None).unwrap();assert!(answer.is_none());
  assert!(edit.begin_close(parent,&mut effect(65536,100,1)).result.unwrap().is_none());
  assert!(edit.commit_parts(parent,wrong,&effect(65536,100,1)).is_err());
  edit.commit_parts(parent,addition,&effect(65536,100,1)).unwrap().advance_into(65536,100,&mut recovery(65536,100,1),indexed_edit::Reply(&mut answer,false),true,None).unwrap();assert!(matches!(answer.take(),Some(RetainedCloneStep::Complete(_))));
 }
 edit.begin_close(parent,&mut effect(65536,100,1)).result.unwrap().unwrap();
 if cancel_at!=1{for recover in [false,true]{let mut close=edit.retirement(parent,&effect(65536,100,1)).unwrap().unwrap();close.close_into(65536,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),recover,Some(&mut loan)).unwrap();}}
 if let Some(mut close)=edit.retirement(parent,&effect(65536,100,1)).unwrap(){close.close_into(65536,&mut effect(65536,100,1),indexed_edit::Reply(&mut answer,false),false,None).unwrap();}
 let mut returned=None;edit.handback_candidate(parent,&mut returned,&mut effect(65536,100,1)).result.unwrap().unwrap();let returned=returned.unwrap();let candidate=returned.as_ref().as_ref().unwrap();
 let labels:Vec<&str>=candidate.iter().map(|node|match node{XmlNode::Element{children,..}=>match &children[0]{XmlNode::Text{text}=>text.as_str(),_=>unreachable!()},_=>unreachable!()}).collect();
 let original:Vec<&str>=children.iter().map(|node|match node{XmlNode::Element{children,..}=>match &children[0]{XmlNode::Text{text}=>text.as_str(),_=>unreachable!()},_=>unreachable!()}).collect();assert_eq!(original,vec!["a","b","c"]);let mut expected=vec!["a","b","c"];if cancel_at!=1{expected[index]="new"}assert_eq!(labels,expected);if index==1&&cancel_at!=1{assert_eq!(labels,REPLACED_ORACLE);}
}
'''
driver_law += replacement_law.replace("REPLACED_ORACLE", repr(replacement_expected).replace(chr(39), chr(34)))
program = program.replace("fn main(){", driver_law + "\nfn main(){ for insert in [false,true] { for cancel in 0..4 { driver_candidate(insert,cancel); } } for index in 0..3 { for cancel in 0..2 { replacement_candidate(index,cancel); } } real_replacement_oracle_0();real_replacement_oracle_1();real_replacement_oracle_2();", 1)
assert "self.selected_max=Some(maximum)" in program
assert "assert_eq!(self.selected_max,Some(maximum))" in program
assert "exhausted_recovery(65536,1)" in program

with tempfile.TemporaryDirectory(prefix="indexed-insertion-", dir=ticket / "🗑️generated") as directory:
    directory = Path(directory)
    source = directory / "main.rs"
    source.write_text(host + program.replace("Element{children:vec!", "Element{attrs:vec![],children:vec!").replace("Element{children}", "Element{children,..}"))
    exe = directory / "law"
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(source), "-o", str(exe)], check=True, timeout=30)
    output = subprocess.run([str(exe)], capture_output=True, text=True, timeout=15)
    if output.returncode:
        import re
        line = re.search(r'main.rs:(\d+):', output.stderr)
        if line:
            print(source.read_text().splitlines()[int(line[1]) - 1])
        print(output.stderr)
        output.check_returncode()
print("Actual worksheet insertion and removal kept private candidate custody, closed children in order, and returned original or staged rows through paid handback and swap.")

print("Compound insertion/removal cases held structural commit until exact successor anchor handback and kept canceled candidate private.")

print("Actual anchor driver covered eight shaped native commit, recovery and cancellation tracks.")

print("Six replacement and cancellation tracks matched the independent ElementTree middle-cell oracle.")
print("Actual indexed output cursor preserved replacement ordering for all three ElementTree oracles.")
