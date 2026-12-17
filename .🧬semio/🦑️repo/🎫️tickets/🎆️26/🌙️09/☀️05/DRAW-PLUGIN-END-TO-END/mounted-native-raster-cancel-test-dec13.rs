#[inline(never)]
fn close_unparked(child:&mut FrameCanvasRasterConversion,input:&mut semio_ui_prepared::PreparedRenderInput,caller:&mut OriginalJobFixtureCaller){child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){break}caller.turn(grant(),|cx|{let (step,work)=cx.with_original_source_effect(grant(),|_,e|child.close_step(e))?.unwrap();cx.consume_fuel(work as u64);match step{FrameCanvasRasterStep::Pending(progress)=>cx.consume_retained(progress)?,FrameCanvasRasterStep::Complete=>{},_=>panic!("frame close refused")};Ok::<_,OriginalTurnFailure>(())}).unwrap();}assert!(child.terminal_is_empty());for _ in 0..100000 {if input.terminal_is_empty(){break}caller.turn(grant(),|cx|{let (result,work)=cx.with_original_source_effect(grant(),|_,effect|input.close_step(effect))?.unwrap();let step=result.expect("prepared close");cx.consume_retained(step.progress())?;cx.consume_fuel(work as u64);Ok::<_,OriginalTurnFailure>(())}).unwrap();}assert!(input.terminal_is_empty());}
use super::*;
use conversion::{FrameCanvasRasterConversion,FrameCanvasRasterStep,FrameCanvasPreallocatedStep};
use semio_framework_job::{OperationId,Generation,OriginalTurnFailure};
use semio_framework_job_park::OriginalParkExt;
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::RetainedCloneGrant;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn cancel_at(target:u8, shutdown:bool, real_token:bool){
 let mut requests=CanvasRasterRequests::new(1,1024);requests.collect("surface","layer","data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==").unwrap();let mut child=FrameCanvasRasterConversion::new(requests,42);let mut input=semio_ui_prepared::PreparedRenderInput::try_new(1,42,semio_ui_draw_contract::DrawList::default(),None,0.0).ok().expect("prepared input admitted");
 let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<32,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1024};let mut caller=OriginalJobFixtureCaller::admit(OperationId(1060),Generation(9),stock,||Some(0),u64::MAX,1<<30);caller.retain_dispatch().unwrap();caller.bind_source_epoch(19);caller.renew_each_turn(1024,1<<30);caller.birth_returns(grant());
 let old=loop {let request=caller.turn(grant(),|cx|{let (step,work)=cx.with_original_source_effect(grant(),|_,e|child.step_preallocated(&mut input,e))?.unwrap();cx.consume_fuel(work as u64);match step{FrameCanvasPreallocatedStep::NeedSourceStorage(request,_)=>Ok::<_,OriginalTurnFailure>(Some(request)),FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Pending(progress))=>{cx.consume_retained(progress)?;Ok(None)},_=>panic!("frame source step refused")}}).unwrap();if let Some(request)=request{break request}};
 if target==255 {close_unparked(&mut child,&mut input,&mut caller);caller.retire_exact();return}
 let mut parked=None;caller.turn(grant(),|cx|{let parent=cx.original_source_parent()?;assert!(!parent.park_owned_turn(&mut parked,cx)?);if target!=254{assert!(parent.park_owned_turn(&mut parked,cx)?);}Ok::<_,OriginalTurnFailure>(())}).unwrap();if target==254 {let mut parked=parked.take().unwrap();assert!(!parked.admission_is_ready());for _ in 0..100000{if parked.admission_is_empty(){break}caller.turn(grant(),|cx|{let parent=cx.original_source_parent()?;let _=parked.close_admission_step(parent,cx)?;Ok::<_,OriginalTurnFailure>(())}).unwrap()}assert!(parked.admission_is_empty());drop(parked);}
 if target==254 {close_unparked(&mut child,&mut input,&mut caller);caller.retire_exact();return}
let turn=parked.take().unwrap();
 let mut frame=Some(crate::native::CanvasSourceWorker{child,input,storage:None});let mut turn=Some(turn);let mut lease=Some(771u64);let mut drive=None;let quote=crate::mounted_drive::MountedNativeRasterDrive::<u64>::admission_copy_bytes().unwrap();caller.turn(RetainedCloneGrant{maximum_copy_bytes:quote-1,..grant()},|cx|{assert!(!crate::mounted_drive::MountedNativeRasterDrive::try_new(&mut lease,&mut turn,&mut frame,&mut drive,cx)?);assert!(lease.is_some()&&turn.is_some()&&frame.is_some());Ok::<_,OriginalTurnFailure>(())}).unwrap();caller.turn(grant(),|cx|{assert!(crate::mounted_drive::MountedNativeRasterDrive::try_new(&mut lease,&mut turn,&mut frame,&mut drive,cx)?);Ok::<_,OriginalTurnFailure>(())}).unwrap();let mut drive=drive.unwrap();let pool=semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1));caller.turn(RetainedCloneGrant{maximum_copy_bytes:0,..grant()},|cx|{assert!(matches!(drive.step(&pool,cx)?,crate::mounted_drive::MountedNativeDriveStep::Pending));Ok::<_,OriginalTurnFailure>(())}).unwrap();let deadline=std::time::Instant::now()+std::time::Duration::from_secs(5);let mut cancelled=false;let mut denied_birth=false;let mut denied_publish=false;
 loop{if target==99&&drive.test_phase()==1&&!denied_birth{caller.turn(RetainedCloneGrant{maximum_capacity_bytes:0,..grant()},|cx|{assert!(matches!(drive.step(&pool,cx)?,crate::mounted_drive::MountedNativeDriveStep::Pending));Ok::<_,OriginalTurnFailure>(())}).unwrap();assert_eq!(drive.test_phase(),1);denied_birth=true}if target==99&&drive.test_phase()==17&&!denied_publish{caller.turn(RetainedCloneGrant{maximum_copy_bytes:0,..grant()},|cx|{assert!(matches!(drive.step(&pool,cx)?,crate::mounted_drive::MountedNativeDriveStep::Pending));Ok::<_,OriginalTurnFailure>(())}).unwrap();assert_eq!(drive.test_phase(),17);denied_publish=true}if real_token{eprintln!("PHASE {}",drive.test_phase())}if !cancelled && drive.test_phase()==if target==99{8}else{target}{drive.cancel();if real_token{eprintln!("BEFORE TOKEN");caller.cancel().cancel_now();eprintln!("AFTER TOKEN")}if shutdown{pool.shutdown().unwrap()}cancelled=true}if drive.caller_may_borrow(){let g=if cancelled&&(target==0||target==1||target==17){RetainedCloneGrant{maximum_capacity_bytes:0,..grant()}}else{grant()};let step=caller.turn(g,|cx|drive.step(&pool,cx)).unwrap();if matches!(step,crate::mounted_drive::MountedNativeDriveStep::Ready){break}if matches!(step,crate::mounted_drive::MountedNativeDriveStep::NeedsUnborrowed){if !cancelled && drive.test_phase()==if target==99{8}else{target}{drive.cancel();if real_token{eprintln!("BEFORE TOKEN");caller.cancel().cancel_now();eprintln!("AFTER TOKEN")}if shutdown{pool.shutdown().unwrap()}cancelled=true}let _=drive.unborrowed(&pool).unwrap();}}else{let _=drive.unborrowed(&pool).unwrap();}assert!(std::time::Instant::now()<deadline);std::thread::yield_now();}
 if !cancelled && drive.test_phase()==if target==99{8}else{target}{drive.cancel();if real_token{eprintln!("BEFORE TOKEN");caller.cancel().cancel_now();eprintln!("AFTER TOKEN")}cancelled=true}
 let mut received_lease=None;let mut received=None;let mut step=None;caller.turn(grant(),|cx|{assert!(drive.take_result(&mut received_lease,&mut received,&mut step,cx)?);Ok::<_,OriginalTurnFailure>(())}).unwrap();assert_eq!(received_lease,Some(771));assert!(cancelled,"target phase was not observed");if target==99{assert!(denied_birth&&denied_publish)}let outcome=received.unwrap();assert!(outcome.receiving_refusal.is_none());let (mut owned,status)=outcome.original.unwrap();status.unwrap();let mut input=owned.input;let mut child=owned.child;if !shutdown{pool.shutdown().unwrap()};
 child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){break}caller.turn(grant(),|cx|{let (step,work)=cx.with_original_source_effect(grant(),|_,e|child.close_step(e))?.unwrap();cx.consume_fuel(work as u64);match step{FrameCanvasRasterStep::Pending(progress)=>cx.consume_retained(progress)?,FrameCanvasRasterStep::Complete=>{},_=>panic!("frame close refused")};Ok::<_,OriginalTurnFailure>(())}).unwrap();}assert!(child.terminal_is_empty());for _ in 0..100000 {if input.terminal_is_empty(){break}caller.turn(grant(),|cx|{let (result,work)=cx.with_original_source_effect(grant(),|_,effect|input.close_step(effect))?.unwrap();let step=result.expect("prepared close");cx.consume_retained(step.progress())?;cx.consume_fuel(work as u64);Ok::<_,OriginalTurnFailure>(())}).unwrap();}assert!(input.terminal_is_empty());caller.retire_exact();
}




#[test]
fn native_drive_layouts(){println!("input {} worker {} action {} return {} outcome {} drive {}",std::mem::size_of::<semio_ui_prepared::PreparedRenderInput>(),std::mem::size_of::<crate::native::CanvasSourceWorker>(),std::mem::size_of::<crate::native::CanvasActionShared>(),std::mem::size_of::<semio_framework_job_park::OriginalOwnedCallerReturn<(crate::native::CanvasSourceWorker,Result<(),OriginalTurnFailure>)>>(),std::mem::size_of::<semio_framework_job_park::OriginalOwnedCallerOutcome<(crate::native::CanvasSourceWorker,Result<(),OriginalTurnFailure>)>>(),std::mem::size_of::<crate::mounted_drive::MountedNativeRasterDrive<u64>>());}

#[test]
fn native_worker_child_layouts(){use semio_framework_value::retirement::controlled::ControlledRetirement;println!("conversion {} collector {} pending_request {} conversion_slot {} producer {} worker_storage {} turn {} decoder {} image {} reservation {} rejected {} finalizer {}",std::mem::size_of::<conversion::FrameCanvasRasterConversion>(),std::mem::size_of::<ControlledRetirement<CanvasRasterRequests>>(),std::mem::size_of::<Option<CanvasRasterRequest>>(),std::mem::size_of::<Option<conversion::CanvasRasterConversion>>(),std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>(),std::mem::size_of::<Option<BinarySourceStorage>>(),std::mem::size_of::<semio_framework_job_park::OriginalOwnedCallerTurn>(),std::mem::size_of::<Option<ControlledRetirement<semio_framework_pixels::image_decoding::ImageDecodeJob>>>(),std::mem::size_of::<Option<ControlledRetirement<semio_framework_pixels::RasterImage>>>(),std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterReservation>>(),std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterRejected>>(),std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterFinalize>>());}

#[test]
fn native_deeper_layouts(){println!("parent {} loan {} png {} jpeg {}",std::mem::size_of::<semio_framework_job_context::OriginalCallerSourceParent>(),std::mem::size_of::<semio_framework_job_context::OriginalCallerSourceLoan>(),std::mem::size_of::<semio_framework_pixels::png_decoding::PngDecodeJob>(),std::mem::size_of::<semio_framework_pixels::jpeg_decoding::JpegDecodeJob>());}

#[test] fn cancel_before_seed(){cancel_at(0,false,false)}
#[test] fn cancel_before_install(){cancel_at(3,false,false)}
#[test] fn cancel_before_reservation(){cancel_at(4,false,false)}
#[test] fn cancel_before_dispatch(){cancel_at(5,false,false)}
#[test] fn cancel_after_dispatch(){cancel_at(6,false,false)}
#[test] fn cancel_after_return(){cancel_at(7,false,false)}
#[test] fn cancel_before_transfer(){cancel_at(8,false,false)}

#[test] fn cancel_before_park(){cancel_at(255,false,false)}
#[test] fn shutdown_before_dispatch(){cancel_at(5,true,false)}
#[test] fn shutdown_after_dispatch(){cancel_at(6,true,false)}

static STOPPED_ENTERED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static STOPPED_RELEASE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn blocked_stop_hook(_: [u64;2])->semio_framework_async::WorkerMaintenanceStep{use std::sync::atomic::Ordering;STOPPED_ENTERED.store(true,Ordering::Release);while !STOPPED_RELEASE.load(Ordering::Acquire){std::thread::yield_now()}semio_framework_async::WorkerMaintenanceStep::Idle}
#[test]
fn stopped_ack_requires_joined_issuing_pool(){use std::sync::atomic::Ordering;let config=||semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1);let pool=semio_framework_async::WorkerPool::new(config());let foreign=semio_framework_async::WorkerPool::new(config());let ticket=pool.try_install_maintenance_hook(semio_framework_async::Lane::Interactive,blocked_stop_hook,[0,0]).unwrap().unwrap();assert_eq!(pool.try_maintenance_pool_stopped(ticket).unwrap(),Some(false));assert!(foreign.try_maintenance_pool_stopped(ticket).is_err());pool.try_request_maintenance(ticket).unwrap();let deadline=std::time::Instant::now()+std::time::Duration::from_secs(5);while !STOPPED_ENTERED.load(Ordering::Acquire){assert!(std::time::Instant::now()<deadline);std::thread::yield_now()}let shutdown_pool=pool.clone();let join=std::thread::spawn(move||shutdown_pool.shutdown());while !pool.is_shutdown(){assert!(std::time::Instant::now()<deadline);std::thread::yield_now()}assert_eq!(pool.try_maintenance_pool_stopped(ticket).unwrap(),Some(false));STOPPED_RELEASE.store(true,Ordering::Release);join.join().unwrap().unwrap();assert_eq!(pool.try_maintenance_pool_stopped(ticket).unwrap(),Some(true));assert!(foreign.try_maintenance_pool_stopped(ticket).is_err());foreign.shutdown().unwrap()}

#[test] fn cancel_during_fence(){cancel_at(9,false,false)}
#[test] fn cancel_before_election(){cancel_at(10,false,false)}
#[test] fn cancel_after_election(){cancel_at(11,false,false)}
#[test] fn cancel_during_loan_close(){cancel_at(12,false,false)}
#[test] fn cancel_after_loan_close(){cancel_at(13,false,false)}

#[test] fn cancel_partial_park(){cancel_at(254,false,false)}

#[test] fn token_cancel_before_dispatch(){cancel_at(5,false,true)}
#[test] fn token_cancel_after_dispatch(){cancel_at(6,false,true)}

#[test]
fn actual_cancel_token_closes_partially_parked_original(){let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<32,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1024};let mut caller=OriginalJobFixtureCaller::admit(OperationId(1061),Generation(9),stock,||Some(0),u64::MAX,1<<30);caller.retain_dispatch().unwrap();caller.bind_source_epoch(19);caller.renew_each_turn(1024,1<<30);let mut parked=None;caller.turn(grant(),|cx|{let parent=cx.original_source_parent()?;assert!(!parent.park_owned_turn(&mut parked,cx)?);Ok::<_,OriginalTurnFailure>(())}).unwrap();let mut parked=parked.take().unwrap();assert!(!parked.admission_is_ready());caller.cancel().cancel_now();for _ in 0..100000{if parked.admission_is_empty(){break}caller.turn(grant(),|cx|{let parent=cx.original_source_parent()?;let _=parked.close_admission_step(parent,cx)?;Ok::<_,OriginalTurnFailure>(())}).unwrap()}assert!(parked.admission_is_empty());drop(parked);caller.retire_exact();}

#[test] fn token_cancel_before_birth(){cancel_at(1,false,true)}
#[test] fn token_cancel_before_publish(){cancel_at(17,false,true)}

#[test] fn denied_birth_and_publish_preserve_owners(){cancel_at(99,false,false)}

#[test] fn token_cancel_before_seed(){cancel_at(0,false,true)}
