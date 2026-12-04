"""🧪 Exercise paid workbook part discovery using real relationship and path cursors."""
from pathlib import Path
import json
import posixpath
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
schema = base / "🧬️schema"
source = schema / "📘️workbook-selection/workbook-source.rs"
draft = schema / "🧬️mutations/🧳️retained-calculation/draft-source.rs"
address = (schema / "📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs").read_text()
zip = next(p for p in base.parents if p.name.endswith("xlsx")).with_name("🎒️zip")
target = zip / "📦️opc/🔗️relationships/🧭️target/🦀️.rs"
cases = json.loads((ticket / "xlsx-calculation-workbook-source.json").read_text())

def extract(name):
    start = address.rfind("#[derive", 0, address.index(f"pub struct {name}"))
    end = address.index("\n}\n", address.index(f"impl {name}")) + 2
    return address[start:end]

def q(value):
    return json.dumps(value, ensure_ascii=False)

def case_source(case):
    targets = ", ".join(f"({q(kind)},{q(value)})" for kind, value in case["targets"])
    paths = ", ".join(map(q, case["parts"]))
    rootless = str(case.get("rootless", False)).lower()
    error = case.get("error")
    expect = f"Err({q(error)})" if error else f"Ok({q(case['workbook'])})"
    primary = next((value for kind, value in case["targets"] if kind == "transitional"), None)
    if primary is None:
        primary = next((value for kind, value in case["targets"] if kind == "strict"), None)
    resolved = None if primary is None else primary[1:] if primary.startswith("/") else posixpath.normpath(primary)
    stored = None if resolved is None else resolved.lstrip("/")
    assert case.get("workbook") == (stored if stored in case["parts"] and not case.get("rootless") else None)
    normalized = f"Some({q(resolved)})" if resolved is not None else "None"
    return f"verify(&[{targets}], &[{paths}], {rootless}, {normalized}, {expect});"

support = r'''
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_workbook_selection;
extern crate self as semio_s_artifact_stdio_zip_opc;
extern crate self as semio_framework_value;
use std::marker::PhantomData;

#[derive(Clone,Copy,Debug,Default)]
pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default)]
pub struct RetainedCloneProgress {pub copied_bytes:usize,pub copied_items:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
impl RetainedCloneProgress {
 pub fn saturating_add(self,b:Self)->Self{Self{copied_bytes:self.copied_bytes+b.copied_bytes,copied_items:self.copied_items+b.copied_items,retained_capacity_bytes:self.retained_capacity_bytes+b.retained_capacity_bytes,released_bytes:self.released_bytes+b.released_bytes}}
}
#[derive(Debug)] pub struct ValueError(&'static str,RetainedCloneProgress);
pub enum ValueRefusalKind{InvalidValue}
impl ValueError {
 pub fn invariant(s:&'static str)->Self{Self(s,Default::default())}
 pub fn literal(_:ValueRefusalKind,s:&'static str)->Self{Self(s,Default::default())}
 pub fn with_retained_progress(self,progress:RetainedCloneProgress)->Self{Self(self.0,progress)}
}
pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum OriginalEffectCallbackMode{Receive,Recover,Recorded}
#[derive(Clone,Copy,Eq,PartialEq)]
pub struct OriginalEffectInvocationIdentity(u64,Issuer);
pub struct Invocation{identity:OriginalEffectInvocationIdentity,mode:OriginalEffectCallbackMode}
impl Invocation{
 pub fn mode(&self)->OriginalEffectCallbackMode{self.mode}
 pub fn source_turn(&self)->Option<Issuer>{Some(self.identity.1)}
 pub fn identity(&self)->OriginalEffectInvocationIdentity{self.identity}
}
pub struct RetainedAllocationEffect<'a>{work:u64,done:u128,issuer:u64,grant:usize,actual:Option<usize>,inv:Option<Invocation>,p:PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{
 pub fn performed_work(&self)->u128{self.done}
 pub fn invocation(&self)->Option<&Invocation>{self.inv.as_ref()}
 pub fn work_source_turn(&self)->Option<Issuer>{Some(Issuer(self.issuer,1))}
 pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}
 pub fn grant(&self)->usize{self.grant}
 pub fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
 pub fn performed(&mut self,w:u64)->Result<bool,ValueError>{if w>self.work{return Ok(false)}self.work-=w;self.done+=u128::from(w);Ok(true)}
}
#[derive(Clone,Copy,Eq,PartialEq)]
pub struct Issuer(u64,u64);
impl Issuer{pub fn issuer(&self)->u64{self.0}}
pub mod native_decoding {
 use super::*;
 pub fn allocate_empty_vec<T>(n:usize, actual:&mut Option<usize>)->Result<Vec<T>,ValueError>{
  if actual.is_some(){return Err(ValueError::invariant("native backing attempt is occupied"));}let output=Vec::with_capacity(n);*actual=Some(n*std::mem::size_of::<T>());Ok(output)
 }
}
pub mod retained_clone {
 use super::*;
 pub use super::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity};
 pub type OriginalSourceTurnIssuerIdentity=u64;
 pub fn retained_clone_grant_admits(grant:usize,d:RetirementDemand)->bool{grant>=d.copy_bytes.max(d.capacity_bytes).max(d.release_bytes)}
 pub struct RetainedCloneRef<'a,T>{pub data:&'a T,pub id:(u64,usize,usize,usize)}
 impl<T> Copy for RetainedCloneRef<'_,T>{}
 impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<'a,T> RetainedCloneRef<'a,T>{
  pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}
  pub fn get(self)->&'a T{self.data}
  pub fn projection_demand<U>()->RetirementDemand{RetirementDemand{copy_bytes:32,depth:1,..Default::default()}}
  pub fn projection_work_demand(w:u64)->Result<u64,ValueError>{Ok(w+5)}
  pub fn try_project<U,E,F:for<'source> FnOnce(&'source T)->Result<&'source U,E>>(self,field:usize,f:F)->Result<RetainedCloneRef<'a,U>,E> {
   let data=f(self.data)?;
   Ok(RetainedCloneRef{data,id:(self.id.0,self.data as *const T as usize,data as *const U as usize,field)})
  }
  pub fn project_paid<U,F:FnOnce(&'a T)->RetainedWorkOutcome<&'a U>>(self,field:usize,_:u64,w:u64,g:usize,f:F)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,U>,RetainedCloneProgress)>> {
   if w<6||g<32{return RetainedWorkOutcome{result:Ok(None),work:0}}
   let value=f(self.data);
   RetainedWorkOutcome{result:value.result.map(|data|Some((RetainedCloneRef{data,id:(self.id.0,self.data as *const T as usize,data as *const U as usize,field)},RetainedCloneProgress{copied_bytes:32,..Default::default()}))),work:value.work+5}
  }
 }
}
#[path=TARGET] mod relationship_target;
pub mod opc {pub use crate::{OpcPackage,relationship_target::RelationshipTargetCursor};}
pub const REL_TYPE_OFFICE_DOCUMENT:&str="transitional";
pub const REL_TYPE_OFFICE_DOCUMENT_STRICT:&str="strict";
mod schema {pub mod snapshot{#[derive(Clone)] pub struct XmlNode(pub u8);}}
use schema::snapshot::XmlNode;
#[derive(Clone)] pub struct XlsxXmlPart{pub path:String,pub document:Document}
#[derive(Clone)] pub struct Document{pub root:Option<XmlNode>}
#[derive(Clone)] pub struct XlsxSnapshot{pub opc:OpcPackage,pub xml_parts:Vec<XlsxXmlPart>}
pub trait XmlPartPaths {fn part_path_at(&self,index:usize)->Option<&str>;}
impl core_workbook_source::WorkbookPartStorage for XlsxSnapshot {
 type Part=XlsxXmlPart;
 fn opc_package(&self)->&OpcPackage{&self.opc}
 fn xml_part_at(&self,index:usize)->Option<&Self::Part>{self.xml_parts.get(index)}
}
impl core_workbook_source::WorkbookXmlPart for XlsxXmlPart {
 fn part_path(&self)->&str{&self.path}
 fn root_element(&self)->Option<&XmlNode>{self.document.root.as_ref()}
}

#[derive(Clone)] pub struct OpcPackage{pub relationships:Groups}
#[derive(Clone)] pub struct Groups(Vec<(String, Vec<Relationship>)>);
impl Groups{pub fn groups(&self)->impl Iterator<Item=(&String,&Vec<Relationship>)>{self.0.iter().map(|(a,b)|(a,b))}}
#[derive(Clone)] pub struct Relationship{rel_type:String,target:String}
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
 pub mod snapshot {pub use crate::{XlsxSnapshot,XlsxXmlPart};}
}}}}}
'''

checks = r'''
#[path=OWNER] mod core_workbook_source;
mod workbook_source {
 pub use crate::core_workbook_source::{StoreWorkbookSource,WorkbookSourceStep,project_store_field,projection_quote};
 pub type WorkbookPart<'a>=crate::core_workbook_source::WorkbookPart<'a,crate::XlsxXmlPart>;
}
#[path=DRAFT] mod draft_source;
use workbook_source::{StoreWorkbookSource,WorkbookSourceStep,WorkbookPart};
use draft_source::{CalculationDraftBinding,CalculationMutationFields,CalculationMutationSource};
use retained_clone::RetainedCloneRef;
fn fx(work:u64,issuer:u64,grant:usize)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{work,done:0,issuer,grant,actual:None,inv:None,p:PhantomData}}
struct Mutation { path:String,node:Option<XmlNode>,index:Option<usize> }
impl CalculationMutationSource for Mutation {
 fn calculation_fields(&self)->Option<CalculationMutationFields<'_>>{Some(CalculationMutationFields{path:&self.path,node:self.node.as_ref(),index:self.index})}
}
fn check_draft(workbook:&WorkbookPart<'_>,foreign_workbook:&WorkbookPart<'_>,path:&str){
 for (name,valid) in [(path.to_string(),true),(format!("wrong/{path}"),false),(format!("z{}", &path[1..]),false)] {
  for authored in [false,true] {
   let draft=Mutation{path:name.clone(),node:authored.then_some(XmlNode(7)),index:Some(3)};
   let original=RetainedCloneRef{data:&draft,id:(9,0,0,0)};
   let foreign=RetainedCloneRef{data:&draft,id:(10,0,0,0)};
   let mut bound=None;
   assert!(CalculationDraftBinding::receive(original,workbook,&mut bound,&mut fx(1,2,usize::MAX)).result.is_err());
   assert!(CalculationDraftBinding::receive(original,workbook,&mut bound,&mut fx(0,1,usize::MAX)).result.unwrap().is_none());
   CalculationDraftBinding::receive(original,workbook,&mut bound,&mut fx(1,1,usize::MAX)).result.unwrap().unwrap();
   let owner=bound.as_mut().unwrap();
   assert!(owner.advance(foreign,workbook,1,&mut fx(1,1,usize::MAX)).result.is_err());
   assert!(owner.advance(original,foreign_workbook,1,&mut fx(1,1,usize::MAX)).result.is_err());
   assert!(owner.advance(original,workbook,1,&mut fx(1,2,usize::MAX)).result.is_err());
   assert!(owner.authored(original,workbook,&mut fx(6,1,usize::MAX)).result.is_err());
   let ready=(0..128).find_map(|_|match owner.advance(original,workbook,2,&mut fx(2,1,usize::MAX)).result {
    Ok(Some((true,_)))=>Some(true),
    Ok(_)=>None,
    Err(error)=>{assert_eq!(error.0,"calculation properties require the workbook part");Some(false)}
   }).expect("bounded path proof");
   assert_eq!(ready,valid);
   if ready {
    assert_eq!(owner.intent(original,workbook,&fx(0,1,0)).unwrap(),(authored,Some(3)));
    assert!(owner.path(original,foreign_workbook,&mut fx(6,1,usize::MAX)).result.is_err());
    let denied=owner.path(original,workbook,&mut fx(5,1,usize::MAX));
    assert!(denied.result.unwrap().is_none()&&denied.work==0);
    let issued=owner.path(original,workbook,&mut fx(6,1,usize::MAX)).result.unwrap().unwrap().0;
    assert!(std::ptr::eq(issued.get(),&workbook.part().get().path));
    let node=owner.authored(original,workbook,&mut fx(6,1,usize::MAX)).result.unwrap().map(|(node,_)|node.get());
    assert_eq!(node.is_some(),authored);
    if let Some(node)=node{assert!(std::ptr::eq(node,draft.node.as_ref().unwrap()));}
   }
   assert!(CalculationDraftBinding::retire(&mut bound,&mut fx(1,1,usize::MAX)).result.unwrap().is_some());
   assert!(bound.is_none());
  }
 }
}
fn action(work:u64,grant:usize,action:u64,issuer:u64,turn:u64,mode:OriginalEffectCallbackMode)->RetainedAllocationEffect<'static>{
 let mut effect=fx(work,issuer,grant);
 effect.inv=Some(Invocation{identity:OriginalEffectInvocationIdentity(action,Issuer(issuer,turn)),mode});
 effect
}
fn verify(targets:&[(&str,&str)],parts:&[&str],rootless:bool,normalized:Option<&str>,expected:Result<&str,&str>){
 let source=XlsxSnapshot{opc:OpcPackage{relationships:Groups(vec![(String::new(),targets.iter().map(|(kind,target)|Relationship{rel_type:(*kind).into(),target:(*target).into()}).collect())])},
    xml_parts:parts.iter().map(|path|XlsxXmlPart{path:(*path).into(),document:Document{root:(!rootless).then_some(XmlNode(0))}}).collect()};
 let s=RetainedCloneRef{data:&source,id:(1,0,0,0)};
 let impostor=RetainedCloneRef{data:&source,id:(2,0,0,0)};
 for max in [1,2,7,128]{for cut in (0..100).chain(std::iter::once(10000)){
  let mut owner=None;
  assert!(StoreWorkbookSource::receive(s,&mut owner,&mut fx(0,1,usize::MAX)).result.unwrap().is_none());
  StoreWorkbookSource::receive(s,&mut owner,&mut fx(1,1,usize::MAX)).result.unwrap().unwrap();
  let active=owner.as_mut().unwrap();
  assert!(active.advance(impostor,max,&mut fx(128,1,usize::MAX)).result.is_err());
  assert!(active.advance(s,max,&mut fx(128,2,usize::MAX)).result.is_err());
  let mut reserved=0;
  let mut checked=false;
   let mut observed_path=false;
  for _ in 0..cut {
    if active.normalization_complete() {
     let zero=fx(0,1,0);
     assert_eq!(active.normalized_path(s,&zero).unwrap(),normalized.unwrap().as_bytes());
     assert_eq!(zero.performed_work(),0);
     assert!(active.normalized_path(impostor,&zero).is_err());
     assert!(active.normalized_path(s,&fx(0,2,0)).is_err());
     observed_path=true;
    }
   let (demand,work)=active.quote(s,max).unwrap();
   let refused=active.advance(s,max,&mut fx(work,1,0));
   assert_eq!(refused.work,0);
   if demand.capacity_bytes!=0 {
    let mut occupied=fx(work,1,usize::MAX);occupied.actual=Some(1);
    let refused=active.advance(s,max,&mut occupied);
    let error=refused.result.unwrap_err();
    assert!(error.0.contains("occupied"));
    assert_eq!((error.1.retained_capacity_bytes,error.1.released_bytes),(0,0));
    assert_eq!(active.quote(s,max).unwrap().0.capacity_bytes,demand.capacity_bytes);
   }
   let turn=active.advance(s,max,&mut fx(work,1,usize::MAX));
   assert!(turn.work<=u128::from(work));
   match turn.result {
    Ok((step,p))=>{reserved+=p.retained_capacity_bytes;if step!=WorkbookSourceStep::Ready{continue}
      let absent=active.project(s,&mut fx(11,1,usize::MAX));assert!(absent.result.unwrap().is_none()&&absent.work==0);
      let view=active.project(s,&mut fx(12,1,usize::MAX)).result.unwrap().unwrap().0;
      assert_eq!(Ok(view.part().get().path.as_str()),expected);
      assert!(std::ptr::eq(view.root().get(),source.xml_parts[view.index()].document.root.as_ref().unwrap()));
      if cut==10000{
        use OriginalEffectCallbackMode::{Receive,Recover,Recorded};
        let (demand,work)=StoreWorkbookSource::projection_action_quote::<XlsxSnapshot>().unwrap();
        assert_eq!(active.with_quote_part(s, |part| Ok(part.root().reference_identity())).unwrap(),view.root().reference_identity());
        assert!(active.with_quote_part(impostor, |_| Ok(())).is_err());
        assert!(active.project_action(s,&mut fx(work,1,demand.copy_bytes)).result.is_err());
        for (maximum,bytes) in [(work-1,demand.copy_bytes),(work,demand.copy_bytes-1)] {
         let refused=active.project_action(s,&mut action(maximum,bytes,10,1,1,Receive));
         assert_eq!(refused.work,0);
         assert!(refused.result.unwrap().is_none());
        }
        let paid=active.project_action(s,&mut action(work,demand.copy_bytes,10,1,1,Receive));
        assert_eq!(paid.work,u128::from(work));
        let (issued,receipt,progress)=paid.result.unwrap().unwrap();
        assert_eq!(progress.copied_bytes,demand.copy_bytes);
        let zero=action(0,0,10,1,1,Recover);
        let reissued=active.recover_project_action(s,receipt,&zero).unwrap();
        assert_eq!(reissued.part().reference_identity(),issued.part().reference_identity());
        assert_eq!(reissued.root().reference_identity(),issued.root().reference_identity());
        assert_eq!(zero.performed_work(),0);
        assert!(active.recover_project_action(impostor,receipt,&zero).is_err());
        for invalid in [action(0,0,11,1,1,Recover),action(0,0,10,2,1,Recover),
            action(0,0,10,1,2,Recover),action(0,0,10,1,1,Receive),action(0,0,10,1,1,Recorded)] {
         assert!(active.recover_project_action(s,receipt,&invalid).is_err());
         assert_eq!(invalid.performed_work(),0);
        }
       let separately_owned=source.clone();
       let alias=RetainedCloneRef{data:&separately_owned,id:(17,0,0,0)};
       let mut holder=None;
       StoreWorkbookSource::receive(alias,&mut holder,&mut fx(1,1,usize::MAX)).result.unwrap().unwrap();
       let foreign=holder.as_mut().unwrap();
       while foreign.advance(alias,64,&mut fx(64,1,usize::MAX)).result.unwrap().0!=WorkbookSourceStep::Ready {}
       let foreign_view=foreign.project(alias,&mut fx(12,1,usize::MAX)).result.unwrap().unwrap().0;
       check_draft(&view,&foreign_view,view.part().get().path.as_str());
       StoreWorkbookSource::retire(&mut holder,&mut fx(1,1,usize::MAX)).result.unwrap().unwrap();
      }
      checked=true;break;
    }
    Err(error)=>{assert!(error.0.contains(expected.unwrap_err()));assert!(demand.copy_bytes>0);checked=true;break;}
   }
  }
  if cut==10000 {assert!(checked);assert_eq!(observed_path,normalized.is_some());}
  assert!(StoreWorkbookSource::retire(&mut owner,&mut fx(1,2,usize::MAX)).result.is_err());
  assert!(StoreWorkbookSource::retire(&mut owner,&mut fx(1,1,0)).result.unwrap().is_none());
  let paid=StoreWorkbookSource::retire(&mut owner,&mut fx(1,1,usize::MAX)).result.unwrap().unwrap();
  assert_eq!(paid.released_bytes,reserved);assert!(owner.is_none());
 }}
}
'''

rustc = next(iter(sorted((Path.home() / ".rustup/toolchains").glob("*/bin/rustc"))), None) or shutil.which("rustc")
assert rustc, "Rust compiler available"
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix(".exe")
    harness = support.replace("TARGET", q(str(target.resolve())))
    harness += extract("WorkbookRelationshipCursor") + extract("WorksheetPartCursor")
    harness += checks.replace("OWNER", q(str(source.resolve()))).replace("DRAFT", q(str(draft.resolve())))
    main.write_text(harness + "fn main() {" + "".join(map(case_source,cases)) + "}")
    subprocess.run([rustc, "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True)
    subprocess.run([binary], check=True)
print("Actual workbook discovery, original projections, authored target binding and exact release pass for seven cases and 100 cuts.")
