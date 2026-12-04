"""🧪 Exercise actual source-bound XML insertion against an independent ElementTree oracle."""
from pathlib import Path
import json
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree as ET

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/retained-splice.rs').resolve()
root=ET.fromstring('<root><n>a</n><n>b</n><n>c</n></root>');root[1].text='modified';root.insert(1,ET.fromstring('<n>new</n>'))
expected=[x.text for x in root]
law=r'''
#![allow(dead_code,private_interfaces)]
extern crate self as semio_framework_value;
use std::marker::PhantomData;
#[derive(Debug)]pub enum XmlNode{Element{children:Vec<XmlNode>},Text{text:String}}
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
 impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.v}pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}}
}
#[path="PROJECTION"] mod live;
fn effect(copy:usize,work:u64,issuer:u8)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{copy,work,done:0,issuer,p:PhantomData}}
fn text(s:&str)->XmlNode{XmlNode::Text{text:s.into()}}
fn labels(v:&[XmlNode])->Vec<&str>{v.iter().map(|n|match n{XmlNode::Text{text}=>text.as_str(),_=>panic!()}).collect()}
fn main(){use retained_clone::RetainedCloneRef;use live::RetainedXmlChildInsertion as C;
 let original=XmlNode::Element{children:vec![text("a"),text("b"),text("c")]};let source=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};
 for cut in 0..8{let mut target=Vec::with_capacity(8);target.extend([text("a"),text("modified"),text("c")]);let backing=target.as_ptr();let old=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();let mut staged=Some(text("new"));let inserted=match staged.as_ref().unwrap(){XmlNode::Text{text}=>text.as_ptr(),_=>panic!()};let mut owner=None;
  let mut denied=effect(C::birth_demand().copy_bytes,1,1);assert!(C::receive(source,&mut target,1,&mut staged,&mut owner,&mut denied).result.unwrap().is_none());assert!(owner.is_none()&&staged.is_some());
  let mut paid=effect(C::birth_demand().copy_bytes,2,1);assert!(C::receive(source,&mut target,1,&mut staged,&mut owner,&mut paid).result.unwrap().is_some());assert!(staged.is_none());
  let mut steps=0;while steps<cut&&!owner.as_ref().unwrap().ready(){let mut short=effect(C::step_demand().copy_bytes-1,1,1);assert!(owner.as_mut().unwrap().advance(source,&mut target,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut paid=effect(C::step_demand().copy_bytes,2,1);owner.as_mut().unwrap().advance(source,&mut target,&mut paid).result.unwrap();steps+=1;}
  let foreign=RetainedCloneRef{v:&original,id:(9,0,&original as *const _ as usize,0)};assert!(owner.as_mut().unwrap().advance(foreign,&mut target,&mut effect(usize::MAX,2,1)).result.is_err());
  if cut==7 {assert!(owner.as_ref().unwrap().ready());assert_eq!(labels(&target),EXPECTED);let ptrs=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();assert_eq!(ptrs,vec![old[0],inserted,old[1],old[2]]);C::finish(&mut owner,source,&mut target,&mut effect(C::finish_demand().copy_bytes,2,1)).result.unwrap();assert!(owner.is_none());}
  else{let mut bad=effect(usize::MAX,2,2);assert!(C::cancel(&mut owner,source,&mut target,&mut staged,&mut bad).result.is_err());for _ in 0..16{if owner.is_none(){break}C::cancel(&mut owner,source,&mut target,&mut staged,&mut effect(usize::MAX,2,1)).result.unwrap();}assert!(owner.is_none());assert_eq!(labels(&target),vec!["a","modified","c"]);assert_eq!(target.as_ptr(),backing);assert_eq!(match staged.unwrap(){XmlNode::Text{text}=>text.as_ptr(),_=>panic!()},inserted);let ptrs=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();assert_eq!(ptrs,old);}
 }
 println!("live XML child splice preserved modified survivors and restored every cancellation cut in shaped source fixture");
}
'''.replace('PROJECTION',str(source)).replace('EXPECTED','vec!['+','.join(json.dumps(x) for x in expected)+']')
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
