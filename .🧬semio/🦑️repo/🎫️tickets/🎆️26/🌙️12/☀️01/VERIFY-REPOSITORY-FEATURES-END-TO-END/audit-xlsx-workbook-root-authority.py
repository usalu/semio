"""🧪 Exercise actual source-bound workbook calculation proof."""
from pathlib import Path
import runpy
import subprocess
import tempfile
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-calculation-cursor.py"))
authority=next(Path("✏️s").rglob("workbook-root-authority.rs")).resolve()
child=authority.with_name("workbook-child-diff.rs")
import ast
parsed=ast.parse((ticket/"audit-xlsx-calculation-cursor.py").read_text())
assignment=next(n for n in parsed.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="s" for t in n.targets))
original=max((n.value for n in ast.walk(assignment.value) if isinstance(n,ast.Constant) and isinstance(n.value,str)),key=len)
h=original.split("fn main(){",1)[0].replace("#[derive(Clone)]","#[derive(Clone,Debug,PartialEq)]")
h=h.replace("pub mod schema { pub mod snapshot", "pub mod schema { pub mod diff {use super::snapshot::XmlNode; #[derive(Default)]pub struct XmlDiff{pub prolog:Option<()>,pub epilog:Option<()>,pub declaration:Option<()>,pub doctype:Option<()>,pub root:Option<XmlNodeDiff>} pub enum XmlNodeDiff{Element(XmlElementDiff),Replace{node:Option<XmlNode>}} #[derive(Default)]pub struct XmlElementDiff{pub name:Option<String>,pub attributes:Option<()>,pub children:Option<XmlChildrenDiff>} #[derive(Default)]pub struct XmlChildrenDiff{pub added:Vec<XmlChildAdded>,pub modified:Vec<XmlChildModified>,pub removed:Vec<usize>} pub struct XmlChildAdded{pub index:usize,pub item:XmlNode} pub struct XmlChildModified{pub index:usize,pub diff:XmlNodeDiff}} pub mod snapshot",1)
h=h.replace('use actual::{CalculationChildrenCursor,CalculationChildren};','pub mod workbook_children {pub use crate::actual::{CalculationChildrenCursor,CalculationAuthoredNameCursor};} use actual::{CalculationChildrenCursor,CalculationChildren};',1)
h+=r'''
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_workbook_selection;
extern crate self as semio_framework_value_edit;
#[derive(Clone,Copy)]pub enum IndexedEditKind{Added,Modified,Removed}
mod sparse_swap{pub enum WorksheetChildrenTarget{Root{part:usize}}}
mod authored_insertion{
 use super::*;pub struct BoundWorksheetEdit<'a,'b>{pub parent:retained_clone::RetainedCloneRef<'a,XmlNode>,pub node:retained_clone::RetainedCloneRef<'b,XmlNode>,pub kind:IndexedEditKind,pub target:sparse_swap::WorksheetChildrenTarget,pub index:usize,pub(crate) issuer:u8,pub progress:RetainedCloneProgress}
}

#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
impl RetainedCloneProgress{fn saturating_add(self,b:Self)->Self{Self{copied_items:self.copied_items+b.copied_items,copied_bytes:self.copied_bytes+b.copied_bytes}}}
#[derive(Debug)]pub struct ValueError;impl ValueError{fn invariant(_:&str)->Self{Self}fn retained_progress(&self)->RetainedCloneProgress{Default::default()}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
pub struct RetainedAllocationEffect<'a>{work:u64,done:u128,issuer:u8,grant:usize,p:std::marker::PhantomData<&'a()>}
impl RetainedAllocationEffect<'_>{fn performed_work(&self)->u128{self.done}fn work_source_turn(&self)->Option<retained_clone::Turn>{Some(retained_clone::Turn(self.issuer))}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}fn grant(&self)->usize{self.grant}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.work{return Ok(false)}self.work-=n;self.done+=n as u128;Ok(true)}}
pub mod retained_clone{
 use super::*;pub type OriginalSourceTurnIssuerIdentity=u8;pub struct Turn(pub u8);impl Turn{pub fn issuer(self)->u8{self.0}}
 pub fn retained_clone_grant_admits(g:usize,d:RetirementDemand)->bool{g>=d.copy_bytes}
 pub struct RetainedCloneRef<'a,T>{pub v:&'a T,pub id:(u64,usize,usize,usize)}impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.v}pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}pub fn source_identity(self)->u64{self.id.0}pub fn try_project<U,E,F>(self,field:usize,f:F)->Result<RetainedCloneRef<'a,U>,E> where F:for<'s> FnOnce(&'s T)->Result<&'s U,E>{let v=f(self.v)?;Ok(RetainedCloneRef{v,id:(self.id.0,field,v as *const U as usize,0)})}}
}
pub mod workbook_source{
 use super::*;use retained_clone::RetainedCloneRef;
 pub fn projection_quote<S,T>()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:8,depth:1},2))}
 pub fn project_store_field<'a,S,T>(source:RetainedCloneRef<'a,S>,field:usize,effect:&mut RetainedAllocationEffect<'_>,read:impl FnOnce(&'a S)->Result<&'a T,ValueError>)->Result<Option<(RetainedCloneRef<'a,T>,RetainedCloneProgress)>,ValueError>{
  if effect.grant()<8||effect.remaining_work_units()?<2{return Ok(None)}effect.performed(2)?;let value=read(source.get())?;Ok(Some((RetainedCloneRef{v:value,id:(source.id.0,field,value as *const _ as usize,0)},RetainedCloneProgress{copied_items:1,copied_bytes:8})))
 }
 pub trait WorkbookXmlPart{fn part_path(&self)->&str;fn root_element(&self)->Option<&XmlNode>;}
 pub trait WorkbookPartStorage{type Part:WorkbookXmlPart;fn xml_part_at(&self,index:usize)->Option<&Self::Part>;}
 pub struct WorkbookPart<'a,P>{pub index:usize,pub part:RetainedCloneRef<'a,P>,pub root:RetainedCloneRef<'a,XmlNode>,pub issuer:u8}
 impl<'a,P> WorkbookPart<'a,P>{pub fn index(&self)->usize{self.index}pub fn part(&self)->RetainedCloneRef<'a,P>{self.part}pub fn root(&self)->RetainedCloneRef<'a,XmlNode>{self.root}pub fn issued_by(&self,i:u8)->bool{self.issuer==i}}
}
#[path="CHILD"] mod workbook_child_diff;
#[path="AUTHORITY"] mod workbook_root_authority;
use workbook_source::*;use retained_clone::RetainedCloneRef;use schema::diff::*;
use workbook_root_authority::{WorkbookPhysicalDiff,WorkbookPhysicalProof as P,WorkbookPhysicalEdit as E};
struct Part{path:String,root:XmlNode}impl WorkbookXmlPart for Part{fn part_path(&self)->&str{&self.path}fn root_element(&self)->Option<&XmlNode>{Some(&self.root)}}
struct Snapshot{part:Part}impl WorkbookPartStorage for Snapshot{type Part=Part;fn xml_part_at(&self,i:usize)->Option<&Part>{(i==0).then_some(&self.part)}}
struct Diff{path:String,doc:XmlDiff,pure:bool}impl WorkbookPhysicalDiff for Diff{fn single_workbook_document(&self)->Option<(&str,&XmlDiff)>{self.pure.then_some((&self.path,&self.doc))}}
fn fx(work:u64,issuer:u8,grant:usize)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{work,done:0,issuer,grant,p:std::marker::PhantomData}}
fn rf<'a,T>(v:&'a T,source:u64)->RetainedCloneRef<'a,T>{RetainedCloneRef{v,id:(source,0,v as *const _ as usize,0)}}
fn diff(path:&str,children:XmlChildrenDiff)->Diff{Diff{path:path.into(),pure:true,doc:XmlDiff{root:Some(XmlNodeDiff::Element(XmlElementDiff{children:Some(children),..Default::default()})),..Default::default()}}}
fn drive(snapshot:&Snapshot,diff:&Diff,expect:Option<E>){
 let snap=rf(snapshot,1);let source=rf(diff,2);let document=rf(&diff.doc,2);
 let part=WorkbookPart{index:0,part:rf(&snapshot.part,1),root:rf(&snapshot.part.root,1),issuer:7};
 let mut owner=None;let b=P::birth_demand().copy_bytes;
 assert!(P::receive(snap,source,document,&part,&mut owner,&mut fx(2,7,b-1)).result.unwrap().is_none());
 P::receive(snap,source,document,&part,&mut owner,&mut fx(2,7,b)).result.unwrap();
 let mut accepted=false;
 for _ in 0..4000 {let proof=owner.as_mut().unwrap();let q=P::advance_demand().copy_bytes;
  assert!(proof.advance(snap,source,document,&part,&mut fx(2,8,q)).result.is_err());
  assert!(proof.advance(snap,source,document,&part,&mut fx(1,7,q)).result.unwrap().is_none());
  match proof.advance(snap,source,document,&part,&mut fx(2,7,q)).result {
   Ok(_)=>if let Some((index,edit))=proof.ready_for(snap,source,document,&part,&fx(1,7,q)).unwrap(){assert_eq!(index,0);assert_eq!(Some(edit),expect);
    let (pd,pw)=proof.children_projection_quote().unwrap();
    assert!(proof.project_children(snap,source,document,&part,&mut fx(pw-1,7,pd.copy_bytes)).result.unwrap().is_none());
    let (old,new,_)=proof.project_children(snap,source,document,&part,&mut fx(pw,7,pd.copy_bytes)).result.unwrap().unwrap();
    assert_eq!(old.is_some(),!matches!(edit,E::Insert(_)));assert_eq!(new.is_some(),!matches!(edit,E::Remove(_)));
    let quoted=proof.with_quote_bound(snap,source,document,&part,|bound|Ok(bound.index)).unwrap();
    assert_eq!(quoted,match edit{E::Insert(i)|E::Replace(i)|E::Remove(i)=>i});
    let (bd,bw)=proof.bind_demand().unwrap();
    assert!(proof.bind(snap,source,document,&part,&mut fx(bw-1,7,bd.copy_bytes)).result.unwrap().is_none());
    let bound=proof.bind(snap,source,document,&part,&mut fx(bw,7,bd.copy_bytes)).result.unwrap().unwrap();
    assert_eq!(bound.index,match edit{E::Insert(i)|E::Replace(i)|E::Remove(i)=>i});
    assert!(std::ptr::eq(bound.parent.get(),&snapshot.part.root));
    accepted=true;break},
   Err(_)=>{assert_eq!(expect,None);break}
  }
 }
 assert_eq!(accepted,expect.is_some());let q=P::close_demand().copy_bytes;
 assert!(P::close(&mut owner,&mut fx(1,8,q)).result.is_err());assert!(P::close(&mut owner,&mut fx(1,7,q-1)).result.unwrap().is_none());
 P::close(&mut owner,&mut fx(1,7,q)).result.unwrap();assert!(owner.is_none());
}
fn main(){
 let root=e("workbook",vec![a("xmlns",SML_NS)],vec![e("sheets",vec![],vec![]),e("calcPr",vec![],vec![])]);
 let snapshot=Snapshot{part:Part{path:"xl/book.xml".into(),root}};
 drive(&snapshot,&diff("xl/book.xml",XmlChildrenDiff{removed:vec![1],..Default::default()}),Some(E::Remove(1)));
 let d=diff("xl/book.xml",XmlChildrenDiff{removed:vec![1],..Default::default()});
 let other=diff("xl/book.xml",XmlChildrenDiff{removed:vec![1],..Default::default()});
 let part=WorkbookPart{index:0,part:rf(&snapshot.part,1),root:rf(&snapshot.part.root,1),issuer:7};let mut owner=None;
 assert!(P::receive(rf(&snapshot,1),rf(&d,2),rf(&other.doc,2),&part,&mut owner,&mut fx(2,7,P::birth_demand().copy_bytes)).result.is_err());
 let foreign=WorkbookPart{index:0,part:rf(&snapshot.part,1),root:rf(&snapshot.part.root,1),issuer:8};
 assert!(P::receive(rf(&snapshot,1),rf(&d,2),rf(&d.doc,2),&foreign,&mut owner,&mut fx(2,7,P::birth_demand().copy_bytes)).result.is_err());

 drive(&snapshot,&diff("xl/evil.xml",XmlChildrenDiff{removed:vec![1],..Default::default()}),None);
 drive(&snapshot,&diff("xl/book.xml",XmlChildrenDiff{removed:vec![0],..Default::default()}),None);
 let replacement=e("calcPr",vec![],vec![]);
 drive(&snapshot,&diff("xl/book.xml",XmlChildrenDiff{modified:vec![XmlChildModified{index:1,diff:XmlNodeDiff::Replace{node:Some(replacement)}}],..Default::default()}),Some(E::Replace(1)));
 let invalid=e("evil",vec![],vec![]);
 drive(&snapshot,&diff("xl/book.xml",XmlChildrenDiff{modified:vec![XmlChildModified{index:1,diff:XmlNodeDiff::Replace{node:Some(invalid)}}],..Default::default()}),None);
 let empty=Snapshot{part:Part{path:"xl/book.xml".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("sheets",vec![],vec![])])}};
 drive(&empty,&diff("xl/book.xml",XmlChildrenDiff{added:vec![XmlChildAdded{index:1,item:e("calcPr",vec![],vec![])}],..Default::default()}),Some(E::Insert(1)));
 drive(&snapshot,&diff("xl/book.xml",XmlChildrenDiff{added:vec![XmlChildAdded{index:1,item:e("calcPr",vec![],vec![])}],..Default::default()}),None);
 let duplicate=Snapshot{part:Part{path:"xl/book.xml".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![]),e("calcPr",vec![],vec![])])}};
 drive(&duplicate,&diff("xl/book.xml",XmlChildrenDiff{removed:vec![0],..Default::default()}),None);

}
'''.replace("CHILD",str(child)).replace("AUTHORITY",str(authority))
h=h.replace("VOCAB",str(base["b"])).replace("SOURCE",str(base["a"]))
if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
     src=Path(d)/"law.rs";src.write_text(h)
     subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
     subprocess.run([str(Path(d)/"law")],check=True)
    print("actual root authority and namespace cursors passed source/path/QName and issuer laws")
