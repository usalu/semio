//! 🔁️ Keeps the selected native archive and each completion with its original actor.
use super::{native_portable_raster_archive::PortableImport, native_snapshot_actor::NativeSnapshotActor, *};
use semio_framework_async::{CancelToken, Job, Lane, WorkerSubmitErrorKind, yield_once};
use semio_framework_async_sync::oneshot;
use semio_os_store_sync_native::{BlobClosureImportProgress, FolderEventLogStorage};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, ErrorKind};
use std::sync::{Weak, atomic::{AtomicBool, Ordering}};

pub struct NativeArchiveTransfer {
    instance: u32,
    operation: u64,
    actor: Weak<NativeSnapshotActor>,
    current: Arc<AtomicBool>,
    import: Option<PortableImport<File>>,
}

async fn archive_io<T: Send + 'static>(
    cancel: Option<&CancelToken>, run: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    let (send, receive) = oneshot::channel();
    let pool = crate::renderer_worker_pool();
    let mut job: Job = Box::new(move || { let _ = send.send(run()); });
    loop {
        if cancel.is_some_and(CancelToken::is_cancelled_now) { return Err(io::Error::from(ErrorKind::Interrupted)); }
        match pool.try_submit(Lane::Io, job) {
            Ok(()) => break,
            Err(refused) => {
                if matches!(refused.kind(), WorkerSubmitErrorKind::Poisoned | WorkerSubmitErrorKind::Shutdown) {
                    return Err(io::Error::from(ErrorKind::BrokenPipe));
                }
                job = refused.into_job();
                yield_once().await;
            }
        }
    }
    receive.await.map_err(|_| io::Error::from(ErrorKind::BrokenPipe))?
}

fn held(actor: &Weak<NativeSnapshotActor>) -> bool {
    actor.upgrade().is_some_and(|actor| actor.current())
}

fn io_fault(error: io::Error) -> ProgramFault { error.to_string().into() }

fn archive_fault(instance: u32, error: io::Error) -> Vec<u8> {
    let fault = semio_framework::kernel::extension_routing::extension_fault(
        "document-archive.blob-plan-refused", error.to_string(), "semio.framework", Some(instance));
    protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&fault))
}

impl KernelClient {
    pub fn prepare_native_kept_archive_transfer(
        &self, instance: u32, operation: u64, folder: Arc<FolderEventLogStorage>,
    ) -> Result<NativeArchiveTransfer, ProgramFault> {
        let mut transfer = self.claim_native_archive_transfer(instance, operation, &folder)?;
        transfer.import = Some(PortableImport::kept(operation, folder).map_err(io_fault)?);
        Ok(transfer)
    }

    fn claim_native_archive_transfer(&self, instance: u32, operation: u64, folder: &Arc<FolderEventLogStorage>) -> Result<NativeArchiveTransfer, ProgramFault> {
        let actor = {
            let mut registry = self.native_snapshot_actors.lock().map_err(|_| "native archive actor registry unavailable".to_string())?;
            match registry.actor(instance) {
                Some(actor) if actor.store_is(folder) => actor,
                Some(_) => return Err("native archive storage does not match the held actor".into()),
                None => registry.bind(instance, folder.clone()).map_err(io_fault)?,
            }
        };
        actor.claim_archive().map_err(io_fault)?;
        Ok(NativeArchiveTransfer { instance, operation, actor: Arc::downgrade(&actor), current: Arc::new(AtomicBool::new(true)), import: None })
    }

    pub async fn prepare_native_archive_transfer(
        &self, instance: u32, operation: u64, source: File, folder: Arc<FolderEventLogStorage>, cancel: &CancelToken,
        mut progress: impl FnMut(u64,u64) + Send + 'static,
    ) -> Result<(NativeArchiveTransfer, Vec<u8>), ProgramFault> {
        let mut transfer = self.claim_native_archive_transfer(instance, operation, &folder)?;
        let owner = transfer.actor.clone();
        let admitted = transfer.current.clone();
        let stopped = cancel.clone();
        let (import, bytes) = archive_io(Some(cancel), move || {
            let mut import = PortableImport::open(source, operation, folder)?;
            let bytes = import.read_canonical(&|| stopped.is_cancelled_now() || !admitted.load(Ordering::Acquire) || !held(&owner), &mut progress)?;
            Ok((import, bytes))
        }).await.map_err(io_fault)?;
        transfer.import = Some(import);
        Ok((transfer, bytes))
    }

    pub async fn settle_native_archive_effects(
        &self, transfer: &mut NativeArchiveTransfer, mut outcome: ExchangeOutcome, cancel: &CancelToken,
        progress: Arc<dyn Fn(BlobClosureImportProgress) + Send + Sync>,
    ) -> Result<ExchangeOutcome, ProgramFault> {
        let instance = transfer.instance;
        let mut effects = VecDeque::from(std::mem::take(&mut outcome.effects));
        while let Some(effect) = effects.pop_front() {
            let archive_effect = match &effect {
                Effect::BlobLoad { .. } => true,
                Effect::InvokeExtension { extension_id, capability, .. } =>
                    extension_id == "semio.framework" && capability == "document-archive.blob-plan",
                _ => false,
            };
            if !archive_effect {
                outcome.effects.push(effect);
                continue;
            }
            if !held(&transfer.actor) { return Err("native archive actor has retired".into()); }
            let mut import = transfer.import.take().ok_or("native archive transfer lost its source")?;
            let actor = transfer.actor.clone();
            let admitted = transfer.current.clone();
            let stopped = cancel.clone();
            let report = progress.clone();
            let (import, reply) = archive_io(None, move || {
                let reply = semio_framework_async::block_on(import.reply(effect,
                    &|| stopped.is_cancelled_now() || !admitted.load(Ordering::Acquire) || !held(&actor), &mut |event| report(event), |error| archive_fault(instance,error)));
                Ok((import, reply))
            }).await.map_err(io_fault)?;
            transfer.import = Some(import);
            let reply = match reply {
                Ok(reply) => reply,
                Err(effect) => { outcome.effects.push(effect); continue; }
            };
            if !held(&transfer.actor) { return Err("native archive actor has retired".into()); }
            let mut later = self.exchange_events_on_actor(instance, vec![reply]).await?;
            effects.extend(std::mem::take(&mut later.effects));
            outcome.absorb(later)?;
        }
        Ok(outcome)
    }
}

impl Drop for NativeArchiveTransfer {
    fn drop(&mut self) {
        self.current.store(false, Ordering::Release);
        if let Some(actor) = self.actor.upgrade() { actor.release_archive(); }
    }
}

impl NativeArchiveTransfer {
    pub fn instance(&self) -> u32 { self.instance }

    pub fn operation(&self) -> u64 { self.operation }

    pub fn finish(mut self) -> Result<(), ProgramFault> {
        let actor = self.actor.upgrade().filter(|actor| actor.current()).ok_or("native archive actor has retired")?;
        let import = self.import.take().ok_or("native archive transfer lost its source")?;
        match import.roots() {
            Some(roots) => actor.remember(roots).map_err(io_fault),
            None if !import.requires_completion() => Ok(()),
            None => Err("native archive page traversal did not finish".into()),
        }
    }
}
