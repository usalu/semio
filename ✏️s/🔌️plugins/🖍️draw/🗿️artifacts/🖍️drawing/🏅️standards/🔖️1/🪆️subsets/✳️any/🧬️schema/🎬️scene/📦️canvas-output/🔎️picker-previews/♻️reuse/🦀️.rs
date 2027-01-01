//! ♻️ Paid proof and atomic ownership transfer of a complete ready picker catalogue.
use super::*;

/// 🪜️ Whether an unchanged visual's ready catalogue is proven reusable.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PickerReuseStatus{Pending,Ready,Unavailable}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Binding{build:u64,epoch:u64,owner:usize,entries:usize,len:usize,capacity:usize,old_assets:usize,old_len:usize,new_assets:usize,new_len:usize}
impl Binding{
 fn new(build:u64,old:&PickerPreviews,old_assets:&[RasterSceneAsset],new_assets:&[RasterSceneAsset])->Self{Self{build,epoch:old.epoch,owner:std::ptr::from_ref(old) as usize,entries:old.entries.as_ptr() as usize,len:old.entries.len(),capacity:old.entries.capacity(),old_assets:old_assets.as_ptr() as usize,old_len:old_assets.len(),new_assets:new_assets.as_ptr() as usize,new_len:new_assets.len()}}
 fn old_matches(self,build:u64,old:&PickerPreviews)->bool{self.build==build&&self.epoch==old.epoch&&self.owner==std::ptr::from_ref(old) as usize&&self.entries==old.entries.as_ptr() as usize&&self.len==old.entries.len()&&self.capacity==old.entries.capacity()&&old.retiring.is_none()&&old.evicting.is_none()}
}
/// 🔎️ A fixed-size proof which never owns or changes either catalogue before transfer.
pub struct PickerReuse{binding:Option<Binding>,at:usize,ready:[u64;WORDS],unavailable:bool,transferred:bool}
impl Default for PickerReuse{fn default()->Self{Self{binding:None,at:0,ready:[0;WORDS],unavailable:false,transferred:false}}}
impl PickerReuse{
 /// 📏️ Quotes the fixed cursor/header work of one proof turn.
 pub fn advance_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Self>(),depth:1,..Default::default()}}
 /// 🔍️ Checks one ready ordinal against both exact raster owners without reading pixels.
 pub fn advance(&mut self,old_build:u64,old:&PickerPreviews,old_assets:&[RasterSceneAsset],new_assets:&[RasterSceneAsset],cx:&mut StepContext<'_>)->Result<PickerReuseStatus,ValueError>{
  if self.unavailable||self.transferred{return Ok(PickerReuseStatus::Unavailable)}
  let current=Binding::new(old_build,old,old_assets,new_assets);
  let invalid=self.binding.is_some_and(|binding|binding!=current)||old.retiring.is_some()||old.evicting.is_some()||old.entries.is_empty()||old.entries.capacity()<new_assets.len();
  if !invalid&&self.at==old.entries.len()&&self.binding.is_some(){return Ok(PickerReuseStatus::Ready)}
  let demand=Self::advance_demand();if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0||!retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(PickerReuseStatus::Pending)}
  cx.consume_retained(copy(demand.copy_bytes))?;cx.consume_fuel(1);
  if invalid{self.unavailable=true;return Ok(PickerReuseStatus::Unavailable)}
  self.binding.get_or_insert(current);let ordinal=old.entries[self.at].0;
  if ordinal>=ASSETS||self.ready[ordinal/64]&(1u64<<(ordinal%64))!=0||!old_assets.get(ordinal).zip(new_assets.get(ordinal)).is_some_and(|(left,right)|Arc::ptr_eq(&left.image,&right.image)){self.unavailable=true;return Ok(PickerReuseStatus::Unavailable)}
  self.ready[ordinal/64]|=1u64<<(ordinal%64);self.at+=1;
  Ok(if self.at==old.entries.len(){PickerReuseStatus::Ready}else{PickerReuseStatus::Pending})
 }
 /// 📏️ Quotes the O(1) vector handoff and bounded ready bitmap copy.
 pub fn transfer_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Vec<Entry>>()+4*size_of::<[u64;WORDS]>()+size_of::<Self>(),depth:1,..Default::default()}}
 /// 🫴️ Moves only proven ready entries; the old request, failure and job state stay behind.
 pub fn transfer(&mut self,old_build:u64,old:&mut PickerPreviews,new:&mut PickerPreviews,cx:&mut StepContext<'_>)->Result<bool,ValueError>{
  let Some(binding)=self.binding else{return Ok(false)};
  if self.unavailable||self.transferred||self.at!=binding.len||!binding.old_matches(old_build,old)||new.entries.capacity()!=0||new.retiring.is_some()||new.evicting.is_some()||new.job.is_some()||new.retry||new.pending.iter().any(|bits|*bits!=0)||new.settled.iter().any(|bits|*bits!=0){return Ok(false)}
  let demand=Self::transfer_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0||!retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false)}
  cx.consume_retained(copy(demand.copy_bytes))?;cx.consume_fuel(1);new.entries=std::mem::take(&mut old.entries);new.settled=self.ready;new.ready=self.ready;old.ready=[0;WORDS];self.transferred=true;Ok(true)
 }
}
#[cfg(test)]#[path="🧪️.rs"]mod tests;
