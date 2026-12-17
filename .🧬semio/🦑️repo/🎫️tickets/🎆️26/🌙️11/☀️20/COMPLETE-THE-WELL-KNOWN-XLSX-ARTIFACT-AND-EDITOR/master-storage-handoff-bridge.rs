//! 🤝 Joins the repeated-ticket actor to the original directory handoff port.
use super::{master_storage_actor::{MasterStorageActor,StorageFailure,StorageFailureKind,StorageTurn},master_storage_handoff::MasterStoragePort,storage_cursor::{StorageReply,StorageTicket},MasterCloseError};
use semio_framework_value::{PagedListReleaseFailure,PagedListReservationFailure,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,ValueError};

impl<const N:usize> MasterStoragePort for MasterStorageActor<N>{
    fn advance(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress>{
        let turn=MasterStorageActor::advance(self,ticket,effect);
        RetainedWorkOutcome{work:turn.work,result:turn.result.map(|s|match s{StorageTurn::Pending(p)|StorageTurn::Reply(_,p)=>p}).map_err(bridge_failure)}
    }
    fn result(&self,ticket:StorageTicket)->Result<Option<&StorageReply>,ValueError>{Ok(MasterStorageActor::result(self,ticket))}
    fn acknowledge(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress>{
        let turn=MasterStorageActor::acknowledge(self,ticket,effect);
        RetainedWorkOutcome{work:turn.work,result:turn.result.map(|(_,p)|p).map_err(bridge_failure)}
    }
    fn acknowledged(&self,ticket:StorageTicket)->bool{self.is_acknowledged(ticket)}
}

/// 🧾 Converts native child failures at the ValueError-only handoff boundary, keeping progress.
fn bridge_failure(failure:StorageFailure)->ValueError{
    let own=failure.actor;
    match failure.kind{
        StorageFailureKind::Value(error)=>with_parent(error,own),
        StorageFailureKind::Reserve(PagedListReservationFailure::Work(error))=>with_parent(error,own),
        StorageFailureKind::Reserve(PagedListReservationFailure::Allocation{error,copied_bytes})=>{
            let p=RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()};
            with_parent(ValueError::from(error.refusal()),own.saturating_add(p))
        },
        StorageFailureKind::Close(MasterCloseError::Work(error))=>with_parent(error,own),
        StorageFailureKind::Close(MasterCloseError::Release(PagedListReleaseFailure::Work(error)))=>with_parent(error,own),
        StorageFailureKind::Close(MasterCloseError::Release(PagedListReleaseFailure::Release(error)))=>with_parent(ValueError::from(error),own),
        StorageFailureKind::Conflict=>with_parent(ValueError::invariant("master storage ticket or transaction conflict"),own),
    }
}
fn with_parent(error:ValueError,parent:RetainedCloneProgress)->ValueError{
    let child=error.retained_progress();error.with_retained_progress(parent.saturating_add(child))
}
