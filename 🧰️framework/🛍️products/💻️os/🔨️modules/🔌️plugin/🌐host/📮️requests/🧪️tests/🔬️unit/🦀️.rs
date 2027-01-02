use super::*;

struct CountWake(std::sync::atomic::AtomicUsize);
impl std::task::Wake for CountWake {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

// 🚫️async: E4 fn-pointer slot — Waker::noop() replaces the hand-rolled RawWakerVTable outright;
// no vtable fn-pointer slot survives to tag.
fn futures_test_waker() -> &'static Waker {
    Waker::noop()
}

#[test]
fn exact_retained_cancel_keeps_other_instances_and_never_delivers_marked_effect() {
    cancel_exact_effect(false);
    cancel_exact_effect(true);
}

fn cancel_exact_effect(linked:bool) {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("retained.json")).unwrap();
    let close_turns = fixture["maximumCloseTurns"].as_u64().unwrap();
    let law = &fixture["cancelExact"];
    let instance=law["instance"].as_u64().unwrap() as u32;let other=law["otherInstance"].as_u64().unwrap() as u32;
    let grant=RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
    let registry=RequestRegistry::new();let scoped=registry.for_instance(instance);let foreign=registry.for_instance(other);let host=crate::Host::new(scoped.clone());let foreign_host=crate::Host::new(foreign.clone());
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(1),grant,semio_framework_job::logical_now_us,u64::MAX,100000);
    let link=&law["linkedArtifact"];
    let mut receiver=if linked {
        let maximum=link["maximumBytes"].as_u64().unwrap() as usize;
        let oversized = "x".repeat(maximum + 1);
        for rejected in ["", oversized.as_str()] {
            let result = caller.with_source_effect(grant, |effect| host.resolve_link_retained_funded(rejected, effect)).ok().unwrap();
            assert!(result.is_err());
        }
        let address = link["link"].as_str().unwrap();
        let admitted = caller.with_source_effect(grant, |effect| host.resolve_link_retained_funded(address, effect)).ok().unwrap();
        admitted.unwrap().expect("funded link request").0
    } else {
        scoped.request_retained_inert(|req|Effect::BlobWrite{req,media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},bytes:vec![7;law["payloadBytes"].as_u64().unwrap() as usize]}).unwrap()
    };
    let minimum_release=if linked {link["link"].as_str().unwrap().len()} else {law["minimumReleaseBytes"].as_u64().unwrap() as usize};
    let mut unrelated=foreign.request_retained_inert(|req|Effect::BlobLoad{req,hash:law["otherHash"].as_str().unwrap().into()}).unwrap();
    assert_eq!(host.owns_retained_receiver(&receiver),Some(true));assert_eq!(foreign_host.owns_retained_receiver(&receiver),Some(false));assert!(!receiver.register_wake(futures_test_waker()));
    let partial=receiver.with_reply_lock(||{registry.append_chunk(RequestId(1),b"xy",false,16).unwrap();registry.take_pending_partial(RequestId(1))});assert_eq!(partial.as_deref(),Some(&b"xy"[..]));
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let blocked=caller.with_source_effect(grant,|effect|{let mut nested=effect.nested_within(denied,1000);receiver.request_cancel(&mut nested)}).ok().unwrap().unwrap();assert_eq!(blocked.progress(),Default::default());assert_eq!(receiver.cancellation_requested(),Some(false));
    caller.with_source_effect(grant,|effect|receiver.request_cancel(effect)).ok().unwrap().unwrap();assert_eq!(receiver.cancellation_requested(),Some(true));
    let (identity,_)=caller.with_source_effect(grant,|effect|receiver.cancellation_identity(effect)).ok().unwrap().unwrap().unwrap();
    assert!(foreign_host.cancel_retained_demand(&identity,false,4096).is_err());
    let delivered=registry.drain();assert!(matches!(delivered.as_slice(),[Effect::BlobLoad{hash,..}] if hash==law["otherHash"].as_str().unwrap()));
    for _ in 0..law["heldChurnTurns"].as_u64().unwrap(){foreign.emit(Effect::Notify{message:law["churnMessage"].as_str().unwrap().into()});let churn=registry.drain();assert!(matches!(churn.as_slice(),[Effect::Notify{message}] if message==law["churnMessage"].as_str().unwrap()));}
    let mut done=false;let mut denied_release=false;for _ in 0..law["maximumTurns"].as_u64().unwrap(){if done{break}let blocked=receiver.with_reply_lock(||caller.with_source_effect(grant,|effect|host.cancel_retained_step(&identity,&mut done,effect)).ok().unwrap().unwrap());assert_eq!(blocked.progress(),Default::default());assert!(!done);foreign.emit(Effect::Notify{message:law["churnMessage"].as_str().unwrap().into()});let churn=registry.drain();assert!(matches!(churn.as_slice(),[Effect::Notify{message}] if message==law["churnMessage"].as_str().unwrap()));let demand=host.cancel_retained_demand(&identity,false,4096).unwrap();if !denied_release&&demand.release_bytes>=minimum_release{let no_release=RetainedCloneGrant{maximum_release_bytes:0,..grant};let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.with_source_effect(grant,|effect|{let mut nested=effect.nested_within(no_release,1000);host.cancel_retained_step(&identity,&mut done,&mut nested)}).ok().unwrap().unwrap());assert_eq!(step.progress().released_bytes,0);assert_eq!(heap.released_bytes,0);assert!(!done);denied_release=true}caller.with_source_effect(grant,|effect|host.cancel_retained_step(&identity,&mut done,effect)).ok().unwrap().unwrap();}assert!(done&&denied_release);assert_eq!(receiver.cancellation_requested(),Some(true));
    assert!(registry.drain().is_empty());registry.resolve(RequestId(1),Ok(vec![1]));assert!(receiver.is_disconnected());
    registry.resolve(RequestId(2),Ok(vec![2]));
    for r in [&mut receiver,&mut unrelated]{for _ in 0..close_turns{if r.terminal_is_empty(){break}caller.with_source_effect(grant,|effect|r.close_step(effect)).ok().unwrap().unwrap();}assert!(r.terminal_is_empty());}
    let counter=std::sync::Arc::new(CountWake(std::sync::atomic::AtomicUsize::new(0)));let wake=std::task::Waker::from(counter.clone());assert!(!wake.will_wake(std::task::Waker::noop()));
    let mut custom=scoped.request_retained(wake,|req|Effect::BlobLoad{req,hash:"custom-wake".into()}).unwrap();assert_eq!(host.owns_retained_receiver(&custom),law["customWakeEligible"].as_bool());
    assert!(caller.with_source_effect(grant,|effect|custom.request_cancel(effect)).ok().unwrap().is_err());assert_eq!(counter.0.load(std::sync::atomic::Ordering::Relaxed),0);
    let events=registry.drain();let [Effect::BlobLoad{req,..}]=events.as_slice() else{panic!("custom wake request")};registry.resolve(*req,Ok(vec![3]));assert_eq!(counter.0.load(std::sync::atomic::Ordering::Relaxed),1);
    for _ in 0..close_turns{if custom.terminal_is_empty(){break}caller.with_source_effect(grant,|effect|custom.close_step(effect)).ok().unwrap().unwrap();}assert!(custom.terminal_is_empty());
    caller.retire(grant);
}

#[test]
fn retained_completion_retries_busy_reply_without_moving_the_donor() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    let law: serde_json::Value = serde_json::from_str(include_str!("retained.json")).unwrap();
    let law = &law["deliveryContention"];
    assert_eq!(law["expected"], serde_json::json!(["Busy", "Delivered", "Unavailable"]));
    let bytes: Vec<u8> = serde_json::from_value(law["body"].clone()).unwrap();
    let registry = RequestRegistry::new();
    let scoped = registry.for_instance(law["instance"].as_u64().unwrap() as u32);
    let mut receiver = scoped.request_retained_inert(|req| Effect::CancelJob { job: req.0 }).unwrap();
    let request = registry.pending_ids()[0];
    let mut result = Some(Ok(bytes.clone()));
    let address = result.as_ref().unwrap().as_ref().unwrap().as_ptr();
    receiver.with_reply_lock(|| assert_eq!(registry.resolve_original(request, &mut result), Err(ReplyDeliveryRefusal::Busy)));
    assert_eq!(result.as_ref().unwrap().as_ref().unwrap().as_ptr(), address);
    assert_eq!(registry.resolve_original(request, &mut result), Ok(()));
    assert!(result.is_none());
    registry.release_completed(request);
    let mut later = Some(Ok(vec![0]));
    assert_eq!(registry.resolve_original(request, &mut later), Err(ReplyDeliveryRefusal::Unavailable));
    assert_eq!(later.unwrap().unwrap(), vec![0]);
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(942), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 100000);
    let received = caller.bare_turn(grant, |cx| receiver.take_original(cx)).unwrap().unwrap().unwrap();
    assert_eq!(received.as_ptr(), address);
    assert_eq!(received, bytes);
    assert!(caller.bare_turn(grant, |cx| receiver.take_original(cx)).unwrap().is_none());
    for _ in 0..32 {
        if receiver.terminal_is_empty() { break; }
        caller.with_source_effect(grant, |effect| receiver.close_step(effect)).ok().unwrap().unwrap();
    }
    assert!(receiver.terminal_is_empty());
    caller.retire(grant);
}

#[test]
fn shared_terminal_chunks_retry_without_losing_prologue_or_overflow_fault() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    let law: serde_json::Value = serde_json::from_str(include_str!("retained.json")).unwrap();
    let law = &law["deliveryContention"]["terminalChunks"];
    let head: Vec<u8> = serde_json::from_value(law["head"].clone()).unwrap();
    let tail: Vec<u8> = serde_json::from_value(law["tail"].clone()).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for row in law["cases"].as_array().unwrap() {
        let cap = row["cap"].as_u64().unwrap() as usize;
        let registry = RequestRegistry::new();
        let wake = std::sync::Arc::new(CountWake(std::sync::atomic::AtomicUsize::new(0)));
        let mut receiver = registry.for_instance(84).request_retained(std::task::Waker::from(wake.clone()), |req| Effect::CancelJob { job: req.0 }).unwrap();
        let request = registry.pending_ids()[0];
        registry.append_chunk(request, &head, false, cap).unwrap();
        receiver.with_reply_lock(|| assert_eq!(registry.append_chunk(request, &tail, true, cap), Err(ReplyDeliveryRefusal::Busy)));
        assert_eq!(wake.0.load(std::sync::atomic::Ordering::Relaxed), 0);
        registry.append_chunk(request, &tail, true, cap).unwrap();
        assert_eq!(wake.0.load(std::sync::atomic::Ordering::Relaxed), 1);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(943), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 100000);
        let reply = caller.bare_turn(grant, |cx| receiver.take_original(cx)).unwrap().unwrap();
        if let Some(code) = row["fault"].as_str() {
            assert_eq!(reply.unwrap_err().code.0.as_str(), code);
        } else {
            assert_eq!(serde_json::to_value(reply.unwrap()).unwrap(), row["body"]);
        }
        registry.append_chunk(request, &tail, true, cap).unwrap();
        assert_eq!(wake.0.load(std::sync::atomic::Ordering::Relaxed), 1);
        caller.with_source_effect(grant, |effect| receiver.close_step(effect)).ok().unwrap().unwrap();
        assert!(receiver.terminal_is_empty());
        caller.retire(grant);
    }
}

#[test]
fn current_range_registration_follows_the_real_pending_slot() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("current-range-registration.json")).unwrap();
    let instance=fixture["instance"].as_u64().unwrap() as u32;
    let registry=RequestRegistry::new();
    let foreign=RequestRegistry::new();
    let scope=registry.for_instance(instance).retained_scope();
    let mut request=Some(crate::CurrentByteRangeRequest { operation:fixture["operation"].as_u64().unwrap(),generation:fixture["generation"].as_u64().unwrap(),revision:[1;32],url:"semio-blob:test".into(),offset:fixture["offset"].as_u64().unwrap(),length:fixture["length"].as_u64().unwrap() as u32 });
    let mut receiver=scope.issue_range(&mut request,Waker::noop().clone()).expect("range admitted");
    assert!(request.is_none());
    let pending_request = registry.pending_ids()[0];
    assert!(registry.current_range_pending_instance(pending_request).is_none());
    let mut premature = Some(Ok(vec![0]));
    assert!(registry.resolve_document_original(pending_request, &mut premature).is_err());
    assert_eq!(premature.as_ref().unwrap().as_ref().unwrap().as_slice(), [0]);
    let effects=registry.drain();
    let [Effect::CurrentByteRange{req,..}]=effects.as_slice() else { panic!("range effect") };
    let req=*req;
    let registration=registry.retained.current_range_registration(req).expect("pending registration");
    assert!(registry.retained.current_range_registration_is_pending(&registration));
    assert!(!foreign.retained.current_range_registration_is_pending(&registration));
    assert!(registry.retained.current_range_registration(RequestId(fixture["unknownRequest"].as_u64().unwrap())).is_none());
    assert_eq!(registry.current_range_pending_instance(req),Some(instance));
    assert!(registry.drain().is_empty());
    let reply:Vec<u8>=serde_json::from_value(fixture["reply"].clone()).unwrap();
    registry.resolve_document_original(req,&mut Some(Ok(reply))).unwrap();
    registry.release_document_original(req);
    assert!(!registry.retained.current_range_registration_is_pending(&registration));
    assert!(registry.retained.current_range_registration(req).is_none());
    let mut duplicate = Some(Ok(vec![0]));
    assert!(registry.resolve_document_original(req, &mut duplicate).is_err());
    assert_eq!(duplicate.as_ref().unwrap().as_ref().unwrap().as_slice(), [0]);
    let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(1),grant,semio_framework_job::logical_now_us,u64::MAX,100000);
    for _ in 0..32 { if receiver.terminal_is_empty(){break} caller.with_source_effect(grant,|effect|receiver.close_step(effect)).ok().unwrap().unwrap(); }
    assert!(receiver.terminal_is_empty());
    caller.retire(grant);
}

#[test]
fn closing_or_cancelling_a_queued_range_prevents_publication() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("current-range-registration.json")).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 4096,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 64,
    };
    for row in fixture["phases"].as_array().unwrap().iter().filter(|row| matches!(row["action"].as_str(), Some("cancel-queued" | "close-queued"))) {
        let instance = fixture["instance"].as_u64().unwrap() as u32;
        let registry = RequestRegistry::new();
        let scope = registry.for_instance(instance).retained_scope();
        let wake = Waker::noop().clone();
        let mut request = Some(crate::CurrentByteRangeRequest {
            operation: 9, generation: 1, revision: [1; 32],
            url: "semio-blob:test".into(), offset: 0, length: 1,
        });
        let mut receiver = scope.issue_range(&mut request, wake.clone()).unwrap();
        let req = registry.pending_ids()[0];
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 100000);
        if row["action"] == "cancel-queued" {
            caller.with_source_effect(grant, |effect| scope.cancel_receiver(&receiver, &wake, effect)).ok().unwrap().unwrap();
        } else {
            registry.retained.begin_close(instance);
        }
        assert_eq!(registry.drain().len() as u64, row["visibleEffects"].as_u64().unwrap(), "{row}");
        assert_eq!(registry.current_range_pending_instance(req).is_some(), row["pending"].as_bool().unwrap(), "{row}");
        let mut donor = Some(Ok(vec![0]));
        assert!(registry.resolve_document_original(req, &mut donor).is_err());
        assert_eq!(donor.as_ref().unwrap().as_ref().unwrap().as_slice(), [0]);
        for _ in 0..32 {
            if receiver.terminal_is_empty() { break; }
            caller.with_source_effect(grant, |effect| receiver.close_step(effect)).ok().unwrap().unwrap();
        }
        assert!(receiver.terminal_is_empty());
        caller.retire(grant);
    }
}

#[test]
fn range_completion_requires_the_exact_requested_length() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("current-range-registration.json")).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 4096,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 64,
    };
    for row in fixture["replyShapes"].as_array().unwrap() {
        let registry = RequestRegistry::new();
        let receiver_scope = registry.for_instance(7).retained_scope();
        let mut request = Some(crate::CurrentByteRangeRequest {
            operation: 9, generation: 1, revision: [1; 32],
            url: "semio-blob:test".into(), offset: 12, length: fixture["length"].as_u64().unwrap() as u32,
        });
        let mut receiver = receiver_scope.issue_range(&mut request, Waker::noop().clone()).unwrap();
        let effects = registry.drain();
        let [Effect::CurrentByteRange { req, .. }] = effects.as_slice() else { panic!("expected range") };
        let req = *req;
        let bytes: Vec<u8> = serde_json::from_value(row["bytes"].clone()).unwrap();
        let mut donor = Some(Ok(bytes.clone()));
        registry.resolve_document_original(req, &mut donor).unwrap();
        registry.release_document_original(req);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 100000);
        let reply = caller.bare_turn(grant, |cx| receiver.take_original(cx)).unwrap().unwrap();
        if let Some(fault) = row["fault"].as_str() {
            assert_eq!(reply.unwrap_err().code.0.as_str(), fault);
            assert!(donor.is_some());
        } else {
            assert_eq!(reply.unwrap(), bytes);
            assert!(donor.is_none());
        }
        for _ in 0..32 {
            if receiver.terminal_is_empty() { break; }
            caller.with_source_effect(grant, |effect| receiver.close_step(effect)).ok().unwrap().unwrap();
        }
        assert!(receiver.terminal_is_empty());
        caller.retire(grant);
    }
}
