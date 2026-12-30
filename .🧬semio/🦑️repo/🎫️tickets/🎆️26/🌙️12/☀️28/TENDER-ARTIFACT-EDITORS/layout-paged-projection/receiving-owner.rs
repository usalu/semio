//! 🧳️ Persistent typed JSON receiving over the paid natural source.
use super::*;
use crate::receiving_source::LayoutReceivingSource;
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, JsonInputPolicy, OriginalJsonReceiving, original_receiving::JsonTypedOutputBudget};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, DslValue, FactoryAuthority, NativeReceive, OwnedValueRetirementFactory, RetireOwned, OriginalRetirementFailure, native_decoding::{NativeReceivingEffect, NativeReceivingEffectPoll}};
use std::sync::Arc;

type Factory<M> = Arc<dyn ArtifactOwnedValueRetirementFactory<M>>;

/// 📏️ Genuine monotonic input and scheduler work counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NaturalJsonProgress { pub copied_input_bytes: usize, pub completed_work_units: u64 }
/// 🚦️ One externally reportable receiving turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NaturalJsonAdvance { Yield, Progress(NaturalJsonProgress), Ready(NaturalJsonProgress) }

/// ✅️ A bounded validation owner borrowing the receiver's retained typed output.
pub trait NaturalJsonValidation<M: Sync> {
    fn advance(&mut self, value: RetainedCloneRef<'_, M>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
    fn begin_close(&mut self);
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn terminal_is_empty(&self) -> bool;
}
/// 🫙️ Explicitly selects no prehandoff validation.
pub struct NoValidation;
impl<M: Sync> NaturalJsonValidation<M> for NoValidation {
    fn advance(&mut self, _: RetainedCloneRef<'_, M>, _: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Ok(true) }
    fn begin_close(&mut self) {}
    fn close_step(&mut self, _: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Ok(true) }
    fn close_demand(&self, _: usize) -> Result<RetirementDemand, ValueError> { Ok(Default::default()) }
    fn terminal_is_empty(&self) -> bool { true }
}

/// 📦️ Owns original input, receiver, issuer and result through cancellation and handoff.
pub struct NaturalJsonOwner<M: NativeReceive<DslValue> + RetireOwned + Sync + 'static, V: NaturalJsonValidation<M> = NoValidation> {
    source: LayoutReceivingSource,
    factory: Option<Factory<M>>,
    budget: JsonTypedOutputBudget,
    factory_close: Option<FactoryAuthority>,
    receiver: Option<OriginalJsonReceiving<M>>,
    frame: NativeReceivingEffect<OriginalRetirementFailure>,
    selected_close: Option<RetirementDemand>,
    output: Option<M>,
    output_close: RetainedCloneClose,
    projector: for<'a> fn(&'a M) -> &'a dyn ArtifactCanonicalJsonTree,
    source_ready: bool,
    validation: V,
    validated: bool,
    work_done: u64,
    taking: bool,
    complete: bool,
    closing: bool,
}

impl<M: NativeReceive<DslValue> + RetireOwned + Sync + 'static> NaturalJsonOwner<M, NoValidation> {
    /// 🌱️ Creates a receiver for an already admitted natural source.
    pub fn new(input: NaturalFilePagedSource, maximum: usize, projector: for<'a> fn(&'a M) -> &'a dyn ArtifactCanonicalJsonTree) -> Self { Self::with_validation(input, maximum, projector, NoValidation) }
}

impl<M: NativeReceive<DslValue> + RetireOwned + Sync + 'static, V: NaturalJsonValidation<M>> NaturalJsonOwner<M, V> {
    /// 🌱️ Creates a receiver with a prehandoff validation owner.
    pub fn with_validation(input: NaturalFilePagedSource, maximum: usize, projector: for<'a> fn(&'a M) -> &'a dyn ArtifactCanonicalJsonTree, validation: V) -> Self {
        Self::with_validation_and_budget(input, maximum, usize::MAX, projector, validation)
    }
    /// 📐️ Creates a receiver with a typed-output allocation ceiling.
    pub fn with_validation_and_budget(input: NaturalFilePagedSource, maximum: usize, maximum_output: usize, projector: for<'a> fn(&'a M) -> &'a dyn ArtifactCanonicalJsonTree, validation: V) -> Self {
        Self { source: LayoutReceivingSource::new(input, maximum), factory: None, budget: JsonTypedOutputBudget::new(maximum_output), factory_close: None, receiver: None, frame: Default::default(), selected_close: None, output: None, output_close: Default::default(), projector, source_ready: false, validation, validated: false, work_done: 0, taking: false, complete: false, closing: false }
    }
    /// 📏️ Reports only bytes copied from the original source.
    pub fn copied_bytes(&self) -> usize { self.source.copied_bytes() }
    /// 📊️ Reports the monotonic conservative typed-output allocation charge.
    pub fn admitted_output_bytes(&self) -> usize { self.budget.admitted_output_bytes() }
    /// ⏩️ Advances one genuinely funded original receiving action.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("natural JSON receiver is closing").into()); }
        if self.complete { return Ok(true); }
        if !self.source_ready {
            self.source_ready = self.source.step(cx)?;
            return Ok(false);
        }
        if self.factory.is_none() {
            use semio_framework_value::retirement::allocation_return::{admit_shared_allocation, shared_allocation_value_demand, shared_allocation_work_demand};
            type Owned<M> = OwnedValueRetirementFactory<M>;
            let mut demand = shared_allocation_value_demand::<Owned<M>>()?;
            demand.copy_bytes += size_of::<Option<Factory<M>>>();
            let grant = cx.retained_grant();
            if !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                if !effect.performed(shared_allocation_work_demand())? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let (owner, mut progress) = admit_shared_allocation(Owned::<M>::default(), grant, effect.actual()).result.map_err(|(error, _)| error)?;
                progress.copied_bytes = demand.copy_bytes;
                self.factory = Some(owner);
                Ok(RetainedCloneStep::Complete(progress))
            })? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
            return Ok(false);
        }
        if self.receiver.is_none() {
            let demand = OriginalJsonReceiving::<M>::constructor_demand();
            let mut scope = None;
            let mut progress = None;
            let ran = cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
                let wire = self.source.projection_slot().take().ok_or_else(|| ValueError::invariant("natural JSON projection absent"))?;
                match OriginalJsonReceiving::admit(wire, self.factory.as_ref().unwrap(), b"", self.projector, JsonInputPolicy::WellFormed, native, offered) {
                    Ok((owner, receipt)) => { self.receiver = Some(owner); progress = Some(receipt); Ok(()) }
                    Err((error, wire)) => { *self.source.projection_slot() = Some(wire); Err(error) }
                }
            })?;
            if ran {
                scope.ok_or_else(|| ValueError::invariant("natural JSON constructor scope absent"))?.into_result()?;
                cx.consume_receiving_retained(cx.receiving_issued_grant().ok_or_else(|| ValueError::invariant("natural JSON constructor grant absent"))?, progress.ok_or_else(|| ValueError::invariant("natural JSON constructor receipt absent"))?)?;
                cx.consume_fuel(1);
            }
            return Ok(false);
        }
        let receiver = self.receiver.as_mut().unwrap();
        let body = cx.retained_grant().maximum_copy_bytes;
        if !self.taking && !receiver.ready() {
            let demand = receiver.demands(body)?;
            let mut scope = None;
            let mut turn = None;
            let ran = cx.with_native_receiving_work(&mut scope, demand, |native, offered, work| {
                let witness = native.source_witness()?;
                turn = Some(self.budget.advance(receiver, native, witness, body, work, offered));
                Ok(())
            })?;
            if ran {
                scope.ok_or_else(|| ValueError::invariant("natural JSON receiving scope absent"))?.into_result()?;
                match turn.ok_or_else(|| ValueError::invariant("natural JSON receiving receipt absent"))? {
                    RetainedWorkPoll::Pending { work } => cx.consume_work(work),
                    RetainedWorkPoll::Complete(turn) => { semio_framework_job::receive_original_receiving_work(cx, turn)?; }
                }
            }
            return Ok(false);
        }
        if !self.validated {
            let value = receiver.ready_output()?.ok_or_else(|| ValueError::invariant("natural JSON ready value absent"))?;
            if self.validation.advance(value, cx)? {
                self.validated = true;
                self.validation.begin_close();
            }
            return Ok(false);
        }
        if !self.validation.terminal_is_empty() { self.validation.close_step(cx)?; return Ok(false); }
        self.taking = true;
        let demand = receiver.take_owned_demands(body)?;
        let mut scope = None;
        let mut answer = None;
        let grant = cx.retained_grant();
        let Some((ran, work)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
            answer = Some(receiver.take_owned_into(&mut self.output, native, body, &mut effect.nested(offered)));
            Ok(())
        }))? else { return Ok(false) };
        if ran? {
            scope.ok_or_else(|| ValueError::invariant("natural JSON handoff scope absent"))?.into_result()?;
            let step = answer.ok_or_else(|| ValueError::invariant("natural JSON handoff receipt absent"))?.result?;
            cx.consume_receiving_retained(cx.receiving_issued_grant().ok_or_else(|| ValueError::invariant("natural JSON handoff grant absent"))?, step.progress())?;
        }
        cx.consume_fuel(u64::try_from(work).map_err(|_| ValueError::invariant("natural JSON handoff work overflow"))?);
        self.complete = self.output.is_some();
        Ok(self.complete)
    }
    /// 📊️ Advances while measuring actual scheduler fuel and copied input bytes.
    pub fn advance_measured(&mut self, cx: &mut StepContext<'_>) -> Result<NaturalJsonAdvance, OriginalTurnFailure> {
        let fuel_before = cx.fuel_remaining();
        let bytes_before = self.copied_bytes();
        let result = self.step(cx);
        let spent = fuel_before.saturating_sub(cx.fuel_remaining());
        self.work_done = self.work_done.checked_add(spent).ok_or_else(|| ValueError::invariant("natural JSON measured work overflow"))?;
        let complete = result?;
        let progress = NaturalJsonProgress { copied_input_bytes: self.copied_bytes(), completed_work_units: self.work_done };
        if complete { Ok(NaturalJsonAdvance::Ready(progress)) }
        else if spent != 0 || progress.copied_input_bytes != bytes_before { Ok(NaturalJsonAdvance::Progress(progress)) }
        else { Ok(NaturalJsonAdvance::Yield) }
    }
    /// 👁️ Examines the complete value before its funded host handoff.
    pub fn output(&self) -> Option<&M> { self.output.as_ref() }
    /// 🎁️ Transfers the validated result to its new owner.
    pub fn take_output(&mut self, output: &mut Option<M>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.complete || self.output.is_none() || output.is_some() { return Err(ValueError::invariant("natural JSON output handoff invalid").into()); }
        if !paid_turn(cx, size_of::<Option<M>>() * 2, false)? { return Ok(false); }
        *output = self.output.take();
        Ok(true)
    }
    /// 🎁️ Transfers output and accounts the handoff's actual scheduler work.
    pub fn take_output_measured(&mut self, output: &mut Option<M>, cx: &mut StepContext<'_>) -> Result<(bool, NaturalJsonProgress), OriginalTurnFailure> {
        let before = cx.fuel_remaining();
        let result = self.take_output(output, cx);
        self.work_done = self.work_done.checked_add(before.saturating_sub(cx.fuel_remaining())).ok_or_else(|| ValueError::invariant("natural JSON handoff work overflow"))?;
        Ok((result?, NaturalJsonProgress { copied_input_bytes: self.copied_bytes(), completed_work_units: self.work_done }))
    }
    /// ♻️ Requests receiver and all owned frontier retirement.
    pub fn begin_close(&mut self) {
        self.closing = true;
        self.validation.begin_close();
        if let Some(receiver) = self.receiver.as_mut() { receiver.begin_close(); }
    }
    /// 🧹️ Retires one original-control frontier and preserves pending receiving recovery.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("natural JSON close was not begun").into()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if !self.validation.terminal_is_empty() { self.validation.close_step(cx)?; return Ok(false); }
        if let Some(receiver) = self.receiver.as_mut() {
            if receiver.terminal_is_empty() && !self.frame.has_pending_recovery() {
                if paid_turn(cx, size_of::<Option<OriginalJsonReceiving<M>>>(), true)? { self.receiver = None; }
                return Ok(false);
            }
            cx.with_original_retirement(|cx| {
                let demand = match self.selected_close { Some(d) => d, None => { let d = receiver.close_demands(body)?; self.selected_close = Some(d); d } };
                let mut scope = None;
                let mut result = None;
                let quote = StepContext::native_retirement_quote(demand, 4096);
                let ran = cx.with_native_retirement_receiving(&mut scope, quote, |native, _, _| {
                    let turn = if self.frame.has_pending_recovery() {
                        let turn = native.finish_retirement_receiving(&mut self.frame);
                        RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress).map_err(|e| ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated, format!("receiving recovery: {e:?}"))), work: turn.work }
                    } else {
                        match native.receive_effect(demand, 4096, &mut self.frame, |native, effect| {
                            let before = effect.performed_work();
                            let source = effect.work_source_turn();
                            let mut result = None;
                            let invocation = semio_framework_value_control_contract::with_original_invocation(source, effect, &mut |effect| {
                                result = Some(native.with_original_close(|loan| Ok::<_, ValueError>(receiver.close_step(loan, effect))));
                            });
                            let work = effect.performed_work().saturating_sub(before);
                            let result = match invocation {
                                Err(error) => Err(error.into()),
                                Ok(()) => match result.expect("original invocation executed") {
                                    Ok(RetainedWorkPoll::Complete(turn)) => turn.result,
                                    Ok(RetainedWorkPoll::Pending { .. }) => Ok(RetainedCloneStep::Progress(Default::default())),
                                    Err(error) => Err(error.into()),
                                }
                            };
                            RetainedWorkOutcome { result, work }
                        }) {
                            Ok(NativeReceivingEffectPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                            Ok(NativeReceivingEffectPoll::Complete(turn)) => RetainedWorkOutcome { result: turn.result.map_err(|e| ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated, format!("receiving close: {e:?}"))), work: turn.work },
                            Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                        }
                    };
                    result = Some(turn);
                    Ok(())
                })?;
                if ran {
                    scope.ok_or_else(|| ValueError::invariant("natural JSON close scope absent"))?.into_result()?;
                    result.ok_or_else(|| ValueError::invariant("natural JSON close receipt absent"))?.result?;
                    if !self.frame.has_pending_recovery() { self.selected_close = None; }
                }
                Ok(())
            })?;
            return Ok(false);
        }
        if self.factory_close.is_none() && self.factory.is_some() {
            if paid_turn(cx, size_of::<Option<Factory<M>>>() + size_of::<Option<FactoryAuthority>>(), true)? {
                self.factory_close = Some(FactoryAuthority::new(self.factory.take().unwrap()));
            }
            return Ok(false);
        }
        if let Some(factory) = self.factory_close.as_mut() {
            if !factory.terminal_is_empty() { close_original_effect_step(cx, factory.demands(body)?, |effect| factory.step(body, effect))?; return Ok(false); }
            if paid_turn(cx, size_of::<Option<FactoryAuthority>>(), true)? { self.factory_close = None; }
            return Ok(false);
        }
        if self.output.is_some() || !self.output_close.is_empty() {
            let demand = self.output_close.next_owner_demands::<M>(self.output.is_some(), &None, body)?;
            close_original_effect_step(cx, demand, |effect| if self.output_close.is_empty() {
                let turn = self.output_close.begin_granted(&mut self.output, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|s| s.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.output_close.step_granted(body, effect) })?;
            return Ok(false);
        }
        self.source.begin_close();
        if !self.source.terminal_is_empty() { self.source.close_step(cx)?; return Ok(false); }
        Ok(self.terminal_is_empty())
    }
    /// 🎟️ Quotes the next original close action using the host's actual body allowance.
    pub fn original_close_demand(&self, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
        if self.terminal_is_empty() { return Ok(None); }
        if !self.closing { return Ok(Some(copy_demand::<bool>())); }
        if !self.validation.terminal_is_empty() { return self.validation.close_demand(body).map(Some); }
        if let Some(receiver) = self.receiver.as_ref() {
            if receiver.terminal_is_empty() && !self.frame.has_pending_recovery() { return Ok(Some(copy_demand::<Option<OriginalJsonReceiving<M>>>())); }
            return match self.selected_close { Some(demand) => Ok(Some(demand)), None => receiver.close_demands(body).map(Some) };
        }
        if self.factory_close.is_none() && self.factory.is_some() { return Ok(Some(RetirementDemand { copy_bytes: size_of::<Option<Factory<M>>>() + size_of::<Option<FactoryAuthority>>(), depth: 1, ..Default::default() })); }
        if let Some(factory) = self.factory_close.as_ref() { return if factory.terminal_is_empty() { Ok(Some(copy_demand::<Option<FactoryAuthority>>())) } else { factory.demands(body).map(Some) }; }
        if self.output.is_some() || !self.output_close.is_empty() { return self.output_close.next_owner_demands::<M>(self.output.is_some(), &None, body).map(Some); }
        self.source.close_demand(body).map(Some)
    }
    /// 📬️ Reports only the actual retained receipt of one original close turn.
    pub fn close_measured(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep;
        let before = cx.retained_progress();
        let fuel_before = cx.fuel_remaining();
        if !self.closing {
            let bytes = size_of::<bool>();
            if !paid_turn(cx, bytes, true)? { return Ok(InteractiveJobCloseStep::Blocked); }
            self.begin_close();
        } else {
            self.close_step(cx)?;
        }
        let after = cx.retained_progress();
        let delta = |a: usize, b: usize| b.checked_sub(a).ok_or_else(|| ValueError::invariant("natural JSON close receipt moved backwards"));
        let progress = RetainedCloneProgress {
            copied_items: delta(before.copied_items, after.copied_items)?,
            copied_bytes: delta(before.copied_bytes, after.copied_bytes)?,
            retained_capacity_bytes: delta(before.retained_capacity_bytes, after.retained_capacity_bytes)?,
            released_bytes: delta(before.released_bytes, after.released_bytes)?,
        };
        if self.terminal_is_empty() { Ok(InteractiveJobCloseStep::Complete { progress }) }
        else if progress == RetainedCloneProgress::default() && fuel_before == cx.fuel_remaining() { Ok(InteractiveJobCloseStep::Blocked) }
        else { Ok(InteractiveJobCloseStep::Pending { progress }) }
    }
    /// ✅️ All original input, receiver and output frontiers are empty.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.validation.terminal_is_empty() && self.receiver.is_none() && !self.frame.has_pending_recovery() && self.factory.is_none() && self.factory_close.is_none() && self.output.is_none() && self.output_close.is_empty() && self.source.terminal_is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 } }
    fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: usize::MAX/4, maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4, maximum_release_bytes: usize::MAX/4, maximum_depth: 128 } }
    #[derive(PartialEq, Eq, Clone, Copy)] enum Case { Complete, DuringParse, Malformed, Early, DuringTake, Unclaimed, Limit }
    #[test] fn unfunded_turn_yields_without_invented_progress() {
        let source = ControlledRetirement::retain(Bytes::try_from_slice(b"null").unwrap());
        let mut owner = NaturalJsonOwner::<String>::new(source, 2 * 1024 * 1024, |value| value as &dyn ArtifactCanonicalJsonTree);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(997), Generation(1), stock(), default_now_us, u64::MAX, u64::MAX);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.receipted_decoder(grant());
        let zero = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
        let result = caller.turn_with_decoder(zero, &mut decoder, |cx| owner.advance_measured(cx)).unwrap();
        assert_eq!(result, NaturalJsonAdvance::Yield);
        for _ in 0..100000 { if owner.terminal_is_empty() { break; } caller.retirement_turn_with_decoder(grant(), &mut decoder, |cx| owner.close_measured(cx)).unwrap(); }
        assert!(owner.terminal_is_empty());
        caller.close_decoder(&mut decoder, grant());
        caller.retire(stock());
    }
    #[test] fn persistent_owner_success_handoff_and_close() { run(Case::Complete); }
    #[test] fn persistent_owner_cancel_during_parse() { run(Case::DuringParse); }
    #[test] fn persistent_owner_malformed_and_close() { run(Case::Malformed); }
    #[test] fn persistent_owner_early_cancel() { run(Case::Early); }
    #[test] fn persistent_owner_enforces_typed_output_budget() { run(Case::Limit); }
    #[test] fn persistent_owner_cancel_during_handoff() { run(Case::DuringTake); }
    #[test] fn persistent_owner_retires_unclaimed_output() { run(Case::Unclaimed); }
    fn run(case: Case) {
        let expected = "éLayout".repeat(8000);
        let mut bytes = serde_json::to_vec(&expected).unwrap();
        if case == Case::Malformed { bytes.push(b'!'); }
        let source = ControlledRetirement::retain(Bytes::try_from_slice(&bytes).unwrap());
        let mut owner = NaturalJsonOwner::<String>::with_validation_and_budget(source, 2 * 1024 * 1024, if case == Case::Limit { 32 } else { 1024 * 1024 }, |value| value as &dyn ArtifactCanonicalJsonTree, NoValidation);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(996), Generation(1), stock(), default_now_us, u64::MAX, u64::MAX);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.receipted_decoder(grant());
        let mut failure = None;
        let mut turns = 0;
        let mut interrupted = false;
        let mut previous = NaturalJsonProgress::default();
        for _ in 0..100000 {
            if case == Case::Early && turns == 3 || case == Case::DuringParse && turns > 10 && owner.receiver.as_ref().is_some_and(|r| r.phase == semio_framework_pack_json::original_receiving::Phase::Parse) || case == Case::DuringTake && owner.taking && owner.output.is_none() {
                caller.cancel().cancel_now(); interrupted = true; break;
            }
            turns += 1;
            match caller.turn_with_decoder(grant(), &mut decoder, |cx| owner.advance_measured(cx)) {
                Ok(NaturalJsonAdvance::Ready(progress)) => { assert!(progress.copied_input_bytes >= previous.copied_input_bytes && progress.completed_work_units >= previous.completed_work_units); assert_eq!(progress.copied_input_bytes, bytes.len()); break; },
                Ok(NaturalJsonAdvance::Progress(progress)) => { assert!(progress.copied_input_bytes >= previous.copied_input_bytes && progress.completed_work_units >= previous.completed_work_units); assert!(progress != previous); previous = progress; },
                Ok(NaturalJsonAdvance::Yield) => {},
                Err(error) => { failure = Some(error); break; },
            }
        }
        if case == Case::Malformed || case == Case::Limit { assert!(failure.is_some()); assert!(owner.output().is_none()); }
        assert!(owner.admitted_output_bytes() <= if case == Case::Limit { 32 } else { 1024 * 1024 });
        if case == Case::DuringParse || case == Case::Early || case == Case::DuringTake { assert!(interrupted); }
        if case == Case::Unclaimed { assert!(owner.output().is_some_and(|value| value == &expected)); caller.cancel().cancel_now(); }
        let mut output = None;
        if case == Case::Complete {
            assert!(failure.is_none(), "receiving failure: {failure:?}");
            assert!(owner.admitted_output_bytes() > 0);
            assert!(owner.output().is_some(), "no output after {turns} turns, phase={:?}, copied={}", owner.receiver.as_ref().map(|r| r.phase), owner.copied_bytes());
            assert!(owner.output().is_some_and(|value| value == &expected));
            for _ in 0..1000 { if output.is_some() { break; } caller.turn_with_decoder(grant(), &mut decoder, |cx| owner.take_output(&mut output, cx)).unwrap(); }
            assert_eq!(output.as_deref(), Some(expected.as_str()));
        }
        for _ in 0..100000 { if owner.terminal_is_empty() { break; } caller.retirement_turn_with_decoder(grant(), &mut decoder, |cx| {
            assert!(owner.original_close_demand(0)?.is_some());
            assert!(owner.original_close_demand(cx.retained_grant().maximum_copy_bytes)?.is_some());
            let before = cx.retained_progress();
            let step = owner.close_measured(cx)?;
            let after = cx.retained_progress();
            let actual = RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes };
            assert_eq!(step.progress(), actual);
            Ok(())
        }).unwrap(); }
        assert!(owner.terminal_is_empty(), "owner did not close");
        assert!(owner.original_close_demand(0).unwrap().is_none());
        caller.close_decoder(&mut decoder, grant());
        if let Some(value) = output { let mut value = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("output retirement")); for _ in 0..100000 { if value.terminal_is_empty() { break; } caller.retirement_turn(grant(), |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, value.next_demand(body)?, |effect| value.step(body, effect))?; Ok(()) }).unwrap(); } assert!(value.terminal_is_empty()); }
        if let Some(error) = failure { let mut error = ControlledRetirement::new(error).unwrap_or_else(|_| panic!("failure retirement")); for _ in 0..100000 { if error.terminal_is_empty() { break; } caller.retirement_turn(grant(), |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, error.next_demand(body)?, |effect| error.step(body, effect))?; Ok(()) }).unwrap(); } assert!(error.terminal_is_empty()); }
        caller.retire(stock());
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, retained_clone::RetainedCloneBinding, retirement::controlled::ControlledRetirement};
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 } }
    fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: usize::MAX/4, maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4, maximum_release_bytes: usize::MAX/4, maximum_depth: 128 } }
    struct Validator { binding: Option<RetainedCloneBinding>, reject: bool, closing: bool }
    impl NaturalJsonValidation<String> for Validator {
        fn advance(&mut self, value: RetainedCloneRef<'_, String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
            if self.binding.is_none() {
                let grant = cx.retained_grant();
                let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| value.bind(&mut self.binding, effect))? else { return Ok(false) };
                receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())), work })?;
                return Ok(false);
            }
            if !paid_turn(cx, 1, false)? { return Ok(false); }
            if self.reject { return Err(ValueError::invariant("test validation refused").into()); }
            assert!(value.get().starts_with("éLayout"));
            Ok(true)
        }
        fn begin_close(&mut self) { self.closing = true; }
        fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { RetainedCloneBinding::close_demand(&self.binding, body) }
        fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
            if !self.closing { return Err(ValueError::invariant("validator not closing").into()); }
            let body = cx.retained_grant().maximum_copy_bytes;
            close_original_effect_step(cx, self.close_demand(body)?, |effect| RetainedCloneBinding::close_one(&mut self.binding, body, effect))?;
            Ok(self.terminal_is_empty())
        }
        fn terminal_is_empty(&self) -> bool { self.binding.is_none() }
    }
    #[test] fn validated_handoff_closes_original_borrow_first() { run(false, false); }
    #[test] fn validation_refusal_closes_original_borrow_first() { run(true, false); }
    #[test] fn validation_cancellation_closes_original_borrow_first() { run(false, true); }
    fn run(reject: bool, cancel: bool) {
        let expected = "éLayout".repeat(8000);
        let bytes = serde_json::to_vec(&expected).unwrap();
        let input = ControlledRetirement::retain(Bytes::try_from_slice(&bytes).unwrap());
        let validator = Validator { binding: None, reject, closing: false };
        let mut owner = NaturalJsonOwner::with_validation(input, 2 * 1024 * 1024, |value: &String| value as &dyn ArtifactCanonicalJsonTree, validator);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(998), Generation(1), stock(), default_now_us, u64::MAX, u64::MAX);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.receipted_decoder(grant());
        let mut failure = None;
        let mut cancelled = false;
        for _ in 0..100000 {
            if cancel && owner.validation.binding.is_some() { caller.cancel().cancel_now(); cancelled = true; break; }
            match caller.turn_with_decoder(grant(), &mut decoder, |cx| owner.advance_measured(cx)) {
                Ok(NaturalJsonAdvance::Ready(_)) => break,
                Ok(_) => {},
                Err(error) => { failure = Some(error); break; },
            }
        }
        assert_eq!(failure.is_some(), reject);
        assert_eq!(cancelled, cancel);
        if !reject && !cancel { assert!(owner.output().is_some_and(|s| s == &expected)); assert!(owner.validation.terminal_is_empty()); }
        if reject || cancel { assert!(owner.validation.binding.is_some()); }
        for _ in 0..100000 {
            if owner.terminal_is_empty() { break; }
            caller.retirement_turn_with_decoder(grant(), &mut decoder, |cx| {
                assert!(owner.original_close_demand(0)?.is_some());
                owner.close_measured(cx)?;
                Ok(())
            }).unwrap();
        }
        assert!(owner.terminal_is_empty());
        caller.close_decoder(&mut decoder, grant());
        if let Some(error) = failure { let mut error = ControlledRetirement::new(error).unwrap_or_else(|_| panic!("validation failure retirement")); for _ in 0..100000 { if error.terminal_is_empty() { break; } caller.retirement_turn(grant(), |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, error.next_demand(body)?, |effect| error.step(body, effect))?; Ok(()) }).unwrap(); } assert!(error.terminal_is_empty()); }
        caller.retire(stock());
    }
}
