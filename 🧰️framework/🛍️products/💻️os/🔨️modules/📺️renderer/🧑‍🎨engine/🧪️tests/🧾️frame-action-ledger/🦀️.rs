//! 🧾️ Rust law over `🧫️fixtures/🧾️frame-action-ledger/🔣️.json`.
//!
//! Replays every fixture row against the LIVE renderer owners — the same [`FrameActionOwners`] the
//! frame's authorities push into and the same [`FrameDeferredCursor`] `start_frame_deferred` hands the
//! shell — so the answer here is the runtime's answer, not a second model of it. The TypeScript twin
//! (`🧪️tests/🧾️frame-action-ledger/🟦️.ts`) re-derives the same rows from the fixture alone.
//!
//! 🩸️ Written for the defect in `📓️wgpu-deferred-action-commit-2026-09-13.md`: on 6118 the inline
//! rename editor's `renameGeneration` commit reached `AppFrameTransactionPhase::InputEvents` with the
//! right arguments — and `AppFrameTransactionStep::Superseded` dropped the frame candidate holding it
//! 1 ms later. `take_action_step` had already taken the action OUT of the bounded input authority, so
//! nothing else owned it: no dispatch, no fault, not even a retirement. Every retained control's
//! commit crossed that same queue.

use super::*;
use serde_json::Value;

const FIXTURE: &str = include_str!("../🧫️fixtures/🧾️frame-action-ledger/🔣️.json");
#[allow(non_snake_case)]
fn RENDERER_SOURCE() -> &'static str {
    semio_renderer_wgpu_test_support::renderer_source()
}
#[allow(non_snake_case)]
fn FRAME_JOB_SOURCE() -> &'static str {
    semio_renderer_wgpu_test_support::repo_text("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧵️frame-job/🦀️.rs")
}

fn close_original_deferred(cursor: &mut FrameDeferredCursor, caller: &mut crate::fixture_original_turn::FixtureTurnV1) {
    cursor.begin_close();
    for _ in 0..32768 { if cursor.terminal_is_empty() { return; } caller.turn(|cx| cursor.close_step(cx)).unwrap(); }
    assert!(cursor.terminal_is_empty(), "original deferred fixture closes every retained field and alias");
}

#[test]
fn frame_action_refusal_cancels_only_the_correlated_successor_with_identical_payloads() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧾️correlated-action-receipts/🔣️.json")).unwrap();
    let rows = fixture["receipts"].as_array().unwrap();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut batch = input.reserve_actions(rows.len(), rows.len() * 256).unwrap();
    for row in rows {
        batch
            .action(fixture["controller"].as_str().unwrap(), row["action"].as_str().unwrap(), 256, |builder| {
                builder.set_receipt(semio_ui_action::ActionQueueReceipt { source: semio_ui_action::ActionQueueReceiptSource::CanvasTextEditor,
                    token: std::num::NonZeroU64::new(row["token"].as_u64().unwrap()).unwrap(),
                    member: row["member"].as_u64().unwrap() as u8,
                    abort_correlation_on_error: row["abort"].as_bool().unwrap(),
                })?;
                builder.begin_object(None)?;
                builder.string(Some("surfaceId"), fixture["surface"].as_str().unwrap())?;
                builder.string(Some("text"), fixture["text"].as_str().unwrap())?;
                builder.end_container()
            })
            .unwrap();
    }
    batch.publish().unwrap();
    let mut actions = FrameActionOwners::default();
    for _ in rows {
        assert!(matches!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Pending | FrameInputActionStep::Transferred)));
    }
    let mut cursor = FrameDeferredCursor::new(actions, false, false, false, false, 1, caller.alias());
    let mut dispatched = Vec::new();
    let mut cancelled = Vec::new();
    while let Some(FrameDeferredWork::Action(action)) = cursor.take_next() {
        let receipt = action.receipt.unwrap();
        let identity = format!("{}:{}", receipt.token, receipt.member);
        if action.cancelled {
            cancelled.push(identity);
        } else {
            dispatched.push(identity);
            if receipt.token.get() == fixture["refusedToken"].as_u64().unwrap() && receipt.abort_correlation_on_error {
                cursor.actions.cancel_correlation(receipt.token);
            }
        }
    }
    assert_eq!(serde_json::json!(dispatched), fixture["dispatch"]);
    assert_eq!(serde_json::json!(cancelled), fixture["cancelled"]);
    assert!(cursor.work_is_empty());
    close_original_deferred(&mut cursor, &mut caller);
    caller.finish();
}

/// 🧾️ One fixture row's frame runtime: the ledger its `owner` declares, the deferred owner a
/// completion mints from it, and the two answers the row is scored on.
struct Replay {
    caller: crate::fixture_original_turn::FixtureTurnV1,
    runtime_owned: bool,
    ledger: FrameActionOwners,
    candidate: FrameActionOwners,
    deferred: Option<FrameDeferredCursor>,
    dispatched: Vec<String>,
    lost: Vec<String>,
}

impl Replay {
    fn new(owner: &str) -> Self {
        let runtime_owned = match owner {
            "runtime" => true,
            "candidate" => false,
            other => panic!("the fixture names owner {other}, which the renderer never had"),
        };
        Self { caller: crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY), runtime_owned, ledger: FrameActionOwners::default(), candidate: FrameActionOwners::default(), deferred: None, dispatched: Vec::new(), lost: Vec::new() }
    }

    fn queue(&mut self) -> &mut FrameActionOwners {
        if self.runtime_owned {
            &mut self.ledger
        } else {
            &mut self.candidate
        }
    }

    fn discard_candidate(&mut self) {
        if self.runtime_owned {
            return;
        }
        while let Some(action) = self.candidate.pop_front() {
            self.lost.push(action.descriptor.action);
        }
    }

    fn step(&mut self, row: &str, index: usize, step: &Value) {
        let op = step["op"].as_str().expect("every step names an operation");
        match op {
            "mint" => {
                let action = step["action"].as_str().expect("a mint names its action").to_string();
                let descriptor = ActionDescriptor { controller_id: "s.procedural.generation3d@1/*#editor".to_string(), action, args: None };
                assert!(self.queue().try_push(descriptor).is_ok(), "{row} step {index}: the ledger admits the minted action");
            }
            "supersede" | "retire" => self.discard_candidate(),
            "complete" => {
                let installs = step["installs"].as_bool().expect("a completion declares whether it installs");
                let live = self.deferred.is_some();
                let empty = if self.runtime_owned { self.ledger.is_empty() } else { self.candidate.is_empty() };
                assert_eq!(installs, !live && !empty, "{row} step {index}: the completion installs exactly when no owner is live and the ledger is not empty");
                if !installs {
                    return;
                }
                let actions = std::mem::take(self.queue());
                self.deferred = Some(FrameDeferredCursor::new(actions, false, false, false, false, 1, self.caller.alias()));
            }
            "dispatch" => {
                let expected = step["action"].as_str();
                let Some(cursor) = self.deferred.as_mut() else {
                    assert!(expected.is_none(), "{row} step {index}: no deferred owner can hand the shell {expected:?}");
                    return;
                };
                match cursor.take_next() {
                    Some(FrameDeferredWork::Action(action)) => {
                        assert_eq!(Some(action.descriptor.action.as_str()), expected, "{row} step {index}: the owner hands the shell the action the fixture names");
                        self.dispatched.push(action.descriptor.action);
                    }
                    None => {
                        assert!(expected.is_none(), "{row} step {index}: the owner still owes {expected:?}");
                        assert!(self.deferred.as_ref().is_some_and(FrameDeferredCursor::work_is_empty), "{row} step {index}: semantic dispatch has drained before physical source return");
                        close_original_deferred(self.deferred.as_mut().unwrap(), &mut self.caller);
                        self.deferred = None;
                    }
                    Some(_) => panic!("{row} step {index}: this replay mints no maintenance work"),
                }
            }
            other => panic!("the fixture names operation {other}, which the renderer never performs"),
        }
    }
}

impl Drop for Replay {
    fn drop(&mut self) {
        if std::thread::panicking() { return; }
        if let Some(cursor) = self.deferred.as_mut() { close_original_deferred(cursor, &mut self.caller); }
        for _ in 0..32768 { if self.ledger.is_empty() { break; } self.caller.turn(|cx| self.ledger.close_step(cx)).unwrap(); }
        for _ in 0..32768 { if self.candidate.is_empty() { break; } self.caller.turn(|cx| self.candidate.close_step(cx)).unwrap(); }
        assert!(self.ledger.is_empty() && self.candidate.is_empty());
    }
}

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("frame action ledger fixture parses")
}

#[test]
fn a_commit_outlives_every_frame_candidate_that_was_discarded_before_it_dispatched() {
    let fixture = fixture();
    let rows = fixture["rows"].as_array().expect("the fixture declares rows");
    assert!(rows.len() >= 9, "the oracle keeps both owner models and every discard path");
    for row in rows {
        let id = row["id"].as_str().expect("every row is named");
        let mut replay = Replay::new(row["owner"].as_str().expect("every row names its owner"));
        for (index, step) in row["steps"].as_array().expect("every row has steps").iter().enumerate() {
            replay.step(id, index, step);
        }
        let expected_dispatched: Vec<&str> = row["expect"]["dispatched"].as_array().expect("dispatched").iter().map(|value| value.as_str().expect("an action name")).collect();
        let expected_lost: Vec<&str> = row["expect"]["lost"].as_array().expect("lost").iter().map(|value| value.as_str().expect("an action name")).collect();
        assert_eq!(replay.dispatched, expected_dispatched, "{id}: the actions the shell was handed");
        assert_eq!(replay.lost, expected_lost, "{id}: the actions no owner ever handed anyone");
        let depth = row["expect"]["ledgerDepth"].as_u64().expect("ledgerDepth");
        assert_eq!(replay.ledger.is_empty() && replay.candidate.is_empty(), depth == 0, "{id}: the ledger depth the row ends on");
    }
}

#[test]
fn a_live_deferred_owner_drains_before_a_new_complete_source_batch_installs() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut earlier = FrameActionOwners::default();
    earlier.try_push(ActionDescriptor { controller_id: "fixture".into(), action: "earlier".into(), args: None }).unwrap();
    let mut live = FrameDeferredCursor::new(earlier, false, false, false, false, 1, caller.alias());
    let mut later = FrameActionOwners::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut batch = input.reserve_actions(2, 64).unwrap();
    batch.action("fixture", "canvasDragLeave", 32, |_| Ok(())).unwrap();
    batch.action("fixture", "canvasDrop", 32, |_| Ok(())).unwrap();
    batch.publish().unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut later), Ok(FrameInputActionStep::Pending));
    input.reserve_action("fixture", "later", 16).unwrap().publish().unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut later), Ok(FrameInputActionStep::Transferred));
    assert_eq!(transfer_frame_input_action(&mut input, &mut later), Ok(FrameInputActionStep::Transferred));
    assert!(matches!(live.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "earlier"));
    assert!(live.take_next().is_none());
    assert!(live.work_is_empty());
    close_original_deferred(&mut live, &mut caller);
    let mut next = FrameDeferredCursor::new(later, false, false, false, false, 2, caller.alias());
    assert!(matches!(next.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "canvasDragLeave"));
    assert!(matches!(next.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "canvasDrop"));
    assert!(matches!(next.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "later"));
    assert!(next.take_next().is_none());
    assert!(next.work_is_empty());
    close_original_deferred(&mut next, &mut caller);
    caller.finish();
    assert!(!RENDERER_SOURCE().contains("frame completion found an unclosed deferred owner"));
}

#[test]
fn closing_a_partially_staged_batch_retires_one_descriptor_then_its_reservation() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut actions = FrameActionOwners::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut batch = input.reserve_actions(2, 64).unwrap();
    batch.action("fixture", "first", 32, |_| Ok(())).unwrap();
    batch.action("fixture", "second", 32, |_| Ok(())).unwrap();
    batch.publish().unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Pending));
    let mut cursor = FrameDeferredCursor::new(actions, false, false, false, false, 1, caller.alias());
    cursor.closing = true;
    assert!(!caller.turn(|cx| cursor.close_step(cx)).unwrap(), "one original turn transfers the exact staged descriptor into retirement custody");
    assert!(!cursor.actions.is_empty());
    assert!(cursor.actions.staged_batch_remaining().is_some(), "the reservation remains while its descriptor fields close");
    close_original_deferred(&mut cursor, &mut caller);
    assert!(cursor.terminal_is_empty());
    caller.finish();
}

#[test]
fn the_ledger_is_the_runtimes_and_no_frame_candidate_owns_one() {
    assert!(RENDERER_SOURCE().contains("frame_actions: FrameActionOwners,"), "the runtime declares the ledger");
    assert!(RENDERER_SOURCE().contains("app.frame_actions.try_push(action)"), "the frame's authorities push onto the RUNTIME's ledger");
    assert!(RENDERER_SOURCE().contains("std::mem::take(&mut self.frame_actions)"), "only a completing frame takes it, and takes all of it");
    for candidate in ["struct FrameTransaction {", "struct FrameBuildCursor {", "struct AppFrameAfterChrome {", "struct FrameFinishCursor {"] {
        let start = RENDERER_SOURCE().find(candidate).unwrap_or_else(|| panic!("{candidate} still exists"));
        let body = &RENDERER_SOURCE()[start..start + RENDERER_SOURCE()[start..].find("\n}").expect("a struct body ends")];
        assert!(!body.contains("deferred_actions"), "{candidate} must own no action queue — a frame candidate is discardable by construction");
    }
    assert!(!RENDERER_SOURCE().contains("deferred_actions.pop_front()"), "no close ladder retires a user's commit as a retirement unit");
    let superseded = FRAME_JOB_SOURCE().split("AppFrameTransactionStep::Superseded => {").nth(1).expect("superseded frame arm");
    let branch = superseded.split("AppFrameTransactionStep::Fault =>").next().unwrap();
    let discard = branch.find("if !transaction.discard_presented_input_candidate(&self.runtime)").expect("exact external input witness return");
    let retire = branch.find("self.retiring_phase = Some(std::mem::replace(&mut self.phase, ActiveFramePhase::Terminal))").expect("transfer to retained retirement");
    assert!(discard < retire && branch[discard..retire].contains("return ActiveFrameStep::Pending;"), "the candidate stays active until its external input witness has been returned");
    assert!(FRAME_JOB_SOURCE().contains("match retire_active_phase(phase,"), "the retained close ladder advances separately");
}

/// 🧹️ A STALE world3d draw rebuild is closed, never recorded as a frame fault.
///
/// `record_frame_fault` is terminal on this target — `BrowserFrameTransport.quarantine()` closes the
/// surface for good — so every arm that reaches it decides whether a session survives. The world
/// module's own rule is that `WorldDrawRebuildStep::Stale` means "this cursor's revision/generation
/// was overtaken; close it down its ladder and begin the next one"
/// (`♾️infinite/🌍️world` §`retained_draw_rebuild_stale_and_interrupted_close_never_publish`), and the
/// reference driver `⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🦀️.rs` faults on `Fault` alone.
/// This host once faulted on both: measured on 6118, a hover on the ELEVENTH gesture of a session
/// published `frame-credits: world3d retained draw rebuild faulted` and froze the frame wire at
/// 3 751 batches for the remaining nine gestures (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[test]
fn a_stale_world3d_draw_rebuild_is_closed_and_never_quarantines_the_surface() {
    let start = RENDERER_SOURCE().find("match step_world3d_draw_rebuild(&mut state.session, &mut state.authority, &mut state.scene, context) {").expect("the host steps the retained draw rebuild");
    let arm = &RENDERER_SOURCE()[start..start + RENDERER_SOURCE()[start..].find("\n                }").expect("the match ends")];
    assert!(arm.contains("WorldDrawRebuildStep::Stale => {"), "`Stale` has its own arm");
    assert!(arm.contains("close_world3d_draw_rebuild_step(&mut state.scene, context)"), "a stale rebuild is CLOSED down the module's own ladder");
    assert!(!arm.contains("WorldDrawRebuildStep::Stale | WorldDrawRebuildStep::Fault"), "`Stale` is never lumped in with `Fault` — `record_frame_fault` quarantines the surface for good");
    let fault_arm = &arm[arm.find("WorldDrawRebuildStep::Fault").expect("`Fault` still faults")..];
    assert!(fault_arm.contains("record_frame_fault(\"world3d retained draw rebuild faulted\")"), "a real `Fault` still records the frame fault");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn deferred_action_receipt_stays_owned_and_refusal_returns_the_incoming_receipt() {
    let rows: Value = serde_json::from_str(include_str!("deferred-receipt.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
        let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 1, caller.alias());
        let make = |token| semio_renderer_wgpu_frame_actions::FrameActionReceiptOwner {
            receipt: Some(semio_ui_action::ActionQueueReceipt {
                source: semio_ui_action::ActionQueueReceiptSource::RetainedInput,
                token: std::num::NonZeroU64::new(token).unwrap(), member: 0, abort_correlation_on_error: false,
            }),
        };
        if row["occupied"].as_bool().unwrap() { assert!(cursor.park_deferred_action_receipt(make(11)).is_ok()); }
        let result = cursor.park_deferred_action_receipt(make(row["incoming"].as_u64().unwrap()));
        assert_eq!(result.is_ok(), row["admitted"].as_bool().unwrap(), "{}", row["id"]);
        if let Err(mut returned) = result { assert_eq!(returned.receipt.take().unwrap().token.get(), row["returned"].as_u64().unwrap()); }
        let mut held = cursor.deferred_action_receipt.take().unwrap();
        assert_eq!(held.receipt.take().unwrap().token.get(), row["held"].as_u64().unwrap());
        assert!(cursor.park_deferred_action_receipt(semio_renderer_wgpu_frame_actions::FrameActionReceiptOwner { receipt: None }).is_ok());
        close_original_deferred(&mut cursor, &mut caller);
        assert!(cursor.deferred_action_receipt.is_none());
        caller.finish();
    }
}
