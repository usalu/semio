//! 🎟️ One explicit headless source owns every birth, bounded turn and paid retirement.
use super::*;
use semio_framework_async::CancelTokenRetirement;
use semio_framework_job::{ClockStride,StepContextReturnOrigin,OriginalCallerSourceAdmission,OriginalCallerSourceParent,OriginalRetirementPump,OriginalSourceTurn};
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkPoll};
use std::sync::atomic::{AtomicU64,Ordering};

static NEXT_CLOCK_BINDING:AtomicU64=AtomicU64::new(1);

pub(super) struct HeadlessCaller {
    authority_actual:Option<usize>,
    parent:Option<OriginalCallerSourceParent>,
    source_admission:OriginalCallerSourceAdmission,
    dispatch:Option<OriginalSourceTurn>,
    authority:Option<semio_framework_job_payload::JobPayloadAuthority>,
    cancel:Option<CancelToken>,
    cancel_retirement:Option<CancelTokenRetirement>,
    operation:Operation,
    now_us:fn()->Option<u64>,
    deadline:u64,
    binding:u64,
    sequence:u64,
    stride:ClockStride,
    stock:RetainedCloneGrant,
    spent:RetainedCloneProgress,
    fuel:u64,
    reserve_fuel:u64,
    reserve:RetainedCloneGrant,
    birth:semio_framework_job_native_turn::OriginalJobReturnBirth,
}

fn refusal(message:&'static str)->ValueError { ValueError::literal(ValueRefusalKind::WorkLimit,message) }
/// 🎬️ The headless runner is the host: every owner-less close and birth runs inside one pump-issued Source turn.
fn pump<R>(fuel:u64,deadline:u64,now:fn()->Option<u64>,grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError> { OriginalRetirementPump::new().turn(fuel,deadline,now,grant).and_then(|mut turn|turn.with_effect(run)) }
fn remaining(stock:RetainedCloneGrant,spent:RetainedCloneProgress)->RetainedCloneGrant {
    RetainedCloneGrant { maximum_items:stock.maximum_items.saturating_sub(spent.copied_items), maximum_copy_bytes:stock.maximum_copy_bytes.saturating_sub(spent.copied_bytes), maximum_capacity_bytes:stock.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes), maximum_release_bytes:stock.maximum_release_bytes.saturating_sub(spent.released_bytes), ..stock }
}
fn narrow(a:RetainedCloneGrant,b:RetainedCloneGrant)->RetainedCloneGrant {
    RetainedCloneGrant { maximum_items:a.maximum_items.min(b.maximum_items), maximum_copy_bytes:a.maximum_copy_bytes.min(b.maximum_copy_bytes), maximum_capacity_bytes:a.maximum_capacity_bytes.min(b.maximum_capacity_bytes), maximum_release_bytes:a.maximum_release_bytes.min(b.maximum_release_bytes), maximum_depth:a.maximum_depth.min(b.maximum_depth) }
}

impl HeadlessCaller {
    pub(super) fn new(operation:Operation,now_us:fn()->Option<u64>,site:&HeadlessSite)->Result<Self,String> {
        Self::new_until(operation,now_us,site,None)
    }
    pub(super) fn new_until(operation:Operation,now_us:fn()->Option<u64>,site:&HeadlessSite,absolute_deadline_us:Option<u64>)->Result<Self,String> {
        let now=now_us().ok_or_else(||format!("{}-clock-unavailable",site.label))?;
        let maximum=now.checked_add(site.lifetime_budget_us).ok_or_else(||format!("{}-deadline-overflow",site.label))?;
        let deadline=absolute_deadline_us.map_or(maximum,|deadline|deadline.min(maximum));
        if deadline<=now {return Err(format!("{}-deadline-expired",site.label));}
        if site.lifetime_budget_us==0||site.lifetime_fuel<4||site.retained_stock.maximum_items<4||site.retained_stock.maximum_depth==0 {
            return Err(format!("{}-source-budget-refused",site.label));
        }
        let birth_fuel=semio_framework_job::original_return_table_birth_quote().map_err(|_|format!("{}-step-fuel-unquoted",site.label))?.fuel;
        if site.fuel_per_step<birth_fuel {return Err(format!("{}-step-fuel-refused",site.label));}
        let binding=NEXT_CLOCK_BINDING.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|value|value.checked_add(1)).map_err(|_|format!("{}-clock-binding-exhausted",site.label))?;
        let stock=site.retained_stock;
        let reserve=RetainedCloneGrant { maximum_items:stock.maximum_items/2, maximum_copy_bytes:stock.maximum_copy_bytes/2, maximum_capacity_bytes:stock.maximum_capacity_bytes/2, maximum_release_bytes:stock.maximum_release_bytes/2, ..stock };
        Ok(Self { birth:Default::default(),authority_actual:None,parent:None,source_admission:OriginalCallerSourceAdmission::new(),dispatch:None,authority:None,cancel:None,cancel_retirement:None,operation,now_us,deadline,binding,sequence:operation.preview_sequence,stride:ClockStride::new(),stock,spent:Default::default(),fuel:site.lifetime_fuel,reserve_fuel:site.lifetime_fuel/2,reserve })
    }

    pub(super) fn receipt(&self)->RetainedCloneProgress { self.spent }
    pub(super) fn fuel_remaining(&self)->u64 { self.fuel }
    /// 🧮️ The next business turn's grant: the per-turn cap narrowed by the stock left after the teardown reserve.
    fn business_grant(&self)->RetainedCloneGrant {
        let left=remaining(self.stock,self.spent);
        narrow(HEADLESS_GRANT,RetainedCloneGrant { maximum_items:left.maximum_items.saturating_sub(self.reserve.maximum_items),maximum_copy_bytes:left.maximum_copy_bytes.saturating_sub(self.reserve.maximum_copy_bytes),maximum_capacity_bytes:left.maximum_capacity_bytes.saturating_sub(self.reserve.maximum_capacity_bytes),maximum_release_bytes:left.maximum_release_bytes.saturating_sub(self.reserve.maximum_release_bytes),..left })
    }
    /// 🪫️ True once the lifetime stock, not the per-turn cap, is what narrows the next business grant.
    pub(super) fn business_stock_binds(&self)->bool {
        let grant=self.business_grant();
        grant.maximum_items<HEADLESS_GRANT.maximum_items||grant.maximum_copy_bytes<HEADLESS_GRANT.maximum_copy_bytes||grant.maximum_capacity_bytes<HEADLESS_GRANT.maximum_capacity_bytes||grant.maximum_release_bytes<HEADLESS_GRANT.maximum_release_bytes||grant.maximum_depth<HEADLESS_GRANT.maximum_depth
    }
    pub(super) fn is_ready(&self)->bool { self.parent.is_some() }
    pub(super) fn terminal_is_empty(&self)->bool { self.parent.is_none()&&self.source_admission.terminal_is_empty()&&self.authority.is_none()&&self.cancel.is_none()&&self.cancel_retirement.is_none() }
    pub(super) fn cancel(&self)->Result<(),ValueError> {
        if let Some(parent)=self.parent.as_ref() { parent.cancellation()?.cancel_now(); }
        else if let Some(cancel)=self.cancel.as_ref() { cancel.cancel_now(); }
        Ok(())
    }
    pub(super) fn birth_terminal_is_empty(&self)->bool { self.birth.terminal_is_empty() }
    pub(super) fn retirement_grant(&self)->RetainedCloneGrant {
        let left=remaining(self.stock,self.spent);
        RetainedCloneGrant { maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(HEADLESS_GRANT.maximum_copy_bytes),..left }
    }
    pub(super) fn pay(&mut self,progress:RetainedCloneProgress,work:u128)->Result<(),ValueError> {
        let work=u64::try_from(work).map_err(|_|refusal("headless original work exceeds its u64 fuel"))?;
        if self.authority_actual.is_some_and(|actual|actual!=progress.retained_capacity_bytes){return Err(refusal("original headless authority attempt differs from its receipt"))}let enough=self.fuel>=work;
        self.fuel=self.fuel.saturating_sub(work);
        self.spent=self.spent.checked_add(progress)?;
        if !self.spent.fits(self.stock)||!enough { return Err(refusal("headless original lifetime receipt exceeded its source")); }
        self.authority_actual=None;Ok(())
    }

    pub(super) fn admit_step(&mut self)->Result<bool,ValueError> { self.admit_step_inner(false) }
    pub(super) fn admit_step_retiring(&mut self)->Result<bool,ValueError> { self.admit_step_inner(true) }
    fn admit_step_inner(&mut self,retiring:bool)->Result<bool,ValueError> {
        if !retiring {
            let now=(self.now_us)().ok_or_else(||refusal("headless original clock unavailable"))?;
            if now>=self.deadline {return Err(refusal("headless original lifetime deadline exhausted"));}
        }
        if self.parent.is_some() { return Ok(true); }
        let grant=self.retirement_grant();
        if (!retiring&&self.fuel<=self.reserve_fuel)||self.fuel==0||grant.maximum_items==0||grant.maximum_depth==0 { return Err(refusal("headless original source birth exhausted")); }
        if self.source_admission.terminal_is_empty()&&self.cancel.is_none() {
            let turn=CancelToken::admit_root(grant);
            match turn.result {
                Ok(Some((cancel,progress)))=>{self.cancel=Some(cancel);self.pay(progress,turn.work)?;}
                Ok(None)=>{self.pay(Default::default(),turn.work)?;return Err(refusal("headless cancellation root birth refused"));}
                Err(error)=>{self.pay(error.retained_progress(),turn.work)?;return Err(error);}
            }
            return Ok(false);
        }
        if self.source_admission.terminal_is_empty()&&self.authority.is_none() {
            let turn=semio_framework_job_payload::JobPayloadAuthority::admit(self.operation.operation,self.operation.generation,grant,&mut self.authority_actual);
            match turn.result {
                Ok(Some((authority,progress)))=>{self.authority=Some(authority);self.pay(progress,turn.work)?;}
                Ok(None)=>{self.pay(Default::default(),turn.work)?;return Err(refusal("headless payload source birth refused"));}
                Err(error)=>{self.pay(error.retained_progress(),turn.work)?;return Err(error);}
            }
            return Ok(false);
        }
        let stage=if self.source_admission.has_backing(){2}else if self.source_admission.has_roots(){1}else{0};
        let(fuel,deadline,now)=(self.fuel,self.deadline,self.now_us);
        let(authority,cancel,parent,admission)=(&mut self.authority,&mut self.cancel,&mut self.parent,&mut self.source_admission);
        let ran=pump(fuel,deadline,now,grant,|effect|match stage {0=>admission.prepare(authority,cancel,effect),1=>admission.admit_backing(effect),_=>admission.publish(parent,effect)})?;
        let Some((turn,work))=ran else { return Ok(false); };
        match turn.result {
            Ok(step)=>{self.pay(step.progress(),work)?;Ok(self.parent.is_some())}
            Err(error)=>{self.pay(error.retained_progress(),work)?;Err(error)}
        }
    }

    pub(super) fn turn<R:Copy>(&mut self,site:&HeadlessSite,retiring:bool,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure> {
        self.turn_inner(site,retiring,None,false,run)
    }
    pub(super) fn turn_with_decoder<R:Copy>(&mut self,site:&HeadlessSite,retiring:bool,decoder:Option<&mut semio_framework_job::OriginalJobDecodeOwner>,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure> {
        self.turn_inner(site,retiring,decoder,retiring,run)
    }
    pub(super) fn turn_decoder_close<R:Copy>(&mut self,site:&HeadlessSite,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure> {
        self.turn_inner(site,true,None,true,run)
    }
    fn turn_inner<R:Copy>(&mut self,site:&HeadlessSite,retiring:bool,decoder:Option<&mut semio_framework_job::OriginalJobDecodeOwner>,decoder_close:bool,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure> {
        let available=if retiring { self.fuel } else { self.fuel.saturating_sub(self.reserve_fuel) };
        let grant=if decoder_close {narrow(HEADLESS_GRANT,remaining(self.stock,self.spent))} else if retiring { self.retirement_grant() } else { self.business_grant() };
        if available==0||grant.maximum_items==0||grant.maximum_depth==0 { return Err(refusal("headless original business or retirement budget exhausted").into()); }
        let now=(self.now_us)().ok_or_else(||refusal("headless original clock unavailable"))?;
        if !retiring&&now>=self.deadline { return Err(refusal("headless original lifetime deadline exhausted").into()); }
        let deadline=if retiring { self.deadline } else { now.saturating_add(site.step_budget_us).min(self.deadline) };
        let fuel=if decoder_close {available.min(site.fuel_per_step.max(1024))} else if retiring { available.min(1024) } else { available.min(site.fuel_per_step) };
        if fuel==0 { return Err(refusal("headless original turn fuel exhausted").into()); }
        self.stride.begin(Some(now));
        let parent=self.parent.as_ref().ok_or_else(||refusal("headless original parent is not admitted"))?;
        if self.dispatch.is_none() { self.dispatch=Some(parent.issue_dispatch()?); }
        let dispatch=self.dispatch.as_ref().expect("original headless dispatch");
        let birth=&mut self.birth;
        let run=|cx:&mut StepContext<'_>|{
            if retiring {
                if !birth.terminal_is_empty() { birth.close_step(cx)?; }
            } else if cx.return_birth_requested()&&!cx.return_birth_state()?.origin_current {
                birth.service(cx)?;
            }
            run(cx)
        };
        let cx=parent.borrow_context_for_turn(dispatch,StepBudget::new(self.fuel,self.deadline,self.stock),self.now_us,&mut self.sequence,&mut self.spent)?;
        let mut cx=if let Some(decoder)=decoder {cx.with_original_decoder(decoder)} else {cx};
        cx.bind_original_clock_binding(self.binding)?;
        cx.restore_clock_stride(self.stride);
        let result=if retiring {
            cx.with_original_retirement(|cx|cx.with_original_work_loan(fuel,self.deadline,|cx|cx.with_retained_loan(grant,run)))
        } else {
            cx.with_original_work_loan(fuel,deadline,|cx|cx.with_retained_loan(grant,run))
        };
        self.fuel=cx.original_turn_fuel_remaining().min(cx.original_source_fuel_remaining()).min(self.fuel);
        self.stride=cx.clock_stride();
        result
    }

    /// ♻️ Closes one retained original owner inside one host-issued Source turn.
    pub(super) fn step_cursor<T:semio_framework_value::retirement::RetireOwned>(&mut self,cursor:&mut semio_framework_value::retirement::controlled::ControlledRetirement<T>)->Result<RetainedCloneStep,OriginalTurnFailure> {
        let grant=self.retirement_grant();
        let Some((poll,work))=pump(self.fuel,self.deadline,self.now_us,grant,|effect|cursor.step(grant.maximum_copy_bytes,effect))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        match poll {
            RetainedWorkPoll::Complete(turn)=>match turn.result {Ok(step)=>{self.pay(step.progress(),work)?;Ok(step)},Err(failure)=>{self.pay(failure.retained_progress(),work)?;Err(failure.into())}},
            RetainedWorkPoll::Pending{..}=>{self.pay(Default::default(),work)?;Ok(RetainedCloneStep::Progress(Default::default()))}
        }
    }

    pub(super) fn close_step(&mut self)->Result<RetainedCloneStep,OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let grant=self.retirement_grant();
        if self.fuel==0||grant.maximum_items==0||grant.maximum_depth==0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let(fuel,deadline,now)=(self.fuel,self.deadline,self.now_us);
        if let Some(parent)=self.parent.as_mut() {
            if parent.terminal_is_empty() { self.dispatch=None;self.parent=None;let progress=RetainedCloneProgress {copied_items:1,..Default::default()};self.pay(progress,1)?;return Ok(RetainedCloneStep::Progress(progress)); }
            let Some((poll,work))=pump(fuel,deadline,now,grant,|effect|parent.close_step(effect))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            return match poll {
                RetainedWorkPoll::Complete(turn)=>match turn.result {Ok(step)=>{self.pay(step.progress(),work)?;Ok(step)},Err(failure)=>{let failure=OriginalTurnFailure::from(failure);self.pay(failure.retained_progress(),work)?;Err(failure)}},
                RetainedWorkPoll::Pending{..}=>{self.pay(Default::default(),work)?;Ok(RetainedCloneStep::Progress(Default::default()))}
            };
        }
        if let Some(authority)=self.authority.as_mut() {
            if authority.terminal_is_empty() { self.authority=None;let progress=RetainedCloneProgress {copied_items:1,..Default::default()};self.pay(progress,1)?;return Ok(RetainedCloneStep::Progress(progress)); }
            let Some((turn,work))=pump(fuel,deadline,now,grant,|effect|authority.close_step(effect))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            return match turn.result {Ok(step)=>{self.pay(step.progress(),work)?;Ok(step)},Err(error)=>{self.pay(error.retained_progress(),work)?;Err(error.into())}};
        }
        if let Some(cancel)=self.cancel.take() {
            self.cancel_retirement=Some(CancelTokenRetirement::from_token(cancel));
            let progress=RetainedCloneProgress {copied_items:1,..Default::default()};
            self.pay(progress,1)?;
            return Ok(RetainedCloneStep::Progress(progress));
        }
        let owner=self.cancel_retirement.as_mut().expect("retained original cancellation retirement");
        if owner.terminal_is_empty() { self.cancel_retirement=None;let progress=RetainedCloneProgress {copied_items:1,..Default::default()};self.pay(progress,1)?;return Ok(RetainedCloneStep::Progress(progress)); }
        let Some((turn,work))=pump(fuel,deadline,now,grant,|effect|owner.close_step(effect))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        match turn.result {
            Ok(step)=>{self.pay(step.progress(),work)?;Ok(step)}
            Err(semio_framework_async::CancelTokenRetirementError::Refused(error))=>{self.pay(error.retained_progress(),work)?;Err(error.into())}
            Err(semio_framework_async::CancelTokenRetirementError::Blocked(_))=>{self.pay(Default::default(),work)?;Ok(RetainedCloneStep::Progress(Default::default()))}
        }
    }
}
