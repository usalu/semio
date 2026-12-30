//! 🧪 Actual source-binding implementation with simulated context and retirement ports.
extern crate self as semio_framework_value_retained_clone;
use std::{marker::PhantomData, sync::Arc};

pub mod retirement {
    pub trait RetireOwned: Sized {
        type RetirementCursor;
        fn retirement_seed(self) -> Self::RetirementCursor;
        fn retirement_birth_bytes(&self) -> Option<usize>;
        fn controlled_retirement_supported() -> bool;
        fn retirement_element_copy_bytes() -> usize;
    }
    pub struct Leaf<T>(pub T);
    pub fn leaf<T>(value: T) -> Leaf<T> { Leaf(value) }
    pub fn leaf_birth_bytes<T>() -> usize { std::mem::size_of::<Leaf<T>>() }
}

type OperationId = u64;
type Generation = u64;
type OriginalPayloadSourceIdentity = u64;
#[derive(Clone, Copy)]
struct StepContext<'a> { operation: u64, generation: u64, payload: u64, clock: Option<u64>, clock_source: usize, deadline: u64, phantom: PhantomData<&'a ()> }
impl StepContext<'_> {
    fn operation(&self) -> OperationId { self.operation }
    fn generation(&self) -> Generation { self.generation }
    fn payload_authority_identity(&self) -> OriginalPayloadSourceIdentity { self.payload }
    fn original_clock_binding(&self) -> Option<u64> { self.clock }
    fn clock_source(&self) -> *const () { self.clock_source as *const () }
    fn original_absolute_deadline_us(&self) -> u64 { self.deadline }
}

#[path = "../../../../../../../🧰️framework/🔨️modules/🧵️job/⏱️context/🪪️binding/🦀️.rs"]
mod binding;

struct Gate { binding: binding::OriginalSourceBinding, decoder:u64, metadata:Option<Arc<str>>, caller:bool, ready:bool, operation:bool }
impl Gate {
 fn advance(&self,cx:&StepContext<'_>,decoder:u64,candidate:&Arc<str>,funded:bool,output:&mut Option<Arc<str>>)->&'static str{
  let Some(actor)=self.metadata.as_ref()else{return "refuse"};
  if !self.binding.matches(cx)||self.decoder!=decoder||!self.caller||!self.ready||!self.operation||output.is_some()||!Arc::ptr_eq(actor,candidate){return "refuse"}
  if !funded{return "wait"}
  *output=Some(Arc::clone(actor));"accept"
 }
}
fn main(){
 let case=std::env::args().nth(1).expect("case");let original=StepContext{operation:1,generation:2,payload:3,clock:Some(4),clock_source:5,deadline:6,phantom:PhantomData};
 let actor:Arc<str>=Arc::from("actor-original");let foreign:Arc<str>=Arc::from("actor-original");let mut gate=Gate{binding:binding::OriginalSourceBinding::borrow(&original),decoder:7,metadata:Some(Arc::clone(&actor)),caller:true,ready:true,operation:true};let mut cx=original;let mut decoder=7;let mut output=None;let mut funded=true;
 match case.as_str(){"ready"|"foreign-actor"=>(),"foreign-source"=>cx.payload+=1,"foreign-decoder"=>decoder+=1,"missing-caller"=>gate.caller=false,"missing-metadata"=>gate.metadata=None,"not-ready"=>gate.ready=false,"missing-operation"=>gate.operation=false,"occupied-recipient"=>output=Some(Arc::clone(&foreign)),"denied-funding"=>funded=false,_=>panic!("unknown case")}
 let prior=output.as_ref().map(Arc::as_ptr);let before=Arc::strong_count(&actor);let requested=if case=="foreign-actor"{&foreign}else{&actor};let result=gate.advance(&cx,decoder,requested,funded,&mut output);
 if result!="accept"{assert_eq!(output.as_ref().map(Arc::as_ptr),prior);assert_eq!(Arc::strong_count(&actor),before)}else{assert!(Arc::ptr_eq(output.as_ref().unwrap(),&actor))}println!("{result}");
}
