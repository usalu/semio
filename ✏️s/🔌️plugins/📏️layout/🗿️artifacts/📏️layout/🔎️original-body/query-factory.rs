//! 🏭️ Prepares Layout's typed original job after protected actor receipt.
use super::*;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_plugin::reactor::jobs::{BoundedJob, BoundedJobFactory};
use semio_plugin_guest_contract::original_query_wire::OriginalQueryWire;
use semio_plugin_runtime_ops_document::{OriginalQueryFactory, admit_original_query_factory, original_query_factory_demands};

pub const QUERY_KIND: &str = "layout.original-query";
const KIND: &str = "s.layout.layout";
const STANDARD: &str = "1";
const SUBSET: &str = "*";
const SCHEMA: &str = "layout.layout";

struct LayoutQueryFactory {
    source: OriginalSourceBinding,
    pair: LayoutQueryPairAdmission,
    body: Option<LayoutOriginalBody>,
    admission: Option<LayoutReplayAdmission>,
    expected: OwnedSlot<PersistedDocumentHydrationIdentity>,
    schema: OwnedSlot<String>,
    envelope: Option<LayoutOriginalEnvelopeAdmission>,
    replay: Option<Box<dyn LayoutOriginalReplayRecipient>>,
}

impl LayoutQueryFactory {
    fn new(source: OriginalSourceBinding) -> Self {
        Self { source, pair: LayoutQueryPairAdmission::new(source), body: None, admission: None,
            expected: Default::default(), schema: Default::default(), envelope: None, replay: None }
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.source.matches(cx) { return Err(invalid("Layout query factory changed its original Source").into()); }
        Ok(())
    }
}

fn pay(cx: &mut StepContext<'_>, copy: usize, capacity: usize, release: usize, retiring: bool) -> Result<bool, ValueError> {
    let grant = cx.retained_grant();
    if (if retiring { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() })
        || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0
        || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < capacity || grant.maximum_release_bytes < release
    {
        return Ok(false);
    }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, released_bytes: release })?;
    cx.consume_fuel(1);
    Ok(true)
}

impl LayoutQueryFactory {
    fn admit_identity(&mut self, document: &str, cx: &mut StepContext<'_>) -> Result<bool, ValueError> {
        let copy = std::mem::size_of::<PersistedDocumentHydrationIdentity>() + std::mem::size_of::<String>() + std::mem::size_of::<LayoutReplayAdmission>();
        let capacity = document.len() + KIND.len() + STANDARD.len() + SUBSET.len() + SCHEMA.len();
        if !pay(cx, copy + capacity, capacity, 0, false)? { return Ok(false); }
        *self.expected.value = Some(PersistedDocumentHydrationIdentity {
            id: document.to_owned(),
            dialect: Some(ArtifactDialect { artifact_kind: KIND.to_owned(), standard: STANDARD.to_owned(), subset: SUBSET.to_owned() }),
        });
        *self.schema.value = Some(SCHEMA.to_owned());
        self.admission = Some(LayoutReplayAdmission::new(self.source, cx.original_absolute_deadline_us()));
        Ok(true)
    }
}

impl OriginalQueryFactory for LayoutQueryFactory {
    fn source(&self) -> OriginalSourceBinding { self.source }
    fn capability(&self) -> &'static str { QUERY_KIND }

    fn prepare(&mut self, request: &[u8], actor: &ActorId, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.body.is_none() {
            self.pair.advance(request, &mut self.body, cx)?;
            return Ok(false);
        }
        let Some(admission) = self.admission.as_mut() else {
            let frame = OriginalQueryWire::parse(request).ok_or_else(|| invalid("invalid Layout original query input"))?;
            self.admit_identity(frame.document, cx)?;
            return Ok(false);
        };
        admission.advance(&mut self.expected.value, &mut self.schema.value, actor, &mut self.envelope, &mut self.replay, cx)
    }

    fn take_job(&mut self, request: &mut Option<Vec<u8>>, actor: &mut Option<ActorId>, output: &mut Option<Box<dyn BoundedJob>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        Ok(prepare_original_query_job(request, actor, &mut self.body, &mut self.envelope, &mut self.replay, output, cx)?)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.pair.terminal_is_empty() { self.pair.close_step(cx)?; return Ok(false); }
        if let Some(admission) = self.admission.as_mut().filter(|value| !value.terminal_is_empty()) {
            admission.close_step(cx)?;
            return Ok(false);
        }
        if let Some(envelope) = self.envelope.as_mut().filter(|value| !value.terminal_is_empty()) {
            envelope.close_step(cx)?;
            return Ok(false);
        }
        if let Some(replay) = self.replay.as_mut() {
            if !replay.terminal_is_empty() {
                replay.close_step(cx)?;
                return Ok(false);
            }
            if pay(cx, std::mem::size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(), 0, std::mem::size_of_val(replay.as_ref()), true)? {
                self.replay.take();
            }
            return Ok(false);
        }
        if let Some(body) = self.body.as_mut().filter(|value| !body_closed(value)) {
            body.close_original_step(cx)?;
            return Ok(false);
        }
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = if !self.expected.terminal_is_empty() { self.expected.close_demands(copy)? }
            else if !self.schema.terminal_is_empty() { self.schema.close_demands(copy)? }
            else { return Ok(true); };
        semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            let poll = if !self.expected.terminal_is_empty() { self.expected.close_step(effect) } else { self.schema.close_step(effect) };
            match poll {
                RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work },
                RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(semio_framework_value::RetainedCloneStep::Progress),
                    work: turn.work,
                }),
            }
        })?;
        Ok(false)
    }

    fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.pair.terminal_is_empty() { return self.pair.retirement_demands(copy); }
        if let Some(admission) = self.admission.as_ref().filter(|value| !value.terminal_is_empty()) { return admission.retirement_demands(copy); }
        if let Some(envelope) = self.envelope.as_ref().filter(|value| !value.terminal_is_empty()) { return envelope.retirement_demands(copy); }
        if let Some(replay) = self.replay.as_ref() {
            return if replay.terminal_is_empty() {
                Ok(RetirementDemand { release_bytes: std::mem::size_of_val(replay.as_ref()),
                    copy_bytes: std::mem::size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(), depth: 1, ..Default::default() })
            } else { replay.retirement_demands(copy) };
        }
        if self.body.as_ref().is_some_and(|body| !body_closed(body)) { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if !self.expected.terminal_is_empty() { return self.expected.close_demands(copy); }
        if !self.schema.terminal_is_empty() { return self.schema.close_demands(copy); }
        Ok(Default::default())
    }

    fn terminal_is_empty(&self) -> bool {
        self.pair.terminal_is_empty()
            && self.admission.as_ref().is_none_or(LayoutReplayAdmission::terminal_is_empty)
            && self.body.as_ref().is_none_or(body_closed)
            && self.envelope.as_ref().is_none_or(LayoutOriginalEnvelopeAdmission::terminal_is_empty)
            && self.replay.is_none()
            && self.expected.terminal_is_empty()
            && self.schema.terminal_is_empty()
    }
}

pub(super) fn body_closed(body: &LayoutOriginalBody) -> bool {
    body.hydration.is_none() && body.hydration_failure_retirement.is_none()
        && body.pair_terminal_is_empty() && body.slots_terminal_are_empty()
}

pub const QUERY_FACTORY: BoundedJobFactory = BoundedJobFactory {
    demands: |_, input, restored, _| original_query_factory_demands::<LayoutQueryFactory>(input, restored),
    admit: |_, input, restored, cx| admit_original_query_factory(input, restored, QUERY_KIND, cx, LayoutQueryFactory::new),
};
