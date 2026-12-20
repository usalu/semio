//! ↩️ Resident original receiving of one CreateNode inverse.

use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use crate::standards::v1::subsets::any::schema::mutations::{CreateNode, Puzzle2dMutation};
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::inverse::Puzzle2dCreateNodeInverseCursor;
use semio_framework_value::{OriginalReceivingPrimary, OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, PagedList, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectPhase, NativeReceivingEffectPoll, NativeReceivingFailure};
use semio_framework_value::retained_clone::{OriginalEffectAuthority, OriginalEffectBirthProducer, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity, RetainedCloneClose, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep, retained_clone_grant_admits};
use std::mem::ManuallyDrop;

pub(crate) type Rows = PagedList<Puzzle2dMutation,{usize::MAX}>;
type Reply<'r> = OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Answer<'r> = OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;

#[derive(Clone,Copy,PartialEq,Eq)]
enum Action { CaptureSource, Advance, Take, RetireOutput, BeginCancel, Cancel, ClearSource }

pub(crate) struct Call<'turn,'source> {
    mutation: RetainedCloneRef<'turn,CreateNode>,
    body: usize,
    maximum: u64,
    source: Option<OriginalSourceTurnIdentity>,
    original: Option<&'turn mut OriginalRetirementCloseLoan<'source>>,
    output: &'turn mut Option<Rows>,
    action: Action,
}

/// 🧳️ Keeps the actual inverse cursor under the original effect authority.
pub(crate) struct InverseProducer { cursor: Puzzle2dCreateNodeInverseCursor, output_close: RetainedCloneClose, source: Option<(u64,usize,usize,usize)> }
impl Default for InverseProducer { fn default() -> Self { Self { cursor: Default::default(), output_close: Default::default(), source: None } } }
impl InverseProducer { pub(crate) fn cursor_mut(&mut self) -> &mut Puzzle2dCreateNodeInverseCursor { &mut self.cursor } }

impl OriginalEffectProducer for InverseProducer {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'turn,'source> = Call<'turn,'source> where 'source:'turn;
    fn validate_context<'turn,'source>(&self, call: &Self::Context<'turn,'source>) -> Result<(),ValueError> where 'source:'turn {
        if self.source.is_some_and(|source| source != call.mutation.reference_identity()) { return Err(ValueError::invariant("inverse producer changed its original mutation")); }
        if !self.cursor.cancellation_started() { self.cursor.authenticate(call.mutation)?; }
        Ok(())
    }
    fn source_turn<'turn,'source>(&self, call: &Self::Context<'turn,'source>) -> Option<OriginalSourceTurnIdentity> where 'source:'turn { call.source }
    fn receive<'r,'turn,'source>(&mut self, call: &mut Self::Context<'turn,'source>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Answer<'r>,ValueError> where 'source:'turn {
        match call.action {
            Action::CaptureSource | Action::ClearSource => {
                let clear = call.action == Action::ClearSource;
                if clear && (!self.cursor.terminal_is_empty() || self.source.is_none()) || !clear && self.source.is_some() { return Err(ValueError::invariant("inverse source identity transition is not selected")); }
                let (demand,work) = if clear { source_clear_demand() } else { source_capture_demand() };
                if effect.work_source_turn().is_none() { return Err(ValueError::invariant("inverse source identity requires original Work")); }
                if !retained_clone_grant_admits(effect.grant(),demand) || effect.remaining_work_units()? < work { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
                if !effect.performed(work)? { return Err(ValueError::invariant("inverse source identity exceeded original Work")); }
                self.source = if clear { None } else { Some(call.mutation.reference_identity()) };
                Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
            }
            Action::Advance => match call.original.as_deref_mut() {
                Some(original) => self.cursor.advance_original_into(call.mutation,call.body,call.maximum,original,effect,reply),
                None => self.cursor.advance_into(call.mutation,call.body,call.maximum,effect,reply),
            },
            Action::RetireOutput => {
                if self.output_close.is_empty() {
                    let result = self.output_close.begin_granted(call.output,effect).result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(OriginalRetirementFailure::from);
                    Ok(reply.complete(result))
                } else {
                    match call.original.as_deref_mut() {
                        Some(original) => self.output_close.step_original_into(original,call.body,effect,reply),
                        None => self.output_close.step_into(call.body,effect,reply),
                    }
                }
            }
            Action::BeginCancel => self.cursor.begin_cancellation_into(effect,reply),
            Action::Cancel => match call.original.as_deref_mut() {
                Some(original) => self.cursor.cancellation_original_into(call.body,original,effect,reply),
                None => self.cursor.cancellation_into(call.body,effect,reply),
            },
            Action::Take => {
                let mut value = None;
                drop(self.cursor.take_into(call.output,effect,OriginalEffectReply::borrow(&mut value)?)?);
                Ok(match value { Some(result) => reply.complete(result.map_err(OriginalRetirementFailure::from)), None => reply.pending() })
            }
        }
    }
    fn recover<'r,'turn,'source>(&mut self, call: &mut Self::Context<'turn,'source>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Answer<'r>,ValueError> where 'source:'turn {
        match call.action {
            Action::Advance => match call.original.as_deref_mut() {
                Some(original) => self.cursor.recover_advance_original_into(call.mutation,call.body,call.maximum,original,effect,reply),
                None => self.cursor.recover_advance_into(call.mutation,call.body,call.maximum,effect,reply),
            },
            Action::RetireOutput => match call.original.as_deref_mut() {
                Some(original) => self.output_close.recover_step_original_into(original,call.body,effect,reply),
                None => self.output_close.recover_step_into(call.body,effect,reply),
            },
            Action::Cancel => match call.original.as_deref_mut() {
                Some(original) => self.cursor.recover_cancellation_original_into(call.body,original,effect,reply),
                None => self.cursor.recover_cancellation_into(call.body,effect,reply),
            },
            Action::CaptureSource | Action::Take | Action::BeginCancel | Action::ClearSource => Err(ValueError::invariant("inverse scalar action cannot suspend before recording its reply")),
        }
    }
}

impl OriginalEffectBirthProducer for InverseProducer {
    type Original<'loan> = OriginalRetirementCloseLoan<'loan>;
    fn requires_original_birth(&self) -> bool { if !self.output_close.is_empty() { self.output_close.requires_original_birth() } else if self.cursor.cancellation_started() { self.cursor.cancellation_requires_original_birth() } else { self.cursor.advance_requires_original_birth() } }
    fn close_original_birth<'turn,'source,'loan>(&mut self, _: &mut Self::Context<'turn,'source>, original: &mut Self::Original<'loan>, grant: RetainedCloneGrant) -> OriginalRetirementPoll where 'source:'turn { if !self.output_close.is_empty() { self.output_close.step_original_birth(original,grant) } else if self.cursor.cancellation_started() { self.cursor.cancellation_original_birth_step(original,grant) } else { self.cursor.advance_original_birth_step(original,grant) } }
}

fn source_capture_demand() -> (RetirementDemand,u64) { (RetirementDemand { copy_bytes: std::mem::size_of::<Option<(u64,usize,usize,usize)>>() + std::mem::size_of::<(u64,usize,usize,usize)>(), depth: 1, ..Default::default() },1) }
fn source_clear_demand() -> (RetirementDemand,u64) { (RetirementDemand { copy_bytes: std::mem::size_of::<Option<(u64,usize,usize,usize)>>(), depth: 1, ..Default::default() },1) }

#[derive(Clone,Copy)]
struct Selection { action: Action, demand: RetirementDemand, work: u64, body: usize, maximum: u64, source: (u64,usize,usize,usize), controlled: bool }

/// 🧾️ Keeps the same quote, cursor, original reply and paged output until the caller settles them.
pub(crate) struct InverseReceiving {
    authority: ManuallyDrop<Option<OriginalEffectAuthority<InverseProducer>>>,
    frame: NativeReceivingEffect<OriginalRetirementFailure>,
    selected: Option<Selection>,
    birth: Option<Selection>,
    output: ManuallyDrop<Option<Rows>>,
    last_work: u64,
    cancel_requested: bool,
}

impl Default for InverseReceiving {
    fn default() -> Self { Self { authority: ManuallyDrop::new(Some(OriginalEffectAuthority::new(InverseProducer::default()))), frame: Default::default(), selected: None, birth: None, output: ManuallyDrop::new(None), last_work: 0, cancel_requested: false } }
}

impl InverseReceiving {
    pub(crate) fn last_work(&self) -> u64 { self.last_work }
    pub(crate) fn request_cancel(&mut self) { self.cancel_requested = true; }
    pub(crate) fn cancellation_needs_output_retirement(&self) -> bool { self.cancel_requested && (self.output.is_some() || self.authority.as_ref().is_some_and(|authority| authority.inspect(|producer| !producer.output_close.is_empty()))) }
    pub(crate) fn pending_demand(&self) -> Option<RetirementDemand> { self.frame.pending_demand().or_else(|| self.selected.map(|selection| selection.demand)) }
    pub(crate) fn has_pending_recovery(&self) -> bool { self.frame.has_pending_recovery() }
    pub(crate) fn has_pending_birth(&self) -> bool { self.birth.is_some() }
    pub(crate) fn pending_birth_quote(&self) -> Option<(RetirementDemand,u64)> { self.birth.map(|birth| (birth.demand,birth.work)) }
    pub(crate) fn idle(&self) -> bool { self.selected.is_none() && self.birth.is_none() && self.frame.phase() == NativeReceivingEffectPhase::Empty }
    pub(crate) fn pending_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { self.frame.pending_recovery().map(semio_framework_value::native_decoding::construction::NativeRecoveryLoan::Retirement) }
    pub(crate) fn finish_receiving_recovery(&mut self, control: &mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary> { control.finish_retirement_receiving(&mut self.frame) }
    pub(crate) fn output(&mut self) -> Option<&mut Rows> {
        if !self.cancel_requested && self.selected.is_none() && self.birth.is_none() && self.frame.phase() == NativeReceivingEffectPhase::Empty { self.output.as_mut() } else { None }
    }
    pub(crate) fn clear_output_demand(&self) -> Result<(RetirementDemand,u64),ValueError> {
        if self.selected.is_some() || self.birth.is_some() || self.frame.phase() != NativeReceivingEffectPhase::Empty || !self.output.as_ref().is_some_and(Rows::terminal_is_empty) { return Err(ValueError::invariant("inverse output still owns an action or paged backing")); }
        Ok((RetirementDemand { copy_bytes: std::mem::size_of::<Option<Rows>>(), depth: 1, ..Default::default() },1))
    }
    pub(crate) fn clear_output(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_boundary();
        let result = (|| {
            let (demand,work) = self.clear_output_demand()?;
            if effect.work_source_turn().is_none() { return Err(ValueError::invariant("inverse output clear requires original Work")); }
            if !retained_clone_grant_admits(effect.grant(),demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(work)? { return Err(ValueError::invariant("inverse empty output clear exceeded original Work")); }
            *self.output = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("inverse output clear retains original Work") }
    }
    pub(crate) fn producer_transfer_demand() -> Result<RetirementDemand,ValueError> { OriginalEffectAuthority::<InverseProducer>::producer_transfer_demand() }
    pub(crate) fn transfer_producer(&mut self, mutation: RetainedCloneRef<'_,CreateNode>, output: &mut Option<InverseProducer>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError> {
        if self.selected.is_some() || self.birth.is_some() || self.frame.phase() != NativeReceivingEffectPhase::Empty || self.output.is_some() || self.authority.as_ref().is_some_and(|authority| authority.inspect(|producer| !producer.output_close.is_empty())) { return RetainedWorkOutcome { result: Err(ValueError::invariant("inverse receiver still owns an action or output")), work: 0 }; }
        let context = Call { mutation, body: 0, maximum: 0, source: effect.work_source_turn(), original: None, output: &mut self.output, action: Action::Advance };
        OriginalEffectAuthority::<InverseProducer>::transfer_producer(&mut self.authority,&context,output,effect)
    }
    pub(crate) fn advance(&mut self, mutation: RetainedCloneRef<'_,CreateNode>, body: usize, maximum: u64, grant: RetainedCloneGrant, control: &mut NativeDecodeControl<'_>) -> Result<RetainedCloneStep,NativeReceivingFailure> {
        self.last_work = 0;
        if !self.cancel_requested && self.selected.is_none() && self.birth.is_none() && self.output.is_some() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let cancel_requested = self.cancel_requested;
        let output_present = self.output.is_some();
        let authority = self.authority.as_mut().ok_or_else(|| ValueError::invariant("inverse producer is absent"))?;
        if cancel_requested && self.selected.is_none() && self.birth.is_none() && authority.inspect(|producer| producer.cursor.terminal_is_empty() && producer.source.is_none() && producer.output_close.is_empty()) { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.birth.is_some() || (self.selected.is_none() && authority.inspect(|producer| if !producer.output_close.is_empty() { producer.output_close.requires_original_birth() } else if producer.cursor.cancellation_started() { producer.cursor.cancellation_requires_original_birth() } else { producer.cursor.advance_requires_original_birth() })) {
            let birth = match self.birth {
                Some(birth) => {
                    if birth.source != mutation.reference_identity() || birth.body != body || birth.maximum != maximum { return Err(ValueError::invariant("inverse birth recovery changed its source or quote").into()); }
                    birth
                }
                None => {
                    let action = authority.inspect(|producer| if !producer.output_close.is_empty() { Action::RetireOutput } else if producer.cursor.cancellation_started() { Action::Cancel } else { Action::Advance });
                    let (demand,work) = authority.inspect(|producer| match action {
                        Action::RetireOutput => Ok((producer.output_close.next_owner_demands::<Rows>(output_present,&None,body)?,producer.output_close.next_owner_work::<Rows>(output_present,&None,body)?)),
                        Action::Cancel => producer.cursor.cancellation_original_birth_demand(body),
                        _ => producer.cursor.advance_demand(mutation,body,maximum),
                    })?;
                    if !retained_clone_grant_admits(grant,demand) || work > maximum { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    let birth = Selection { action, demand, work, body, maximum, source: mutation.reference_identity(), controlled: true };
                    self.birth = Some(birth);
                    birth
                }
            };
            if !retained_clone_grant_admits(grant,birth.demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let actual = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: birth.demand.copy_bytes, maximum_capacity_bytes: birth.demand.capacity_bytes, maximum_release_bytes: birth.demand.release_bytes, maximum_depth: birth.demand.depth };
            let poll = control.with_retirement(actual, |funding| funding.with_original_close(|original| {
                let source = original.original_work().binding_identity()?.source_turn();
                let mut call = Call { mutation, body: birth.body, maximum: birth.maximum, source, original: None, output: &mut self.output, action: birth.action };
                original.with_work_limit(birth.work, |loan| authority.drive_original_birth(&mut call,loan,actual))?
            }))?;
            return match poll {
                RetainedWorkPoll::Pending { work } => {
                    let performed = u64::try_from(work).map_err(|_| ValueError::invariant("inverse birth Work overflow"))?;
                    let remaining = birth.work.checked_sub(performed).ok_or_else(|| ValueError::invariant("inverse birth exceeded its original Work quote"))?;
                    self.birth.as_mut().expect("retained inverse birth").work = remaining;
                    self.last_work = performed;
                    Ok(RetainedCloneStep::Progress(Default::default()))
                }
                RetainedWorkPoll::Complete(turn) => { self.birth = None; self.last_work = u64::try_from(turn.work).unwrap_or(u64::MAX); turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(NativeReceivingFailure::from) }
            };
        }
        let selected = match self.selected {
            Some(selected) => {
                if selected.source != mutation.reference_identity() || selected.body != body || selected.maximum != maximum { return Err(ValueError::invariant("inverse receiving recovery changed its source or quote").into()); }
                selected
            }
            None => {
                let action = authority.inspect(|producer| {
                    if producer.source.is_none() { Action::CaptureSource }
                    else if cancel_requested && (output_present || !producer.output_close.is_empty()) { Action::RetireOutput }
                    else if cancel_requested { if producer.cursor.terminal_is_empty() { Action::ClearSource } else if producer.cursor.cancellation_started() { Action::Cancel } else { Action::BeginCancel } }
                    else if producer.cursor.take_demand().is_ok() { Action::Take } else { Action::Advance }
                });
                let (demand,work) = authority.inspect(|producer| match action {
                    Action::CaptureSource => Ok(source_capture_demand()),
                    Action::ClearSource => Ok(source_clear_demand()),
                    Action::Advance => producer.cursor.advance_demand(mutation,body,maximum),
                    Action::Take => producer.cursor.take_demand(),
                    Action::RetireOutput => Ok((producer.output_close.next_owner_demands::<Rows>(output_present,&None,body)?,producer.output_close.next_owner_work::<Rows>(output_present,&None,body)?)),
                    Action::BeginCancel => producer.cursor.begin_cancellation_demand(),
                    Action::Cancel => producer.cursor.cancellation_demand(body),
                })?;
                if !retained_clone_grant_admits(grant,demand) || work > maximum { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let controlled = authority.inspect(|producer| match action { Action::Advance => producer.cursor.advance_requires_original_control(), Action::Cancel => producer.cursor.cancellation_requires_original_control(), Action::RetireOutput => producer.output_close.requires_original_control(), _ => false });
                let selected = Selection { action, demand, work, body, maximum, source: mutation.reference_identity(), controlled };
                self.selected = Some(selected);
                selected
            }
        };
        let poll = control.receive_original_effect(selected.demand,selected.work,&mut self.frame,authority,|control,effect,authority,action| {
            if selected.controlled {
                control.with_retirement(effect.grant(), |funding| funding.with_original_close(|original| {
                    let source = effect.work_source_turn();
                    let mut call = Call { mutation, body: selected.body, maximum: selected.maximum, source, original: Some(original), output: &mut self.output, action: selected.action };
                    authority.drive(&mut call,effect,action)
                }))
            } else {
                let mut call = Call { mutation, body: selected.body, maximum: selected.maximum, source: effect.work_source_turn(), original: None, output: &mut self.output, action: selected.action };
                authority.drive(&mut call,effect,action)
            }
        })?;
        match poll {
            NativeReceivingEffectPoll::Pending { work } => { self.last_work = u64::try_from(work).unwrap_or(u64::MAX); Ok(RetainedCloneStep::Progress(Default::default())) }
            NativeReceivingEffectPoll::Complete(turn) => {
                self.last_work = u64::try_from(turn.work).unwrap_or(u64::MAX);
                self.selected = None;
                turn.result.map(|step| if matches!(selected.action,Action::CaptureSource|Action::Advance|Action::RetireOutput|Action::BeginCancel|Action::Cancel|Action::ClearSource) { RetainedCloneStep::Progress(step.progress()) } else { step }).map_err(NativeReceivingFailure::from)
            }
        }
    }
}

impl Drop for InverseReceiving {
    fn drop(&mut self) {
        let empty = self.authority.is_none() && self.output.is_none() && self.selected.is_none() && self.birth.is_none() && self.frame.phase() == NativeReceivingEffectPhase::Empty;
        assert!(std::thread::panicking() || empty, "inverse receiving abandoned original ownership");
        if empty { unsafe { ManuallyDrop::drop(&mut self.authority); ManuallyDrop::drop(&mut self.output); } }
    }
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
