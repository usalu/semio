//! 📒️ Plain fuel, clock, retained grant, work and return budget accounting of one original caller turn, below the Source and decoder custody that borrows it.
use semio_framework_job_receiving::{retained_delta,retained_remaining,retained_min};
use semio_framework_value_retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value_control_contract::{OriginalSourceTurn,OriginalSourceTurnIdentity,OriginalSourceTurnWitness};
use semio_framework_job_clock::{ClockStride,JobSequenceExhausted,StepBudget};
use semio_framework_job_payload::{JobPayloadAuthority,JobPayloadOperationLedger,OriginalPayloadSourceIdentity};
use semio_framework_job_replacement::ReplacementIdentity;
use semio_framework_trace::{Generation,OperationId,TraceEvent};
use semio_framework_async::CancelToken;
use semio_framework_job_work_grant as retained_work;
use std::sync::Arc;
#[path="🩺️silent-gate/🦀️.rs"]
mod silent_gate;
pub use silent_gate::{LawHygiene,register_law_reset,SILENT_GATE_RING_CAPACITY,SILENT_GATE_OWNER_CHAIN_CHARACTERS};
#[path="../../📬️outcome/⏸️continuation/🎟️source/🎟️origin/🦀️.rs"]
pub mod origin;
#[path="🧮️quota/🦀️.rs"]
pub mod quota;
use origin::OriginalReturnBudgetReference;

pub enum SourceTurnReference<'a>{Owned(OriginalSourceTurn),Borrowed(&'a OriginalSourceTurn)}
impl SourceTurnReference<'_>{pub fn token(&self)->&OriginalSourceTurn{match self{Self::Owned(turn)=>turn,Self::Borrowed(turn)=>turn}}}
pub enum JobPayloadLedgerReference<'a>{Owned(Arc<JobPayloadOperationLedger>),Borrowed(&'a JobPayloadAuthority)}
impl std::ops::Deref for JobPayloadLedgerReference<'_>{type Target=Arc<JobPayloadOperationLedger>;fn deref(&self)->&Self::Target{match self{Self::Owned(original)=>original,Self::Borrowed(authority)=>authority.original().expect("original context outlived its payload authority")}}}
pub enum StepCancelReference<'a>{Owned(CancelToken),Borrowed(&'a CancelToken),Observed(&'a CancelToken)}
impl std::ops::Deref for StepCancelReference<'_>{type Target=CancelToken;fn deref(&self)->&Self::Target{match self{Self::Owned(original)=>original,Self::Borrowed(original)|Self::Observed(original)=>original}}}

/// 📒️ The plain accounting state of one original caller turn: its identity, fuel, clock, retained grant and posted spend, cancellation, payload ledger, Source turn and return budget.
pub struct StepLedger<'a> {
    pub receiving:semio_framework_job_receiving::OriginalReceivingScope,
    pub retained:RetainedCloneGrant,
    pub retained_progress:&'a mut RetainedCloneProgress,
    pub operation: OperationId,
    pub generation: Generation,
    pub fuel_remaining: u64,
    pub semantic_step_limit: Option<u64>,
    pub work_units_spent:u128,
    pub deadline_us: u64,
    pub now_us: fn() -> Option<u64>,
    pub clock: std::cell::Cell<ClockStride>,
    pub blocked: std::cell::Cell<bool>,
    pub cancel: StepCancelReference<'a>,
    pub stage: &'static str,
    pub preview_sequence: &'a mut u64,
    pub payload_ledger: JobPayloadLedgerReference<'a>,
    pub source_turn:Option<SourceTurnReference<'a>>,
    pub return_budget:Option<OriginalReturnBudgetReference<'a>>,
    pub reserved_return_progress:RetainedCloneProgress,
    pub reserved_return_work:u64,
    pub birth_work:u128,
    pub reserved_observer:Option<(&'a mut RetainedCloneProgress,&'a mut u128)>,
    pub source_epoch: Option<u64>,
    pub original_retirement: bool,
    pub loan_deadline_us: Option<u64>,
    pub original_clock_binding: Option<u64>,
    pub original_total_fuel: u64,
    pub issued_ceiling:(RetainedCloneGrant,u64),
    pub issued_start:RetainedCloneProgress,
    pub original_total_work_start: u128,
    pub original_absolute_deadline: u64,
    pub original_total_retained: RetainedCloneGrant,
    pub original_total_retained_start:RetainedCloneProgress,
    pub original_total_retained_bound:bool,
    pub retained_policy:Option<(RetainedCloneGrant,RetainedCloneProgress)>,
    pub original_physical_recipient:Option<(&'a mut RetainedCloneProgress,RetainedCloneProgress)>,
    pub original_work_recipient:Option<&'a mut u128>,
    pub replacement_current:Option<ReplacementIdentity>,
    pub payload_page_granted: bool,
}

/// 🛟️ The floor a later phase of a turn needs held for it: retained items and release bytes. A release floor matters because one indivisible backing retires whole in a single step, so an earlier phase that retires one large backing can leave a later phase a turn with items but no release to retire its own.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TurnFloor{pub items:usize,pub release_bytes:usize}
/// 🛟️ The hold [`StepLedger::reserve_turn_floor`] placed: the retained items and release bytes it held, the policy it replaced and whether it owns one payload page grant of the turn.
#[derive(Clone,Copy)]
pub struct TurnReserve{previous:Option<(RetainedCloneGrant,RetainedCloneProgress)>,held:usize,held_release:usize,page:bool}
impl TurnReserve{pub fn held(&self)->usize{self.held}pub fn held_release(&self)->usize{self.held_release}pub fn holds_page(&self)->bool{self.page}}
/// 🛟️ How many of `available` retained items a turn can hold back for `reserve` while the phases in between keep at least one item: they are never starved, and the floor is only as large as the turn can pay.
pub fn retained_items_held_back(available:usize,reserve:usize)->usize{reserve.min(available.saturating_sub(1))}
/// 🛟️ How many of `available` release bytes a turn can hold back for `reserve`: at most half, so the phases in between keep a share they can retire a backing of that size with, and the two phases split a short turn evenly.
pub fn release_bytes_held_back(available:usize,reserve:usize)->usize{reserve.min(available/2)}
pub type OriginalBirthBaseline=(u128,RetainedCloneProgress,u64,RetainedCloneProgress);


/// 🔗️ The clock, payload page and stage a parked wallet carries between contexts; only the context can read or install them.
#[derive(Clone,Copy)]
pub struct ParkedState{clock:ClockStride,payload_page_granted:bool,stage:&'static str}
impl ParkedState{
    /// 🕰️ Returns the clock observation the wallet parked with.
    pub fn clock(&self)->ClockStride{self.clock}
}
impl StepLedger<'_>{
    /// 🔗️ Snapshots the state a parked wallet would carry.
    pub fn park_state(&self)->ParkedState{ParkedState{clock:self.clock.get(),payload_page_granted:self.payload_page_granted,stage:self.stage}}
    /// 🔗️ Parks this turn: hands out its preview sequence and state, then leaves it no fuel and only the grant its posted spend already holds.
    pub fn park_take(&mut self,posted:RetainedCloneProgress)->(u64,ParkedState){let state=self.park_state();let sequence=std::mem::take(self.preview_sequence);self.fuel_remaining=0;self.retained=RetainedCloneGrant{maximum_items:posted.copied_items,maximum_copy_bytes:posted.copied_bytes,maximum_capacity_bytes:posted.retained_capacity_bytes,maximum_release_bytes:posted.released_bytes,maximum_depth:0};(sequence,state)}
    /// 🔗️ Installs a parked wallet's own state into the context it issues.
    pub fn park_restore(&mut self,state:ParkedState){self.clock.set(state.clock);self.payload_page_granted=state.payload_page_granted;self.stage=state.stage}
    /// 🔗️ Returns a parked wallet's preview sequence, and its clock observation when it is later than this context's.
    pub fn park_return(&mut self,sequence:u64,clock:Option<ClockStride>){*self.preview_sequence=(*self.preview_sequence).max(sequence);if let Some(clock)=clock{self.clock.set(clock)}}
}

impl<'a> StepLedger<'a> {
    /// 🧱️ Opens the ledger of one turn under its issued budget, cancellation and payload ledger.
    pub fn assemble(operation: OperationId, generation: Generation, budget: StepBudget, clock: ClockStride, cancel: StepCancelReference<'a>, payload_ledger: JobPayloadLedgerReference<'a>, now_us: fn() -> Option<u64>, preview_sequence: &'a mut u64, retained_progress:&'a mut RetainedCloneProgress) -> Self {
        assert!(retained_progress.fits(budget.retained),"original job recipient exceeds its incoming retained grant");
        let turn_retained_start=*retained_progress;
        Self { receiving:Default::default(),retained:budget.retained, retained_progress, operation, generation, fuel_remaining: budget.fuel,original_total_fuel:budget.fuel,issued_ceiling:(budget.retained,budget.fuel),issued_start:RetainedCloneProgress::default(),original_total_work_start:0,original_absolute_deadline:budget.deadline_us,original_total_retained:budget.retained,
            work_units_spent:0, semantic_step_limit:None, loan_deadline_us:None, deadline_us: budget.deadline_us, now_us, clock: std::cell::Cell::new(clock), blocked: std::cell::Cell::new(false), cancel, stage: "initial", preview_sequence, payload_ledger, source_turn:None,return_budget:None,reserved_return_progress:Default::default(),reserved_return_work:0,birth_work:0,reserved_observer:None,source_epoch:None,original_retirement:false,original_clock_binding:None,original_work_recipient:None,original_total_retained_start:turn_retained_start,original_total_retained_bound:false,retained_policy:None,original_physical_recipient:None,replacement_current:None, payload_page_granted: false }
    }
    #[doc(hidden)]
    pub fn return_budget_ref(&self)->Option<&OriginalReturnBudgetReference<'a>>{self.return_budget.as_ref()}
    /// 🎟️ Mutably borrows the Source return budget this context holds, if any.
    #[doc(hidden)]
    pub fn return_budget_mut(&mut self)->Option<&mut OriginalReturnBudgetReference<'a>>{self.return_budget.as_mut()}
    /// 🛫️ Loans and commits this original Job caller’s work to the supplied encoder without replacing its physical owner.
    pub fn with_native_encoder_work<T,E:From<ValueError>>(&mut self,native:&mut semio_framework_value::NativeEncodeControl<'_>,operation:impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>)->Result<T,E>)->Result<T,E>{
        let fuel=self.fuel_remaining;let deadline=self.deadline_us;let now=self.now_us;let cancel=&self.cancel;let mut stride=self.clock.get().nested();let mut ready=move||!cancel.is_cancelled_now()&&stride.before_deadline(now,deadline);
        let before=native.actual_work();
        let mut authority=semio_framework_value_control_contract::OriginalWorkAuthority::new(semio_framework_job_receiving::OriginalJobWorkDriver);
        let result=authority.with_loan(&mut semio_framework_job_receiving::OriginalJobWorkRecipient::new(&fuel,&mut ready),|work_loan|native.with_work_recipient(work_loan,operation)).map_err(E::from)?;
        let performed=native.actual_work().saturating_sub(before);self.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result
    }
    /// 🛫️ Snapshots fuel, deadline, clock and cancellation so a later encoder hop without the context still commits under its original Work loan.
    pub fn native_encoder_work(&self)->NativeEncoderWork{NativeEncoderWork{fuel:self.fuel_remaining,deadline:self.deadline_us,now:self.now_us,stride:self.clock.get().recalibrating(),cancel:self.cancel_token(),performed:0}}
    /// 🎟️ Preserves the original caller depth and independently unspent physical credits.
    /// 🆕️ True while this context has consumed no retained currency since its turn began, so the remaining grant IS the whole grant of the turn.
    /// ⛽️ True while this context has spent no fuel since its turn began, so the remaining fuel IS the whole fuel of the turn.
    /// 🏔️ The retained grant and fuel this turn was issued before any loan narrowed it; a quote above it can never be funded.
    pub fn original_turn_ceiling(&self)->(RetainedCloneGrant,u64){self.issued_ceiling}
    pub fn fuel_turn_untouched(&self)->bool{self.work_units_spent.saturating_sub(u128::from(self.reserved_return_work))<=self.original_total_work_start}
    pub fn retained_turn_untouched(&self)->bool{retained_delta(*self.retained_progress,self.reserved_return_progress)==self.original_total_retained_start}
    /// 🧮️ Returns the spendable grant after applying the turn policy and live Source holds.
    pub fn retained_grant(&self)->RetainedCloneGrant{
        let current=retained_delta(*self.retained_progress,self.reserved_return_progress);
        self.retained_grant_at(current,self.visible_source_remaining().map(|(grant, _)|grant))
    }
    /// 🔬️ Names which layer holds each grant axis at zero: this turn's issuance, its policy slice, the Source total, the Source stock after holds, and the posted spend.
    pub fn retained_axes_text(&self)->String{
        let current=retained_delta(*self.retained_progress,self.reserved_return_progress);
        let axes=|grant:RetainedCloneGrant|format!("{}/{}/{}/{}",grant.maximum_items,grant.maximum_copy_bytes,grant.maximum_capacity_bytes,grant.maximum_release_bytes);
        let issued=retained_remaining(self.retained,current);
        let policy=self.retained_policy.map_or_else(||"none".to_string(),|(policy,start)|axes(retained_remaining(policy,retained_delta(current,start))));
        let source_total=axes(retained_remaining(self.original_total_retained,retained_delta(current,self.original_total_retained_start)));
        let source_stock=self.visible_source_remaining().map_or_else(||"none".to_string(),|(grant,_)|axes(grant));
        let holds=self.return_budget.as_ref().map_or_else(||"none".to_string(),|budget|budget.get().hold_text());
        format!("items/copy/capacity/release issued={} policy={policy} source_total={source_total} source_stock={source_stock} posted_items={} reserved_items={} holds=[{holds}] (held=items/copy/capacity/release)",axes(issued),current.copied_items,self.reserved_return_progress.copied_items)
    }
    #[doc(hidden)]
    pub fn retained_grant_at(&self,current:RetainedCloneProgress,source:Option<RetainedCloneGrant>)->RetainedCloneGrant{
        retained_min(self.retained_turn_remaining(current),self.source_total_remaining(current,source))
    }
    #[doc(hidden)]
    pub fn retained_turn_remaining(&self,current:RetainedCloneProgress)->RetainedCloneGrant{
        let remaining=retained_remaining(self.retained,current);
        self.retained_policy.map_or(remaining,|(policy,start)|retained_min(remaining,retained_remaining(policy,retained_delta(current,start))))
    }
    /// 🎯️ Absolute completed-unit ceiling for a tool's current single step.
    pub fn semantic_step_limit(&self) -> Option<u64> { self.semantic_step_limit }
    #[track_caller]
    pub fn consume_retained(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{
        #[cfg(debug_assertions)]
        {
            let site=std::panic::Location::caller();
            RETAINED_BYTE_SITES.with(|sites|{let mut sites=sites.borrow_mut();let total=sites.entry((site.file(),site.line())).or_insert(0u64);*total=total.saturating_add(progress.copied_bytes as u64);});
        }
        let admitted=self.retained_recipient_is_admitted()&&progress.fits(self.retained_grant());
        self.post_retained(progress,admitted)
    }
    /// ⚖️ Settles a retirement step's declared release against the births this thread recorded; the settled bytes leave this receipt and its Source ledger and return for the step's own receipt.
    pub fn settle_original_birth(&mut self,declared:usize,before:RetainedCloneProgress)->Result<usize,ValueError>{
        let settled=semio_framework_value::birth_ledger::settle_original_birth(declared);
        let refund=settled.min(self.retained_progress.released_bytes.saturating_sub(before.released_bytes));
        if refund!=0{
            self.retained_progress.released_bytes-=refund;
            if let Some(budget)=self.return_budget.as_mut(){budget.get_mut().refund_released(refund)?;}
        }
        Ok(settled)
    }
    /// 💳️ Admits and posts one retained item and one unit of work using the live Source grant and the ordinary deadline.
    ///
    /// An item is one actual retained copy, allocation or release event; its bytes are the bytes really moved, born or freed. Instruction progress is [`Self::charge_work_unit`].
    pub fn charge_retained_item(&mut self,copy:usize,capacity:usize,release:usize)->Result<bool,ValueError>{
        self.charge_item(copy,capacity,release,false)
    }
    /// 📏️ Posts `units` of work under the live Source fuel and the ordinary deadline without any retained effect: guest-internal moves cost work proportional to the bytes moved, never the copy ledger.
    pub fn charge_work_units(&mut self,units:u64)->bool{
        if units==0{return true}
        if self.fuel_remaining()<units||self.deadline_exceeded(){return false}
        self.consume_fuel(units);
        true
    }
    /// ⚙️ Admits and posts one unit of work under the live Source fuel and the ordinary deadline without posting any retained item, copy, capacity or release.
    ///
    /// Scalar instruction progress mutates storage that is already born, so it consumes work (the yield and deadline cadence) and never the retained ledger.
    pub fn charge_work_unit(&mut self)->bool{
        if self.fuel_remaining()==0||self.deadline_exceeded(){return false}
        self.consume_fuel(1);
        true
    }
    /// ♻️ Admits and posts one retained item and one unit of work, honoring an active original retirement loan.
    pub fn charge_retirement_retained_item(&mut self,copy:usize,capacity:usize,release:usize)->Result<bool,ValueError>{
        self.charge_item(copy,capacity,release,self.original_retirement)
    }
    #[doc(hidden)]
    pub fn charge_item(&mut self,copy:usize,capacity:usize,release:usize,bypass_deadline:bool)->Result<bool,ValueError>{
        let current=retained_delta(*self.retained_progress,self.reserved_return_progress);
        let source=self.visible_source_remaining();
        let grant=self.retained_grant_at(current,source.map(|(grant, _)|grant));
        let fuel=source.map_or(self.fuel_remaining,|(_, fuel)|self.fuel_remaining.min(fuel));
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release};
        if fuel==0||(!bypass_deadline&&self.deadline_exceeded())||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}
        self.post_retained(progress,current.fits(self.retained))?;
        self.consume_fuel(1);
        Ok(true)
    }
    #[doc(hidden)]
    pub fn post_retained(&mut self,progress:RetainedCloneProgress,admitted:bool)->Result<(),ValueError>{
        *self.retained_progress=self.retained_progress.checked_add(progress).map_err(|error|error.with_retained_progress(progress))?;
        let source=self.record_original_source_retained(progress);
        if !admitted{return Err(ValueError::invariant("job child receipt exceeds original remaining retained grant").with_retained_progress(progress));}
        source
    }
    #[doc(hidden)]
    pub fn record_original_source_retained(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{if let Some(budget)=self.return_budget.as_mut(){budget.get_mut().record_retained(progress)?;}Ok(())}
    pub fn retained_progress(&self)->RetainedCloneProgress{*self.retained_progress}
    /// 🧮️ Measures the fresh retained effects posted since the given receipt and reserved-return observations.
    pub fn fresh_retained_progress_since(&self, before: RetainedCloneProgress, reserved_before: RetainedCloneProgress) -> Result<RetainedCloneProgress, ValueError> {
        let subtract = semio_framework_job_return_budget::source_fresh_progress;
        subtract(self.retained_progress(), before)
            .zip(subtract(self.reserved_return_progress(), reserved_before))
            .and_then(|(total, reserved)| subtract(total, reserved))
            .ok_or_else(|| ValueError::invariant("fresh retained progress must preserve the observed reserved return span"))
    }
    pub fn retained_work_can_enter(&self,demand:RetirementDemand)->bool{retained_work::RetainedWorkBudget::new(self.retained_grant()).can_enter(demand)}
    /// 🚧️ Admits one work step against this turn's grant: `Ok(false)` retries on a fresh turn; a demand no untouched turn fits is refused typed, never idled.
    /// 🧾️ Returns the grant issued for the open original receiving scope.
    pub fn receiving_issued_grant(&self)->Option<RetainedCloneGrant>{self.receiving.issued()}
    /// 📥️ Returns physical spend already accepted inside the open receiving scope.
    pub fn receiving_child_progress(&self)->RetainedCloneProgress{self.receiving.spent()}
    /// 📩️ Closes a receiving scope whose semantic receipt equals its accepted physical spend.
    pub fn settle_receiving_scope(&mut self)->Result<(),ValueError>{match self.receiving.issued(){Some(issued)=>{let spent=self.receiving.spent();self.consume_receiving_retained(issued,spent)}None=>Ok(())}}
    /// 🧾 Debits the enclosing semantic receipt after its original construction child accepted physical spend.
    pub fn consume_receiving_retained(&mut self,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(),ValueError>{let delta=self.receiving.settle(grant,progress)?;self.consume_retained(delta)}
    /// 🎟 Captures the replacement identity installed for this turn.
    pub fn replacement_capture(&self)->Option<ReplacementIdentity>{self.replacement_current}
    /// 🕰️ Reports whether a stored replacement identity is stale against the current one.
    pub fn replacement_is_stale(&self,stored:Option<ReplacementIdentity>)->bool{ReplacementIdentity::is_stale(stored,self.replacement_current)}
    pub fn admit_work_step(&self,demand:RetirementDemand)->Result<bool,ValueError>{
        if self.retained_work_can_enter(demand){return Ok(true)}
        if !retained_work::RetainedWorkBudget::new(self.original_total_retained_grant()).can_enter(demand){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"step demand exceeds the whole remaining grant of its operation and can never fit"))}
        Ok(false)
    }
    /// 🪫️ Refuses typed a demand that the whole remaining finite stock of this Source can never supply, so a Source never idles on a step it can never pay; a narrow turn alone never counts as a misfit.
    pub fn admit_supply(&self,demand:RetirementDemand)->Result<(),ValueError>{
        if retained_work::RetainedWorkBudget::new(self.original_source_total_grant()).can_enter(demand){return Ok(())}
        Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"step demand exceeds what the finite stock can ever supply"))
    }
    pub fn retained_recipient_is_admitted(&self)->bool{retained_delta(self.retained_progress(),self.reserved_return_progress).fits(self.retained)}
    pub fn original_recipient_identity(&self)->usize{self.retained_progress as*const RetainedCloneProgress as usize}
    pub fn payload_authority_identity(&self)->OriginalPayloadSourceIdentity{OriginalPayloadSourceIdentity(Arc::as_ptr(&self.payload_ledger)as usize)}
    pub fn clock_source(&self)->fn()->Option<u64>{self.now_us}
    pub fn clock_stride(&self)->ClockStride{self.clock.get()}
    pub fn restore_clock_stride(&self,stride:ClockStride){self.clock.set(stride)}
    pub fn observe_step_clock(&self,end:Option<u64>){let mut clock=self.clock.get();clock.begin(end);self.clock.set(clock);}
    pub fn original_source_epoch(&self)->Option<u64>{self.source_epoch}
    #[doc(hidden)]
    pub fn attach_original_return_budget(&mut self,budget:OriginalReturnBudgetReference<'a>)->Result<(),ValueError>{if budget.get().is_bound(){let(retained,fuel)=budget.get().remaining()?;self.original_total_retained=retained;self.original_total_retained_start=retained_delta(*self.retained_progress,self.reserved_return_progress);self.original_total_fuel=fuel;self.original_total_work_start=self.work_units_spent.saturating_sub(u128::from(self.reserved_return_work));}self.return_budget=Some(budget);Ok(())}
    pub fn original_clock_binding(&self)->Option<u64>{self.original_clock_binding}
    pub fn original_total_fuel_remaining(&self)->u64{let work=self.work_units_spent.saturating_sub(u128::from(self.reserved_return_work));let remaining=self.original_total_fuel.saturating_sub(u64::try_from(work.saturating_sub(self.original_total_work_start)).unwrap_or(u64::MAX));self.return_budget.as_ref().filter(|budget|budget.get().is_bound()).map_or(remaining,|budget|remaining.min(budget.get().remaining().map_or(0,|remaining|remaining.1)))}
    pub fn original_absolute_deadline_us(&self)->u64{self.original_absolute_deadline}
    pub fn original_total_retained_grant(&self)->RetainedCloneGrant{let current=retained_delta(*self.retained_progress,self.reserved_return_progress);let remaining=retained_remaining(self.original_total_retained,retained_delta(current,self.original_total_retained_start));let turn=retained_min(remaining,retained_remaining(self.issued_ceiling.0,retained_delta(current,self.issued_start)));self.return_budget.as_ref().filter(|budget|budget.get().is_bound()).map_or(turn,|budget|retained_min(turn,budget.get().remaining().map_or(RetainedCloneGrant::default(),|remaining|remaining.0)))}
    /// 🏛️ The Source's own remaining total, independent of this turn's issued ceiling, so a narrow turn is never mistaken for a permanent misfit.
    pub fn original_source_total_grant(&self)->RetainedCloneGrant{
        let current=retained_delta(*self.retained_progress,self.reserved_return_progress);
        self.source_total_remaining(current,self.visible_source_remaining().map(|(grant, _)|grant))
    }
    /// 🛟️ Holds a funded floor of this turn for a later phase until [`Self::release_turn_reserve`], however much the earlier phases would spend: `items` of the remaining retained items ([`retained_items_held_back`] keeps one item for the phases that run meanwhile), `release_bytes` of the remaining release ([`release_bytes_held_back`] keeps half for them) and, whenever `items` is positive, the turn's one payload page grant, because a page step is a second currency the retained grant does not meter and the first phase to take it starves every later one. The answer is the token that restores the previous policy and hands the page grant to the later phase.
    pub fn reserve_turn_floor(&mut self,floor:TurnFloor)->TurnReserve{
        let previous=self.retained_policy;let current=retained_delta(*self.retained_progress,self.reserved_return_progress);let grant=self.retained_grant();
        let held=retained_items_held_back(grant.maximum_items,floor.items);let held_release=release_bytes_held_back(grant.maximum_release_bytes,floor.release_bytes);
        self.retained_policy=Some((RetainedCloneGrant{maximum_items:grant.maximum_items-held,maximum_release_bytes:grant.maximum_release_bytes-held_release,..grant},current));
        TurnReserve{previous,held,held_release,page:floor.items>0}
    }
    /// 🛟️ Gives a [`Self::reserve_turn_floor`] hold back to the turn: the held items are spendable again, the previous policy governs and the payload page grant the earlier phases may have taken is renewed for the phase that reserved it.
    /// 🔄️ Starts a new owner pass: the one payload page step of a pass is a fresh currency, so a page granted to an earlier pass or phase can never starve this owner.
    pub fn renew_payload_page_grant(&mut self){self.payload_page_granted=false}
    pub fn release_turn_reserve(&mut self,reserve:TurnReserve)->usize{self.retained_policy=reserve.previous;if reserve.page{self.payload_page_granted=false}reserve.held}
    #[doc(hidden)]
    pub fn visible_source_remaining(&self)->Option<(RetainedCloneGrant,u64)>{
        let source=self.return_budget.as_ref()?.get();
        source.is_bound().then(||source.remaining().unwrap_or_default())
    }
    #[doc(hidden)]
    pub fn source_total_remaining(&self,current:RetainedCloneProgress,source:Option<RetainedCloneGrant>)->RetainedCloneGrant{
        let remaining=retained_remaining(self.original_total_retained,retained_delta(current,self.original_total_retained_start));
        source.map_or(remaining,|source|retained_min(remaining,source))
    }
    pub fn operation(&self) -> OperationId {
        self.operation
    }
    /// 🔖️ Borrows the actual Source-issued dispatch token retained by this caller.
    pub fn original_return_budget_is_borrowed(&self)->bool{matches!(&self.return_budget,Some(OriginalReturnBudgetReference::Borrowed(_)))}
    /// 🔖️ Borrows the actual Source-issued dispatch token retained by this caller.
    pub fn original_source_turn(&self)->Result<&OriginalSourceTurn,ValueError>{self.source_turn.as_ref().map(SourceTurnReference::token).ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"caller context has no original Source dispatch"))}
    /// 🎟️ Lends the actual dispatch witness to a native call that also exclusively borrows this context.
    ///
    /// # Safety
    /// The token lives inline in this context and is neither moved nor replaced while the returned witness is used; the caller must drop the witness before this context ends and must not touch the token through any exclusive path.
    pub unsafe fn original_source_turn_witness_detached<'turn>(&self)->Result<OriginalSourceTurnWitness<'turn>,ValueError>{let token=std::ptr::from_ref(self.original_source_turn()?);Ok(unsafe{&*token}.witness())}
    /// 🧵️ Lends the original dispatch to a shorter native continuation turn.
    pub fn original_source_turn_witness(&self)->Result<OriginalSourceTurnWitness<'_>,ValueError>{Ok(self.original_source_turn()?.witness())}
    /// 🪪️ Observes the opaque dispatch identity without creating another token.
    pub fn original_source_turn_identity(&self)->Option<OriginalSourceTurnIdentity>{self.source_turn.as_ref().map(|turn|turn.token().identity())}
    pub fn generation(&self) -> Generation {
        self.generation
    }
    pub fn original_cancel_token(&self)->&CancelToken{&self.cancel}
    pub fn borrowed_original_cancel_token(&self)->Result<&'a CancelToken,ValueError>{match &self.cancel{StepCancelReference::Borrowed(original)|StepCancelReference::Observed(original)=>Ok(*original),StepCancelReference::Owned(_)=>Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native job controls require an original borrowed cancellation witness"))}}
    /// 🧾️ Borrows the live return budget loan of this context.
    pub fn original_return_budget(&self)->Option<&OriginalReturnBudgetReference<'a>>{self.return_budget.as_ref()}
    /// 🧾️ Borrows the live return budget loan of this context exclusively.
    pub fn original_return_budget_mut(&mut self)->Option<&mut OriginalReturnBudgetReference<'a>>{self.return_budget.as_mut()}
    /// 🥇️ first one).
    pub fn stage(&self) -> &'static str {
        self.stage
    }
    pub fn now_us(&self) -> Option<u64> {
        let mut clock = self.clock.get();
        let now = clock.read(self.now_us);
        self.clock.set(clock);
        now
    }
    /// 🧱️ Marks this turn blocked: a child job repeated its run until its idle budget was spent, so only the NEXT turn's grant or handshake can unblock it and driving further units of this turn only burns wall time. The flag lives as long as the turn.
    pub fn note_blocked(&self) {
        self.blocked.set(true);
    }
    /// 🧱️ Whether a child job of this turn reported itself blocked on the next turn; a driver that repeats units hands the turn back at once.
    pub fn is_blocked(&self) -> bool {
        self.blocked.get()
    }
    pub fn latest_us(&self) -> Option<u64> {
        self.clock.get().latest_us()
    }
    pub fn deadline_us(&self) -> u64 {
        self.deadline_us
    }
    pub fn deadline_exceeded(&self) -> bool {
        self.now_us().is_none_or(|now_us| now_us >= self.deadline_us)
    }
    pub fn original_work_units_spent(&self)->u128{self.work_units_spent.saturating_sub(self.birth_work)}
    pub fn original_birth_baseline(&self)->OriginalBirthBaseline{(self.original_work_units_spent(),*self.retained_progress,self.reserved_return_work,self.reserved_return_progress)}
    /// 🌱️ Takes the birth service's fresh work and retention since the baseline out of the business view; redeemed reservations stay, the reserved observer subtracts them.
    pub fn exclude_original_birth(&mut self,(work,retained,redeemed,reserved):OriginalBirthBaseline){
        self.birth_work+=self.original_work_units_spent().saturating_sub(work+u128::from(self.reserved_return_work-redeemed));
        let spent=retained_delta(retained_delta(*self.retained_progress,retained),retained_delta(self.reserved_return_progress,reserved));
        if let Ok(spent)=spent.checked_add(self.original_total_retained_start){self.original_total_retained_start=spent}
    }
    pub fn reserved_return_progress(&self)->RetainedCloneProgress{self.reserved_return_progress}
    /// 🏠️ Marks this Source's return budget as served by a host that never hands published headers back, so settled return rows are acknowledged locally.
    pub fn acknowledge_return_rows_locally(&mut self)->Result<(),ValueError>{self.select_original_return_acknowledgement(true)}
    /// 🛡️ Checks the requested return-row acknowledgement against the Source's established delivery.
    pub fn select_original_return_acknowledgement(&mut self,local:bool)->Result<(),ValueError>{let budget=self.return_budget.as_mut().ok_or_else(||ValueError::invariant("original return budget absent"))?.get_mut();if local!=budget.local_acknowledgement&&(budget.local_acknowledgement||budget.delivery==semio_framework_job_return_budget::OriginalReturnDelivery::CoreWireSnapshot){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original return acknowledgement choice changed"))}if local{budget.local_acknowledgement=true}Ok(())}
    /// 🏁️ The aggregate physical progress of the context when this call's external recipient was bound, before any birth or refresh paid for the call.
    pub fn original_call_start_progress(&self)->Option<RetainedCloneProgress>{self.original_physical_recipient.as_ref().map(|(_,start)|*start)}
    pub fn reserved_return_work(&self)->u64{self.reserved_return_work}
    /// ⛽️ This turn's own fuel after its loans settled; unlike the Source ledger it never rises when return claims release their holds.
    pub fn original_turn_fuel_remaining(&self)->u64{self.fuel_remaining}
    pub fn original_source_fuel_remaining(&self)->u64{self.return_budget.as_ref().filter(|budget|budget.get().is_bound()).map_or(self.fuel_remaining,|budget|budget.get().raw_remaining().map_or(0,|remaining|remaining.1))}
    pub fn preflight_original_reserved_return(&self,progress:RetainedCloneProgress,work:u64)->Result<(),ValueError>{if let Some((recipient,start))=&self.original_physical_recipient{let delta=semio_framework_job_return_budget::source_fresh_progress(*self.retained_progress,*start).ok_or_else(||ValueError::invariant("original aggregate observer baseline changed"))?;recipient.checked_add(delta)?.checked_add(progress)?;}if let Some(recipient)=&self.original_work_recipient{recipient.checked_add(self.work_units_spent).and_then(|n|n.checked_add(u128::from(work))).ok_or_else(||ValueError::invariant("original aggregate work observer overflow"))?;}if let Some((p,w))=&self.reserved_observer{p.checked_add(progress)?;w.checked_add(u128::from(work)).ok_or_else(||ValueError::invariant("reserved observer work overflow"))?;}self.retained_progress.checked_add(progress)?;self.reserved_return_progress.checked_add(progress)?;self.reserved_return_work.checked_add(work).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original reserved return CPU observer overflow"))?;self.work_units_spent.checked_add(u128::from(work)).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original return actual CPU counter overflow"))?;Ok(())}
    pub fn receive_original_reserved_return(&mut self,progress:RetainedCloneProgress,work:u64)->Result<(),ValueError>{
        self.preflight_original_reserved_return(progress,work)?;
        let recipient=self.retained_progress.checked_add(progress)?;let reserved=self.reserved_return_progress.checked_add(progress)?;let reserved_work=self.reserved_return_work.checked_add(work).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original reserved return CPU observer overflow"))?;let total_work=self.work_units_spent.checked_add(u128::from(work)).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original return actual CPU counter overflow"))?;
        if let Some((p,w))=self.reserved_observer.as_mut(){**p=p.checked_add(progress)?;**w=w.checked_add(u128::from(work)).ok_or_else(||ValueError::invariant("reserved observer work overflow"))?;}*self.retained_progress=recipient;self.reserved_return_progress=reserved;self.reserved_return_work=reserved_work;self.work_units_spent=total_work;Ok(())
    }
    pub fn fuel_remaining(&self) -> u64 {
        self.return_budget.as_ref().filter(|budget|budget.get().is_bound()).map_or(self.fuel_remaining,|budget|self.fuel_remaining.min(budget.get().remaining_fuel()))
    }
    /// ⛽️ Debits one settled Work receipt from this turn's fuel, saturating at the scalar fuel width.
    pub fn consume_work(&mut self,work:u128){self.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX))}
    pub fn consume_fuel(&mut self, units: u64) {
        if units > 1 {
            self.clock.get_mut().note_work(units);
        }
        self.work_units_spent+=u128::from(units);self.fuel_remaining = self.fuel_remaining.saturating_sub(units);if let Some(budget)=self.return_budget.as_mut(){budget.get_mut().record_work(units);}
    }
    /// ⏱️ Settles the full original performed-work receipt without narrowing its aggregate.
    #[doc(hidden)]
    pub fn settle_original_work_exact(&mut self,units:u128)->Result<(),ValueError>{let total=self.work_units_spent.checked_add(units).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original Source Work total overflow"))?;self.work_units_spent=total;self.fuel_remaining=if units>=u128::from(self.fuel_remaining){0}else{self.fuel_remaining-u64::try_from(units).expect("bounded by actual Source fuel")};if let Some(budget)=self.return_budget.as_mut(){budget.get_mut().record_work_exact(units)?}Ok(())}
    pub fn fuel_exhausted(&self) -> bool {
        self.fuel_remaining() == 0
    }
    pub fn should_yield(&self) -> bool {
        self.fuel_exhausted() || self.deadline_exceeded()
    }
    pub fn retirement_should_yield(&self)->bool{self.fuel_exhausted()||(!self.original_retirement&&self.deadline_exceeded())}
    pub fn original_retirement_active(&self)->bool{self.original_retirement}
    /// 🎨️ Checks this step or ancestor cancellation; jobs check on entry and after every bounded unit.
    pub fn is_cancelled(&self) -> bool {
        matches!(self.cancel,StepCancelReference::Observed(_))||self.cancel.is_cancelled_now()
    }
    /// 👶️ Clones the cheap cancellation token for a child scope or submitted work.
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }
    /// 👣️ Records a stage change using the latest clock reading; terminal events are recorded by [`drive_step`].
    pub fn set_stage(&mut self, label: &'static str) -> Option<TraceEvent> {
        self.stage = label;
        let at_us = self.latest_us().or_else(|| self.now_us());
        semio_framework_trace::record_trace_event_at(self.operation, self.generation, semio_framework_trace::TraceStage::StageChanged { label }, at_us)
    }
    /// 🖼️ [`StepOutcome::PreviewReady`]/[`ProgressEvent::PreviewPatch`] a job emits.
    /// 🔢️ Advances the preview sequence shared across a retained operation’s steps.
    pub fn preview_sequence(&self) -> u64 { *self.preview_sequence }
    pub fn next_preview_sequence(&mut self) -> Result<u64, JobSequenceExhausted> {
        let sequence = *self.preview_sequence;
        *self.preview_sequence = (*self.preview_sequence).checked_add(1).ok_or(JobSequenceExhausted::Preview)?;
        Ok(sequence)
    }
}

/// 🛫️ An owned snapshot of an original Job caller's Work for detached encoder hops; [`NativeEncoderWork::performed`] is charged back with `StepLedger::consume_fuel`.
pub struct NativeEncoderWork{fuel:u64,deadline:u64,now:fn()->Option<u64>,stride:ClockStride,cancel:CancelToken,performed:u64}
impl NativeEncoderWork{
    /// 🪢️ Loans the snapshot's Work to the supplied encoder for one hop and records the work the hop performed.
    pub fn lend<T,E:From<ValueError>>(&mut self,native:&mut semio_framework_value::NativeEncodeControl<'_>,operation:impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>)->Result<T,E>)->Result<T,E>{
        let fuel=self.fuel.saturating_sub(self.performed);let deadline=self.deadline;let now=self.now;let cancel=&self.cancel;let mut stride=self.stride;let mut ready=move||!cancel.is_cancelled_now()&&stride.before_deadline(now,deadline);
        let before=native.actual_work();
        let mut authority=semio_framework_value_control_contract::OriginalWorkAuthority::new(semio_framework_job_receiving::OriginalJobWorkDriver);
        let result=authority.with_loan(&mut semio_framework_job_receiving::OriginalJobWorkRecipient::new(&fuel,&mut ready),|work_loan|native.with_work_recipient(work_loan,operation)).map_err(E::from)?;
        let performed=native.actual_work().saturating_sub(before);self.performed=self.performed.saturating_add(u64::try_from(performed).unwrap_or(u64::MAX));result
    }
    /// 🧾️ The work every lent hop performed so far.
    pub fn performed(&self)->u64{self.performed}
}

/// ⏰️ The reason a native receiving readiness check stopped this invocation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NativeReadinessInterruption{Deadline=1,Cancelled=2}
/// 🧭️ Carries the reason sampled by one original receiving invocation.
#[derive(Default)]
pub struct NativeReadinessWitness(std::sync::atomic::AtomicU8);
impl NativeReadinessWitness {
    #[doc(hidden)]
    pub fn record(&self, reason: NativeReadinessInterruption) {
        self.0.fetch_max(reason as u8, std::sync::atomic::Ordering::Relaxed);
    }

    /// 🔍️ Borrows the sampled reason, with cancellation taking precedence.
    pub fn interruption(&self) -> Option<NativeReadinessInterruption> {
        match self.0.load(std::sync::atomic::Ordering::Relaxed) {
            1 => Some(NativeReadinessInterruption::Deadline),
            2 => Some(NativeReadinessInterruption::Cancelled),
            _ => None,
        }
    }
}
/// 🧿️ Names the actual borrowed roots of one live caller context without lending or renewing them.
pub struct OriginalCallerSource<'source>{pub ledger:&'source Arc<JobPayloadOperationLedger>,pub cancel:&'source CancelToken,pub operation:OperationId,pub generation:Generation,pub clock:fn()->Option<u64>,pub deadline:u64}
impl<'a> StepLedger<'a> {
    /// 🪙️ Runs one closure inside one original effect settled against the fuel of the host's ledger; the host is the context the closure receives back.
    #[doc(hidden)]
    pub fn with_original_effect_at<H:std::ops::DerefMut<Target=StepLedger<'a>>,R>(host:&mut H,source:Option<OriginalSourceTurnIdentity>,grant:RetainedCloneGrant,run:impl FnOnce(&mut H,&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
        use semio_framework_value_control_contract::{OriginalWork,OriginalWorkAuthority,OriginalWorkSink,RetainedAllocationEffect};
        let fuel=host.fuel_remaining;let maximum=fuel;let retirement=host.original_retirement;let deadline=host.deadline_us;let now=host.now_us;let mut stride=host.clock.get().nested();
        let mut ready=move||retirement||stride.before_deadline(now,deadline);
        let mut authority=OriginalWorkAuthority::new(semio_framework_job_receiving::OriginalJobWorkDriver);
        let result=authority.with_loan(&mut semio_framework_job_receiving::OriginalJobWorkRecipient::new(&fuel,&mut ready).with_source(source),|loan|{
            let mut loan=loan.reborrow();let mut work=OriginalWork::empty();work.recipient=Some(&mut loan);let mut action=None;let mut proof=None;
            if work.prepare_for_action(maximum,&mut action)?!=Some(true){if action.is_some(){work.cancel_for_action(&mut action)?}return Ok(None)}
            let mut receipt=None;let mut partial=None;
            let exchange=||->Result<Option<(R,u128)>,ValueError>{
            let absent=||ValueError::invariant("original effect receipt absent");
            work.issue_performed_for_action(action,&mut receipt)?;let mut actual=None;
            let output={let sink=receipt.as_mut().ok_or_else(absent)?;let mut effect=RetainedAllocationEffect::new(grant,maximum,&mut actual,sink);let mut run=Some(run);let mut output=None;{let mut call=|effect:&mut RetainedAllocationEffect<'_>|{if let Some(run)=run.take(){output=Some(run(&mut *host,effect))}};semio_framework_value_control_contract::with_original_invocation(source,&mut effect,&mut call)?;}output.ok_or_else(||ValueError::invariant("original effect call did not run"))?};
            let performed=OriginalWorkSink::observed_work(receipt.as_ref().ok_or_else(absent)?);work.claim_performed_for_action(action,&mut receipt)?;
            if !work.performed_seen_for_action(action)?{work.cancel_for_action(&mut action)?}else{
                if !work.settle_partial_for_action_into(action,&mut partial)?{return Err(ValueError::invariant("original effect partial receipt is pending"))}
                let partial=partial.take().ok_or_else(||ValueError::invariant("original effect partial outcome absent"))?;if partial.total()!=performed||partial.source_refusal().is_some(){return Err(ValueError::invariant("original effect partial outcome differs from its performed work"))}
                let accepted=work.commit_for_action(performed,action,&mut proof)?;work.finish_for_action(&mut proof,&mut action)?;if !accepted{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original effect performed more work than its ceiling"))}
            }
                Ok(Some((output,performed)))
            };
            match exchange(){Ok(done)=>Ok(done),Err(error)=>{
                if receipt.is_some(){let _=work.claim_performed_for_action(action,&mut receipt);}
                if action.is_some(){
                    if proof.is_some(){let _=work.finish_for_action(&mut proof,&mut action);}
                    else if work.performed_seen_for_action(action).unwrap_or(false){
                        if work.partial_pending_for_action(action).unwrap_or(false){let mut outcome=None;let _=work.settle_partial_for_action_into(action,&mut outcome);}
                        if let Ok(total)=work.performed_total_for_action(action){let _=work.commit_for_action(total,action,&mut proof);let _=work.finish_for_action(&mut proof,&mut action);}
                    }else{let _=work.cancel_for_action(&mut action);}
                }
                Err(error)
            }}
        })??;
        if authority.has_live_actions(){return Err(ValueError::invariant("original effect left a live work action"))}
        Ok(result)
    }
    pub fn borrowed_original_caller_source(&self)->Result<OriginalCallerSource<'a>,ValueError>{let ledger=match &self.payload_ledger{JobPayloadLedgerReference::Borrowed(authority)=>authority.original().ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"original caller ledger has already closed"))?,JobPayloadLedgerReference::Owned(_)=>return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"caller capture requires its admitted borrowed original ledger"))};Ok(OriginalCallerSource{ledger,cancel:self.borrowed_original_cancel_token()?,operation:self.operation,generation:self.generation,clock:self.now_us,deadline:self.deadline_us})}
}

#[cfg(debug_assertions)]
thread_local! {
    static RETAINED_BYTE_SITES: std::cell::RefCell<std::collections::BTreeMap<(&'static str, u32), u64>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

impl StepLedger<'_> {
    /// 📊️ Debug builds only: the copied bytes this thread posted per consuming call site, largest first, one per line.
    pub fn retained_byte_sites_text() -> String {
        #[cfg(debug_assertions)]
        {
            let mut rows: Vec<(u64, &'static str, u32)> = RETAINED_BYTE_SITES.with(|sites| sites.borrow().iter().map(|((file, line), bytes)| (*bytes, *file, *line)).collect());
            rows.sort_unstable_by(|left, right| right.0.cmp(&left.0));
            return rows.into_iter().take(30).map(|(bytes, file, line)| format!("{bytes} {file}:{line}")).collect::<Vec<_>>().join("\n");
        }
        #[cfg(not(debug_assertions))]
        String::new()
    }
}
