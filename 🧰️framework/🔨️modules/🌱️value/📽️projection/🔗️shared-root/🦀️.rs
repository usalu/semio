//! 🔗️ Shared typed root projections retain the same paid clone cursor.
use super::*;
use crate::retained_clone::{SharedRootCursor,SharedTypedRoot,RetainedCloneCursor};

/// 🧳️ Projects through the original deep shared-root clone owner.
pub struct SharedRootProjection<S:SharedTypedRoot>(SharedRootCursor<S>);
impl<S:SharedTypedRoot> Default for SharedRootProjection<S>{fn default()->Self{Self(Default::default())}}
impl<S:SharedTypedRoot+SnapshotProjection<Output=S>> SnapshotProjectionCursor<S> for SharedRootProjection<S>{
fn demands(&self,original:RetainedCloneRef<'_,S>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{RetainedCloneCursor::advance_demands(&self.0 ,original,body,maximum_work_units)}
fn advance_work_demand(&self,original:RetainedCloneRef<'_,S>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{RetainedCloneCursor::advance_work_demand(&self.0 ,original,body,maximum_work_units)}
fn advance_into<'r>(&mut self,original:RetainedCloneRef<'_,S>,body:usize,maximum_work_units:u64,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::advance_into(&mut self.0 ,original,body,maximum_work_units,effect,reply)}
fn recover_advance_into<'r>(&mut self,original:RetainedCloneRef<'_,S>,body:usize,maximum_work_units:u64,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::recover_advance_into(&mut self.0 ,original,body,maximum_work_units,effect,reply)}
fn ready(&self)->bool{RetainedCloneCursor::output_ready(&self.0)}
fn take_demand(&self)->Result<RetirementDemand,ValueError>{RetainedCloneCursor::take_demand(&self.0)}
fn take_work_demand(&self)->Result<u64,ValueError>{RetainedCloneCursor::take_work_demand(&self.0)}
fn take_into<'r>(&mut self,output:&mut Option<S::Output>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{RetainedCloneCursor::take(&mut self.0 ,output,effect,reply)}
fn recover_take_into<'r>(&mut self,output:&mut Option<S::Output>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{RetainedCloneCursor::recover_take(&mut self.0 ,output,effect,reply)}
fn close_started(&self)->bool{RetainedCloneCursor::close_started(&self.0)}
fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>{RetainedCloneCursor::begin_close_demand(&self.0)}
fn begin_close_work_demand(&self)->Result<u64,ValueError>{RetainedCloneCursor::begin_close_work_demand(&self.0)}
fn begin_close_into<'r>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::begin_close_into(&mut self.0 ,effect,reply)}
fn recover_begin_close_into<'r>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::recover_begin_close_into(&mut self.0 ,effect,reply)}
fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{RetainedCloneCursor::close_demands(&self.0 ,body)}
fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{RetainedCloneCursor::close_work_demand(&self.0 ,body)}
fn close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::close_into(&mut self.0 ,body,effect,reply)}
fn recover_close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::recover_close_into(&mut self.0 ,body,effect,reply)}
fn requires_original_birth(&self)->bool{RetainedCloneCursor::requires_original_birth(&self.0)}
fn close_original_birth_step(&mut self,original:&mut crate::retained_clone::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{RetainedCloneCursor::close_original_birth_step(&mut self.0 ,original,grant)}
fn requires_original_control(&self)->bool{RetainedCloneCursor::requires_original_control(&self.0)}
fn close_original_into<'r>(&mut self,original:&mut crate::retained_clone::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::close_original_into(&mut self.0 ,original,body,effect,reply)}
fn recover_close_original_into<'r>(&mut self,original:&mut crate::retained_clone::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{RetainedCloneCursor::recover_close_original_into(&mut self.0 ,original,body,effect,reply)}
fn terminal_is_empty(&self)->bool{RetainedCloneCursor::terminal_is_empty(&self.0)}
}


