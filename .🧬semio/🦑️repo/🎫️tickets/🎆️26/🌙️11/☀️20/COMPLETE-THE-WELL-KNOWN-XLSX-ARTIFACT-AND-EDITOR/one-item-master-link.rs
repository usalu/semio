//! 🔗 One-item first-only link using the original paged mutable path.
use super::PaidMasterPages;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::num::NonZeroU32;

impl<const N:usize> PaidMasterPages<N>{
    /// 🔗 Pays one path and one logical child link; never overwrites an existing edge.
    pub(super) fn link_once(&mut self,parent:u32,edge:usize,child:NonZeroU32,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if edge>=16{return Err(fault())}
            let i=usize::try_from(parent).map_err(|_|fault())?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let bytes=std::mem::size_of::<Option<NonZeroU32>>()+std::mem::size_of::<usize>();
            let demand=RetirementDemand{copy_bytes:bytes,depth,..Default::default()};
            let total=work.checked_add(2).ok_or_else(fault)?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<total{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if !effect.performed(1)?{return Err(fault())}
            if usize::try_from(child.get()).ok().filter(|n|*n<self.nodes.len()).is_none(){return Err(fault())}
            let turn=self.nodes.get_mut_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|fault())?)?{return Err(fault())}
            if turn.work!=u128::from(work){return Err(fault())}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(fault)?;
            if !effect.performed(1)?{return Err(fault())}
            if node.children[edge].is_none(){node.children[edge]=Some(child)}
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn fault()->ValueError{ValueError::invariant("master link source or work changed")}
