use super::*;
use semio_renderer_wgpu_app_runtime::{AppFrameAfterChrome, AppFrameBuild, AppFramePresentation, AppMailbox, AppRuntime, FrameBuildCursor, FrameEnginePackets, discard_frame_input_candidate};
use semio_renderer_wgpu_frame_actions::{AppInteractionState, FrameActionOwners};
use semio_renderer_wgpu_frame_transaction::FrameTransaction;
use semio_renderer_wgpu_host_plumbing::deadlines;
use semio_renderer_wgpu_runtime_mailbox::{RuntimeMailbox, RuntimePresentationWitness};
use semio_renderer_wgpu_shell_input::{PointerCapture, PresentedInputCandidateWitness};
use semio_renderer_wgpu_shell_state::ShellState;
use semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx;
use semio_renderer_wgpu_shell_view_panels::PanelsViewCtx;
use semio_renderer_wgpu_ui_engine_dump::chrome_ledger;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;
use std::sync::atomic::Ordering;
use semio_ui_draw_contract::DrawList;
use semio_ui_text::text::FontAtlas;
use semio_ui_draw_contract::IconAtlas;
use semio_ui_wgpu_input::InputState;
use semio_ui_wgpu_input::PointerModifiers;
use semio_ui_wgpu_hosting::cursor::SemioCursor;
use semio_ui_theme::theme::Theme;
use std::sync::Arc;


fn fixture_frame_grant() -> RetainedCloneGrant {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪙️authority/🖼️frame/🔣️.json")).expect("independent frame root authority");
    let grant = &fixture["grant"];
    RetainedCloneGrant { maximum_items: grant["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: grant["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: grant["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: grant["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: grant["maximumDepth"].as_u64().unwrap() as usize }
}

#[test]
fn frame_build_close_debits_and_retires_an_active_draw_append() {
    let mut candidate = DrawList::default();
    candidate.push_solid([1.0, 2.0, 3.0, 4.0], semio_ui_theme::Rgba::TRANSPARENT);
    let mut target = DrawList::default();
    let baseline = target.layers.len();
    let (token, _) = target.begin_retained_append(&mut candidate);
    let token = token.unwrap();
    let mut needs_capacity = false;
    for _ in 0..10_000 {
        if target.layers.len() > baseline && target.next_retained_append_cancel_demand(token).unwrap().maximum_capacity_bytes > 0 { needs_capacity = true; break; }
        let (step, _) = target.step_retained_append(token);
        assert!(matches!(step.unwrap(), semio_ui_draw_contract::RetainedAppendStep::Pending));
    }
    assert!(needs_capacity, "source backing must be partially retired before cancellation");
    let grant = fixture_frame_grant();
    let presentation = RuntimePresentationWitness { scene_revision: 1, input_generation: 0 };
    let mut cursor = FrameBuildCursor::new(presentation, grant);
    cursor.previous_draw = Some(target);
    let mut caller = semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(grant, OperationId(188), Generation(188));
    let short = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
    assert!(matches!(caller.limited(short, |cx| cursor.close_step(cx)).unwrap(), InteractiveJobCloseStep::Pending { progress } if progress.copied_items == 0));
    assert_eq!(caller.receipt(), RetainedCloneProgress::default());
    assert!(cursor.previous_draw.as_ref().unwrap().active_retained_append_token().is_some());
    let mut complete = false;
    for _ in 0..262_144 {
        let step = caller.limited(grant, |cx| cursor.close_step(cx)).unwrap();
        assert_eq!(caller.receipt(), step.progress());
        if matches!(step, InteractiveJobCloseStep::Complete { .. }) { complete = true; break; }
    }
    assert!(complete && cursor.terminal_is_empty());
    caller.finish();
}


#[cfg(not(target_arch = "wasm32"))]
#[test]
fn partial_control_deadline_publication_cannot_erase_another_owner_when_a_candidate_is_discarded() {
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🖱️ui/🖌️render/🧪️tests/🧫️fixtures/⏱️deadline/🔣️.json")).unwrap();
    for row in fixture["sources"].as_array().unwrap() {
        runtime.publish_shell_clock_deadline(row["shellDueUs"].as_f64().map(|value| value / 1_000_000.0));
        runtime.publish_retained_control_deadline(row["uiDueUs"].as_f64().map(|value| value / 1_000_000.0));
        assert_eq!(runtime.control_deadline_us(), row["expectedDueUs"].as_u64(), "{}", row["id"]);
        assert!(runtime.try_lock().unwrap().shell.input.presented_input_candidate_matches(witness));
    }
    let mut scheduler = ui_render::FrameScheduler::new();
    let key = semio_renderer_wgpu_host_plumbing::deadlines::RETAINED_CONTROL_CLOCK;
    runtime.publish_shell_clock_deadline(Some(1.4));
    runtime.publish_retained_control_deadline(Some(1.0));
    scheduler.replace_deadline(key, semio_renderer_wgpu_host_plumbing::deadlines::retained_control_deadline(runtime.control_deadline_us(), Some(0), 0.0));
    assert!(scheduler.should_render(1.0).is_some());
    runtime.publish_retained_control_deadline(Some(1.6));
    let mut candidate = Some(witness);
    assert!(semio_renderer_wgpu_app_runtime::discard_frame_input_candidate(&runtime, &mut candidate));
    assert!(candidate.is_none());
    assert_eq!(runtime.control_deadline_us(), Some(1_400_000));
    scheduler.replace_deadline(key, semio_renderer_wgpu_host_plumbing::deadlines::retained_control_deadline(runtime.control_deadline_us(), Some(1_000_000), 1.0));
    assert!(scheduler.should_render(1.0).is_none());
    assert_eq!(scheduler.next_deadline().map(|value| value.due), Some(1.4));
    assert!(scheduler.should_render(1.4).is_some());
    runtime.publish_shell_clock_deadline(Some(1.8));
    scheduler.replace_deadline(key, semio_renderer_wgpu_host_plumbing::deadlines::retained_control_deadline(runtime.control_deadline_us(), Some(1_400_000), 1.4));
    assert!(scheduler.should_render(1.4).is_none());
    assert!((scheduler.next_deadline().unwrap().due - 1.6).abs() < f64::EPSILON * 2.0);
    runtime.publish_shell_clock_deadline(None);
    assert_eq!(runtime.control_deadline_us(), Some(1_600_000));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn retained_clock_publication_preserves_the_live_frame_and_uses_its_completion_wake() {
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let wakes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let observed = wakes.clone();
    runtime.set_waker(Arc::new(move || {
        observed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }));
    let before = runtime.0.presentation_authority.current();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🖱️ui/🖌️render/🧪️tests/🧫️fixtures/⏱️deadline/🔣️.json")).unwrap();
    for row in fixture["bridges"].as_array().unwrap() {
        let seconds = row["dueUs"].as_f64().map(|microseconds| microseconds / 1_000_000.0);
        runtime.publish_retained_control_deadline(seconds);
        assert_eq!(runtime.0.retained_control_deadline_us.load(std::sync::atomic::Ordering::Acquire), row["dueUs"].as_u64().unwrap_or(u64::MAX), "{}", row["id"]);
        assert_eq!(runtime.0.presentation_authority.current(), before);
        assert!(runtime.try_lock().unwrap().shell.input.presented_input_candidate_matches(witness));
    }
    assert_eq!(wakes.load(std::sync::atomic::Ordering::SeqCst), 0, "deadline publication rides the existing frame completion; generic Wake would supersede this build");
    assert!(runtime.retained_control_deadline(0.0).is_none());
    let mut candidate = Some(witness);
    assert!(semio_renderer_wgpu_app_runtime::discard_frame_input_candidate(&runtime, &mut candidate));
    assert!(candidate.is_none());
}

fn frozen_clock() -> Option<u64> {
    Some(0)
}

fn inputs(now_ms: f64) -> FrameBuildInputs {
    FrameBuildInputs { wheel_zoom_deadline_ms: 500.0, now_ms }
}

/// 🎫️ A stepped outcome belongs to the session until it is CHECKED OUT — the same two-call order
/// `ActiveFrameBuild::advance` uses; without it the checked-out job is `None` and the directives
/// this law reads are invisible.
fn admit_deadline(job:FrameBuildJob,original:&mut semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1)->BatchJobSession<FrameBuildJob>{
    let mut source=original.turn_funded(1<<16,|cx|semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::pending(job,(cx.operation(),cx.generation())));
    let mut admitted=None;
    for _ in 0..256{
        if original.turn_funded(1<<16,|cx|source.admit_pending_batch(BatchDriveConfig{retained:cx.retained_grant(),site:"original-frame-deadline-law",stage:InteractiveStage::InteractiveStep,fuel_per_step:1,step_budget_us:1000000},&mut admitted,cx)).expect("original deadline admission"){
            assert!(source.terminal_is_empty());return admitted.take().expect("the completed admission hands its session to the caller");
        }
    }
    panic!("original deadline admission did not complete")
}

fn retire_fixture_phase(phase:&mut ActiveFramePhase,original:&mut semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1)->InteractiveJobCloseStep{
    original.turn(|cx|{let witness=cx.borrowed_original_cancel_token()?;retire_active_phase(phase,cx,witness)}).expect("same original phase close")
}

fn compute(inputs: FrameBuildInputs) -> FrameDirectives {
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(fixture_frame_grant(),7);
    let mut session=admit_deadline(FrameBuildJob::new(inputs),&mut original);
    let mut directives=None;
    for _ in 0..32{
        let poll=original.turn(|cx|session.step_on_original_caller(cx)).expect("same original deadline step");
        if !matches!(poll,semio_framework_job_worker::WorkerJobPoll::Outcome|semio_framework_job_worker::WorkerJobPoll::Terminal)||!session.checkout_outcome(){continue}
        let(grant,receipt)=session.take_checked_out_retained_step_receipt().expect("exact original deadline receipt");
        assert!(receipt.fits(grant));
        let complete=matches!(session.checked_out_outcome().unwrap(),Some(JobOutcomeView::Complete{..}));
        if complete{
            let mut acknowledged=false;for _ in 0..4{if original.turn(|cx|session.acknowledge_outcome(cx)).expect("same original outcome acknowledgement"){acknowledged=true;break;}}assert!(acknowledged,"the deadline outcome is acknowledged inside four original turns");
            directives=session.checked_out_job_mut().and_then(FrameBuildJob::take_directives);break;
        }
        session.resume().expect("same original deadline continuation");
    }
    let mut phase=ActiveFramePhase::Deadlines(session);
    for _ in 0..2000{if matches!(retire_fixture_phase(&mut phase,&mut original),InteractiveJobCloseStep::Complete{..}){break}}
    assert!(matches!(phase,ActiveFramePhase::Terminal));
    directives.expect("actual admitted deadline directives")
}

/// 🐛 `inputs()` fixes `wheel_zoom_deadline_ms` at 500.0 and the world3d deadline at 1_000.0 —
/// "not yet expired" for BOTH needs `now_ms` before the earlier of the two. Caught by the
/// standalone verify crate's real `cargo test` run (`🧪️frame-job-verify`), not by inspection —
/// see `📓️p3b-frame-building.md` §7 for why this file itself cannot be `cargo test`-ed directly.
#[test]
fn not_yet_expired_deadlines_are_kept() {
    let directives = compute(inputs(100.0));
    assert!(!directives.wheel_zoom_deadline_cleared);
}

#[test]
fn expired_deadline_is_reported() {
    let directives = compute(inputs(1_000.0));
    assert!(directives.wheel_zoom_deadline_cleared);
}

#[test]
fn stale_runtime_frame_generation_is_rejected() {
    assert!(generation_is_fresh(Generation(7), Generation(7)));
    assert!(!generation_is_fresh(Generation(8), Generation(7)));
}

#[test]
fn retained_frame_owner_turn_advances_once_and_charges_terminal_work() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧵️frame-turn-scheduling/🔣️.json")).unwrap_or_else(|_| panic!("frame turn fixture"));
    let turns = fixture["requests"][0]["remainingTurns"].as_u64().unwrap_or_else(|| panic!("frame turn count"));
    let mut calls = 0;
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(fixture_frame_grant());
    for turn in 0..turns {
        original.turn(|context|{
            let step=run_frame_owner_turn(context,1,|_|{calls+=1;(if turn+1==turns{ActiveFrameStep::Complete(None)}else{ActiveFrameStep::Pending},false)});
            assert!(matches!((turn+1==turns,step),(false,Some(ActiveFrameStep::Pending))|(true,Some(ActiveFrameStep::Complete(None)))));
            assert!(context.should_yield(),"the same original one-unit loan is exhausted");
        });
    }
    assert_eq!(calls, turns, "each retained Worker turn advances exactly once");
}

#[test]
fn cancellation_retires_deadline_apply_and_build_phases_to_terminal_empty() {
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(fixture_frame_grant(),7);
    let deadline=admit_deadline(FrameBuildJob::new(FrameBuildInputs{wheel_zoom_deadline_ms:0.0,now_ms:2.0}),&mut original);
    let mut phases=[ActiveFramePhase::Deadlines(deadline),ActiveFramePhase::ApplyPending(FrameDirectives{wheel_zoom_deadline_cleared:false})];
    for phase in &mut phases{
        for _ in 0..2000{if matches!(retire_fixture_phase(phase,&mut original),InteractiveJobCloseStep::Complete{..}){break}}
        assert!(matches!(phase,ActiveFramePhase::Terminal));
    }
}

#[test]
fn cancellation_retires_empty_preparation_to_terminal_empty() {
    let build = semio_renderer_wgpu_app_runtime::AppFrameBuild {
        retained: fixture_frame_grant(),
        input: semio_ui_prepared::PreparedRenderInput::try_new(1, 1, semio_ui_draw_contract::DrawList::default(), None, 0.0).unwrap_or_else(|_| panic!("empty fixture preparation admission")),
        input_candidate: None,
        engine_packets: semio_renderer_wgpu_app_runtime::FrameEnginePackets::default(),
        generation: Generation(1),
        cursor: semio_ui_wgpu_hosting::cursor::SemioCursor::Default,
        theme_dark: false,
        fullscreen: None,
        cursor_wake: None,
        #[cfg(not(target_arch = "wasm32"))]
        job_progress: None,
    };
    let mut phase = ActiveFramePhase::Prepare(build.into_preparation());
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(fixture_frame_grant());
    for _ in 0..100 {
        if matches!(retire_fixture_phase(&mut phase,&mut original), InteractiveJobCloseStep::Complete { .. }) {
            break;
        }
    }
    assert!(matches!(retire_fixture_phase(&mut phase,&mut original), InteractiveJobCloseStep::Complete { .. }));
}

#[cfg(not(target_arch = "wasm32"))]
fn runtime_with_presented_input_candidate() -> (semio_renderer_wgpu_app_runtime::AppMailbox, semio_renderer_wgpu_shell_input::PresentedInputCandidateWitness) {
    semio_renderer_wgpu_ui_engine_dump::chrome_ledger::begin_accessibility_visible_documents();
    let mut interaction = semio_renderer_wgpu_frame_actions::AppInteractionState {
        shell: semio_renderer_wgpu_shell_state::ShellState::new(Vec::new(), "frame-candidate-retirement".to_string(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native),
        input: semio_ui_wgpu_input::InputState::default(),
        theme: semio_ui_theme::Theme::default(),
        theme_dark: false,
        last_pointer_x: 0.0,
        last_pointer_y: 0.0,
        pointer_down: false,
        pointer_button: 0,
        pointer_capture: semio_renderer_wgpu_shell_input::PointerCapture::default(),
        pending_board_pointer: None,
        modifiers: semio_ui_wgpu_input::PointerModifiers::default(),
        space_pressed: false,
        wheel_zoom_deadline_ms: 0.0,
        text_streams: std::array::from_fn(|_| None),
        text_fault: None,
        frame_fault: None,
        text_cancel_pending: false,
        last_sync_pump_ms: 0.0,
    };
    let accepted = semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx::of(&mut interaction.shell).seal_presented_input_candidate(&semio_ui_theme::Theme::default()).expect("accepted A presented input candidate");
    assert!(semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(&mut interaction.shell).acknowledge_presented_input(&mut interaction.input, accepted), "baseline A is accepted before B is staged");
    let witness = semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx::of(&mut interaction.shell).seal_presented_input_candidate(&semio_ui_theme::Theme::default()).expect("stale B presented input candidate");
    let runtime = semio_renderer_wgpu_runtime_mailbox::RuntimeMailbox::new(semio_renderer_wgpu_app_runtime::AppRuntime {
        atlas: semio_ui_text::FontAtlas::builtin(),
        icons: semio_ui_draw_contract::IconAtlas::default(),
        icon_rebuild: None,
        icon_raster_scale: 1.0,
        interaction: Some(interaction),
        checkout: Default::default(),
        draw: semio_ui_draw_contract::DrawList::default(),
        overlay: semio_ui_draw_contract::DrawList::default(),
        pending_frame_deferred: None,
        frame_actions: semio_renderer_wgpu_frame_actions::FrameActionOwners::default(),
        pending_frame_maintenance_refusal: None,
        plugin_modules_root: Default::default(),
        native_hot_swap_scan: None,
        native_hot_swap_program: None,
        native_hot_swap_cursor: 0,
        native_reload_pending: false,
    });
    (runtime, witness)
}

#[cfg(not(target_arch = "wasm32"))]
fn close_active_frame(mut active: ActiveFrameBuild,original:&mut semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1) -> semio_renderer_wgpu_app_runtime::AppMailbox {
    let runtime = active.runtime.clone();
    active.begin_close();
    for _ in 0..262_144 {
        if matches!(original.turn(|cx|InteractiveJob::close_step(&mut active,cx)).expect("same original active frame close"), semio_framework_job::InteractiveJobCloseStep::Complete { .. }) {
            break;
        }
    }
    assert!(active.terminal_is_empty(), "the abandoned frame owner reaches terminal empty");
    runtime
}

#[cfg(not(target_arch = "wasm32"))]
fn assert_candidate_returned(runtime: &semio_renderer_wgpu_app_runtime::AppMailbox, witness: semio_renderer_wgpu_shell_input::PresentedInputCandidateWitness) {
    let mut runtime = runtime.try_lock().expect("test runtime lock");
    let interaction = runtime.interaction.as_mut().expect("test interaction owner");
    assert!(!interaction.shell.input.presented_input_candidate_matches(witness), "the abandoned frame returns its exact sealed input candidate");
    let successor = semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx::of(&mut interaction.shell).seal_presented_input_candidate(&semio_ui_theme::Theme::default()).expect("successor presented input candidate");
    assert_ne!(successor, witness, "the successor receives a fresh presentation witness");
    assert!(interaction.shell.input.presented_input_candidate_matches(successor), "the successor owns the one retained candidate slot");
    assert!(semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(&mut interaction.shell).acknowledge_presented_input(&mut interaction.input, successor), "the successor candidate remains publishable after abandonment");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn superseded_frame_build_returns_its_exact_presented_input_candidate() {
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let operation = OperationId(91);
    let generation = Generation(91);
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(fixture_frame_grant(),operation,generation);
    let presentation = semio_renderer_wgpu_runtime_mailbox::RuntimePresentationWitness { scene_revision: 1, input_generation: generation.0 };
    let mut transaction = semio_renderer_wgpu_frame_transaction::FrameTransaction::new(FrameDirectives::default(), operation, generation, fixture_frame_grant());
    let mut cursor = semio_renderer_wgpu_app_runtime::FrameBuildCursor::new(presentation, fixture_frame_grant());
    cursor.input_candidate = Some(witness);
    transaction.build_cursor = Some(cursor);
    let mut active = ActiveFrameBuild::new(runtime.clone(), FrameBuildInputs::default(), operation, generation, original.alias(), fixture_frame_grant());
    active.phase = ActiveFramePhase::Build(transaction);
    let runtime = close_active_frame(active,&mut original);
    assert_candidate_returned(&runtime, witness);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cancelled_frame_preparation_returns_its_exact_presented_input_candidate() {
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let operation = OperationId(92);
    let generation = Generation(92);
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(fixture_frame_grant(),operation,generation);
    let build = semio_renderer_wgpu_app_runtime::AppFrameBuild {
        retained: fixture_frame_grant(),
        input: semio_ui_prepared::PreparedRenderInput::try_new(1, generation.0, semio_ui_draw_contract::DrawList::default(), None, 0.0).unwrap_or_else(|_| panic!("empty prepared input")),
        input_candidate: Some(witness),
        engine_packets: semio_renderer_wgpu_app_runtime::FrameEnginePackets::default(),
        generation,
        cursor: semio_ui_wgpu_hosting::cursor::SemioCursor::Default,
        theme_dark: false,
        fullscreen: None,
        cursor_wake: None,
        job_progress: None,
    };
    let mut active = ActiveFrameBuild::new(runtime.clone(), FrameBuildInputs::default(), operation, generation, original.alias(), fixture_frame_grant());
    active.phase = ActiveFramePhase::Prepare(build.into_preparation());
    let runtime = close_active_frame(active,&mut original);
    assert_candidate_returned(&runtime, witness);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stale_completed_frame_returns_its_exact_presented_input_candidate() {
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let operation = OperationId(93);
    let generation = Generation(93);
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(fixture_frame_grant(),operation,generation);
    let frame = semio_renderer_wgpu_app_runtime::AppFramePresentation {
        retained: fixture_frame_grant(),
        packet: None,
        input_candidate: Some(witness),
        engine_packets: semio_renderer_wgpu_app_runtime::FrameEnginePackets::default(),
        generation,
        cursor: semio_ui_wgpu_hosting::cursor::SemioCursor::Default,
        theme_dark: false,
        fullscreen: None,
        cursor_wake: None,
        job_progress: None,
    };
    let mut active = ActiveFrameBuild::new(runtime.clone(), FrameBuildInputs::default(), operation, generation, original.alias(), fixture_frame_grant());
    active.phase = ActiveFramePhase::Terminal;
    active.completed = Some(frame);
    let runtime = close_active_frame(active,&mut original);
    assert_candidate_returned(&runtime, witness);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cancelled_after_chrome_frame_returns_its_exact_presented_input_candidate() {
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let operation = OperationId(94);
    let generation = Generation(94);
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(fixture_frame_grant(),operation,generation);
    let mut transaction = semio_renderer_wgpu_frame_transaction::FrameTransaction::new(FrameDirectives::default(), operation, generation, fixture_frame_grant());
    transaction.after_chrome =
        Some(semio_renderer_wgpu_app_runtime::AppFrameAfterChrome { retained: fixture_frame_grant(), resource_input: None, input_candidate: Some(witness), upload_rejected: None, draw_rejected: None, engine_packets: None, fullscreen: None, cursor_wake: None, job_progress: None, retirement: None });
    let mut active = ActiveFrameBuild::new(runtime.clone(), FrameBuildInputs::default(), operation, generation, original.alias(), fixture_frame_grant());
    active.phase = ActiveFramePhase::Build(transaction);
    let runtime = close_active_frame(active,&mut original);
    assert_candidate_returned(&runtime, witness);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn component_close_transiently_retires_the_creating_frame_and_admits_a_fresh_presentation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/♻️frame-close/🎟️transient-surface-close.json")).unwrap();
    let generation = |key: &str| Generation(fixture[key].as_u64().unwrap());
    let (runtime, witness) = runtime_with_presented_input_candidate();
    let operation = OperationId(95);
    let business = generation("businessGeneration");
    let creating = generation("creatingPresentationGeneration");
    let successor = generation("successorPresentationGeneration");
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(fixture_frame_grant(),operation,business);
    let presentation = semio_renderer_wgpu_runtime_mailbox::RuntimePresentationWitness { scene_revision: 1, input_generation: creating.0 };
    let mut transaction = semio_renderer_wgpu_frame_transaction::FrameTransaction::new(FrameDirectives::default(), operation, creating, fixture_frame_grant()).with_business_generation(business);
    let mut cursor = semio_renderer_wgpu_app_runtime::FrameBuildCursor::new(presentation, fixture_frame_grant());
    cursor.input_candidate = Some(witness);
    transaction.build_cursor = Some(cursor);
    let mut active = ActiveFrameBuild::new(runtime.clone(), FrameBuildInputs::default(), operation, business, original.alias(), fixture_frame_grant());
    active.phase = ActiveFramePhase::Build(transaction);

    let wake_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let wake_counter = Arc::clone(&wake_count);
    let mut handle = FrameBuildHandle::new();
    runtime.set_waker(Arc::new(move || {
        wake_counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }));
    handle.original_job=Some(active);
    handle.original_presentation_generation=Some(creating);
    let binding=original.turn(|cx|(cx.operation(),cx.generation(),cx.original_clock_binding(),cx.original_recipient_identity()));

    let stages = fixture["stages"].as_array().unwrap();
    let assert_stage = |handle: &FrameBuildHandle, stage: &serde_json::Value| {
        assert_eq!(handle.has_live_session(), stage["liveSession"].as_bool().unwrap());
        assert_eq!(handle.original_presentation_generation.map(|value| value.0), stage["retainedGeneration"].as_u64());
        assert_eq!(handle.original_event_terminal_is_empty(), stage["externalCloseMayStart"].as_bool().unwrap());
    };
    assert_stage(&handle, &stages[0]);
    for _ in 0..262_144 {
        if !handle.has_live_session() {
            break;
        }
        assert!(!original.turn(|cx|handle.retire_for_component_surface_close_step(cx)).expect("same original transient close"));
    }
    assert_stage(&handle, &stages[1]);
    for _ in 0..4 {
        if handle.original_event_terminal_is_empty() {
            break;
        }
        original.turn(|cx|handle.retire_for_component_surface_close_step(cx)).expect("same original scalar retirement");
    }
    assert_stage(&handle, &stages[2]);
    original.turn(|cx|{assert!(!cx.is_cancelled(),"closing a child does not cancel its original supplier");assert_eq!((cx.operation(),cx.generation(),cx.original_clock_binding(),cx.original_recipient_identity()),binding);});
    assert!(!handle.closing, "component handoff does not permanently close the reusable frame handle");
    let before=wake_count.load(std::sync::atomic::Ordering::SeqCst);
    runtime.0.waker.lock().unwrap().as_ref().expect("the actual installed runtime wake survives handoff")();
    assert_eq!(wake_count.load(std::sync::atomic::Ordering::SeqCst),before+1);
    assert_candidate_returned(&runtime, witness);

    let _ = original.turn(|cx|handle.poll_runtime_on_original_caller(runtime,FrameBuildInputs::default(),successor,cx)).expect("same original fresh presentation");
    assert!(handle.has_live_session(), "the reusable handle admits the next presentation under its original business authority");
    assert_eq!(handle.original_presentation_generation, Some(successor));
    for _ in 0..262_144 {
        if original.turn(|cx|handle.retire_for_component_surface_close_step(cx)).expect("same original transient close") {
            break;
        }
    }
    assert!(!handle.has_live_session());
}

#[test]
fn original_frame_directive_inline_retirement_preserves_the_full_independent_grant() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/♻️frame-close/🔣️.json")).expect("frame close corpus");
    let caller = &fixture["caller"];
    let grant = RetainedCloneGrant {
        maximum_items: caller["maximumItems"].as_u64().unwrap() as usize,
        maximum_copy_bytes: caller["maximumCopyBytes"].as_u64().unwrap() as usize,
        maximum_capacity_bytes: caller["maximumCapacityBytes"].as_u64().unwrap() as usize,
        maximum_release_bytes: caller["maximumReleaseBytes"].as_u64().unwrap() as usize,
        maximum_depth: caller["maximumDepth"].as_u64().unwrap() as usize,
    };
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::with_identity(fixture_frame_grant(),OperationId(99),Generation(99));
    let mut job=FrameBuildJob::new(inputs(1_000.0));
    caller.turn(|cx|assert!(job.step_turn(cx).unwrap().is_none()));assert_eq!(caller.receipt(),RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<FrameDirectives>>(),..Default::default()});
    job.begin_close();let original=job.complete.as_ref().unwrap()as*const FrameDirectives;
    assert_eq!(job.next_close_copy_byte_demand().unwrap(),size_of::<FrameDirectives>());assert_eq!(job.next_close_capacity_byte_demand(0).unwrap(),0);assert_eq!(job.next_close_release_byte_demand().unwrap(),0);assert_eq!(job.next_close_depth_demand().unwrap(),1);
    for short in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{
        let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.limited(short,|cx|job.close_step(cx)));
        if short.maximum_depth==0{let failure=result.unwrap_err();assert_eq!(failure.primary_value().unwrap().kind,semio_framework_value::ValueRefusalKind::DepthLimit);assert_eq!(failure.primary.retained_progress(),Default::default());assert!(failure.receipt_refusal.is_none());}else{assert_eq!(result.unwrap(),InteractiveJobCloseStep::Pending{progress:Default::default()});}
        assert_eq!(caller.receipt(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(job.complete.as_ref().unwrap()as*const _,original);
    }
    let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<FrameDirectives>(),..Default::default()};
    let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.limited(grant,|cx|job.close_step(cx)).unwrap());assert_eq!(step,InteractiveJobCloseStep::Pending{progress:receipt});assert_eq!(caller.receipt(),receipt);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(job.terminal_is_empty());
    assert_eq!(caller.limited(grant,|cx|job.close_step(cx)).unwrap(),InteractiveJobCloseStep::Complete{progress:Default::default()});assert_eq!(caller.receipt(),Default::default());
    let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(job));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_pending_frame_phase_admits_a_yield_that_the_job_borrows_back_and_acknowledges() {
    let (runtime, _witness) = runtime_with_presented_input_candidate();
    let operation = OperationId(41);
    let generation = Generation(101);
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(fixture_frame_grant(),101);
    let mut active = ActiveFrameBuild::new(runtime, FrameBuildInputs::default(), operation, generation, original.alias(), fixture_frame_grant());
    let mut descriptor=original.turn_funded(1<<16,|cx|active.step_turn(cx)).expect("first frame phase step").expect("a pending phase admits an explicit yield").into_descriptor();
    assert_eq!(descriptor.kind(),JobOutcomeKind::Yield);
    assert!(matches!(active.borrow_outcome(&descriptor).expect("the frame job borrows its own yield"),JobOutcomeView::Yield{..}));
    original.turn(|cx|semio_framework_job::close_original_retained_step(cx,semio_framework_value::RetirementDemand{depth:1,..Default::default()},|grant|descriptor.acknowledge(grant))).expect("the funded descriptor acknowledgement");
    drop(descriptor);
    close_active_frame(active,&mut original);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_frame_build_survives_its_first_yield_and_resumes_the_same_session_for_further_steps() {
    let (runtime, _witness) = runtime_with_presented_input_candidate();
    let generation = Generation(103);
    let mut original=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(fixture_frame_grant(),103);
    let mut handle = FrameBuildHandle::new();
    let inputs = FrameBuildInputs::default();
    let (mut births, mut frames, mut yields, mut last_kind, mut kind_was_set) = (0usize, 0usize, 0usize, None::<JobOutcomeKind>, false);
    let mut ends: Vec<(usize, usize, Option<JobOutcomeKind>, bool)> = Vec::new();
    let mut session_frame = false;
    for _ in 0..65_536 {
        let had = handle.session.is_some();
        let frame = original.turn_funded(1<<16,|cx|handle.poll_runtime_unit(&runtime,&inputs,generation,cx)).expect("every yield and resume is paid by the same original caller");
        let has = handle.session.is_some();
        if !had && has { births += 1; yields = 0; last_kind = None; session_frame = false; kind_was_set = false; }
        session_frame |= frame.is_some();
        frames += usize::from(frame.is_some());
        match handle.original_outcome_kind {
            Some(kind) => { yields += usize::from(kind == JobOutcomeKind::Yield && !kind_was_set); last_kind = Some(kind); kind_was_set = true; }
            None => kind_was_set = false,
        }
        if had && !has { ends.push((births, yields, last_kind, session_frame)); }
        if ends.len() >= 3 { break; }
    }
    assert!(ends.len() >= 3, "the fixed poll budget lets frame builds complete: births {births}, frames {frames}, ends {ends:?}");
    for (session, session_yields, kind, delivered) in &ends {
        assert_eq!(*kind, Some(JobOutcomeKind::Complete), "session {session} ends only after a terminal Complete outcome, never after a yield or failure: {ends:?}");
        assert!(*session_yields >= 2, "session {session} keeps its identity across several yields before it completes: {ends:?}");
        assert!(*delivered, "session {session} completes with its frame, not superseded or discarded: {ends:?}");
    }
    assert_eq!(births, ends.len() + usize::from(handle.session.is_some()), "a new session is born only after the previous one ended: {ends:?}");
    for _ in 0..262_144 {
        if original.turn(|cx|handle.close_original_frame_step(cx)).expect("same original frame close") { break; }
    }
    assert!(handle.terminal_is_empty());
}

