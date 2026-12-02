//! 🧪️ Literal CreateNode inverse IDs retain unconditional native ownership and cancellation.

use crate::standards::v1::subsets::any::schema::mutations::CreateNode;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value::{ValueError, retirement::controlled::ControlledRetirement, retained_clone::RetainedCloneGrant, retained_clone::RetainedCloneProgress, retained_clone::RetainedCloneStep};
use semio_framework_value_persistent::list::PagedList;
use std::mem::size_of;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::preparation::literal_id_inverse::{Puzzle2dLiteralIdInverse, Puzzle2dLiteralIdInverseCursor};
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::inverse::*;
use crate::standards::v1::subsets::any::schema::testkit as test_source_custody;
use semio_framework_test_fixtures::repo_text;


fn advance_grant() -> RetainedCloneGrant { let (capacity, payload, release) = (RetainedCloneGrant::one_capacity_turn(4096, 64), RetainedCloneGrant::one_payload_turn(4096, 64), RetainedCloneGrant::one_release_turn(4096, 64)); RetainedCloneGrant { maximum_items: capacity.maximum_items.max(payload.maximum_items).max(release.maximum_items), maximum_copy_bytes: payload.maximum_copy_bytes, maximum_capacity_bytes: capacity.maximum_capacity_bytes, maximum_release_bytes: release.maximum_release_bytes, maximum_depth: 64 } }

fn observed(grant: RetainedCloneGrant, action: impl FnOnce() -> Result<RetainedCloneStep, ValueError>) -> RetainedCloneStep {
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(action);
    let step = result.unwrap();
    assert!(!heap.overflowed);
    assert!(step.progress().fits(grant));
    assert!(step.progress().copied_bytes + step.progress().retained_capacity_bytes + step.progress().released_bytes <= 4096);
    assert!(heap.requested_bytes <= step.progress().retained_capacity_bytes, "create inverse allocated unadmitted capacity: {heap:?}, {step:?}");
    assert!(heap.released_bytes <= step.progress().released_bytes, "create inverse released unadmitted layout: {heap:?}, {step:?}");
    step
}

fn close(cursor: &mut Puzzle2dCreateNodeInverseCursor) {
    cursor.begin_close();
    for _ in 0..1_000_000 {
        if cursor.terminal_is_empty() { return; }
        let copy=cursor.next_close_copy_byte_demand().unwrap();
        let capacity=cursor.next_close_capacity_byte_demand(copy).unwrap();
        let release=cursor.next_close_release_byte_demand().unwrap();
        let depth=cursor.next_close_depth_demand().unwrap();
        assert!(copy+capacity+release<=4096);
        assert!(depth>0, "a non-terminal inverse cursor quoted a zero-depth close step");
        let permit=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};
        assert_eq!(observed(Default::default(),||test_source_custody::close_turn(Default::default(), |effect| cursor.close_step(effect))).progress(),RetainedCloneProgress::default());
        for axis in 0..4 {
            let mut below=permit;
            let demand=match axis {0=>&mut below.maximum_copy_bytes,1=>&mut below.maximum_capacity_bytes,2=>&mut below.maximum_release_bytes,_=>&mut below.maximum_depth};
            if *demand==0 {continue;}*demand-=1;
            let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::close_turn(below, |effect| cursor.close_step(effect)));
            assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(!heap.overflowed);
            match result{Ok(step)=>assert_eq!(step.progress(),RetainedCloneProgress::default()),Err(error)=>assert!(axis==3&&error.kind==semio_framework_value::ValueRefusalKind::DepthLimit)}
            assert_eq!((cursor.next_close_copy_byte_demand().unwrap(),cursor.next_close_capacity_byte_demand(copy).unwrap(),cursor.next_close_release_byte_demand().unwrap(),cursor.next_close_depth_demand().unwrap()),(copy,capacity,release,depth));
        }
        observed(permit, || test_source_custody::close_turn(permit, |effect| cursor.close_step(effect)));
    }
    panic!("create inverse retained an owner or source alias after closure");
}

fn retire(inverse: PagedList<Puzzle2dMutation, {usize::MAX}>) {
    let (owner, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| ControlledRetirement::new(inverse));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    let mut owner = match owner { Ok(owner) => owner, Err((error, _)) => panic!("{error:?}") };
    for turn in 0..1_000_000 {
        if owner.terminal_is_empty() { return; }
        let permit = advance_grant();
        observed(permit, || test_source_custody::close_turn(permit, |effect| owner.step(4096, effect)));
    }
    panic!("create inverse returned owner did not retire");
}

#[test]
fn history_edit_puzzle2d_owned_create_inverse_preserves_unconditional_literal_intent_and_controlled_cancellation() {
    assert!(size_of::<Puzzle2dCreateNodeInverseCursor>() <= 4096);
    let corpus: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🟢️node/🌱create-node/🎮️prepare/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| { let value = value.as_str().unwrap(); match value.strip_prefix("$large:") { Some(suffix) => PagedUtf8::<{usize::MAX}>::from(format!("{}{suffix}", corpus["control"]["largePrefix"].as_str().unwrap().repeat(corpus["control"]["largeRepeats"].as_u64().unwrap() as usize))), None => value.into() } };
    let mut count = 0;
    for case in corpus["cases"].as_array().unwrap() {
        let payload = CreateNode { node: crate::standards::v1::subsets::any::schema::records::Puzzle2dNode { id: text(&case["mutation"]["node"]["id"]), text: Some(PagedUtf8::from("irrelevant immutable payload".repeat(6000))), ..Default::default() }, index: case["mutation"]["index"].as_u64().map(|value| value as usize) };
        let original = serde_json::to_value(&payload).unwrap();
        let mut mutation = test_source_custody::admit();
        let (mut cursor, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(Puzzle2dCreateNodeInverseCursor::default);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert_eq!(observed(RetainedCloneGrant::default(), || test_source_custody::run(RetainedCloneGrant::default(), |effect| cursor.advance(mutation.borrow(&payload), 4096, effect))).progress(), RetainedCloneProgress::default());
        let mut complete = false;
        for _turn in 0..1_000_000 {
            let (demand,_work)=cursor.advance_demand(mutation.borrow(&payload),4096,u64::MAX).unwrap();
            let permit=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
            if matches!(observed(permit, || test_source_custody::run(permit, |effect| cursor.advance(mutation.borrow(&payload), 4096, effect))), RetainedCloneStep::Complete(_)) { complete = true; break; }
        }
        assert!(complete);
        let (demand, work) = cursor.take_demand().unwrap();
        assert_eq!(work, 1);
        let permit = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let mut output = None;
        let denied = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..permit };
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| test_source_custody::run(denied, |effect| {
            let mut answer = None;
            drop(cursor.take_into(&mut output, effect, semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());
            answer.unwrap().unwrap()
        }));
        assert_eq!(step.progress(), RetainedCloneProgress::default());
        assert!(output.is_none());
        assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| test_source_custody::run(permit, |effect| {
            let mut answer = None;
            drop(cursor.take_into(&mut output, effect, semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());
            answer.unwrap().unwrap()
        }));
        assert!(matches!(step, RetainedCloneStep::Complete(_)));
        assert_eq!(step.progress().copied_bytes, demand.copy_bytes);
        assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
        let inverse = output.take().unwrap();
        assert_eq!(inverse.len(), 1);
        let Some(Puzzle2dMutation::DeleteNode(inverse_payload)) = inverse.first() else { panic!("create inverse lost its native DeleteNode intent") };
        assert_eq!(inverse_payload.id, text(&case["inverse"]["payload"]["id"]));
        assert!(cursor.take().is_none());
        close(&mut cursor);
        retire(inverse);
        assert_eq!(serde_json::to_value(&payload).unwrap(), original);
        let mut swapped = Puzzle2dCreateNodeInverseCursor::default();
        observed(advance_grant(), || test_source_custody::run(advance_grant(), |effect| swapped.advance(mutation.borrow(&payload), 4096, effect)));
        let other = payload.clone();
        assert!(swapped.advance_demand(mutation.borrow(&other),4096,u64::MAX).is_err());
        assert!(test_source_custody::run(advance_grant(), |effect| swapped.advance(mutation.borrow(&other), 4096, effect)).is_err());
        close(&mut swapped);
        if case["id"] == "large-prefix" {
            let mut cancelled = Puzzle2dCreateNodeInverseCursor::default();
            let mut copied = 0;
            for turn in 0..1_000_000 {
                let permit = advance_grant();
                let step = observed(permit, || test_source_custody::run(permit, |effect| cancelled.advance(mutation.borrow(&payload), 4096, effect)));
                assert!(!matches!(step, RetainedCloneStep::Complete(_)));
                copied += step.progress().copied_bytes;
                if copied >= corpus["inverseOwnership"]["cancelAfterBodyBytes"].as_u64().unwrap() as usize { break; }
            }
            assert!(copied > 0);
            close(&mut cancelled);
            assert!(cancelled.take().is_none());
        }
        test_source_custody::close(&mut mutation);
        count += 1;
    }
    assert_eq!(count, 16);
}

/// ➕️ The concrete inverse this owner prepares sums to the negative of the forward diff (law L3) on the committed applied vectors of its family.
#[semio_framework_async_macros::async_test]
async fn the_prepared_family_inverse_sums_to_the_negative_diff() {
    macro_rules! vector {
        ($kind:literal, $case:literal) => {
            (
                repo_text!(concat!("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/📸️snapshot/⬅️before/🔣️.json")),
                repo_text!(concat!("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/🦠️mutation/🔣️.json")),
            )
        };
    }
    for (before, mutation) in [
    vector!("🟢️node/🌱create-node", "🌱️appends-node-c"),
    vector!("🟢️node/🌱create-node", "🌱️appends"),
    ] {
        let before: crate::Puzzle2dSnapshot = semio_framework_pack_json::from_json_str(before, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes");
        let mutation: crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation = semio_framework_pack_json::from_json_str(mutation, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes");
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &before).await;
    }
}


#[test]
fn literal_inverse_original_reply_rejects_recovery_and_source_swaps_before_effects() {
    use semio_framework_value::{OriginalRetirementFailure, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_framework_value::retained_clone::{OriginalEffectCallbackMode, OriginalEffectReply};
    let payload = CreateNode { node: crate::standards::v1::subsets::any::schema::records::Puzzle2dNode { id: PagedUtf8::from("original"), ..Default::default() }, index: None };
    let other = CreateNode { node: crate::standards::v1::subsets::any::schema::records::Puzzle2dNode { id: PagedUtf8::from("other"), ..Default::default() }, index: None };
    let source = test_source_custody::admit();
    let mut cursor = Puzzle2dCreateNodeInverseCursor::default();
    let grant = advance_grant();
    let mut run = |cursor: &mut Puzzle2dCreateNodeInverseCursor, input: &CreateNode, force_recover: bool| {
        test_source_custody::driven(grant, |effect| {
            let before = effect.performed_boundary();
            let mut answer = None;
            let reply = OriginalEffectReply::borrow(&mut answer).unwrap();
            let recover = force_recover || effect.invocation().is_some_and(|invocation| invocation.mode() == OriginalEffectCallbackMode::Recover);
            let call = if recover { cursor.recover_advance_into(source.borrow(input), 4096, 1 << 20, effect, reply) } else { cursor.advance_into(source.borrow(input), 4096, 1 << 20, effect, reply) };
            let result = match call { Ok(done) => { drop(done); answer }, Err(error) => Some(Err(OriginalRetirementFailure::from(error))) };
            let work = effect.performed_since(before).unwrap();
            match result { Some(result) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work }), None => RetainedWorkPoll::Pending { work } }
        })
    };
    let wrong = run(&mut cursor, &payload, true);
    assert!(wrong.result.is_err());
    assert_eq!(wrong.work, 0);
    let admitted = run(&mut cursor, &payload, false);
    assert!(admitted.result.unwrap().progress().copied_items > 0);
    let swapped = run(&mut cursor, &other, false);
    assert!(swapped.result.is_err());
    assert_eq!(swapped.work, 0);
    assert!(!cursor.advance_pending());
    close(&mut cursor);
    drop(run);
    let mut source = source;
    test_source_custody::close(&mut source);
}


#[test]
fn literal_inverse_empty_cancellation_drives_paid_original_replies() {
    use semio_framework_value::{OriginalRetirementFailure,RetainedWorkOutcome,RetainedWorkPoll};
    use semio_framework_value::retained_clone::{OriginalEffectCallbackMode,OriginalEffectReply};
    let mut cursor=Puzzle2dCreateNodeInverseCursor::default();
    let (demand,_) = cursor.begin_cancellation_demand().unwrap();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let started=test_source_custody::driven(grant,|effect|{
        let before=effect.performed_boundary();let mut answer=None;
        let result=cursor.begin_cancellation_into(effect,OriginalEffectReply::borrow(&mut answer).unwrap());
        let answer=match result{Ok(done)=>{drop(done);answer},Err(error)=>Some(Err(OriginalRetirementFailure::from(error)))};
        let work=effect.performed_since(before).unwrap();
        match answer{Some(result)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work}),None=>RetainedWorkPoll::Pending{work}}
    });
    assert!(matches!(started.result.unwrap(),RetainedCloneStep::Complete(_)));
    for _ in 0..100_000 {
        if cursor.terminal_is_empty(){break;}
        assert!(!cursor.cancellation_requires_original_birth());
        assert!(!cursor.cancellation_requires_original_control());
        let (demand,_) = cursor.cancellation_demand(4096).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
        let turn=test_source_custody::driven(grant,|effect|{
            let before=effect.performed_boundary();let mut answer=None;let token=OriginalEffectReply::borrow(&mut answer).unwrap();
            let recover=effect.invocation().is_some_and(|invocation|invocation.mode()==OriginalEffectCallbackMode::Recover);
            let result=if recover{cursor.recover_cancellation_into(4096,effect,token)}else{cursor.cancellation_into(4096,effect,token)};
            let answer=match result{Ok(done)=>{drop(done);answer},Err(error)=>Some(Err(OriginalRetirementFailure::from(error)))};
            let work=effect.performed_since(before).unwrap();
            match answer{Some(result)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work}),None=>RetainedWorkPoll::Pending{work}}
        });
        turn.result.unwrap();
    }
    assert!(cursor.terminal_is_empty());
}
