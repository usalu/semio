//! 🛬️ Source-owned decoder admission and loan return.
use super::{OriginalCallerSourceLoan as SourceLoan,OriginalTurnFailure as Failure,OriginalNativeReceivingOutcome as Outcome,StepContext};
use semio_framework_job_return_budget as stock;
use semio_framework_job_context_ledger::{StepLedger,quota::{unquoted_receiving_grant,unquoted_receiving_work,adaptive_receiving_work,RESERVED_BODY_ITEMS,RESERVED_OUTCOME_BYTES},origin::{OriginalReturnSourceInput as Input,OriginalSourceStockSlot,original_scope_return_finish_demand}};
use semio_framework_job_receiving::{OriginalDecodeState as State,OriginalReceivingOperation as Operation};
use semio_framework_value_retained_clone::{ValueError,RetirementDemand,RetainedCloneGrant as G,RetainedCloneProgress as P};
use semio_framework_value_native_owned::native_decoding::NativeDecodeProgress;
use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl as Recovery;
use semio_framework_job_receiving::OriginalJobWorkRecipient;
use semio_framework_value_call::NativeCallFailure;
type ScopeLoan=stock::OriginalReturnScopeLoan<Input>;

fn receiving_scope_issued(fresh:G,turn:G,held:stock::OriginalReturnEscrowAmounts)->G{
 let with_held=|fresh:usize,held:u64,limit:usize|fresh.saturating_add(usize::try_from(held).unwrap_or(usize::MAX)).min(limit);
 G{
  maximum_capacity_bytes:with_held(fresh.maximum_capacity_bytes,held.capacity_bytes,turn.maximum_capacity_bytes),
  maximum_release_bytes:with_held(fresh.maximum_release_bytes,held.release_bytes,turn.maximum_release_bytes),
  ..fresh
 }
}

fn retain_scope_refusal<T>(outcome:&mut Outcome<T>,refusal:Option<ValueError>){
 if outcome.scope_refusal.is_none(){outcome.scope_refusal=refusal;}
}
fn retain_settlement_refusal<T>(outcome:&mut Outcome<T>,refusal:ValueError){
 outcome.settlement_refusal.get_or_insert(refusal);
}

/// 🧯️ What one receiving admission saw on its way out, kept as plain copies so the exit that returned `Ok(false)` can be named and priced under runtime diagnostics.
#[derive(Default)]
struct ReceivingExit{name:&'static str,quote:Option<(G,u64)>,floor:G,exact:bool,loaned:bool,existing:Option<stock::OriginalReturnEscrowAmounts>,quantum:Option<G>,plan:Option<(G,stock::OriginalReturnEscrowAmounts,bool,bool)>}
impl ReceivingExit{
    fn refuse(&mut self,cx:&StepContext<'_>,name:&'static str)->Result<bool,Failure>{cx.note_silent_gate(name,None);self.name=name;Ok(false)}
    fn trace<E>(&self,result:&Result<bool,E>){
        let exit=match result{Ok(_)=>if self.name.is_empty(){"receiving:unnamed-false"}else{self.name},Err(_)=>"receiving:error"};
        let(quantum,wanted,ready,recovering)=self.plan.map_or((None,None,None,None),|(quantum,wanted,ready,recovering)|(Some(quantum),Some(wanted),Some(ready),Some(recovering)));
        eprintln!("[TRACE] receiving exit={exit} admitted={:?} exact={} quote={:?} quantum={:?} plan_quantum={quantum:?} wanted={wanted:?} ready={ready:?} recovering_pending={recovering:?} owner_loaned={} existing={:?} floor={:?}",result.as_ref().ok(),self.exact,self.quote,self.quantum,self.loaned,self.existing,self.floor);
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🧷️ Whether the attached decoder already holds its receiving scope claim, so a receiving step pays no further first-claim headroom.
impl StepContext<'_>{pub fn original_receiving_scope_held(&self)->bool{self.original_decoder.as_deref().is_some_and(|owner|owner.scope.is_some())}}

impl StepContext<'_>{
 /// 🔢️ Identifies the decoder's current Source scope loan.
 pub fn original_receiving_scope_serial(&self)->Option<u64>{
  self.original_decoder.as_deref()?.scope.as_ref().map(ScopeLoan::serial)
 }
 /// 📤️ Transfers a decoder's retained credit to a paid stable destination.
 pub fn take_original_scope_stock(&mut self,slot:&mut OriginalSourceStockSlot,required_release:usize)->Result<bool,Failure>{
  let owner=self.original_decoder.as_deref().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;
  owner.validate_source(self,false)?;
  if owner.scope_recipient.is_some(){return Err(ValueError::invariant("reserved native retirement stock cannot be transferred").into())}
  if owner.has_pending_receiving()||owner.state.pending_work()!=0{return Ok(false)}
  self.observe_native_scope()?;
  let Some((result,work))=self.with_original_source_effect(self.retained_grant(),|cx,effect|->Result<Option<P>,ValueError>{
   let StepContext{original_decoder,ledger,..}=cx;let StepLedger{return_budget,..}=ledger;
   let Some(scope)=original_decoder.as_deref_mut().and_then(|owner|owner.scope.as_mut())else{return Ok(None)};
   let budget=return_budget.as_mut().ok_or_else(||ValueError::invariant("Source scope budget absent"))?.get_mut();
   let required=u64::try_from(required_release).map_err(|_|ValueError::invariant("Source stock release demand exceeds u64"))?;
   if !budget.scope_requires_retirement(scope)?||budget.scope_remaining(scope)?.release_bytes<required{return Ok(None)}
   let progress=slot.transfer(budget,scope,effect)?;
   if progress.is_some(){original_decoder.as_deref_mut().unwrap().scope.take();}
   Ok(progress)
  })?else{return Ok(false)};
  self.consume_work(work);
  let Some(progress)=result?else{return Ok(false)};
  self.consume_retained(progress)?;
  Ok(true)
 }
 /// 🏠️ Returns a paid stable claim to the vacant decoder of the same Source.
 pub fn return_stock_to_original_scope(&mut self,slot:&mut OriginalSourceStockSlot)->Result<bool,Failure>{
  if !self.original_retirement_active(){return Err(ValueError::invariant("stock return requires original retirement").into())}
  let owner=self.original_decoder.as_deref().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;
  owner.validate_source(self,true)?;
  if owner.has_pending_receiving()||owner.state.pending_work()!=0{return Ok(false)}
  self.observe_native_scope()?;
  if self.original_receiving_scope_held(){return Ok(false)}
  let Some((result,work))=self.with_original_source_effect(self.retained_grant(),|cx,effect|->Result<Option<P>,ValueError>{
   let StepContext{original_decoder,ledger,..}=cx;let StepLedger{return_budget,..}=ledger;
   let owner=original_decoder.as_deref_mut().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;
   let budget=return_budget.as_mut().ok_or_else(||ValueError::invariant("Source scope budget absent"))?.get_mut();
   slot.return_to_scope(budget,&mut owner.scope,effect)
  })?else{return Ok(false)};
  self.consume_work(work);
  let Some(progress)=result?else{return Ok(false)};
  self.consume_retained(progress)?;
  Ok(true)
 }
 /// 🪪️ Observes the reserved native recipient.
 pub fn original_scope_retirement_recipient(&self)->Option<super::OriginalNativeRecipientIdentity>{self.original_decoder.as_deref().and_then(|owner|owner.scope_recipient)}
 /// 🔢️ Identifies only an imported Source scope.
 pub fn original_imported_receiving_scope_serial(&self)->Option<u64>{self.original_decoder.as_deref()?.scope.as_ref().filter(|loan|loan.is_imported()).map(ScopeLoan::serial)}
 /// 🧷️ Reserves the exact native recipient before importing retirement stock.
 pub(crate) fn bind_scope_retirement_recipient(&mut self,recipient:super::OriginalNativeRecipientIdentity)->Result<(),Failure>{
  if !self.original_retirement_active(){return Err(ValueError::invariant("native scope reservation requires original retirement").into())}
  recipient.validate_context(self)?;
  let owner=self.original_decoder.as_deref_mut().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;
  if owner.scope_recipient.is_some()||owner.scope.is_some(){return Err(ValueError::invariant("native retirement scope already reserved").into())}
  owner.scope_recipient=Some(recipient);Ok(())
 }
 /// 🧹️ Clears only the exact reservation after its imported scope is returned.
 pub(crate) fn clear_scope_retirement_recipient(&mut self,recipient:super::OriginalNativeRecipientIdentity)->Result<(),Failure>{
  if !self.original_retirement_active(){return Err(ValueError::invariant("native scope release requires original retirement").into())}
  recipient.validate_context(self)?;
  let owner=self.original_decoder.as_deref_mut().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;
  if owner.scope_recipient!=Some(recipient)||owner.scope.is_some(){return Err(ValueError::invariant("native retirement scope reservation changed").into())}
  owner.scope_recipient=None;Ok(())
 }
 /// 🧾️ Settles an unreserved exact imported loan after its original recipient has retired.
 pub fn refund_original_receiving_scope(&mut self,serial:u64)->Result<bool,Failure>{self.refund_original_receiving_scope_for(serial,None)}
 /// 🔒️ Settles imported stock only for its exact reserved native recipient.
 pub(crate) fn refund_original_receiving_scope_for(&mut self,serial:u64,recipient:Option<super::OriginalNativeRecipientIdentity>)->Result<bool,Failure>{
  if !self.original_retirement_active(){return Err(ValueError::invariant("stock refund requires original retirement").into())}
  let owner=self.original_decoder.as_deref().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;
  owner.validate_source(self,true)?;
  if owner.scope_recipient!=recipient{return Err(ValueError::invariant("stock refund changed its reserved native recipient").into())}
  if let Some(recipient)=recipient{recipient.validate_context(self)?;}
  if !owner.scope.as_ref().is_some_and(|loan|loan.serial()==serial&&loan.is_imported()){
   return Err(ValueError::invariant("refund requires the exact restored Source stock").into());
  }
  if owner.has_pending_receiving()||owner.state.pending_work()!=0{return Ok(false)}
  let demand=original_scope_return_finish_demand();
  if !self.retained_work_can_enter(demand)||!self.charge_retirement_retained_item(demand.copy_bytes,0,0)?{return Ok(false)}
  let mut held=self.original_decoder.as_deref_mut().unwrap().scope.take();
  let result=self.release_original_scope(&mut held);
  self.original_decoder.as_deref_mut().unwrap().scope=held;
  result
 }
}
impl StepContext<'_>{
 /// 🚧️ Refuses a quoted physical need above the whole stock the Source can ever issue again, so an impossible need fails at once instead of waiting on stock that no return can supply; a need only above the stock currently free still waits.
 pub(super) fn refuse_impossible_receiving_need(&self,quote:G)->Result<(),ValueError>{
  let Some(budget)=self.return_budget.as_ref().filter(|budget|budget.get().is_bound()&&budget.get().table().is_some()) else{return Ok(())};
  let(total,_)=budget.get().total_stock()?;
  let over=[("items",quote.maximum_items,total.maximum_items),("copy bytes",quote.maximum_copy_bytes,total.maximum_copy_bytes),("capacity bytes",quote.maximum_capacity_bytes,total.maximum_capacity_bytes),("release bytes",quote.maximum_release_bytes,total.maximum_release_bytes)].into_iter().find(|(_,need,stock)|need>stock);
  match over{Some((axis,need,stock))=>Err(ValueError::new(semio_framework_value_retained_clone::ValueRefusalKind::OwnershipLimit,format!("original receiving need exceeds the Source's total stock: {axis} needed {need} above total {stock}")).with_retained_progress(P::default())),None=>Ok(())}
 }
 /// 📐️ Reads the usable body allowance of this original decoder's active scope without taking another claim.
 pub fn native_receiving_resident_allowance(&self)->Result<Option<(G,u64)>,Failure>{
  let Some(owner)=self.original_decoder.as_deref()else{return Ok(None)};
  let Some(loan)=owner.scope.as_ref()else{return Ok(None)};
  owner.validate_source(self,false)?;
  if owner.has_pending_receiving()||owner.pending_work()!=0{return Ok(None)}
  let budget=self.return_budget.as_ref().ok_or_else(||ValueError::invariant("receiving scope has no Source budget"))?.get();
  let placed=super::OriginalNativeDecodeSource::typed_placement()?;
  let placed_work=super::OriginalNativeDecodeSource::typed_placement_work()?;
  let held=stock::OriginalReturnScopePlan::resident_allowance::<Input>(budget.scope_remaining(loan)?,budget.acknowledges_locally(),placed,placed_work)?;
  let turn=self.native_exact_scope_quantum();
  let grant=G{
   maximum_items:usize::try_from(held.items).unwrap_or(usize::MAX),
   maximum_copy_bytes:usize::try_from(held.copy_bytes).unwrap_or(usize::MAX),
   maximum_capacity_bytes:usize::try_from(held.capacity_bytes).unwrap_or(usize::MAX).min(turn.maximum_capacity_bytes),
   maximum_release_bytes:usize::try_from(held.release_bytes).unwrap_or(usize::MAX).min(turn.maximum_release_bytes),
   maximum_depth:turn.maximum_depth,
  };
  Ok(Some((grant,held.work)))
 }
 pub(super) fn adaptive_native_receiving_work(&self,maximum:u64)->Result<Option<(u64,u64)>,ValueError>{
  let Some(budget)=self.return_budget.as_ref().filter(|budget|budget.get().is_bound()&&budget.get().table().is_some()) else{return Ok(None)};
  let free=budget.get().remaining()?.1;
  let held=match self.original_decoder.as_deref().and_then(|owner|owner.scope.as_ref()){Some(scope)=>Some(budget.get().scope_remaining(scope)?.work),None=>None};
  let offered=adaptive_receiving_work(maximum,self.fuel_remaining,free,held);
  let source_maximum=adaptive_receiving_work(u64::MAX,u64::MAX,free,held);
  Ok(Some((offered,source_maximum)))
 }
}
/// 🏦️ A constructed output that carries the scope credit its consumed payload held.
pub type OriginalCreditedOutput<O>=stock::CreditedOutput<Input,O>;
use stock::OriginalReturnEscrowAmounts as Amounts;
pub struct OriginalJobDecodeOwner{source:std::mem::ManuallyDrop<Option<SourceLoan>>,pub(crate) scope:Option<ScopeLoan>,scope_recipient:Option<super::OriginalNativeRecipientIdentity>,state:State}
impl OriginalJobDecodeOwner{
 pub fn empty()->Self{Self{source:std::mem::ManuallyDrop::new(None),scope:None,scope_recipient:None,state:State::empty()}}
 pub fn work_issuer_birth_copy_bytes()->usize{State::work_issuer_birth_copy_bytes()}
 pub fn source_loan_admitted(&self)->bool{self.source.is_some()}
 /// ⏸️ Reports native custody that still requires the initiating Source dispatch.
 pub fn has_pending_receiving(&self)->bool{self.state.has_pending_receiving()}
 /// ♻️ Returns one retired command's admission to the owned ledger.
 pub(crate) fn release_owned(&mut self,bytes:usize)->Result<(),ValueError>{self.state.release_owned(bytes)}
 pub(crate) fn admission_complete(&self)->bool{self.source.is_some()&&self.state.work_issuer_admitted()}
 pub fn admit_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,Failure>{if self.state.is_closing(){return Err(ValueError::invariant("decoder closing").into())}if self.source.is_none(){cx.original_source_parent()?.admit_loan(&mut self.source,cx)?;return Ok(false)}self.source.as_ref().unwrap().validate_context(cx)?;if self.state.work_issuer_admitted(){return Ok(true)}if cx.should_yield()||cx.is_cancelled(){return Ok(false)}let turn=self.state.admit_work_issuer(cx.retained_grant(),cx.fuel_remaining());let ready=turn.result?;if ready{let progress=P{copied_items:1,copied_bytes:Self::work_issuer_birth_copy_bytes(),..Default::default()};let receipt=cx.consume_retained(progress);cx.consume_work(turn.work);receipt?;}Ok(ready)}
 pub(crate) fn validate_source(&self,cx:&StepContext<'_>,retirement:bool)->Result<(),Failure>{let source=self.source.as_ref().ok_or_else(||ValueError::invariant("decoder Source absent"))?;if retirement{source.validate_retirement_context(cx)}else{source.validate_context(cx)}?;if !self.state.work_issuer_admitted(){return Err(ValueError::invariant("work issuer absent").into())}Ok(())}
 pub(crate) fn retire<T,E:From<ValueError>>(&mut self,grant:G,callback:&mut dyn FnMut(NativeDecodeProgress)->bool,deadline:&mut dyn FnMut()->bool,work:&mut OriginalJobWorkRecipient<'_>,observed:&mut u64,source:Option<semio_framework_value_native_owned::native_decoding::owned::OriginalSourceTurnWitness<'_>>,operation:impl FnOnce(&mut Recovery<'_, '_>)->Result<T,E>)->Result<T,NativeCallFailure<T,E>>{self.state.retire(grant,callback,deadline,work,observed,source,operation)}
 pub fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.state.terminal_is_empty(){return self.state.retirement_demands(body)}Ok(RetirementDemand{copy_bytes:if self.source.is_some(){size_of::<Option<SourceLoan>>()}else{0},depth:usize::from(self.source.is_some()),..Default::default()})}
 /// 🧹️ Returns decoder state before its Source alias.
 pub fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,Failure>{if self.terminal_is_empty(){return Ok(true)}if self.scope_recipient.is_some(){return Err(ValueError::invariant("decoder retains a native retirement reservation").into())}if self.scope.is_some(){let mut held=self.scope.take();let released=cx.release_original_scope(&mut held);self.scope=held;released?;return Ok(false)}if let Some(source)=self.source.as_ref().filter(|source|!source.terminal_is_empty()){source.validate_retirement_context(cx)?;}if !self.state.terminal_is_empty(){let demand=self.state.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;super::close_original_effect_step(cx,demand,|effect|self.state.close_step(effect))?;return Ok(false)}let Some(loan)=self.source.as_mut()else{return Ok(true)};let bytes=size_of::<Option<SourceLoan>>();let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}let parent=cx.original_source_parent()?;if !matches!(loan.close_step(parent,cx)?,super::InteractiveJobCloseStep::Complete{..}){return Ok(false)}cx.consume_retained(P{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.source.take();Ok(true)}
 pub fn terminal_is_empty(&self)->bool{self.state.terminal_is_empty()&&self.source.is_none()&&self.scope.is_none()&&self.scope_recipient.is_none()}
}
impl std::ops::Deref for OriginalJobDecodeOwner{type Target=State;fn deref(&self)->&Self::Target{&self.state}}
impl Drop for OriginalJobDecodeOwner{fn drop(&mut self){semio_framework_trace::assert_terminal_or_failed(self.terminal_is_empty(),"decoder needs Source retirement")}}

impl StepContext<'_>{
 /// 🎯️ A quoted scope names the capacity and release its action needs, so a held scope that cannot fund them tops up or waits instead of serving a grant nobody can run.
 pub(super) fn quote_floor(quote:G)->G{G{maximum_capacity_bytes:quote.maximum_capacity_bytes,maximum_release_bytes:quote.maximum_release_bytes,..G::default()}}
 /// 📐️ Quotes an exact receiving frontier while retaining the standard Source infrastructure share.
 pub fn native_receiving_exact_quote(&self,demand:RetirementDemand,work:u64)->(G,u64){let share=unquoted_receiving_grant(self.retained_grant());(G{maximum_items:share.maximum_items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth},work)}
 /// 🪫️ The capacity and release one indivisible next action needs, which held stock may never shrink a quote below.
 pub(super) fn floor_grant(floor:RetirementDemand)->G{G{maximum_capacity_bytes:floor.capacity_bytes,maximum_release_bytes:floor.release_bytes,..G::default()}}
 /// 🚫️ Whether an indivisible next action exceeds the whole turn quantum, so no scope share could ever fund it.
 pub(super) fn receiving_floor_exceeds_turn(&self,floor:RetirementDemand)->bool{let whole=self.native_scope_quantum();floor.copy_bytes>whole.maximum_copy_bytes||floor.capacity_bytes>whole.maximum_capacity_bytes||floor.release_bytes>whole.maximum_release_bytes}
 /// 📐️ Raises the automatic receiving share to cover an indivisible next action, never past the whole turn quantum; `None` while the share already covers it.
 pub(super) fn covering_receiving_quote(&self,floor:RetirementDemand)->Option<(G,u64)>{
  let whole=self.native_scope_quantum();let share=unquoted_receiving_grant(whole);
  let up=|share:usize,floor:usize,whole:usize|share.max(floor).min(whole);
  let covered=G{maximum_items:share.maximum_items,maximum_copy_bytes:up(share.maximum_copy_bytes,floor.copy_bytes,whole.maximum_copy_bytes),maximum_capacity_bytes:up(share.maximum_capacity_bytes,floor.capacity_bytes,whole.maximum_capacity_bytes),maximum_release_bytes:up(share.maximum_release_bytes,floor.release_bytes,whole.maximum_release_bytes),maximum_depth:share.maximum_depth};
  (covered!=share).then(||(covered,unquoted_receiving_work(self.fuel_remaining)))
 }


 /// 🔪️ Quotes a sliced automatic claim: the half of the turn quantum, never above `slice`, raised to cover the indivisible `floor` (never above the whole turn quantum), with the automatic work.
 pub(super) fn sliced_receiving_quote(&self,floor:RetirementDemand,slice:G)->(G,u64){
  let whole=self.native_scope_quantum();let share=unquoted_receiving_grant(whole);
  let up=|share:usize,cap:usize,floor:usize,whole:usize|share.min(cap).max(floor).min(whole);
  (G{maximum_items:share.maximum_items.min(slice.maximum_items),maximum_copy_bytes:up(share.maximum_copy_bytes,slice.maximum_copy_bytes,floor.copy_bytes,whole.maximum_copy_bytes),maximum_capacity_bytes:up(share.maximum_capacity_bytes,slice.maximum_capacity_bytes,floor.capacity_bytes,whole.maximum_capacity_bytes),maximum_release_bytes:up(share.maximum_release_bytes,slice.maximum_release_bytes,floor.release_bytes,whole.maximum_release_bytes),maximum_depth:share.maximum_depth},unquoted_receiving_work(self.fuel_remaining))
 }

 /// 🏦️ Hands the decoder's retained scope credit to a carrier at the point its payload is consumed and returns its unspent items, copy bytes and work to Source stock at once, so a long-lived output pins only the capacity and release its retirement needs; `Ok(Err(output))` when no retained credit is held.
 pub fn adopt_original_credit<O>(&mut self,output:O)->Result<std::result::Result<OriginalCreditedOutput<O>,O>,Failure>{
  let Self{original_decoder,ledger,..}=self;let StepLedger{return_budget,..}=ledger;let(Some(owner),Some(budget))=(original_decoder.as_deref_mut(),return_budget.as_mut())else{return Ok(Err(output))};
  if owner.scope_recipient.is_some(){return Ok(Err(output))}
  let budget=budget.get_mut();let Some(loan)=owner.scope.as_mut()else{return Ok(Err(output))};if !budget.scope_requires_retirement(loan)?{return Ok(Err(output))}
  let mut credited=stock::CreditedOutput::adopt(output,budget,loan).map_err(|(error,_)|Failure::from(error))?;owner.scope.take();credited.narrow_credit(budget)?;Ok(Ok(credited))
 }
 /// 🧾️ Settles an adopted credit once its output has retired.
 pub fn settle_original_credit<O>(&mut self,credited:&mut OriginalCreditedOutput<O>)->Result<bool,Failure>{let budget=self.return_budget.as_mut().ok_or_else(||ValueError::invariant("Source budget absent"))?.get_mut();Ok(credited.settle_credit(budget)?)}
 /// 🪡️ Returns an adopted credit's unspent items, copies and work to Source stock when its job begins closing, keeping only what retirement still needs.
 pub fn narrow_original_credit<O>(&mut self,credited:&mut OriginalCreditedOutput<O>)->Result<(),Failure>{let budget=self.return_budget.as_mut().ok_or_else(||ValueError::invariant("Source budget absent"))?.get_mut();Ok(credited.narrow_credit(budget)?)}
 /// 🪡️ Returns the idle decoder scope's unspent items, copies and work to Source stock when close begins, keeping only what retirement still needs; a no-op while a receiving call is pending.
 pub fn narrow_original_scope(&mut self)->Result<(),Failure>{
  self.observe_native_scope()?;
  let Some(owner)=self.original_decoder.as_deref()else{return Ok(())};
  if owner.scope.is_none()||owner.state.has_pending_receiving()||owner.state.pending_work()!=0{return Ok(())}
  let narrowed={let Self{original_decoder,ledger,..}=self;let StepLedger{return_budget,..}=ledger;let Some(budget)=return_budget.as_mut()else{return Ok(())};budget.get_mut().narrow_scope(original_decoder.as_deref().and_then(|owner|owner.scope.as_ref()).unwrap())?};
  if narrowed{self.observe_native_scope()?}Ok(())
 }
 /// 🫗️ Frees the idle decoder scope's unspent items once the grant has run out of items, so the Source stock they were held from serves the turn that must close their owner.
 pub fn relieve_original_stock(&mut self)->Result<(),Failure>{if self.retained_grant().maximum_items==0{self.narrow_original_scope()?}Ok(())}
 /// 💱️ Exact receiving quote of one cleanup effect: its item, its physical demand and its maximum work.
 pub fn native_retirement_quote(demand:RetirementDemand,work:u64)->(G,u64){(G{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth},work)}
 /// 🫴️ Stores, at exactly its quote, the full recovery outcome before Source posting.
 pub fn with_native_retirement_receiving(&mut self,out:&mut Option<Outcome>,quote:(G,u64),operation:impl FnOnce(&mut Recovery<'_, '_ >,G,u64)->Result<(),ValueError>)->Result<bool,Failure>{let mut operation=Some(operation);self.original_receiving_outcome(out,Some(quote),Self::quote_floor(quote.0),Operation::Recover(&mut |native,grant,units|operation.take().unwrap()(native,grant,units)))}
 /// 🧳️ Retains typed output through original Source return.
 pub fn with_native_retirement_receiving_value<T>(&mut self,out:&mut Option<Outcome<T>>,quote:(G,u64),operation:impl FnOnce(&mut Recovery<'_, '_>,G,u64)->Result<T,ValueError>)->Result<bool,Failure>{let mut operation=Some(operation);self.original_receiving_outcome(out,Some(quote),Self::quote_floor(quote.0),Operation::RecoverValue(&mut|native,grant,units|operation.take().unwrap()(native,grant,units)))}
 /// ⛽️ Observes completed native work from the decoder attached to this Source.
 pub fn native_receiving_work_units(&self)->u64{self.original_decoder.as_deref().map_or(0,|owner|owner.actual_work())}
  /// ♻️ Returns a resident original receiving frame through its initiating construction and Work recipients.
  pub fn recover_native_receiving(&mut self,demand:RetirementDemand,recover:impl FnOnce(&mut Recovery<'_, '_>)->semio_framework_value_retained_clone::RetainedWorkOutcome<P,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<P,Failure>{
   if self.retirement_should_yield(){return Ok(P::default())}
   let before=self.retained_progress();
   let work_before=self.native_receiving_work_units();
   let units=unquoted_receiving_work(self.fuel_remaining());
   let (grant,units)=Self::native_retirement_quote(demand,units);
   let grant=G{maximum_items:self.retained_grant().maximum_items.min(RESERVED_BODY_ITEMS),..grant};
   let quote=semio_framework_value_control_contract::invocation_extent(grant,units)?;
   let(mut scope,mut turn)=(None,None);
   self.with_native_retirement_receiving(&mut scope,quote,|native,_,_|{turn=Some(recover(native));Ok(())})?;
   let reported=turn.as_ref().map_or_else(P::default,|turn|turn.result.as_ref().map_or_else(|error|error.retained_progress(),|progress|*progress));
   let delta=semio_framework_job_receiving::retained_delta;
   let receipt=if let Some(issued)=self.receiving_issued_grant(){
    let child=self.receiving_child_progress();
    child.checked_add(delta(reported,child)).and_then(|total|self.consume_receiving_retained(issued,total))
   }else{
    self.consume_retained(delta(reported,delta(self.retained_progress(),before)))
   };
   let progress=delta(self.retained_progress(),before);
   let Some(scope)=scope else{receipt?;return Ok(progress)};
   let work=turn.as_ref().map_or(0,|turn|turn.work);
   let native_work=self.native_receiving_work_units().saturating_sub(work_before);
   self.consume_work(work.saturating_sub(u128::from(native_work)));
   let retirement=turn.and_then(|turn|turn.result.err());
   let primary=match retirement{
    None if scope.source_refusal.is_some()||scope.call.is_err()=>Some(super::OriginalTurnPrimary::NativeSource(scope)),
    None=>None,
    Some(retirement)=>{
     let receiving_effects=scope.retained_progress();
     let(mut first,mut context,mut refused)=(None,None,None);
     if let Err(call)=scope.call{first=call.operation;context=call.context;refused=call.receipt_refusal}
     let mut causes=[first,refused,context,scope.source_refusal].into_iter().flatten();
     if let Some(receiving_primary)=causes.next(){
      Some(super::OriginalTurnPrimary::RetirementReceiving(super::OriginalRetirementReceivingPrimary{retirement,receiving_primary,receiving_effects,receiving_receipt_refusal:causes.next(),receiving_context_refusal:causes.next(),receiving_work_refusal:causes.next()}))
     }else{
      Some(super::OriginalTurnPrimary::Retirement(retirement))
     }
    }
   };
   if let Some(primary)=primary{return Err(Failure{effects:progress,primary,receipt_refusal:receipt.err(),context_refusal:None,work_refusal:None})}
   receipt?;
   Ok(progress)
  }
 fn native_scope_quantum(&self)->G{stock::original_return_scope_quantum(self.retained_progress(),self.reserved_return_progress,self.retained,self.retained_policy)}
 fn native_exact_scope_quantum(&self)->G{
  let Some((capacity,release))=self.retained_loan_storage_ceiling else{return self.native_scope_quantum()};
  let grant=G{maximum_capacity_bytes:capacity,maximum_release_bytes:release,..self.retained};
  stock::original_return_scope_quantum(self.retained_progress(),self.reserved_return_progress,grant,self.retained_policy)
 }
 fn observe_native_scope(&mut self)->Result<(),ValueError>{let Some(loan)=self.original_decoder.as_deref_mut().and_then(|owner|owner.scope.take())else{return Ok(())};let mut held=Some(loan);let result=self.observe_scope_loan(&mut held);if let Some(owner)=self.original_decoder.as_deref_mut(){owner.scope=held}result}
 fn observe_scope_loan(&mut self,held:&mut Option<ScopeLoan>)->Result<(),ValueError>{let grant=self.native_scope_quantum();let grant=if grant.maximum_depth==0{self.retained_grant()}else{grant};let StepLedger{return_budget,retained_progress,work_units_spent,fuel_remaining,reserved_return_progress,reserved_return_work,original_physical_recipient,original_work_recipient,reserved_observer,..}=&mut self.ledger;let Some(loan)=held.as_mut()else{return Ok(())};let b=return_budget.as_mut().ok_or_else(||ValueError::invariant("Source scope budget absent"))?.get_mut();let counters=stock::OriginalReturnScopeCounters{physical:&mut**retained_progress,work:work_units_spent,fuel:fuel_remaining,reserved:reserved_return_progress,reserved_work:reserved_return_work,aggregate_physical:original_physical_recipient.as_ref().map(|(p,start)|(&**p,*start)),aggregate_work:original_work_recipient.as_deref(),reserved_observer:reserved_observer.as_mut().map(|(p,w)|(&mut**p,&mut**w)),grant};if b.observe_scope(loan,counters)?{held.take();}Ok(())}
 /// 🏁️ Settles the owner's one persistent escrow row when the owner retires; `true` once it is returned.
 fn release_original_scope(&mut self,held:&mut Option<ScopeLoan>)->Result<bool,Failure>{
  let Some(loan)=held.as_ref()else{return Ok(true)};let budget=self.ledger.return_budget.as_mut().ok_or_else(||ValueError::invariant("Source scope budget absent"))?.get_mut();
  if budget.scope_requires_retirement(loan)?{
   if budget.scope_observation(loan)?.is_some(){self.observe_scope_loan(held)?;return Ok(held.is_none())}
   let done=budget.retire_scope(held.as_mut().ok_or_else(||ValueError::invariant("Source scope loan absent"))?)?;if done{held.take();}return Ok(done)
  }
  if budget.scope_observation(loan)?.is_none(){budget.enter_scope(loan)?;budget.finish_scope(loan,Amounts::default(),true,Default::default(),Default::default(),0,false)?}
  self.observe_scope_loan(held)?;Ok(held.is_none())
 }
 /// ♻️ Recycles one acknowledged tombstone of an earlier owner before a new owner's claim refuses; `true` while a reclaimable slot remains to retry against.
 fn reclaim_original_escrow_slot(&mut self)->Result<bool,Failure>{
  let copy=semio_framework_job_payload::ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES;let grant=self.retained_grant();let funded=self.fuel_remaining()>0&&grant.maximum_items>0&&grant.maximum_depth>0&&grant.maximum_copy_bytes>=copy;let Some(table)=self.return_budget.as_mut().and_then(|b|b.get_mut().table_mut())else{return Ok(false)};
  if !table.has_reclaimable(){return Ok(false)}if !funded||!table.reclaim_one()?{return Ok(true)}
  let posted=self.consume_retained(P{copied_items:1,copied_bytes:copy,..Default::default()});self.consume_fuel(1);posted?;Ok(true)
 }
 /// 🧾️ Pays one scope's control rows out of its own claim right after the claim, as reserved work the Source observes once, so no later body call posts them.
 fn pay_original_scope_control(&mut self,control:P,control_work:u64)->Result<(),ValueError>{
  let loan=self.original_decoder.as_deref().and_then(|owner|owner.scope.as_ref()).ok_or_else(||ValueError::invariant("Source scope loan absent"))?;let budget=self.ledger.return_budget.as_mut().ok_or_else(||ValueError::invariant("Source scope budget absent"))?.get_mut();
  budget.enter_scope(loan)?;budget.finish_scope(loan,Amounts{items:control.copied_items as u64,copy_bytes:control.copied_bytes as u64,capacity_bytes:0,release_bytes:0,work:control_work},false,P::default(),control,control_work,false)?;self.observe_native_scope()
 }
 /// 🏛️ Resident birth service entry: claims the decoder's first receiving scope at quantum one under reserved service work, so the callback's first receiving call claims and charges nothing; false while decoder, table, grant or stock cannot fund it.
 pub fn admit_original_receiving_scope(&mut self)->Result<bool,Failure>{
  let Some(owner)=self.original_decoder.as_deref()else{return Ok(false)};
  if !owner.admission_complete()||owner.scope.is_some()||owner.state.has_pending_receiving()||owner.state.pending_work()!=0||self.return_budget.as_ref().is_none_or(|b|b.get().table().is_none())||self.is_cancelled()||self.deadline_exceeded(){return Ok(false)}
  let local=self.return_budget.as_ref().unwrap().get().acknowledges_locally();
  let whole=self.native_scope_quantum();let share=unquoted_receiving_grant(whole);let quantum=G{maximum_items:share.maximum_items.max(RESERVED_BODY_ITEMS),..share};let quantum_work=unquoted_receiving_work(self.fuel_remaining);
  let Some(plan)=stock::OriginalReturnScopePlan::quote::<Input>(self.retained_grant(),quantum,self.fuel_remaining(),quantum_work,Amounts::default(),false,0,false,false,local,Outcome::<[u8;RESERVED_OUTCOME_BYTES]>::placement(),0,G::default())?else{return Ok(false)};
  if !plan.ready||quantum.maximum_items==0||quantum.maximum_depth==0||quantum_work==0{return Ok(false)}
  let birth=self.original_birth_baseline();let epoch=self.original_source_epoch().unwrap_or(0);
  let admitted={let Self{original_decoder,ledger,..}=self;let StepLedger{return_budget,..}=ledger;return_budget.as_mut().unwrap().get_mut().admit_scope(&mut original_decoder.as_deref_mut().unwrap().scope,plan.wanted,epoch)?};
  let Some((progress,work))=admitted else{self.reclaim_original_escrow_slot()?;self.exclude_original_birth(birth);return Ok(false)};
  let posted=self.consume_retained(progress);self.consume_fuel(work);posted?;self.pay_original_scope_control(plan.control,plan.control_work)?;self.exclude_original_birth(birth);Ok(true)
 }
 pub(super) fn original_receiving_outcome<T>(&mut self,out:&mut Option<Outcome<T>>,quote:Option<(G,u64)>,floor:G,operation:Operation<'_,T>)->Result<bool,Failure>{self.original_receiving_outcome_exact(out,quote,floor,operation,false,None,None)}
 /// 🎯️ With `exact` the quote is the caller's whole indivisible need: a held scope credit serves it only when it covers every axis, and otherwise tops up from fresh stock or waits.
 pub(super) fn original_receiving_outcome_exact<T>(&mut self,out:&mut Option<Outcome<T>>,quote:Option<(G,u64)>,floor:G,operation:Operation<'_,T>,exact:bool,interruption:Option<&super::NativeReadinessWitness>,work_refusal:Option<&mut Option<u64>>)->Result<bool,Failure>{
  let mut exit=ReceivingExit{quote,floor,exact,..Default::default()};
  let result=self.original_receiving_outcome_body(out,quote,floor,operation,exact,interruption,work_refusal,&mut exit);
  if super::runtime_diagnostics_enabled(){exit.trace(&result)}
  result
 }
 fn original_receiving_outcome_body<T>(&mut self,out:&mut Option<Outcome<T>>,quote:Option<(G,u64)>,floor:G,operation:Operation<'_,T>,exact:bool,interruption:Option<&super::NativeReadinessWitness>,work_refusal:Option<&mut Option<u64>>,exit:&mut ReceivingExit)->Result<bool,Failure>{
  let retirement=operation.is_retirement();let typed=operation.is_typed();let placement=if typed{Outcome::<T>::typed_placement()?}else{Outcome::<T>::placement()};let placement_work=if typed{Outcome::<T>::typed_placement_work()?}else{0};if out.is_some(){return Err(ValueError::invariant("receiving destination occupied").into())}self.original_decoder.as_deref().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;if !retirement&&!self.original_decoder.as_deref().is_some_and(|owner|owner.admission_complete()){let owner=self.original_decoder.take().ok_or_else(||ValueError::invariant("receiving decoder absent"))?;let admitted=owner.admit_step(self);self.original_decoder=Some(owner);admitted?;return exit.refuse(self,"receiving:decoder-admission")}self.original_decoder.as_deref().unwrap().validate_source(self,retirement)?;
  if self.return_budget.as_ref().is_none_or(|b|b.get().table().is_none()){self.admit_original_return_table()?;return exit.refuse(self,"receiving:return-table-admission")}
  self.observe_native_scope()?;
  if !retirement&&self.is_cancelled(){return exit.refuse(self,"receiving:cancelled")}
  if (!retirement&&self.deadline_exceeded())||(retirement&&!self.original_retirement&&self.deadline_exceeded()){return exit.refuse(self,"receiving:deadline")}
  if retirement&&self.loan_deadline_us.is_some_and(|held|self.now_us().is_none_or(|now|now>=held)){return exit.refuse(self,"receiving:loan-deadline")}
  let local=self.return_budget.as_ref().unwrap().get().acknowledges_locally();let owner=self.original_decoder.as_deref().unwrap();let owner_loaned=owner.scope.is_some();let existing=match owner.scope.as_ref(){Some(loan)=>self.return_budget.as_ref().unwrap().get().scope_remaining(loan)?,None=>Amounts::default()};let whole=self.native_scope_quantum();exit.loaned=owner_loaned;exit.existing=Some(existing);
  let scoped_exact=exact&&quote.is_some()&&matches!(&operation,Operation::ReceiveScoped{scope_funded:true,..});
  let (quantum, quantum_work) = match quote {
      Some((grant, work)) if scoped_exact => (grant,work),
      Some((grant, work)) => (G { maximum_depth: if whole.maximum_depth==0 { grant.maximum_depth } else { grant.maximum_depth.min(whole.maximum_depth) }, ..grant }, work),
      None => (unquoted_receiving_grant(whole), unquoted_receiving_work(self.fuel_remaining)),
  };
  exit.quantum=Some(quantum);
  let fresh=self.retained_grant();
  let issued=if scoped_exact{receiving_scope_issued(fresh,self.native_exact_scope_quantum(),existing)}else{fresh};
  if exact&&quote.is_some(){
   let (ceiling,_)=self.original_turn_ceiling();
   let ceiling=if ceiling.maximum_depth==0{fresh}else{ceiling};
   let over=|limit:G|[("items",quantum.maximum_items,limit.maximum_items),("copy bytes",quantum.maximum_copy_bytes,limit.maximum_copy_bytes),("capacity bytes",quantum.maximum_capacity_bytes,limit.maximum_capacity_bytes),("release bytes",quantum.maximum_release_bytes,limit.maximum_release_bytes),("depth",if scoped_exact{quantum.maximum_depth}else{0},limit.maximum_depth)].into_iter().find(|(_,quoted,issued)|quoted>issued);
   if let Some((axis,quoted,issued))=over(ceiling){
    return Err(ValueError::new(semio_framework_value_retained_clone::ValueRefusalKind::OwnershipLimit,format!("original exact quote exceeds what the turn ceiling can issue: {axis} quoted {quoted} above ceiling {issued}")).with_retained_progress(P::default()).into())
   }
   if over(issued).is_some(){return exit.refuse(self,"receiving:quote-over-remaining-grant")}
  }
  let uses_held_stock=scoped_exact&&(quantum.maximum_capacity_bytes>fresh.maximum_capacity_bytes||quantum.maximum_release_bytes>fresh.maximum_release_bytes);
  let pending_work=owner.state.pending_work();
  let pending_actions=owner.state.has_pending_receiving();
  let planned=if work_refusal.is_some(){
   stock::OriginalReturnScopePlan::quote_work_exact::<Input>(fresh,quantum,self.fuel_remaining(),quantum_work,existing,owner_loaned,pending_work,pending_actions,retirement,local,placement,placement_work,floor)
  }else if uses_held_stock{
   stock::OriginalReturnScopePlan::quote_exact_with_issued::<Input>(fresh,issued,quantum,self.fuel_remaining(),quantum_work,existing,owner_loaned,pending_work,pending_actions,retirement,local,placement,placement_work,floor)
  }else{
   stock::OriginalReturnScopePlan::quote_with::<Input>(fresh,quantum,self.fuel_remaining(),quantum_work,existing,owner_loaned,pending_work,pending_actions,retirement,local,placement,placement_work,floor,exact&&quote.is_some())
  };
  let Some(mut plan)=planned?else{return exit.refuse(self,"receiving:no-plan")};
  exit.plan=Some((plan.quantum,plan.wanted,plan.ready,plan.recovering_pending));
  let reserved_receipt=typed||plan.recovering_pending;
  if !plan.recovering_pending&&plan.ready&&quote.is_some(){let limit=if uses_held_stock{issued}else{self.native_scope_quantum()};let limit=if limit.maximum_depth==0{self.retained_grant()}else{limit};if plan.quantum.restricted_by(limit)!=plan.quantum{return exit.refuse(self,"receiving:quantum-restricted-by-limit")}if plan.quantum_work>self.fuel_remaining{return exit.refuse(self,"receiving:quantum-over-fuel")}}
  if retirement&&plan.ready&&!reserved_receipt{self.ledger.receiving.open(self.retained_grant())?}
  let claiming=!owner_loaned;let epoch=self.original_source_epoch().unwrap_or(0);let mut admitted={let Self{original_decoder,ledger,..}=self;let StepLedger{return_budget,..}=ledger;return_budget.as_mut().unwrap().get_mut().admit_scope(&mut original_decoder.as_deref_mut().unwrap().scope,plan.wanted,epoch)?};let mut reclaimed=false;if admitted.is_none()&&self.reclaim_original_escrow_slot()?{reclaimed=true;admitted={let Self{original_decoder,ledger,..}=self;let StepLedger{return_budget,..}=ledger;return_budget.as_mut().unwrap().get_mut().admit_scope(&mut original_decoder.as_deref_mut().unwrap().scope,plan.wanted,epoch)?}}let Some((progress,work))=admitted else{if reclaimed{return exit.refuse(self,"receiving:escrow-reclaimed")}
   if !local&&self.original_return_budget().and_then(|budget|budget.get().table()).is_some_and(|table|table.awaits_handback()){
    return exit.refuse(self,"receiving:escrow-awaiting-handback")
   }
   return Err(ValueError::literal(semio_framework_value_retained_clone::ValueRefusalKind::OwnershipLimit,"original return escrow table has no free slot for a new receiving scope").into())};let posted=self.consume_retained(progress);self.consume_fuel(work);posted?;if claiming{self.pay_original_scope_control(plan.control,plan.control_work)?}if !plan.ready{return exit.refuse(self,"receiving:plan-not-ready")}
  if !plan.recovering_pending {
   let limit=if uses_held_stock{receiving_scope_issued(self.retained_grant(),self.native_exact_scope_quantum(),self.return_budget.as_ref().unwrap().get().scope_remaining(self.original_decoder.as_deref().unwrap().scope.as_ref().unwrap())?)}else{self.native_scope_quantum()};
   let limit=if limit.maximum_depth==0{self.retained_grant()}else{limit};let grant = plan.quantum.restricted_by(limit);
   let work = plan.quantum_work.min(self.fuel_remaining);
   if grant.maximum_items == 0 || grant.maximum_depth == 0 {
    return exit.refuse(self,"receiving:turn-limit-empty");
   }
   if work == 0 {
    return exit.refuse(self,"receiving:turn-work-zero");
   }
   if quote.is_some() && grant != plan.quantum {
    return exit.refuse(self,"receiving:quantum-clipped-by-turn-limit");
   }
   if quote.is_some() && work != plan.quantum_work {
    return exit.refuse(self,"receiving:quantum-work-clipped-by-fuel");
   }
   plan.quantum = grant;
   plan.quantum_work = work;
  }
  if uses_held_stock{self.ledger.receiving.open(plan.quantum)?;}
  let before=self.retained_progress();let mut refused_work=None;let result={let Self{original_decoder,ledger,..}=self;let StepLedger{return_budget,retained_progress,receiving,deadline_us,now_us,original_retirement,cancel,source_turn,clock,..}=ledger;let mut stride=clock.get().nested();let source=source_turn.as_ref().map(|turn|turn.token().witness());
   let mut ready=||{
    if retirement{return *original_retirement||stride.before_deadline(*now_us,*deadline_us)}
    if cancel.is_cancelled_now(){
     if let Some(witness)=interruption{witness.record(super::NativeReadinessInterruption::Cancelled)}
     return false
    }
    if stride.before_deadline(*now_us,*deadline_us){return true}
    if let Some(witness)=interruption{witness.record(super::NativeReadinessInterruption::Deadline)}
    false
   };
   let owner=original_decoder.as_deref_mut().unwrap();
   let mut reserved_spent=P::default();
   let receiving_spent=if reserved_receipt{&mut reserved_spent}else{receiving.spent_mut()};
   owner.state.run_scoped_on_caller(return_budget.as_mut().unwrap().get_mut(),owner.scope.as_ref().unwrap(),out,&plan,before,&mut**retained_progress,receiving_spent,&mut ready,source,&mut refused_work,operation)
  };if let Some(slot)=work_refusal{*slot=refused_work;}if out.is_none(){result?;return exit.refuse(self,"receiving:scope-body-no-outcome")}
  let outcome=out.as_mut().unwrap();
  let refusal=match result{Err(error)=>Some(error),Ok(())=>self.observe_native_scope().err()};
  retain_scope_refusal(outcome,refusal);
  if plan.recovering_pending{if let Err(error)=self.settle_receiving_scope(){retain_settlement_refusal(outcome,error);}}
  exit.name="receiving:ran";Ok(true)
 }
}
