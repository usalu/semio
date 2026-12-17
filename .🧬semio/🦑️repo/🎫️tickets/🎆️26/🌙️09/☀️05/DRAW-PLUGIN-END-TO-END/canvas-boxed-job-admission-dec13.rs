use semio_framework_async::Job;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};

/// 📏 Quotes the exact concrete closure layout and the source and erased job representations.
pub fn job_admission_demand<F:FnOnce()+Send+'static>(source:&Option<F>)->Result<RetirementDemand,ValueError>{
    if source.is_none(){return Ok(Default::default())}
    let capacity_bytes=std::alloc::Layout::new::<F>().size();
    if capacity_bytes==0{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"zero-sized job needs a separate allocation policy"))}
    let copy_bytes=std::mem::size_of::<Option<F>>().checked_add(std::mem::size_of::<F>()).and_then(|n|n.checked_add(std::mem::size_of::<Option<Job>>())).and_then(|n|n.checked_add(std::mem::size_of::<Job>())).ok_or_else(||ValueError::invariant("job admission layout overflow"))?;
    Ok(RetirementDemand{copy_bytes,capacity_bytes,depth:1,..Default::default()})
}
/// 🎫 Allocates one exact typed native job before moving the original closure.
pub fn admit_job<F:FnOnce()+Send+'static>(source:&mut Option<F>,output:&mut Option<Job>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
    let before=effect.performed_boundary();
    let result=(||{
        if output.is_some() || effect.actual().is_some(){return Err(ValueError::invariant("job recipient or allocation marker occupied"))}
        if source.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}
        let demand=job_admission_demand(source)?;
        if effect.grant().maximum_items==0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand) || effect.remaining_work_units()?<1 {return Ok(RetainedCloneStep::Progress(Default::default()))}
        if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"job allocation work refused"))}
        *effect.actual()=Some(0);
        let layout=std::alloc::Layout::new::<F>();
        let Some(pointer)=std::ptr::NonNull::new(unsafe{std::alloc::alloc(layout)}.cast::<F>()) else {return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"job allocation refused"))};
        *effect.actual()=Some(layout.size());
        let concrete=unsafe{pointer.as_ptr().write(source.take().expect("funded original closure"));Box::from_raw(pointer.as_ptr())};
        *output=Some(concrete);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()}))
    })();
    RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same admitted native job effect")}
}

/// 📦 Retains an exact no-destructor closure allocation across pool rejection.
pub struct NativePlainJob { job: Option<Job>, allocation_bytes: usize, submitted: bool }
impl NativePlainJob {
    /// 📏 Quotes this exact rejected allocation and its erased job slot.
    pub fn close_demand(&self)->RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<Job>>(), release_bytes: if self.job.is_some(){self.allocation_bytes}else{0}, depth: usize::from(self.job.is_some()), ..Default::default() } }
    /// ▶️ Tries a pool admission; rejection restores the identical boxed job.
    pub fn try_submit(&mut self,pool:&semio_framework_async::WorkerPool)->Result<(),semio_framework_async::WorkerSubmitErrorKind>{
        let Some(job)=self.job.take() else { return Err(semio_framework_async::WorkerSubmitErrorKind::Shutdown) };
        match pool.try_submit(semio_framework_async::Lane::Interactive,job){Ok(())=>{self.submitted=true;Ok(())},Err(error)=>{let kind=error.kind();self.job=Some(error.into_job());Err(kind)}}
    }
    /// ♻️ Returns a rejected allocation only when the exact release and work are funded.
    pub fn close_rejected(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome {
        let before=effect.performed_boundary();let result=(||{if self.submitted{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"submitted job lacks a paid native release witness"))}if self.job.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}let demand=self.close_demand();if effect.grant().maximum_items==0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand) || effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"job release work refused"))}drop(self.job.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same native job release effect")}
    }
}
/// 📏 Quotes a concrete copy-only wake closure and its retained native job owner.
pub fn plain_job_demand<F:Copy+FnOnce()+Send+'static>(source:&Option<F>)->Result<RetirementDemand,ValueError>{let mut demand=job_admission_demand(source)?;if source.is_some(){demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<NativePlainJob>()).and_then(|n|n.checked_add(std::mem::size_of::<Option<NativePlainJob>>())).ok_or_else(||ValueError::invariant("plain job owner layout overflow"))?}Ok(demand)}
/// 🎫 Allocates a destructor-free wake job into its exact retained owner.
pub fn admit_plain_job<F:Copy+FnOnce()+Send+'static>(source:&mut Option<F>,output:&mut Option<NativePlainJob>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
    if output.is_some(){return RetainedWorkOutcome{result:Err(ValueError::invariant("plain job owner occupied")),work:0}}
    let demand=match plain_job_demand(source){Ok(d)=>d,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
    let mut job=None;let mut turn=admit_job(source,&mut job,effect);
    if let Some(job)=job{*output=Some(NativePlainJob{job:Some(job),allocation_bytes:demand.capacity_bytes,submitted:false});if let Ok(RetainedCloneStep::Complete(progress))=&mut turn.result{progress.copied_bytes=demand.copy_bytes}}
    turn
}
