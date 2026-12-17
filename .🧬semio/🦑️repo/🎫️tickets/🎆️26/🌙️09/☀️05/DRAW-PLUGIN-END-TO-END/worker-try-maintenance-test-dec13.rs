use semio_framework_async::{Lane,ProcessKind,WorkerPool,WorkerPoolConfig,WorkerMaintenanceStep,WorkerMaintenanceError,WorkerMaintenanceRequest};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
use std::time::{Duration,Instant};
static CALLS:AtomicUsize=AtomicUsize::new(0);static START:AtomicBool=AtomicBool::new(false);static RELEASE:AtomicBool=AtomicBool::new(false);
fn callback(_: [u64;2])->WorkerMaintenanceStep{CALLS.fetch_add(1,Ordering::AcqRel);START.store(true,Ordering::Release);while !RELEASE.load(Ordering::Acquire){std::thread::yield_now()}WorkerMaintenanceStep::Idle}
#[test]
fn real_pool_try_maintenance_respects_contention_and_running_close_fence(){
 let pool=WorkerPool::new(WorkerPoolConfig::new(ProcessKind::HeadlessBatch,1));let guard=pool.inner.maintenance.state.lock().unwrap();assert!(pool.try_install_maintenance_hook(Lane::Interactive,callback,[0,0]).unwrap().is_none());drop(guard);let ticket=pool.try_install_maintenance_hook(Lane::Interactive,callback,[0,0]).unwrap().unwrap();
 let guard=pool.inner.parking.state.lock().unwrap();assert!(pool.try_request_maintenance(ticket).unwrap().is_none());drop(guard);let guard=pool.inner.maintenance.state.lock().unwrap();assert!(pool.try_request_maintenance(ticket).unwrap().is_none());assert!(pool.try_remove_maintenance_hook(ticket).unwrap().is_none());drop(guard);
 let result=loop{if let Some(result)=pool.try_request_maintenance(ticket).unwrap(){break result}std::thread::yield_now()};assert_eq!(result,WorkerMaintenanceRequest::Requested);let deadline=Instant::now()+Duration::from_secs(5);while !START.load(Ordering::Acquire){assert!(Instant::now()<deadline);std::thread::yield_now()}assert_eq!(CALLS.load(Ordering::Acquire),1);
 assert_eq!(pool.try_remove_maintenance_hook(ticket).unwrap(),Some(false));assert_eq!(pool.try_request_maintenance(ticket),Err(WorkerMaintenanceError::Closed));RELEASE.store(true,Ordering::Release);loop{match pool.try_remove_maintenance_hook(ticket){Err(WorkerMaintenanceError::Stale)|Ok(Some(true))=>break,Ok(None)=>{},Ok(Some(false))=>{},v=>panic!("unexpected removal {v:?}")};assert!(Instant::now()<deadline);std::thread::yield_now()}pool.shutdown().unwrap();
}
