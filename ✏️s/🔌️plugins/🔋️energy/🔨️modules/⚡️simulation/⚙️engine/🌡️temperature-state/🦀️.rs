//! 🌡️ Retained paged temperature initialization, independent of solver routing.
use semio_framework_value_control_contract::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError};
use semio_framework_value_paged_list::{PagedList,PagedListReservationFailure,PagedListReservationOutcome};
use serde::{Deserialize,Serialize};

/// 🌡️ Original node temperatures grow one funded page or scalar at a time.
#[derive(Clone,Debug,Serialize,Deserialize,semio_framework_value::RetireOwned)]
pub struct TemperatureOwner { target:usize, initial:f64, values:PagedList<f64,{usize::MAX}>, cancelled:bool }
/// 🎟️ The actual original-effect result for one reservation or one scalar placement.
pub enum TemperatureTurn {
 Reservation(RetainedWorkOutcome<PagedListReservationOutcome<RetainedCloneProgress>,PagedListReservationFailure>),
 Append(RetainedWorkOutcome<RetainedCloneStep,ValueError>),
 Cancelled,
 Complete,
}
impl TemperatureOwner {
 /// 🏁️ Starts without allocating a page.
 pub fn new(target:usize,initial:f64)->Self { Self { target,initial,values:PagedList::with_page_items(32),cancelled:false } }
 /// 📏️ Number of original values published so far.
 pub fn len(&self)->usize { self.values.len() }
 /// 🔎️ Borrows one retained temperature.
 pub fn get(&self,index:usize)->Option<f64> { self.values.get(index).copied() }
 /// 🛑️ Stops further work while retaining ownership for explicit retirement.
 pub fn cancel(&mut self) { self.cancelled=true; }
 /// 📦️ Returns original pages for the caller's controlled retirement.
 pub fn into_pages(self)->PagedList<f64,{usize::MAX}> { self.values }
 /// ➡️ Advances at most one funded page reservation or one funded temperature placement.
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->TemperatureTurn {
  if self.cancelled { return TemperatureTurn::Cancelled; }
  if self.values.len()==self.target { return TemperatureTurn::Complete; }
  if !self.values.has_reserved_slot() { return TemperatureTurn::Reservation(self.values.reserve_one_funded(effect)); }
  let mut value=Some(self.initial);
  TemperatureTurn::Append(self.values.push_reserved_effect(&mut value,effect))
 }
}

/// 🪪️ Original source custody for a staged temperature initializer.
#[derive(Default)]
pub struct OpaqueSourceAuthority {
 binding:Option<semio_framework_value::retained_clone::RetainedCloneBinding>,
 closing:bool,
}
impl OpaqueSourceAuthority {
 /// 🔒️ Binds the exact original precompute source under the caller's effect.
 pub fn bind(&mut self,source:semio_framework_value::RetainedCloneRef<'_,semio_s_plugin_energy_engine_precompute::PrecomputedModel>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  if self.closing { return RetainedWorkOutcome { result:Err(ValueError::invariant("source authority is closing")),work:0 }; }
  source.bind(&mut self.binding,effect)
 }
 /// ✅️ Checks the original source authority without replacing its binding.
 pub fn verify(&self,source:semio_framework_value::RetainedCloneRef<'_,semio_s_plugin_energy_engine_precompute::PrecomputedModel>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<bool>,ValueError>{
  if self.closing { return RetainedWorkOutcome { result:Err(ValueError::invariant("source authority is closing")),work:0 }; }
  source.check_binding_paid(&self.binding,effect)
 }
 /// 📏️ Quotes the next paid original-binding retirement turn.
 pub fn close_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{semio_framework_value::retained_clone::RetainedCloneBinding::close_demand(&self.binding,body)}
 /// ♻️ Releases one original-binding step under the caller's effect.
 pub fn close(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  self.closing=true; semio_framework_value::retained_clone::RetainedCloneBinding::close_one(&mut self.binding,body,effect)
 }
 /// 🏁️ Whether the original binding has been fully released.
 pub fn is_empty(&self)->bool { self.binding.is_none() }
}

/// 🧱️ Private initializer for one exact staged opaque face.
#[derive(Clone,Debug,Serialize,Deserialize,semio_framework_value::RetireOwned)]
struct OpaqueStateInitialization {
 surface_index:usize, door_index:usize, id:u32, door:bool, nodes:usize, owner:TemperatureOwner,
}
impl OpaqueStateInitialization {
 fn new(pre:&semio_s_plugin_energy_engine_precompute::PrecomputedModel,surface_index:usize,door_index:usize,initial:f64)->Result<Option<Self>,semio_s_plugin_energy_engine_precompute::OpaqueStateOrderError>{
  use semio_s_plugin_energy_engine_precompute::OpaqueStateKind;
  Ok(pre.opaque_state_entry(surface_index,door_index)?.map(|(id,nodes,kind)|Self {
   surface_index,door_index,id:id.0,door:kind==OpaqueStateKind::Door,nodes,owner:TemperatureOwner::new(nodes,initial),
  }))
 }
 fn step(&mut self,pre:&semio_s_plugin_energy_engine_precompute::PrecomputedModel,effect:&mut RetainedAllocationEffect<'_>)->Result<TemperatureTurn,semio_s_plugin_energy_engine_precompute::OpaqueStateOrderError>{
  use semio_s_plugin_energy_engine_precompute::{OpaqueStateKind,OpaqueStateOrderError};
  let entry=pre.opaque_state_entry(self.surface_index,self.door_index)?;
  if !entry.is_some_and(|(id,nodes,kind)|id.0==self.id&&nodes==self.nodes&&(kind==OpaqueStateKind::Door)==self.door) { return Err(OpaqueStateOrderError::CursorOutOfBounds); }
  Ok(self.owner.step(effect))
 }
 fn cancel(&mut self){self.owner.cancel()}
}

/// 🪢️ Private composition of original source custody and its staged paged state.
struct BoundOpaqueInitialization {
 authority:OpaqueSourceAuthority, owner:Option<OpaqueStateInitialization>,
 close:semio_framework_value::retained_clone::RetainedCloneClose,
 surface_index:usize, door_index:usize, initial:f64, closing:bool,
}
enum BoundTurn {
 Bind(RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>),
 Verify(RetainedWorkOutcome<Option<bool>,ValueError>),
 Place(Result<TemperatureTurn,semio_s_plugin_energy_engine_precompute::OpaqueStateOrderError>),
 Ready, End,
}
impl BoundOpaqueInitialization {
 fn new(surface_index:usize,door_index:usize,initial:f64)->Self {
  Self { authority:OpaqueSourceAuthority::default(),owner:None,close:Default::default(),surface_index,door_index,initial,closing:false }
 }
 fn step(&mut self,source:semio_framework_value::RetainedCloneRef<'_,semio_s_plugin_energy_engine_precompute::PrecomputedModel>,effect:&mut RetainedAllocationEffect<'_>)->BoundTurn {
  if self.closing { return BoundTurn::Verify(RetainedWorkOutcome { result:Err(ValueError::invariant("initializer is closing")),work:0 }); }
  if self.authority.is_empty() { return BoundTurn::Bind(self.authority.bind(source,effect)); }
  let checked=self.authority.verify(source,effect);
  if !matches!(&checked.result,Ok(Some(true))) { return BoundTurn::Verify(checked); }
  if self.owner.is_none() {
   match effect.performed(1) { Ok(true)=>{}, Ok(false)=>return BoundTurn::Ready, Err(error)=>return BoundTurn::Verify(RetainedWorkOutcome { result:Err(error),work:0 }) }
   match OpaqueStateInitialization::new(source.get(),self.surface_index,self.door_index,self.initial) {
    Ok(Some(owner))=>{self.owner=Some(owner);return BoundTurn::Ready}, Ok(None)=>return BoundTurn::End,
    Err(error)=>return BoundTurn::Place(Err(error)),
   }
  }
  BoundTurn::Place(self.owner.as_mut().expect("owner present").step(source.get(),effect))
 }
 fn cancel(&mut self){self.closing=true;if let Some(owner)=self.owner.as_mut(){owner.cancel();}}
 fn is_empty(&self)->bool { self.authority.is_empty() && self.owner.is_none() && self.close.is_empty() }
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll {
  self.cancel();
  if !self.authority.is_empty() { return self.authority.close(body,effect); }
  let turn=self.close.begin_granted(&mut self.owner,effect);
  match turn.result {
   Ok(Some(step))=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome { result:Ok(step),work:turn.work }),
   Ok(None)=>self.close.step_granted(body,effect),
   Err(error)=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome { result:Err(error.into()),work:turn.work }),
  }
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value_testing_effect_bank::{EffectBank,Wallet,RetainedCloneGrant,RetainedWorkOutcome};
 fn grant()->RetainedCloneGrant { RetainedCloneGrant { maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128 } }
 fn accepted(turn:TemperatureTurn) { match turn { TemperatureTurn::Reservation(turn)=>assert!(turn.result.is_ok()), TemperatureTurn::Append(turn)=>assert!(turn.result.is_ok()), TemperatureTurn::Complete=>{}, TemperatureTurn::Cancelled=>panic!("unexpected cancellation") } }
 #[test]
 fn long_vector_cancels_and_roundtrips_without_advancing() {
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
  let n=fixture["nodes"].as_u64().unwrap() as usize; let stop=fixture["cancelAfter"].as_u64().unwrap() as usize;
  let stock=RetainedCloneGrant { maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128 }; let mut bank=EffectBank::new(Wallet::new(stock,1<<30)); let mut owner=TemperatureOwner::new(n,fixture["temperatureC"].as_f64().unwrap());
  let denied=RetainedCloneGrant { maximum_items:0, ..grant() };
  let denied_turn=bank.run_outcome(denied,1<<20,|effect| { let before=effect.performed_work(); let value=owner.step(effect); RetainedWorkOutcome { result:Ok::<_,()>(value),work:(effect.performed_work()-before) as u64 } });
  assert!(denied_turn.result.is_ok()); assert_eq!(owner.len(),0);
  for _ in 0..10000 { if owner.len()==stop { break; } let turn=bank.run_outcome(grant(),1<<20,|effect| { let before=effect.performed_work(); let value=owner.step(effect); RetainedWorkOutcome { result:Ok::<_,()>(value),work:(effect.performed_work()-before) as u64 } }); accepted(turn.result.unwrap()); }
  assert_eq!(owner.len(),stop); let saved=serde_json::to_string(&owner).unwrap(); owner.cancel();
  let result=bank.run_outcome(grant(),1<<20,|effect| { let value=owner.step(effect); RetainedWorkOutcome { result:Ok::<_,()>(value),work:0 } });
  assert!(matches!(result.result.unwrap(),TemperatureTurn::Cancelled)); assert_eq!(owner.len(),stop);
  let mut restored:TemperatureOwner=serde_json::from_str(&saved).unwrap(); assert_eq!(restored.len(),stop); for i in 0..stop { assert_eq!(restored.get(i),Some(20.0)); }
  for _ in 0..10000 { if restored.len()==n { break; } let turn=bank.run_outcome(grant(),1<<20,|effect| { let before=effect.performed_work(); let value=restored.step(effect); RetainedWorkOutcome { result:Ok::<_,()>(value),work:(effect.performed_work()-before) as u64 } }); accepted(turn.result.unwrap()); }
  assert_eq!(restored.len(),n); for i in 0..n { assert_eq!(restored.get(i),Some(20.0)); }
 }
 #[test]
 fn staged_host_and_door_are_bound_and_cancel_preserves_original_pages() {
  use semio_s_plugin_energy_engine_precompute::{PrecomputedModel,OpaqueDoorPrecompute};
  use semio_s_plugin_energy_engine_model::{EntityId,test_model_single_zone};
  let order:serde_json::Value=serde_json::from_str(include_str!("../🧠️precompute/🧪️tests/🧫️fixtures/opaque-state-order.json")).unwrap();
  let model=test_model_single_zone(); let mut pre=PrecomputedModel::build(&model,60,60).unwrap();
  let host=pre.surfaces.get(&EntityId(30)).unwrap(); let mut chain=host.chain.clone();
  chain.capacitance_j_m2k.resize(257,1.); chain.conductance_w_m2k.resize(256,1.);
  let door=OpaqueDoorPrecompute { surface_id:EntityId(30),zone_id:host.zone_id,area_m2:2.,chain,
   outside_solar_absorptance:0.7,outside_emissivity:0.9,inside_solar_absorptance:0.7,inside_emissivity:0.9,roughness_multiplier:1.52 };
  pre.opaque_doors.admit(1).unwrap(); pre.opaque_doors.insert(EntityId(29),door).unwrap();
  let host_init=OpaqueStateInitialization::new(&pre,0,1,20.).unwrap().unwrap(); assert_eq!((host_init.id,host_init.door),(order["order"][1]["id"].as_u64().unwrap() as u32,false));
  let mut init=OpaqueStateInitialization::new(&pre,0,0,20.).unwrap().unwrap(); assert_eq!((init.id,init.door,init.nodes),(order["order"][0]["id"].as_u64().unwrap() as u32,true,257));
  let stock=RetainedCloneGrant { maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128 };
  let mut bank=EffectBank::new(Wallet::new(stock,1<<30));
  for _ in 0..10000 { if init.owner.len()==64 { break; } let turn=bank.run_outcome(grant(),1<<20,|effect| { let before=effect.performed_work(); let result=init.step(&pre,effect); RetainedWorkOutcome { result,work:(effect.performed_work()-before) as u64 } }); accepted(turn.result.unwrap()); }
  assert_eq!(init.owner.len(),64); init.cancel();
  let cancelled=bank.run_outcome(grant(),1<<20,|effect| RetainedWorkOutcome { result:init.step(&pre,effect),work:0 });
  assert!(matches!(cancelled.result.unwrap(),TemperatureTurn::Cancelled)); assert_eq!(init.owner.len(),64);
  pre.opaque_doors.get_mut(&EntityId(29)).unwrap().chain.capacitance_j_m2k.push(1.);
  let changed=bank.run_outcome(grant(),1<<20,|effect| RetainedWorkOutcome { result:init.step(&pre,effect),work:0 });
  assert!(changed.result.is_err());
  let mut original=Some(init); let mut close=semio_framework_value::retained_clone::RetainedCloneClose::default();
  let mut wallet=semio_framework_value::AuthoringWallet::self_funded();
  for _ in 0..10000 {
   if original.is_none() && close.is_empty() { break; }
   let g=grant(); let (widened,work)=semio_framework_value::invocation_extent(g,1000).unwrap();
   let step=wallet.run(widened,work,|effect|semio_framework_value_control_contract::invoke_original(effect,Some((g,1000)),|effect|match close.begin_granted(&mut original,effect).result.unwrap(){
    Some(step)=>Ok(step),None=>match close.step_granted(g.maximum_copy_bytes,effect){semio_framework_value::RetainedWorkPoll::Complete(done)=>done.result,semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("retirement suspended")}
   })).unwrap().expect("funded retirement").output.expect("original retirement").unwrap();
   assert!(step.progress().fits(g));
  }
  assert!(original.is_none() && close.is_empty());
 }

 #[test]
 fn equal_shape_foreign_source_is_refused_and_original_binding_closes() {
  use semio_framework_value_clone_source_testing::FixtureSource;
  let left=FixtureSource::from_owner(semio_s_plugin_energy_engine_precompute::PrecomputedModel::default());
  let foreign=FixtureSource::from_owner(semio_s_plugin_energy_engine_precompute::PrecomputedModel::default());
  let stock=RetainedCloneGrant { maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128 };
  let mut bank=EffectBank::new(Wallet::new(stock,1<<30)); let mut binding=OpaqueSourceAuthority::default();
  for _ in 0..1000 { if !binding.is_empty(){break} let turn=bank.run_outcome(grant(),1<<20,|effect|binding.bind(left.borrow(),effect)); assert!(turn.result.is_ok()); }
  assert!(!binding.is_empty());
  let own=bank.run_outcome(grant(),1<<20,|effect|binding.verify(left.borrow(),effect)); assert_eq!(own.result.unwrap(),Some(true));
  let other=bank.run_outcome(grant(),1<<20,|effect|binding.verify(foreign.borrow(),effect)); assert!(other.result.is_err());
  for _ in 0..10000 { if binding.is_empty(){break} let result=bank.run(grant(),1<<20,|effect|binding.close(4096,effect)).0;
   if let semio_framework_value::RetainedWorkPoll::Complete(turn)=result { assert!(turn.result.is_ok()); }
  }
  assert!(binding.is_empty());
 }

 #[test]
 fn bound_initializer_refuses_equal_foreign_source_and_retires_both_owners() {
  use semio_framework_value_clone_source_testing::FixtureSource;
  let model=semio_s_plugin_energy_engine_model::test_model_single_zone();
  let mut pre=semio_s_plugin_energy_engine_precompute::PrecomputedModel::build(&model,60,60).unwrap();
  let host=pre.surfaces.get_mut(&semio_s_plugin_energy_engine_model::EntityId(30)).unwrap();
  host.chain.capacitance_j_m2k.resize(257,1.); host.chain.conductance_w_m2k.resize(256,1.);
  let left=FixtureSource::from_owner(pre.clone()); let foreign=FixtureSource::from_owner(pre);
  let stock=RetainedCloneGrant { maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128 };
  let mut bank=EffectBank::new(Wallet::new(stock,1<<30)); let mut init=BoundOpaqueInitialization::new(0,0,20.);
  for _ in 0..10000 {
   if init.owner.as_ref().is_some_and(|owner|owner.owner.len()==64) { break; }
   let turn=bank.run_outcome(grant(),1<<20,|effect| { let before=effect.performed_work(); let result=init.step(left.borrow(),effect); RetainedWorkOutcome { result:Ok::<_,()>(result),work:(effect.performed_work()-before) as u64 } });
   match turn.result.unwrap() { BoundTurn::Bind(t)=>assert!(t.result.is_ok()),BoundTurn::Verify(t)=>assert!(t.result.is_ok()),BoundTurn::Place(t)=>accepted(t.unwrap()),BoundTurn::Ready=>{},BoundTurn::End=>panic!("unexpected end") }
  }
  assert_eq!(init.owner.as_ref().unwrap().owner.len(),64);
  let rejected=bank.run_outcome(grant(),1<<20,|effect| { let before=effect.performed_work(); let result=init.step(foreign.borrow(),effect); RetainedWorkOutcome { result:Ok::<_,()>(result),work:(effect.performed_work()-before) as u64 } });
  assert!(matches!(rejected.result.unwrap(),BoundTurn::Verify(turn) if turn.result.is_err()));
  assert_eq!(init.owner.as_ref().unwrap().owner.len(),64); init.cancel();
  for _ in 0..10000 { if init.is_empty(){break} let result=bank.run(grant(),1<<20,|effect|init.close_step(4096,effect)).0;
   if let semio_framework_value::RetainedWorkPoll::Complete(turn)=result { assert!(turn.result.is_ok()); }
  }
  assert!(init.is_empty());
 }

}
