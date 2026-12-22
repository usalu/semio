//! 🌱️ A funded, incrementally initialized admitted surface map.
use super::{AdmittedSurfaceEntry,AdmittedSurfaceMap,SCENE_SURFACE_CAPACITY};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value_native_storage::{NativeOwnedStorage,NativeSeedTemplate};
use semio_framework_value_control_contract::OriginalWorkBindingIdentity;
use std::mem::{size_of,MaybeUninit};

type Slots<T>=[Option<AdmittedSurfaceEntry<T>>;SCENE_SURFACE_CAPACITY];
struct Metadata { epochs:[u64;SCENE_SURFACE_CAPACITY], order:[Option<u16>;SCENE_SURFACE_CAPACITY] }

unsafe fn slot_size<T>(_:*mut MaybeUninit<Slots<T>>,part:usize)->Option<usize>{(part<SCENE_SURFACE_CAPACITY).then_some(size_of::<Option<AdmittedSurfaceEntry<T>>>())}
unsafe fn slot_write<T>(target:*mut MaybeUninit<Slots<T>>,part:usize)->bool{if part>=SCENE_SURFACE_CAPACITY{return false}unsafe{target.cast::<Option<AdmittedSurfaceEntry<T>>>().add(part).write(None)};true}
fn slots_template<T>()->NativeSeedTemplate<Slots<T>>{unsafe{NativeSeedTemplate::fields("admitted-surface-slots-v1",SCENE_SURFACE_CAPACITY,slot_size::<T>,slot_write::<T>)}}
unsafe fn metadata_size(_: *mut MaybeUninit<Metadata>,part:usize)->Option<usize>{if part<SCENE_SURFACE_CAPACITY{Some(size_of::<u64>())}else if part<2*SCENE_SURFACE_CAPACITY{Some(size_of::<Option<u16>>())}else{None}}
unsafe fn metadata_write(target:*mut MaybeUninit<Metadata>,part:usize)->bool{let target=target.cast::<Metadata>();if part<SCENE_SURFACE_CAPACITY{unsafe{std::ptr::addr_of_mut!((*target).epochs).cast::<u64>().add(part).write(0)};true}else if part<2*SCENE_SURFACE_CAPACITY{unsafe{std::ptr::addr_of_mut!((*target).order).cast::<Option<u16>>().add(part-SCENE_SURFACE_CAPACITY).write(None)};true}else{false}}
fn metadata_template()->NativeSeedTemplate<Metadata>{unsafe{NativeSeedTemplate::fields("admitted-surface-metadata-v1",2*SCENE_SURFACE_CAPACITY,metadata_size,metadata_write)}}
fn step(poll:RetainedWorkPoll<RetainedCloneStep,ValueError>)->Result<RetainedCloneStep,ValueError>{match poll{RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{work:0}=>Ok(RetainedCloneStep::Progress(Default::default())),RetainedWorkPoll::Pending{..}=>Err(ValueError::invariant("surface birth has unsettled work"))}}

/// 🪣️ Holds both partially seeded allocations until exact map publication or paid close.
pub struct AdmittedSurfaceMapBirth<T>{binding:Option<OriginalWorkBindingIdentity>,slots:NativeOwnedStorage<Slots<T>>,metadata:NativeOwnedStorage<Metadata>,slots_box:Option<Box<Slots<T>>>,metadata_box:Option<Box<Metadata>>}
impl<T> Default for AdmittedSurfaceMapBirth<T>{fn default()->Self{Self{binding:None,slots:NativeOwnedStorage::empty(),metadata:NativeOwnedStorage::empty(),slots_box:None,metadata_box:None}}}
impl<T> AdmittedSurfaceMapBirth<T>{
 pub fn is_ready(&self)->bool{self.slots_box.is_some()&&self.metadata_box.is_some()}
 pub fn is_empty(&self)->bool{self.binding.is_none()&&self.slots.terminal_is_empty()&&self.metadata.terminal_is_empty()&&self.slots_box.is_none()&&self.metadata_box.is_none()}
 pub fn next_demand(&self)->(RetirementDemand,u64){
  if self.binding.is_none(){return(RetirementDemand{copy_bytes:size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()},1)}
  if self.slots_box.is_none(){if !self.slots.reserved(){return(NativeOwnedStorage::<Slots<T>>::reserve_demand(),1)}if !self.slots.initialized(){return(self.slots.template_seed_demand(slots_template()).expect("fixed surface slots seed"),1)}return(NativeOwnedStorage::<Slots<T>>::box_demand(),1)}
  if self.metadata_box.is_none(){if !self.metadata.reserved(){return(NativeOwnedStorage::<Metadata>::reserve_demand(),1)}if !self.metadata.initialized(){return(self.metadata.template_seed_demand(metadata_template()).expect("fixed surface metadata seed"),1)}return(NativeOwnedStorage::<Metadata>::box_demand(),1)}
  (RetirementDemand::default(),0)
 }
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.binding.is_none(){if effect.work_source_turn().is_none(){return Err(ValueError::invariant("surface birth requires original Source"))}let(demand,work)=self.next_demand();if !effect.funds(demand,work)?||!effect.performed(work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.binding=Some(OriginalWorkBindingIdentity::from_effect(effect));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
  if !self.binding.is_some_and(|binding|binding.admits_between_actions(effect,false)){return Err(ValueError::invariant("surface birth changed original Source"))}
  if self.slots_box.is_none(){if !self.slots.reserved(){return step(self.slots.reserve_empty(effect))}if !self.slots.initialized(){return self.slots.initialize_template_between_source_actions(slots_template(),effect).result}return step(self.slots.take_box_into(&mut self.slots_box,effect))}
  if self.metadata_box.is_none(){if !self.metadata.reserved(){return step(self.metadata.reserve_empty(effect))}if !self.metadata.initialized(){return self.metadata.initialize_template_between_source_actions(metadata_template(),effect).result}return step(self.metadata.take_box_into(&mut self.metadata_box,effect))}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
 pub fn transfer_demand()->(RetirementDemand,u64){(RetirementDemand{copy_bytes:size_of::<Option<AdmittedSurfaceMap<T>>>()+size_of::<Metadata>()+size_of::<Option<Box<Slots<T>>>>()+size_of::<Option<Box<Metadata>>>()+size_of::<Option<OriginalWorkBindingIdentity>>(),release_bytes:size_of::<Metadata>(),depth:1,..Default::default()},1)}
 pub fn take(&mut self,output:&mut Option<AdmittedSurfaceMap<T>>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !self.binding.is_some_and(|binding|binding.admits_between_actions(effect,false)){return Err(ValueError::invariant("surface birth changed original Source"))}if !self.is_ready()||output.is_some(){return Err(ValueError::invariant("surface map transfer requires ready owner and empty output"))}let(demand,work)=Self::transfer_demand();if !effect.funds(demand,work)?{return Ok(None)}if !effect.performed(work)?{return Ok(None)}
  let slots=self.slots_box.take().expect("ready surface slots");let metadata=self.metadata_box.take().expect("ready surface metadata");let Metadata{epochs,order}=*metadata;
  *output=Some(AdmittedSurfaceMap{slots,epochs,order,order_len:0,external_reservations:0,fault:None,rejected:None,retired:None,closing:false});self.binding=None;
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
 }
 pub fn close_demand(&self)->RetirementDemand{
  if self.metadata_box.is_some(){return RetirementDemand{copy_bytes:size_of::<Option<Box<Metadata>>>(),release_bytes:size_of::<Metadata>(),depth:1,..Default::default()}}
  if self.metadata.reserved(){return if self.metadata.initialized(){NativeOwnedStorage::<Metadata>::box_demand()}else{self.metadata.release_demand()}}
  if self.slots_box.is_some(){return RetirementDemand{copy_bytes:size_of::<Option<Box<Slots<T>>>>(),release_bytes:size_of::<Slots<T>>(),depth:1,..Default::default()}}
  if self.slots.reserved(){return if self.slots.initialized(){NativeOwnedStorage::<Slots<T>>::box_demand()}else{self.slots.release_demand()}}
  if self.binding.is_some(){return RetirementDemand{copy_bytes:size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()}}
  RetirementDemand::default()
 }
 /// 🧹️ Retires only the seed-owned allocation; every private slot is still None, so raw release skips no live value.
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.binding.is_some_and(|binding|!binding.admits_between_actions(effect,false)){return Err(ValueError::invariant("surface birth changed original Source"))}let demand=self.close_demand();if !effect.funds(demand,1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if self.metadata_box.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}drop(self.metadata_box.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))}
  if self.metadata.reserved(){return if self.metadata.initialized(){step(self.metadata.take_box_into(&mut self.metadata_box,effect))}else{self.metadata.release_between_source_actions(effect).result}}
  if self.slots_box.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let slots=self.slots_box.take().expect("retained empty surface slots");let layout=std::alloc::Layout::new::<Slots<T>>();let pointer=Box::into_raw(slots).cast::<u8>();if layout.size()!=0{unsafe{std::alloc::dealloc(pointer,layout)}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))}
  if self.slots.reserved(){return if self.slots.initialized(){step(self.slots.take_box_into(&mut self.slots_box,effect))}else{self.slots.release_between_source_actions(effect).result}}
  if self.binding.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.binding=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
}

#[cfg(test)]
#[path="🧪️birth.rs"]
mod tests;
