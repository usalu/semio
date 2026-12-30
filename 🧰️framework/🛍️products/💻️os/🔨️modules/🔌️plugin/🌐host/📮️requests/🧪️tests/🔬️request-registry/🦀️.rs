//! 🧪️ Request queue behavior through the actor host’s public registry API.

use std::{future::Future, task::{Context, Poll, Waker}};

use semio_framework::kernel::{Effect, RequestId};
use semio_plugin_actor_host::{requests::{RequestCloseStep, RequestRegistry, SharedRequestReceiver}, Host};

#[semio_framework_async_macros::async_test]
async fn resolve_before_first_poll_leaves_the_future_immediately_ready() {
    let registry = RequestRegistry::new();
    let future = registry.request(|req| Effect::CancelJob { job: req.0 });
    assert_eq!(registry.drain().len(), 1, "request() must queue exactly one effect");
    registry.resolve(RequestId(1), Ok(b"ok".to_vec()));
    let mut future = Box::pin(future);
    let waker = futures_test_waker();
    let mut cx = Context::from_waker(waker);
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(bytes)) => assert_eq!(bytes, b"ok"),
        Poll::Ready(Err(fault)) => panic!("expected Ok, got a fault: {fault:?}"),
        Poll::Pending => panic!("a request resolved before its first poll must be immediately ready"),
    }
}

/// 🧩️ 710 bytes, non-trivial and non-uniform
#[semio_framework_async_macros::async_test]
async fn append_chunk_reassembles_a_multi_chunk_body_to_the_exact_original_bytes() {
    let registry = RequestRegistry::new();
    let future = registry.request(|req| Effect::CancelJob { job: req.0 });
    let original: Vec<u8> = (0u8..=255).chain(0u8..=255).chain(0u8..100).collect();
    for (index, window) in original.chunks(97).enumerate() {
        let done = (index + 1) * 97 >= original.len();
        registry.append_chunk(RequestId(1), window, done, 1024 * 1024).unwrap();
    }
    let mut future = Box::pin(future);
    let waker = futures_test_waker();
    let mut cx = Context::from_waker(waker);
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(bytes)) => assert_eq!(bytes, original, "every chunk (not just the final one) must survive reassembly"),
        Poll::Ready(Err(fault)) => panic!("expected Ok, got a fault: {fault:?}"),
        Poll::Pending => panic!("the request must be Ready once the final (done) chunk arrived"),
    }
}

/// 🚫️ 80 > 64 cap — must fault here, not wait for `done`
#[semio_framework_async_macros::async_test]
async fn append_chunk_over_cap_faults_instead_of_silently_truncating() {
    let registry = RequestRegistry::new();
    let future = registry.request(|req| Effect::CancelJob { job: req.0 });
    registry.append_chunk(RequestId(1), &[0u8; 40], false, 64);
    registry.append_chunk(RequestId(1), &[0u8; 40], false, 64);
    let mut future = Box::pin(future);
    let waker = futures_test_waker();
    let mut cx = Context::from_waker(waker);
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(Err(fault)) => assert_eq!(fault.code.0, "plugin.request-registry.body-too-large"),
        Poll::Ready(Ok(bytes)) => panic!("must fault over cap, not silently truncate — got {} bytes", bytes.len()),
        Poll::Pending => panic!("the over-cap chunk must resolve the request immediately, not wait for `done`"),
    }
}

/// 👻️ Never requested
///
/// arrives after resolve
#[semio_framework_async_macros::async_test]
async fn append_chunk_on_an_unknown_or_already_resolved_id_is_a_harmless_no_op() {
    let registry = RequestRegistry::new();
    registry.append_chunk(RequestId(999), &[1, 2, 3], false, 1024).unwrap();
    let future = registry.request(|req| Effect::CancelJob { job: req.0 });
    registry.resolve(RequestId(1), Ok(b"already done".to_vec()));
    registry.append_chunk(RequestId(1), &[9, 9, 9], true, 1024).unwrap();
    let mut future = Box::pin(future);
    let waker = futures_test_waker();
    let mut cx = Context::from_waker(waker);
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(bytes)) => assert_eq!(bytes, b"already done", "a late chunk must not clobber an already-resolved result"),
        other => panic!("expected the original resolution to stand, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn pending_ids_reports_only_unresolved_requests() {
    let registry = RequestRegistry::new();
    let _first = registry.request(|req| Effect::CancelJob { job: req.0 });
    let _second = registry.request(|req| Effect::CancelJob { job: req.0 });
    assert_eq!(registry.pending_ids().len(), 2);
    registry.resolve(RequestId(1), Ok(Vec::new()));
    assert_eq!(registry.pending_ids(), vec![RequestId(2)]);
}

/// 🚫️ A cancelled instance's future observes neither Ready nor a wake — it simply never
/// resolves. The slot is gone outright (no leaked entry to poll against later).
#[semio_framework_async_macros::async_test]
async fn cancel_instance_removes_only_that_instances_pending_requests() {
    let registry = RequestRegistry::new();
    let scoped_to_7 = registry.for_instance(7);
    let scoped_to_9 = registry.for_instance(9);
    let _seven_a = scoped_to_7.request(|req| Effect::CancelJob { job: req.0 });
    let _seven_b = scoped_to_7.request(|req| Effect::CancelJob { job: req.0 });
    let nine = scoped_to_9.request(|req| Effect::CancelJob { job: req.0 });

    assert_eq!(registry.pending_ids().len(), 3, "all three requests share the one underlying queue");
    let before = registry.pending_ids().len();
    let mut cursor = registry.begin_cancel_instance(7);
    while registry.cancel_instance_step(&mut cursor) != RequestCloseStep::Complete {}
    let removed = before - registry.pending_ids().len();
    assert_eq!(removed, 2, "cancel_instance must report exactly the count it removed");
    assert_eq!(registry.pending_ids(), vec![RequestId(3)], "only instance 9's request must survive");

    let mut nine = Box::pin(nine);
    let waker = futures_test_waker();
    let mut cx = Context::from_waker(waker);
    assert!(matches!(nine.as_mut().poll(&mut cx), Poll::Pending), "the surviving instance's request is unaffected");
}

#[semio_framework_async_macros::async_test]
async fn cancel_instance_on_an_instance_with_no_pending_requests_is_a_harmless_no_op() {
    let registry = RequestRegistry::new();
    let mut cursor = registry.begin_cancel_instance(42);
    while registry.cancel_instance_step(&mut cursor) != RequestCloseStep::Complete {}
    assert!(registry.pending_ids().is_empty());
}

/// 🔢️ Id 1, instance 0
///
/// id 2, instance 3
#[semio_framework_async_macros::async_test]
async fn for_instance_shares_the_same_id_counter_as_the_registry_it_was_derived_from() {
    let registry = RequestRegistry::new();
    let scoped = registry.for_instance(3);
    let _first = registry.request(|req| Effect::CancelJob { job: req.0 });
    let _second = scoped.request(|req| Effect::CancelJob { job: req.0 });
    let mut cursor = registry.begin_cancel_instance(3);
    while registry.cancel_instance_step(&mut cursor) != RequestCloseStep::Complete {}
    assert_eq!(registry.pending_ids(), vec![RequestId(1)]);
}

/// 🔁️ A continuation draws from the SAME id counter as a parked-future request and queues its
/// effect on the SAME outbound queue — that shared counter is what makes a minted `req` unable to
/// collide with a future's, which a hand-written `RequestId(105)` never guaranteed.
///
/// id 1
#[semio_framework_async_macros::async_test]
async fn request_continuation_queues_one_effect_and_shares_the_request_id_counter() {
    let registry = RequestRegistry::new();
    let _parked = registry.request(|req| Effect::CancelJob { job: req.0 });
    let minted = registry.request_continuation("flowEvalResolve".to_string(), "{}".to_string(), |req| Effect::CancelJob { job: req.0 }).expect("continuation admission");
    assert_eq!(minted, RequestId(2), "a continuation must not restart or share the parked-future counter");
    assert_eq!(registry.drain().len(), 2, "both the parked request and the continuation queue exactly one effect each");
    assert_eq!(registry.pending_ids(), vec![RequestId(1)], "a continuation parks no future, so it is not a pending checkpoint id");
}

/// 🔁️ `take_continuation` answers exactly once, and only for a continuation id — a parked-future id
/// stays with `resolve`, which is what keeps the two delivery shapes from stealing each other's work.
///
/// id 1, instance 0
#[semio_framework_async_macros::async_test]
async fn take_continuation_answers_once_and_never_claims_a_parked_future() {
    let registry = RequestRegistry::new();
    let scoped = registry.for_instance(5);
    let parked = registry.request(|req| Effect::CancelJob { job: req.0 });
    let minted = scoped.request_continuation("flowTessellateResolve".to_string(), r#"{"nodeHash":8}"#.to_string(), |req| Effect::CancelJob { job: req.0 }).expect("continuation admission");
    assert!(registry.take_continuation(RequestId(1)).is_none(), "a parked-future id is never a continuation");
    let taken = registry.take_continuation(minted).expect("the minted id owns a continuation");
    assert_eq!(taken.instance, 5, "the continuation remembers the instance whose handle minted it");
    assert_eq!(taken.response_action, "flowTessellateResolve");
    assert_eq!(taken.request_json, r#"{"nodeHash":8}"#);
    assert!(registry.take_continuation(minted).is_none(), "a continuation is consumed by its first taker");
    drop(parked);
}

/// 🔁️ `resolve` on a continuation id is inert — the continuation survives it intact, so a stray
/// completion route can never silently consume a redispatch that has not been dispatched yet.
#[semio_framework_async_macros::async_test]
async fn resolve_does_not_consume_or_corrupt_a_continuation() {
    let registry = RequestRegistry::new();
    let minted = registry.request_continuation("flowEvalResolve".to_string(), "{}".to_string(), |req| Effect::CancelJob { job: req.0 }).expect("continuation admission");
    registry.resolve(minted, Ok(b"ignored".to_vec()));
    assert_eq!(registry.take_continuation(minted).map(|taken| taken.response_action), Some("flowEvalResolve".to_string()));
}

/// 🔁️ `Event::InstanceClose` cancellation sweeps continuations exactly like parked requests: a
/// closed instance can never be redispatched into.
#[semio_framework_async_macros::async_test]
async fn cancel_instance_sweeps_a_continuation_of_that_instance_only() {
    let registry = RequestRegistry::new();
    let doomed = registry.for_instance(9).request_continuation("flowEvalResolve".to_string(), "{}".to_string(), |req| Effect::CancelJob { job: req.0 }).expect("continuation admission");
    let survivor = registry.for_instance(4).request_continuation("flowTessellateResolve".to_string(), "{}".to_string(), |req| Effect::CancelJob { job: req.0 }).expect("continuation admission");
    let mut cursor = registry.begin_cancel_instance(9);
    while registry.cancel_instance_step(&mut cursor) != RequestCloseStep::Complete {}
    assert!(registry.take_continuation(doomed).is_none(), "the closed instance's continuation must be gone");
    assert!(registry.take_continuation(survivor).is_some(), "another instance's continuation must be untouched");
}

fn futures_test_waker() -> &'static Waker {
    Waker::noop()
}

/// 📮️ The admitted original result changes only the same occupied pending request.
#[test]
fn original_completed_result_preserves_refused_donor_and_redispatch_occupancy(){
 let registry=RequestRegistry::new();let future=registry.for_instance(71).request(|req|Effect::CancelJob{job:req.0});let id=registry.pending_ids()[0];let partial=b"source-page".to_vec();registry.append_chunk(id,&partial,false,1024).unwrap();assert_eq!(registry.pending_instance(id),Some(71));let original=registry.take_pending_partial(id).unwrap();assert_eq!(original,partial);let mut result=Some(Ok(b"source-result".to_vec()));let pointer=result.as_ref().unwrap().as_ref().unwrap().as_ptr();assert!(registry.resolve_original(RequestId(u64::MAX),&mut result).is_err());assert_eq!(result.as_ref().unwrap().as_ref().unwrap().as_ptr(),pointer);assert!(registry.resolve_original(id,&mut result).is_ok());assert!(result.is_none());drop(future);
 let req=registry.for_instance(72).request_continuation("receive".into(),"{}".into(),|req|Effect::CancelJob{job:req.0}).unwrap();let continuation=registry.take_continuation(req).unwrap();assert_eq!(registry.instance_of(req),Some(72));assert!(registry.take_continuation(req).is_none());registry.release_completed(req);assert_eq!(registry.instance_of(req),None);drop(continuation);
}


#[test]
fn retained_request_is_send_preserves_original_body_and_requires_funded_close() {
    fn is_send<T: Send>() {}
    is_send::<SharedRequestReceiver>();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🔬️unit/retained.json")).unwrap();
    for kind in law["completionKinds"].as_array().unwrap() {
        retained_request_receipt_law(&law, kind == "document-original");
    }
}

fn retained_request_receipt_law(law: &serde_json::Value, document_original: bool) {
    use semio_framework_job::{OriginalJobFixtureCaller, OperationId, Generation, RetainedCloneGrant, RetainedCloneProgress};
    let registry = RequestRegistry::new();
    let grant=RetainedCloneGrant { maximum_items: 100000, maximum_copy_bytes: 1<<20, maximum_capacity_bytes: 1<<20, maximum_release_bytes: 1<<20, maximum_depth: 128 };
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(773), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 100000);
    let instance = law["instance"].as_u64().unwrap() as u32;
    let mut receiver = if document_original {
        let host = Host::new(registry.for_instance(instance)).retained_original_host();
        std::thread::spawn(move || {
            host.original_open_retained("document".into(), "weather-head".into(), [1; 32], futures_test_waker().clone())
        }).join().unwrap().unwrap()
    } else {
        registry.for_instance(instance).request_retained(futures_test_waker().clone(), |req| Effect::LinkResolve { req, link: "weather-head".into() }).unwrap()
    };
    let id = RequestId(1);
    let identity = receiver.original_open_identity();
    assert_eq!(identity.is_some(), document_original);
    if let Some(identity) = identity {
        assert!(identity.matches_receipt(id.0));
        assert!(!identity.matches_receipt(id.0 + 1));
    }
    let effects = registry.drain();
    assert!(matches!(effects.as_slice(), [Effect::LinkResolve { req, .. } | Effect::DocumentOriginalOpen { req, .. }] if *req == id));
    assert_eq!(registry.pending_instance(id), (!document_original).then_some(instance));
    assert_eq!(registry.original_pending_instance(id), document_original.then_some(instance));
    assert!(receiver.is_pending());
    let mut body = Some(Ok(law["body"].as_str().unwrap().as_bytes().to_vec()));
    let pointer = body.as_ref().unwrap().as_ref().unwrap().as_ptr();
    assert!(registry.resolve_original(RequestId(2), &mut body).is_err());
    if document_original {
        assert!(registry.resolve_original(id, &mut body).is_err());
        assert_eq!(body.as_ref().unwrap().as_ref().unwrap().as_ptr(), pointer);
        assert!(registry.resolve_document_original(id, &mut body).is_ok());
        registry.release_completed(id);
        assert_eq!(registry.instance_of(id), Some(instance));
        registry.release_document_original(id);
    } else {
        assert!(registry.resolve_document_original(id, &mut body).is_err());
        assert_eq!(body.as_ref().unwrap().as_ref().unwrap().as_ptr(), pointer);
        assert!(registry.resolve_original(id, &mut body).is_ok());
        registry.release_document_original(id);
        assert_eq!(registry.instance_of(id), Some(instance));
        registry.release_completed(id);
    }
    assert!(body.is_none());
    assert_eq!(registry.instance_of(id), None);
    let zero=RetainedCloneGrant { maximum_items:0, maximum_copy_bytes:0, maximum_capacity_bytes:0, maximum_release_bytes:0, maximum_depth:0 };
    let (none,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(zero,|cx|receiver.take_original(cx)).unwrap());
    assert!(none.is_none());
    assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    let received = if document_original {
        caller.retirement_turn(grant, |cx| receiver.take_original_for_retirement(cx))
    } else {
        caller.turn(grant, |cx| receiver.take_original(cx))
    };
    let mut result = received.unwrap().unwrap().unwrap();
    assert_eq!(result.as_ptr(),pointer);
    assert_eq!(result,law["body"].as_str().unwrap().as_bytes());
    result.clear();
    drop(result);
    for _ in 0..law["maximumCloseTurns"].as_u64().unwrap() {
        if receiver.terminal_is_empty(){break;}
        let before=caller.cumulative_receipt();
        let ((),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|{
            let demand=receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{let result=receiver.close_step(effect);semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()})})?;
            Ok(())
        }).unwrap());
        let after=caller.cumulative_receipt();
        assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));
    }
    assert!(receiver.terminal_is_empty());
    if let Ok(step)=caller.with_source_effect(zero,|effect|receiver.close_step(effect)){assert_eq!(step.unwrap().progress(),RetainedCloneProgress::default());}
    drop(receiver);
    caller.retire(grant);
}

#[test]
fn retained_document_original_direct_receipt_obeys_frame_cap_and_custody() {
    use semio_framework_job::{OriginalJobFixtureCaller, OperationId, Generation, RetainedCloneGrant};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🔬️unit/retained.json")).unwrap();
    let cap = semio_framework::kernel::document_original::DOCUMENT_ORIGINAL_PAGE_BYTES + law["receiptFrameOverhead"].as_u64().unwrap() as usize;
    let grant = RetainedCloneGrant { maximum_items: 100000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    for excess in [0, 1] {
        let registry = RequestRegistry::new();
        let host = Host::new(registry.for_instance(73)).retained_original_host();
        let mut receiver = host.original_open_retained("document".into(), "link".into(), [1; 32], futures_test_waker().clone()).unwrap();
        let mut donor = Some(Ok(vec![42; cap + excess]));
        let pointer = donor.as_ref().unwrap().as_ref().unwrap().as_ptr();
        assert!(registry.resolve_document_original(RequestId(1), &mut donor).is_ok());
        registry.release_document_original(RequestId(1));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(774), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 100000);
        let result = caller.retirement_turn(grant, |cx| receiver.take_original_for_retirement(cx)).unwrap().unwrap();
        if excess == 0 {
            assert!(donor.is_none());
            let bytes = result.unwrap();
            assert_eq!(bytes.as_ptr(), pointer);
            assert_eq!(bytes.len(), cap);
        } else {
            assert_eq!(donor.as_ref().unwrap().as_ref().unwrap().as_ptr(), pointer);
            assert!(result.is_err());
        }
        for _ in 0..law["maximumCloseTurns"].as_u64().unwrap() {
            if receiver.terminal_is_empty() { break; }
            caller.turn(grant, |cx| {
                let demand = receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?;
                semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
                    let result = receiver.close_step(effect);
                    semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() })
                })?;
                Ok(())
            }).unwrap();
        }
        assert!(receiver.terminal_is_empty());
        drop(receiver);
        caller.retire(grant);
    }
}

#[test]
fn retained_upload_requests_use_the_same_instance_epoch_and_keep_page_bytes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🔬️unit/upload.json")).unwrap();
    let registry = RequestRegistry::new();
    let instance = law["instance"].as_u64().unwrap() as u32;
    let host = Host::new(registry.for_instance(instance)).retained_original_host();
    let wake = futures_test_waker().clone();
    let bytes: Vec<u8> = law["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let _open = host.original_upload_open_retained("document".into(), bytes.len() as u64, "image/png".into(), wake.clone()).unwrap();
    let _poll = host.original_upload_poll_retained(7, wake.clone()).unwrap();
    let _page = host.original_upload_page_retained(7, 0, bytes.clone(), wake.clone()).unwrap();
    let _commit = host.original_upload_commit_retained(7, wake.clone()).unwrap();
    let _cancel = host.original_upload_cancel_retained(7, wake).unwrap();
    let effects = registry.drain();
    assert!(matches!(&effects[0], Effect::DocumentOriginalUploadOpen { document_id, length, media_type, .. } if document_id == "document" && *length == bytes.len() as u64 && media_type == "image/png"));
    assert!(matches!(&effects[1], Effect::DocumentOriginalUploadPoll { owner: 7, .. }));
    assert!(matches!(&effects[2], Effect::DocumentOriginalUploadPage { owner: 7, offset: 0, bytes: actual, .. } if actual == &bytes));
    assert!(matches!(&effects[3], Effect::DocumentOriginalUploadCommit { owner: 7, .. }));
    assert!(matches!(&effects[4], Effect::DocumentOriginalUploadCancel { owner: 7, .. }));
    for id in 1..=5 { assert_eq!(registry.original_pending_instance(RequestId(id)), Some(instance)); }
}
