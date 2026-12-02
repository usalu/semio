//! 🎟️ Original-turn admission for a single phase-14 result slot.
use super::{StepContext,RetirementDemand,RetainedCloneProgress,OriginalTurnFailure,ValueError};
use super::phase14_cut::{CutIdentity,CutSource,CutReturn,IdentityGate};
use super::RevisionHashStream;
use std::{mem::size_of,sync::Arc};

/// 📦 Carries every owner either to continuation or to explicit retirement.
pub enum Phase14Handoff<I:CutIdentity,S:CutSource> {
    Continue(IdentityGate<I,S::Key>,S,Arc<[usize]>),
    Retire(IdentityGate<I,S::Key>,S,Arc<[usize]>,Result<RevisionHashStream,&'static str>),
}
/// 🚦 Distinguishes refusal from a completed original-source turn.
#[derive(Debug,PartialEq,Eq)]
pub enum HandoffTurn { Waiting, Stale, Complete }

/// 📏 Quotes movement out of the one sealed return slot into the one output slot.
pub fn handoff_demand<I:CutIdentity,S:CutSource>()->RetirementDemand {
    RetirementDemand{copy_bytes:size_of::<Option<CutReturn<I,S>>>()+size_of::<Option<Phase14Handoff<I,S>>>(),depth:1,..Default::default()}
}

/// 🎟️ Pays the output transfer before changing owners. A failed effect can overcharge but cannot lose custody.
pub(super) fn admit(cx:&mut StepContext<'_>,demand:RetirementDemand,retiring:bool)->Result<bool,OriginalTurnFailure> {
    if retiring {
        if !cx.original_retirement_active() {return Err(ValueError::invariant("phase14 retirement needs original source").into());}
        if cx.retirement_should_yield() {return Ok(false);}
    } else if cx.is_cancelled() || cx.should_yield() {return Ok(false);}
    if !cx.admit_work_step(demand)? {return Ok(false);}
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,released_bytes:demand.release_bytes})?;
    Ok(true)
}

/// ⏭️ Installs the stream only after a funded original-source effect and a fresh authority check.
pub fn publish<I:CutIdentity,S:CutSource>(
    slot:&mut Option<CutReturn<I,S>>, output:&mut Option<Phase14Handoff<I,S>>,cx:&mut StepContext<'_>,fresh:impl Fn(&S)->bool
)->Result<HandoffTurn,OriginalTurnFailure> {
    if output.is_some(){return Err(ValueError::invariant("phase14 handoff output occupied").into());}
    let Some(value)=slot.as_ref() else {return Err(ValueError::invariant("phase14 result missing").into());};
    if !value.can_finish(&fresh){return Ok(HandoffTurn::Stale);}
    if !admit(cx,handoff_demand::<I,S>(),false)? {return Ok(HandoffTurn::Waiting);}
    let grant=cx.retained_grant();
    let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
        if !effect.performed(1)? {return Ok(false);}
        let Some(value)=slot.take() else {return Err(ValueError::invariant("phase14 result disappeared"));};
        match value.finish(true,&fresh) {
            Ok((gate,source,path))=>{*output=Some(Phase14Handoff::Continue(gate,source,path));Ok(true)},
            Err(value)=>{*slot=Some(value);Ok(false)},
        }
    })? else {return Ok(HandoffTurn::Waiting);};
    cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
    Ok(if result? {HandoffTurn::Complete} else {HandoffTurn::Waiting})
}

/// ♻️ Returns all failed, stale, or canceled result owners to the original retirement driver.
pub fn retire<I:CutIdentity,S:CutSource>(
    slot:&mut Option<CutReturn<I,S>>, output:&mut Option<Phase14Handoff<I,S>>,cx:&mut StepContext<'_>
)->Result<HandoffTurn,OriginalTurnFailure> {
    if output.is_some(){return Err(ValueError::invariant("phase14 retirement output occupied").into());}
    if slot.is_none(){return Err(ValueError::invariant("phase14 result missing").into());}
    if !admit(cx,handoff_demand::<I,S>(),true)? {return Ok(HandoffTurn::Waiting);}
    let grant=cx.retained_grant();
    let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
        if !effect.performed(1)? {return Ok(false);}
        let (gate,source,path,result)=slot.take().ok_or_else(||ValueError::invariant("phase14 result disappeared"))?.abandon();
        *output=Some(Phase14Handoff::Retire(gate,source,path,result));Ok(true)
    })? else {return Ok(HandoffTurn::Waiting);};
    cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
    Ok(if result? {HandoffTurn::Complete} else {HandoffTurn::Waiting})
}
