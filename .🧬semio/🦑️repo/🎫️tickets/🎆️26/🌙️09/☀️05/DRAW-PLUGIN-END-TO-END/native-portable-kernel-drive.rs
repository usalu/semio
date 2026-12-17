//! 🔄️ Drives the shared archive admit, poll, cancel and acknowledgement protocol on native actors.
use super::{native_portable_kernel_adapter::NativeArchiveTransfer, *};
use semio_framework_async::CancelToken;
use semio_os_store_sync_native::BlobClosureImportProgress;
use protocol::{AppFrame, DocumentArchiveLoadHost, DocumentArchiveLoadOutcome,
    DocumentArchiveLoadRefusal, DocumentArchiveLoadStatus, DocumentArchiveLoadStep};

pub struct NativeArchiveContinuation<'a> {
    pub owner: NativeArchiveTransfer,
    pub cancel: &'a CancelToken,
    pub progress: Arc<dyn Fn(BlobClosureImportProgress) + Send + Sync>,
}

use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadReply, FolderArchiveLoadRequest};
use semio_framework::kernel::{Effect, Event, FolderArchiveLoadEvent, MessageEndpoint};

impl KernelClient {
    pub async fn exchange_native_kept_archive(
        &self, request: FolderArchiveLoadRequest<'_>, transfer: &mut NativeArchiveContinuation<'_>,
    ) -> Result<FolderArchiveLoadReply, String> {
        let instance = request.key.instance;
        if transfer.owner.instance() != instance || request.key.operation() != Some(transfer.owner.operation()) {
            return Err("folder archive request changed its active owner".into());
        }
        let payload = request.encode().ok_or("folder archive request exceeded its wire authority")?;
        let event = Event::FolderArchiveLoad(FolderArchiveLoadEvent { instance, request: payload });
        let outcome = self.exchange_original_media(instance, event).await.map_err(|error| error.to_string())?;
        let outcome = self.settle_native_archive_effects(&mut transfer.owner, outcome, transfer.cancel,
            transfer.progress.clone()).await.map_err(|error| error.to_string())?;
        let instance = instance.to_string();
        let mut answer = None;
        for effect in outcome.effects {
            let Effect::SendMessage { target: MessageEndpoint::Shell { instance: target }, payload } = effect else { continue };
            if !FolderArchiveLoadReply::is_wire(&payload) { continue; }
            if target.0 != instance || answer.is_some() { return Err("folder archive reply changed its Shell instance".into()); }
            answer = Some(FolderArchiveLoadReply::decode(request, &payload).ok_or("folder archive reply changed its operation")?);
        }
        Ok(answer.unwrap_or(FolderArchiveLoadReply::Pending))
    }

    pub async fn drive_native_archive(
        &self, instance: u32, mut host: DocumentArchiveLoadHost, mut next: impl FnMut() -> u64,
        cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&DocumentArchiveLoadStatus),
        mut observe: impl AsyncFnMut(&[AppFrame]), describe: impl Fn(&[u8]) -> String,
        mut transfer: Option<NativeArchiveContinuation<'_>>,
    ) -> Result<u64, ProgramFault> {
        if transfer.as_ref().is_some_and(|selected| selected.owner.instance() != instance
            || host.operation().is_some_and(|operation| operation != selected.owner.operation())) {
            return Err("native archive operation does not match the held actor".into());
        }
        loop {
            if cancelled() { host.request_cancel(); }
            let admission = if host.operation().is_none() { transfer.as_ref().map(|selected| selected.owner.operation()) } else { None };
            let (seq, command) = match host.step(|| admission.unwrap_or_else(&mut next)) {
                DocumentArchiveLoadStep::Send { seq, command } => (seq, command),
                DocumentArchiveLoadStep::Finished(DocumentArchiveLoadOutcome::Ready) => {
                    if let Some(selected) = transfer.take() { selected.owner.finish()?; }
                    return Ok(host.ahead());
                }
                DocumentArchiveLoadStep::Finished(DocumentArchiveLoadOutcome::Cancelled) =>
                    return Err("document.load-cancelled: the load was cancelled; the previous document is unchanged".into()),
                DocumentArchiveLoadStep::Finished(DocumentArchiveLoadOutcome::Fault(fault)) =>
                    return Err(describe(&fault).into()),
            };
            let mut outcome = self.exchange_commands(instance, vec![command]).await?;
            if let Some(selected) = &mut transfer {
                outcome = self.settle_native_archive_effects(&mut selected.owner, outcome, selected.cancel, selected.progress.clone()).await?;
            }
            observe(&outcome.frames).await;
            let mut replies = outcome.frames.iter().filter(|frame| match *frame {
                AppFrame::Done { in_reply_to } | AppFrame::DocumentArchiveLoad { in_reply_to, .. } => *in_reply_to == seq,
                AppFrame::Error { in_reply_to, .. } => *in_reply_to == Some(seq),
                _ => false,
            });
            let answer = replies.next();
            if replies.next().is_some() { return Err(format!("document archive load: repeated answer for seq {seq}").into()); }
            match answer.map(|frame| host.answer(seq, frame)) {
                Some(Ok(Some(status))) => progress(&status),
                Some(Ok(None)) => {}
                Some(Err(DocumentArchiveLoadRefusal::Refused(fault))) => return Err(describe(&fault).into()),
                Some(Err(DocumentArchiveLoadRefusal::Unanswered)) | None =>
                    return Err(format!("document archive load: the plugin sent no answer for seq {seq}").into()),
            }
        }
    }
}
