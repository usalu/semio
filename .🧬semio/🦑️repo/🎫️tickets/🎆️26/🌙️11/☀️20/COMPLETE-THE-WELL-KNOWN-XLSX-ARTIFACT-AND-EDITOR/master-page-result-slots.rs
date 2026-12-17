//! 📬 One-item result slots for paid master-page lookups.

impl<const N:usize> PaidMasterPages<N>{
    /// 📬 Deposits a copied original child result directly into the caller's empty slot.
    pub(super) fn child_into(&self,id:u32,edge:usize,out:&mut Option<Option<std::num::NonZeroU32>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<semio_framework_value::RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some()||edge>=16{return Err(ValueError::invariant("master child result slot changed"))}
            let i=usize::try_from(id).map_err(|_|ValueError::invariant("master id exceeds host index"))?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let bytes=std::mem::size_of::<Option<Option<std::num::NonZeroU32>>>()+std::mem::size_of::<Option<std::num::NonZeroU32>>();
            let demand=RetirementDemand{copy_bytes:bytes,depth,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work.checked_add(1).ok_or_else(||ValueError::invariant("master child work overflow"))?{return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}
            let turn=self.nodes.get_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|ValueError::invariant("master child work overflow"))?)?{return Err(ValueError::invariant("master child work denied"))}
            if turn.work!=u128::from(work){return Err(ValueError::invariant("master child receipt mismatch"))}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("master child missing"))?;
            if !effect.performed(1)?{return Err(ValueError::invariant("master child deposit denied"))}
            *out=Some(node.children[edge]);
            Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📬 Deposits the original first-master result into the caller's empty slot.
    pub(super) fn master_into(&self,id:u32,out:&mut Option<Option<Master>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<semio_framework_value::RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some(){return Err(ValueError::invariant("master result slot changed"))}
            let i=usize::try_from(id).map_err(|_|ValueError::invariant("master id exceeds host index"))?;
            let work=self.nodes.get_source_work_demand(i).map_err(ValueError::from)?;
            let depth=self.nodes.next_get_depth_demand(i).map_err(ValueError::from)?;
            let bytes=std::mem::size_of::<Option<Option<Master>>>()+std::mem::size_of::<Option<Master>>();
            let demand=RetirementDemand{copy_bytes:bytes,depth,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work.checked_add(1).ok_or_else(||ValueError::invariant("master result work overflow"))?{return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}
            let turn=self.nodes.get_source_step(i,work);
            if !effect.performed(u64::try_from(turn.work).map_err(|_|ValueError::invariant("master result work overflow"))?)?{return Err(ValueError::invariant("master result work denied"))}
            if turn.work!=u128::from(work){return Err(ValueError::invariant("master result receipt mismatch"))}
            let node=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("master result missing"))?;
            if !effect.performed(1)?{return Err(ValueError::invariant("master result deposit denied"))}
            *out=Some(node.master);
            Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
