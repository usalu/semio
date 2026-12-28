//! 🏗️ Builds the persistent rows of a model straight from its canonical value. The caller has already checked the value
//! against the plain model, so a refusal here is an internal one: it leaks the few rows built before it instead of
//! dropping a sealed owner.
use super::*;
use semio_framework_value::{DslValue,FromValue,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneStep};
use semio_framework_value::shared_issuance::SharedIssuer;
use semio_framework_value_native_owned::AuthoringWallet;
use semio_framework_value_persistent::list::persistent::PersistentListBuilder;
use std::mem::{forget,ManuallyDrop};

const DESK_WORK:u64=1<<20;
const SEAL_STEPS:usize=64;
const CLOSE_BYTES:usize=1<<16;

fn unsettled()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"an energy row was left unfinished")}

/// 🪑️ The authoring stock one synchronous construction spends.
pub struct Desk{wallet:AuthoringWallet}
impl Default for Desk{fn default()->Self{Self{wallet:AuthoringWallet::self_funded()}}}
impl Desk{
 fn grant(demand:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}
 fn run<R>(&mut self,demand:RetirementDemand,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Result<R,ValueError>{
  self.wallet.run(Self::grant(demand),DESK_WORK,operation)?.map(|done|done.output).ok_or_else(unsettled)
 }
 fn answer(&mut self,demand:RetirementDemand,call:impl for<'r,'e,'a> FnOnce(&'e mut RetainedAllocationEffect<'a>,OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>)->Result<(),ValueError>{
  let mut slot=None;
  self.run(demand,|effect|->Result<(),ValueError>{drop(call(effect,OriginalEffectReply::borrow(&mut slot)?)?);Ok(())})??;
  slot.take().ok_or_else(unsettled)?.map(|_|())
 }
 /// 🔏️ Seals one value into its shared owner.
 pub fn seal<T:RetireOwned+Send+Sync+'static>(&mut self,value:T)->Result<SealedShared<T>,ValueError>{
  let demand=SealedShared::<T>::source_admission_demand()?;
  let(mut input,mut output)=(Some(value),None);
  for _ in 0..SEAL_STEPS{
   let turn=self.run(demand,|effect|SealedShared::<T>::admit_from(&mut input,SharedIssuer::owned(),&mut output,effect));
   if let Err(error)=turn.and_then(|turn|turn.result.map(|_|())){forget(input);return Err(error)}
   if let Some(sealed)=output.take(){return Ok(sealed)}
  }
  forget(input);Err(unsettled())
 }
 /// 📋️ Lists sealed rows in their order.
 pub fn list<T:RetireOwned+Send+Sync+'static>(&mut self,rows:Vec<SealedShared<T>>)->Result<PersistentList<T>,ValueError>{
  let mut builder=ManuallyDrop::new(PersistentListBuilder::new(rows.len()));
  for row in rows{
   while !builder.accepts_row(){let demand=builder.demand()?;self.answer(demand,|effect,reply|builder.advance_into(effect,reply))?;}
   let mut row=ManuallyDrop::new(Some(row));let demand=builder.adopt_demand()?;
   self.answer(demand,|effect,reply|builder.adopt_into(&mut row,effect,reply))?;
  }
  let demand=builder.finish_demand()?;self.answer(demand,|effect,reply|builder.finish_into(effect,reply))?;
  while !builder.output_ready(){let demand=builder.demand()?;self.answer(demand,|effect,reply|builder.advance_into(effect,reply))?;}
  let mut list=None;let demand=builder.take_demand()?;self.answer(demand,|effect,reply|builder.take_into(&mut list,effect,reply))?;
  let list=ManuallyDrop::new(list.ok_or_else(unsettled)?);
  let demand=builder.begin_close_demand();self.run(demand,|effect|builder.begin_close_paid(effect))?.result?;
  while !builder.terminal_is_empty(){
   let demand=builder.close_demand(CLOSE_BYTES)?;let mut slot=None;
   self.wallet.run_invoked(Self::grant(RetirementDemand{copy_bytes:CLOSE_BYTES,..demand}),DESK_WORK,|effect|->Result<(),ValueError>{drop(builder.close_into(CLOSE_BYTES,effect,OriginalEffectReply::borrow(&mut slot)?)?);Ok(())})?.ok_or_else(unsettled)?.output?;
   slot.take().ok_or_else(unsettled)?.map_err(|failure:semio_framework_value::OriginalRetirementFailure|failure.into_value_error())?;
  }
  drop(ManuallyDrop::into_inner(builder));
  Ok(ManuallyDrop::into_inner(list))
 }
}

/// 🏗️ A part of the persistent model that is built straight from its canonical value.
pub trait Direct:Sized{fn direct(value:&DslValue,desk:&mut Desk)->Result<Self,ValueError>;}

macro_rules! plain{($($kind:ty),*$(,)?)=>{$(impl Direct for $kind{fn direct(value:&DslValue,_:&mut Desk)->Result<Self,ValueError>{<$kind as FromValue>::from_value(value.clone())}})*};}
plain!(bool,u8,u32,f64,String,EntityId,ScheduleId,SurfaceClass,OutsideBoundary,SurfaceRoughness,GasKind,ZoneEquipmentType,SizingType,SetpointManagerKind,RoomAirModelType,PlantLoopType,PhotovoltaicMounting,OutputReportFrequency,FaultType,DesignDayType,crate::schedule::ScheduleInterpolation,crate::schedule::ScheduleLimits,crate::air_exchange::InfiltrationMethod,crate::calendar::RunPeriod,[f64;12],[f64;24],[ScheduleId;7]);
plain!(AirHeatingCoilDesign,AirCoolingCoilDesign,AirEconomizerDesign);
impl<T:FromValue> Direct for Vec<T>{fn direct(value:&DslValue,_:&mut Desk)->Result<Self,ValueError>{Self::from_value(value.clone())}}
impl<T:Direct> Direct for Option<T>{fn direct(value:&DslValue,desk:&mut Desk)->Result<Self,ValueError>{if matches!(value,DslValue::Null){Ok(None)}else{T::direct(value,desk).map(Some)}}}
impl<T:Direct+RetireOwned+Send+Sync+'static> Direct for SealedShared<T>{fn direct(value:&DslValue,desk:&mut Desk)->Result<Self,ValueError>{let value=T::direct(value,desk)?;desk.seal(value)}}
impl<T:Direct+RetireOwned+Send+Sync+'static> Direct for PersistentList<T>{
 fn direct(value:&DslValue,desk:&mut Desk)->Result<Self,ValueError>{
  let DslValue::Array(values)=value else{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"an energy collection is not a list"))};
  let mut rows=ManuallyDrop::new(Vec::with_capacity(values.len()));
  for value in values{rows.push(SealedShared::direct(value,desk)?);}
  desk.list(ManuallyDrop::into_inner(rows))
 }
}

/// 🧾️ The value of one record field; an absent one reads as null.
pub fn field<'a>(value:&'a DslValue,name:&str)->&'a DslValue{value.get(name).unwrap_or(&DslValue::Null)}

macro_rules! direct_record{($name:ident {$($(#[$meta:meta])* $view:vis $field:ident:$kind:ty),*$(,)?})=>{
 impl $crate::direct::Direct for $name{
  fn direct(value:&semio_framework_value::DslValue,desk:&mut $crate::direct::Desk)->Result<Self,semio_framework_value::ValueError>{
   $(let $field=std::mem::ManuallyDrop::new(<$kind as $crate::direct::Direct>::direct($crate::direct::field(value,stringify!($field)),desk)?);)*
   Ok(Self{$($field:std::mem::ManuallyDrop::into_inner($field)),*})
  }
 }
};}
pub(crate) use direct_record;

impl Direct for EnergyModelState{
 fn direct(value:&DslValue,desk:&mut Desk)->Result<Self,ValueError>{
  let identity=ManuallyDrop::new(SealedShared::direct(value,desk)?);let geometry=ManuallyDrop::new(SealedShared::direct(value,desk)?);
  let materials=ManuallyDrop::new(SealedShared::direct(value,desk)?);let loads=ManuallyDrop::new(SealedShared::direct(value,desk)?);
  let controls=ManuallyDrop::new(SealedShared::direct(value,desk)?);let systems=ManuallyDrop::new(SealedShared::direct(value,desk)?);
  let generation=ManuallyDrop::new(SealedShared::direct(value,desk)?);let outputs=ManuallyDrop::new(SealedShared::direct(value,desk)?);
  Ok(Self{identity:ManuallyDrop::into_inner(identity),geometry:ManuallyDrop::into_inner(geometry),materials:ManuallyDrop::into_inner(materials),loads:ManuallyDrop::into_inner(loads),controls:ManuallyDrop::into_inner(controls),systems:ManuallyDrop::into_inner(systems),generation:ManuallyDrop::into_inner(generation),outputs:ManuallyDrop::into_inner(outputs)})
 }
}
