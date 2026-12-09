use super::*;
use semio_framework_native_storage_journal as journal;
use std::cell::RefCell;

struct Free;

impl Control for Free {
    fn check(&self) -> Result<(), String> { Ok(()) }
    fn remaining_milliseconds(&self) -> Option<u64> { None }
    fn publish(&self, _: &str, _: bool, _: u64) {}
}

#[derive(Default)]
struct Scripted { calls: RefCell<Vec<String>> }

impl Port for Scripted {
    fn with_journal(&self, control: &dyn Control, run: &mut dyn FnMut(&dyn Control) -> Result<(), String>) -> Result<(), String> { self.calls.borrow_mut().push("journal".into()); run(control) }
    fn with_operation(&self, control: &dyn Control, run: &mut dyn FnMut(&dyn Control) -> Result<(), String>) -> Result<(), String> { self.calls.borrow_mut().push("operation".into()); run(control) }
    fn observe(&self, policy: &Policy, _: &dyn Control) -> Result<Option<Backing>, String> { Ok(Some(Backing { identity: "scripted".into(), root: policy.root.clone(), maximum_physical_bytes: policy.capacity_bytes })) }
    fn recheck(&self, _: &Backing, _: &dyn Control) -> Result<(), String> { self.calls.borrow_mut().push("recheck".into()); Ok(()) }
    fn sync_metadata(&self, _: &Backing, directory: &str, _: &dyn Control) -> Result<(), String> { self.calls.borrow_mut().push(format!("sync {directory}")); Ok(()) }
    fn retire(&self, allocation: &Allocation, _: &Backing, _: &dyn Control) -> Result<(), String> { self.calls.borrow_mut().push(format!("retire {}", allocation.id)); Ok(()) }
}

#[test]
fn a_scripted_port_serves_the_whole_contract_without_a_platform() {
    let (port, control) = (Scripted::default(), Free);
    let policy = Policy { root: "/pool/p".into(), lease_directory: "/pool/leases".into(), capacity_bytes: 100, maximum_workspace_bytes: 10, maximum_artifact_bytes: 50 };
    let backing = port.observe(&policy, &control).unwrap().unwrap();
    let mut seen = 0;
    port.with_operation(&control, &mut |_| { seen += 1; Ok(()) }).unwrap();
    port.recheck(&backing, &control).unwrap();
    port.sync_metadata(&backing, "/pool/p/m", &control).unwrap();
    port.measure(&backing, Measure::Reserve, 5, &control).unwrap();
    let allocation = Allocation { funding: None, child: None, id: "a".into(), owner: "o".into(), kind: "artifact-publication".into(), bytes: 5, phase: "retiring".into() };
    port.retire(&allocation, &backing, &control).unwrap();
    assert_eq!((seen, port.calls.borrow().join(",")), (1, "operation,recheck,sync /pool/p/m,retire a".to_owned()));
    let observation = JournalObservation { backing, state: journal::state(), journal_sha256: "0".repeat(64), journal_bytes: 0 };
    assert_eq!(observation.state.sequence, 0);
}

#[test]
fn a_cancelled_control_stops_a_journal_body_before_any_effect() {
    struct Cancelled;
    impl Control for Cancelled {
        fn check(&self) -> Result<(), String> { Err("cancelled".into()) }
        fn remaining_milliseconds(&self) -> Option<u64> { Some(0) }
        fn publish(&self, _: &str, _: bool, _: u64) {}
    }
    let port = Scripted::default();
    let result = port.with_journal(&Cancelled, &mut |control| { control.check()?; panic!("no effect after cancellation") });
    assert_eq!(result.unwrap_err(), "cancelled");
}
