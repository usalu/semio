//! 🧪️ Native natural-source admission vectors.

use semio_framework::kernel::{NaturalSourcePrepare, NaturalSourceWireDeclaration};
use semio_renderer_wgpu_media_transfer::natural_source::stream;
use std::{future::Future, task::{Context, Poll, Waker}};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(value) = future.as_mut().poll(&mut context) { return value; } }
}

#[test]
fn invalid_preparation_never_crosses_the_actor_boundary() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let prepare = NaturalSourcePrepare {
            instance_id: case["instance"].as_u64().unwrap() as u32,
            seq: case["sequence"].as_u64().unwrap(),
            extent: case["extent"].as_u64().unwrap() as u32,
            declaration: NaturalSourceWireDeclaration { format_kind: "fixture".into(), extension: "bin".into(), media_type: "application/octet-stream".into(), binary: true }, action: None,
        };
        let result = block_on(stream(prepare, &[][..], |_, _| async { panic!("invalid preparation crossed actor boundary") }, || true, |_, _| {}));
        assert_eq!(result.unwrap_err(), fixture["error"].as_str().unwrap());
    }
}

#[test]
fn cancellation_drains_pending_prepare_and_closes_its_loan() {
    use semio_framework::kernel::{CommandIngressStatus, Event, NaturalSourceWireAck, NaturalSourceWireControl, NaturalSourceWireLoan, NaturalSourceWirePhase, NaturalSourceWireResult, NATURAL_SOURCE_COMMAND_KIND};
    use std::{cell::{Cell, RefCell}, future::ready};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let case = &fixture["cancelPendingPrepare"];
    let instance = case["instance"].as_u64().unwrap() as u32;
    let seq = case["sequence"].as_u64().unwrap();
    let extent = case["extent"].as_u64().unwrap() as u32;
    let declaration = NaturalSourceWireDeclaration { format_kind: "fixture".into(), extension: "bin".into(), media_type: "application/octet-stream".into(), binary: true };
    let loan = NaturalSourceWireLoan { operation_id: "0000000000000001".into(), generation: "0000000000000002".into(), instance_id: instance, declaration: declaration.clone(), extent };
    let prepare = NaturalSourcePrepare { instance_id: instance, seq, extent, declaration, action: None };
    let current = Cell::new(true);
    let events = RefCell::new(Vec::new());
    let protected = RefCell::new(Vec::new());
    let result = block_on(stream(prepare, &[0][..], |event, closing| {
        let (name, phase) = match event {
            Event::NaturalSourcePrepare(_) => { current.set(false); ("prepare", None) },
            Event::Wake => ("wake", Some(NaturalSourceWirePhase::Prepare)),
            Event::NaturalSourceControl(control) if control.control == NaturalSourceWireControl::Cancel => ("cancel", Some(NaturalSourceWirePhase::Cancel)),
            _ => panic!("unexpected event"),
        };
        events.borrow_mut().push(name);
        protected.borrow_mut().push(closing);
        let answer = match phase {
            None => CommandIngressStatus::Idle,
            Some(phase) => CommandIngressStatus::NaturalSourceAck(NaturalSourceWireAck { loan: Some(loan.clone()), owner: u64::from(instance), seq, kind: NATURAL_SOURCE_COMMAND_KIND, extent, phase, page_index: None, result: NaturalSourceWireResult::Accepted, notice: None }),
        };
        ready(Ok(answer))
    }, || current.get(), |_, _| panic!("cancelled transfer read a page")));
    assert!(matches!(result, Ok(None)));
    assert_eq!(serde_json::to_value(events.into_inner()).unwrap(), case["events"]);
    assert_eq!(serde_json::to_value(protected.into_inner()).unwrap(), case["protected"]);
}

#[test]
fn prepare_retry_without_a_loan_is_offered_again() {
    use semio_framework::kernel::{CommandIngressStatus, Event, NaturalSourceWireAck, NaturalSourceWirePhase, NaturalSourceWireResult, NATURAL_SOURCE_COMMAND_KIND};
    use std::{cell::RefCell, future::ready};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let case = &fixture["prepareRetry"];
    let prepare = NaturalSourcePrepare { instance_id: 1, seq: 7, extent: 1, declaration: NaturalSourceWireDeclaration { format_kind: "fixture".into(), extension: "bin".into(), media_type: "application/octet-stream".into(), binary: true }, action: None };
    let events = RefCell::new(Vec::new());
    let result = block_on(stream(prepare, &[0][..], |event, _| {
        assert!(matches!(event, Event::NaturalSourcePrepare(_)));
        let mut events = events.borrow_mut();
        events.push("prepare");
        let result = if events.len() == 1 { NaturalSourceWireResult::Retry } else { NaturalSourceWireResult::Refused };
        ready(Ok(CommandIngressStatus::NaturalSourceAck(NaturalSourceWireAck { loan: None, owner: 1, seq: 7, kind: NATURAL_SOURCE_COMMAND_KIND, extent: 1, phase: NaturalSourceWirePhase::Prepare, page_index: None, result, notice: None })))
    }, || true, |_, _| panic!("refused transfer read a page")));
    assert_eq!(result.unwrap_err(), case["error"].as_str().unwrap());
    assert_eq!(serde_json::to_value(events.into_inner()).unwrap(), case["events"]);
}


#[test]
fn action_retirement_distinguishes_uncertain_custody_and_published_completion() {
    use semio_framework::kernel::{CommandIngressStatus, Event, NaturalSourceWireAck, NaturalSourceWireAction, NaturalSourceWireControl, NaturalSourceWireLoan, NaturalSourceWirePhase as Phase, NaturalSourceWireResult as Receipt, NATURAL_SOURCE_COMMAND_KIND};
    use std::{cell::{Cell, RefCell}, future::ready};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["settlement"].as_array().unwrap() {
        let stage = case["stage"].as_str().unwrap();
        let declaration = NaturalSourceWireDeclaration { format_kind: "fixture".into(), extension: ".stl".into(), media_type: "model/stl".into(), binary: true };
        let loan = NaturalSourceWireLoan { operation_id: "0000000000000001".into(), generation: "0000000000000002".into(), instance_id: 1, declaration: declaration.clone(), extent: 1 };
        let prepare = NaturalSourcePrepare { instance_id: 1, seq: 7, extent: 1, declaration, action: Some(NaturalSourceWireAction { id: "fixture".into(), args: Vec::new() }) };
        let current = Cell::new(true);
        let events = RefCell::new(Vec::new());
        let result = block_on(stream(prepare, &[0][..], |event, _| {
            let (name, phase) = match event {
                Event::NaturalSourcePrepare(_) => ("prepare", Phase::Prepare),
                Event::CommandIngressPage { .. } => ("page", Phase::Page),
                Event::NaturalSourceControl(control) => match control.control {
                    NaturalSourceWireControl::Begin => ("begin", Phase::Begin),
                    NaturalSourceWireControl::Complete => ("complete", Phase::Complete),
                    NaturalSourceWireControl::Cancel => ("cancel", Phase::Cancel),
                },
                _ => panic!("unexpected source turn"),
            };
            events.borrow_mut().push(name);
            if name == stage || stage == "cancel" && name == "begin" {
                current.set(false);
                return ready(Err("fixture.exchange".into()));
            }
            let phase = if stage == "complete" && phase == Phase::Cancel { Phase::Complete } else { phase };
            ready(Ok(CommandIngressStatus::NaturalSourceAck(NaturalSourceWireAck {
                loan: Some(loan.clone()), owner: 1, seq: 7, kind: NATURAL_SOURCE_COMMAND_KIND, extent: 1,
                phase, page_index: (phase == Phase::Page).then_some(0), result: Receipt::Accepted, notice: None,
            })))
        }, || current.get(), |_, _| {}));
        if let Some(prefix) = case["errorPrefix"].as_str() {
            assert!(result.unwrap_err().starts_with(prefix));
        } else {
            assert_eq!(result.unwrap().unwrap().phase, Phase::Complete);
        }
        assert_eq!(serde_json::to_value(events.into_inner()).unwrap(), case["events"]);
    }
}
