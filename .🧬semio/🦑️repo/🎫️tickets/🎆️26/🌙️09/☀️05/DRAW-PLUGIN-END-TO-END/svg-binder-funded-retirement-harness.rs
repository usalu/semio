extern crate self as semio_framework_value;
use std::sync::atomic::{AtomicUsize,Ordering};
static SHELLS:AtomicUsize=AtomicUsize::new(0);
#[derive(Default)] pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Default,Debug,PartialEq,Eq)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
pub enum ValueRefusalKind{InvariantViolated,UnsupportedOwner}
#[derive(Debug)] pub struct ValueError;
impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}}
#[derive(Default,Clone,Copy)] pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
pub struct RetainedAllocationEffect<'a>{pub grant:Grant,pub work:u64,pub calls:&'a mut usize}
impl RetainedAllocationEffect<'_>{pub fn grant(&self)->Grant{self.grant}pub fn maximum_work_units(&self)->u64{self.work}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.work{return Ok(false)}self.work-=n;*self.calls+=1;Ok(true)}}
pub mod retirement{
 pub trait RetireOwned{fn controlled_retirement_supported()->bool;}
 pub mod controlled{pub struct ControlledRetirement<T>{pub value:T}impl<T> ControlledRetirement<T>{pub fn retain(value:T)->Self{Self{value}}}}
}
#[derive(Default)] struct XmlDocument{v:Vec<u8>}
#[derive(Default)] struct SvgDocument{v:Vec<u8>}
struct Element{v:Vec<u8>}
struct XmlNode;
struct PendingPath;
struct SvgTreeBinding{native:XmlDocument,output:SvgDocument,stack:Vec<Element>,current:Option<XmlNode>,path:Option<PendingPath>,lane:u8}
impl Drop for SvgTreeBinding{fn drop(&mut self){assert!(self.native.v.is_empty()&&self.output.v.is_empty()&&self.stack.is_empty()&&self.current.is_none()&&self.path.is_none());SHELLS.fetch_add(1,Ordering::Relaxed);}}
__CARRIER__
impl retirement::RetireOwned for SvgBindingRetirement{fn controlled_retirement_supported()->bool{true}}
impl SvgTreeBinding{__TRANSFER__}
struct SvgXmlInput{binding:Option<SvgTreeBinding>,cancelled:bool,failure:Option<String>}
impl SvgXmlInput{__HANDOFF__}
fn binder()->SvgTreeBinding{SvgTreeBinding{native:XmlDocument{v:vec![1]},output:SvgDocument{v:vec![2]},stack:vec![Element{v:vec![3]}],current:Some(XmlNode),path:Some(PendingPath),lane:0}}
#[test] fn denied_grant_and_active_owner_remain_untouched(){
 let mut input=SvgXmlInput{binding:Some(binder()),cancelled:true,failure:None};let mut output=None;let mut calls=0;
 let mut effect=RetainedAllocationEffect{grant:Grant::default(),work:10,calls:&mut calls};
 assert_eq!(input.begin_binding_retirement(&mut output,&mut effect).unwrap(),RetainedCloneProgress::default());assert!(input.binding.is_some());assert!(output.is_none());
 input.cancelled=false;let mut effect=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:1},work:10,calls:&mut calls};
 assert!(input.begin_binding_retirement(&mut output,&mut effect).is_err());assert!(input.binding.is_some());
 input.cancelled=true;let mut effect=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:1},work:10,calls:&mut calls};
 let receipt=input.begin_binding_retirement(&mut output,&mut effect).unwrap();assert_eq!(receipt.copied_items,1);assert!(input.binding.is_none());
 let owned=output.unwrap().value;assert_eq!(owned.native.v,[1]);assert_eq!(owned.output.v,[2]);assert_eq!(owned.stack[0].v,[3]);assert!(owned.current.is_some()&&owned.path.is_some());assert_eq!(calls,1);
}
#[test] fn taken_output_can_retire_without_cancellation(){
 let mut b=binder();b.lane=6;let mut input=SvgXmlInput{binding:Some(b),cancelled:false,failure:None};let mut output=None;let mut calls=0;
 let mut effect=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:1},work:10,calls:&mut calls};
 assert_eq!(input.begin_binding_retirement(&mut output,&mut effect).unwrap().copied_items,1);assert!(input.binding.is_none());assert_eq!(output.unwrap().value.native.v,[1]);
}
