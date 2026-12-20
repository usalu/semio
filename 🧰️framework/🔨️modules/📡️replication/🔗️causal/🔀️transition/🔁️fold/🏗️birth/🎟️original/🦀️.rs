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

#[cfg(test)]
mod rejection_laws {
 use super::*;
 use semio_framework_value_native_owned::native_decoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity,OriginalConstructionAuthority,OriginalConstructionRecipient,OriginalConstructionGrant,OriginalConstructionGrantComplete,OriginalConstructionAccept,OriginalConstructionAcceptComplete};
 struct Physical{left:RetainedCloneGrant,submitted:RetainedCloneProgress}
 fn debit(g:&mut RetainedCloneGrant,p:RetainedCloneProgress){assert!(p.fits(*g));g.maximum_items-=p.copied_items;g.maximum_copy_bytes-=p.copied_bytes;g.maximum_capacity_bytes-=p.retained_capacity_bytes;g.maximum_release_bytes-=p.released_bytes;}
 struct PhysicalDriver;
 impl OriginalConstructionRecipient for PhysicalDriver{
  type Context<'t,'s>=Physical where 's:'t;
  fn validate_context<'t,'s>(&self,_:&Physical)->Result<(),ValueError> where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&Physical)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
  fn grant<'a,'t,'s>(&mut self,c:&mut Physical,reply:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a> where 's:'t{reply.complete(Ok(c.left))}
  fn accept<'a,'t,'s>(&mut self,c:&mut Physical,reply:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a> where 's:'t{let(g,p)=(reply.grant(),reply.progress());let result=(||{assert!(p.fits(g));c.submitted=c.submitted.checked_add(p)?;debit(&mut c.left,p);Ok::<(),ValueError>(())})();reply.complete(result)}
  fn submitted<'t,'s>(&self,c:&Physical)->RetainedCloneProgress where 's:'t{c.submitted}
 }
 struct Work(u64);
 struct WorkDriver;
 impl OriginalWorkRecipient for WorkDriver{
  type Context<'t,'s>=Work where 's:'t;
  fn validate_context<'t,'s>(&self,_:&Work)->Result<(),ValueError> where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&Work)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
  fn admits<'r,'t,'s>(&mut self,c:&mut Work,q:OriginalWorkQuote<'r>,observed:u64,extra:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{q.complete(Ok(observed.checked_add(extra).is_some_and(|n|n<=c.0)))}
  fn settle_partial<'r,'t,'s>(&mut self,_:&mut Work,c:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{c.complete(Ok(()))}
  fn recover_partial<'r,'t,'s>(&mut self,_:&mut Work,c:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{c.pending()}
 }
 fn receiving<T>(native:&mut NativeDecodeControl<'_>,physical:&mut Physical,work:&mut Work,call:impl FnOnce(&mut NativeDecodeControl<'_>)->T)->T{
  OriginalWorkAuthority::new(WorkDriver).with_loan(work,|work|native.with_work_recipient(work,|native|OriginalConstructionAuthority::new(PhysicalDriver).with_loan(physical,|physical|native.with_construction_recipient(physical,|native|Ok::<_,ValueError>(call(native))))?)).unwrap().unwrap()
 }
 fn policy(value:&serde_json::Value)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:value["items"].as_u64().unwrap()as usize,maximum_copy_bytes:value["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:value["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:value["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:value["depth"].as_u64().unwrap()as usize}}
 fn close_value<T:RetireOwned>(value:T,left:&mut RetainedCloneGrant,work:&mut u64){
  let mut owner=ControlledRetirement::new(value).ok().unwrap();
  for _ in 0..100000{if owner.terminal_is_empty(){return}let turn=semio_framework_value_clone_source_testing::drive::drive(*left,1<<16,|effect|owner.step(4096,effect));let(step,used)=(turn.result.unwrap(),turn.work);let used=u64::try_from(used).unwrap();assert!(used<=*work);*work-=used;debit(left,step.progress());}
  panic!("original rejection value did not retire")
 }
 #[test]
 fn actual_rejection_takes_the_same_cause_only_after_closed_control_and_qualified_receiving(){
  let law:serde_json::Value=serde_json::from_str(include_str!("rejection.json")).unwrap();
   let fold_law: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
   let work_cases = fold_law["originalStepWork"]["cases"].as_array().unwrap();
   assert_eq!(HistoryFoldJob::<()>::ORIGINAL_STEP_WORK, work_cases[1]["available"].as_u64().unwrap());
  for case in law["cases"].as_array().unwrap(){
   let mut physical=Physical{left:policy(&law["stock"]),submitted:Default::default()};let mut fuel=law["stock"]["work"].as_u64().unwrap();let mut cleanup=policy(&law["cleanup"]);let mut cleanup_work=law["cleanup"]["work"].as_u64().unwrap();
   let failing=case["result"]!="value";let cause=failing.then(||semio_framework_replication_error::ProtocolError::Malformed{what:"original-fold",offset:7,detail:"complete original cause".into()});let pointer=cause.as_ref().map(|cause|match cause{semio_framework_replication_error::ProtocolError::Malformed{detail,..}=>detail.as_ptr(),_=>unreachable!()});
   let held=std::sync::Arc::new(std::sync::Mutex::new(cause));drop(held.lock().unwrap());let lent=held.clone();let mut runner=Some(move|_control|async move{match lent.lock().unwrap().take(){Some(cause)=>Err::<(),_>(cause),None=>Ok(())}});let mut job=None;let mut accept=|_|true;let mut native=NativeDecodeControl::new(physical.left.maximum_capacity_bytes,&mut accept);
   let(turn,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||receiving(&mut native,&mut physical,&mut Work(fuel),|native|HistoryFoldJob::admit_original(&mut runner,&mut job,native)));assert_eq!((allocated,released),(turn.progress.retained_capacity_bytes,turn.progress.released_bytes));assert!(turn.receipt_refusal.is_none());assert_eq!(turn.result.unwrap().unwrap(),true);fuel-=u64::try_from(turn.work).unwrap();
   let job=job.as_mut().unwrap();
    for boundary in work_cases {
     let available = boundary["available"].as_u64().unwrap();
     let (turn, performed) = receiving(&mut native, &mut physical, &mut Work(available), |native| {
      let before = native.actual_work();
      let turn = job.step_original(native, 4096, 1);
      (turn, native.actual_work() - before)
     });
     assert!(turn.receipt_refusal.is_none());
     assert!(matches!(turn.result.unwrap().unwrap(), HistoryFoldJobStep::Pending { .. }));
     assert_eq!(turn.work, u128::from(boundary["bodyPerformed"].as_u64().unwrap()));
     assert_eq!(performed, u128::from(boundary["nativePerformed"].as_u64().unwrap()));
     fuel -= u64::try_from(performed).unwrap();
    }
   if case["controlClosed"].as_bool().unwrap(){
    for _ in 0..100000{
     if job.original_rejection_ready()||job.original_output_ready(){break}
     let(turn,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||receiving(&mut native,&mut physical,&mut Work(fuel),|native|job.step_original(native,4096,1)));assert_eq!((allocated,released),(turn.progress.retained_capacity_bytes,turn.progress.released_bytes));assert!(turn.receipt_refusal.is_none());assert!(turn.result.unwrap().is_ok());fuel=fuel.checked_sub(u64::try_from(turn.work).unwrap()).unwrap();
    }
    assert!(job.original_rejection_ready()||job.original_output_ready());
   }
   let mut output=if case["destinationEmpty"].as_bool().unwrap(){None}else{Some(semio_framework_replication_error::ProtocolError::Malformed{what:"receiver",offset:3,detail:"existing owner".into()})};
   let before=physical.submitted;
   let turn=receiving(&mut native,&mut physical,&mut Work(fuel),|native|job.take_original_rejection(&mut output,native));assert!(turn.receipt_refusal.is_none());let taken=match turn.result.unwrap(){Ok(taken)=>taken,Err(error)=>{close_value(error,&mut cleanup,&mut cleanup_work);false}};fuel=fuel.checked_sub(u64::try_from(turn.work).unwrap()).unwrap();
   assert_eq!(taken,case["taken"].as_bool().unwrap());if !taken{assert_eq!(physical.submitted,before)}
   if taken{let semio_framework_replication_error::ProtocolError::Malformed{what,offset,detail}=output.as_ref().unwrap()else{panic!("whole original cause changed")};assert_eq!((*what,*offset),("original-fold",7));assert_eq!(Some(detail.as_ptr()),pointer)}
   if let Some(cause)=output.take(){close_value(cause,&mut cleanup,&mut cleanup_work)}
   if !case["destinationEmpty"].as_bool().unwrap(){
    let denied=job.take_original_rejection_retiring(&mut output,&native,cleanup,0);assert_eq!(denied.result.unwrap(),RetainedCloneProgress::default());assert_eq!(denied.work,0);assert!(output.is_none()&&job.original_rejection_ready());
    let turn=job.take_original_rejection_retiring(&mut output,&native,cleanup,cleanup_work);let progress=turn.result.unwrap();cleanup_work-=u64::try_from(turn.work).unwrap();debit(&mut cleanup,progress);
    let semio_framework_replication_error::ProtocolError::Malformed{detail,..}=output.as_ref().unwrap()else{panic!("actual retiring cause changed")};assert_eq!(Some(detail.as_ptr()),pointer);
    close_value(output.take().unwrap(),&mut cleanup,&mut cleanup_work);
   }
   for _ in 0..100000{if job.terminal_is_empty(){break}let turn=semio_framework_value_clone_source_testing::drive::drive(cleanup,1<<16,|effect|job.close_original(&mut native,4096,effect));let(step,work)=(turn.result.unwrap(),turn.work);cleanup_work=cleanup_work.checked_sub(u64::try_from(work).unwrap()).unwrap();debit(&mut cleanup,step.progress());}assert!(job.terminal_is_empty());
   let _=fuel;
  }
 }
 #[test]
 fn insufficient_batch_stock_preserves_the_job_and_one_item_retry_advances(){
  let law:serde_json::Value=serde_json::from_str(include_str!("rejection.json")).unwrap();
  let mut physical=Physical{left:policy(&law["stock"]),submitted:Default::default()};let mut cleanup=policy(&law["cleanup"]);let mut cleanup_work=law["cleanup"]["work"].as_u64().unwrap();
  let mut runner=Some(|_control:HistoryFoldControl|std::future::pending::<Result<(),semio_framework_replication_error::ProtocolError>>());let mut job=None;let mut accept=|_|true;let mut native=NativeDecodeControl::new(physical.left.maximum_capacity_bytes,&mut accept);
  let birth=receiving(&mut native,&mut physical,&mut Work(1<<20),|native|HistoryFoldJob::admit_original(&mut runner,&mut job,native));assert_eq!(birth.result.unwrap().unwrap(),true);
  let job=job.as_mut().unwrap();let demand=job.original_step_demand(4096,1).unwrap();
  physical.left=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  let before=physical.submitted;let denied=receiving(&mut native,&mut physical,&mut Work(1<<22),|native|job.step_original(native,4096,64));assert!(denied.result.is_none()&&denied.receipt_refusal.is_none());assert_eq!(denied.work,0);assert_eq!(physical.submitted,before);
  let retry=receiving(&mut native,&mut physical,&mut Work(1<<22),|native|job.step_original(native,4096,1));assert!(retry.receipt_refusal.is_none());assert!(matches!(retry.result,Some(Ok(HistoryFoldJobStep::Pending{..}))));assert!(retry.work>0);
  for _ in 0..100000{if job.terminal_is_empty(){break}let turn=semio_framework_value_clone_source_testing::drive::drive(cleanup,1<<16,|effect|job.close_original(&mut native,4096,effect));let(step,work)=(turn.result.unwrap(),turn.work);cleanup_work=cleanup_work.checked_sub(u64::try_from(work).unwrap()).unwrap();debit(&mut cleanup,step.progress());}assert!(job.terminal_is_empty());
 }
 /// 🚀️ Runs one tracked-local fold natively with `items` retained items per receiving step and returns its output with the turns it took.
 fn native_fold(items:usize,count:usize)->(Vec<String>,u64){
  let law:serde_json::Value=serde_json::from_str(include_str!("rejection.json")).unwrap();
  let mut stock=policy(&law["stock"]);stock.maximum_capacity_bytes*=16;let mut physical=Physical{left:stock,submitted:Default::default()};let mut cleanup=policy(&law["cleanup"]);let mut cleanup_work=law["cleanup"]["work"].as_u64().unwrap();
  let sources=std::sync::Arc::new((0..count).map(|index|format!("edit-{index}")).collect::<Vec<String>>());let lent=sources.clone();
  let mut runner=Some(move|control:HistoryFoldControl|async move{
   let mut ids=control.vector::<String>(count).await?;
   for source in lent.iter(){control.pulse().await?;let id=control.track(copy_history_text(source,&control).await?).unwrap_or_else(|_|unreachable!("strings are controlled")).await;control.push_vec(&mut ids,id.take()).await?;}
   Ok::<Vec<String>,semio_framework_replication_error::ProtocolError>(ids.take())
  });
  let mut job=None;let mut accept=|_|true;let mut native=NativeDecodeControl::new(physical.left.maximum_capacity_bytes,&mut accept);
  let turn=receiving(&mut native,&mut physical,&mut Work(1<<20),|native|HistoryFoldJob::admit_original(&mut runner,&mut job,native));assert_eq!(turn.result.unwrap().unwrap(),true);
  let job=job.as_mut().unwrap();let (mut turns,mut output)=(0u64,None);
  while !job.original_output_ready(){
   assert!(job.original_step_items()<=items.max(1)&&turns<200000,"fold stalled");turns+=1;
   let work=HistoryFoldJob::<Vec<String>>::original_batched_step_work(items);
   let(turn,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||receiving(&mut native,&mut physical,&mut Work(work),|native|job.step_original(native,4096,items)));
   assert_eq!((allocated,released),(turn.progress.retained_capacity_bytes,turn.progress.released_bytes),"turn {turns}: the receipt does not account every allocation of the step");
   assert!(turn.receipt_refusal.is_none(),"turn {turns}: {:?}",turn.receipt_refusal);assert!(turn.result.unwrap().is_ok());
  }
  let turn=receiving(&mut native,&mut physical,&mut Work(1<<20),|native|job.take_original_output(&mut output,native));assert!(turn.receipt_refusal.is_none());assert!(turn.result.unwrap().unwrap());
  for _ in 0..100000{if job.terminal_is_empty(){break}let turn=semio_framework_value_clone_source_testing::drive::drive(cleanup,1<<16,|effect|job.close_original(&mut native,4096,effect));let(step,work)=(turn.result.unwrap(),turn.work);cleanup_work=cleanup_work.checked_sub(u64::try_from(work).unwrap()).unwrap();debit(&mut cleanup,step.progress());}
  assert!(job.terminal_is_empty());
  (output.unwrap(),turns)
 }
 #[test]
 fn batched_original_steps_account_every_allocation_and_equal_the_one_item_fold(){
  let law:serde_json::Value=serde_json::from_str(include_str!("../../📦️batch/batch.json")).unwrap();
  assert_eq!(law["maximumItems"].as_u64().unwrap() as usize,FOLD_BATCH_MAXIMUM_ITEMS);assert_eq!(law["itemCopyBytes"].as_u64().unwrap() as usize,FOLD_BATCH_ITEM_COPY_BYTES);assert_eq!(law["itemCapacityBytes"].as_u64().unwrap() as usize,FOLD_BATCH_ITEM_CAPACITY_BYTES);assert_eq!(law["itemReleaseBytes"].as_u64().unwrap() as usize,FOLD_BATCH_ITEM_RELEASE_BYTES);
  for count in [0usize,1,3,12,48]{
   let (reference,reference_turns)=native_fold(1,count);assert_eq!(reference.len(),count);
   for items in [64usize,256,FOLD_BATCH_MAXIMUM_ITEMS]{
    let (batched,turns)=native_fold(items,count);
    assert_eq!(batched,reference,"count {count} items {items}");
    assert!(turns<=reference_turns&&(count<12||turns*10<=reference_turns),"count {count} items {items}: {turns} turns against {reference_turns} one-item turns");
   }
  }
 }
}