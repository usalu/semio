//! ♻️ The same SDK instance completes more distinct keys than its live evaluation capacity.

use super::*;
use neural_engine::{ChannelSpec, EvalError, Operator, OperatorImpl, OperatorInfo, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, ValueRetirement};
use semio_framework_job::StepContext;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, ValueRefusalKind};
use std::mem::size_of;
use super::tests::{admitted, close_admitted};

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1048576,
    maximum_release_bytes: 256 * 1024 * 1024, maximum_depth: 1024,
};

struct CapacityEcho;

impl Operator for CapacityEcho {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> { Ok(input.clone()) }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size_of::<EchoJob>(), ..Default::default() };
        if grant.maximum_depth == 0 || !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "echo fixture plan needs its original grant").into(), input));
        }
        let job = EchoJob { input: Some(input), retirement: ValueRetirement::default(), receipt: Default::default(), cancelled: false };
        Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> { Ok(size_of::<EchoJob>()) }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(1) }
}

struct EchoJob {
    input: Option<Dictionary>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    cancelled: bool,
}

impl OperatorJob for EchoJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = Default::default();
        if self.cancelled || cx.is_cancelled() {
            return Ok((OperatorJobStep::Cancelled(self.progress()), self.receipt));
        }
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 {
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
        }
        self.receipt.copied_items = 1;
        cx.consume_retained(self.receipt).map_err(OperatorWorkFailure::from)?;
        cx.consume_fuel(1);
        Ok((OperatorJobStep::Done(self.input.take().unwrap()), self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress { self.receipt }
    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_step_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_step_depth_demand(&self) -> Result<usize, ValueError> { Ok(1) }
    fn progress(&self) -> OperatorProgress {
        OperatorProgress { units_done: usize::from(self.input.is_none()), units_total: 1, phase: "echo" }
    }
    fn cancel(&mut self) { self.cancelled = true; }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { self.retirement.next_copy_byte_demand() }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { self.retirement.next_capacity_byte_demand(copy) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { self.retirement.next_release_byte_demand() }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement.next_depth_demand()?.max(usize::from(self.input.is_some()))) }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let grant = effect.grant();
        if self.input.is_none() {
            return self.retirement.close_step(grant.maximum_copy_bytes, effect);
        }
        let before = effect.performed_work();
        let result = if grant.maximum_items > 0 && grant.maximum_depth > 0 {
            effect.performed(1).map(|paid| {
                if paid {
                    self.retirement = ValueRetirement::from_dictionary(self.input.take().unwrap());
                }
                RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(paid), ..Default::default() })
            }).map_err(Into::into)
        } else {
            Ok(RetainedCloneStep::Progress(Default::default()))
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - before })
    }

    fn terminal_is_empty(&self) -> bool { self.input.is_none() && self.retirement.terminal_is_empty() }
}

fn wire_reply(owner: &mut ExtensionEvaluationResources, caller: &mut semio_framework_job::OriginalJobFixtureCaller, request: &[u8]) -> serde_json::Value {
    for _ in 0..4096 {
        let step = caller.turn(GRANT, |cx| evaluate_invoke_json(owner, request, cx).map_err(Into::into)).unwrap();
        assert_eq!(step.retained_progress, caller.receipt());
        assert!(step.refusal.is_none(), "{:?}", step.refusal);
        if let Some(bytes) = step.payload {
            let limits = semio_framework_pack::record::DecodeOptions::default().limits;
            let reply = semio_framework_pack::record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
            let logical = serde_json::Value::from(&reply);
            evaluation_retire_cold(reply);
            evaluation_retire_cold(bytes);
            return logical;
        }
    }
    panic!("evaluate invocation yielded no original answer");
}

#[test]
fn completed_evaluation_keys_release_capacity_for_later_invocations() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/♻️evaluation-capacity/🔣️.json")).unwrap();
    let operator = fixture["operatorId"].as_str().unwrap();
    let channel = fixture["channel"].as_str().unwrap();
    let mut source = Registry::new();
    source.register_operator(
        OperatorInfo {
            id: operator.into(), extension: "test".into(), name: "Capacity echo".into(),
            inputs: vec![ChannelSpec::any(channel)],
            outputs: vec![ChannelSpec::named("Echo", channel, channel, "Echoed original value")],
            ..Default::default()
        },
        vec![OperatorImpl { schemas: vec![], operator: Box::new(CapacityEcho) }],
        &[],
    );
    let (mut owner, mut caller) = admitted(source);
    let input = serde_json::to_string(&fixture["output"]).unwrap();
    let pending_hash = fixture["pendingNodeHash"].as_u64().unwrap();
    let pending_request = serde_json::to_vec(&serde_json::json!({
        "neuronId": "pending-capacity-witness", "operatorId": operator, "inputJson": input,
        "nodeHash": pending_hash, "roundUnits": fixture["pendingRoundUnits"],
    })).unwrap();
    assert_eq!(wire_reply(&mut owner, &mut caller, &pending_request)["done"], false);

    let keys = fixture["nodeHashes"].as_array().unwrap();
    assert!(keys.len() > EVALUATION_JOB_CAPACITY);
    for key in keys {
        let request = serde_json::to_vec(&serde_json::json!({
            "neuronId": format!("evaluation-{key}"),
            "operatorId": operator,
            "inputJson": input,
            "nodeHash": key,
            "roundUnits": fixture["roundUnits"],
        })).unwrap();
        let reply = wire_reply(&mut owner, &mut caller, &request);
        assert_eq!(reply["done"], true, "key {key} must finish on the same worker");
        assert_eq!(reply["output"], fixture["output"]);
    }

    let request = EvaluateRequest {
        neuron_id: "cold capacity request".into(), operator_id: operator.into(), input_json: input,
        node_hash: fixture["coldNodeHash"].as_u64().unwrap(), dependency_json: String::new(),
        operator_version: String::new(), cancellation_id: String::new(), window_id: String::new(),
        window_kind_id: String::new(), extension_id: String::new(), round_units: 0,
        resume: false, external_result: None,
    };
    let request_pointer = request.operator_id.as_ptr();
    let (reply, heap) = {
        let registry = owner.registry().unwrap();
        let unfunded = caller.turn(GRANT, |cx| {
            let mut reply = None;
            cx.with_original_work_loan(0, cx.deadline_us(), |cx| {
                reply = Some(evaluate_step_envelope_cold(registry, request, cx));
                Ok(())
            })?;
            Ok(reply.unwrap())
        }).unwrap();
        assert_eq!(unfunded.retirement_progress, Default::default());
        assert!(unfunded.refusal.is_none());
        let request = unfunded.returned_request.unwrap();
        assert_eq!(request.operator_id.as_ptr(), request_pointer);
        let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..GRANT };
        let blocked = caller.turn(denied, |cx| Ok(evaluate_step_envelope_cold(registry, request, cx))).unwrap();
        assert_eq!(blocked.retirement_progress, Default::default());
        assert!(blocked.refusal.is_none());
        let request = blocked.returned_request.unwrap();
        assert_eq!(request.operator_id.as_ptr(), request_pointer);
        let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
            caller.turn(GRANT, |cx| {
                let reply = evaluate_step_envelope_cold(registry, request, cx);
                cx.consume_retained(reply.retirement_progress)?;
                cx.consume_fuel(reply.retirement_progress.copied_items as u64);
                Ok(reply)
            })
        });
        (result.unwrap(), heap)
    };
    assert!(reply.refusal.is_none());
    assert_eq!(heap.requested_bytes, 0);
    assert!(heap.released_bytes >= operator.len());
    assert_eq!(reply.retirement_progress.released_bytes, heap.released_bytes);
    let request = reply.returned_request.unwrap();
    assert_eq!(request.operator_id.as_ptr(), request_pointer);
    let registry = owner.registry().unwrap();
    assert!(evaluation_progress(registry, operator, pending_hash).is_some());
    assert!(cancel_evaluation(registry, operator, pending_hash));
    evaluation_retire_cold(request);
    close_admitted(owner, caller, GRANT.maximum_copy_bytes);
}
