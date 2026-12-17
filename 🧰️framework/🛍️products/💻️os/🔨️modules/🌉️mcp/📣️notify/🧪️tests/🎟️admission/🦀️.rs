//! 🎟️ Request admission ownership and teardown regressions.

use std::sync::Arc;
use crate::job_registry::job_registry;
use crate::notify::{enter_progress_scope, job_progress_changed, notification_slot, NotificationSink, ProgressBinding, RecordingSink};

#[test]
fn request_admission_corpus_is_scoped_and_reusable() {
    use crate::notify::{RequestAdmission, RequestAdmissions};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🎟️admission.json")).unwrap();
    let owners = [("a", RequestAdmissions::default()), ("b", RequestAdmissions::default())];
    let mut leases = std::collections::BTreeMap::<String, RequestAdmission>::new();
    for step in corpus["steps"].as_array().unwrap() {
        let owner = || &owners.iter().find(|(name, _)| *name == step["owner"].as_str().unwrap()).unwrap().1;
        let lease = || step["lease"].as_str().unwrap();
        let actual = match step["op"].as_str().unwrap() {
            "admit" => {
                let admitted = owner().admit(&step["id"]);
                let result = admitted.is_some();
                if let Some(admitted) = admitted { leases.insert(lease().to_owned(), admitted); }
                Some(result)
            }
            "cancel" => Some(owner().cancel(&step["id"])),
            "cancelled" => Some(leases[lease()].cancelled()),
            "drop" => { leases.remove(lease()); None }
            "close" => { owner().close(); None }
            _ => panic!("unknown admission corpus operation"),
        };
        if let Some(actual) = actual { assert_eq!(actual, step["result"].as_bool().unwrap(), "{step}"); }
    }
}

#[test]
fn admitted_jobs_with_equal_ids_are_owned_by_their_connection() {
    use crate::notify::{enter_admitted_request_scope, RequestAdmissions};
    let id = serde_json::json!("shared");
    let first = RequestAdmissions::default();
    let second = RequestAdmissions::default();
    let outer = enter_admitted_request_scope(first.admit(&id).unwrap());
    let first_job = job_registry().begin("first-owner");
    let inner = enter_admitted_request_scope(second.admit(&id).unwrap());
    let second_job = job_registry().begin("second-owner");
    assert!(first.cancel(&id));
    assert!(job_registry().is_cancel_requested(&first_job));
    assert!(!job_registry().is_cancel_requested(&second_job));
    drop(inner);
    assert!(!second.cancel(&id));
    drop(outer);
    assert!(!first.cancel(&id));
    let reused = first.admit(&id).unwrap();
    assert!(!reused.cancelled());
    job_registry().mark_cancelled(&first_job);
    job_registry().mark_cancelled(&second_job);
}

#[test]
fn closing_an_owner_cancels_jobs_and_retires_their_progress() {
    use crate::notify::{enter_admitted_request_scope, RequestAdmissions};
    let owner = RequestAdmissions::default();
    let admission = owner.admit(&serde_json::json!(9001)).unwrap();
    let _request = enter_admitted_request_scope(admission);
    let sink = Arc::new(RecordingSink::new());
    let slot = notification_slot();
    slot.set(sink as Arc<dyn NotificationSink>).ok().unwrap();
    let _progress = enter_progress_scope(Some(ProgressBinding::new(serde_json::json!("teardown"), slot)));
    let job = job_registry().begin("owner-teardown");
    assert!(!crate::notify::active_request_cancel_requested());
    owner.close();
    assert!(crate::notify::active_request_cancel_requested());
    assert!(!crate::notify::publish_call_progress(0.5, "closed"));
    assert!(job_registry().is_cancel_requested(&job));
    assert!(!job_progress_changed(&job, 0.5, None));
    let late = job_registry().begin("closed-owner");
    assert!(job_registry().is_cancel_requested(&late));
    assert!(!job_progress_changed(&late, 0.5, None));
    job_registry().mark_cancelled(&job);
    job_registry().mark_cancelled(&late);
}

#[test]
fn request_cancellation_watch_wakes_only_its_exact_generation() {
    use crate::notify::{active_request_cancellation_watch, enter_admitted_request_scope, RequestAdmissions};
    use std::{future::Future, pin::Pin, sync::atomic::{AtomicUsize, Ordering}, task::{Context, Poll, Wake, Waker}};
    struct Count(AtomicUsize);
    impl Wake for Count { fn wake(self: Arc<Self>) { self.0.fetch_add(1, Ordering::SeqCst); } fn wake_by_ref(self: &Arc<Self>) { self.0.fetch_add(1, Ordering::SeqCst); } }
    let law: serde_json::Value = serde_json::from_str(include_str!("../🎟️watch.json")).unwrap();
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let waker = Waker::from(count.clone()); let mut cx = Context::from_waker(&waker);
    let id = serde_json::json!("same"); let a = RequestAdmissions::default(); let b = RequestAdmissions::default();
    let scope = enter_admitted_request_scope(a.admit(&id).unwrap());
    let mut watch = Box::pin(active_request_cancellation_watch().unwrap());
    assert!(matches!(Pin::as_mut(&mut watch).poll(&mut cx), Poll::Pending));
    let other = b.admit(&id).unwrap(); assert!(b.cancel(&id));
    assert_eq!(count.0.load(Ordering::SeqCst)==0, law["equalIdsIsolated"].as_bool().unwrap()); drop(other);
    assert!(a.cancel(&id));
    assert_eq!(count.0.load(Ordering::SeqCst)>0, law["cancelWakes"].as_bool().unwrap());
    assert!(matches!(Pin::as_mut(&mut watch).poll(&mut cx), Poll::Ready(()))); drop(scope);
    let scope = enter_admitted_request_scope(a.admit(&id).unwrap());
    let mut reused = Box::pin(active_request_cancellation_watch().unwrap());
    assert_eq!(matches!(Pin::as_mut(&mut reused).poll(&mut cx), Poll::Pending),law["reuseStartsPending"].as_bool().unwrap());
    let before = count.0.load(Ordering::SeqCst); drop(scope);
    assert_eq!(count.0.load(Ordering::SeqCst)>before,law["retirementWakes"].as_bool().unwrap());
    assert!(matches!(Pin::as_mut(&mut reused).poll(&mut cx), Poll::Ready(())));
    let scope = enter_admitted_request_scope(a.admit(&id).unwrap());
    let mut closing = Box::pin(active_request_cancellation_watch().unwrap());
    assert!(matches!(Pin::as_mut(&mut closing).poll(&mut cx), Poll::Pending));
    let before = count.0.load(Ordering::SeqCst); a.close();
    assert_eq!(count.0.load(Ordering::SeqCst)>before,law["ownerCloseWakes"].as_bool().unwrap());
    assert!(matches!(Pin::as_mut(&mut closing).poll(&mut cx), Poll::Ready(()))); drop(scope);
}


#[test]
fn request_activity_survives_close_until_the_actual_lease_retires() {
    use crate::notify::RequestAdmissions;
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🎟️request-activity.json")).unwrap();
    let owner = RequestAdmissions::default();
    let id = serde_json::json!("reused");
    let mut lease = None;
    for row in rows.as_array().unwrap() {
        match row["op"].as_str().unwrap() {
            "initial" => {},
            "admit" => lease = owner.admit(&id),
            "duplicate" | "closed-admit" => assert!(owner.admit(&id).is_none()),
            "cancel" => assert!(owner.cancel(&id)),
            "close" => owner.close(),
            "drop" => drop(lease.take()),
            op => panic!("unknown operation: {op}"),
        }
        let observed = owner.request_activity().expect("valid activity witness");
        assert_eq!(observed.active, row["active"].as_u64().unwrap());
        assert_eq!(observed.epoch, row["epoch"].as_u64().unwrap());
        assert_eq!(observed.closed, row["closed"].as_bool().unwrap());
    }
}


#[test]
fn request_activity_epoch_distinguishes_id_reuse_and_owners() {
    use crate::notify::RequestAdmissions;
    let a = RequestAdmissions::default();
    let b = RequestAdmissions::default();
    let id = serde_json::json!(17);
    let first = a.admit(&id).unwrap();
    let live = a.request_activity().unwrap();
    assert_eq!(b.request_activity().unwrap().active, 0);
    drop(first);
    let retired = a.request_activity().unwrap();
    let second = a.admit(&id).unwrap();
    let reused = a.request_activity().unwrap();
    assert_eq!((live.active, retired.active, reused.active), (1, 0, 1));
    assert!(live.epoch < retired.epoch && retired.epoch < reused.epoch);
    drop(second);
    assert_eq!(a.request_activity().unwrap().active, 0);
}
