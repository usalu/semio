//! ⏱️ Reply-shaped vcs test turns: the shared original-effect harness of `tool-run` plus the heap-observed primitive shape the vcs laws use.
//!
//! 🔗️ See `🌿️vcs/🔗️read/🧪️tests/🦀️.rs` and `🌿️vcs/🚪️io/💾️binary/🪪️checkpoint-identity/🎟️original/tests.rs`.
#![allow(dead_code)]
#[path = "../../../../../../🔨️modules/⏯️tool-run/🧪️tests/⏱️effect/🦀️.rs"]
mod harness;
pub use harness::*;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
use semio_framework_value_testing_effect_bank::EffectBank;

/// 📏️ The heap events and the original Work one primitive turn requested, released and performed.
pub struct Heap{pub requested_bytes:usize,pub released_bytes:usize,pub work:u128}

/// 🏷️ Runs one primitive turn under `grant` inside one actual original effect and returns its unwrapped value with the observed heap and Work.
pub fn effected<T>(source:&mut EffectBank,grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->(T,Heap){
 let((poll,_),heap)=measured(||source.run(grant,UNITS,|effect|{let boundary=effect.performed_boundary();let result=run(effect);let work=effect.performed_since(boundary).unwrap();RetainedWorkPoll::Complete(RetainedWorkOutcome::<T,ValueError>{result,work})}));
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("vcs test primitive pending")};assert_ne!(source.take_admitted(),Some(false));
 (turn.result.unwrap(),Heap{requested_bytes:heap.0,released_bytes:heap.1,work:turn.work})
}

/// 🎬️ Runs one effect-shaped owner turn inside the actual original producer invocation its native retirement requires, and returns its progress with the observed heap and Work; a refusal fails the law.
pub fn closed(source:&mut EffectBank,grant:RetainedCloneGrant,mut run:impl FnMut(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>)->(RetainedCloneProgress,Heap){
 let turn=paid(source,grant,|effect,reply,_|{let step=run(effect)?;Ok(reply.complete(Ok(step)))});
 (turn.progress,Heap{requested_bytes:turn.heap.0,released_bytes:turn.heap.1,work:turn.work})
}

/// 🎬️ Runs one progress-returning owner turn inside the same original producer invocation.
pub fn advanced(source:&mut EffectBank,grant:RetainedCloneGrant,mut run:impl FnMut(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>)->(RetainedCloneProgress,Heap){closed(source,grant,|effect|run(effect).map(RetainedCloneStep::Progress))}
