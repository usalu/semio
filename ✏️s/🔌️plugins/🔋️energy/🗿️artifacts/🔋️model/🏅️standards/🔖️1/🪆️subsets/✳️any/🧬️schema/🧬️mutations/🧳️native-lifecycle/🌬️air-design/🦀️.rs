//! 🌬️ Original-source validation of an atomic central-air authoring payload.
use crate::{construction::RowCreationValidation,custody::{self,Bound,Cursor},retained::{Done,Flight,Reply,conclude},row::{RowOutcome,air_design::{NativeAirSystemDesign,validation::AirDesignValidation}},scalar::{Quote,add,bind,child,invalid,nested,receipt,scalar},snapshot::original::EnergyModelSnapshot};
use semio_framework_value::{RetainedAllocationEffect,RetirementPollExit,ValueError,retained_clone::{RetainedCloneRef,RetainedCloneProgress,RetainedCloneStep,admit_retained_clone_progress}};
use protocol::retained_mutation_demand_fits;
use std::mem::size_of;
#[path="🧱️atomic/🦀️.rs"]mod atomic;pub use atomic::{AtomicAirDesignPath,AtomicAirDesignPreparation};

/// 🧭️ A payload exposes its actual optional design without constructing a numerical mirror.
pub trait AirDesignValidationPath:Send+Sync+'static {
 type Payload:Send+Sync+'static;
 fn design(payload:&Self::Payload)->Option<&NativeAirSystemDesign>;
 fn valid_target(payload:&Self::Payload)->bool;
}

/// 🧳️ The payload and original document remain bound while each validation step is funded.
pub struct RetainedAirDesignValidation<P:AirDesignValidationPath> {
 input:Bound,original:Bound,validator:AirDesignValidation,result:Option<Option<RowOutcome>>,body:Option<usize>,phase:u8,closing:bool,flight:Flight,marker:std::marker::PhantomData<fn()->P>,
}
impl<P:AirDesignValidationPath> RetainedAirDesignValidation<P> {
 /// 🌱️ Starts an empty retained validation cursor.
 pub fn new()->Self{Self{input:Default::default(),original:Default::default(),validator:Default::default(),result:None,body:None,phase:0,closing:false,flight:Default::default(),marker:Default::default()}}
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(input,original);
}
semio_s_artifact_energy_model_native_mutations::std_cursor!([P:AirDesignValidationPath] RetainedAirDesignValidation<P>,[],|s|s.begin_close());
impl<P:AirDesignValidationPath> RowCreationValidation<P::Payload> for RetainedAirDesignValidation<P> {
 fn quote(&self,input:RetainedCloneRef<'_,P::Payload>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64)->Result<Quote,ValueError>{
  if self.closing||self.result.is_some()||self.body.is_some_and(|held|held!=body)||!self.flight.idle(){return Err(invalid())}input.check_binding(&self.input.0)?;original.check_binding(&self.original.0)?;
  match self.phase{
   0=>Ok((nested(scalar(input.binding_copy_bytes()+if self.body.is_none(){size_of::<usize>()}else{0}),1)?,input.binding_work_demand(&self.input.0)?)),
   1=>Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?)),
   2=>if !P::valid_target(input.get())||P::design(input.get()).is_none(){Ok((scalar(1),1))}else{let view=original.get().model.read();Ok((nested(self.validator.demand(&view)?,1)?,self.validator.work_demand(&view)?.min(max.saturating_add(1))))},
   _=>Err(invalid()),
  }
 }
 fn advance_reply<'r>(&mut self,input:RetainedCloneRef<'_,P::Payload>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if recover||!self.flight.idle(){return Err(invalid().into())}
   let(demand,units)=self.quote(input,original,body,max)?;
   if units>max||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
   let body_birth=if self.body.is_none(){size_of::<usize>()}else{0};self.body=Some(body);
   let progress=match self.phase{
    0=>{let extra=1+body_birth;let progress=bind(input,&mut self.input,&mut effect.nested(child(grant,extra)),&mut work)?;self.phase=1;add(progress,extra)?},
    1=>{let progress=bind(original,&mut self.original,&mut effect.nested(child(grant,1)),&mut work)?;self.phase=2;add(progress,1)?},
    2 if !P::valid_target(input.get())=>{if !effect.performed(units)?{return Err(invalid().into())}self.result=Some(Some(RowOutcome::Invalid));receipt(scalar(1))},
    2=>match P::design(input.get()){
     None=>{if !effect.performed(units)?{return Err(invalid().into())}self.result=Some(None);receipt(scalar(1))},
     Some(design)=>{let view=original.get().model.read();if !effect.performed(units)?{return Err(invalid().into())}match self.validator.step(design,&view,child(grant,1),units){Ok((done,progress))=>{if done{self.result=Some(None)}add(progress,1)?},Err(_)=>{self.result=Some(Some(RowOutcome::Invalid));receipt(scalar(1))}}},
    },
    _=>return Err(invalid().into()),
   };
   admit_retained_clone_progress(grant,progress,"original central-air validation")?;
   work=work.max(u128::from(units)).max(u128::from(effect.performed_work().saturating_sub(base)));
   Ok(if self.result.is_some(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn result(&self)->Option<Option<RowOutcome>>{self.result}
}
