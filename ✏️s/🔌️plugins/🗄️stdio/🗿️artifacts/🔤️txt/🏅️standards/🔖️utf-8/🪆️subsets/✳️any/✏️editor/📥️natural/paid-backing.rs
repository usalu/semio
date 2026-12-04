//! 📦 Original-source backed empty vectors for incremental TXT decoding.
use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionFailure,OriginalConstructionStatus,OriginalDomainReservation,OriginalSourceBinding,OriginalTurnFailure,StepContext,admit_original_construction_resumable_step,admit_original_domain_failure};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,ValueError,native_decoding::allocate_empty_vec};
use std::mem::size_of;

pub(super) struct PaidBacking<T>{admission:OriginalConstructionAdmission,output:Option<Vec<T>>,failure:Option<OriginalConstructionFailure>,domain:OriginalDomainReservation<OriginalConstructionFailure>,count:Option<usize>,binding:Option<OriginalSourceBinding>,ready:bool,#[cfg(test)] refuse:bool}
impl<T> Default for PaidBacking<T>{fn default()->Self{Self{admission:Default::default(),output:None,failure:None,domain:Default::default(),count:None,binding:None,ready:false,#[cfg(test)] refuse:false}}}
impl<T> PaidBacking<T>{
    pub(super) fn advance(&mut self,cx:&mut StepContext<'_>,count:usize)->Result<bool,OriginalTurnFailure>{
        self.admission.validate(cx)?;
        if self.binding.is_some_and(|binding| !binding.matches(cx)){return Err(ValueError::invariant("TXT backing Source changed").into())}
        if self.count.is_some_and(|expected|expected!=count){return Err(ValueError::invariant("TXT backing extent changed").into())}
        if self.count.is_none(){
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<usize>>()+usize::from(self.binding.is_none())*size_of::<Option<OriginalSourceBinding>>(),..Default::default()};
            if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}
            cx.consume_retained(progress)?;cx.consume_fuel(1);if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx))}self.count=Some(count);return Ok(false)
        }
        if self.ready{return Ok(true)}
        if self.admission.is_failed() || self.failure.is_some() || self.domain.pending() { return self.publish_failure(cx); }
        let bytes=count.checked_mul(size_of::<T>()).ok_or_else(||ValueError::invariant("TXT backing extent overflow"))?;
        let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:bytes,release_bytes:0,depth:1};
        #[cfg(test)] let refuse=self.refuse;
        let status=admit_original_construction_resumable_step(cx,&mut self.output,&mut self.admission,demand,1,|_,actual|{
            #[cfg(test)] if refuse { return RetainedWorkOutcome{result:Err(ValueError::invariant("TXT test backing refusal")),work:1}; }
            let result=allocate_empty_vec(count,actual).map(|value|(value,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:bytes,..Default::default()}));
            RetainedWorkOutcome{result,work:1}
        })?;
        match status{
            OriginalConstructionStatus::Pending=>Ok(false),
            OriginalConstructionStatus::Failed=>self.publish_failure(cx),
            OriginalConstructionStatus::Ready=>{
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()};
                if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}
                cx.consume_retained(progress)?;cx.consume_fuel(1);self.ready=true;Ok(true)
            }
        }
    }

    fn publish_failure(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.failure.is_none() && self.admission.failure_untaken(){
            if !self.admission.take_failure_into_step(&mut self.failure,cx)?{return Ok(false)}
            return Ok(false)
        }
        if self.failure.is_some(){
            if !self.domain.prepare(cx)?{return Ok(false)}
            let failure=&mut self.failure;
            if !self.domain.capture_original(cx,||failure.take().expect("checked TXT construction failure"))?{return Ok(false)}
            return Ok(false)
        }
        match admit_original_domain_failure(&mut self.domain,cx)?{Some(error)=>Err(error),None=>Ok(false)}
    }

    pub(super) fn take(&mut self,cx:&mut StepContext<'_>)->Result<Option<Vec<T>>,OriginalTurnFailure>{
        self.admission.validate(cx)?;
        if !self.binding.is_some_and(|binding| binding.matches(cx)){return Err(ValueError::invariant("TXT backing Source changed").into())}
        if !self.ready{return Ok(None)}
        if !self.admission.reset_step(cx)?{return Ok(None)}
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Vec<T>>>()+size_of::<Option<usize>>()+size_of::<bool>(),..Default::default()};
        if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(None)}
        cx.consume_retained(progress)?;cx.consume_fuel(1);
        self.ready=false;self.count=None;
        Ok(self.output.take())
    }

    pub(super) fn close_demand(&self)->Option<semio_framework_value::RetirementDemand>{
        if !self.admission.terminal_is_empty(){return Some(self.admission.close_demand())}
        if self.binding.is_some()||self.count.is_some()||self.ready{return Some(semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<usize>>()+size_of::<bool>(),depth:1,..Default::default()})}
        None
    }

    pub(super) fn close_original(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{
        if self.binding.is_some_and(|binding| !binding.matches(cx)){return Err(ValueError::invariant("TXT backing Source changed").into())}
        if self.admission.failure_untaken(){
            let before=cx.retained_progress();
            self.admission.take_failure_into_step(&mut self.failure,cx)?;
            let after=cx.retained_progress();
            let progress=RetainedCloneProgress{copied_items:after.copied_items.saturating_sub(before.copied_items),copied_bytes:after.copied_bytes.saturating_sub(before.copied_bytes),retained_capacity_bytes:after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),released_bytes:after.released_bytes.saturating_sub(before.released_bytes)};
            return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress})
        }
        if !self.admission.terminal_is_empty(){return self.admission.retire_step(cx)}
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<usize>>()+size_of::<bool>(),..Default::default()};
        if self.binding.is_none()&&self.count.is_none()&&!self.ready{return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
        if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
        cx.consume_retained(progress)?;cx.consume_fuel(1);self.count=None;self.binding=None;self.ready=false;
        Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress})
    }

    pub(super) fn terminal_is_empty(&self)->bool{self.admission.terminal_is_empty()&&self.output.is_none()&&self.failure.is_none()&&self.domain.terminal_is_empty()&&self.count.is_none()&&self.binding.is_none()&&!self.ready}
    #[cfg(test)] pub(super) fn refuse_for_test(&mut self){self.refuse=true}
    pub(super) fn has_failure(&self)->bool{self.failure.is_some()}
    pub(super) fn failure(&mut self)->&mut Option<OriginalConstructionFailure>{&mut self.failure}
    pub(super) fn domain_live(&self)->bool{!self.domain.terminal_is_empty()}
    pub(super) fn domain_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{self.domain.retirement_demands(body)}
    pub(super) fn close_domain(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.domain.close_step(body,effect)}
    pub(super) fn has_output(&self)->bool{self.output.is_some()}
    pub(super) fn output(&mut self)->&mut Option<Vec<T>>{&mut self.output}
}
