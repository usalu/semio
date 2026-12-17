use semio_ui_prepared::{PreparedRasterReservation,PreparedRasterReserveStep,PreparedRasterClaimStep,PreparedRasterFinalize,PreparedRasterFinalizeStep};
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_value::RetainedCloneGrant;
use std::sync::mpsc;
use std::time::Duration;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:32}}
fn locked() -> (mpsc::Sender<()>,std::thread::JoinHandle<()>) { let (ready_tx,ready_rx)=mpsc::channel();let (release_tx,release_rx)=mpsc::channel();let worker=std::thread::spawn(move||semio_ui_prepared::test_with_ledger_lock(||{ready_tx.send(()).unwrap();release_rx.recv_timeout(Duration::from_secs(5)).unwrap();}));ready_rx.recv_timeout(Duration::from_secs(2)).unwrap();(release_tx,worker) }
#[test]
fn contention_returns_exact_key_reservation_and_producer() {
 let key=String::from("canvas:try-ledger");let ptr=key.as_ptr();let cap=key.capacity();let (release,worker)=locked();let key=match PreparedRasterReservation::try_reserve_source_step(key,128){PreparedRasterReserveStep::Pending(key)=>key,_=>panic!("reserve did not yield")};assert_eq!(key.as_ptr(),ptr);assert_eq!(key.capacity(),cap);release.send(()).unwrap();worker.join().unwrap();
 let reservation=match PreparedRasterReservation::try_reserve_source_step(key,128){PreparedRasterReserveStep::Ready(r)=>r,_=>panic!("reserve failed")};
 let (release,worker)=locked();let reservation=match reservation.try_claim_step(1,1){PreparedRasterClaimStep::Pending(r)=>r,_=>panic!("claim did not yield")};release.send(()).unwrap();worker.join().unwrap();
 let reservation=match reservation.try_claim_step(1,1){PreparedRasterClaimStep::Ready(r)=>r,_=>panic!("claim failed")};let mut finalizer=PreparedRasterFinalize::new(reservation,vec![1,2,3,4],Vec::new(),1,1);let identity=finalizer.identity().unwrap();
 for _ in 0..100 {let mut marker=None;match crate::effect::with_effect(grant(),1000,&mut marker,|e|finalizer.step(e)){PreparedRasterFinalizeStep::Ready(_)=>break,PreparedRasterFinalizeStep::Pending(_)=>{},PreparedRasterFinalizeStep::Fault(f,_)=>panic!("finalizer {f}")}}
 let (mut producer,_)=finalizer.take_result(identity,grant()).unwrap();assert_eq!(producer.source_generation(),identity);producer.begin_close();let (release,worker)=locked();let mut blocked=false;
 for _ in 0..10000 {let q=producer.next_close_demands(1<<20).unwrap();match producer.close_step(q).unwrap(){InteractiveJobCloseStep::Blocked=>{blocked=true;break},_=>{}}}assert!(blocked);assert!(!producer.terminal_is_empty());release.send(()).unwrap();worker.join().unwrap();
 for _ in 0..10000 {if producer.terminal_is_empty(){break}let q=producer.next_close_demands(1<<20).unwrap();producer.close_step(q).unwrap();}assert!(producer.terminal_is_empty());
}
