//! 🏷️ Typed literal inverses retain only their original native identifier ownership.

use crate::standards::v1::subsets::any::schema::preparation::native_preparation_child::{controlled_step, cursor_advance, cursor_retire, cursor_retire_demand, cursor_taken, edit_progress, edit_step, list_reserve, pay, settled_step};
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, RetirementPollExit};
use semio_framework_value::retained_clone::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity, OriginalEffectReply, OriginalEffectReplyComplete, OriginalWorkBindingIdentity};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use semio_framework_value::{ValueError, ValueRefusalKind, paged::PagedUtf8, retirement::controlled::ControlledRetirement, retained_clone::{RetainedClone, RetainedCloneBinding, RetainedCloneCursor, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}};
use semio_framework_value_persistent::list::PagedList;
use std::{mem::{ManuallyDrop, size_of}, ops::{Deref, DerefMut}};

#[path = "♻️cancel/🦀️.rs"]
mod cancellation;

pub trait Puzzle2dLiteralIdInverse: Send + Sync { fn inverse_id(&self) -> &PagedUtf8<{usize::MAX}>; fn inverse_payload(id: PagedUtf8<{usize::MAX}>) -> Puzzle2dMutation; }

impl Puzzle2dLiteralIdInverse for crate::standards::v1::subsets::any::schema::mutations::CreateNode {
    fn inverse_id(&self) -> &PagedUtf8<{usize::MAX}> { &self.node.id }
    fn inverse_payload(id: PagedUtf8<{usize::MAX}>) -> Puzzle2dMutation { Puzzle2dMutation::DeleteNode(crate::standards::v1::subsets::any::schema::mutations::delete_node::DeleteNode { id }) }
}

impl Puzzle2dLiteralIdInverse for crate::standards::v1::subsets::any::schema::mutations::ConnectHandles {
    fn inverse_id(&self) -> &PagedUtf8<{usize::MAX}> { &self.id }
    fn inverse_payload(id: PagedUtf8<{usize::MAX}>) -> Puzzle2dMutation { Puzzle2dMutation::DisconnectHandles(crate::standards::v1::subsets::any::schema::mutations::disconnect_handles::DisconnectHandles { id }) }
}

pub struct Puzzle2dLiteralIdInverseCursor<M: Puzzle2dLiteralIdInverse> { state: ManuallyDrop<Puzzle2dLiteralIdInverseState>, marker: std::marker::PhantomData<M> }

/// 🧺️ Holds the literal payload and each of its sequential controlled closes in one shared slot.
#[doc(hidden)]
pub enum Puzzle2dLiteralIdInverseHeld { Empty, Payload(Puzzle2dMutation), PayloadClose(ControlledRetirement<Puzzle2dMutation>), InverseClose(ControlledRetirement<PagedList<Puzzle2dMutation, {usize::MAX}>>) }

#[doc(hidden)]
pub struct Puzzle2dLiteralIdInverseState {
    mutation: Option<RetainedCloneBinding>,
    identifier: <PagedUtf8<{usize::MAX}> as RetainedClone>::Cursor,
    identifier_output: Option<PagedUtf8<{usize::MAX}>>,
    pending: Option<(OriginalEffectInvocationIdentity, u8, (u64, usize, usize, usize), usize, u64, RetainedCloneGrant, OriginalWorkBindingIdentity, Option<(semio_framework_value::retained_clone::NativeAllocationIdentity, Option<u64>, OriginalWorkBindingIdentity)>)>,
    take_reply: Option<Result<RetainedCloneStep, ValueError>>,
    cancel_route: Option<cancellation::CancellationRoute>,
    inverse: PagedList<Puzzle2dMutation, {usize::MAX}>,
    held: Puzzle2dLiteralIdInverseHeld,
    phase: u8,
    closing: bool,
}

impl<M: Puzzle2dLiteralIdInverse> Deref for Puzzle2dLiteralIdInverseCursor<M> { type Target = Puzzle2dLiteralIdInverseState; fn deref(&self) -> &Self::Target { &self.state } }
impl<M: Puzzle2dLiteralIdInverse> DerefMut for Puzzle2dLiteralIdInverseCursor<M> { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.state } }

impl<M: Puzzle2dLiteralIdInverse> Default for Puzzle2dLiteralIdInverseCursor<M> {
    fn default() -> Self { Self { state: ManuallyDrop::new(Puzzle2dLiteralIdInverseState { mutation: None, identifier: PagedUtf8::retained_clone_cursor(), identifier_output: None, pending: None, take_reply: None, cancel_route: None, inverse: PagedList::default(), held: Puzzle2dLiteralIdInverseHeld::Empty, phase: 0, closing: false }), marker: std::marker::PhantomData } }
}

impl<M: Puzzle2dLiteralIdInverse> Puzzle2dLiteralIdInverseCursor<M> {
    pub fn advance_demand(&self,mutation:RetainedCloneRef<'_,M>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing || self.phase==6 || self.pending.is_some() {return Err(refusal("literal inverse is closing, spent or awaiting recovery"));}
        if let Some(demand)=mutation.binding_demand(&self.mutation)? {return Ok((demand,mutation.binding_work_demand(&self.mutation)?));}
        let fixed=|bytes| (RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},1);
        match self.phase {
            0=>{let selected=self.identifier.advance_selection(mutation.project(1,M::inverse_id),body,maximum)?;Ok((selected.demand(),selected.work()))},
            1=>{let mut demand=self.identifier.take_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<PagedUtf8<{usize::MAX}>>>()+size_of::<Puzzle2dLiteralIdInverseHeld>()+size_of::<u8>()).ok_or_else(||refusal("literal inverse take copy overflow"))?;Ok((demand,self.identifier.take_work_demand()?.checked_add(1).ok_or_else(||refusal("literal inverse take work overflow"))?))},
            2=>Ok((cursor_retire_demand(&self.identifier,body)?,if self.identifier.terminal_is_empty(){0}else if self.identifier.close_started(){self.identifier.close_work_demand(body)?}else{self.identifier.begin_close_work_demand()?})),
            3 if !self.inverse.has_reserved_slot()=>Ok((RetirementDemand{copy_bytes:self.inverse.next_capacity_copy_byte_demand(usize::MAX).map_err(ValueError::from)?,capacity_bytes:self.inverse.next_capacity_allocation_bytes(usize::MAX).map_err(ValueError::from)?.unwrap_or(0),release_bytes:0,depth:self.inverse.next_capacity_depth_demand(usize::MAX).map_err(ValueError::from)?},self.inverse.reserve_one_work_demand().map_err(ValueError::from)?)),
            3=>Ok(fixed(size_of::<Puzzle2dMutation>())),
            4=>Ok(fixed(size_of::<u8>())),
            5=>Ok((RetirementDemand{depth:1,..Default::default()},0)),
            _=>Err(refusal("literal inverse has an unknown ownership phase")),
        }
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn advance(&mut self, mutation: RetainedCloneRef<'_, M>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.advance_sync(mutation, body, effect) }

    fn advance_sync(&mut self, mutation: RetainedCloneRef<'_, M>, body:usize,effect:&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant=effect.grant();
        if self.closing || self.phase == 6 || self.pending.is_some() { return Err(refusal("literal inverse is closing, spent or awaiting recovery")); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if let Some(progress)=mutation.bind(&mut self.mutation,effect).result?{return Ok(RetainedCloneStep::Progress(progress))}
        match self.phase {
            0 => {
                let step = cursor_advance(&mut self.identifier,mutation.project(1, M::inverse_id),body,effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 1; }
                Ok(RetainedCloneStep::Progress(step.progress()))
            }
            1 => {
                if grant.maximum_copy_bytes < size_of::<Puzzle2dMutation>() { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let id=match cursor_taken(&mut self.identifier,effect)?{Some(owner)=>owner,None=>return Ok(RetainedCloneStep::Progress(Default::default()))};
                self.held = Puzzle2dLiteralIdInverseHeld::Payload(M::inverse_payload(id));
                
                self.phase = 2;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Puzzle2dMutation>(), retained_capacity_bytes: 0, released_bytes: 0 }))
            }
            2 => {
                let step=cursor_retire(&mut self.identifier,effect)?;
                if self.identifier.terminal_is_empty() { self.phase = 3; }
                Ok(RetainedCloneStep::Progress(step.progress()))
            }
            3 => {
                if !self.inverse.has_reserved_slot() { let Some(progress)=list_reserve(&mut self.inverse,effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); }; return Ok(RetainedCloneStep::Progress(progress)); }
                if grant.maximum_copy_bytes < size_of::<Puzzle2dMutation>()||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let operation = match std::mem::replace(&mut self.held, Puzzle2dLiteralIdInverseHeld::Empty) { Puzzle2dLiteralIdInverseHeld::Payload(operation) => operation, other => { self.held = other; return Err(refusal("literal inverse lost its literal payload")); } };
                if let Err(payload) = self.inverse.push_reserved(operation) { self.held = Puzzle2dLiteralIdInverseHeld::Payload(payload); return Err(refusal("literal inverse lost its admitted page")); }
                self.phase = 4;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Puzzle2dMutation>(), retained_capacity_bytes: 0, released_bytes: 0 }))
            }
            4 => {
                if grant.maximum_copy_bytes < size_of::<u8>()||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.phase = 5;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), retained_capacity_bytes: 0 , released_bytes: 0 }))
            }
            5 => Ok(RetainedCloneStep::Complete(Default::default())),
            _ => Err(refusal("literal inverse has an unknown ownership phase")),
        }
    }

    /// 📥️ Begins one inverse turn with a caller-owned reply that can remain pending.
    pub fn advance_into<'r>(&mut self, mutation: RetainedCloneRef<'_, M>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.advance_reply(mutation, body, maximum, None, effect, reply, false)
    }

    /// 🔁️ Resumes the same pending inverse turn and its resident identifier output.
    pub fn recover_advance_into<'r>(&mut self, mutation: RetainedCloneRef<'_, M>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.advance_reply(mutation, body, maximum, None, effect, reply, true)
    }

    /// 🪢️ Borrows the caller’s original retirement loan for a selected identifier close.
    pub fn advance_original_into<'r>(&mut self, mutation: RetainedCloneRef<'_, M>, body: usize, maximum: u64, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.advance_reply(mutation, body, maximum, Some(original), effect, reply, false)
    }

    /// 🔁️ Resumes the selected identifier close under the same original retirement loan.
    pub fn recover_advance_original_into<'r>(&mut self, mutation: RetainedCloneRef<'_, M>, body: usize, maximum: u64, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.advance_reply(mutation, body, maximum, Some(original), effect, reply, true)
    }

    /// 🪪️ Checks the original mutation without changing the existing binding.
    pub fn authenticate(&self, mutation: RetainedCloneRef<'_, M>) -> Result<(), ValueError> { mutation.binding_demand(&self.mutation).map(|_| ()) }

    pub fn advance_pending(&self) -> bool { self.pending.is_some() }
    pub fn advance_requires_original_birth(&self) -> bool { self.phase == 2 && self.identifier.close_started() && self.identifier.requires_original_birth() }
    pub fn advance_requires_original_control(&self) -> bool { self.phase == 2 && self.identifier.close_started() && self.identifier.requires_original_control() }

    /// 🌱️ Continues the selected clone-retirement birth through the same original loan.
    pub fn advance_original_birth_step(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if self.phase != 2 || !self.identifier.close_started() || self.pending.is_some() { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(refusal("literal inverse has no selected original clone birth").into()), work: 0 }); }
        self.identifier.close_original_birth_step(original, grant)
    }

    fn advance_reply<'r>(&mut self, mutation: RetainedCloneRef<'_, M>, body: usize, maximum: u64, mut original: Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if self.closing || self.phase == 6 { return Err(refusal("literal inverse is closing or spent")); }
        let invocation = effect.invocation().ok_or_else(|| refusal("literal inverse requires its original invocation"))?;
        let expected = if recover { OriginalEffectCallbackMode::Recover } else { OriginalEffectCallbackMode::Receive };
        if invocation.mode() != expected { return Err(refusal("literal inverse changed its invocation mode")); }
        let work = OriginalWorkBindingIdentity::from_effect(effect);
        if original.is_some() && self.phase != 2 { return Err(refusal("literal inverse retirement loan is not selected")); }
        let loan = match original.as_deref_mut() {
            Some(loan) => { let binding = loan.original_work().binding_identity()?; if !binding.matches_effect(effect) { return Err(refusal("literal inverse retirement loan changed original Work")); } Some((loan.ledger_identity(), loan.retirement_recipient_identity(), binding)) },
            None => None,
        };
        let key = (invocation.identity(), self.phase, mutation.reference_identity(), body, maximum, effect.grant(), work, loan);
        if recover {
            if self.pending != Some(key) { return Err(refusal("literal inverse recovery changed its pending action")); }
            if mutation.binding_demand(&self.mutation)?.is_some() { return Err(refusal("literal inverse recovery lost its source binding")); }
        } else {
            if self.pending.is_some() || self.take_reply.is_some() { return Err(refusal("literal inverse pending action requires recovery")); }
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
            if let Some(progress) = mutation.bind(&mut self.mutation, effect).result? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress)))); }
        }
        match self.phase {
            0 => {
                let state = &mut *self.state;
                let phase = &mut state.phase;
                let mut scope = reply.progress().scope_mapped(&mut state.pending, key, |result| { if matches!(&result, Ok(RetainedCloneStep::Complete(_))) { *phase = 1; } result })?;
                let token = scope.borrow()?;
                drop(if recover { state.identifier.recover_advance_into(mutation.project(1, M::inverse_id), body, maximum, effect, token) } else { state.identifier.advance_into(mutation.project(1, M::inverse_id), body, maximum, effect, token) }?);
                Ok(scope.forwarded())
            }
            1 => {
                if !recover && effect.grant().maximum_copy_bytes < size_of::<Puzzle2dMutation>() { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
                let state = &mut *self.state;
                let mut scope = reply.progress().scope(&mut state.pending, key)?;
                if state.take_reply.is_none() {
                    let token = OriginalEffectReply::borrow(&mut state.take_reply)?;
                    drop(if recover { state.identifier.recover_take(&mut state.identifier_output, effect, token) } else { state.identifier.take(&mut state.identifier_output, effect, token) }?);
                }
                if state.take_reply.as_ref().is_some_and(Result::is_ok) && state.identifier_output.is_some() {
                    if effect.remaining_work_units()? == 0 { drop(scope.borrow()?.pending()); return Ok(scope.forwarded()); }
                    if !effect.performed(1)? { return Err(refusal("literal inverse payload handoff exceeded Work")); }
                }
                if let Some(result) = state.take_reply.take() {
                    let result = result.map(|step| {
                        let mut progress = step.progress();
                        if let Some(id) = state.identifier_output.take() {
                            state.held = Puzzle2dLiteralIdInverseHeld::Payload(M::inverse_payload(id));
                            state.phase = 2;
                            progress.copied_items = progress.copied_items.max(1);
                            progress.copied_bytes += size_of::<Option<PagedUtf8<{usize::MAX}>>>() + size_of::<Puzzle2dLiteralIdInverseHeld>() + size_of::<u8>();
                        }
                        RetainedCloneStep::Progress(progress)
                    }).map_err(OriginalRetirementFailure::from);
                    drop(scope.borrow()?.complete(result));
                } else { drop(scope.borrow()?.pending()); }
                Ok(scope.forwarded())
            }
            2 => {
                if !recover && self.identifier.terminal_is_empty() { self.phase = 3; return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
                if !self.identifier.close_started() {
                    if recover { return Err(refusal("literal inverse recovery lost its clone close")); }
                    let result = self.identifier.begin_close_paid(effect).result.map(RetainedCloneStep::Progress).map_err(OriginalRetirementFailure::from);
                    return Ok(reply.complete(result));
                }
                let state = &mut *self.state;
                if state.identifier.requires_original_birth() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "literal inverse clone birth requires its original birth step")); }
                let controlled = state.identifier.requires_original_control();
                if controlled != original.is_some() { return Err(refusal("literal inverse clone close has the wrong original retirement loan")); }
                let mut scope = reply.progress().scope(&mut state.pending, key)?;
                let token = scope.borrow()?;
                drop(match original.as_deref_mut() {
                    Some(loan) => if recover { state.identifier.recover_close_original_into(loan, body, effect, token) } else { state.identifier.close_original_into(loan, body, effect, token) },
                    None => if recover { state.identifier.recover_close_into(body, effect, token) } else { state.identifier.close_into(body, effect, token) },
                }?);
                if scope.is_recorded() && state.identifier.terminal_is_empty() { state.phase = 3; }
                Ok(scope.forwarded())
            }
            3 if !self.inverse.has_reserved_slot() => {
                use semio_framework_value_persistent::list::{PagedListReservationFailure, PagedListReservationOutcome};
                let result = match self.inverse.reserve_one_funded(effect).result {
                    Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(Default::default())),
                    Ok(PagedListReservationOutcome::Ready(progress)) => Ok(RetainedCloneStep::Progress(progress)),
                    Err(PagedListReservationFailure::Work(error)) => Err(error.into()),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                        let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                        Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "literal inverse page reservation failed").with_retained_progress(progress).into())
                    }
                };
                Ok(reply.complete(result))
            }
            _ => {
                if recover { return Err(refusal("literal inverse has no pending scalar action")); }
                Ok(reply.complete(self.advance_sync(mutation, body, effect).map_err(OriginalRetirementFailure::from)))
            }
        }
    }

    /// ⛽️ Quotes the original one-row list and destination header transfer.
    pub fn take_demand(&self) -> Result<(RetirementDemand,u64),ValueError> {
        if self.closing || self.pending.is_some() || self.phase != 5 { return Err(refusal("literal inverse is not ready to transfer")); }
        Ok((RetirementDemand { copy_bytes: size_of::<PagedList<Puzzle2dMutation,{usize::MAX}>>() + size_of::<Option<PagedList<Puzzle2dMutation,{usize::MAX}>>>() + size_of::<u8>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers the one original paged inverse into its vacant resident recipient.
    pub fn take_into<'r>(&mut self, output: &mut Option<PagedList<Puzzle2dMutation,{usize::MAX}>>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r,RetainedCloneStep,ValueError>) -> Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> {
        let result = (|| {
            if output.is_some() { return Err(refusal("literal inverse recipient is occupied")); }
            let (demand,work) = self.take_demand()?;
            if effect.work_source_turn().is_none() { return Err(refusal("literal inverse transfer requires original Work")); }
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = Some(std::mem::take(&mut self.inverse));
            self.phase = 6;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        Ok(reply.complete(result))
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn take(&mut self) -> Option<PagedList<Puzzle2dMutation, {usize::MAX}>> { if self.closing || self.pending.is_some() || self.phase != 5 { return None; } self.phase = 6; Some(std::mem::take(&mut self.inverse)) }
    #[cfg(any(test, feature = "testkit"))]
    pub fn begin_close(&mut self) -> bool { if self.pending.is_some() || self.cancel_route.is_some() { return false; } self.closing = true; true }

    pub fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        if !self.identifier.terminal_is_empty() { return cursor_retire_demand(&self.identifier,0).map(|demand| demand.copy_bytes); }
        if self.identifier_output.is_some() { return Ok(size_of::<Option<PagedUtf8<{usize::MAX}>>>() + size_of::<Puzzle2dLiteralIdInverseHeld>()); }
        match &self.held { Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) => return owner.next_copy_byte_demand(), Puzzle2dLiteralIdInverseHeld::Payload(_) => return Ok(size_of::<Puzzle2dMutation>()), Puzzle2dLiteralIdInverseHeld::InverseClose(owner) => return owner.next_copy_byte_demand(), Puzzle2dLiteralIdInverseHeld::Empty => {} }
        if !self.inverse.terminal_is_empty() { return Ok(size_of::<PagedList<Puzzle2dMutation,{usize::MAX}>>()); }
        RetainedCloneBinding::copy_demand(&self.mutation)
    }
    pub fn next_close_capacity_byte_demand(&self, body:usize) -> Result<usize, ValueError> {
        if !self.identifier.terminal_is_empty() { return cursor_retire_demand(&self.identifier,body).map(|demand| demand.capacity_bytes); }
        if self.identifier_output.is_some() { return Ok(0); }
        match &self.held { Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) => return owner.next_capacity_byte_demand(body), Puzzle2dLiteralIdInverseHeld::Payload(_) => return Ok(0), Puzzle2dLiteralIdInverseHeld::InverseClose(owner) => return owner.next_capacity_byte_demand(body), Puzzle2dLiteralIdInverseHeld::Empty => {} }
        if !self.inverse.terminal_is_empty() { return Ok(0); }
        RetainedCloneBinding::capacity_demand(&self.mutation,body)
    }
    pub fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        if !self.identifier.terminal_is_empty() { return cursor_retire_demand(&self.identifier,0).map(|demand| demand.release_bytes); }
        if self.identifier_output.is_some() { return Ok(0); }
        match &self.held { Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) => return owner.next_release_byte_demand(), Puzzle2dLiteralIdInverseHeld::Payload(_) => return Ok(0), Puzzle2dLiteralIdInverseHeld::InverseClose(owner) => return owner.next_release_byte_demand(), Puzzle2dLiteralIdInverseHeld::Empty => {} }
        if !self.inverse.terminal_is_empty() { return Ok(0); }
        RetainedCloneBinding::release_demand(&self.mutation)
    }
    pub fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        if !self.identifier.terminal_is_empty() { return cursor_retire_demand(&self.identifier,0).map(|demand| demand.depth); }
        if self.identifier_output.is_some() { return Ok(1); }
        match &self.held { Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) => return owner.next_depth_demand(), Puzzle2dLiteralIdInverseHeld::Payload(_) => return Ok(1), Puzzle2dLiteralIdInverseHeld::InverseClose(owner) => return owner.next_depth_demand(), Puzzle2dLiteralIdInverseHeld::Empty => {} }
        if !self.inverse.terminal_is_empty() { return Ok(1); }
        RetainedCloneBinding::depth_demand(&self.mutation)
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let result=self.close_stepped(effect);RetirementPollExit::settle(effect,result)}
    #[cfg(any(test, feature = "testkit"))]
    fn close_stepped(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
        let grant=effect.grant();
        if !self.closing || self.pending.is_some() { return Err(refusal("literal inverse closure requires pending recovery").into()); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !self.identifier.terminal_is_empty() { return Ok(RetainedCloneStep::Progress(cursor_retire(&mut self.identifier,effect)?.progress())); }
        if self.identifier_output.is_some() {
            let bytes = size_of::<Option<PagedUtf8<{usize::MAX}>>>() + size_of::<Puzzle2dLiteralIdInverseHeld>();
            if grant.maximum_copy_bytes < bytes || !pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let id = self.identifier_output.take().expect("retained inverse identifier");
            self.held = Puzzle2dLiteralIdInverseHeld::Payload(M::inverse_payload(id));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
        }
        match &mut self.held {
            Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) => {
                let step = controlled_step(owner,effect)?;
                if owner.terminal_is_empty() { self.held = Puzzle2dLiteralIdInverseHeld::Empty; }
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            Puzzle2dLiteralIdInverseHeld::InverseClose(owner) => {
                let step = controlled_step(owner,effect)?;
                if owner.terminal_is_empty() { self.held = Puzzle2dLiteralIdInverseHeld::Empty; }
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            Puzzle2dLiteralIdInverseHeld::Payload(_) => {
                if grant.maximum_copy_bytes < size_of::<Puzzle2dMutation>()||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let Puzzle2dLiteralIdInverseHeld::Payload(payload) = std::mem::replace(&mut self.held, Puzzle2dLiteralIdInverseHeld::Empty) else { unreachable!("payload slot checked") };
                match ControlledRetirement::new(payload) { Ok(owner) => self.held = Puzzle2dLiteralIdInverseHeld::PayloadClose(owner), Err((error, owner)) => { self.held = Puzzle2dLiteralIdInverseHeld::Payload(owner); return Err(error.into()); } }
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Puzzle2dMutation>(), retained_capacity_bytes: 0, released_bytes: 0 }));
            }
            Puzzle2dLiteralIdInverseHeld::Empty => {}
        }
        if !self.inverse.terminal_is_empty() {
            if grant.maximum_copy_bytes < size_of::<PagedList<Puzzle2dMutation, {usize::MAX}>>()||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            match ControlledRetirement::new(std::mem::take(&mut self.inverse)) { Ok(owner) => self.held = Puzzle2dLiteralIdInverseHeld::InverseClose(owner), Err((error, owner)) => { self.inverse = owner; return Err(error.into()); } }
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<PagedList<Puzzle2dMutation, {usize::MAX}>>(), retained_capacity_bytes: 0 , released_bytes: 0 }));
        }
        let step = RetirementPollExit::resume(RetainedCloneBinding::close_one(&mut self.mutation,grant.maximum_copy_bytes,effect))?;
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(step.progress()) } else { RetainedCloneStep::Progress(step.progress()) })
    }

    pub fn terminal_is_empty(&self) -> bool { self.closing && self.pending.is_none() && self.cancel_route.is_none() && self.take_reply.is_none() && self.identifier_output.is_none() && self.identifier.terminal_is_empty() && matches!(self.held, Puzzle2dLiteralIdInverseHeld::Empty) && self.inverse.terminal_is_empty() && self.mutation.is_none() }
}

impl<M: Puzzle2dLiteralIdInverse> Drop for Puzzle2dLiteralIdInverseCursor<M> {
    fn drop(&mut self) { let empty = self.terminal_is_empty(); assert!(std::thread::panicking() || empty, "literal inverse abandoned before controlled closure"); if empty { unsafe { ManuallyDrop::drop(&mut self.state); } } }
}

fn refusal(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
