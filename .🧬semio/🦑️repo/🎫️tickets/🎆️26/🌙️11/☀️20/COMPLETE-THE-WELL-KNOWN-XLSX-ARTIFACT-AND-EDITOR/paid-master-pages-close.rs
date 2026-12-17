//! ♻️ Paid master record, private-tail rollback and incremental page close.
use semio_framework_value::{PagedListReleaseFailure,PagedListReleaseOutcome,RetainedCloneStep};

/// 🚦 One incremental arena-close turn.
pub(super) enum MasterCloseStep{Pending,Progress(RetainedCloneProgress),Complete}
/// 🚨 Preserves the actual page-release failure separately from Work failures.
pub(super) enum MasterCloseError{Work(ValueError),Release(PagedListReleaseFailure)}
impl From<ValueError> for MasterCloseError{fn from(value:ValueError)->Self{Self::Work(value)}}

impl<const N:usize> PaidMasterPages<N>{
    /// 📌 Records only the first original master under the actual page-path and fixed-slot effect.
    pub(super) fn record_first(&mut self,id:u32,master:Master,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(Option<bool>,RetainedCloneProgress),ValueError>{
        let before=effect.performed_work();
        let result=(||{
            let i=usize::try_from(id).map_err(|_|ValueError::invariant("master id exceeds host index"))?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let copy=std::mem::size_of::<Master>().checked_add(std::mem::size_of::<Option<Master>>()).ok_or_else(||ValueError::invariant("master record copy overflow"))?;
            let demand=RetirementDemand{copy_bytes:copy,depth,..Default::default()};
            let total=work.checked_add(1).ok_or_else(||ValueError::invariant("master record work overflow"))?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<total{return Ok((None,Default::default()))}
            let turn=self.nodes.get_mut_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|ValueError::invariant("master record work overflow"))?)?{return Err(ValueError::invariant("master record path denied"))}
            if turn.work!=u128::from(work){return Err(ValueError::invariant("master record path receipt mismatch"))}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("master record path missing"))?;
            if !effect.performed(1)?{return Err(ValueError::invariant("master record work denied"))}
            if node.master.is_some(){return Ok((Some(false),RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()}))}
            node.master=Some(master);Ok((Some(true),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// ↩️ Pops only the caller-proven unpublished tail into its retained destination.
    pub(super) fn rollback_tail(&mut self,expected:std::num::NonZeroU32,pending:&mut Option<MasterNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if pending.is_some(){return Err(ValueError::invariant("master tail recipient occupied"))}
            let demand=RetirementDemand{copy_bytes:std::mem::size_of::<usize>(),depth:1,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if !effect.performed(1)?{return Err(ValueError::invariant("master tail check denied"))}
            let last=self.nodes.len().checked_sub(1).ok_or_else(||ValueError::invariant("master tail missing"))?;
            if usize::try_from(expected.get()).ok()!=Some(last){return Err(ValueError::invariant("master tail changed"))}
            self.nodes.pop_source_step(pending,effect).result
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// ♻️ Retires one fixed node or one page per call; caller holds exclusive close custody.
    pub(super) fn close_step(&mut self,pending:&mut Option<MasterNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<MasterCloseStep,MasterCloseError>{
        let before=effect.performed_work();
        let result=(||{
            if pending.is_some(){
                let d=RetirementDemand{copy_bytes:std::mem::size_of::<Option<MasterNode>>(),depth:1,..Default::default()};
                if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(MasterCloseStep::Pending)}
                if !effect.performed(1)?{return Err(ValueError::invariant("master pending close denied").into())}
                *pending=None;
                return Ok(MasterCloseStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
            }
            if self.nodes.len()!=0{
                return match self.nodes.pop_source_step(pending,effect).result?{
                    RetainedCloneStep::Progress(p)=>Ok(MasterCloseStep::Progress(p)),
                    RetainedCloneStep::Complete(p)=>Ok(MasterCloseStep::Progress(p)),
                }
            }
            if self.nodes.terminal_is_empty(){return Ok(MasterCloseStep::Complete)}
            match self.nodes.release_empty_page(effect).result.map_err(MasterCloseError::Release)?{
                PagedListReleaseOutcome::Denied=>Ok(MasterCloseStep::Pending),
                PagedListReleaseOutcome::Ready(p)=>Ok(MasterCloseStep::Progress(RetainedCloneProgress{
                    copied_items:usize::from(p.progressed),copied_bytes:p.placed_bytes,
                    released_bytes:p.released_allocation_bytes,..Default::default()
                })),
            }
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
