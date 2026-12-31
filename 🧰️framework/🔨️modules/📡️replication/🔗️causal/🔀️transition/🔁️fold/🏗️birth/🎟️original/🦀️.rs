//! 🎟️ History coroutines retain original runners and decoder lineage through construction and closure.
use super::super::*;
use semio_framework_value_native_owned::{ORIGINAL_INVOCATION_WORK,native_decoding::NativeDecodeControl,native_decoding::OriginalReceivingPrimary,native_decoding::NativeConstructionStepOutcome,native_decoding::NativeConstructionStepResult};use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;

const FOLD_BODY_WORK: u64 = 1 << 12;
const FOLD_BATCH_MAXIMUM_ITEMS: usize = 1024;
const FOLD_BATCH_ITEM_COPY_BYTES: usize = 4096;
const FOLD_BATCH_ITEM_CAPACITY_BYTES: usize = 4096;
const FOLD_BATCH_ITEM_RELEASE_BYTES: usize = 1024;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

fn shared_bytes<T>() -> usize { std::alloc::Layout::new::<[usize; 2]>().extend(std::alloc::Layout::new::<T>()).unwrap().0.pad_to_align().size() }

impl<'a, T: RetireOwned> HistoryFoldJob<'a, T> {
    /// ⛽️ Prices the original fold body and its receiving invocation's reply handoff.
    pub const ORIGINAL_STEP_WORK: u64 = FOLD_BODY_WORK + ORIGINAL_INVOCATION_WORK;

    /// 📦️ The most retained items one original step is ever quoted, as declared by `📦️batch/batch.json`.
    pub const ORIGINAL_MAXIMUM_BATCH_ITEMS: usize = FOLD_BATCH_MAXIMUM_ITEMS;

    #[cfg(feature = "testkit")]
    pub const TEST_BATCH_ITEM_COPY_BYTES: usize = FOLD_BATCH_ITEM_COPY_BYTES;
    #[cfg(feature = "testkit")]
    pub const TEST_BATCH_ITEM_CAPACITY_BYTES: usize = FOLD_BATCH_ITEM_CAPACITY_BYTES;
    #[cfg(feature = "testkit")]
    pub const TEST_BATCH_ITEM_RELEASE_BYTES: usize = FOLD_BATCH_ITEM_RELEASE_BYTES;

    /// ⛽️ Prices `items` consecutive original actions: one full step plus one body page for every further item.
    pub fn original_batched_step_work(items: usize) -> u64 { Self::ORIGINAL_STEP_WORK.saturating_add(FOLD_BODY_WORK.saturating_mul(items.clamp(1, FOLD_BATCH_MAXIMUM_ITEMS).saturating_sub(1) as u64)) }

    /// 📐️ Quotes the concrete future, fixed retirement directory and actual shared control headers.
    pub fn original_birth_demand<R, F>(_: &R) -> Result<RetirementDemand, ValueError>
    where R: FnOnce(HistoryFoldControl) -> F, F: Future<Output = Result<T, semio_framework_replication_error::ProtocolError>> + Send + 'a {
        let capacity_bytes = shared_bytes::<FoldControlState>().checked_add(128 * size_of::<Box<dyn ErasedSnapshotRetirement>>()).and_then(|bytes| bytes.checked_add(size_of::<F>())).and_then(|bytes| bytes.checked_add(shared_bytes::<FoldWake>())).ok_or_else(|| invalid("history fold original construction size overflow"))?;
        let copy_bytes = size_of::<Self>().checked_mul(2).and_then(|bytes| bytes.checked_add(size_of::<R>())).ok_or_else(|| invalid("history fold original construction copy overflow"))?;
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() })
    }

    /// 🫴️ The runner remains original on refusal; the admitted job precedes every receipt response.
    pub fn admit_original<R, F>(runner: &mut Option<R>, output: &mut Option<Self>, native: &mut NativeDecodeControl<'_>) -> NativeConstructionStepOutcome<bool, OriginalReceivingPrimary>
    where R: FnOnce(HistoryFoldControl) -> F, F: Future<Output = Result<T, semio_framework_replication_error::ProtocolError>> + Send + 'a {
        let demand = match runner.as_ref().ok_or_else(|| invalid("history fold requires its original runner")).and_then(Self::original_birth_demand) {
            Ok(demand) if output.is_none() => demand,
            Ok(_) => return NativeConstructionStepOutcome { work: 0, result: Some(Err(invalid("history fold destination is occupied").into())), receipt_refusal: None, progress: Default::default() },
            Err(error) => return NativeConstructionStepOutcome { work: 0, result: Some(Err(error.into())), receipt_refusal: None, progress: Default::default() },
        };
        native.receive_construction_step_typed(demand, |native, _| {
            if native.owned_bytes().checked_add(demand.capacity_bytes).is_none_or(|bytes| bytes > native.maximum_bytes()) { return NativeConstructionStepResult { work: 0, result: Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "history fold birth exceeds its original decoder ceiling").into()), progress: Default::default() }; }
            let mut job = Self::new(runner.take().unwrap());
            job.native_binding = Some((native.ledger_identity(), native.retirement_recipient_identity()));
            *output = Some(job);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: 0 };
            let result = Ok(true);
            NativeConstructionStepResult { work: 1, result, progress }
        })
    }

    /// 🪪️ Refuses a decoder lineage other than the one that admitted this job; charges nothing and leaves the job resident.
    pub fn validate_original(&self, native: &dyn NativeDecodeCloseControl) -> Result<(), ValueError> {
        if self.native_binding != Some((native.ledger_identity(), native.retirement_recipient_identity())) { return Err(invalid("history fold changed its original receiving source")); }
        Ok(())
    }

    /// 🪜️ Runs one original transition; `items` requests a batch clamped to at least one and at most the declared maximum. A refused batch can be retried with fewer items; completed output remains resident through every refused receipt.
    pub fn step_original(&mut self, native: &mut NativeDecodeControl<'_>, body: usize, items: usize) -> NativeConstructionStepOutcome<HistoryFoldJobStep<()>, OriginalReceivingPrimary> {
        self.last_work=0;
        if let Err(error) = self.validate_original(native) { return NativeConstructionStepOutcome { work: 0, result: Some(Err(error.into())), receipt_refusal: None, progress: Default::default() }; }
        if self.original_output.is_some()&&!self.cancelling { return NativeConstructionStepOutcome { work: 0, result: Some(Ok(HistoryFoldJobStep::Ready { value: (), progress: Default::default() })), receipt_refusal: None, progress: Default::default() }; }
        let ready_copy = if self.control_closed && matches!(self.result, Some(Ok(_))) { 2 * size_of::<ControlledRetirement<T>>() } else { 0 };
        let demand = match self.original_step_demand(body, items) {
            Ok(demand) => demand,
            Err(error) => return NativeConstructionStepOutcome { work: 0, result: Some(Err(error.into())), receipt_refusal: None, progress: Default::default() },
        };
        native.receive_construction_step_typed(demand, |native, grant| {
            let step_grant = RetainedCloneGrant { maximum_items: items.clamp(1, FOLD_BATCH_MAXIMUM_ITEMS), maximum_copy_bytes: demand.copy_bytes - ready_copy, maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth };
            self.last_work = 0;
            let result = match native.with_effect(step_grant, Self::original_batched_step_work(items) - ORIGINAL_INVOCATION_WORK, |_, effect| self.step_lent(effect, body, &mut || false)) {
                Ok(Some(result)) => result,
                Ok(None) => Ok(HistoryFoldJobStep::Pending { completed: self.completed(), released_bytes: 0, progress: Default::default() }),
                Err(error) => Err(error),
            };
            let mut progress = match &result {
                Ok(HistoryFoldJobStep::Pending { progress, .. } | HistoryFoldJobStep::Ready { progress, .. } | HistoryFoldJobStep::Rejected { progress }) => *progress,
                Err(error) => error.retained_progress(),
            };
            let result = result.map(|step| match step {
                HistoryFoldJobStep::Ready { value, .. } => {
                    self.original_output = Some(ControlledRetirement::retain(value));
                    self.terminal = false;
                    progress.copied_bytes += ready_copy;
                    HistoryFoldJobStep::Ready { value: (), progress }
                }
                HistoryFoldJobStep::Pending { completed, released_bytes, progress } => HistoryFoldJobStep::Pending { completed, released_bytes, progress },
                HistoryFoldJobStep::Rejected { progress } => HistoryFoldJobStep::Rejected { progress },
            });
            let quote_refusal = if progress.fits(grant) && progress.copied_bytes <= demand.copy_bytes && progress.retained_capacity_bytes <= demand.capacity_bytes && progress.released_bytes <= demand.release_bytes { None } else { Some(invalid("history fold transition exceeded its declared physical effects").with_retained_progress(progress)) };
            let allocation_refusal = None;
            let result = match result {
                Ok(step) if quote_refusal.is_none() && allocation_refusal.is_none() => Ok(step),
                result => Err(OriginalReceivingPrimary::from_fields(result.err(),quote_refusal,allocation_refusal,None,None,None,None,None,None,progress)),
            };
            NativeConstructionStepResult { work: u128::from(self.last_work), result, progress }
        })
    }

    /// 📦️ Reserves bounded per-item credits in addition to the known next action.
    fn original_batched_step_grant(&self,items:usize,body:usize)->Result<RetainedCloneGrant,ValueError>{
        let items=items.clamp(1,FOLD_BATCH_MAXIMUM_ITEMS);
        let mut grant=self.next_step_grant(items,body)?;
        let extra=if !self.control_closed&&!self.future_finished&&self.future.is_some()&&!self.cancelling&&self.control.empty()&&!self.control.0.cancelled.load(Ordering::Acquire){items-1}else{0};
        grant.maximum_copy_bytes=grant.maximum_copy_bytes.checked_add(extra.checked_mul(FOLD_BATCH_ITEM_COPY_BYTES).ok_or_else(||invalid("history batch copy overflow"))?).ok_or_else(||invalid("history batch copy overflow"))?;
        grant.maximum_capacity_bytes=grant.maximum_capacity_bytes.checked_add(extra.checked_mul(FOLD_BATCH_ITEM_CAPACITY_BYTES).ok_or_else(||invalid("history batch capacity overflow"))?).ok_or_else(||invalid("history batch capacity overflow"))?;
        grant.maximum_release_bytes=grant.maximum_release_bytes.checked_add(extra.checked_mul(FOLD_BATCH_ITEM_RELEASE_BYTES).ok_or_else(||invalid("history batch release overflow"))?).ok_or_else(||invalid("history batch release overflow"))?;
        Ok(grant)
    }

    /// 📏️ Borrows the next original coroutine action including its final retained output handoff.
    pub fn original_step_demand(&self,body:usize,items:usize)->Result<RetirementDemand,ValueError>{
        let ready_copy=if self.control_closed&&matches!(self.result,Some(Ok(_))){2*size_of::<ControlledRetirement<T>>()}else{0};
        self.original_batched_step_grant(items,body).and_then(|grant|Ok(RetirementDemand{copy_bytes:grant.maximum_copy_bytes.checked_add(ready_copy).ok_or_else(||invalid("original history output copy overflow"))?,capacity_bytes:grant.maximum_capacity_bytes,release_bytes:grant.maximum_release_bytes,depth:grant.maximum_depth}))
    }

    /// 🔢️ Retained items one original step must hold at once: every waiting coroutine frame when the coroutine is polled, one for each cleanup step.
    pub fn original_step_items(&self)->usize{if self.control_closed||self.future_finished||self.future.is_none()||!self.control.empty(){1}else{self.next_local_admission_item_demand().max(1)}}

    /// 👁️ Observes whether the same original native output is ready for its funded handoff.
    pub fn original_output_ready(&self)->bool{self.original_output.is_some()}
    /// 🧯️ Observes an original refusal only after all producer cleanup has completed.
    pub fn original_rejection_ready(&self)->bool{self.control_closed&&matches!(self.result,Some(Err(_)))}

    /// 📬️ A separate funded header handoff installs the actual output before receipt acceptance.
    pub fn take_original_output(&mut self, output: &mut Option<T>, native: &mut NativeDecodeControl<'_>) -> NativeConstructionStepOutcome<bool, OriginalReceivingPrimary> {
        let valid = self.validate_original(native).and_then(|()| if output.is_none() && self.original_output.as_ref().is_some_and(ControlledRetirement::original_is_untouched) { Ok(()) } else { Err(invalid("original history fold output is absent, retiring or its destination is occupied")) });
        if let Err(error) = valid { return NativeConstructionStepOutcome { work: 0, result: Some(Err(error.into())), receipt_refusal: None, progress: Default::default() }; }
        let demand = Self::original_output_demand();
        native.receive_construction_step_typed(demand, |_, _| {
            *output = self.original_output.as_mut().unwrap().take_original();
            self.original_output = None;
            self.terminal = self.control_closed && self.future.is_none() && self.result.is_none() && self.waker.is_none();
            NativeConstructionStepResult { work: 1, result: Ok(true), progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
        })
    }

    /// 🧯️ Hands back the complete actual producer cause after its coroutine and control have closed.
    pub fn take_original_rejection(&mut self,output:&mut Option<semio_framework_replication_error::ProtocolError>,native:&mut NativeDecodeControl<'_>)->NativeConstructionStepOutcome<bool,OriginalReceivingPrimary>{
        if let Err(error)=self.validate_original(native){return NativeConstructionStepOutcome{work:0,result:Some(Err(error.into())),receipt_refusal:None,progress:Default::default()}}
        if output.is_some(){return NativeConstructionStepOutcome{work:0,result:Some(Err(invalid("original fold rejection destination is occupied").into())),receipt_refusal:None,progress:Default::default()}}
        if !self.original_rejection_ready(){return NativeConstructionStepOutcome{work:0,result:Some(Ok(false)),receipt_refusal:None,progress:Default::default()}}
        let demand=Self::original_rejection_demand();
        native.receive_construction_step_typed(demand,|_,_|{
            let Some(Err(original))=self.result.take()else{unreachable!("qualified original fold rejection remains retained")};
            *output=Some(original);
            self.terminal=self.control_closed&&self.future.is_none()&&self.result.is_none()&&self.waker.is_none()&&self.original_output.is_none();
            NativeConstructionStepResult{work:1,result:Ok(true),progress:RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
        })
    }
    /// ♻️ A real cleanup receiver takes the same closed producer cause under its remaining retirement stock.
    pub fn take_original_rejection_retiring(&mut self,output:&mut Option<semio_framework_replication_error::ProtocolError>,native:&dyn NativeDecodeCloseControl,grant:RetainedCloneGrant,maximum_work:u64)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{
        let result=(||->Result<RetainedCloneProgress,ValueError>{
            self.validate_original(native)?;
            if output.is_some(){return Err(invalid("original retiring fold rejection destination is occupied"))}
            let demand=Self::original_rejection_demand();
            if !self.original_rejection_ready()||maximum_work==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(Default::default())}
            let Some(Err(original))=self.result.take()else{unreachable!("qualified retiring fold rejection remains retained")};
            *output=Some(original);self.terminal=self.control_closed&&self.future.is_none()&&self.result.is_none()&&self.waker.is_none()&&self.original_output.is_none();
            Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
        })();
        let work=u64::from(result.as_ref().is_ok_and(|progress|progress.copied_items!=0));
        semio_framework_value::RetainedWorkOutcome{result:result.map_err(Into::into),work:u128::from(work)}
    }

    /// 📐️ Prices the producer error slot, recipient slot and terminal metadata before any owner transfers.
    pub fn original_rejection_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Result<T,semio_framework_replication_error::ProtocolError>>>()+2*size_of::<Option<semio_framework_replication_error::ProtocolError>>()+size_of::<bool>(),depth:1,..Default::default()}}

    /// 📦️ Quotes the unchanged output header before the original decoder is borrowed for its transfer.
    pub fn original_output_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<T>()+2*size_of::<Option<T>>(),depth:1,..Default::default()}}

    /// 📏️ Completion and post-effect refusal keep actual output inside the original job until handoff or closure.
    pub fn next_original_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty(){return Ok(Default::default())}
        if self.control_closed&&matches!(self.result,Some(Ok(_))){let mut demand=Self::output_handoff_demand();demand.copy_bytes+=2*size_of::<ControlledRetirement<T>>();return Ok(demand)}
        if let Some(owner)=&self.original_output{if owner.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<ControlledRetirement<T>>>()+size_of::<bool>(),depth:1,..Default::default()})}let mut demand=owner.next_demand(body)?;demand.depth=demand.depth.max(1);return Ok(demand)}
        if self.control_closed&&self.future.is_none()&&self.result.is_none()&&self.waker.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()})}
        let mut demand=self.next_demand(body)?;demand.depth=demand.depth.max(1);Ok(demand)
    }

    /// ♻️ Closing borrows the original decoder even after cancellation, without creating fresh authority; the reported work is what the turn's effect recorded.
    pub fn close_original(&mut self, native: &mut dyn NativeDecodeCloseControl, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let result=self.lent(effect,|job,grant|->Result<RetainedCloneStep,ValueError>{
            job.validate_original(native)?;
            if job.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
            job.request_cancel();
            let demand=job.next_original_close_demand(body)?;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
            native.charge(demand.capacity_bytes)?;
            if let Some(owner)=job.original_output.as_mut(){
                if owner.terminal_is_empty(){owe_split(&job.control,&job.closed_slot,job.control_closed,1u64)?;job.original_output=None;job.terminal=job.control_closed&&job.future.is_none()&&job.result.is_none()&&job.waker.is_none();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
                let (step,_)=settled(charged_split(&job.control,&job.closed_slot,job.control_closed,|effect|{let poll=owner.step(body,&mut effect.nested(grant));let work=match &poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.work,semio_framework_value::RetainedWorkPoll::Pending{work}=>*work};(poll,work)})?)?;return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            if job.control_closed&&job.future.is_none()&&job.result.is_none()&&job.waker.is_none(){owe_split(&job.control,&job.closed_slot,job.control_closed,1u64)?;job.terminal=true;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
            job.close_inner(body,grant)
        }).and_then(|result|result);
        semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()})
    }
}


