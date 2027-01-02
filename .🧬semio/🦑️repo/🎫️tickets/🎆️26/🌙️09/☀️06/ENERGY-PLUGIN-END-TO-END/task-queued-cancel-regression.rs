use std::{cell::Cell, rc::Rc};
use semio_framework::kernel::{Effect, RequestId};
use semio_plugin_actor_host::requests::RequestRegistry;

#[test]
fn dropped_unsent_request_does_not_dispatch_or_cancel_other_owners() {
    let registry = RequestRegistry::new();
    let owner = registry.for_instance(7);
    let sibling = registry.for_instance(7);
    let other_instance = registry.for_instance(9);
    let first = owner.request(|req| Effect::CancelJob { job: req.0 });
    let second = sibling.request(|req| Effect::CancelJob { job: req.0 });
    let third = other_instance.request(|req| Effect::CancelJob { job: req.0 });
    let ids = registry.pending_ids();
    assert_eq!(ids.len(), 3);
    owner.emit(Effect::Notify { message: "independent".into() });
    drop(first);
    assert_eq!(registry.pending_ids(), ids[1..]);
    let effects = registry.drain();
    assert_eq!(effects.len(), 3);
    assert!(matches!(effects[0], Effect::CancelJob { job } if job == ids[1].0));
    assert!(matches!(effects[1], Effect::CancelJob { job } if job == ids[2].0));
    assert!(matches!(&effects[2], Effect::Notify { message } if message == "independent"));
    drop((second, third));
}

#[test]
fn cancellation_after_dispatch_ignores_late_reply_without_affecting_sibling() {
    let registry = RequestRegistry::new();
    let observed = Rc::new(Cell::new(0));
    let slot = observed.clone();
    let sent = registry.for_instance(7).request(|req| { slot.set(req.0); Effect::CancelJob { job: req.0 } });
    assert!(matches!(registry.drain().as_slice(), [Effect::CancelJob { job }] if *job == observed.get()));
    drop(sent);
    registry.resolve(RequestId(observed.get()), Ok(vec![1, 2, 3]));
    let sibling = registry.for_instance(7).request(|req| Effect::CancelJob { job: req.0 });
    let ids = registry.pending_ids();
    assert_eq!(ids.len(), 1);
    assert_ne!(ids[0].0, observed.get());
    assert!(matches!(registry.drain().as_slice(), [Effect::CancelJob { job }] if *job == ids[0].0));
    drop(sibling);
}
