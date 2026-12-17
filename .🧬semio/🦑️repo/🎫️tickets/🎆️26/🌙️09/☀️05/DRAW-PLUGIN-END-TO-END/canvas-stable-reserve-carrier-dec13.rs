use semio_framework_job::{OriginalSourceRetirementReserve,OriginalTurnFailure,StepContext,InteractiveJobCloseStep,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
use semio_framework_value::{RetainedAllocationEffect,ValueError};
use std::{alloc::{alloc,Layout},mem::ManuallyDrop,ptr::NonNull};

pub struct CanvasStableRetirementReserve { slot:Option<ManuallyDrop<Box<Option<OriginalSourceRetirementReserve>>>> }

impl CanvasStableRetirementReserve {
    pub fn allocation_demand()->RetainedCloneGrant { RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<Box<Option<OriginalSourceRetirementReserve>>>(),maximum_capacity_bytes:std::mem::size_of::<Option<OriginalSourceRetirementReserve>>(),maximum_depth:1,..Default::default()} }
    pub fn allocate(effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError> {
        let d=Self::allocation_demand();let g=effect.grant();
        if g.maximum_items<d.maximum_items||g.maximum_copy_bytes<d.maximum_copy_bytes||g.maximum_capacity_bytes<d.maximum_capacity_bytes||g.maximum_depth<d.maximum_depth||effect.actual().is_some()||!effect.performed(1)?{return Ok(None)}
        *effect.actual()=Some(0);let layout=Layout::new::<Option<OriginalSourceRetirementReserve>>();
        let ptr=NonNull::new(unsafe{alloc(layout)}.cast::<Option<OriginalSourceRetirementReserve>>()).ok_or_else(||ValueError::invariant("stable reserve slot allocation refused"))?;
        unsafe{ptr.as_ptr().write(None)};let slot=unsafe{Box::from_raw(ptr.as_ptr())};*effect.actual()=Some(layout.size());
        Ok(Some((Self{slot:Some(ManuallyDrop::new(slot))},RetainedCloneProgress{copied_items:1,copied_bytes:d.maximum_copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()})))
    }
    fn slot(&mut self)->Option<&mut Option<OriginalSourceRetirementReserve>> {self.slot.as_mut().map(|slot|&mut ***slot)}
    pub fn occupied(&self)->bool {self.slot.as_ref().is_some_and(|slot|slot.is_some())}
    pub fn reserve(&mut self,cx:&mut StepContext<'_>,floor:RetainedCloneGrant,work:u64)->Result<bool,OriginalTurnFailure> {let slot=self.slot().ok_or_else(||ValueError::invariant("stable reserve slot is closed"))?;cx.reserve_original_source_retirement(slot,floor,work)}
    pub fn transfer(&mut self,target:&mut Self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {let from=self.slot().ok_or_else(||ValueError::invariant("source reserve slot is closed"))?;let to=target.slot().ok_or_else(||ValueError::invariant("target reserve slot is closed"))?;cx.transfer_original_source_retirement(from,to)}
    pub fn retire(&mut self,cx:&mut StepContext<'_>,quote:RetainedCloneGrant,work:u64,close:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>)->Result<InteractiveJobCloseStep,OriginalTurnFailure> {let slot=self.slot().ok_or_else(||ValueError::invariant("stable reserve slot is closed"))?;cx.retire_from_original_source_reserve(slot,quote,work,close)}
    pub fn release_cancelled(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {let slot=self.slot().ok_or_else(||ValueError::invariant("stable reserve slot is closed"))?;cx.release_cancelled_source_retirement(slot)}
    pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError> {
        let Some(slot)=self.slot.as_ref() else{return Ok((true,Default::default()))};if slot.is_some(){return Ok((false,Default::default()))}
        let bytes=std::mem::size_of::<Option<OriginalSourceRetirementReserve>>();let grant=effect.grant();
        if grant.maximum_items==0||grant.maximum_release_bytes<bytes||grant.maximum_depth==0||!effect.performed(1)?{return Ok((false,Default::default()))}
        drop(ManuallyDrop::into_inner(self.slot.take().unwrap()));Ok((true,RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}))
    }
}
impl Drop for CanvasStableRetirementReserve {fn drop(&mut self){if self.slot.is_some()&&!std::thread::panicking(){panic!("stable reserve carrier requires explicit close")}}}
