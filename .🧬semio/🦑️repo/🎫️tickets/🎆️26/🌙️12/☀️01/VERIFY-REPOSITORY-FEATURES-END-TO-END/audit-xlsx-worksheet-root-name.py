"""🧪 Exercise actual incremental worksheet name/namespace proof with XML namespace oracle."""
from pathlib import Path
import shutil,subprocess,tempfile,xml.etree.ElementTree as ET
root=Path(__file__).parent
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
source=(p/'🧬️schema/🔺️diff/🪡️worksheet-edit/worksheet-root-name.rs').resolve()
names=(p/'🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs').resolve()
uri='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
assert ET.fromstring(f'<x:worksheet xmlns:x="{uri}"/>').tag==f'{{{uri}}}worksheet'
law=r'''
extern crate self as semio_framework_value;extern crate self as semio_s_artifact_stdio_xml;extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
use std::marker::PhantomData;
#[derive(Debug)]pub struct ValueError;impl ValueError{fn invariant(_:&str)->Self{Self}}
#[derive(Default,Copy,Clone)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
#[derive(Default,Copy,Clone)]pub struct RetirementDemand{copy_bytes:usize,depth:usize}
pub struct RetainedAllocationEffect<'a>{work:u64,done:u64,issuer:u8,p:PhantomData<&'a()>}impl RetainedAllocationEffect<'_>{fn performed_work(&self)->u128{self.done as u128}fn grant(&self)->usize{usize::MAX}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work-self.done)}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.work-self.done{return Ok(false)}self.done+=n;Ok(true)}fn work_source_turn(&self)->Option<retained_clone::Turn>{Some(retained_clone::Turn(self.issuer))}}
pub mod retained_clone{use super::*;pub type OriginalSourceTurnIssuerIdentity=u8;pub struct Turn(pub u8);impl Turn{pub fn issuer(self)->u8{self.0}}pub struct RetainedCloneRef<'a,T>{pub v:&'a T,pub id:usize}impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}impl<T> RetainedCloneRef<'_,T>{pub fn get(&self)->&T{self.v}pub fn reference_identity(&self)->(u64,usize,usize,usize){(0,self.id,0,0)}}pub fn retained_clone_grant_admits(_:usize,_:RetirementDemand)->bool{true}}
pub struct Attr{name:String,value:String}pub enum XmlNode{Element{name:String,attrs:Vec<Attr>},Text}pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}
#[path="NAMES"]mod names;pub use names::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor};pub const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";pub const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
pub mod sparse_swap{pub trait WorksheetChildrenStorage{fn worksheet_root(&self,part:usize)->Option<&crate::XmlNode>;}}
pub mod authored_insertion{use super::*;pub struct WorksheetPartBinding;impl WorksheetPartBinding{pub fn part_index(&self)->Option<usize>{Some(0)}pub fn authorizes_sources<S,D>(&self,_:retained_clone::RetainedCloneRef<'_,S>,_:retained_clone::RetainedCloneRef<'_,D>,_:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{Ok(true)}}}
#[path="SOURCE"]mod proof;
struct Snapshot(XmlNode);impl sparse_swap::WorksheetChildrenStorage for Snapshot{fn worksheet_root(&self,p:usize)->Option<&XmlNode>{(p==0).then_some(&self.0)}}
fn effect(work:u64,issuer:u8)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{work,done:0,issuer,p:PhantomData}}
fn run(name:&str,decl:&str,uri:&str,expected:bool){use retained_clone::RetainedCloneRef;let snapshot=Snapshot(XmlNode::Element{name:name.into(),attrs:vec![Attr{name:decl.into(),value:uri.into()}]});let diff=0;let a=RetainedCloneRef{v:&snapshot,id:1};let b=RetainedCloneRef{v:&diff,id:2};let binding=authored_insertion::WorksheetPartBinding;let mut proof=None;assert!(proof::WorksheetRootNameProof::receive(&binding,a,b,&mut proof,&mut effect(1,1)).result.unwrap().is_none());proof::WorksheetRootNameProof::receive(&binding,a,b,&mut proof,&mut effect(2,1)).result.unwrap().unwrap();let owner=proof.as_mut().unwrap();let mut wrong=effect(1,2);assert!(owner.advance(&binding,a,b,&mut wrong).result.is_err());let mut refused=false;for _ in 0..500{if owner.is_proved(){break}match owner.advance(&binding,a,b,&mut effect(1,1)).result{Ok(_)=>{},Err(_)=>{refused=true;break}}}assert_eq!(owner.is_proved(),expected);assert_eq!(refused,!expected);assert!(proof::WorksheetRootNameProof::retire(&mut proof,&mut effect(1,2)).result.is_err());proof::WorksheetRootNameProof::retire(&mut proof,&mut effect(1,1)).result.unwrap().unwrap();assert!(proof.is_none())}
fn main(){run("x:worksheet","xmlns:x",SML_NS,true);run("worksheet","xmlns",SML_NS_STRICT,true);run("x:workbook","xmlns:x",SML_NS,false);run("x:worksheet","xmlns:x","urn:not-spreadsheet",false);run("x:worksheet","xmlns:y",SML_NS,false);}
'''.replace('NAMES',str(names)).replace('SOURCE',str(source))
with tempfile.TemporaryDirectory(dir=root/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';src.write_text(law);subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30);subprocess.run([str(d/'law')],check=True,timeout=10)
print('actual worksheet root proof passed incremental namespace, foreign issuer, denied work and closure cases')
