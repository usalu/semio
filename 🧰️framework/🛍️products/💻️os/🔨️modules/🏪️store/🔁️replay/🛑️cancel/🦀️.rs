//! 🛑️ Cancellation retains actual replay state until independently granted owners physically close.
use semio_os_store_one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
use crate::lifted_snapshot_read::{ARTIFACT_STORE_UNSCHEDULED_CLOSE_STEPS, ArtifactStoreStringVectorRetirement, ArtifactStoreSupersessionRetirement};
use std::sync::Arc;
use semio_os_spr::command::MutationMessageLedgerRetirement as ArtifactStoreMessageLedgerRetirement;
use crate::{EditReplay, EditReplayResult};
use semio_framework_value::{ErasedSnapshotRetirement, ValueError};
use semio_os_spr::Mutation;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::retirement::frame::admit_retirement_frame as admit_artifact_retirement;
use semio_framework_value_snapshot_read::{artifact_retirement_box_close_step, artifact_retirement_box_demands};
use semio_os_store_command::retire_scratch_operations;
use semio_os_store_projection::retire_shared_projection;
use semio_framework_value::{AuthoringWallet, FactoryAuthority, OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, RetirementPollExit, ValueRefusalKind, retirement::controlled::ControlledRetirement};

impl<P, M: Mutation<P>> EditReplay<P, M> {
    pub fn retirement_started(&self)->bool{self.retiring}
    pub fn begin_retirement(&mut self) { self.retiring = true; }
    pub fn requires_original_control(&self)->bool{if let Some(owner)=self.raw_retirement.as_ref(){return !owner.terminal_is_empty()&&owner.requires_original_control()}if let Some(owner)=self.raw_factory.as_ref(){return !owner.terminal_is_empty()&&owner.requires_original_control()}let original=&*self.original;if let Some(owner)=original.replay_retirement.as_ref(){return owner.requires_original_control()}if original.prefix_message_retirement.is_some()||original.operation_preparation.is_some(){return false}original.operation_retirement.as_ref().is_some_and(|owner|!owner.terminal_is_empty())}
    /// 🛟️ Whether the original replay semantic receiver is still live.
    pub fn pending_receiving_recovery(&self)->bool{self.original.operation_preparation.as_ref().is_some_and(|owner|owner.pending_receiving_recovery())||self.original.operation_retirement.as_ref().is_some_and(|owner|owner.pending_receiving_recovery())}
    /// 📏️ Quotes the original receiving frame before any replacement Work is opened.
    pub fn pending_receiving_demand(&self)->Option<RetirementDemand>{self.original.operation_preparation.as_ref().and_then(|owner|owner.pending_receiving_demand()).or_else(||self.original.operation_retirement.as_ref().and_then(|owner|owner.pending_receiving_demand()))}
    /// 🔁️ Resumes the original semantic receiver on its original native decoder.
    pub fn recover_receiving(&mut self,body:usize,control:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<'_,'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalRetirementFailure>{
        let original=&mut *self.original;
        if let Some(owner)=original.operation_preparation.as_mut().filter(|owner|owner.pending_receiving_recovery()){return owner.recover_receiving(body,control)}
        if let Some(owner)=original.operation_retirement.as_mut().filter(|owner|owner.pending_receiving_recovery()){return owner.recover_receiving(body,control)}
        semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"raw replay has no pending receiving recovery").into()),work:0}
    }
    pub fn cold_authority(&self) -> bool { self.original.operation_preparation_factory.is_none() && self.original.replay_retirement_factory.is_none() }
    pub fn cancel(&mut self) { self.begin_retirement(); }
    fn originals_empty(&self) -> bool {
        let s = &*self.original;
        s.conflict_target.capacity()==0&&s.order.capacity() == 0 && s.schema.capacity() == 0 && s.supersessions.terminal_is_empty() && s.state.is_none() && s.candidate.is_none() && s.edit_messages.terminal_is_empty() && s.edit_inverse.terminal_is_empty() && s.message_settlement.is_none() && s.committed.capacity() == 0 && s.quarantined.capacity() == 0 && s.rebased_inverse.capacity() == 0 && s.replayed.capacity() == 0 && s.outcomes.capacity() == 0 && s.unit_flags.terminal_is_empty() && s.operation_preparation_factory.is_none() && s.operation_preparation.is_none() && s.prepared_operation.is_none() &&s.operation_identity.is_none()&& s.operation_retirement.is_none() && s.operation_message_settlement.is_none() && s.replay_retirement_factory.is_none() && s.replay_retirement.is_none() && s.prefix_message_retirement.is_none() && s.convergence.is_none() && s.recorded.capacity() == 0 && s.drafts.terminal_is_empty() && self.raw_retirement.is_none() && self.raw_factory.is_none()
    }
}

fn charged(effect: &mut RetainedAllocationEffect<'_>, work: u64, result: Result<RetainedCloneStep, ValueError>) -> Result<RetainedCloneStep, RetirementPollExit> { RetirementPollExit::pay(effect, u128::from(work))?; Ok(result?) }
fn unsupported(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::UnsupportedOwner, message) }
fn nested(mut demand: RetirementDemand) -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "raw replay original child depth overflow"))?; Ok(demand) }
fn birth<T>() -> RetirementDemand { RetirementDemand { capacity_bytes: size_of::<T>(), depth: 2, ..Default::default() } }
fn typed_birth<T: semio_framework_value::retirement::RetireOwned>() -> Result<RetirementDemand, ValueError> { if !T::controlled_retirement_supported() { return Err(unsupported("raw replay native metadata has no controlled retirement authority")); } Ok(birth::<ControlledRetirement<T>>()) }
fn admit_typed<T: semio_framework_value::retirement::RetireOwned + Default + Send + 'static>(original: &mut T, slot: &mut Option<Box<dyn ErasedSnapshotRetirement>>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
    typed_birth::<T>()?;
    match admit_artifact_retirement(std::mem::take(original), grant, |owner| ControlledRetirement::new(owner).unwrap_or_else(|_| unreachable!("quoted native retirement authority"))) {
        Ok((owner, progress)) => { *slot = Some(owner); Ok(progress) }
        Err((error, owner)) => { *original = owner; Err(error) }
    }
}

impl<P: 'static, M: Mutation<P> + 'static> EditReplay<P, M> {
    pub fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = self.raw_retirement.as_ref() { return nested(artifact_retirement_box_demands(owner, copy)?); }
        if let Some(owner) = self.raw_factory.as_ref() { return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of_val(&*self.raw_factory),depth:1,..Default::default()})}else{nested(owner.demands(copy)?)}; }
        let s = &*self.original;
        macro_rules! child { ($owner:expr) => {{ let owner = $owner; return nested(RetirementDemand { copy_bytes: owner.next_copy_byte_demand()?, capacity_bytes: owner.next_capacity_byte_demand(copy)?, release_bytes: owner.next_release_byte_demand()?, depth: owner.next_depth_demand()? }); }}; }
        macro_rules! shell { ($slot:expr) => {if $slot.as_ref().is_some_and(|owner|owner.terminal_is_empty()){return Ok(RetirementDemand{copy_bytes:size_of_val(&$slot),depth:1,..Default::default()})}}; }
        shell!(s.replay_retirement);
        if let Some(owner) = s.replay_retirement.as_ref() { child!(owner); }
        shell!(s.prefix_message_retirement);
        if let Some(owner) = s.prefix_message_retirement.as_ref() { return nested(RetirementDemand { copy_bytes: owner.next_copy_byte_demand(), capacity_bytes: 0, release_bytes: owner.next_release_byte_demand()?, depth: owner.next_depth_demand()? }); }
        if s.operation_preparation.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        shell!(s.operation_retirement);
        if let Some(owner) = s.operation_retirement.as_ref() { child!(owner); }
        shell!(s.message_settlement);
        if let Some(owner) = s.message_settlement.as_ref() { return nested(RetirementDemand { copy_bytes: owner.next_close_copy_byte_demand()?, capacity_bytes: 0, release_bytes: owner.next_close_release_byte_demand()?, depth: owner.next_close_depth_demand()? }); }
        shell!(s.operation_message_settlement);
        if let Some(owner) = s.operation_message_settlement.as_ref() { return nested(RetirementDemand { copy_bytes: owner.next_copy_byte_demand()?, capacity_bytes: owner.next_capacity_byte_demand(copy)?, release_bytes: owner.next_release_byte_demand()?, depth: owner.next_depth_demand()? }); }
        if !s.edit_messages.terminal_is_empty() { return nested(RetirementDemand { copy_bytes: s.edit_messages.next_close_copy_byte_demand(), release_bytes: s.edit_messages.next_close_release_byte_demand()?, depth: s.edit_messages.next_close_depth_demand()?, ..Default::default() }); }
        if let Some(owner) = s.prepared_operation.as_ref() { return if prepared::terminal(owner) { Ok(RetirementDemand { copy_bytes:size_of_val(&s.prepared_operation),depth: 1, ..Default::default() }) } else { nested(prepared::demands(owner, s.replay_retirement_factory.as_deref())?) }; }
        if s.state.is_some() || s.candidate.is_some() || !s.recorded.is_empty() || s.convergence.as_ref().is_some_and(|owner| !owner.checkpoints.is_empty()) { return Ok(RetirementDemand { capacity_bytes: s.replay_retirement_factory.as_ref().map_or(0, |factory| factory.snapshot_birth_bytes()), depth: 2, ..Default::default() }); }
        if !s.edit_inverse.terminal_is_empty() { return Ok(RetirementDemand { capacity_bytes: s.replay_retirement_factory.as_ref().map_or(0, |factory| factory.mutations_birth_bytes()), depth: 2, ..Default::default() }); }
        if s.conflict_target.capacity()!=0{return typed_birth::<Vec<String>>();}
        if s.operation_identity.is_some(){return typed_birth::<Option<(semio_os_spr::MutationId,String)>>();}
        if s.schema.capacity() != 0 { return typed_birth::<String>(); }
        if !s.rebased_inverse.is_empty() || !s.outcomes.is_empty() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if s.committed.capacity() != 0 || s.quarantined.capacity() != 0 { return typed_birth::<Vec<String>>(); }
        if s.order.capacity() != 0 { return Ok(birth::<ArtifactStoreStringVectorRetirement>()); }
        if !s.supersessions.terminal_is_empty() { return Ok(birth::<ArtifactStoreSupersessionRetirement>()); }
        if !s.drafts.terminal_is_empty() { return typed_birth::<protocol::HistoryInputDrafts>(); }
        if !s.unit_flags.terminal_is_empty() { return typed_birth::<protocol::HistoryFoldIndex<([u8; 32], usize), bool>>(); }
        if s.replayed.capacity() != 0 { return Ok(birth::<semio_os_spr::command::EditMessageLedgerRetirement>()); }
        let release = if s.rebased_inverse.capacity() != 0 { s.rebased_inverse.capacity() * size_of::<(String, semio_framework_value_persistent::list::PagedList<M, {usize::MAX}>)>() }
        else if s.outcomes.capacity() != 0 { s.outcomes.capacity() * size_of::<protocol::MutationReplayOutcome>() }
        else if s.recorded.capacity() != 0 { s.recorded.capacity() * size_of::<(usize, Arc<P>)>() }
        else if let Some(owner) = s.convergence.as_ref() { owner.checkpoints.capacity() * size_of::<(usize, Arc<P>)>() } else { 0 };
        if release != 0 || s.convergence.is_some() { return Ok(RetirementDemand { release_bytes: release, depth: 1, ..Default::default() }); }
        if s.operation_preparation_factory.is_some() || s.replay_retirement_factory.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        Ok(Default::default())
    }

    /// ⛽️ Quotes the currently selected original close action without inspecting its physical receipt.
    pub fn retirement_work_demand(&self,body:usize)->Result<u64,ValueError>{
        if !self.retiring||self.originals_empty(){return Ok(0)}
        if let Some(owner)=self.raw_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if let Some(owner)=self.raw_factory.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        let original=&*self.original;
        if let Some(owner)=original.replay_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if let Some(owner)=original.prefix_message_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{ErasedSnapshotRetirement::next_computational_work(owner,body)}}
        if original.operation_preparation.is_some(){return Err(unsupported("raw preparation cancellation and owner handoff require distinct work quotes"))}
        if let Some(owner)=original.operation_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if let Some(owner)=original.message_settlement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_close_work_demand()}}
        if let Some(owner)=original.operation_message_settlement.as_ref(){return Ok(if owner.terminal_is_empty(){1}else{owner.next_computational_work()})}
        if !original.edit_messages.terminal_is_empty(){return Ok(original.edit_messages.next_close_work_demand())}
        if let Some(owner)=original.prepared_operation.as_ref(){return if prepared::terminal(owner){Ok(1)}else{Err(unsupported("prepared replay child lacks its original selected-work quote"))}}
        Err(unsupported("raw replay selected owner lacks its original selected-work quote"))
    }
    pub fn close_original_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { let result = self.close_original_inner(effect, None); RetirementPollExit::settle(effect, result) }
    pub fn close_original_step_controlled(&mut self, effect: &mut RetainedAllocationEffect<'_>, control: &mut dyn semio_framework_value::OriginalRetirementControl) -> OriginalRetirementPoll { let result = self.close_original_inner(effect, Some(control)); RetirementPollExit::settle(effect, result) }
    fn close_original_inner(&mut self, effect: &mut RetainedAllocationEffect<'_>, control: Option<&mut dyn semio_framework_value::OriginalRetirementControl>) -> Result<RetainedCloneStep, RetirementPollExit> {
        let grant = effect.grant();
        let idle = RetainedCloneProgress::default();
        if self.pending_receiving_recovery(){return Err(unsupported("raw replay receiving recovery requires its original native decoder").into());}
        if !self.retiring || grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(idle)); }
        if self.originals_empty() { return Ok(RetainedCloneStep::Complete(idle)); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(idle)); }
        if self.requires_original_control()&&control.is_none(){return Err(unsupported("raw semantic retirement requires its original decoding custody").into());}
        if let (Some(task),Some(control))=(self.original.operation_preparation.as_ref(),control.as_ref()){task.validate_retirement_control(&**control)?;}
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
        if self.raw_retirement.is_some() { let poll = match control{Some(control)=>semio_framework_value::close_factory_ticket_controlled(&mut self.raw_retirement,child.maximum_copy_bytes,&mut effect.nested(child),control),None=>artifact_retirement_box_close_step(&mut self.raw_retirement, child.maximum_copy_bytes, &mut effect.nested(child))}; let step = RetirementPollExit::resume(poll)?; return Ok(RetainedCloneStep::Progress(step.progress())); }
        if self.raw_factory.as_ref().is_some_and(FactoryAuthority::terminal_is_empty){self.raw_factory.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..idle}))} if let Some(owner) = self.raw_factory.as_mut() { let step = RetirementPollExit::resume(owner.step(child.maximum_copy_bytes, &mut effect.nested(child)))?; semio_framework_value::retained_clone::admit_retained_clone_close(child, step, owner.terminal_is_empty(), "raw replay original factory")?; return Ok(RetainedCloneStep::Progress(step.progress())); }
        let s = &mut *self.original;
        macro_rules! close_shell { ($slot:expr) => {if $slot.as_ref().is_some_and(|owner|owner.terminal_is_empty()){$slot.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..idle}))}}; }
        macro_rules! close_child { ($slot:expr, $call:expr) => {{ let step: RetainedCloneStep = $call?; let terminal = $slot.as_ref().is_some_and(|owner| owner.terminal_is_empty()); semio_framework_value::retained_clone::admit_retained_clone_close(child, step, terminal, "raw replay retained child")?; return Ok(RetainedCloneStep::Progress(step.progress())); }}; }
        close_shell!(s.replay_retirement);
        if let Some(owner) = s.replay_retirement.as_mut() { close_child!(s.replay_retirement, RetirementPollExit::resume(owner.close_step(child.maximum_copy_bytes, &mut effect.nested(child)))); }
        close_shell!(s.prefix_message_retirement);
        if let Some(owner) = s.prefix_message_retirement.as_mut() { close_child!(s.prefix_message_retirement, { let result = owner.close_step(child); charged(effect, owner.last_turn_work(), result) }); }
        if let Some(owner) = s.operation_preparation.take() { s.operation_retirement = Some(owner.into_retirement()); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..idle })); }
        close_shell!(s.operation_retirement);
        if let Some(owner) = s.operation_retirement.as_mut() { let control=control.ok_or_else(||unsupported("raw semantic retirement requires its original decoding custody"))?;close_child!(s.operation_retirement, RetirementPollExit::resume(owner.close_step(&mut effect.nested(child),control))); }
        close_shell!(s.message_settlement);
        if let Some(owner) = s.message_settlement.as_mut() { close_child!(s.message_settlement, { let result = owner.close_step(child); charged(effect, owner.last_close_work(), result) }); }
        close_shell!(s.operation_message_settlement);
        if let Some(owner) = s.operation_message_settlement.as_mut() { close_child!(s.operation_message_settlement, { let result = owner.close_step(child); charged(effect, owner.last_turn_work(), result) }); }
        if !s.edit_messages.terminal_is_empty() { return Ok(RetainedCloneStep::Progress(s.edit_messages.close_step(&mut effect.nested(child))?)); }
        if let Some(owner) = s.prepared_operation.as_mut() {
            if prepared::terminal(owner) { s.prepared_operation = None; return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1,copied_bytes:demand.copy_bytes, ..idle })); }
            let step = RetirementPollExit::resume(prepared::close(owner, &mut self.raw_retirement, s.replay_retirement_factory.as_deref(), &mut effect.nested(child)))?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child, step, prepared::terminal(owner), "raw replay original prepared fields")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        let snapshot = if let Some(owner) = s.state.take() { Some((0, 0, owner)) } else if let Some(owner) = s.candidate.take() { Some((1, 0, owner)) } else if let Some((position, owner)) = s.recorded.pop() { Some((2, position, owner)) } else { s.convergence.as_mut().and_then(|owner| owner.checkpoints.pop()).map(|(position, owner)| (3, position, owner)) };
        if let Some((lane, position, owner)) = snapshot {
            let Some(factory) = s.replay_retirement_factory.as_ref() else { retire_shared_projection::<P, M>(owner); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..idle })); };
            let mut owner = Some(owner);
            let poll = factory.snapshot(&mut owner, &mut self.raw_retirement, &mut effect.nested(child));
            if let Some(owner) = owner { match lane { 0 => s.state = Some(owner), 1 => s.candidate = Some(owner), 2 => s.recorded.push((position, owner)), _ => s.convergence.as_mut().ok_or_else(|| ValueError::invariant("raw replay convergence vanished"))?.checkpoints.push((position, owner)) } }
            return Ok(RetainedCloneStep::Progress(RetirementPollExit::resume(poll)?.progress()));
        }
        if !s.edit_inverse.terminal_is_empty() {
            let Some(factory) = s.replay_retirement_factory.as_ref() else { retire_scratch_operations::<P, M>(std::mem::take(&mut s.edit_inverse)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..idle })); };
            let mut owners = Some(std::mem::take(&mut s.edit_inverse));
            let poll = factory.mutations(&mut owners, &mut self.raw_retirement, &mut effect.nested(child));
            if let Some(original) = owners { s.edit_inverse = original; }
            return Ok(RetainedCloneStep::Progress(RetirementPollExit::resume(poll)?.progress()));
        }
        if s.conflict_target.capacity()!=0{return admit_typed(&mut s.conflict_target,&mut self.raw_retirement,child).map(RetainedCloneStep::Progress).map_err(RetirementPollExit::from);}
        if s.operation_identity.is_some(){return admit_typed(&mut s.operation_identity,&mut self.raw_retirement,child).map(RetainedCloneStep::Progress).map_err(RetirementPollExit::from);}
        if s.schema.capacity() != 0 { return admit_typed(&mut s.schema, &mut self.raw_retirement, child).map(RetainedCloneStep::Progress).map_err(RetirementPollExit::from); }
        if let Some((id, inverse)) = s.rebased_inverse.pop() { s.schema = id; s.edit_inverse = inverse; return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..idle })); }
        if let Some(outcome) = s.outcomes.pop() { s.prefix_message_retirement = Some(ArtifactStoreMessageLedgerRetirement::from_replay_outcome(outcome)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..idle })); }
        let progress = if s.schema.capacity() != 0 { admit_typed(&mut s.schema, &mut self.raw_retirement, child)? }
        else if s.committed.capacity() != 0 { admit_typed(&mut s.committed, &mut self.raw_retirement, child)? }
        else if s.quarantined.capacity() != 0 { admit_typed(&mut s.quarantined, &mut self.raw_retirement, child)? }
        else if s.order.capacity() != 0 {
            match admit_artifact_retirement(std::mem::replace(&mut s.order, semio_os_vcs::HistoryPageStack::empty()), child, ArtifactStoreStringVectorRetirement::new) { Ok((owner, progress)) => { *self.raw_retirement = Some(owner); progress }, Err((error, original)) => { s.order = original; return Err(error.into()); } }
        } else if !s.supersessions.terminal_is_empty() {
            match admit_artifact_retirement(std::mem::take(&mut s.supersessions), child, ArtifactStoreSupersessionRetirement::new) { Ok((owner, progress)) => { *self.raw_retirement = Some(owner); progress }, Err((error, original)) => { s.supersessions = original; return Err(error.into()); } }
        } else if !s.drafts.terminal_is_empty() { admit_typed(&mut s.drafts, &mut self.raw_retirement, child)? }
        else if !s.unit_flags.terminal_is_empty() { admit_typed(&mut s.unit_flags, &mut self.raw_retirement, child)? }
        else if s.replayed.capacity() != 0 {
            match admit_artifact_retirement(std::mem::take(&mut s.replayed), child, semio_os_spr::command::EditMessageLedgerRetirement::new) { Ok((owner, progress)) => { *self.raw_retirement = Some(owner); progress }, Err((error, original)) => { s.replayed = original; return Err(error.into()); } }
        } else if s.rebased_inverse.capacity() != 0 { drop(std::mem::take(&mut s.rebased_inverse)); RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..idle } }
        else if s.outcomes.capacity() != 0 { drop(std::mem::take(&mut s.outcomes)); RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..idle } }
        else if s.recorded.capacity() != 0 { drop(std::mem::take(&mut s.recorded)); RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..idle } }
        else if s.convergence.is_some() { s.convergence.take(); RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..idle } }
        else {
            let factory: Arc<dyn semio_framework_value::FactoryRetirement> = if let Some(owner) = s.operation_preparation_factory.take() { owner } else { s.replay_retirement_factory.take().expect("quoted original replay issuer") };
            *self.raw_factory = Some(FactoryAuthority::new(factory)); RetainedCloneProgress { copied_items: 1, ..idle }
        };
        if !progress.fits(grant) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "raw replay original close exceeded its unchanged grant").into()); }
        Ok(RetainedCloneStep::Progress(progress))
    }
}

impl<P, M: Mutation<P>> Drop for EditReplay<P, M> {
    fn drop(&mut self) { let empty = self.originals_empty(); assert!(empty || std::thread::panicking(), "raw replay reached Drop while original custody remains attached"); if empty { unsafe { std::mem::ManuallyDrop::drop(&mut self.original); std::mem::ManuallyDrop::drop(&mut self.raw_retirement); std::mem::ManuallyDrop::drop(&mut self.raw_factory); } } }
}

impl<P, M: Mutation<P>> EditReplay<P, M> {
    pub fn terminal_is_empty(&self) -> bool { self.originals_empty() }
}

impl<P: Send + Sync + 'static, M: Mutation<P> + Send + 'static> ErasedSnapshotRetirement for EditReplay<P, M> {
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.retirement_work_demand(body)}
    fn requires_original_control(&self)->bool{EditReplay::requires_original_control(self)}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.retirement_demands(body) }
    fn close_step(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { self.close_original_step(effect) }
    fn close_step_controlled(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>, control: &mut dyn semio_framework_value::OriginalRetirementControl) -> OriginalRetirementPoll { self.close_original_step_controlled(effect, control) }
    fn terminal_is_empty(&self) -> bool { self.originals_empty() }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { Ok(self.retirement_demands(copy)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.depth) }
}

impl<P, M: Mutation<P>> EditReplayResult<P, M> {
    pub fn retirement_started(&self)->bool{self.residual.as_ref().is_some_and(EditReplay::retirement_started)}
    /// 🎟️ The original erased child selected by the finished replay's next retirement turn.
    pub fn selected_retirement_ticket(&mut self) -> Option<&mut (dyn ErasedSnapshotRetirement + 'static)> {
        if !self.outputs_empty() { return None; }
        self.residual.as_mut()?.raw_retirement.as_mut().map(Box::as_mut)
    }
    fn outputs_empty(&self) -> bool {
        let s = &*self.original;
        s.conflict_target.capacity()==0&&s.order.capacity() == 0 && s.supersessions.terminal_is_empty() && s.drafts.terminal_is_empty() && s.state.is_none()
            && s.committed.capacity() == 0 && s.quarantined.capacity() == 0 && s.rebased_inverse.capacity() == 0
            && s.replayed.capacity() == 0 && s.recorded.capacity() == 0 && s.report.outcomes.capacity() == 0 && s.unit_flags.terminal_is_empty()
    }
    pub fn begin_retirement(&mut self) { if let Some(owner) = self.residual.as_mut() { owner.begin_retirement(); } }
    pub fn requires_original_control(&self)->bool{self.outputs_empty()&&self.residual.as_ref().is_some_and(|owner|!owner.originals_empty()&&owner.requires_original_control())}
    pub fn cold_authority(&self) -> bool { self.residual.as_ref().is_none_or(|owner| owner.cold_authority()) }
    pub fn terminal_is_empty(&self) -> bool { self.outputs_empty() && self.residual.is_none() }
}

impl<P: 'static, M: Mutation<P> + 'static> EditReplayResult<P, M> {
    pub fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.outputs_empty() { return Ok(RetirementDemand { copy_bytes:std::mem::size_of::<super::ReplayResultOwnedState<P,M>>(),depth: 1, ..Default::default() }); }
        self.residual.as_ref().map_or(Ok(Default::default()), |owner| if owner.originals_empty() { Ok(RetirementDemand { copy_bytes:size_of::<Option<EditReplay<P,M>>>(),depth: 1, ..Default::default() }) } else { nested(owner.retirement_demands(copy)?) })
    }
    /// ⛽️ Quotes the selected finished-output transfer or its original residual child.
    pub fn retirement_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){return Ok(0)}let owner=self.residual.as_ref().ok_or_else(||unsupported("finished replay retains outputs without its residual"))?;if !owner.retirement_started(){return Ok(0)}if !self.outputs_empty()||owner.originals_empty(){return Ok(1)}owner.retirement_work_demand(body)}
    pub fn close_original_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { let result = self.close_original_inner(effect, None); RetirementPollExit::settle(effect, result) }
    pub fn close_original_step_controlled(&mut self, effect: &mut RetainedAllocationEffect<'_>, control: &mut dyn semio_framework_value::OriginalRetirementControl) -> OriginalRetirementPoll { let result = self.close_original_inner(effect, Some(control)); RetirementPollExit::settle(effect, result) }
    fn close_original_inner(&mut self, effect: &mut RetainedAllocationEffect<'_>, control: Option<&mut dyn semio_framework_value::OriginalRetirementControl>) -> Result<RetainedCloneStep, RetirementPollExit> {
        let grant = effect.grant();
        let idle = RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(idle)); }
        let Some(owner) = self.residual.as_mut() else { return Err(unsupported("finished replay preserves untaken outputs without its original residual").into()); };
        if !owner.retiring || grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(idle)); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(idle)); }
        if !self.outputs_empty() {
            let s = &mut *self.original;
            let r = &mut *self.residual.as_mut().unwrap().original;
            if r.conflict_target.capacity()!=0||r.order.capacity() != 0 || !r.supersessions.terminal_is_empty() || !r.drafts.terminal_is_empty() || r.state.is_some()
                || r.committed.capacity() != 0 || r.quarantined.capacity() != 0 || r.rebased_inverse.capacity() != 0
                || r.replayed.capacity() != 0 || r.recorded.capacity() != 0 || r.outcomes.capacity() != 0 || !r.unit_flags.terminal_is_empty() {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "finished replay original output slots must stay empty until residual handoff").into());
            }
            r.conflict_target=std::mem::take(&mut s.conflict_target);
            r.order = std::mem::replace(&mut s.order, semio_os_vcs::HistoryPageStack::empty());
            r.supersessions = std::mem::take(&mut s.supersessions);
            r.drafts = std::mem::take(&mut s.drafts);
            r.state = s.state.take();
            r.committed = std::mem::take(&mut s.committed);
            r.quarantined = std::mem::take(&mut s.quarantined);
            r.rebased_inverse = std::mem::take(&mut s.rebased_inverse);
            r.replayed = std::mem::take(&mut s.replayed);
            r.recorded = std::mem::take(&mut s.recorded);
            r.outcomes = std::mem::take(&mut s.report.outcomes);
            r.unit_flags = std::mem::take(&mut s.unit_flags);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1,copied_bytes:demand.copy_bytes, ..idle }));
        }
        let owner = self.residual.as_mut().unwrap();
        if owner.originals_empty() { self.residual.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1,copied_bytes:demand.copy_bytes, ..idle })); }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        let step = owner.close_original_inner(&mut effect.nested(child),control)?;
        semio_framework_value::retained_clone::admit_retained_clone_close(child, step, owner.originals_empty(), "finished replay original residual")?;
        Ok(RetainedCloneStep::Progress(step.progress()))
    }
}

impl<P: Send + Sync + 'static, M: Mutation<P> + Send + 'static> ErasedSnapshotRetirement for EditReplayResult<P, M> {
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.retirement_work_demand(body)}
    fn requires_original_control(&self)->bool{EditReplayResult::requires_original_control(self)}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.retirement_demands(body) }
    fn close_step(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { self.close_original_step(effect) }
    fn close_step_controlled(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>, control: &mut dyn semio_framework_value::OriginalRetirementControl) -> OriginalRetirementPoll { self.close_original_step_controlled(effect, control) }
    fn terminal_is_empty(&self) -> bool { EditReplayResult::terminal_is_empty(self) }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { Ok(self.retirement_demands(copy)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.depth) }
}

impl<P, M: Mutation<P>> Drop for EditReplayResult<P, M> {
    fn drop(&mut self) {
        let empty = self.terminal_is_empty();
        assert!(empty || std::thread::panicking(), "finished replay reached Drop while untaken outputs or original residual custody remain");
        if empty { unsafe { std::mem::ManuallyDrop::drop(&mut self.original); std::mem::ManuallyDrop::drop(&mut self.residual); } }
    }
}

/// 🏦️ Finite computational work one unscheduled replay close step may spend.
const ARTIFACT_STORE_UNSCHEDULED_CLOSE_STEP_WORK: u64 = 64;

/// 🧹️ Drives a replay owner no scheduler holds to its terminal-empty witness, granting each axis exactly its quoted demand inside one authored effect per step; a refusal leaks the owner instead of dropping it.
fn retire_unscheduled<T>(mut owner: T, empty: impl Fn(&T) -> bool, demands: impl Fn(&T, usize) -> Result<RetirementDemand, ValueError>, step: impl Fn(&mut T, &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll) -> Result<(), ValueError> {
    let outcome = (|| {
        for _ in 0..ARTIFACT_STORE_UNSCHEDULED_CLOSE_STEPS {
            if empty(&owner) { return Ok(()); }
            let copy = demands(&owner, 0)?.copy_bytes.max(ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES);
            let demand = demands(&owner, copy)?;
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            let mut wallet = AuthoringWallet::new(grant, u128::from(ARTIFACT_STORE_UNSCHEDULED_CLOSE_STEP_WORK));
            let Some((turn, _)) = wallet.run_settled(grant, ARTIFACT_STORE_UNSCHEDULED_CLOSE_STEP_WORK, |effect| step(&mut owner, effect))? else { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "unscheduled replay retirement quote was not admitted")) };
            let receipt = match turn.result { Ok(receipt) => receipt, Err(failure) => { let progress = failure.retained_progress(); let cause = failure.primary().or(failure.work_refusal()).or(failure.receipt_refusal()).map_or_else(|| "unspecified".to_owned(), |cause| cause.message.to_string()); drop(failure); return Err(ValueError::new(ValueRefusalKind::InvariantViolated, format!("unscheduled replay retirement was refused: {cause}")).with_retained_progress(progress)); } };
            semio_framework_value::retained_clone::admit_retained_clone_close(grant, receipt, empty(&owner), "unscheduled replay retirement")?;
        }
        Err(ValueError::literal(ValueRefusalKind::WorkLimit, "unscheduled replay retirement did not reach its terminal-empty witness"))
    })();
    if outcome.is_err() { std::mem::forget(owner); }
    outcome
}

impl<P: 'static, M: Mutation<P> + 'static> EditReplay<P, M> {
    /// 🧹️ Retires a raw replay no scheduler owns from its own quoted demands.
    pub fn retire_unscheduled(mut self) -> Result<(), ValueError> {
        self.begin_retirement();
        retire_unscheduled(self, Self::originals_empty, Self::retirement_demands, Self::close_original_step)
    }
}

impl<P: 'static, M: Mutation<P> + 'static> EditReplayResult<P, M> {
    /// 🧹️ Retires a finished replay's untaken outputs and original residual no scheduler owns from its own quoted demands.
    pub fn retire_unscheduled(mut self) -> Result<(), ValueError> {
        self.begin_retirement();
        retire_unscheduled(self, Self::terminal_is_empty, Self::retirement_demands, Self::close_original_step)
    }
}



use semio_os_spr::command::prepared_retirement as prepared;
