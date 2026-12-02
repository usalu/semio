//! 🧪️ Native ordered insertion preserves every unrelated owner and retires partial candidates.

use crate::standards::v1::subsets::any::schema::mutations::CreateNode;
use crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
use crate::standards::v1::subsets::any::schema::records::Puzzle2dNode;
use semio_framework_value::{ValueError, retirement::controlled::ControlledRetirement, retained_clone::RetainedCloneGrant, retained_clone::RetainedCloneProgress, retained_clone::RetainedCloneStep};
use std::mem::size_of;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::preparation::native_preparation_child::Puzzle2dCloseAxis;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::{Puzzle2dCreateNodeDisposition, Puzzle2dCreateNodePlan, Puzzle2dCreateNodePreparationCursor, Puzzle2dCreateNodePreparationStep};
#[allow(unused_imports)]
use semio_framework_value::{ValueRefusalKind, retained_clone::RetainedCloneBinding, retained_clone::RetainedFieldCursor, retained_clone::RetainedCloneCursor, retained_clone::RetainedCloneRef};
#[allow(unused_imports)]
use semio_framework_value_persistent::list::PagedListEditCursor;
#[allow(unused_imports)]
use std::{mem::ManuallyDrop, ops::Deref, ops::DerefMut};
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::candidate::*;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::paged::PagedUtf8;
use crate::standards::v1::subsets::any::schema::testkit as test_source_custody;

fn exact(demand:semio_framework_value::RetirementDemand)->RetainedCloneGrant {
    assert!(demand.copy_bytes+demand.capacity_bytes+demand.release_bytes<=4096,"{demand:?}");
    RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:demand.copy_bytes, maximum_capacity_bytes:demand.capacity_bytes, maximum_release_bytes:demand.release_bytes, maximum_depth:demand.depth }
}

fn grant(cursor:&Puzzle2dCreateNodeCandidateCursor,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,_turn:usize)->RetainedCloneGrant {
    let (demand,_work)=cursor.advance_demand(source,mutation,4096,u64::MAX).unwrap();
    exact(demand)
}

fn observed(permit: RetainedCloneGrant, action: impl FnOnce() -> Result<RetainedCloneStep, ValueError>) -> RetainedCloneStep {
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(action);
    let step = result.unwrap();
    assert!(!heap.overflowed && step.progress().fits(permit));
    assert!(step.progress().copied_bytes + step.progress().retained_capacity_bytes + step.progress().released_bytes <= 4096);
    assert!(heap.requested_bytes <= step.progress().retained_capacity_bytes, "create candidate allocated unadmitted capacity: {heap:?}, {step:?}");
    assert!(heap.released_bytes <= step.progress().released_bytes, "create candidate released unadmitted capacity: {heap:?}, {step:?}");
    step
}

fn close(cursor: &mut Puzzle2dCreateNodeCandidateCursor) {
    cursor.begin_close();
    test_source_custody::close_cursor(cursor,1_000_000,|cursor|{
        let copy=cursor.next_close_copy_byte_demand().unwrap();
        (copy,cursor.next_close_capacity_byte_demand(copy).unwrap(),cursor.next_close_release_byte_demand().unwrap(),cursor.next_close_depth_demand().unwrap())
    },|cursor,effect|cursor.close_step(effect),|cursor|cursor.terminal_is_empty());
}

fn retire(snapshot: Puzzle2dSnapshot) {
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| ControlledRetirement::new(snapshot));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    let mut owner = match result { Ok(owner) => owner, Err((error, _)) => panic!("{error:?}") };
    for _ in 0..1_000_000 {
        if owner.terminal_is_empty() { let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(owner));assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));return; }
        let permit=exact(owner.selected_demand(4096).unwrap());
        observed(permit, || test_source_custody::close_turn(permit, |effect| owner.step(4096, effect)));
    }
    panic!("returned create candidate did not retire its paged snapshot");
}

#[test]
fn candidate_cancellation_selects_clone_without_changing_active_phase() {
    let mut cursor=Puzzle2dCreateNodeCandidateCursor::default();
    let phase=cursor.phase;
    assert!(!cursor.cancellation_pending());
    assert!(cursor.cancellation_demand(4096).is_err());
    assert!(cursor.begin_close());
    for _ in 0..1000 {
        if let Ok((demand,work))=cursor.cancellation_demand(4096){
            assert!(demand.copy_bytes>0);
            assert!(work>0);
            assert_eq!(cursor.phase,phase);
            assert!(!cursor.cancellation_pending());
            let permit=exact(demand);
            semio_framework_value_clone_source_testing::drive::warm();
            let turn=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>(permit,work,|result|match result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|if recover{cursor.recover_cancellation_into(4096,effect,reply)}else{cursor.cancellation_into(4096,effect,reply)});
            assert!(turn.work<=u128::from(work));
            assert!(turn.result.unwrap().progress().fits(permit));
            assert_eq!(cursor.phase,phase);
            assert!(!cursor.cancellation_pending());
            close(&mut cursor);
            assert!(cursor.terminal_is_empty());
            return;
        }
        let permit=exact(semio_framework_value::RetirementDemand{copy_bytes:cursor.next_close_copy_byte_demand().unwrap(),capacity_bytes:cursor.next_close_capacity_byte_demand(4096).unwrap(),release_bytes:cursor.next_close_release_byte_demand().unwrap(),depth:cursor.next_close_depth_demand().unwrap()});
        test_source_custody::close_turn(permit,|effect|cursor.close_step(effect)).unwrap();
    }
    panic!("candidate cancellation did not select its retained clone");
}

#[test]
fn history_edit_puzzle2d_native_create_candidate_preserves_ordered_placement_and_controlled_cancellation() {
    assert!(size_of::<Puzzle2dCreateNodeCandidateCursor>() <= 4096);
    let corpus: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🟢️node/🌱create-node/🎮️prepare/🔣️.json")).unwrap();
    let full: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| { let value = value.as_str().unwrap();match value.strip_prefix("$large:") { Some(suffix) => PagedUtf8::<{usize::MAX}>::from(format!("{}{suffix}", corpus["control"]["largePrefix"].as_str().unwrap().repeat(corpus["control"]["largeRepeats"].as_u64().unwrap() as usize))), None => value.into() } };
    let mut count = 0;
    for case in corpus["cases"].as_array().unwrap() {
        let mut snapshot: Puzzle2dSnapshot = serde_json::from_value(full["snapshot"].clone()).unwrap();
        snapshot.nodes = case["nodes"].as_array().unwrap().iter().map(|id| Puzzle2dNode { id: text(id), text: Some("retained\0😀".into()), handles: [crate::standards::v1::subsets::any::schema::records::Puzzle2dHandle { id: "retained-handle".into(), angle: 0.25, ..Default::default() }].into_iter().collect(), ..Default::default() }).collect();
        let mut wire = case["mutation"]["node"].clone();
        for name in ["x", "y"] { if wire[name].is_string() { wire[name] = serde_json::json!(0); } }
        if let Some(handles) = wire.get_mut("handles").and_then(serde_json::Value::as_array_mut) { for handle in handles { if handle["angle"].is_string() { handle["angle"] = serde_json::json!(0); } } }
        let mut node: Puzzle2dNode = serde_json::from_value(wire).unwrap();node.id = text(&case["mutation"]["node"]["id"]);
        for name in ["x", "y"] { if let Some(scalar) = case["mutation"]["node"][name].as_str() { let value = if scalar == "nan" { f64::NAN } else { f64::INFINITY };if name == "x" { node.x = value; }else { node.y = value; } } }
        if let Some(handles) = case["mutation"]["node"].get("handles").and_then(serde_json::Value::as_array) { for (index, handle) in handles.iter().enumerate() { if handle["angle"] == "nan" { node.handles.get_mut(index).unwrap().angle = f64::NAN; } } }
        if case["id"] == "large-prefix" { node.text = Some(PagedUtf8::from("node-only\0😀".repeat(12000))); }
        let payload = CreateNode { node, index: case["mutation"]["index"].as_u64().map(|value| value as usize) };
        let original = serde_json::to_value(&snapshot).unwrap();let original_payload = serde_json::to_value(&payload).unwrap();
        let mut source = test_source_custody::admit();let mut mutation = test_source_custody::admit();
        let (mut cursor, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(Puzzle2dCreateNodeCandidateCursor::default);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert_eq!(observed(RetainedCloneGrant::default(), || test_source_custody::run(RetainedCloneGrant::default(), |effect| cursor.advance(source.borrow(&snapshot), mutation.borrow(&payload), 4096, effect))).progress(), RetainedCloneProgress::default());
        let mut swapped = Puzzle2dCreateNodeCandidateCursor::default();
        let permit=RetainedCloneGrant::one_payload_turn(4096,128);
        observed(permit,||test_source_custody::run(permit,|effect|swapped.advance(source.borrow(&snapshot),mutation.borrow(&payload),4096,effect)));
        let other=snapshot.clone();
        assert!(swapped.advance_demand(source.borrow(&other),mutation.borrow(&payload),4096,u64::MAX).is_err());
        close(&mut swapped);
        let mut complete = false;let mut resident_exercised=false;
        for turn in 0..1_000_000 {
            if case["id"]=="insert"&&cursor.phase==2&&!resident_exercised{
                let (demand,work)=cursor.advance_clone_demand(source.borrow(&snapshot),mutation.borrow(&payload),4096,u64::MAX).unwrap();let permit=exact(demand);
                semio_framework_value_clone_source_testing::drive::warm();
                let received=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>(permit,work,|result|match result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|if recover{cursor.recover_advance_clone_into(source.borrow(&snapshot),mutation.borrow(&payload),4096,u64::MAX,effect,reply)}else{cursor.advance_clone_into(source.borrow(&snapshot),mutation.borrow(&payload),4096,u64::MAX,effect,reply)});
                assert!(received.work<=u128::from(work));assert!(received.result.unwrap().progress().fits(permit));assert!(!cursor.advance_clone_pending());resident_exercised=true;continue;
            }
            let permit=grant(&cursor,source.borrow(&snapshot),mutation.borrow(&payload),turn);if matches!(observed(permit, || test_source_custody::run(permit, |effect| cursor.advance(source.borrow(&snapshot), mutation.borrow(&payload), 4096, effect))), RetainedCloneStep::Complete(_)) { complete = true;break; }
        }
        if case["id"]=="insert"{assert!(resident_exercised);}
        assert!(complete,"create candidate did not complete for {} at phase {}",case["id"],cursor.phase);
        let (demand,_work)=cursor.take_demand().unwrap();let permit=exact(demand);let mut result=None;let mut reply=None;
        let mut short=permit;short.maximum_copy_bytes-=1;
        test_source_custody::run(short,|effect|drop(cursor.take_into(&mut result,effect,semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap()));
        assert!(matches!(reply.take().unwrap().unwrap(),RetainedCloneStep::Progress(progress) if progress==RetainedCloneProgress::default()));assert!(result.is_none());
        test_source_custody::run(permit,|effect|drop(cursor.take_into(&mut result,effect,semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap()));
        assert!(matches!(reply.take().unwrap().unwrap(),RetainedCloneStep::Complete(_)));let result=result.unwrap();assert!(cursor.take_demand().is_err());
        assert_eq!(result.snapshot.is_some(), case["status"] == "changed");assert_eq!(serde_json::to_value(result.plan.position).unwrap(), case["position"]);
        close(&mut cursor);
        let mut expected = original.clone();
        if case["status"] == "changed" { expected["nodes"].as_array_mut().unwrap().insert(case["position"].as_u64().unwrap() as usize, serde_json::to_value(&payload.node).unwrap()); }
        assert_eq!(serde_json::to_value(result.snapshot.as_ref().unwrap_or(&snapshot)).unwrap(), expected);
        if let Some(candidate) = result.snapshot { retire(candidate); }
        assert_eq!(serde_json::to_value(&snapshot).unwrap(), original);assert_eq!(serde_json::to_value(&payload).unwrap(), original_payload);
        if case["id"] == "large-prefix" {
            for phase in [2, 5] {
                let mut cancelled = Puzzle2dCreateNodeCandidateCursor::default();let mut copied = 0;
                for turn in 0..1_000_000 { let copying = cancelled.phase == phase;let permit=grant(&cancelled,source.borrow(&snapshot),mutation.borrow(&payload),turn);let step = observed(permit, || test_source_custody::run(permit, |effect| cancelled.advance(source.borrow(&snapshot), mutation.borrow(&payload), 4096, effect)));assert!(!matches!(step, RetainedCloneStep::Complete(_)));if copying { copied += step.progress().copied_bytes; }if copied >= corpus["forwardOwnership"]["cancelAfterBodyBytes"].as_u64().unwrap() as usize { break; } }
                assert!(copied > 0);close(&mut cancelled);assert!(cancelled.take_demand().is_err());
            }
        }
        if case["id"] == "insert" {
            let mut cancelled = Puzzle2dCreateNodeCandidateCursor::default();let mut placed = false;
            for turn in 0..1_000_000 { let inserting = cancelled.phase == 9;let permit=grant(&cancelled,source.borrow(&snapshot),mutation.borrow(&payload),turn);let step = observed(permit, || test_source_custody::run(permit, |effect| cancelled.advance(source.borrow(&snapshot), mutation.borrow(&payload), 4096, effect)));assert!(!matches!(step, RetainedCloneStep::Complete(_)));if inserting && cancelled.pending.is_none() && cancelled.phase == 9 { placed = true;break; } }
            assert!(placed);close(&mut cancelled);assert!(cancelled.take_demand().is_err());
        }
        let (_, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(cursor));assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        test_source_custody::close(&mut source);test_source_custody::close(&mut mutation);
        count += 1;
    }
    assert_eq!(count, 16);
}
