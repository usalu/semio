//! 🧪 Actual ActorCapture against simulated grant, shared-value and retirement ports.
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_retained_clone;
use std::sync::Arc;
#[derive(Clone,Copy,Debug)] pub enum ValueRefusalKind { WorkLimit, AllocationFailed, InvariantViolated, InvalidValue }
#[derive(Debug)] pub struct ValueError { pub kind: ValueRefusalKind }
impl ValueError {
 pub fn literal(kind: ValueRefusalKind, _: &'static str) -> Self { Self { kind } }
 pub fn with_retained_progress(self, _: retained_clone::RetainedCloneProgress) -> Self { self }
}
#[derive(Default)] pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
pub struct RetainedWorkOutcome<T,E=ValueError> { pub result: Result<T,E>, pub work: u128 }
pub mod retained_clone {
 #[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant { pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize, pub maximum_release_bytes:usize, pub maximum_depth:usize }
 #[derive(Default)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize, pub retained_capacity_bytes:usize, pub released_bytes:usize }
 impl RetainedCloneProgress { pub fn fits(&self,g:RetainedCloneGrant)->bool { self.copied_items<=g.maximum_items && self.copied_bytes<=g.maximum_copy_bytes && self.retained_capacity_bytes<=g.maximum_capacity_bytes && self.released_bytes<=g.maximum_release_bytes } }
 pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
}
pub mod retirement {
 pub trait RetireOwned:Sized {type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn retirement_birth_bytes(&self)->Option<usize>;fn controlled_retirement_supported()->bool;fn retirement_element_copy_bytes()->usize;}
 pub struct Leaf<T>(pub T); pub fn leaf<T>(value:T)->Leaf<T>{Leaf(value)} pub fn leaf_birth_bytes<T>()->usize{std::mem::size_of::<Leaf<T>>()} 
 pub mod controlled { pub struct ControlledRetirement<T>(pub T); impl<T> ControlledRetirement<T> { pub fn retain(value:T)->Self{Self(value)} pub fn original(&self)->Option<&T>{Some(&self.0)} } }
} 
pub struct SharedUtf8(Arc<String>);
impl SharedUtf8 {
 pub fn admission_demand()->RetirementDemand { RetirementDemand {capacity_bytes:64,depth:1,..Default::default()} }
 pub fn admit(value:String,_:retained_clone::RetainedCloneGrant,actual:&mut Option<usize>)->RetainedWorkOutcome<(Self,retained_clone::RetainedCloneProgress),(ValueError,String)> {
  *actual=Some(64);RetainedWorkOutcome{result:Ok((Self(Arc::new(value)),retained_clone::RetainedCloneProgress{copied_items:1,retained_capacity_bytes:64,..Default::default()})),work:1}
 }
 pub fn as_str(&self)->&str{self.0.as_str()}
}
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🎭️actor/🦀️.rs"]
mod actor;
type OperationId=u64; type Generation=u64; type OriginalPayloadSourceIdentity=u64;
#[derive(Clone,Copy)] struct StepContext<'a>{operation:u64,generation:u64,payload:u64,clock:Option<u64>,clock_source:usize,deadline:u64,phantom:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{fn operation(&self)->u64{self.operation}fn generation(&self)->u64{self.generation}fn payload_authority_identity(&self)->u64{self.payload}fn original_clock_binding(&self)->Option<u64>{self.clock}fn clock_source(&self)->*const (){self.clock_source as *const ()}fn original_absolute_deadline_us(&self)->u64{self.deadline}}
#[path = "../../../../../../../🧰️framework/🔨️modules/🧵️job/⏱️context/🪪️binding/🦀️.rs"] mod binding;
use retained_clone::RetainedCloneGrant;
fn funded()->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:4}}
fn main(){
 let case=std::env::args().nth(1).expect("case");let source=String::from("actor-original");let foreign=String::from("actor-original");assert_ne!(source.as_ptr(),foreign.as_ptr());let mut owner=actor::ActorCapture::new();let mut output=None;
 let outcome=match case.as_str(){
  "capture"=>{for _ in 0..8{if owner.terminal_is_empty()&&output.is_some(){break}owner.advance(&source,&mut output,funded()).result.expect("capture");}assert!(owner.terminal_is_empty());let actor=output.as_ref().unwrap().original().unwrap().as_str();assert_eq!(actor,source);assert_ne!(actor.as_ptr(),source.as_ptr());"accept"},
  "equal-text-foreign-source"=>{owner.advance(&source,&mut output,funded()).result.expect("birth");assert!(owner.advance(&foreign,&mut output,funded()).result.is_err());for _ in 0..4{if owner.terminal_is_empty(){break}owner.close_step(funded()).result.expect("close");}assert!(owner.terminal_is_empty());"refuse"},
  "denied"=>{let mut denied=funded();denied.maximum_items=0;assert!(owner.advance(&source,&mut output,denied).result.is_ok());assert!(owner.terminal_is_empty()&&output.is_none());"wait"},
  "foreign-turn"|"foreign-generation"=>{let original=StepContext{operation:1,generation:2,payload:3,clock:Some(4),clock_source:5,deadline:6,phantom:std::marker::PhantomData};let bound=binding::OriginalSourceBinding::borrow(&original);owner.advance(&source,&mut output,funded()).result.expect("original birth");let mut changed=original;if case=="foreign-turn"{changed.payload+=1}else{changed.generation+=1}let admitted=if bound.matches(&changed){owner.advance(&source,&mut output,funded()).result.is_ok()}else{false};assert!(!admitted);for _ in 0..4{if owner.terminal_is_empty(){break}owner.close_step(funded()).result.expect("close");}assert!(owner.terminal_is_empty()&&output.is_none());"refuse"},
  "cancel"=>{for _ in 0..3{owner.advance(&source,&mut output,funded()).result.expect("birth");}for _ in 0..4{if owner.terminal_is_empty(){break}owner.close_step(funded()).result.expect("close");}assert!(owner.terminal_is_empty()&&output.is_none());"closed"},
  _=>panic!("unknown case"),
 };println!("{outcome}");
}
