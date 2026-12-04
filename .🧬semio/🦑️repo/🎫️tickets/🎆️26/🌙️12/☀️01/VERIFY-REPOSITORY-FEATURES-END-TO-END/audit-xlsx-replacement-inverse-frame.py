"""🧪 Exercise actual replacement inverse framing with shaped native receipts."""
from pathlib import Path
import subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/↩️retained-inverse/replacement-inverse-frame.rs"
rust=r"""
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_insert;
extern crate self as semio_s_artifact_stdio_xml;
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OriginalSourceTurnIdentity(pub u8);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity(pub u8); impl OriginalSourceTurnIdentity {pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0 % 10)}}
#[derive(Clone,Copy,Debug,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
#[derive(Clone,Copy)]pub struct Grant(pub bool);
pub struct RetainedAllocationEffect<'a>{pub grant:Grant,pub issuer:Option<OriginalSourceTurnIdentity>,pub left:u64,pub done:u128,pub marker:PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{pub fn grant(&self)->Grant{self.grant}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.left)}pub fn performed_work(&self)->u128{self.done}pub fn work_source_turn(&self)->Option<OriginalSourceTurnIdentity>{self.issuer}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.left{return Ok(false)}self.left-=n;self.done+=u128::from(n);Ok(true)}}
pub mod retained_clone{
 pub use super::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};use super::*;
 pub struct RetainedCloneRef<'a,T>{pub data:&'a T,pub id:(u64,usize,usize,usize)}
 impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(&self)->&'a T{self.data}pub fn reference_identity(&self)->(u64,usize,usize,usize){self.id}}
 pub fn retained_clone_grant_admits(g:Grant,_:RetirementDemand)->bool{g.0}
}
pub mod schema {pub mod snapshot{#[derive(Debug,PartialEq,Eq)]pub enum XmlNode{Element{value:String},Text}}}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod snapshot{pub struct XlsxSnapshot;} pub mod inferences{pub mod cell_address{
 #[derive(Debug,PartialEq,Eq)]pub struct XlsxCellAddress{pub part_path:String,pub node_path:Vec<usize>,pub namespace_uri:String,pub local_name:String,pub revision:String}
}}}}}}}
pub struct ScalarInverseParts<T>{pub part_path:Option<String>,pub node_path:Vec<usize>,pub namespace:Option<String>,pub local_name:Option<String>,pub revision:Option<String>,pub rows:Vec<T>}
use retained_clone::RetainedCloneRef;
use schema::snapshot::XmlNode;
pub struct ReplacementCellSources<'a,'b,'c>{pub worksheet:RetainedCloneRef<'a,XmlNode>,pub before:RetainedCloneRef<'b,XmlNode>,pub after:RetainedCloneRef<'c,XmlNode>,pub path:[usize;3]}
pub struct ReplacementCellRevision{pub issuer:OriginalSourceTurnIdentity,pub ids:[(u64,usize,usize,usize);3],pub hash:u64}
impl ReplacementCellRevision{pub fn token(&self,_:RetainedCloneRef<'_,standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot>,s:ReplacementCellSources<'_,'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(u64,RetainedCloneProgress)>>{let before=effect.performed_work();let ok=effect.issuer==Some(self.issuer)&&self.ids==[s.worksheet.id,s.before.id,s.after.id];let result=if ok{effect.performed(4).unwrap();Ok(Some((self.hash,RetainedCloneProgress{copied_items:1,copied_bytes:8})))}else{Err(ValueError)};RetainedWorkOutcome{result,work:effect.performed_work()-before}}}
SOURCE
use frame::{ReplacementInverseFrame as Frame,ReplacementInverseParts as Parts,ReplacementInverseRow};
use standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
#[derive(Debug)]struct Row{address:XlsxCellAddress,value:u64,node:XmlNode}
unsafe impl ReplacementInverseRow<u64> for Row{fn from_replacement_inverse(address:XlsxCellAddress,value:u64,node:XmlNode)->Self{Self{address,value,node}}}
fn effect(allowed:bool,issuer:u8,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:Grant(allowed),issuer:Some(OriginalSourceTurnIdentity(issuer)),left:work,done:0,marker:PhantomData}}
fn reference<T>(x:&T,n:u64)->RetainedCloneRef<'_,T>{RetainedCloneRef{data:x,id:(n,0,0,0)}}
fn sources<'a>(w:&'a XmlNode,b:&'a XmlNode,a:&'a XmlNode)->ReplacementCellSources<'a,'a,'a>{ReplacementCellSources{worksheet:reference(w,1),before:reference(b,2),after:reference(a,3),path:[0,1,2]}}
fn staged(path:&str,rev:&str)->Option<Parts<Row,u64>>{let mut rows=Vec::new();rows.reserve_exact(1);Some(Parts{address:ScalarInverseParts{part_path:Some(path.into()),node_path:vec![0,1,2],namespace:Some("urn:test".into()),local_name:Some("c".into()),revision:Some(rev.into()),rows},original:Some(XmlNode::Element{value:"old original".into()}),value:Some(42)})}
fn main(){
 let snapshot=standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
 let (w,b,a)=(XmlNode::Text,XmlNode::Text,XmlNode::Text);let address=XlsxCellAddress{part_path:"x".repeat(513),node_path:vec![0,1,2],namespace_uri:"urn:test".into(),local_name:"c".into(),revision:"original".into()};let proof=ReplacementCellRevision{issuer:OriginalSourceTurnIdentity(7),ids:[(1,0,0,0),(2,0,0,0),(3,0,0,0)],hash:0x1234};
 let mut inputs=staged(&address.part_path,"0000000000001234");let original_ptr=match inputs.as_ref().unwrap().original.as_ref().unwrap(){XmlNode::Element{value}=>value.as_ptr(),_=>panic!()};let mut owner=None;
 let denied=Frame::<Row,u64>::receive(&proof,reference(&snapshot,8),sources(&w,&b,&a),reference(&address,4),&mut inputs,&mut owner,&mut effect(false,7,100)).result.unwrap();assert!(denied.is_none()&&inputs.is_some()&&owner.is_none());
 assert!(Frame::<Row,u64>::receive(&proof,reference(&snapshot,8),sources(&w,&b,&a),reference(&address,4),&mut inputs,&mut owner,&mut effect(true,9,100)).result.is_err());assert!(inputs.is_some());
 assert!(Frame::<Row,u64>::receive(&proof,reference(&snapshot,8),sources(&w,&b,&a),reference(&address,4),&mut inputs,&mut owner,&mut effect(true,7,100)).result.unwrap().is_some());assert!(inputs.is_none());
 let mut result=None;assert!(owner.as_mut().unwrap().advance(sources(&w,&b,&a),reference(&address,4),&mut result,128,&mut effect(true,9,200)).result.is_err());
 assert!(owner.as_mut().unwrap().advance(sources(&w,&b,&a),reference(&address,5),&mut result,128,&mut effect(true,7,200)).result.is_err());
 assert!(owner.as_mut().unwrap().advance(sources(&w,&b,&a),reference(&address,4),&mut result,128,&mut effect(false,7,200)).result.unwrap().is_none());
 let mut wrong_handback=None;assert!(Frame::handback(&mut owner,&mut wrong_handback,&mut effect(true,9,5)).result.is_err());assert!(owner.is_some()&&wrong_handback.is_none());
 let mut turns=0;while result.is_none(){let turn=owner.as_mut().unwrap().advance(sources(&w,&b,&a),reference(&address,4),&mut result,17,&mut effect(true,17,200));assert!(turn.result.unwrap().is_some());assert!(turn.work<=24);turns+=1;assert!(turns<100)}assert!(turns>30);
 let row=result.as_ref().unwrap().first().unwrap();assert_eq!(row.address.node_path,[0,1,2]);assert_eq!(row.address.revision,"0000000000001234");assert_eq!(row.value,42);let XmlNode::Element{value}=&row.node else{panic!()};assert_eq!(value.as_ptr(),original_ptr);
 let mut returned=None;assert!(Frame::handback(&mut owner,&mut returned,&mut effect(true,7,5)).result.unwrap().is_some());assert!(owner.is_none());
 let mut bad=staged(&address.part_path,"0000000000001235");assert!(Frame::<Row,u64>::receive(&proof,reference(&snapshot,8),sources(&w,&b,&a),reference(&address,4),&mut bad,&mut owner,&mut effect(true,7,100)).result.is_err());assert!(bad.is_some());
 let mut badpath=address.part_path.clone().into_bytes();badpath[255]=b'y';let badpath=String::from_utf8(badpath).unwrap();let mut bad=staged(&badpath,"0000000000001234");assert!(Frame::<Row,u64>::receive(&proof,reference(&snapshot,8),sources(&w,&b,&a),reference(&address,4),&mut bad,&mut owner,&mut effect(true,7,100)).result.unwrap().is_some());
 let mut refused=false;for _ in 0..10{if owner.as_mut().unwrap().advance(sources(&w,&b,&a),reference(&address,4),&mut None,128,&mut effect(true,7,200)).result.is_err(){refused=true;break}}assert!(refused);let mut canceled=None;assert!(Frame::handback(&mut owner,&mut canceled,&mut effect(true,7,5)).result.unwrap().is_some());assert!(canceled.unwrap().original.is_some());
 println!("actual inverse frame: bounded address checks, revision/source denial, exact move, and cancellation passed");
}
""".replace("SOURCE",'#[path="'+str(source)+'"] mod frame;')
with tempfile.TemporaryDirectory(prefix="replacement-inverse-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
