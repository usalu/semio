//! 🌱 Funded node access over the actual paged-list owner.
// Include in the same module as MasterNode so original node fields remain private.
use semio_framework_value::{
    PagedList,PagedListReservationFailure,PagedListReservationOutcome,
    RetainedAllocationEffect,RetainedCloneProgress,
    RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits,
};

/// 📚️ Private paged node storage; its owner must finish the transaction before sealing.
pub(super) struct PaidMasterPages<const N:usize>{nodes:PagedList<MasterNode,N>}
impl<const N:usize> PaidMasterPages<N>{
    /// 🌱 Creates an empty arena; root admission is a separately funded append.
    pub(super) fn new(page_items:usize)->Self{Self{nodes:PagedList::with_page_items(page_items)}}
    pub(super) fn len(&self)->usize{self.nodes.len()}
    /// 🪙 Performs one actual page reservation against the original effect.
    pub(super) fn reserve(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<PagedListReservationOutcome<RetainedCloneProgress>,PagedListReservationFailure>{
        self.nodes.reserve_one_funded(effect)
    }
    /// 📥 Appends one fixed original node only after backing and all effects are funded.
    pub(super) fn append(&mut self,node:&mut Option<MasterNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        self.nodes.push_reserved_effect(node,effect)
    }
    /// 🔎 Reads a child under the exact indexed-path and fixed-result grant.
    pub(super) fn child(&self,parent:u32,edge:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<Option<std::num::NonZeroU32>>,ValueError>{
        let before=effect.performed_work();
        let result=(||{
            if edge>=16{return Err(ValueError::invariant("invalid master edge"))}
            let i=usize::try_from(parent).map_err(|_|ValueError::invariant("master id exceeds host index"))?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<std::num::NonZeroU32>>(),depth,..Default::default()};
            let total=work.checked_add(1).ok_or_else(||ValueError::invariant("master read work overflow"))?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<total{return Ok(None)}
            let turn=self.nodes.get_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|ValueError::invariant("master path work overflow"))?)?{return Err(ValueError::invariant("master read path denied"))}
            if turn.work!=u128::from(work){return Err(ValueError::invariant("master read path receipt mismatch"))}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("master read path missing"))?;
            if !effect.performed(1)?{return Err(ValueError::invariant("master read work denied"))}
            Ok(Some(node.children[edge]))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🔗 Commits one absent edge under the exact path and slot-write grant.
    pub(super) fn link(&mut self,parent:u32,edge:usize,child:std::num::NonZeroU32,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<bool>,ValueError>{
        let before=effect.performed_work();
        let result=(||{
            if edge>=16{return Err(ValueError::invariant("invalid master edge"))}
            let i=usize::try_from(parent).map_err(|_|ValueError::invariant("master id exceeds host index"))?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<std::num::NonZeroU32>>(),depth,..Default::default()};
            let total=work.checked_add(1).ok_or_else(||ValueError::invariant("master link work overflow"))?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<total{return Ok(None)}
            let turn=self.nodes.get_mut_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|ValueError::invariant("master path work overflow"))?)?{return Err(ValueError::invariant("master link path denied"))}
            if turn.work!=u128::from(work){return Err(ValueError::invariant("master link path receipt mismatch"))}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("master link path missing"))?;
            if !effect.performed(1)?{return Err(ValueError::invariant("master link work denied"))}
            if node.children[edge].is_some(){return Ok(Some(false))}
            node.children[edge]=Some(child);Ok(Some(true))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
