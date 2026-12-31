//! 🙅️ A plain refusal of one work step ends the retained job with that fault once and releases everything.
use semio_framework::{Fault, FaultCode, FaultOrigin};
use semio_framework_job::{Generation, InteractiveJob, OperationId, OriginalJobFixtureCaller, OriginalJobReturnOrigin, OriginalTurnFailure, StepContext};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::ValueError;
use semio_os_kernel as protocol;
use semio_plugin_decl_app::tool_contract::{ArtifactOwnedToolJobContext, ArtifactToolCompletion};
use semio_plugin_ownership::bounded_ownership::{plugin_typed_owner_demand, plugin_typed_owner_original};
use semio_plugin_retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob};
use semio_plugin_testing_caller::OriginalFixtureCaller;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::TestSnapshot;
use semio_plugin_testing_laws::artifact_app_laws::{fixture_mounted_policy, fixture_step, FixtureStepOutcome};
use semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::{job_close_grant, test_retained_command_payload, TestApp, TestCommand, TEST_RETAINED_COMMAND_TOOL};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const JOB_POLICY: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 1_048_576, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
const ORIGIN_POLICY: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 1_048_576, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
const MAXIMUM_TURNS: usize = 4096;

#[derive(Default)]
struct Witness {
    calls: AtomicUsize,
    quoted: AtomicUsize,
    owner_close_calls: AtomicUsize,
    released: AtomicUsize,
    dropped: AtomicUsize,
}

/// 🙅️ Stays pending for the fixture's steps, then refuses plainly while still owning its held bytes.
struct RefusingWork {
    code: String,
    message: String,
    pending_steps: usize,
    borrowed_preview: bool,
    held: Vec<u8>,
    closing: bool,
    witness: Arc<Witness>,
}

impl Drop for RefusingWork {
    fn drop(&mut self) {
        self.witness.dropped.fetch_add(1, Ordering::SeqCst);
    }
}

impl ArtifactCommandWork<TestApp> for RefusingWork {
    fn tool_id(&self) -> &'static str {
        TEST_RETAINED_COMMAND_TOOL
    }

    fn extent(&self, _: &TestCommand, _: &TestSnapshot, _: &protocol::InteractionState, _: Option<&ArtifactOwnedToolJobContext<TestApp>>) -> Option<usize> {
        Some(1)
    }

    fn admitted_work_demands(&self, input: &ArtifactCommandInputs<'_, TestApp>, cx: &StepContext<'_>) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        self.witness.quoted.fetch_add(1, Ordering::SeqCst);
        self.work_demands(input, cx.retained_grant().maximum_copy_bytes)
    }

    fn step(&mut self, _: &ArtifactCommandInputs<'_, TestApp>, _: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<TestApp>, OriginalTurnFailure> {
        if self.witness.calls.fetch_add(1, Ordering::SeqCst) < self.pending_steps {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "refusal", preview: b"refusal" });
        }
        Err(Fault::new(FaultOrigin::App, FaultCode::new(self.code.clone()), self.message.clone()).into())
    }

    fn preview_payload(&self) -> Option<&[u8]> {
        (self.borrowed_preview && self.witness.calls.load(Ordering::SeqCst) == 1 && !self.closing).then_some(self.held.as_slice())
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let bytes = self.held.capacity();
        if grant.maximum_items == 0 || grant.maximum_release_bytes < bytes {
            return Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: Default::default() });
        }
        drop(std::mem::take(&mut self.held));
        self.witness.released.fetch_add(bytes, Ordering::SeqCst);
        Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() } })
    }

    fn close_step_with_instance_owner(&mut self, _: Option<&semio_plugin_retained_command::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        self.witness.owner_close_calls.fetch_add(1, Ordering::SeqCst);
        self.close_step(cx)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.held.capacity())
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(1)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.held.capacity() == 0
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(std::mem::size_of::<Self>())
    }
}

fn prepare(origin: &mut OriginalJobReturnOrigin, cx: &mut StepContext<'_>) {
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if origin.body_ready() {
            return;
        }
        cx.with_retained_loan(ORIGIN_POLICY, |same| origin.admit(same).map(|_| ())).expect("original job return origin admission");
    }
    assert!(origin.body_ready(), "the job return origin admits within its turn bound");
}

fn job_step(job: &mut ArtifactRetainedCommandJob<TestApp>, origin: &mut OriginalJobReturnOrigin, cx: &mut StepContext<'_>) -> FixtureStepOutcome {
    prepare(origin, cx);
    let mut outcome = None;
    cx.with_retained_loan(JOB_POLICY, |same| {
        outcome = Some(fixture_step(job, same, origin.receiver()?));
        Ok(())
    })
    .expect("original job step");
    if !cx.is_cancelled() {
        prepare(origin, cx);
    }
    outcome.expect("original job step returned")
}

fn retire_owned<T: semio_framework_value::retirement::RetireOwned>(value: T, caller: &mut OriginalJobFixtureCaller) {
    let (mut source, mut active) = (Some(value), None);
    for _ in 0..100_000 {
        if source.is_none() && active.is_none() {
            return;
        }
        caller
            .turn(STOCK, |cx| {
                let demand = plugin_typed_owner_demand(&source, &active, cx.retained_grant().maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| plugin_typed_owner_original(&mut source, &mut active, effect))?;
                Ok(())
            })
            .expect("fixture owner retirement");
    }
    panic!("fixture owner remained in custody");
}

async fn refusal_law(name: &str) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).expect("fixture case");
    let code = case["code"].as_str().unwrap();
    let message = case["message"].as_str().unwrap();
    let pending_steps = case["pendingSteps"].as_u64().unwrap() as usize;
    let held_bytes = case["heldBytes"].as_u64().unwrap() as usize;
    let borrowed_preview = case["borrowedPreview"].as_bool().unwrap_or(false);
    let cancel = case["cancel"].as_str().unwrap();
    let ends = case["ends"].as_str().unwrap();
    let witness = Arc::new(Witness::default());

    let completion = ArtifactToolCompletion::<TestApp>::new();
    let consumer = completion.clone();
    let (mut payload, issuer) = test_retained_command_payload(completion).await;
    payload.work = Box::new(RefusingWork { code: code.into(), message: message.into(), pending_steps, borrowed_preview, held: vec![0xA5; held_bytes], closing: false, witness: witness.clone() });
    let mut job = ManuallyDrop::new(ArtifactRetainedCommandJob::new(payload));
    let mut origin = ManuallyDrop::new(OriginalJobReturnOrigin::empty());
    let policy = fixture_mounted_policy();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(41), Generation(3), STOCK, || Some(0), u64::MAX, 1 << 24);
    let mut decoder = caller.receipted_decoder(policy.preparation);
    assert!(caller.turn_with_decoder(policy.preparation, &mut decoder, |cx| job.test_admit_original_source(cx)).unwrap());

    let mut terminal = None;
    let mut preview_count = 0;
    for _ in 0..MAXIMUM_TURNS {
        let outcome = caller.turn(policy.maintenance, |cx| Ok(job_step(&mut job, &mut origin, cx))).unwrap();
        if let FixtureStepOutcome::Preview(ref bytes) = outcome {
            if borrowed_preview && bytes.len() == held_bytes && bytes.iter().all(|byte| *byte == 0xA5) {
                preview_count += 1;
                assert_eq!(witness.calls.load(Ordering::SeqCst), 1, "{name}: publication must finish before the source work resumes");
                if cancel == "after-preview" { caller.cancel().cancel_now(); }
            }
        }
        if cancel == "after-refusal" && witness.calls.load(Ordering::SeqCst) > pending_steps {
            caller.cancel().cancel_now();
        }
        if matches!(outcome, FixtureStepOutcome::Fault(_) | FixtureStepOutcome::Complete { .. } | FixtureStepOutcome::Cancelled) {
            terminal = Some(outcome);
            break;
        }
    }
    let terminal = terminal.unwrap_or_else(|| panic!("{name}: the refused operation never retired after {} work calls", witness.calls.load(Ordering::SeqCst)));

    if cancel == "after-publication" {
        caller.cancel().cancel_now();
        for _ in 0..64 {
            let later = caller.turn(policy.maintenance, |cx| Ok(job_step(&mut job, &mut origin, cx))).unwrap();
            assert!(!matches!(later, FixtureStepOutcome::Cancelled | FixtureStepOutcome::Complete { .. }), "{name}: a published fault stays the result, got {later:?}");
        }
    }

    job.begin_close();
    let mut released = 0;
    for _ in 0..100_000 {
        if job.terminal_is_empty() {
            break;
        }
        let grant = job_close_grant(&*job);
        let step = caller.turn_with_decoder(grant, &mut decoder, |cx| job.close_step(cx)).expect("original job close");
        assert!(step.progress().fits(grant), "{name}: close receipt {step:?} exceeds {grant:?}");
        released += step.progress().released_bytes;
    }
    assert!(job.terminal_is_empty(), "{name}: the job never reached its terminal-empty witness");
    drop(ManuallyDrop::into_inner(job));
    assert!(consumer.take_emit().expect("completion remains readable").is_none(), "{name}: a refused command publishes no emission");
    issuer.close(&mut caller);
    retire_owned(consumer, &mut caller);
    caller
        .turn(policy.close, |cx| {
            for _ in 0..OriginalFixtureCaller::maximum_turns() {
                if origin.terminal_is_empty() {
                    break;
                }
                cx.with_retained_loan(ORIGIN_POLICY, |same| origin.close_step(same).map(|_| ())).expect("original job return origin close");
            }
            assert!(origin.terminal_is_empty());
            Ok(())
        })
        .unwrap();
    drop(ManuallyDrop::into_inner(origin));
    while !decoder.terminal_is_empty() {
        caller
            .turn(STOCK, |cx| {
                decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
                decoder.close_on_source(cx)?;
                Ok(())
            })
            .unwrap();
    }
    caller.retire(STOCK);

    match ends {
        "cancelled" => assert!(matches!(terminal, FixtureStepOutcome::Cancelled), "{name}: a cancelled command ends cancelled, got {terminal:?}"),
        _ => {
            let FixtureStepOutcome::Fault(detail) = terminal else { panic!("{name}: expected the work's own fault {code}, got {terminal:?}") };
            let fault = semio_framework_diagnostic::try_decode_fault_bytes(&detail).expect("the published detail is a typed fault");
            assert_eq!((fault.code.0.as_str(), fault.message.as_str()), (code, message), "{name}");
            let oracle: serde_json::Value = serde_json::from_slice(&detail).expect("the independent JSON oracle accepts the published fault");
            assert_eq!((oracle["code"].as_str(), oracle["message"].as_str()), (Some(code), Some(message)), "{name}");
        }
    }
    if borrowed_preview { assert_eq!(preview_count, 1, "{name}: the complete dynamic preview must be published once"); }
    let expected_work_calls = if cancel == "after-preview" { 1 } else { pending_steps + 1 };
    assert_eq!(witness.calls.load(Ordering::SeqCst), expected_work_calls, "{name}: terminal work is never stepped again");
    assert!(witness.quoted.load(Ordering::SeqCst) > 0, "{name}: work demand is quoted through its vtable");
    assert!(witness.owner_close_calls.load(Ordering::SeqCst) > 0, "{name}: close is dispatched through the owner-aware hook");
    assert_eq!(witness.released.load(Ordering::SeqCst), held_bytes, "{name}: held memory is released exactly once");
    assert_eq!(witness.dropped.load(Ordering::SeqCst), 1, "{name}: the work itself is retired");
    assert!(released >= held_bytes + std::mem::size_of::<RefusingWork>(), "{name}: the close receipts account for the held memory and the work frame, got {released}");
}

#[semio_framework_async_macros::async_test]
async fn a_refusal_at_the_first_work_step_is_published_once_and_retires() {
    refusal_law("first-step").await;
}

#[semio_framework_async_macros::async_test]
async fn a_later_refusal_releases_the_memory_the_work_holds() {
    refusal_law("later-step-holding-memory").await;
}

#[semio_framework_async_macros::async_test]
async fn a_refusal_as_a_cancel_arrives_ends_cancelled() {
    refusal_law("cancel-arrives").await;
}

#[semio_framework_async_macros::async_test]
async fn a_published_fault_stays_the_result_when_a_cancel_arrives_later() {
    refusal_law("cancel-after-published").await;
}

#[semio_framework_async_macros::async_test]
async fn a_work_owned_preview_is_paged_before_work_resumes_and_retires_on_refusal() {
    refusal_law("borrowed-preview-then-refusal").await;
}

#[semio_framework_async_macros::async_test]
async fn cancelling_after_a_work_owned_preview_retires_without_stepping_work_again() {
    refusal_law("borrowed-preview-then-cancel").await;
}
