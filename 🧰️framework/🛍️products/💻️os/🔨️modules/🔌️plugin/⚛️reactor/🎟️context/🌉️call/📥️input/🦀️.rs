//! 📥️ A guest input decoder retains its wire identity, typed owner and complete native receipts.
use semio_framework_job::{OriginalCallerReturnPlace,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_job_native_decode::{OriginalNativeDecodeOutcome,OriginalNativeDecodePolicy};
use semio_framework_pack_json::JsonReadLimits;
pub use semio_plugin_abi::actor_input_receipt::{OriginalActorInputFailureIdentity,OriginalActorInputFailureView,OriginalJsonOutputFailure,retire_step};
use semio_framework_pack_json_output_receiving::{NativeReceivingFailure,OriginalJsonOutputClose,OriginalJsonOutputOutcome,OriginalJsonOutputSource};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin_abi::owned_abi::ActorInput;
use semio_plugin_actor_input_decoder::advance as advance_json;
use semio_plugin_actor_input_wire::{command_page_poll,decode,empty_poll,lifecycle_ack,ordinary_open,wake_poll};
use std::mem::ManuallyDrop;

#[path="💼️job.rs"]
mod job_frame;


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InputAdmission { Pending, Ready, Failed, Closed }
/// 🧳️ The caller owns this frame before the decoder borrows an unchanged wire allocation.
pub struct OriginalActorInputReceiving {
    binding:Option<OriginalSourceBinding>, pointer:usize, length:usize, capture:OriginalCallerReturnPlace,
    decoder:ManuallyDrop<OriginalJsonOutputSource<ActorInput>>, input:ManuallyDrop<Option<ActorInput>>,
    outcome:ManuallyDrop<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>,
    settlement:ManuallyDrop<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>,
    retirement:ManuallyDrop<Option<ControlledRetirement<ActorInput>>>,
    event:ManuallyDrop<Option<semio_framework::kernel::Event>>,
    job:ManuallyDrop<Option<semio_framework_actor::OriginalJobSource>>,
    job_retirement:ManuallyDrop<Option<ControlledRetirement<semio_framework_actor::OriginalJobSource>>>, job_id:Option<u64>,
    job_frame:Option<job_frame::JobFrame>,
    empty_poll_bytes:Option<u64>,
    wake_poll_bytes:Option<u64>,
    command_page_poll_bytes:Option<u64>,
    lifecycle_ack_bytes:Option<u64>,
    ordinary_open_limits:Option<ordinary_open::Limits>,
    failed:bool, closing:bool, returning:bool, returned:bool,
}

fn input_refusal(error:ValueError)->OriginalJsonOutputOutcome{
    OriginalJsonOutputOutcome{value:Err(OriginalJsonOutputFailure::Refused(error)),progress:Default::default(),work:0,reported_work:0,observed_native_work:0,receiving_refusal:None}
}
fn invalid()->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvariantViolated,"actor input changed its original Source or borrowed wire").into()}
fn charge(cx:&mut StepContext<'_>,retiring:bool,bytes:usize)->Result<bool,OriginalTurnFailure>{
    let grant=cx.retained_grant();
    if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
}
/// ⏱️ How long one input call keeps decoding before it returns its receipt.
const INPUT_SLICE_US: u64 = 8_000;

impl OriginalActorInputReceiving {
    /// 🌱️ Construction declares limits but admits no parser, source loan or byte owner.
    pub const fn new(policy:OriginalNativeDecodePolicy,limits:JsonReadLimits)->Self{Self{binding:None,pointer:0,length:0,capture:OriginalCallerReturnPlace::empty(),decoder:ManuallyDrop::new(OriginalJsonOutputSource::new(policy,limits)),input:ManuallyDrop::new(None),outcome:ManuallyDrop::new(None),settlement:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),event:ManuallyDrop::new(None),job:ManuallyDrop::new(None),job_retirement:ManuallyDrop::new(None),job_id:None,job_frame:None,empty_poll_bytes:empty_poll::select(limits),wake_poll_bytes:wake_poll::select(limits),command_page_poll_bytes:command_page_poll::select(limits),lifecycle_ack_bytes:lifecycle_ack::select(policy,limits),ordinary_open_limits:ordinary_open::select(policy,limits),failed:false,closing:false,returning:false,returned:false}}
    /// 🎟️ The containing Source pays the frame before binding its exact wire and caller.
    pub fn new_bound(policy:OriginalNativeDecodePolicy,limits:JsonReadLimits,wire:&[u8],cx:&StepContext<'_>)->Self{let mut owner=Self::new(policy,limits);owner.binding=Some(OriginalSourceBinding::borrow(cx));owner.pointer=wire.as_ptr() as usize;owner.length=wire.len();owner.job_frame=job_frame::JobFrame::select(wire,limits.maximum_bytes,policy.maximum_owned_bytes);owner}
    fn validate(&self,wire:Option<&[u8]>,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(invalid())}
        if self.input_returned(){return if wire.is_none(){Ok(())}else{Err(invalid())}}
        let wire=wire.ok_or_else(invalid)?;
        if self.binding.is_some()&&(self.pointer!=wire.as_ptr() as usize||self.length!=wire.len()){return Err(invalid())}Ok(())
    }
    /// 👁️ The retained original failure is available for a funded publication before retirement.
    pub fn outcome(&self)->Option<&OriginalJsonOutputOutcome>{self.outcome.as_ref().and_then(ControlledRetirement::original)}
    /// 🔎️ Borrows every actual retained failure branch without moving an outcome or inventing a cancellation cause.
    pub fn with_failure_view_step(&self,expected:Option<&OriginalActorInputFailureIdentity>,cx:&mut StepContext<'_>,receive:impl for<'view> FnOnce(OriginalActorInputFailureView<'view>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let outcome=self.outcome().filter(|raw|raw.value.is_err()||raw.receiving_refusal.is_some());let settlement=self.settlement.as_ref().and_then(ControlledRetirement::original).filter(|raw|raw.value.is_err()||raw.receiving_refusal.is_some());
        if outcome.is_none()&&settlement.is_none(){return Ok(false)}let binding=self.binding.filter(|binding|binding.matches(cx)).ok_or_else(invalid)?;
        let identity=OriginalActorInputFailureIdentity::capture(self,outcome,settlement,binding);
        if expected.is_some_and(|expected|*expected!=identity){return Err(invalid())}if !charge(cx,true,std::mem::size_of::<OriginalActorInputFailureView<'_>>())?{return Ok(false)}receive(OriginalActorInputFailureView{identity,outcome,receiving:self.decoder.failure(),settlement,outcome_refusal:outcome.and_then(|raw|self.refusal(raw)),settlement_refusal:settlement.and_then(|raw|self.refusal(raw))},cx)?;Ok(true)
    }
    /// 🎫️ Resolves the outcome's receiving ticket through the decoder Source that issued it.
    fn refusal<T,E>(&self,raw:&OriginalNativeDecodeOutcome<T,E>)->Option<&OriginalTurnFailure>{raw.receiving_refusal.as_ref().and_then(|ticket|self.decoder.receiving_refusal(ticket))}
    /// 🧯️ A fixed refusal names only a kind present in the retained original decoder outcome.
    pub fn failure_kind(&self)->Option<ValueRefusalKind>{
        let settlement=self.settlement.as_ref().and_then(ControlledRetirement::original).and_then(|raw|self.refusal(raw).and_then(|failure|failure.primary_value().map(|error|error.kind)).or_else(||raw.value.as_ref().err().map(|error|error.kind)));
        settlement.or_else(||{let outcome=self.outcome()?;self.refusal(outcome).and_then(|failure|failure.primary_value().map(|error|error.kind).or_else(||failure.primary_receiving().and_then(|cause|cause.primary.as_ref().or(cause.quote_refusal.as_ref()).or(cause.allocation_refusal.as_ref()).map(|error|error.kind))))
            .or_else(||outcome.value.as_ref().err().and_then(|cause|match cause{OriginalJsonOutputFailure::Refused(error)=>Some(error.kind),OriginalJsonOutputFailure::Stored(_)=>self.decoder.failure().map(NativeReceivingFailure::primary).and_then(|cause|cause.primary.as_ref().or(cause.quote_refusal.as_ref()).or(cause.allocation_refusal.as_ref()).map(|error|error.kind))}))})
    }
    pub fn input(&self)->Option<&ActorInput>{if self.input_returned()&&!self.closing{self.input.as_ref()}else{None}}
    pub fn with_input_step<T>(&mut self,cx:&mut StepContext<'_>,use_input:impl FnOnce(&mut ActorInput,&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<Option<T>,OriginalTurnFailure>{
        self.validate(None,cx)?;if !self.input_returned()||self.closing{return Err(invalid())}if !charge(cx,false,std::mem::size_of::<&mut ActorInput>())?{return Ok(None)}
        Ok(Some(use_input(self.input.as_mut().ok_or_else(invalid)?,cx)?))
    }
    /// 📨️ Keeps the unconsumed event in the same Source owner across a pending turn.
    pub fn prepare_poll_event(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(None,cx)?;if !self.input_returned()||self.closing{return Err(invalid())}
        let Some(ActorInput::Poll(poll))=self.input.as_ref()else{return Err(invalid())};
        if poll.events.len()>1{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"poll input exceeds its retained single-event ingress").into())}
        if self.event.is_some()||poll.events.is_empty(){return Ok(true)}
        let bytes=std::mem::size_of::<Option<semio_framework::kernel::Event>>()+std::mem::size_of::<usize>();let progress=RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()};if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()<2||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.retained_progress().checked_add(progress)?;
        let Some(ActorInput::Poll(poll))=self.input.as_mut()else{return Err(invalid())};*self.event=poll.events.pop();let posted=cx.consume_retained(progress);cx.consume_fuel(2);posted?;Ok(true)
    }
    pub fn with_poll_step<T>(&mut self,cx:&mut StepContext<'_>,run:impl FnOnce(&mut semio_plugin_abi::owned_abi::PollInput,&mut Option<semio_framework::kernel::Event>,&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{
        self.validate(None,cx)?;if !self.input_returned()||self.closing{return Err(invalid())}
        let Some(ActorInput::Poll(poll))=self.input.as_mut()else{return Err(invalid())};run(poll,&mut *self.event,cx)
    }
    pub fn poll_event_pending(&self)->bool{self.event.is_some()||matches!(self.input.as_ref(),Some(ActorInput::Poll(poll))if !poll.events.is_empty()||poll.command_page.is_some())}
    pub fn input_returned(&self)->bool{self.returned&&self.capture.terminal_is_empty()}
    /// 🪪️ A replacement wire cannot displace an earlier still-borrowed allocation.
    /// 🔁️ A retried admission re-presents its own wire until the receipt publishes; only a foreign wire, or a cleanup after the loan returned, breaks the loan.
    pub fn refuses_wire_loan(&self,wire:&[u8],cancelled:bool)->bool{!self.owns_wire(wire)||cancelled&&self.input_returned()}
    pub fn owns_wire(&self,wire:&[u8])->bool{self.binding.is_some()&&self.pointer==wire.as_ptr() as usize&&self.length==wire.len()}
    /// 🧹️ A frame can leave its original parent only after every real child has closed.
    pub fn terminal_is_empty(&self)->bool{self.closing&&self.capture.terminal_is_empty()&&self.decoder.terminal_is_empty()&&self.input.is_none()&&self.outcome.is_none()&&self.settlement.is_none()&&self.retirement.is_none()&&self.event.is_none()&&self.job.is_none()&&self.job_retirement.is_none()}
    /// 💼️ The exact decoded job becomes one retryable slot only under its original Source.
    pub fn prepare_job(&mut self,job:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(None,cx)?;if !self.input_returned()||self.closing{return Err(invalid())}
        if let Some(existing)=self.job_id{return if existing==job{Ok(true)}else{Err(invalid())}}
        if !matches!(self.input.as_ref(),Some(ActorInput::Job(source)) if source.job==job){return Err(invalid())}
        let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<ActorInput>>()+std::mem::size_of::<Option<semio_framework_actor::OriginalJobSource>>();
        if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
        let Some(ActorInput::Job(source))=self.input.take()else{unreachable!()};*self.job=Some(source);self.job_id=Some(job);Ok(true)
    }
    /// 🔒️ Only the already prepared matching job can lend its original source slot to Entry.
    pub fn job_slot(&mut self,job:u64)->Option<&mut Option<semio_framework_actor::OriginalJobSource>>{if !self.returned||self.closing||self.job_id!=Some(job){return None}Some(&mut *self.job)}
    pub fn job_prepared(&self,job:u64)->bool{self.returned&&!self.closing&&self.job_id==Some(job)}
    pub fn holds_job(&self,job:u64)->bool{matches!(self.input.as_ref(),Some(ActorInput::Job(source)) if source.job==job)||self.job_id==Some(job)&&self.job.is_some()}
    pub fn holds_job_in(&self,job:u64,entry_has_source:bool,cx:&StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(None,cx)?;Ok(self.holds_job(job)||self.job_prepared(job)&&entry_has_source)}
    pub fn matches_job_in(&self,job:u64,cx:&StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(None,cx)?;Ok(self.holds_job(job)||self.job_prepared(job))}
    /// 🛑️ Cancellation retains every typed child for separately funded retirement.
    pub fn begin_close(&mut self,wire:Option<&[u8]>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(wire,cx)?;
        if self.closing{return Ok(true)}let bytes=std::mem::size_of::<(bool,bool)>()+if self.binding.is_none(){std::mem::size_of::<(Option<OriginalSourceBinding>,usize,usize)>()}else{0};if !charge(cx,true,bytes)?{return Ok(false)}
        if self.binding.is_none(){let wire=wire.ok_or_else(invalid)?;self.binding=Some(OriginalSourceBinding::borrow(cx));self.pointer=wire.as_ptr() as usize;self.length=wire.len()}
        self.closing=true;self.returning=true;Ok(true)
    }
    /// 🧾️ The exact original decoder failure can move only into an explicitly supplied receiver.
    pub fn transfer_failure_step(&mut self,cx:&mut StepContext<'_>,receive:impl FnOnce(&mut Option<ControlledRetirement<OriginalJsonOutputOutcome>>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
        if self.binding.is_none_or(|binding|!binding.matches(cx)){return Err(invalid())}
        if self.outcome.is_none(){return Ok(false)}
        if !charge(cx,true,std::mem::size_of::<&mut Option<ControlledRetirement<OriginalJsonOutputOutcome>>>())?{return Ok(false)}receive(&mut *self.outcome,cx)?;Ok(self.outcome.is_none())
    }
    /// 🧾️ A failed close receipt remains original until its caller explicitly receives it.
    pub fn transfer_settlement_failure_step(&mut self,cx:&mut StepContext<'_>,receive:impl FnOnce(&mut Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
        if self.binding.is_none_or(|binding|!binding.matches(cx)){return Err(invalid())}if self.settlement.is_none(){return Ok(false)}
        if !charge(cx,true,std::mem::size_of::<&mut Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>())?{return Ok(false)}receive(&mut *self.settlement,cx)?;Ok(self.settlement.is_none())
    }
    fn settlement_destination(&mut self)->(usize,usize){((&mut *self.settlement as *mut Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>) as usize,std::mem::size_of::<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>())}
    fn outcome_destination(&mut self)->(usize,usize){((&mut *self.outcome as *mut Option<ControlledRetirement<OriginalJsonOutputOutcome>>) as usize,std::mem::size_of::<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>())}
    fn retain_settlement(&mut self,raw:OriginalNativeDecodeOutcome<RetainedCloneStep>)->Result<(),OriginalTurnFailure>{
        if raw.value.is_ok() && raw.receiving_refusal.is_none() { return Ok(()); }
        self.failed = true;
        *self.settlement = Some(ControlledRetirement::retain(raw));
        let (address, bytes) = self.settlement_destination();
        self.capture.record_sized_return(address, bytes)?;
        Ok(())
    }
    /// ⏩️ Drives consecutive paid decoder steps before publishing the enclosing input receipt: a call goes on while input, budget and time remain,
    /// and ends once the input is settled, a step could move nothing, the caller cancels, or it yields or, having spent work, has spent
    /// [`INPUT_SLICE_US`] too, with no return claim of its own still unsettled, because a claim is settled by the call that made it.
    pub fn advance_in_turn(&mut self, wire: &[u8], cx: &mut StepContext<'_>) -> Result<InputAdmission, OriginalTurnFailure> {
        if self.closing || cx.original_retirement_active() || self.binding.is_some() && !self.owns_wire(wire) {
            return Err(invalid());
        }
        let (started, spent) = (cx.now_us(), cx.original_work_units_spent());
        loop {
            if cx.is_cancelled() || !self.capture.is_admitted() && (cx.should_yield() || cx.original_work_units_spent() > spent && started.zip(cx.now_us()).is_some_and(|(start, now)| now.saturating_sub(start) >= INPUT_SLICE_US)) { return Ok(InputAdmission::Pending); }
            let mut decoder_progress = true;
            let admission = self.advance_step((!self.input_returned()).then_some(wire), cx, &mut decoder_progress)?;
            if admission != InputAdmission::Pending || !decoder_progress {
                return Ok(admission);
            }
        }
    }
    /// 🪜️ Readiness follows actual parser, typed receiver and decoder Source closure.
    pub fn advance(&mut self,wire:Option<&[u8]>,cx:&mut StepContext<'_>)->Result<InputAdmission,OriginalTurnFailure>{
        self.advance_step(wire,cx,&mut true)
    }
    fn advance_step(&mut self,wire:Option<&[u8]>,cx:&mut StepContext<'_>,decoder_progress:&mut bool)->Result<InputAdmission,OriginalTurnFailure>{
        self.validate(wire,cx)?;
        if self.capture.is_admitted(){if !self.capture.settle_return(cx)?{*decoder_progress=false;return Ok(InputAdmission::Pending)}if self.returned{return Ok(if self.closing{if self.terminal_is_empty(){InputAdmission::Closed}else{InputAdmission::Pending}}else if self.failed{InputAdmission::Failed}else{InputAdmission::Ready})}return Ok(InputAdmission::Pending)}
        if self.returned&&!self.closing{return Ok(if self.failed{InputAdmission::Failed}else{InputAdmission::Ready})}
        if self.binding.is_none(){if !charge(cx,false,std::mem::size_of::<(Option<OriginalSourceBinding>,usize,usize)>())?{return Ok(InputAdmission::Pending)}let wire=wire.ok_or_else(invalid)?;self.binding=Some(OriginalSourceBinding::borrow(cx));self.pointer=wire.as_ptr() as usize;self.length=wire.len();return Ok(InputAdmission::Pending)}
        if self.closing&&(self.job_frame.is_some()||matches!(self.input.as_ref(),Some(ActorInput::Job(_)))){
            if let Some(outcome)=self.outcome.as_mut(){
                if !outcome.terminal_is_empty(){retire_step(outcome,cx)?;return Ok(InputAdmission::Pending)}
                if !charge(cx,true,std::mem::size_of_val(&*self.outcome))?{return Ok(InputAdmission::Pending)}
                self.outcome.take();
                return Ok(InputAdmission::Pending)
            }
        }
        if self.outcome.is_some() || self.settlement.is_some() { return Ok(InputAdmission::Failed); }
        if self.closing{
            if self.event.is_some(){let progress=RetainedCloneProgress{copied_items:2,copied_bytes:std::mem::size_of::<Option<semio_framework::kernel::Event>>()+std::mem::size_of::<usize>(),..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()<2||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(InputAdmission::Pending)}cx.retained_progress().checked_add(progress)?;let Some(ActorInput::Poll(poll))=self.input.as_mut()else{return Err(invalid())};if poll.events.len()==poll.events.capacity(){return Err(invalid())}poll.events.push(self.event.take().ok_or_else(invalid)?);let posted=cx.consume_retained(progress);cx.consume_fuel(2);posted?;return Ok(InputAdmission::Pending)}
            if self.job_retirement.is_none()&&self.job.is_some(){if !charge(cx,true,std::mem::size_of::<Option<semio_framework_actor::OriginalJobSource>>()+std::mem::size_of::<Option<ControlledRetirement<semio_framework_actor::OriginalJobSource>>>())?{return Ok(InputAdmission::Pending)}*self.job_retirement=Some(ControlledRetirement::retain(self.job.take().ok_or_else(invalid)?));return Ok(InputAdmission::Pending)}
            if let Some(owner)=self.job_retirement.as_mut(){
                if !owner.terminal_is_empty(){
                    if self.decoder.terminal_is_empty(){retire_step(owner,cx)?;}
                    else {let address=(&mut *self.settlement as *mut Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>) as usize;let bytes=std::mem::size_of::<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>();if !cx.with_original_retirement(|cx|self.capture.admit_sized(cx,address,bytes))?{return Ok(InputAdmission::Pending)}if let Some(raw)=cx.with_original_retirement(|cx|decode::close_job(&mut self.decoder,owner,cx))?{self.retain_settlement(raw)?}}
                    return Ok(InputAdmission::Pending)
                }
                if !charge(cx,true,std::mem::size_of::<Option<ControlledRetirement<semio_framework_actor::OriginalJobSource>>>())?{return Ok(InputAdmission::Pending)}self.job_retirement.take();return Ok(InputAdmission::Pending)
            }
            if self.retirement.is_none()&&self.input.is_some(){if !charge(cx,true,std::mem::size_of::<Option<ActorInput>>()+std::mem::size_of::<Option<ControlledRetirement<ActorInput>>>())?{return Ok(InputAdmission::Pending)}*self.retirement=Some(ControlledRetirement::retain(self.input.take().ok_or_else(invalid)?));return Ok(InputAdmission::Pending)}
            if let Some(owner)=self.retirement.as_mut(){
                if !owner.terminal_is_empty(){
                    if self.job_frame.is_some()||self.decoder.terminal_is_empty(){retire_step(owner,cx)?;}
                    else {let address=(&mut *self.settlement as *mut Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>) as usize;let bytes=std::mem::size_of::<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>();if !cx.with_original_retirement(|cx|self.capture.admit_sized(cx,address,bytes))?{return Ok(InputAdmission::Pending)}if let Some(raw)=cx.with_original_retirement(|cx|decode::close_actor(&mut self.decoder,owner,cx))?{self.retain_settlement(raw)?}}
                    return Ok(InputAdmission::Pending)
                }
                if !charge(cx,true,std::mem::size_of::<Option<ControlledRetirement<ActorInput>>>())?{return Ok(InputAdmission::Pending)}self.retirement.take();return Ok(InputAdmission::Pending)
            }
            if self.returned{return Ok(if self.terminal_is_empty(){InputAdmission::Closed}else{InputAdmission::Pending})}
        }
        if self.failed||self.job_frame.is_none()&&self.input.is_some(){self.returning=true}
        if self.returning{
            let(address,bytes)=self.settlement_destination();let admitted=if self.closing{cx.with_original_retirement(|cx|self.capture.admit_sized(cx,address,bytes))?}else{self.capture.admit_sized(cx,address,bytes)?};if !admitted{return Ok(InputAdmission::Pending)}
            let before=(cx.original_work_units_spent(),cx.retained_progress());
            let close=if self.closing{cx.with_original_retirement(|cx|decode::close(&mut self.decoder,cx))?}else{decode::close(&mut self.decoder,cx)?};
            match close{
                OriginalJsonOutputClose::Producer(Some(raw))=>self.retain_settlement(raw)?,
                OriginalJsonOutputClose::Producer(None)=>{},
                OriginalJsonOutputClose::Source(_) if self.decoder.terminal_is_empty()=>{if charge(cx,true,std::mem::size_of::<bool>())?{self.returned=true}},
                OriginalJsonOutputClose::Source(_)=>{},
            }
            *decoder_progress=before!=(cx.original_work_units_spent(),cx.retained_progress());
        }else{
            let(address,bytes)=self.outcome_destination();if !self.capture.admit_sized(cx,address,bytes)?{return Ok(InputAdmission::Pending)}
            let before=(cx.original_work_units_spent(),cx.retained_progress());
            let raw=if let Some(frame)=self.job_frame.as_mut(){
                match frame.advance(wire.ok_or_else(invalid)?,&mut *self.input,cx)?{
                    Ok(ready)=>{self.returning=ready;None},
                    Err(error)=>Some(input_refusal(error)),
                }
            }else{self.advance_json(wire.ok_or_else(invalid)?,cx)?};
            *decoder_progress=before!=(cx.original_work_units_spent(),cx.retained_progress());
            let failure=raw.filter(|raw|raw.value.is_err()||raw.receiving_refusal.is_some()).or_else(||{
                (self.job_frame.is_none()&&matches!(self.input.as_ref(),Some(ActorInput::Job(_))))
                    .then(||input_refusal(ValueError::literal(ValueRefusalKind::InvalidValue,"owned Job input requires a compact SJS1 frame")))
            });
            if let Some(raw)=failure{
                self.failed = true;
                *self.outcome = Some(ControlledRetirement::retain(raw));
                self.capture.record_sized_return(address, bytes)?;
            }
        }
        Ok(if self.returned&&self.capture.terminal_is_empty(){if self.closing{InputAdmission::Closed}else if self.failed{InputAdmission::Failed}else{InputAdmission::Ready}}else if self.failed{InputAdmission::Failed}else{InputAdmission::Pending})
    }
}
impl OriginalActorInputReceiving {
    fn advance_json(&mut self,wire:&[u8],cx:&mut StepContext<'_>)->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{
        if self.decoder.receiver().is_none(){
            if empty_poll::advance(wire,&mut self.empty_poll_bytes,&mut self.input,cx)?{return Ok(None)}
            if let Some(wake)=wake_poll::advance(wire,&mut self.wake_poll_bytes,&mut self.input,cx)?{return Ok(wake.err().map(input_refusal))}
            if let Some(page)=command_page_poll::advance(wire,&mut self.command_page_poll_bytes,&mut self.input,cx)?{return Ok(page.err().map(input_refusal))}
            if let Some(opening)=ordinary_open::advance(wire,&mut self.ordinary_open_limits,&mut self.input,cx)?{return Ok(opening.err().map(input_refusal))}
            if let Some(acknowledgment)=lifecycle_ack::advance(wire,&mut self.lifecycle_ack_bytes,&mut self.input,cx)?{
                return Ok(acknowledgment.err().map(input_refusal))
            }
        }
        advance_json(&mut self.decoder, wire, &mut self.input, cx)
    }
}

impl Drop for OriginalActorInputReceiving{fn drop(&mut self){assert!(std::thread::panicking()||self.capture.terminal_is_empty()&&self.decoder.terminal_is_empty()&&self.input.is_none()&&self.outcome.is_none()&&self.settlement.is_none()&&self.retirement.is_none()&&self.job.is_none()&&self.job_retirement.is_none(),"actor input retains original decoder or payload")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path="🧪️tests/📏️decode-turns/🦀️.rs"]
mod decode_turns;
