"""🧪 Exercise actual fixed-depth XLSX worksheet swap against an XML oracle."""
from pathlib import Path
import json
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree as ET

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/sparse-swap.rs').resolve()
root=ET.fromstring('<row><c>a</c><c>b</c></row>');root.insert(1,ET.fromstring('<c>new</c>'));expected=[c.text for c in root]
projection = r"""
impl sparse_swap::WorksheetChildrenStorage for XlsxSnapshot {
 fn worksheet_root(&self, part: usize) -> Option<&XmlNode> {self.xml_parts.get(part)?.document.root.as_ref()}
 fn worksheet_root_mut(&mut self, part: usize) -> Option<&mut XmlNode> {self.xml_parts.get_mut(part)?.document.root.as_mut()}
}
"""
law=r'''
#![allow(dead_code,private_interfaces)]
extern crate self as semio_framework_value;extern crate self as semio_s_artifact_stdio_xlsx_base_model;extern crate self as semio_s_artifact_stdio_xml;
use std::marker::PhantomData;
#[derive(Clone,Debug)]pub enum XmlNode{Element{children:Vec<XmlNode>},Text{text:String}}
pub struct Document{root:Option<XmlNode>}pub struct Part{document:Document}pub struct XlsxSnapshot{xml_parts:Vec<Part>}
pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod snapshot{pub use crate::XlsxSnapshot;}pub mod vocabulary{pub mod revision{pub use crate::XmlNode;}}}}}}}
#[derive(Debug)]pub struct ValueError;impl ValueError{fn invariant(_:&str)->Self{Self}}
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
pub struct RetainedAllocationEffect<'a>{copy:usize,work:u64,done:u128,issuer:u8,p:PhantomData<&'a()>}
impl RetainedAllocationEffect<'_>{fn grant(&self)->usize{self.copy}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}fn performed_work(&self)->u128{self.done}fn work_source_turn(&self)->Option<retained_clone::Turn>{(self.issuer!=0).then_some(retained_clone::Turn(self.issuer))}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.work{return Ok(false)}self.work-=n;self.done+=n as u128;Ok(true)}}
pub mod retained_clone{
 use super::*;#[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity(u8);pub struct Turn(pub u8);impl Turn{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}}
 pub fn retained_clone_grant_admits(g:usize,d:RetirementDemand)->bool{g>=d.copy_bytes}
 pub struct RetainedCloneRef<'a,T>{pub v:&'a T,pub id:(u64,usize,usize,usize)}impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.v}pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}pub fn source_identity(self)->u64{self.id.0}pub fn try_project<U,E,F>(self,d:usize,f:F)->Result<RetainedCloneRef<'a,U>,E> where F:for<'s> FnOnce(&'s T)->Result<&'s U,E>{let v=f(self.v)?;Ok(RetainedCloneRef{v,id:(self.id.0,self.id.2,v as *const U as usize,d)})}}
}
#[path="PROJECTION"] mod sparse_swap;
STORAGE
use sparse_swap as live;
fn effect(copy:usize,work:u64,issuer:u8)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{copy,work,done:0,issuer,p:PhantomData}}
fn element(children:Vec<XmlNode>)->XmlNode{XmlNode::Element{children}}fn text(s:&str)->XmlNode{XmlNode::Text{text:s.into()}}
fn workbook()->XlsxSnapshot{XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(element(vec![element(vec![element(vec![text("a"),text("b")])])]))}}]}}
fn row(s:&XlsxSnapshot)->&XmlNode{let XmlNode::Element{children}=s.xml_parts[0].document.root.as_ref().unwrap()else{panic!()};let XmlNode::Element{children}=&children[0]else{panic!()};&children[0]}
fn labels(n:&XmlNode)->Vec<&str>{let XmlNode::Element{children}=n else{panic!()};children.iter().map(|n|match n{XmlNode::Text{text}=>text.as_str(),_=>panic!()}).collect()}
fn main(){use retained_clone::RetainedCloneRef;use live::{WorksheetChildrenSwap as C,WorksheetChildrenTarget as T};let original=workbook();let root=original.xml_parts[0].document.root.as_ref().unwrap();let orig=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};let parent=RetainedCloneRef{v:row(&original),id:(8,0,row(&original) as *const _ as usize,0)};
 let target=T::Row{part:0,sheet_data:0,row:0};let quote=live::worksheet_parent_demand().copy_bytes;let mut denied=effect(quote-1,11,1);assert!(live::project_worksheet_parent(orig,target,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);let mut short=effect(quote,10,1);assert!(live::project_worksheet_parent(orig,target,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut issued=effect(quote,11,1);let actual=live::project_worksheet_parent(orig,target,&mut issued).result.unwrap().unwrap();assert!(std::ptr::eq(actual.get(),row(&original)));assert_eq!(actual.source_identity(),orig.source_identity());assert_eq!(issued.done,11);let mut wrong=effect(quote,11,1);assert!(live::project_worksheet_parent(orig,T::Row{part:0,sheet_data:0,row:1},&mut wrong).result.is_err());assert_eq!(wrong.done,3);let mut no_source=effect(quote,11,0);assert!(live::project_worksheet_parent(orig,target,&mut no_source).result.is_err());
 for cut in 0..3{let mut post=workbook();let old=match row(&post){XmlNode::Element{children}=>children.as_ptr(),_=>panic!()};let mut staged=Some(vec![text("a"),text("new"),text("b")]);let new=staged.as_ref().unwrap().as_ptr();let mut owner=None;let target=T::Row{part:0,sheet_data:0,row:0};
  let mut short=effect(C::birth_demand().copy_bytes,1,1);assert!(C::receive(orig,parent,&mut post,target,&mut staged,&mut owner,&mut short).result.unwrap().is_none());assert!(owner.is_none()&&staged.is_some());
  let foreign=RetainedCloneRef{v:root,id:(8,0,root as *const _ as usize,0)};let mut wrong=effect(C::birth_demand().copy_bytes,2,1);assert!(C::receive(orig,foreign,&mut post,target,&mut staged,&mut owner,&mut wrong).result.is_err());assert!(staged.is_some());
  C::receive(orig,parent,&mut post,target,&mut staged,&mut owner,&mut effect(C::birth_demand().copy_bytes,2,1)).result.unwrap();
  if cut>0{let mut short=effect(C::swap_demand().copy_bytes-1,2,1);assert!(owner.as_mut().unwrap().set_applied(true,orig,parent,&mut post,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);assert!(owner.as_mut().unwrap().set_applied(true,orig,parent,&mut post,&mut effect(C::swap_demand().copy_bytes,2,2)).result.is_err());let mut foreign_post=workbook();assert!(owner.as_mut().unwrap().set_applied(true,orig,parent,&mut foreign_post,&mut effect(C::swap_demand().copy_bytes,2,1)).result.is_err());assert!(owner.as_mut().unwrap().set_applied(true,orig,parent,&mut post,&mut effect(C::swap_demand().copy_bytes,2,1)).result.unwrap().is_some());assert_eq!(labels(row(&post)),EXPECTED);}
  if cut==1{assert!(owner.as_ref().unwrap().applied());assert!(owner.as_mut().unwrap().set_applied(false,orig,parent,&mut post,&mut effect(C::swap_demand().copy_bytes,2,1)).result.unwrap().is_some());}
  if cut>0{
   let swap=owner.as_mut().unwrap();let applied=cut==2;let d=swap.application_demand(applied);
   let retained=match row(&post){XmlNode::Element{children}=>children.as_ptr(),_=>panic!()};
   let mut duplicate=effect(d.copy_bytes,1,1);
   let progress=swap.set_applied(applied,orig,parent,&mut post,&mut duplicate).result.unwrap().unwrap();
   assert_eq!(progress.copied_bytes,0);assert_eq!(duplicate.done,1);
   assert_eq!(match row(&post){XmlNode::Element{children}=>children.as_ptr(),_=>panic!()},retained);
   assert_eq!(swap.applied(),applied);
   assert!(swap.set_applied(applied,orig,parent,&mut post,&mut effect(d.copy_bytes,1,2)).result.is_err());
  }
  let mut held=None;assert!(C::handback(&mut owner,orig,parent,&mut post,&mut held,&mut effect(C::handback_demand().copy_bytes,2,1)).result.unwrap().is_some());assert!(owner.is_none());
  if cut==2{assert_eq!(held.unwrap().as_ptr(),old);assert_eq!(labels(row(&post)),EXPECTED);}else{assert_eq!(held.unwrap().as_ptr(),new);assert_eq!(labels(row(&post)),vec!["a","b"]);assert_eq!(match row(&post){XmlNode::Element{children}=>children.as_ptr(),_=>panic!()},old);}
 }
 let XmlNode::Element{children}=root else{panic!()};let sheet=&children[0];let projected=live::project_worksheet_parent(orig,T::SheetData{part:0,sheet_data:0},&mut effect(quote,11,1)).result.unwrap().unwrap();assert!(std::ptr::eq(projected.get(),sheet));let sheet_source=RetainedCloneRef{v:sheet,id:(8,0,sheet as *const _ as usize,0)};let mut post=workbook();let mut staged=Some(vec![element(vec![text("new")]),element(vec![text("a"),text("b")])]);let mut owner=None;let target=T::SheetData{part:0,sheet_data:0};C::receive(orig,sheet_source,&mut post,target,&mut staged,&mut owner,&mut effect(C::birth_demand().copy_bytes,2,1)).result.unwrap();owner.as_mut().unwrap().set_applied(true,orig,sheet_source,&mut post,&mut effect(C::swap_demand().copy_bytes,2,1)).result.unwrap();let XmlNode::Element{children}=post.xml_parts[0].document.root.as_ref().unwrap()else{panic!()};let XmlNode::Element{children}=&children[0]else{panic!()};assert_eq!(children.len(),2);let mut held=None;C::handback(&mut owner,orig,sheet_source,&mut post,&mut held,&mut effect(C::handback_demand().copy_bytes,2,1)).result.unwrap();assert!(owner.is_none()&&held.is_some());
 println!("live XLSX worksheet row/sheetData swap matched ElementTree and preserved original/staged ownership across rollback");
}
'''.replace('PROJECTION',str(source)).replace('STORAGE',projection).replace('EXPECTED','vec!['+','.join(json.dumps(x) for x in expected)+']')
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
