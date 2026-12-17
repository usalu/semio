extern crate self as semio_framework_value;
use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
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
struct Tracked(Arc<AtomicUsize>);
impl Drop for Tracked{fn drop(&mut self){self.0.fetch_add(1,Ordering::Relaxed);}}
struct XmlDocumentCursor(Tracked);struct XmlDocument(Tracked);struct SvgDocument(Tracked);
struct SvgBindingRetirement(Tracked);
struct SvgTreeBinding{owned:Option<Tracked>,lane:u8}
impl SvgTreeBinding{fn output_taken(&self)->bool{self.lane==6}fn into_retirement(mut self)->SvgBindingRetirement{SvgBindingRetirement(self.owned.take().unwrap())}}
impl Drop for SvgTreeBinding{fn drop(&mut self){assert!(self.owned.is_none());}}
struct SvgXmlInput{cursor:XmlDocumentCursor,pending:Option<XmlDocument>,binding:Option<SvgTreeBinding>,cancelled:bool,taken:bool,failure:Option<String>}
impl SvgXmlInput{fn cancel(&mut self){self.cancelled=true;} __METHOD__}
__CARRIER__
impl retirement::RetireOwned for SvgInputRetirement{fn controlled_retirement_supported()->bool{true}}
#[test] fn cancel_denial_and_full_handoff_do_not_drop_owners(){
 let count=Arc::new(AtomicUsize::new(0));let make=||Tracked(count.clone());
 let mut input=Some(SvgXmlInput{cursor:XmlDocumentCursor(make()),pending:Some(XmlDocument(make())),binding:Some(SvgTreeBinding{owned:Some(make()),lane:0}),cancelled:false,taken:false,failure:Some("failure".into())});
 let mut output=Some(SvgDocument(make()));let mut retire=None;let mut calls=0;
 input.as_mut().unwrap().cancel();assert_eq!(count.load(Ordering::Relaxed),0);
 let mut denied=RetainedAllocationEffect{grant:Grant::default(),work:10,calls:&mut calls};
 assert_eq!(SvgXmlInput::begin_retirement(&mut input,&mut output,&mut retire,&mut denied).unwrap(),RetainedCloneProgress::default());assert!(input.is_some()&&output.is_some());assert_eq!(count.load(Ordering::Relaxed),0);
 let mut allowed=RetainedAllocationEffect{grant:Grant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:1},work:10,calls:&mut calls};
 let receipt=SvgXmlInput::begin_retirement(&mut input,&mut output,&mut retire,&mut allowed).unwrap();assert_eq!(receipt.copied_items,1);assert!(input.is_none()&&output.is_none());assert_eq!(count.load(Ordering::Relaxed),0);
 let carrier=retire.unwrap().value;assert_eq!(carrier.failure.as_deref(),Some("failure"));assert!(carrier.pending.is_some()&&carrier.binding.is_some()&&carrier.output.is_some());drop(carrier);assert_eq!(count.load(Ordering::Relaxed),4);
}
