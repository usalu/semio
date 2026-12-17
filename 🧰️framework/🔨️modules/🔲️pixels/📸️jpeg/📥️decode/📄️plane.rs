//! 🧱 JPEG working storage backed by independently funded and retired pages.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value_persistent::list::{PagedList,PagedListReservationOutcome};
pub struct JpegPagedPlane<T,const N:usize>{values:PagedList<T,N>}
impl<T,const N:usize> Default for JpegPagedPlane<T,N>{fn default()->Self{Self{values:PagedList::default()}}}
impl<T,const N:usize> JpegPagedPlane<T,N>{
 pub fn has_reserved_slot(&self)->bool{self.values.has_reserved_slot()}
 pub fn len(&self)->usize{self.values.len()}
 pub fn is_empty(&self)->bool{self.values.is_empty()}
 pub fn get(&self,index:usize)->Option<&T>{self.values.get(index)}
 pub fn get_mut(&mut self,index:usize)->Option<&mut T>{self.values.get_mut(index)}
 pub fn next_demand(&self)->Result<RetirementDemand,ValueError>{
  if self.values.has_reserved_slot(){return Ok(RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()})}
  Ok(RetirementDemand{copy_bytes:self.values.next_reserve_copy_byte_demand().map_err(ValueError::from)?,capacity_bytes:self.values.next_allocation_bytes().map_err(ValueError::from)?,depth:self.values.next_reserve_depth_demand().map_err(ValueError::from)?,..Default::default()})
 }
 pub fn reserve(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.values.has_reserved_slot(){return Ok(Default::default())}
  let turn=self.values.reserve_one_funded(effect);
  match turn.result.map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"JPEG page allocation refused"))?{
   PagedListReservationOutcome::Denied=>Ok(Default::default()),
   PagedListReservationOutcome::Ready(receipt)=>Ok(receipt),
  }
 }
 pub fn fill(&mut self,value:T,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> where T:Copy{
  let count=maximum.min(self.values.capacity()-self.values.len()).min(effect.grant().maximum_copy_bytes/size_of::<T>().max(1)).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
  if count==0||effect.grant().maximum_items==0||effect.grant().maximum_depth==0||!effect.performed(count as u64)?{return Ok(Default::default())}
  for _ in 0..count{self.values.push_reserved(value).map_err(|_|ValueError::invariant("JPEG page lost its funded slot"))?;}
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:count*size_of::<T>(),..Default::default()})
 }
 pub fn push(&mut self,value:T,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> where T:Copy{
  if !self.values.has_reserved_slot()||effect.grant().maximum_items==0||effect.grant().maximum_depth==0||effect.grant().maximum_copy_bytes<size_of::<T>()||!effect.performed(1)?{return Ok(Default::default())}
  self.values.push_reserved(value).map_err(|_|ValueError::invariant("JPEG page lost its funded slot"))?;
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<T>(),..Default::default()})
 }
}
impl<T,const N:usize> std::ops::Index<usize> for JpegPagedPlane<T,N>{type Output=T;fn index(&self,index:usize)->&T{&self.values[index]}}
impl<T,const N:usize> std::ops::IndexMut<usize> for JpegPagedPlane<T,N>{fn index_mut(&mut self,index:usize)->&mut T{&mut self.values[index]}}
pub fn rgba_demand(values:&PagedList<[u8;4],{usize::MAX}>,remaining:usize)->Result<RetirementDemand,ValueError>{
 if values.has_reserved_slot(){return Ok(RetirementDemand{copy_bytes:remaining.min(64)*4,depth:1,..Default::default()})}
 Ok(RetirementDemand{copy_bytes:values.next_reserve_copy_byte_demand().map_err(ValueError::from)?,capacity_bytes:values.next_allocation_bytes().map_err(ValueError::from)?,depth:values.next_reserve_depth_demand().map_err(ValueError::from)?,..Default::default()})
}
pub fn rgba_fill(values:&mut PagedList<[u8;4],{usize::MAX}>,remaining:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
 if !values.has_reserved_slot(){
  return match values.reserve_one_funded(effect).result.map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"JPEG raster page refused"))?{PagedListReservationOutcome::Denied=>Ok(Default::default()),PagedListReservationOutcome::Ready(receipt)=>Ok(receipt)}
 }
 let count=remaining.min(64).min(values.capacity()-values.len()).min(effect.grant().maximum_copy_bytes/4).min(usize::try_from(effect.remaining_work_units()?/4).unwrap_or(usize::MAX));
 if count==0||effect.grant().maximum_items==0||effect.grant().maximum_depth==0||!effect.performed((count*4)as u64)?{return Ok(Default::default())}
 for _ in 0..count{values.push_reserved([0;4]).map_err(|_|ValueError::invariant("JPEG raster lost its funded slot"))?;}
 Ok(RetainedCloneProgress{copied_items:1,copied_bytes:count*4,..Default::default()})
}
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct JpegPagedOctets{values:semio_framework_value::paged::PagedBytes<{usize::MAX}>}
impl JpegPagedOctets{
 pub fn len(&self)->usize{self.values.len()}
 pub fn has_reserved_slot(&self)->bool{self.values.retained_bytes().has_reserved_slot()}
 pub fn next_demand(&self)->Result<RetirementDemand,ValueError>{if self.has_reserved_slot(){return Ok(RetirementDemand{copy_bytes:1,depth:1,..Default::default()})}self.values.byte_backing_demand()}
 pub fn reserve(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.has_reserved_slot(){return Ok(Default::default())}
  match self.values.retained_bytes_mut().reserve_one_funded(effect).result.map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"JPEG sample page refused"))?{
   PagedListReservationOutcome::Denied=>Ok(Default::default()),PagedListReservationOutcome::Ready(receipt)=>Ok(receipt)
  }
 }
 pub fn fill(&mut self,value:u8,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let count=maximum.min(self.values.cold_free_slots()).min(effect.grant().maximum_copy_bytes).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
  if count==0||effect.grant().maximum_items==0||effect.grant().maximum_depth==0||!effect.performed(count as u64)?{return Ok(Default::default())}
  for _ in 0..count{self.values.push_reserved_byte(value)?;}
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})
 }
}
impl std::ops::Index<usize> for JpegPagedOctets{type Output=u8;fn index(&self,index:usize)->&u8{&self.values.retained_bytes()[index]}}
impl std::ops::IndexMut<usize> for JpegPagedOctets{fn index_mut(&mut self,index:usize)->&mut u8{&mut self.values.retained_bytes_mut()[index]}}
impl<const N:usize> semio_framework_value::retirement::RetireOwned for JpegPagedPlane<[i32;64],N>{
 type RetirementCursor=semio_framework_value::retirement::PagedListRetirement<[i32;64],N>;
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement::PagedListRetirement::from_plain_pages(self.values).ok().expect("JPEG coefficient blocks are plain")}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
