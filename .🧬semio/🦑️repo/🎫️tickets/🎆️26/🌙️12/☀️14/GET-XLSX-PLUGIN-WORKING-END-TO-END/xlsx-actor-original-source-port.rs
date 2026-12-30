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

struct ActorOwner { source: binding::OriginalSourceBinding, actor: Arc<str> }
impl ActorOwner {
    fn loan(&self, cx: &StepContext<'_>, requested: &Arc<str>) -> bool {
        self.source.matches(cx) && Arc::ptr_eq(&self.actor, requested)
    }
}

fn main() {
    let case = std::env::args().nth(1).expect("case");
    let original = StepContext { operation: 1, generation: 2, payload: 3, clock: Some(4), clock_source: 5, deadline: 6, phantom: PhantomData };
    let actor: Arc<str> = Arc::from("actor-original");
    let foreign: Arc<str> = Arc::from("actor-original");
    let owner = ActorOwner { source: binding::OriginalSourceBinding::borrow(&original), actor: Arc::clone(&actor) };
    let mut next = original;
    match case.as_str() {
        "same" | "foreign-actor" => (),
        "operation" => next.operation += 1,
        "generation" => next.generation += 1,
        "payload" => next.payload += 1,
        "clock" => next.clock = Some(5),
        "clock-source" => next.clock_source += 1,
        "deadline" => next.deadline += 1,
        _ => panic!("unknown case"),
    }
    let selected = if case == "foreign-actor" { &foreign } else { &actor };
    println!("{}", if owner.loan(&next, selected) { "accept" } else { "refuse" });
}
