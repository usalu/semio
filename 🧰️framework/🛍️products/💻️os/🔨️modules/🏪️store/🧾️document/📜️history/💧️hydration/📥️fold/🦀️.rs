//! 🔁️ Envelope folds use the actual original coroutine birth, output and rejection recipients.
use super::*;
use semio_framework_job::StepLedger;
use semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary;

/// 🧭️ The currency whose quote can never be funded by the turn that was issued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldQuoteAxis { ItemsPerStep, Items, Copy, Capacity, Release, Depth, Fuel }

impl FoldQuoteAxis {
    /// 🏷️ Stable language-agnostic axis name used by the shared fixture.
    pub const fn name(self) -> &'static str {
        match self { Self::ItemsPerStep => "items-per-step", Self::Items => "items", Self::Copy => "copy", Self::Capacity => "capacity", Self::Release => "release", Self::Depth => "depth", Self::Fuel => "fuel" }
    }

    /// ⚠️ The typed terminal refusal of a quote that no later turn can fund.
    pub fn error(self) -> ValueError {
        ValueError::literal(ValueRefusalKind::OwnershipLimit, match self {
            Self::ItemsPerStep => "history fold step needs more retained items at once than one original receiving step is granted",
            Self::Items => "history fold quote needs more retained items than the turn is ever issued",
            Self::Copy => "history fold quote needs more copy bytes than the turn is ever issued",
            Self::Capacity => "history fold quote needs more capacity bytes than the turn is ever issued",
            Self::Release => "history fold quote needs more release bytes than the turn is ever issued",
            Self::Depth => "history fold quote needs more depth than the turn is ever issued",
            Self::Fuel => "history fold quote needs more fuel than the turn is ever issued",
        })
    }
}

/// 🧮️ Whether a quote is funded now, waits for the next turn's stock, or exceeds the issued ceiling and can never be funded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldQuoteVerdict { Funded, Wait, Unfundable(FoldQuoteAxis) }

/// 🧮️ Judges one quote against the remaining grant and the turn ceiling; a quote above the ceiling is terminal, never a wait.
///
/// `need` is absolute (headroom included); `step_items` is how many retained items the step requires at once and `quoted_items` how many the quote grants it.
pub fn fold_quote_verdict(need: RetainedCloneGrant, fuel_need: u64, step_items: usize, quoted_items: usize, remaining: RetainedCloneGrant, fuel: u64, ceiling: RetainedCloneGrant, ceiling_fuel: u64) -> FoldQuoteVerdict {
    use FoldQuoteAxis::*;
    let unfundable = if step_items > quoted_items { Some(ItemsPerStep) }
        else if need.maximum_items > ceiling.maximum_items { Some(Items) }
        else if need.maximum_copy_bytes > ceiling.maximum_copy_bytes { Some(Copy) }
        else if need.maximum_capacity_bytes > ceiling.maximum_capacity_bytes { Some(Capacity) }
        else if need.maximum_release_bytes > ceiling.maximum_release_bytes { Some(Release) }
        else if need.maximum_depth > ceiling.maximum_depth { Some(Depth) }
        else if fuel_need > ceiling_fuel { Some(Fuel) }
        else { None };
    if let Some(axis) = unfundable { return FoldQuoteVerdict::Unfundable(axis); }
    if need.maximum_items > remaining.maximum_items || need.maximum_copy_bytes > remaining.maximum_copy_bytes || need.maximum_capacity_bytes > remaining.maximum_capacity_bytes
        || need.maximum_release_bytes > remaining.maximum_release_bytes || need.maximum_depth > remaining.maximum_depth || fuel_need > fuel {
        return FoldQuoteVerdict::Wait;
    }
    FoldQuoteVerdict::Funded
}

/// 🧮️ Judges a quote against this step context's remaining grant and the grant its turn was issued.
pub fn turn_quote_verdict(cx: &StepContext<'_>, need: RetainedCloneGrant, fuel_need: u64, step_items: usize, quoted_items: usize) -> FoldQuoteVerdict {
    let (remaining, fuel) = (cx.retained_grant(), cx.fuel_remaining());
    let (issued, issued_fuel) = cx.original_turn_ceiling();
    let (ceiling, ceiling_fuel) = if issued.maximum_depth == 0 { (remaining, fuel) } else { (issued, issued_fuel) };
    match fold_quote_verdict(need, fuel_need, step_items, quoted_items, remaining, fuel, ceiling, ceiling_fuel) {
        FoldQuoteVerdict::Funded if cx.should_yield() => FoldQuoteVerdict::Wait,
        verdict => verdict,
    }
}

/// 🛃️ Funds one concrete fold action plus its original Source receipt before the native body runs; `Ok(None)` waits for the next turn, an unfundable quote is a typed refusal.
fn fold_receiving_quote(cx: &StepContext<'_>, demand: RetirementDemand, work: u64, step_items: usize, items: usize) -> Result<Option<(RetainedCloneGrant, u64)>, ValueError> {
    let overflow = || ValueError::literal(ValueRefusalKind::OwnershipLimit, "history fold quote overflows");
    let (headroom_items, copy, scope_work) = semio_framework_job::original_receiving_scope_headroom();
    let need = RetainedCloneGrant {
        maximum_items: headroom_items.checked_add(items).ok_or_else(overflow)?,
        maximum_copy_bytes: demand.copy_bytes.checked_add(copy).ok_or_else(overflow)?,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    };
    match turn_quote_verdict(cx, need, work.checked_add(scope_work).ok_or_else(overflow)?, step_items, items) {
        FoldQuoteVerdict::Funded => Ok(Some((RetainedCloneGrant {
            maximum_items: items,
            maximum_copy_bytes: demand.copy_bytes,
            maximum_capacity_bytes: demand.capacity_bytes,
            maximum_release_bytes: demand.release_bytes,
            maximum_depth: demand.depth,
        }, work))),
        FoldQuoteVerdict::Wait => Ok(None),
        FoldQuoteVerdict::Unfundable(axis) => Err(axis.error()),
    }
}

type FoldJob = semio_os_spr::HistoryFoldJob<'static, semio_os_spr::history::RetainedHistoryFold>;

/// 📐️ Fits the next fold page and its concrete Source controls in this maintenance slice; every further retained item the turn's grant funds, up to the declared maximum, rides in the same receiving step.
fn fold_step_quote(cx: &StepContext<'_>, job: &FoldJob) -> Result<Option<(usize, usize, RetainedCloneGrant, u64)>, ValueError> {
    let (_, headroom, _) = semio_framework_job::original_receiving_scope_headroom();
    let available = cx.retained_grant().maximum_copy_bytes.saturating_sub(headroom);
    let mut body = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(4096).min(available);
    if job.original_rejection_ready() {
        return Ok(fold_receiving_quote(cx, FoldJob::original_rejection_demand(), 1, 1, 1)?.map(|(grant, work)| (body, 1, grant, work)));
    }
    if job.original_output_ready() {
        return Ok(fold_receiving_quote(cx, FoldJob::original_output_demand(), 1, 1, 1)?.map(|(grant, work)| (body, 1, grant, work)));
    }
    if body == 0 {
        return Ok(None);
    }
    let step_items = job.original_step_items();
    let (headroom_items, _, _) = semio_framework_job::original_receiving_scope_headroom();
    let mut items = FoldJob::ORIGINAL_MAXIMUM_BATCH_ITEMS.min(cx.retained_grant().maximum_items.saturating_sub(headroom_items)).max(step_items);
    while items > step_items.max(1) {
        let funded = job.original_step_demand(body, items).ok().and_then(|demand| fold_receiving_quote(cx, demand, FoldJob::original_batched_step_work(items), step_items, items).ok().flatten());
        if let Some((grant, work)) = funded { return Ok(Some((body, items, grant, work))); }
        items = (items / 2).max(step_items.max(1));
    }
    let demand = job.original_step_demand(body, items)?;
    let reduced = body.saturating_sub(demand.copy_bytes.saturating_sub(available));
    let demand = if reduced == 0 || reduced == body {
        demand
    } else {
        body = reduced;
        job.original_step_demand(body, items)?
    };
    Ok(fold_receiving_quote(cx, demand, FoldJob::original_batched_step_work(items), step_items, items)?.map(|(grant, work)| (body, items, grant, work)))
}

/// 🕰️ Names what a waiting quote saw: the remaining grant and fuel, the yield flag and the layer holding each axis.
fn context_trace(cx:&StepContext<'_>)->String{
    format!("remaining={:?} fuel={} yield={} {}",cx.retained_grant(),cx.fuel_remaining(),cx.should_yield(),cx.retained_axes_text())
}

/// 🕰️ Names what a waiting fold step quote saw plus the demand of a full page and the scope headroom.
fn wait_trace(cx:&StepContext<'_>,job:&FoldJob)->String{
    format!("{} page_demand={:?} step_items={} headroom={:?}",context_trace(cx),job.original_step_demand(4096,1),job.original_step_items(),semio_framework_job::original_receiving_scope_headroom())
}

/// 🕰️ Names a native fold turn that opened no scope or ran no step: the silent gate it noted, the quote and the context.
pub(super) fn silent_turn_trace(cx:&StepContext<'_>,admitted:bool,ran:bool,quote:(RetainedCloneGrant,u64))->String{
    format!("native fold turn made no step: scope_admitted={admitted} ran={ran} quote={quote:?} {} {}",StepLedger::silent_gate_text(),context_trace(cx))
}

impl<P,M> RetainedPersistedDocumentHydration<P,M>
where P:ArtifactPack+semio_os_store_text_io::ArtifactStoreSnapshot+semio_os_spr::StoreState,M:semio_os_spr::StoreMutationFor<P>{
 fn capture_original_fold(failure:&mut Option<semio_framework_job::OriginalTurnFailure>,result:Option<Result<(),OriginalReceivingPrimary>>,receipt_refusal:Option<ValueError>,progress:RetainedCloneProgress){
  let primary=result.and_then(Result::err);
  if primary.is_some()||receipt_refusal.is_some(){*failure=Some(semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure{primary,receipt_refusal,progress}.into())}
 }
 pub(super) fn settle_original_receiving_scope(&mut self,cx:&mut StepContext<'_>,scope:Option<semio_framework_job::OriginalNativeReceivingOutcome>,result:Result<bool,semio_framework_job::OriginalTurnFailure>)->bool{
  let settlement=if scope.is_some(){cx.settle_receiving_scope().err()}else{None};
  match result{
   Err(failure)=>*self.original_context_failure=Some(failure),
   Ok(false)=>{},
   Ok(true)=>match scope{
    Some(scope) if scope.source_refusal.is_some()||scope.call.is_err()=>*self.original_context_failure=Some(semio_framework_job::OriginalTurnPrimary::NativeSource(scope).into()),
    Some(_)=>{},
    None=>*self.original_context_failure=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"original hydration receiving scope vanished").into()),
   },
  }
  if let Some(error)=settlement{
   if let Some(failure)=self.original_context_failure.as_mut(){failure.receipt_refusal.get_or_insert(error);}
   else{*self.original_context_failure=Some(error.into());}
  }
  self.original_failure.is_none()&&self.original_context_failure.is_none()
 }
 pub(super) fn begin_original_fold(&mut self,cx:&mut StepContext<'_>)->PersistedDocumentHydrationStep<P,M>{
  if self.fold_job.is_none(){
  let history=self.history.as_ref().expect("original fold History remains retained");let output=&mut*self.fold_job;let failure=&mut*self.original_failure;
  let mut runner=Some(|control|{let source=std::sync::Arc::clone(history);async move{source.fold_controlled(semio_os_spr::HistoryShape::Document,&control).await}});
  let demand=match FoldJob::original_birth_demand(runner.as_ref().unwrap()){
   Ok(demand)=>demand,
   Err(error)=>{*failure=Some(error.into());return self.reject(MemberOpenDiagnostic::Replay)}
  };
   let quote=match fold_receiving_quote(cx,demand,1,1,1){
    Ok(Some(quote))=>quote,
    Ok(None)=>{self.last_wait=format!("fold birth quote waits demand={demand:?} {}",context_trace(cx));return PersistedDocumentHydrationStep::Pending(self.progress())},
    Err(error)=>{*failure=Some(error.into());return self.reject(MemberOpenDiagnostic::Replay)}
   };
  let mut scope=None;let mut ran=false;StepLedger::clear_silent_gate();
  let result=cx.with_native_receiving_exact(&mut scope,quote,|native,_|{let turn=semio_os_spr::HistoryFoldJob::admit_original(&mut runner,output,native);ran=turn.result.is_some();Self::capture_original_fold(failure,turn.result.map(|result|result.map(|_|())),turn.receipt_refusal,turn.progress);Ok(())});
  if !(matches!(result,Ok(true))&&ran){self.last_wait=silent_turn_trace(cx,matches!(result,Ok(true)),ran,quote)}
  if !self.settle_original_receiving_scope(cx,scope,result){return self.reject(MemberOpenDiagnostic::Replay)}
  }
  if self.fold_job.is_some(){
   let bytes=std::mem::size_of::<Phase>();let grant=cx.retained_grant();
   if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||cx.fuel_remaining()==0{self.last_wait=format!("fold phase flip waits bytes={bytes} {}",context_trace(cx));return PersistedDocumentHydrationStep::Pending(self.progress())}
   self.phase=Phase::Fold;let receipt=cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()});cx.consume_fuel(1);
   if let Err(error)=receipt{*self.original_context_failure=Some(error.into());return self.reject(MemberOpenDiagnostic::Replay)}
  }
  PersistedDocumentHydrationStep::Pending(self.progress())
 }
 pub(super) fn advance_original_fold(&mut self,cx:&mut StepContext<'_>)->PersistedDocumentHydrationStep<P,M>{
  if self.fold_output.value.is_some(){
   let bytes=std::mem::size_of::<semio_os_spr::history::RetainedHistoryFold>()+std::mem::size_of_val(&self.fold_job)+std::mem::size_of_val(&self.fold_output)+std::mem::size_of_val(&self.fold)+std::mem::size_of_val(&self.normalized_transitions)+std::mem::size_of_val(&self.replay_ids)+std::mem::size_of_val(&self.normalized_conflicts)+std::mem::size_of::<u64>()+std::mem::size_of::<Phase>();
   let current_snapshot = self.head_snapshot.is_some() && self.head_applied.is_none();
   let bytes = bytes + if current_snapshot { size_of::<Option<usize>>() } else { 0 };
   let need=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
   match turn_quote_verdict(cx,need,1,1,1){
    FoldQuoteVerdict::Funded=>{},
    FoldQuoteVerdict::Wait=>{self.last_wait=format!("fold output handoff quote waits need={need:?} {}",context_trace(cx));return PersistedDocumentHydrationStep::Pending(self.progress())},
    FoldQuoteVerdict::Unfundable(axis)=>{*self.original_failure=Some(axis.error().into());return self.reject(MemberOpenDiagnostic::Replay)}
   }
   if !self.fold_job.as_ref().is_some_and(ErasedSnapshotRetirement::terminal_is_empty){return self.reject(MemberOpenDiagnostic::Replay)}
   let(value,transitions,replay,conflicts)=self.fold_output.value.take().unwrap();
   if current_snapshot { self.head_applied = Some(value.applied.len()); }
   self.fold_completed=self.fold_job.as_ref().unwrap().completed();self.fold_job.take();*self.fold=Some(value);*self.normalized_transitions=Some(transitions.into());*self.replay_ids=Some(replay);*self.normalized_conflicts=Some(conflicts);self.phase=Phase::BindGenesis;
   let receipt=cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()});cx.consume_fuel(1);
   if let Err(error)=receipt{*self.original_context_failure=Some(error.into());return self.reject(MemberOpenDiagnostic::Replay)}
   return PersistedDocumentHydrationStep::Pending(self.progress());
  }
  let job=self.fold_job.as_mut().expect("original fold job remains retained");let output=&mut*self.fold_output.value;let protocol=&mut*self.fold_protocol.value;let failure=&mut*self.original_failure;
  let (body,items,grant,work)=match fold_step_quote(cx,job){
   Ok(Some(quote))=>quote,
   Ok(None)=>{self.last_wait=wait_trace(cx,job);return PersistedDocumentHydrationStep::Pending(self.progress())},
   Err(error)=>{*failure=Some(error.into());return self.reject(MemberOpenDiagnostic::Replay)}
  };
  let mut scope=None;let mut ran=false;StepLedger::clear_silent_gate();
  let result=cx.with_native_receiving_exact(&mut scope,(grant,work),|native,_|{
   if job.original_rejection_ready(){let turn=job.take_original_rejection(protocol,native);ran=turn.result.is_some();Self::capture_original_fold(failure,turn.result.map(|result|result.map(|_|())),turn.receipt_refusal,turn.progress);}
   else if job.original_output_ready(){let turn=job.take_original_output(output,native);ran=turn.result.is_some();Self::capture_original_fold(failure,turn.result.map(|result|result.map(|_|())),turn.receipt_refusal,turn.progress);}
   else{let turn=job.step_original(native,body,items);ran=turn.result.is_some();Self::capture_original_fold(failure,turn.result.map(|result|result.map(|_|())),turn.receipt_refusal,turn.progress);}Ok(())
  });
  if matches!(result,Ok(true))&&ran{self.last_wait.clear()}else{self.last_wait=silent_turn_trace(cx,matches!(result,Ok(true)),ran,(grant,work))}
  if !self.settle_original_receiving_scope(cx,scope,result)||self.fold_protocol.value.is_some(){return self.reject(MemberOpenDiagnostic::Replay)}
  PersistedDocumentHydrationStep::Pending(self.progress())
 }
}

impl<P,M> RetainedPersistedDocumentHydration<P,M>
where P:ArtifactPack+semio_os_store_text_io::ArtifactStoreSnapshot+semio_os_spr::StoreState,M:semio_os_spr::StoreMutationFor<P>{
 /// 🧹️ Whether an Envelope-target fold job still needs its actual Source decoder to retire.
 pub fn requires_original_close(&self) -> bool {
    self.target == PersistedDocumentHydrationTarget::Envelope
        && (self.fold_job.is_some() || self.requires_construction_close())
 }
 /// 🏗️ Closes one part of an interrupted mutation construction, keeping a refusal it still holds for the ordinary retirement.
 pub fn close_construction_step(&mut self,cx:&mut StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
  cx.with_original_retirement(|cx|{
   if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(())}
   if self.mutation_admission.failure_untaken()&&self.mutation_refusal.is_none()&&self.mutation_admission.take_failure_into_step(&mut self.mutation_refusal,cx)?{return Ok(())}
   self.mutation_constructing=false;
   self.mutation_admission.close_step(cx)?;
   Ok(())
  })
 }
 /// ♻️ Closes original fold control with its actual decoder before any grant-only data retirement.
 pub fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;
  if self.target!=PersistedDocumentHydrationTarget::Envelope{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original decoder cleanup requires the declared Envelope target").into())}
  if cx.operation()!=self.operation||cx.generation()!=self.generation||!self.original_source.is_some_and(|source|source.matches(cx)){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"hydration cleanup changed its actual original Source").into())}
  if self.original_failure.is_some()||self.original_context_failure.is_some()||!self.fold_protocol.terminal_is_empty()||!self.mutation_domain.terminal_is_empty(){return Ok(false)}
  if self.requires_construction_close(){self.close_construction_step(cx)?;return Ok(false)}
  cx.with_original_retirement(|cx|{
   if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(false)}
   let grant=cx.retained_grant();let available_work=cx.fuel_remaining();
   if let Some(job)=self.fold_job.as_mut(){
    if job.original_rejection_ready(){
     let output=&mut*self.fold_protocol.value;
     let turn=cx.with_native_retirement(|native|Ok(job.take_original_rejection_retiring(output,native,grant,available_work)))?;
     let progress=match &turn.result{Ok(progress)=>*progress,Err(error)=>error.retained_progress()};
     let receipt=cx.consume_retained(progress);cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
     if let Err(original)=turn.result{let mut cause=semio_framework_job::OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::Receiving(original));cause.effects=progress;cause.receipt_refusal=receipt.err();return Err(cause)}
     receipt?;return Ok(false)
    }
    if job.terminal_is_empty(){
     let bytes=std::mem::size_of_val(&self.fold_job);
     if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
     self.fold_job.take();cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;return Ok(false)
    }
    let demand=job.next_original_close_demand(grant.maximum_copy_bytes)?;
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
    let Some((poll,performed))=cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|native|Ok::<_,ValueError>(job.close_original(native,grant.maximum_copy_bytes,effect))))? else{return Ok(false)};
    let turn=match poll?{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),work}};
    let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
    cx.consume_fuel(u64::try_from(performed.max(turn.work)).unwrap_or(u64::MAX));let receipt=cx.consume_retained(progress);
    if let Err(error)=turn.result{let mut cause=semio_framework_job::OriginalTurnFailure::from(error);cause.effects=progress;cause.receipt_refusal=receipt.err();return Err(cause)}
    receipt?;return Ok(false)
   }
   let demand=self.close_demands(grant.maximum_copy_bytes)?;
   semio_framework_job::close_original_effect_step(cx,demand,|effect|{let body=effect.grant().maximum_copy_bytes;self.close_step(body,effect)})?;
   Ok(self.terminal_is_empty_unbounded())
  })
 }
}

#[path = "📖️resolved-history/🦀️.rs"]
mod resolved_history;
pub use resolved_history::OriginalDocumentHistoryFold;
