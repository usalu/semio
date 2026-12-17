//! 📬️ Returns a bounded-pool page receipt to its exact native media owner.
use std::sync::{Arc,Mutex};
use semio_framework::kernel::{Effect,Event};
use semio_framework_async::{CancelToken,Lane,WorkerPool,WorkerSubmitErrorKind};
use semio_os_store_sync_native::FolderEventLogStorage;
use crate::scope::{NativePagePublication,submit_page_write};

pub async fn handle<S:Clone+Eq+Send+'static>(pool:WorkerPool,store:Arc<FolderEventLogStorage>,state:Arc<Mutex<Option<NativePagePublication<S>>>>,owner:S,effect:Effect,cancel:CancelToken)->Result<Event,String>{
    if cancel.is_cancelled_now(){return Err("original-media.stale-owner".into())}
    let (send,receive)=tokio::sync::oneshot::channel();let check=cancel.clone();let stopped=cancel.clone();
    let submitted=submit_page_write(&pool,store,state,owner,effect,Arc::new(move |_|!check.is_cancelled_now()),Arc::new(move ||stopped.is_cancelled_now()),move|result|{let _=send.send(result);});
    if let Err(error)=submitted{
        let mut error=error;
        loop {
            if cancel.is_cancelled_now(){return Err("original-media.stale-owner".into())}
            if matches!(error.kind(),WorkerSubmitErrorKind::Shutdown|WorkerSubmitErrorKind::Poisoned){return Err("original-media.worker-unavailable".into())}
            let job=error.into_job();semio_framework_async::yield_once().await;
            match pool.try_submit(Lane::Io,job){Ok(())=>break,Err(refused)=>error=refused}
        }
    }
    let event=receive.await.map_err(|_|"original-media.worker-lost".to_owned())?.map_err(|error|error.to_string())?;
    if cancel.is_cancelled_now(){return Err("original-media.stale-owner".into())}
    Ok(event)
}
