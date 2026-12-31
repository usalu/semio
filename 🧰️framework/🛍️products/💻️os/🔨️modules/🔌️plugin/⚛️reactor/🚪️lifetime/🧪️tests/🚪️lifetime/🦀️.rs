//#region 🧪️GuestLifecycleOwnership
use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceOpenRequest};
use crate::instance_lifetime::{ClosePeers, GuestLifecycleCell, GuestLifecycleSerial, GuestLifetimeOwner, GuestTerminalRelease, NativeCloseKey, terminal_owner};

struct NoPeers;
impl ClosePeers for NoPeers {
    fn preflight_patches(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn reserve_patches(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn activate_patches(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn patches_complete(&self, _key: NativeCloseKey) -> Result<bool, semio_framework::Fault> { Ok(true) }
    fn release_patches(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn preflight_cold_pair(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn reserve_cold_pair(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn activate_cold_pair(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
    fn cold_pair_complete(&self, _key: NativeCloseKey) -> Result<bool, semio_framework::Fault> { Ok(true) }
    fn release_cold_pair(&self, _key: NativeCloseKey) -> Result<(), semio_framework::Fault> { Ok(()) }
}

#[doc(hidden)]
pub struct Owner {
    pub remaining: usize,
}
impl terminal_owner::Sealed for Owner {}
impl GuestLifetimeOwner for Owner {
    fn terminal_is_empty<P: ClosePeers + ?Sized>(&self, _peers: &P) -> Result<bool, semio_framework::Fault> {
        Ok(self.remaining == 0)
    }
    fn release_terminal<P: ClosePeers + ?Sized>(owner: &mut Option<Self>, maximum_items: usize, _maximum_bytes: usize, _peers: &P) -> Result<GuestTerminalRelease, semio_framework::Fault> {
        if maximum_items == 0 {
            return Ok(GuestTerminalRelease::Pending);
        }
        if owner.as_ref().is_some_and(|owner| owner.remaining != 0) {
            return Err(crate::life_reactor_close::reactor_close_fault("live test owner"));
        }
        drop(owner.take());
        Ok(GuestTerminalRelease::Released)
    }
}

#[doc(hidden)]
pub fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[doc(hidden)]
pub fn open() -> ActorInstanceOpenRequest {
    let fixture = fixture();
    <ActorInstanceOpenRequest as semio_framework_value::FromValue>::from_value(semio_framework_value::DslValue::from(&fixture["open"])).unwrap()
}

#[doc(hidden)]
pub fn captured() -> GuestLifecycleCell<Owner> {
    let fixture = fixture();
    let generation = fixture["capturedGuestLifetime"].as_str().unwrap().parse().unwrap();
    let mut cell = GuestLifecycleCell::admit(open(), generation).unwrap();
    cell.install_owner(Owner { remaining: fixture["nativeParticipants"].as_array().unwrap().len() }).unwrap_or_else(|_| panic!("unoccupied structural slot"));
    cell
}

#[doc(hidden)]
pub fn ack(cell: &mut GuestLifecycleCell<Owner>) {
    let receipt = cell.retained_receipt().unwrap();
    cell.stage_ack(ActorInstanceLifecycleAck { receipt }).unwrap();
    cell.release_owner_step(1, 4096, &NoPeers).unwrap();
    cell.finish_turn(Some(1), true).unwrap();
}

#[test]
fn guest_instance_lifecycle_terminal_release_work_is_measured_and_never_repeated_after_late_clock() {
    struct DropOwner {
        clock: std::rc::Rc<std::cell::Cell<u64>>,
        drops: std::rc::Rc<std::cell::Cell<usize>>,
        work_us: u64,
    }
    impl terminal_owner::Sealed for DropOwner {}
    impl GuestLifetimeOwner for DropOwner {
        fn terminal_is_empty<P: ClosePeers + ?Sized>(&self, _peers: &P) -> Result<bool, semio_framework::Fault> {
            Ok(true)
        }
        fn release_terminal<P: ClosePeers + ?Sized>(owner: &mut Option<Self>, maximum_items: usize, _maximum_bytes: usize, _peers: &P) -> Result<GuestTerminalRelease, semio_framework::Fault> {
            if maximum_items == 0 {
                return Ok(GuestTerminalRelease::Pending);
            }
            drop(owner.take());
            Ok(GuestTerminalRelease::Released)
        }
    }
    impl Drop for DropOwner {
        fn drop(&mut self) {
            self.clock.set(self.clock.get() + self.work_us);
            self.drops.set(self.drops.get() + 1);
        }
    }
    let fixture = fixture();
    let law = &fixture["terminalRelease"];
    let started = law["startedUs"].as_u64().unwrap();
    let clock = std::rc::Rc::new(std::cell::Cell::new(started));
    let drops = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut cell = GuestLifecycleCell::admit(open(), 13).unwrap();
    cell.install_owner(DropOwner { clock: clock.clone(), drops: drops.clone(), work_us: law["destructorWorkUs"].as_u64().unwrap() }).unwrap_or_else(|_| panic!("fresh owner"));
    let captured = cell.retained_receipt().unwrap();
    cell.stage_ack(ActorInstanceLifecycleAck { receipt: captured }).unwrap();
    cell.finish_turn(Some(clock.get() - started), true).unwrap();
    cell.record_close_admission(ActorInstanceCloseRequest { lifetime: cell.lifetime(), request_sequence: 9 }, 51).unwrap();
    cell.stage_ack(ActorInstanceLifecycleAck { receipt: cell.retained_receipt().unwrap() }).unwrap();
    cell.finish_turn(Some(clock.get() - started), true).unwrap();
    cell.prepare_retired(&NoPeers).unwrap();
    let receipt = cell.retained_receipt().unwrap();
    cell.stage_ack(ActorInstanceLifecycleAck { receipt }).unwrap();
    cell.release_owner_step(0, 4096, &NoPeers).unwrap();
    assert_eq!(drops.get(), 0);
    cell.release_owner_step(1, 4096, &NoPeers).unwrap();
    assert_eq!(drops.get(), 1);
    assert_eq!(cell.finish_turn(Some(clock.get() - started), true).is_ok(), law["firstAckAccepted"].as_bool().unwrap());
    assert_eq!(cell.retained_receipt(), Some(receipt));
    assert!(!cell.is_released());
    assert!(cell.owner().is_none());
    cell.release_owner_step(1, 4096, &NoPeers).unwrap();
    cell.finish_turn(Some(0), true).unwrap();
    assert!(cell.is_released());
    assert_eq!(drops.get(), law["destructionsAfterRetry"].as_u64().unwrap() as usize);
}

#[doc(hidden)]
pub fn close(cell: &mut GuestLifecycleCell<Owner>) {
    ack(cell);
    let fixture = fixture();
    let request = ActorInstanceCloseRequest { lifetime: cell.lifetime(), request_sequence: fixture["closeRequestSequence"].as_u64().unwrap() };
    cell.validate_close(request).unwrap();
    cell.record_close_admission(request, fixture["closeGeneration"].as_str().unwrap().parse().unwrap()).unwrap();
    ack(cell);
}

#[test]
fn guest_instance_lifecycle_ack_fault_keeps_exact_receipt_and_owner() {
    for (executing_us, succeeded) in [(None, true), (Some(semio_framework_trace::GUEST_LIFECYCLE_TURN_CEILING_US), true), (Some(semio_framework_trace::GUEST_LIFECYCLE_TURN_CEILING_US + 1), true), (Some(11), false)] {
        let mut cell = captured();
        let receipt = cell.retained_receipt().unwrap();
        cell.stage_ack(ActorInstanceLifecycleAck { receipt }).unwrap();
        assert!(cell.finish_turn(executing_us, succeeded).is_err());
        assert_eq!(cell.retained_receipt(), Some(receipt));
        assert!(cell.owner().is_some());
        assert!(!cell.is_live());
        cell.finish_turn(Some(1), true).unwrap();
        assert!(cell.is_live());
        let request = ActorInstanceCloseRequest { lifetime: cell.lifetime(), request_sequence: 9 };
        cell.record_close_admission(request, 51).unwrap();
        ack(&mut cell);
        cell.owner_mut().unwrap().remaining = 0;
        assert!(cell.prepare_retired(&NoPeers).unwrap());
        ack(&mut cell);
        assert!(cell.is_released());
    }
}

/// 🔁️ LAW: a lifetime that has already minted its `Retired` receipt WAITS out a retracted terminal
/// witness instead of faulting. The release ladder re-reads `terminal_is_empty` on every rung, and
/// the native owner's witness sits on top of two `try_lock`s that answer "not empty" whenever
/// another thread holds them — so a single contended read mid-release used to turn the close into
/// `plugin.reactor-close-authority`, which the host surfaces as a trapped actor, a rolled-back
/// hot-swap and a permanently revoked activation (ticket 26/09/02 wave B17; reproduced in the
/// browser on :6013, `🗑️generated/probe-2026-09-11T13-14-30.md`). A retraction is a wait; only a
/// structurally impossible release is a fault.
#[test]
fn a_retired_lifetime_waits_out_a_retracted_terminal_witness_instead_of_faulting() {
    struct Contended {
        empty: std::rc::Rc<std::cell::Cell<bool>>,
    }
    impl terminal_owner::Sealed for Contended {}
    impl GuestLifetimeOwner for Contended {
        fn terminal_is_empty<P: ClosePeers + ?Sized>(&self, _peers: &P) -> Result<bool, semio_framework::Fault> {
            Ok(self.empty.get())
        }
        fn release_terminal<P: ClosePeers + ?Sized>(owner: &mut Option<Self>, maximum_items: usize, _maximum_bytes: usize, _peers: &P) -> Result<GuestTerminalRelease, semio_framework::Fault> {
            if maximum_items == 0 {
                return Ok(GuestTerminalRelease::Pending);
            }
            drop(owner.take());
            Ok(GuestTerminalRelease::Released)
        }
    }
    let fixture = fixture();
    let empty = std::rc::Rc::new(std::cell::Cell::new(true));
    let mut cell = GuestLifecycleCell::admit(open(), fixture["capturedGuestLifetime"].as_str().unwrap().parse().unwrap()).unwrap();
    cell.install_owner(Contended { empty: empty.clone() }).unwrap_or_else(|_| panic!("fresh exact owner"));
    for _ in 0..2 {
        let receipt = cell.retained_receipt().unwrap();
        cell.stage_ack(ActorInstanceLifecycleAck { receipt }).unwrap();
        cell.finish_turn(Some(1), true).unwrap();
        if cell.is_live() {
            let request = ActorInstanceCloseRequest { lifetime: cell.lifetime(), request_sequence: fixture["closeRequestSequence"].as_u64().unwrap() };
            cell.record_close_admission(request, fixture["closeGeneration"].as_str().unwrap().parse().unwrap()).unwrap();
        }
    }
    assert!(cell.prepare_retired(&NoPeers).unwrap(), "an empty witness mints the terminal receipt");
    let retired = cell.retained_receipt().unwrap();
    cell.stage_ack(ActorInstanceLifecycleAck { receipt: retired }).unwrap();
    empty.set(false);
    cell.release_owner_step(1, 4096, &NoPeers).expect("a retracted witness is a wait, never a fault");
    assert!(cell.owner().is_some(), "the wait must retain the structural owner");
    assert_eq!(cell.finish_turn(Some(1), true).unwrap(), Some(retired), "the terminal receipt survives the wait");
    assert!(cell.prepare_retired(&NoPeers).unwrap(), "a minted terminal receipt is never un-retired");
    empty.set(true);
    cell.release_owner_step(1, 4096, &NoPeers).unwrap();
    assert!(cell.owner().is_none());
    cell.finish_turn(Some(1), true).unwrap();
    assert!(cell.is_released());
}

#[test]
fn guest_instance_lifecycle_partial_close_unwind_never_drops_structural_owner() {
    let mut cell = captured();
    close(&mut cell);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        cell.owner_mut().unwrap().remaining -= 1;
        panic!("injected descendant failure");
    }));
    assert!(result.is_err());
    assert_eq!(cell.owner().unwrap().remaining, 10);
    assert!(!cell.prepare_retired(&NoPeers).unwrap());
    while cell.owner().unwrap().remaining != 0 {
        cell.owner_mut().unwrap().remaining -= 1;
        assert_eq!(cell.prepare_retired(&NoPeers).unwrap(), cell.owner().unwrap().remaining == 0);
    }
    let retired = cell.retained_receipt().unwrap();
    let ActorInstanceLifecycleReceipt::Retired { lifetime, request_sequence, close_generation } = retired else { panic!("exact terminal receipt") };
    assert!(cell.stage_ack(ActorInstanceLifecycleAck { receipt: ActorInstanceLifecycleReceipt::Retired { lifetime, request_sequence: request_sequence + 1, close_generation } }).is_err());
    assert_eq!(cell.retained_receipt(), Some(retired));
    ack(&mut cell);
    assert!(cell.is_released());
    assert!(cell.owner().is_none());
    cell.stage_ack(ActorInstanceLifecycleAck { receipt: retired }).unwrap();
    assert_eq!(cell.finish_turn(Some(1), true).unwrap(), None);
}

#[test]
fn guest_instance_lifecycle_same_activation_reopen_rejects_old_authority() {
    let mut old = captured();
    let old_lifetime = old.lifetime();
    close(&mut old);
    old.owner_mut().unwrap().remaining = 0;
    old.prepare_retired(&NoPeers).unwrap();
    let old_receipt = old.retained_receipt().unwrap();
    ack(&mut old);
    let mut new = GuestLifecycleCell::admit(ActorInstanceOpenRequest { request_sequence: 10, ..open() }, 14).unwrap();
    new.install_owner(Owner { remaining: 0 }).unwrap_or_else(|_| panic!("fresh exact owner"));
    assert!(new.stage_ack(ActorInstanceLifecycleAck { receipt: old_receipt }).is_err());
    assert!(new.validate_close(ActorInstanceCloseRequest { lifetime: old_lifetime, request_sequence: 11 }).is_err());
    assert!(new.owner().is_some());
    ack(&mut new);
    new.record_close_admission(ActorInstanceCloseRequest { lifetime: new.lifetime(), request_sequence: 11 }, 52).unwrap();
    ack(&mut new);
    new.prepare_retired(&NoPeers).unwrap();
    ack(&mut new);
    assert!(new.is_released());
    assert!(GuestLifecycleCell::<Owner>::admit(open(), 0).is_err());
    assert!(GuestLifecycleSerial::new(u64::MAX).next().is_err());
}
//#endregion 🧪️GuestLifecycleOwnership

#[test]
fn picker_page_origin_is_independent_of_actor_lifetime() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🏃️runtime/🧰️ops/🎞️raw-media/picker-custody.json")).unwrap();
    let page = fixture["pageGeneration"].as_u64().unwrap();
    let actor = fixture["activation"].as_u64().unwrap();
    let sequence = fixture["sequence"].as_u64().unwrap();
    let origin = semio_framework::kernel::MountedUiActionOrigin { activation_generation: page, action_sequence: sequence };
    assert_ne!(page, actor);
    assert!(super::valid_picker_origin(Some(origin)));
    assert!(!super::valid_picker_origin(Some(semio_framework::kernel::MountedUiActionOrigin { activation_generation: 0, ..origin })));
    assert!(!super::valid_picker_origin(Some(semio_framework::kernel::MountedUiActionOrigin { action_sequence: 0, ..origin })));
    assert!(super::valid_picker_origin(None));
}
