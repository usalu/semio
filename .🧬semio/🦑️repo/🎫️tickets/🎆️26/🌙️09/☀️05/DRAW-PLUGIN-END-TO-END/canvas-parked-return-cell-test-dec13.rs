use crate::cell::{CanvasParkedReturnCell,CanvasParkedReturnStep};
use semio_framework_job::{OperationId,Generation,OriginalTurnFailure,RetainedCloneGrant};
use semio_framework_job_park::{OriginalParkExt,OriginalOwnedCallerReturn};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use std::future::Future;
fn grant(copy:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:copy,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
#[test]
fn cancelled_worker_return_is_reserved_received_and_closed(){
 let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<32,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1024};let mut caller=OriginalJobFixtureCaller::admit(OperationId(1030),Generation(9),stock,||Some(0),u64::MAX,1<<30);caller.retain_dispatch().unwrap();caller.bind_source_epoch(19);caller.renew_each_turn(1024,1<<30);caller.birth_returns(grant(1<<20));
 let bytes=CanvasParkedReturnCell::<[u8;1024]>::copy_bytes().unwrap();caller.turn(grant(bytes-1),|cx|{assert!(CanvasParkedReturnCell::<[u8;1024]>::reserve(cx)?.is_none());Ok::<_,OriginalTurnFailure>(())}).unwrap();
 let mut cell=caller.turn(grant(bytes),|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let cell=CanvasParkedReturnCell::<[u8;1024]>::reserve(cx)?.unwrap();assert_eq!(cx.retained_progress().copied_bytes-before.copied_bytes,bytes);assert_eq!(fuel-cx.fuel_remaining(),2);Ok::<_,OriginalTurnFailure>(cell)}).unwrap();
 let mut parked=None;caller.turn(grant(1<<20),|cx|{let parent=cx.original_source_parent()?;assert!(!parent.park_owned_turn(&mut parked,cx)?);assert!(parent.park_owned_turn(&mut parked,cx)?);Ok::<_,OriginalTurnFailure>(())}).unwrap();let turn=parked.take().unwrap();
 cell.cancel(); assert!(cell.is_cancelled()); let mut output=None;assert!(matches!(cell.try_take(&mut output),CanvasParkedReturnStep::Empty));assert!(!cell.terminal_is_empty());
 std::thread::scope(|scope|{let cell=&cell;scope.spawn(move||{let future=turn.execute(async move |_,_|Ok::<_,OriginalTurnFailure>([7u8;1024]));let mut future=std::pin::pin!(future);let waker=std::task::Waker::noop();let mut cx=std::task::Context::from_waker(waker);let returned=match future.as_mut().poll(&mut cx){std::task::Poll::Ready(returned)=>returned,std::task::Poll::Pending=>panic!("fixture suspended")};let mut original=Some(returned);assert!(matches!(cell.try_publish(&mut original),CanvasParkedReturnStep::Moved));assert!(original.is_none());}).join().unwrap();});
 assert!(matches!(cell.try_take(&mut output),CanvasParkedReturnStep::Moved));assert!(cell.terminal_is_empty());let mut returned=output.take().unwrap();let demand=OriginalOwnedCallerReturn::<[u8;1024]>::funded_original_demand().unwrap();let output=caller.turn(grant(demand.copy_bytes),|cx|Ok::<_,OriginalTurnFailure>(returned.take_original_funded_on_caller(cx)?.unwrap().original.unwrap())).unwrap();assert_eq!(output,[7u8;1024]);
 for _ in 0..100 {if returned.terminal_is_empty(){break}caller.turn(grant(1<<20),|cx|{let parent=cx.original_source_parent()?;let _=returned.close_source(parent,cx)?;Ok::<_,OriginalTurnFailure>(())}).unwrap();}assert!(returned.terminal_is_empty());drop(returned);drop(cell);caller.retire_exact();
}
