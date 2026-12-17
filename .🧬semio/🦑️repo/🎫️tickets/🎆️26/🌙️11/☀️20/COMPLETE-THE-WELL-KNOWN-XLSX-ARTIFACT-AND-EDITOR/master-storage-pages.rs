//! 📚️ Additional paid reads for the private master-storage actor.

impl<const N:usize> PaidMasterPages<N>{
    pub(super) fn has_slot(&self)->bool{self.nodes.has_reserved_slot()}
    /// 👁 Returns the first recorded master only after path and result-copy admission.
    pub(super) fn read_master(&self,id:u32,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(Option<Option<Master>>,RetainedCloneProgress),ValueError>{
        let before=effect.performed_work();
        let result=(||{
            let i=usize::try_from(id).map_err(|_|ValueError::invariant("master id exceeds host index"))?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let bytes=std::mem::size_of::<Option<Master>>();
            let demand=RetirementDemand{copy_bytes:bytes,depth,..Default::default()};
            let total=work.checked_add(1).ok_or_else(||ValueError::invariant("master read work overflow"))?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<total{return Ok((None,Default::default()))}
            let turn=self.nodes.get_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|ValueError::invariant("master path work overflow"))?)?{return Err(ValueError::invariant("master read path denied"))}
            if turn.work!=u128::from(work){return Err(ValueError::invariant("master read path receipt mismatch"))}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("master read path missing"))?;
            if !effect.performed(1)?{return Err(ValueError::invariant("master read work denied"))}
            Ok((Some(node.master),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
