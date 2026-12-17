//! 🧵️ Runs bounded cancellable archive I/O on the renderer worker pool.
use std::sync::Arc;
struct ArchiveIoResult<T>{value:Option<Result<T,String>>,waker:Option<std::task::Waker>}
/// 🧵️ Waits for I/O lane admission, then retains the worker through its completion.
pub(super) async fn archive_io<T:Send+'static>(cancel:&semio_framework_async::CancelToken,work:impl FnOnce()->T+Send+'static)->Result<T,String>{
 let state=Arc::new(std::sync::Mutex::new(ArchiveIoResult{value:None,waker:None}));let producer=Arc::clone(&state);
 let pool=semio_renderer_wgpu_host_base::renderer_worker_pool();
 let mut job:semio_framework_async::Job=Box::new(move ||{let value=std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(|_|"document-archive.worker-failed".to_owned());let mut state=producer.lock().unwrap_or_else(std::sync::PoisonError::into_inner);state.value=Some(value);let waker=state.waker.take();drop(state);if let Some(waker)=waker{waker.wake();}});
 loop{if cancel.is_cancelled_now(){return Err("document-archive.cancelled".into())}match pool.try_submit(semio_framework_async::Lane::Io,job){Ok(())=>break,Err(refused)=>{if matches!(refused.kind(),semio_framework_async::WorkerSubmitErrorKind::Poisoned|semio_framework_async::WorkerSubmitErrorKind::Shutdown){return Err("document-archive.worker-unavailable".into())}job=refused.into_job();semio_framework_async::yield_once().await;}}}
 std::future::poll_fn(|cx|{let mut state=state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);if let Some(value)=state.value.take(){std::task::Poll::Ready(value)}else{state.waker=Some(cx.waker().clone());std::task::Poll::Pending}}).await
}
