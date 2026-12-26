//! 🔀️ Two privately prepared fields are exchanged before their shared branch is sealed.
use super::*;

/// 🧳️ A bounded branch projection retains both displaced fields until cancellation or publication.
pub struct StagedPair<B:SnapshotProjection<Output:crate::snapshot::state::fields::BranchProjectionOutput<B>>+Send+Sync+RetireOwned>{stage:Option<Box<RetainedBranchProjection<B>>>,pub sealed:Held<SealedShared<B>>,flight:Flight,phase:u8,closing:bool}
impl<B:SnapshotProjection<Output:crate::snapshot::state::fields::BranchProjectionOutput<B>>+Send+Sync+RetireOwned> Default for StagedPair<B>{fn default()->Self{Self{stage:None,sealed:Default::default(),flight:Default::default(),phase:0,closing:false}}}
impl<B:SnapshotProjection<Output:crate::snapshot::state::fields::BranchProjectionOutput<B>>+Send+Sync+RetireOwned> StagedPair<B>{
 pub fn ready(&self)->bool{!self.closing&&self.phase==6}
 pub fn begin_close(&mut self){self.closing=true;self.mark_close();}
 custody_impl!(stage,sealed);
 pub fn quote<A,C>(&self,source:RetainedCloneRef<'_,B>,body:usize,max:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase>=6||!self.flight.idle(){return Err(invalid());}
  match self.phase{
   0=>Ok((birth::<RetainedBranchProjection<B>>(),1)),
   1|4=>{let s=self.stage.as_ref().ok_or_else(invalid)?;Ok((nested(s.demand(source,body.saturating_sub(1),max)?,1)?,s.advance_work_demand(source,body.saturating_sub(1),max)?))},
   2=>Ok((nested(RetainedBranchProjection::<B>::exchange_demand::<A>(),1)?,1)),
   3=>Ok((nested(RetainedBranchProjection::<B>::exchange_demand::<C>(),1)?,1)),
   5=>Ok((nested(self.stage.as_ref().ok_or_else(invalid)?.take_demand()?,2*size_of::<Option<SealedShared<B>>>()+1)?,1)),
   _=>Err(invalid()),
  }
 }
 pub fn advance_reply<'r,A,C>(&mut self,source:RetainedCloneRef<'_,B>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,first:Exchange<'_,B>,second:Exchange<'_,B>,units:&mut u64)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if !recover{if !self.flight.idle(){return Err(invalid().into())}let(d,u)=self.quote::<A,C>(source,body,max)?;if !retained_mutation_demand_fits(d,g)||u>max||effect.remaining_work_units()?<u{return Ok(RetainedCloneStep::Progress(Default::default()))}*units=u;}
   let mut progress=RetainedCloneProgress::default();let nb=body.saturating_sub(1);
   match self.phase{
    0=>{self.stage=Some(Box::new(RetainedBranchProjection::new()));self.phase=1;progress=receipt(birth::<RetainedBranchProjection<B>>());},
    1|4=>{let stage=self.stage.as_mut().ok_or_else(invalid)?;let step=protocol::retained_routed!(self.flight,effect,recover,1,body,max,None,work,|r| stage.advance_reply(source,nb,max,&mut effect.nested(child(g,1)),r,false),stage.advance_reply(source,nb,max,&mut effect.nested(child(g,1)),r,true));progress=add(step?.progress(),1)?;if self.phase==1&&stage.raw_ready(){self.phase=2;}else if self.phase==4&&stage.ready(){self.phase=5;}},
    2=>{let stage=self.stage.as_mut().ok_or_else(invalid)?;let(_,p)=first(stage,&mut effect.nested(child(g,1)))?;self.phase=3;progress=add(p,1)?;},
    3=>{let stage=self.stage.as_mut().ok_or_else(invalid)?;let(_,p)=second(stage,&mut effect.nested(child(g,1)))?;stage.begin_seal()?;self.phase=4;progress=add(p,1)?;},
    5=>{let extra=2*size_of::<Option<SealedShared<B>>>()+1;let stage=self.stage.as_mut().ok_or_else(invalid)?;let(value,p)=stage.take(&mut effect.nested(child(g,extra)))?.ok_or_else(invalid)?;self.sealed.set(value);stage.begin_close();self.phase=6;progress=add(p,extra)?;},
    _=>return Err(invalid().into()),
   }
   admit_retained_clone_progress(g,progress,"original Energy paired branch staging")?;work=work.max(u128::from(*units)).max(u128::from(effect.performed_work().saturating_sub(base)));Ok(if self.ready(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}
crate::custody::std_cursor!([B:SnapshotProjection<Output:crate::snapshot::state::fields::BranchProjectionOutput<B>>+Send+Sync+RetireOwned] StagedPair<B>,[],|s|s.begin_close());

/// 🎭️ Runs one paired projection turn within its owning producer's retained route.
pub fn staged_pair_step<B,A,C>(stage:&mut StagedPair<B>,source:RetainedCloneRef<'_,B>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,work:&mut u128,recover:bool,first:Exchange<'_,B>,second:Exchange<'_,B>,units:&mut u64)->Result<RetainedCloneStep,RetirementPollExit> where B:SnapshotProjection<Output:crate::snapshot::state::fields::BranchProjectionOutput<B>>+Send+Sync+RetireOwned{
 let before=effect.performed_work();let mut stash=None;
 let done=crate::retained::slot(&mut stash).and_then(|reply|stage.advance_reply::<A,C>(source,body,max,effect,reply,recover,first,second,units));drop(done?);
 *work+=effect.performed_work().saturating_sub(before);
 match stash.take(){Some(result)=>Ok(result?),None=>Err(RetirementPollExit::Pending(0))}
}
