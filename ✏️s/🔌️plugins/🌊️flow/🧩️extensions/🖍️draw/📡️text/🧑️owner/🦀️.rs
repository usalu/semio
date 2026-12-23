//! 🧑️ Draw text extension resources retain each original actor turn through cleanup.
use super::*;
use semio_framework::{Fault, FaultCode, FaultOrigin};
use semio_framework_job::{OriginalDomainReservation, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementFailure, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll};
use semio_plugin::{ExtensionClaim, ExtensionInvokeStep, ExtensionResourceOwner, ExtensionSessionTickets, PluginLifecycleStep};

type Wire = semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>;
type Failure = flow_extension_sdk::EvaluationFailure;
fn as_failure(value: TextInvocationFailure) -> Failure { match value { TextInvocationFailure::Native(error) => error.into(), TextInvocationFailure::Request(TextRequestFailure::Native(error)) => error.into(), TextInvocationFailure::Request(TextRequestFailure::Json(error)) => error.into(), TextInvocationFailure::Source(error) => error.into(), TextInvocationFailure::Wire(error) => error.into() } }
fn failure_progress(value: &TextInvocationFailure) -> RetainedCloneProgress { match value { TextInvocationFailure::Native(error) | TextInvocationFailure::Request(TextRequestFailure::Native(error)) => error.retained_progress(), TextInvocationFailure::Request(TextRequestFailure::Json(semio_framework_pack_json::JsonError::Native(error))) => error.retained_progress(), TextInvocationFailure::Request(TextRequestFailure::Json(_)) => Default::default(), TextInvocationFailure::Source(error) => error.retained_progress(), TextInvocationFailure::Wire(error) => error.reason.retained_progress() } }
fn pending() -> ExtensionInvokeStep { ExtensionInvokeStep { payload: None, retained_progress: Default::default(), refusal: None } }
fn permits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool { retained_clone_grant_admits(grant, demand) }
fn run<R>(cx: &mut StepContext<'_>, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Result<Option<R>, OriginalTurnFailure> {
    let grant = cx.retained_grant();
    cx.with_original_source_effect(grant, |_, effect| f(effect)).map(|turn| turn.map(|(result, performed)| { cx.consume_work(performed); result })).map_err(Into::into)
}
fn report(cx: &mut StepContext<'_>, progress: RetainedCloneProgress) -> Result<(), ValueError> { cx.consume_retained(progress) }
fn refusal(error: OriginalTurnFailure) -> ExtensionInvokeStep { ExtensionInvokeStep { refusal: Some(error), ..pending() } }
fn slot_demand<T>() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>(), depth: 1, ..Default::default() } }
fn remove_slot<T>(slot: &mut Option<T>, cx: &mut StepContext<'_>) -> Result<Option<RetainedCloneProgress>, OriginalTurnFailure> {
    let demand = slot_demand::<T>(); if !permits(cx.retained_grant(), demand) { return Ok(None); }
    let turn = run(cx, |effect| -> Result<Option<RetainedCloneProgress>, ValueError> { if effect.remaining_work_units()? < 1 { return Ok(None); } if !effect.performed(1)? { return Err(invalid()); } *slot = None; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })?;
    match turn { Some(Ok(Some(progress))) => { report(cx, progress)?; Ok(Some(progress)) }, Some(Ok(None)) | None => Ok(None), Some(Err(error)) => Err(error.into()) }
}
fn lane_demand<T>() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>() + std::mem::size_of::<Option<TextInvocationIdentity>>(), depth: 1, ..Default::default() } }
fn remove_lane<T>(slot: &mut Option<T>, identity: &mut Option<TextInvocationIdentity>, cx: &mut StepContext<'_>) -> Result<Option<RetainedCloneProgress>, OriginalTurnFailure> {
    let demand = lane_demand::<T>(); if !permits(cx.retained_grant(), demand) { return Ok(None); }
    let turn = run(cx, |effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
        if effect.remaining_work_units()? < 1 { return Ok(None); } if !effect.performed(1)? { return Err(invalid()); }
        *slot = None; *identity = None; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })?;
    match turn { Some(Ok(Some(progress))) => { report(cx, progress)?; Ok(Some(progress)) }, Some(Ok(None)) | None => Ok(None), Some(Err(error)) => Err(error.into()) }
}
fn disposal_demand<T: semio_framework_value::retirement::RetireOwned>(slot: &Option<T>, owner: &Option<Box<dyn ErasedSnapshotRetirement>>, body: usize) -> Result<RetirementDemand, ValueError> {
    if let Some(owner) = owner { return semio_framework_value::factory_ticket_demands(owner, body); }
    if slot.is_some() { return Ok(RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() }); }
    Ok(Default::default())
}
fn dispose_wire<T: semio_framework_value::retirement::RetireOwned>(slot: &mut Option<T>, owner: &mut Option<Box<dyn ErasedSnapshotRetirement>>, cx: &mut StepContext<'_>) -> Result<Option<RetainedCloneProgress>, OriginalTurnFailure> {
    let body = cx.retained_grant().maximum_copy_bytes; let demand = disposal_demand(slot, owner, body)?;
    if !permits(cx.retained_grant(), demand) { return Ok(None); }
    let turn = run(cx, |effect| -> Result<RetainedCloneProgress, OriginalRetirementFailure> {
        if owner.is_some() { return match semio_framework_value::close_factory_ticket(owner, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => Ok(turn.result?.progress()) }; }
        Ok(semio_framework_value::retirement::admit_owned_retirement(slot, effect).result?.map_or(Default::default(), |(retirement, progress)| { *owner = Some(retirement); progress }))
    })?;
    match turn { Some(Ok(progress)) => { report(cx, progress)?; Ok(Some(progress)) }, Some(Err(error)) => Err(error.into()), None => Ok(None) }
}
fn cancelled() -> ValueError { ValueError::literal(ValueRefusalKind::Canceled, "text scene invocation canceled") }

/// 🪢️ One evaluation owner and two independently bound scene request lanes.
pub struct TextExtensionResources {
    evaluation: flow_extension_sdk::ExtensionEvaluationResources,
    sessions: ExtensionSessionTickets,
    active: Option<TextInvocation>, active_id: Option<TextInvocationIdentity>, active_wire: Option<Wire>, active_materialize: Option<WireMaterialize>, active_payload: Option<Vec<u8>>, active_disposal: Option<Box<dyn ErasedSnapshotRetirement>>, active_canceled: bool,
    active_failure: Option<Failure>, active_failure_place: Option<OriginalDomainReservation<Failure>>, active_close_failure: Option<Failure>, active_close_place: Option<OriginalDomainReservation<Failure>>,
    cancel: Option<TextCancellation>, cancel_id: Option<TextInvocationIdentity>, cancel_wire: Option<Wire>, cancel_materialize: Option<WireMaterialize>, cancel_payload: Option<Vec<u8>>, cancel_disposal: Option<Box<dyn ErasedSnapshotRetirement>>, cancel_canceled: bool,
    cancel_failure: Option<Failure>, cancel_failure_place: Option<OriginalDomainReservation<Failure>>, cancel_close_failure: Option<Failure>, cancel_close_place: Option<OriginalDomainReservation<Failure>>,
    closing: bool,
}
impl TextExtensionResources {
    pub fn new(registry: neural_engine::Registry) -> Self { Self { evaluation: flow_extension_sdk::ExtensionEvaluationResources::new(registry), sessions: ExtensionSessionTickets::default(), active: None, active_id: None, active_wire: None, active_materialize: None, active_payload: None, active_disposal: None, active_canceled: false, active_failure: None, active_failure_place: None, active_close_failure: None, active_close_place: None, cancel: None, cancel_id: None, cancel_wire: None, cancel_materialize: None, cancel_payload: None, cancel_disposal: None, cancel_canceled: false, cancel_failure: None, cancel_failure_place: None, cancel_close_failure: None, cancel_close_place: None, closing: false } }
    fn read(&mut self, source: &[u8], cx: &mut StepContext<'_>) -> Result<ExtensionInvokeStep, Fault> {
        if self.active.is_none() && (self.active_failure.is_some() || self.active_failure_place.is_some()) { return match flow_extension_sdk::admit_evaluation_failure(&mut self.active_failure, &mut self.active_failure_place, cx) { Ok(Some(error)) | Err(error) => Ok(refusal(error)), Ok(None) => Ok(pending()) }; }
        if self.active.is_none() {
            if self.cancel.is_some() || cx.is_cancelled() { return Ok(refusal(cancelled().into())); }
            if let Err(error) = cx.original_source_parent() { return Ok(refusal(error.into())); }
            let mut demand = TextInvocation::admit_demand(); demand.copy_bytes += std::mem::size_of::<Option<TextInvocationIdentity>>();
            if !permits(cx.retained_grant(), demand) { return Ok(pending()); }
            let mut cursor = None;
            let turn = match run(cx, |effect| {
                if effect.remaining_work_units().unwrap_or(0) < TextInvocation::admit_work_demand() + 1 { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
                let mut turn = TextInvocation::admit(&mut cursor, effect);
                if turn.result.as_ref().is_ok_and(Option::is_some) {
                    assert!(effect.performed(1).expect("funded identity work"));
                    if let Ok(Some(progress)) = &mut turn.result { progress.copied_bytes += std::mem::size_of::<Option<TextInvocationIdentity>>(); }
                }
                turn
            }) { Ok(Some(turn)) => turn, Ok(None) => return Ok(pending()), Err(error) => return Ok(refusal(error)) };
            match turn.result {
                Ok(Some(progress)) => { self.active = cursor; self.active_id = Some(TextInvocationIdentity::new(source, cx)); if let Err(error) = report(cx, progress) { self.active_failure = Some(error.into()); } return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }); },
                Ok(None) => return Ok(pending()), Err(error) => return Ok(refusal(error.into())),
            }
        }
        if !self.active_id.as_ref().is_some_and(|identity| identity.matches(source, cx)) { return Ok(pending()); }
        if self.active_close_failure.is_some() || self.active_close_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.active_close_failure, &mut self.active_close_place, cx) { Ok(Some(error)) | Err(error) => Ok(refusal(error)), Ok(None) => Ok(pending()) }; }
        let should_cancel = cx.is_cancelled() || self.cancel.as_ref().is_some_and(TextCancellation::matched);
        if (should_cancel && !self.active_canceled) || (self.active_failure.is_some() && !self.active.as_ref().unwrap().closing()) {
            let demand = RetirementDemand { copy_bytes: 5 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if !permits(cx.retained_grant(), demand) { return Ok(pending()); }
            let turn = match run(cx, |effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                if effect.remaining_work_units()? < 5 { return Ok(None); } if !effect.performed(5)? { return Err(invalid()); }
                if should_cancel { self.active_canceled = true; } self.active.as_mut().unwrap().begin_close(); if let Some(materialize) = &mut self.active_materialize { materialize.begin_close(); }
                Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            }) { Ok(Some(turn)) => turn, Ok(None) => return Ok(pending()), Err(error) => return Ok(refusal(error)) };
            return match turn { Ok(Some(progress)) => { if let Err(error) = report(cx, progress) { return Ok(refusal(error.into())); } Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }) }, Ok(None) => Ok(pending()), Err(error) => Ok(refusal(error.into())) };
        }
        if self.cancel.as_ref().is_some_and(|cancel| !cancel.matched() && !cancel.closing()) && self.active.as_ref().and_then(TextInvocation::binding).is_some() { return Ok(pending()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let required = if self.active.as_ref().unwrap().closing() { Ok(None) }
            else if let Some(materialize) = &self.active_materialize { if materialize.terminal_is_empty() { Ok(Some(slot_demand::<WireMaterialize>())) } else if materialize.ready() { Ok(Some(WireMaterialize::take_demand())) } else if self.active_payload.is_some() { materialize.close_demand(body).map(|(d, _)| Some(d)).map_err(Into::into) } else { materialize.demand(body, cx.fuel_remaining()).map(|(d, _)| Some(d)).map_err(Into::into) } }
            else if self.active_wire.is_some() { Ok(Some(WireMaterialize::admit_demand())) }
            else if self.active_payload.is_some() { Ok(Some(RetirementDemand { copy_bytes: 4 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() })) }
            else if self.active.as_ref().unwrap().ready() { Ok(Some(TextInvocation::take_demand())) }
            else { self.active.as_ref().unwrap().demand(source, body, cx.fuel_remaining()) };
        match required {
            Ok(Some(demand)) => if let Err(error) = cx.admit_supply(demand) { self.active_failure = Some(error.into()); return Ok(pending()); },
            Ok(None) => {},
            Err(error) => { self.active_failure = Some(as_failure(error)); self.active.as_mut().unwrap().begin_close(); if let Some(materialize) = &mut self.active_materialize { materialize.begin_close(); } return Ok(pending()); }
        }
        let active = self.active.as_mut().unwrap();
        let mut progress = RetainedCloneProgress::default();
        let mut outcome = None; let mut posted = false;
        let proceed = !cx.should_yield() && !cx.is_cancelled(); let mut callback = |_| proceed;
        if active.closing() {
            match run(cx, |effect| active.close_step(source, effect, &mut callback)) {
                Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => outcome = Some(as_failure(error)) },
                Ok(None) => {}, Err(error) => outcome = Some(error.into()),
            }
        } else if self.active_materialize.as_ref().is_some_and(WireMaterialize::terminal_is_empty) {
            match remove_slot(&mut self.active_materialize, cx) { Ok(Some(value)) => { progress = value; posted = true; }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
        } else if let Some(materialize) = &mut self.active_materialize {
            if materialize.ready() {
                match run(cx, |effect| materialize.take(&mut self.active_payload, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => { progress = value.unwrap_or_default();  }, Err(error) => outcome = Some(error.into()) }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
            } else if self.active_payload.is_some() {
                match run(cx, |effect| materialize.close_step(effect.grant().maximum_copy_bytes, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => { progress = error.retained_progress(); outcome = Some(error.into()); } }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
            } else {
                match run(cx, |effect| materialize.step(effect.grant().maximum_copy_bytes, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => { progress = error.retained_progress(); outcome = Some(error.into()); } }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
            }
        } else if self.active_wire.is_some() {
            match run(cx, |effect| WireMaterialize::admit(&mut self.active_wire, &mut self.active_materialize, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => progress = value.unwrap_or_default(), Err(error) => outcome = Some(error.into()) }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
        } else if self.active_payload.is_some() {
            let demand = RetirementDemand { copy_bytes: 4 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            match run(cx, |effect| -> Result<Option<RetainedCloneProgress>, ValueError> { if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 4 { return Ok(None); } if !effect.performed(4)? { return Err(invalid()); } active.begin_close(); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }) { Ok(Some(Ok(value))) => progress = value.unwrap_or_default(), Ok(Some(Err(error))) => outcome = Some(error.into()), Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
        } else if active.ready() {
            match run(cx, |effect| active.take(&mut self.active_wire, effect)) {
                Ok(Some(turn)) => match turn.result { Ok(value) => progress = value.unwrap_or_default(), Err(error) => outcome = Some(error.into()) },
                Ok(None) => {}, Err(error) => outcome = Some(error.into()),
            }
        } else {
            match run(cx, |effect| active.step(source, effect, &mut callback)) {
                Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => { progress = active.progress(); outcome = Some(as_failure(error)); } },
                Ok(None) => {}, Err(error) => outcome = Some(error.into()),
            }
        }
        if let Some(error) = outcome { if self.active_failure.is_none() { self.active_failure = Some(error); } else { self.active_close_failure = Some(error); } }
        if !posted { if let Err(error) = report(cx, progress) { if self.active_failure.is_none() { self.active_failure = Some(error.into()); } else if self.active_close_failure.is_none() { self.active_close_failure = Some(error.into()); } else { return Ok(refusal(error.into())); } } }
        if !active.terminal_is_empty() { return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }); }
        if self.active_materialize.as_ref().is_some_and(WireMaterialize::terminal_is_empty) {
            return match remove_slot(&mut self.active_materialize, cx) { Ok(Some(extra)) => Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }), Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => Ok(refusal(error)) };
        }
        if let Some(materialize) = &mut self.active_materialize {
            materialize.begin_close();
            match run(cx, |effect| materialize.close_step(effect.grant().maximum_copy_bytes, effect)) {
                Ok(Some(turn)) => match turn.result { Ok(extra) => { if let Err(error) = report(cx, extra) { return Ok(refusal(error.into())); } return Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }); }, Err(error) => return Ok(refusal(error.into())) },
                Ok(None) => return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => return Ok(refusal(error)),
            }
        }
        if (self.active_canceled || self.active_failure.is_some() || self.active_failure_place.is_some()) && (self.active_payload.is_some() || (self.active_disposal.is_some() && self.active_wire.is_none())) {
            return match dispose_wire(&mut self.active_payload, &mut self.active_disposal, cx) { Ok(Some(extra)) => Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }), Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => Ok(refusal(error)) };
        }
        if (self.active_canceled || self.active_failure.is_some() || self.active_failure_place.is_some()) && (self.active_wire.is_some() || self.active_disposal.is_some()) {
            return match dispose_wire(&mut self.active_wire, &mut self.active_disposal, cx) { Ok(Some(extra)) => Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }), Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(error), payload: None }) };
        }
        let removed = match remove_lane(&mut self.active, &mut self.active_id, cx) { Ok(Some(value)) => value, Ok(None) => return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => return Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(error), payload: None }) };
        progress = progress.saturating_add(removed);
        if self.active_failure.is_some() || self.active_failure_place.is_some() {
            return match flow_extension_sdk::admit_evaluation_failure(&mut self.active_failure, &mut self.active_failure_place, cx) {
                Ok(Some(error)) | Err(error) => Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(error), payload: None }),
                Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }),
            };
        }
        let payload = self.active_payload.take();
        if self.active_canceled { self.active_canceled = false; return Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(cancelled().into()), payload: None }); }
        Ok(ExtensionInvokeStep { retained_progress: progress, payload, refusal: None })
    }
    fn cancel_read(&mut self, source: &[u8], cx: &mut StepContext<'_>) -> Result<ExtensionInvokeStep, Fault> {
        if self.cancel.is_none() && (self.cancel_failure.is_some() || self.cancel_failure_place.is_some()) { return match flow_extension_sdk::admit_evaluation_failure(&mut self.cancel_failure, &mut self.cancel_failure_place, cx) { Ok(Some(error)) | Err(error) => Ok(refusal(error)), Ok(None) => Ok(pending()) }; }
        if self.cancel.is_none() {
            if self.active.is_none() || cx.is_cancelled() { return Ok(refusal(cancelled().into())); }
            if let Err(error) = cx.original_source_parent() { return Ok(refusal(error.into())); }
            let mut demand = TextCancellation::admit_demand(); demand.copy_bytes += std::mem::size_of::<Option<TextInvocationIdentity>>();
            if !permits(cx.retained_grant(), demand) { return Ok(pending()); }
            let mut cursor = None;
            let turn = match run(cx, |effect| {
                if effect.remaining_work_units().unwrap_or(0) < 2 { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
                let mut turn = TextCancellation::admit(&mut cursor, effect);
                if let Ok(Some(progress)) = &mut turn.result { assert!(effect.performed(1).expect("funded cancellation identity")); progress.copied_bytes += std::mem::size_of::<Option<TextInvocationIdentity>>(); }
                turn
            }) { Ok(Some(turn)) => turn, Ok(None) => return Ok(pending()), Err(error) => return Ok(refusal(error)) };
            match turn.result {
                Ok(Some(progress)) => { self.cancel = cursor; self.cancel_id = Some(TextInvocationIdentity::new(source, cx)); if let Err(error) = report(cx, progress) { self.cancel_failure = Some(error.into()); } return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }); },
                Ok(None) => return Ok(pending()), Err(error) => return Ok(refusal(error.into())),
            }
        }
        if !self.cancel_id.as_ref().is_some_and(|identity| identity.matches(source, cx)) { return Ok(pending()); }
        if self.cancel_close_failure.is_some() || self.cancel_close_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.cancel_close_failure, &mut self.cancel_close_place, cx) { Ok(Some(error)) | Err(error) => Ok(refusal(error)), Ok(None) => Ok(pending()) }; }
        let body = cx.retained_grant().maximum_copy_bytes;
        let required = if self.cancel.as_ref().unwrap().closing() { Ok(Default::default()) }
            else if let Some(materialize) = &self.cancel_materialize { if materialize.terminal_is_empty() { Ok(slot_demand::<WireMaterialize>()) } else if materialize.ready() { Ok(WireMaterialize::take_demand()) } else if self.cancel_payload.is_some() { materialize.close_demand(body).map(|(d, _)| d).map_err(Into::into) } else { materialize.demand(body, cx.fuel_remaining()).map(|(d, _)| d).map_err(Into::into) } }
            else if self.cancel_wire.is_some() { Ok(WireMaterialize::admit_demand()) }
            else if self.cancel_payload.is_some() { Ok(RetirementDemand { copy_bytes: 2 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() }) }
            else if self.cancel.as_ref().unwrap().ready() { Ok(TextCancellation::take_demand()) }
            else { self.cancel.as_ref().unwrap().demand(source, body) };
        match required {
            Ok(demand) => if let Err(error) = cx.admit_supply(demand) { self.cancel_failure = Some(error.into()); return Ok(pending()); },
            Err(error) => { self.cancel_failure = Some(as_failure(error)); self.cancel.as_mut().unwrap().begin_close(); if let Some(materialize) = &mut self.cancel_materialize { materialize.begin_close(); } return Ok(pending()); }
        }
        let original_closed = self.active.is_none();
        let orphan = original_closed && !self.cancel.as_ref().unwrap().matched() && !self.cancel.as_ref().unwrap().closing();
        if (cx.is_cancelled() && !self.cancel_canceled) || orphan || (self.cancel_failure.is_some() && !self.cancel.as_ref().unwrap().closing()) {
            let demand = RetirementDemand { copy_bytes: 4 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if !permits(cx.retained_grant(), demand) { return Ok(pending()); }
            let caller_canceled = cx.is_cancelled();
            let turn = match run(cx, |effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                if effect.remaining_work_units()? < 4 { return Ok(None); } if !effect.performed(4)? { return Err(invalid()); }
                if caller_canceled { self.cancel_canceled = true; } else if orphan { self.cancel_failure = Some(cancelled().into()); }
                self.cancel.as_mut().unwrap().begin_close(); if let Some(materialize) = &mut self.cancel_materialize { materialize.begin_close(); }
                Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            }) { Ok(Some(turn)) => turn, Ok(None) => return Ok(pending()), Err(error) => return Ok(refusal(error)) };
            return match turn { Ok(Some(progress)) => { if let Err(error) = report(cx, progress) { return Ok(refusal(error.into())); } Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }) }, Ok(None) => Ok(pending()), Err(error) => Ok(refusal(error.into())) };
        }
        let original = self.active.as_ref().and_then(TextInvocation::binding);
        let cancel = self.cancel.as_mut().unwrap();
        let mut progress = RetainedCloneProgress::default(); let mut outcome = None; let mut posted = false;
        let proceed = !cx.should_yield() && !cx.is_cancelled(); let mut callback = |_| proceed;
        if cancel.closing() {
            match run(cx, |effect| cancel.close_step(source, effect, &mut callback)) {
                Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => outcome = Some(as_failure(error)) },
                Ok(None) => {}, Err(error) => outcome = Some(error.into()),
            }
        } else if self.cancel_materialize.as_ref().is_some_and(WireMaterialize::terminal_is_empty) {
            match remove_slot(&mut self.cancel_materialize, cx) { Ok(Some(value)) => { progress = value; posted = true; }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
        } else if let Some(materialize) = &mut self.cancel_materialize {
            if materialize.ready() {
                match run(cx, |effect| materialize.take(&mut self.cancel_payload, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => { progress = value.unwrap_or_default();  }, Err(error) => outcome = Some(error.into()) }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
            } else if self.cancel_payload.is_some() {
                match run(cx, |effect| materialize.close_step(effect.grant().maximum_copy_bytes, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => { progress = error.retained_progress(); outcome = Some(error.into()); } }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
            } else {
                match run(cx, |effect| materialize.step(effect.grant().maximum_copy_bytes, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => { progress = error.retained_progress(); outcome = Some(error.into()); } }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
            }
        } else if self.cancel_wire.is_some() {
            match run(cx, |effect| WireMaterialize::admit(&mut self.cancel_wire, &mut self.cancel_materialize, effect)) { Ok(Some(turn)) => match turn.result { Ok(value) => progress = value.unwrap_or_default(), Err(error) => outcome = Some(error.into()) }, Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
        } else if self.cancel_payload.is_some() {
            let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            match run(cx, |effect| -> Result<Option<RetainedCloneProgress>, ValueError> { if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 { return Ok(None); } if !effect.performed(2)? { return Err(invalid()); } cancel.begin_close(); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }) { Ok(Some(Ok(value))) => progress = value.unwrap_or_default(), Ok(Some(Err(error))) => outcome = Some(error.into()), Ok(None) => {}, Err(error) => outcome = Some(error.into()) }
        } else if cancel.ready() {
            match run(cx, |effect| cancel.take(&mut self.cancel_wire, effect)) {
                Ok(Some(turn)) => match turn.result { Ok(value) => progress = value.unwrap_or_default(), Err(error) => outcome = Some(error.into()) },
                Ok(None) => {}, Err(error) => outcome = Some(error.into()),
            }
        } else {
            match run(cx, |effect| cancel.step(source, original, original_closed, effect, &mut callback)) {
                Ok(Some(turn)) => match turn.result { Ok(value) => progress = value, Err(error) => { progress = cancel.progress(); outcome = Some(as_failure(error)); } },
                Ok(None) => {}, Err(error) => outcome = Some(error.into()),
            }
        }
        if let Some(error) = outcome { if self.cancel_failure.is_none() { self.cancel_failure = Some(error); } else { self.cancel_close_failure = Some(error); } }
        if !posted { if let Err(error) = report(cx, progress) { if self.cancel_failure.is_none() { self.cancel_failure = Some(error.into()); } else if self.cancel_close_failure.is_none() { self.cancel_close_failure = Some(error.into()); } else { return Ok(refusal(error.into())); } } }
        if !cancel.terminal_is_empty() { return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }); }
        if self.cancel_materialize.as_ref().is_some_and(WireMaterialize::terminal_is_empty) {
            return match remove_slot(&mut self.cancel_materialize, cx) { Ok(Some(extra)) => Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }), Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => Ok(refusal(error)) };
        }
        if let Some(materialize) = &mut self.cancel_materialize {
            materialize.begin_close();
            match run(cx, |effect| materialize.close_step(effect.grant().maximum_copy_bytes, effect)) {
                Ok(Some(turn)) => match turn.result { Ok(extra) => { if let Err(error) = report(cx, extra) { return Ok(refusal(error.into())); } return Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }); }, Err(error) => return Ok(refusal(error.into())) },
                Ok(None) => return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => return Ok(refusal(error)),
            }
        }
        if (self.cancel_canceled || self.cancel_failure.is_some() || self.cancel_failure_place.is_some()) && (self.cancel_payload.is_some() || (self.cancel_disposal.is_some() && self.cancel_wire.is_none())) {
            return match dispose_wire(&mut self.cancel_payload, &mut self.cancel_disposal, cx) { Ok(Some(extra)) => Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }), Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => Ok(refusal(error)) };
        }
        if (self.cancel_canceled || self.cancel_failure.is_some() || self.cancel_failure_place.is_some()) && (self.cancel_wire.is_some() || self.cancel_disposal.is_some()) {
            return match dispose_wire(&mut self.cancel_wire, &mut self.cancel_disposal, cx) { Ok(Some(extra)) => Ok(ExtensionInvokeStep { retained_progress: progress.saturating_add(extra), ..pending() }), Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(error), payload: None }) };
        }
        let removed = match remove_lane(&mut self.cancel, &mut self.cancel_id, cx) { Ok(Some(value)) => value, Ok(None) => return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }), Err(error) => return Ok(refusal(error)) };
        progress = progress.saturating_add(removed);
        if self.cancel_failure.is_some() || self.cancel_failure_place.is_some() {
            return match flow_extension_sdk::admit_evaluation_failure(&mut self.cancel_failure, &mut self.cancel_failure_place, cx) {
                Ok(Some(error)) | Err(error) => Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(error), payload: None }),
                Ok(None) => Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() }),
            };
        }
        let payload = self.cancel_payload.take();
        if self.cancel_canceled { self.cancel_canceled = false; return Ok(ExtensionInvokeStep { retained_progress: progress, refusal: Some(cancelled().into()), payload: None }); }
        Ok(ExtensionInvokeStep { retained_progress: progress, payload, refusal: None })
    }
}

fn quote_error(value: TextInvocationFailure) -> ValueError { match value { TextInvocationFailure::Native(error) | TextInvocationFailure::Request(TextRequestFailure::Native(error)) => error, TextInvocationFailure::Request(TextRequestFailure::Json(error)) => error.into_value_error(), TextInvocationFailure::Source(_) | TextInvocationFailure::Wire(_) => invalid() } }
impl ExtensionResourceOwner for TextExtensionResources {
    fn begin_claim(&mut self, session: &str) {
        flow_extension_sdk::begin_drawing_claim(self.sessions.ticket(session));
    }
    fn claim(&mut self, claim: &ExtensionClaim) -> Result<(), Fault> {
        flow_extension_sdk::claim_drawing_handles(self.sessions.ticket(&claim.session), claim.handles.clone());
        if claim.handles.is_empty() {
            self.sessions.forget(&claim.session);
        }
        Ok(())
    }
    fn invoke(&mut self, capability: &str, request: &[u8], cx: &mut StepContext<'_>) -> Result<ExtensionInvokeStep, Fault> {
        match capability {
            "evaluate" | "evaluateCancel" => self.evaluation.invoke(capability, request, cx),
            "readText" => self.read(request, cx),
            "readTextCancel" => self.cancel_read(request, cx),
            _ => Err(Fault::new(FaultOrigin::Plugin, FaultCode::new("extension.unknown-capability"), "unknown Draw capability")),
        }
    }
    fn cancel_inference(&self, cancellation_id: &str) -> bool { self.evaluation.cancel_inference(cancellation_id) }
    fn begin_close(&mut self) {
        self.closing = true; self.evaluation.begin_close();
        if let Some(cancel) = &mut self.cancel { cancel.begin_close(); }
        if let Some(materialize) = &mut self.cancel_materialize { materialize.begin_close(); }
        if let Some(materialize) = &mut self.active_materialize { materialize.begin_close(); }
        if let Some(active) = &mut self.active { active.begin_close(); }
    }
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.cancel_close_failure.is_some() || self.cancel_close_place.is_some() { return Ok(semio_framework_job::original_domain_failure_demand::<Failure>()); }
        if let Some(cancel) = &self.cancel { if !cancel.terminal_is_empty() { return cancel.close_demand(&[], body).map_err(quote_error); } }
        if let Some(materialize) = &self.cancel_materialize { return if materialize.terminal_is_empty() { Ok(slot_demand::<WireMaterialize>()) } else { Ok(materialize.close_demand(body)?.0) }; }
        if self.cancel_payload.is_some() || (self.cancel_disposal.is_some() && self.cancel_wire.is_none()) { return disposal_demand(&self.cancel_payload, &self.cancel_disposal, body); }
        if self.cancel_wire.is_some() || self.cancel_disposal.is_some() { return disposal_demand(&self.cancel_wire, &self.cancel_disposal, body); }
        if self.cancel_close_failure.is_some() || self.cancel_close_place.is_some() || self.cancel_failure.is_some() || self.cancel_failure_place.is_some() { return Ok(semio_framework_job::original_domain_failure_demand::<Failure>()); }
        if self.cancel.is_some() { return Ok(lane_demand::<TextCancellation>()); }
        if self.active_close_failure.is_some() || self.active_close_place.is_some() { return Ok(semio_framework_job::original_domain_failure_demand::<Failure>()); }
        if let Some(active) = &self.active { if !active.terminal_is_empty() { return active.close_demand(&[], body, u64::MAX).map_err(quote_error)?.ok_or_else(invalid); } }
        if let Some(materialize) = &self.active_materialize { return if materialize.terminal_is_empty() { Ok(slot_demand::<WireMaterialize>()) } else { Ok(materialize.close_demand(body)?.0) }; }
        if self.active_payload.is_some() || (self.active_disposal.is_some() && self.active_wire.is_none()) { return disposal_demand(&self.active_payload, &self.active_disposal, body); }
        if self.active_wire.is_some() || self.active_disposal.is_some() { return disposal_demand(&self.active_wire, &self.active_disposal, body); }
        if self.active_close_failure.is_some() || self.active_close_place.is_some() || self.active_failure.is_some() || self.active_failure_place.is_some() { return Ok(semio_framework_job::original_domain_failure_demand::<Failure>()); }
        if self.active.is_some() { return Ok(lane_demand::<TextInvocation>()); }
        self.evaluation.retirement_demands(body)
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<PluginLifecycleStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        if self.cancel_close_failure.is_some() || self.cancel_close_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.cancel_close_failure, &mut self.cancel_close_place, cx) { Ok(Some(error)) | Err(error) => Err(error), Ok(None) => Ok(PluginLifecycleStep::Progress(Default::default())) }; }
        if let Some(cancel) = &mut self.cancel {
            if !cancel.terminal_is_empty() {
                let demand = cancel.close_demand(&[], body).map_err(quote_error)?;
                let step = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
                    let mut callback = |_| false; let turn = cancel.close_step(&[], effect, &mut callback);
                    let result: Result<RetainedCloneStep, ValueError> = match turn.result { Ok(progress) => Ok(RetainedCloneStep::Progress(progress)), Err(error) => { let progress = failure_progress(&error); self.cancel_close_failure = Some(as_failure(error)); Ok(RetainedCloneStep::Progress(progress)) } };
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: turn.work })
                })?;
                return Ok(PluginLifecycleStep::Progress(step.progress()));
            }
        }
        if self.cancel_materialize.as_ref().is_some_and(WireMaterialize::terminal_is_empty) { let progress = remove_slot(&mut self.cancel_materialize, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if let Some(materialize) = &mut self.cancel_materialize {
            let demand = materialize.close_demand(body)?.0;
            let step = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| { let turn = materialize.close_step(body, effect); RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work }) })?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.cancel_payload.is_some() || (self.cancel_disposal.is_some() && self.cancel_wire.is_none()) { let progress = dispose_wire(&mut self.cancel_payload, &mut self.cancel_disposal, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if self.cancel_wire.is_some() || self.cancel_disposal.is_some() { let progress = dispose_wire(&mut self.cancel_wire, &mut self.cancel_disposal, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if self.cancel_close_failure.is_some() || self.cancel_close_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.cancel_close_failure, &mut self.cancel_close_place, cx) { Ok(Some(error)) | Err(error) => Err(error), Ok(None) => Ok(PluginLifecycleStep::Progress(Default::default())) }; }
        if self.cancel_failure.is_some() || self.cancel_failure_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.cancel_failure, &mut self.cancel_failure_place, cx) { Ok(Some(error)) | Err(error) => Err(error), Ok(None) => Ok(PluginLifecycleStep::Progress(Default::default())) }; }
        if self.cancel.is_some() { let progress = remove_lane(&mut self.cancel, &mut self.cancel_id, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if self.active_close_failure.is_some() || self.active_close_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.active_close_failure, &mut self.active_close_place, cx) { Ok(Some(error)) | Err(error) => Err(error), Ok(None) => Ok(PluginLifecycleStep::Progress(Default::default())) }; }
        if let Some(active) = &mut self.active {
            if !active.terminal_is_empty() {
                let demand = active.close_demand(&[], body, u64::MAX).map_err(quote_error)?.ok_or_else(invalid)?;
                let step = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
                    let mut callback = |_| false; let turn = active.close_step(&[], effect, &mut callback);
                    let result: Result<RetainedCloneStep, ValueError> = match turn.result { Ok(progress) => Ok(RetainedCloneStep::Progress(progress)), Err(error) => { let progress = failure_progress(&error); self.active_close_failure = Some(as_failure(error)); Ok(RetainedCloneStep::Progress(progress)) } };
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: turn.work })
                })?;
                return Ok(PluginLifecycleStep::Progress(step.progress()));
            }
        }
        if self.active_materialize.as_ref().is_some_and(WireMaterialize::terminal_is_empty) { let progress = remove_slot(&mut self.active_materialize, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if let Some(materialize) = &mut self.active_materialize {
            let demand = materialize.close_demand(body)?.0;
            let step = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| { let turn = materialize.close_step(body, effect); RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work }) })?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.active_payload.is_some() || (self.active_disposal.is_some() && self.active_wire.is_none()) { let progress = dispose_wire(&mut self.active_payload, &mut self.active_disposal, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if self.active_wire.is_some() || self.active_disposal.is_some() { let progress = dispose_wire(&mut self.active_wire, &mut self.active_disposal, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if self.active_close_failure.is_some() || self.active_close_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.active_close_failure, &mut self.active_close_place, cx) { Ok(Some(error)) | Err(error) => Err(error), Ok(None) => Ok(PluginLifecycleStep::Progress(Default::default())) }; }
        if self.active_failure.is_some() || self.active_failure_place.is_some() { return match flow_extension_sdk::admit_evaluation_failure(&mut self.active_failure, &mut self.active_failure_place, cx) { Ok(Some(error)) | Err(error) => Err(error), Ok(None) => Ok(PluginLifecycleStep::Progress(Default::default())) }; }
        if self.active.is_some() { let progress = remove_lane(&mut self.active, &mut self.active_id, cx)?.unwrap_or_default(); return Ok(PluginLifecycleStep::Progress(progress)); }
        if !self.evaluation.terminal_is_empty() { return self.evaluation.close_step(cx); }
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }
    fn terminal_is_empty(&self) -> bool {
        self.closing && self.active.is_none() && self.active_id.is_none() && self.active_wire.is_none() && self.active_materialize.is_none() && self.active_payload.is_none() && self.active_disposal.is_none() && self.active_failure.is_none() && self.active_failure_place.is_none() && self.active_close_failure.is_none() && self.active_close_place.is_none() && self.cancel.is_none() && self.cancel_id.is_none() && self.cancel_wire.is_none() && self.cancel_materialize.is_none() && self.cancel_payload.is_none() && self.cancel_disposal.is_none() && self.cancel_failure.is_none() && self.cancel_failure_place.is_none() && self.cancel_close_failure.is_none() && self.cancel_close_place.is_none() && self.evaluation.terminal_is_empty()
    }
}
