//! 🤝️ The subscription of a tool run to its actor.

use super::*;

#[test]
fn retry_rejects_another_port_with_the_same_numeric_identity() {
    let run = ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 7, run: 2 }, [19; 32]);
    let worker = SharedWorkIdentity { app_instance_id: 7, base_revision: [19; 32], generation: 3, worker_id: 9 };
    let port = ToolRunJobPort::default();
    let other = ToolRunJobPort::default();
    let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 16 };
    let one = RetainedCloneGrant { maximum_items: 1, ..grant };
    let mut slot = SharedWorkActorSlot::default();
    assert!(slot.admit(run, worker, &port, one).unwrap().unwrap().fits(one));
    assert!(slot.admit(run, worker, &port, RetainedCloneGrant::default()).unwrap().is_some());
    assert!(slot.admit(run, worker, &other, RetainedCloneGrant::default()).is_err());
    assert!(slot.detach(one).unwrap().is_some());
    assert!(!slot.is_detached());
    assert!(slot.detach(one).unwrap().is_some());
    assert!(slot.is_detached());
    assert!(slot.retire_binding(grant).unwrap().is_some());
    assert!(slot.take_owned_port(RetainedCloneGrant::default()).unwrap().is_none());
    let (owned, progress) = slot.take_owned_port(grant).unwrap().unwrap();
    assert!(progress.fits(grant));
    assert!(Arc::ptr_eq(&owned.inner, &port.inner));
    assert!(slot.terminal_is_empty());
    drop(owned);
}
