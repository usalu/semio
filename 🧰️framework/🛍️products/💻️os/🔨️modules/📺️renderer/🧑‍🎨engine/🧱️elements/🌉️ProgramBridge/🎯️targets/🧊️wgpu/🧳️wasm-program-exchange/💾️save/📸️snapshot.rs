//! 📦 Bounded snapshot Pack transfer over the native media export protocol.

use super::driver::{NativeMediaFormat, NativeMediaPeer, CHUNK, MAX_DESCRIPTOR};
use semio_os_kernel::{AppCommand, AppDocumentIdentity, AppFrame, MediaExportHandleWire, MediaExportStateWire};
use semio_framework::{MediaClass, MediaForm, MediaType};

const PORT: &str = "semio.snapshot.pack";
const MIME: &str = "application/vnd.semio.pack";
const SCHEMA: &str = "semio.snapshot.pack.v1";
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_POLLS: usize = 65_536;

pub(super) async fn collect(
    peer: &mut impl NativeMediaPeer, owner: &AppDocumentIdentity,
    cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(u64, u64),
) -> Result<Vec<u8>, String> {
    let document = owner.parent_document_id.as_deref().filter(|id| !id.is_empty()).ok_or("snapshot-pack.invalid-document")?;
    if cancelled() { return Err("snapshot-pack.cancelled".into()); }
    if peer.current(owner.app_instance_id).await? != *owner { return Err("snapshot-pack.owner".into()); }
    if cancelled() { return Err("snapshot-pack.cancelled".into()); }
    let seq = peer.next_seq();
    let frame = peer.request(AppCommand::SubmitMediaExport {
        seq, port: PORT.into(), expected_parent_document_id: document.into(),
        expected_base_revision: owner.base_revision, checkpoint_id: None, variant: 0,
    }, seq).await?;
    let AppFrame::MediaExportSubmitted { in_reply_to, handle } = frame else { return Err("snapshot-pack.submission".into()); };
    let mut settled = false;
    let result = if in_reply_to != seq || handle.app_instance_id != owner.app_instance_id || handle.parent_document_id != document
        || handle.base_revision != owner.base_revision || handle.operation_id == 0 || handle.generation == 0 {
        Err("snapshot-pack.handle-owner".into())
    } else {
        collect_submitted(peer, owner, &handle, cancelled, progress, &mut settled).await
    };
    if result.is_err() && !settled {
        let seq = peer.next_seq();
        let reply = peer.request(AppCommand::CancelMediaExport { seq, handle }, seq).await;
        if !matches!(reply, Ok(AppFrame::Done { in_reply_to }) if in_reply_to == seq) {
            return Err("snapshot-pack.cancel-not-settled".into());
        }
    }
    result
}

async fn collect_submitted(
    peer: &mut impl NativeMediaPeer, owner: &AppDocumentIdentity, handle: &MediaExportHandleWire,
    cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(u64, u64), settled: &mut bool,
) -> Result<Vec<u8>, String> {
    let format = NativeMediaFormat { port: PORT, kind: SCHEMA, mime: MIME,
        media_type: MediaType { class: MediaClass::Data, form: MediaForm::Document }, reference: false, variant: 0 };
    let mut total = None;
    let mut previous = 0;
    for _ in 0..MAX_POLLS {
        if cancelled() { return Err("snapshot-pack.cancelled".into()); }
        let seq = peer.next_seq();
        let frame = peer.request(AppCommand::PollMediaExport { seq, handle: handle.clone() }, seq).await?;
        if cancelled() { return Err("snapshot-pack.cancelled".into()); }
        let AppFrame::MediaExportStatus { in_reply_to, handle: reply, state, applied_progress, mime_type, total_bytes, descriptor, detail, .. } = frame else {
            return Err("snapshot-pack.status".into());
        };
        if in_reply_to != seq || reply != *handle { return Err("snapshot-pack.status-owner".into()); }
        if applied_progress < previous || total_bytes > MAX_BYTES as u64 || descriptor.len() > MAX_DESCRIPTOR {
            return Err("snapshot-pack.status-bounds".into());
        }
        previous = applied_progress;
        progress(applied_progress, total_bytes);
        match state {
            MediaExportStateWire::Running => semio_framework_async::yield_once().await,
            MediaExportStateWire::Cancelled => { *settled = true; return Err("snapshot-pack.cancelled".into()); }
            MediaExportStateWire::Failed => return Err(format!("snapshot-pack.failed: {detail}")),
            MediaExportStateWire::Complete => {
                if total_bytes == 0 || mime_type != MIME || !super::driver::descriptor_matches(&descriptor, &format) {
                    return Err("snapshot-pack.format".into());
                }
                total = Some(total_bytes as usize);
                break;
            }
        }
    }
    let total = total.ok_or("snapshot-pack.poll-limit")?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(total).map_err(|_| "snapshot-pack.allocation")?;
    for _ in 0..=MAX_BYTES.div_ceil(CHUNK) {
        if cancelled() { return Err("snapshot-pack.cancelled".into()); }
        let seq = peer.next_seq();
        let frame = peer.request(AppCommand::TakeMediaExportChunk { seq, handle: handle.clone() }, seq).await?;
        let AppFrame::MediaExportChunk { in_reply_to, handle: reply, data, terminal } = frame else { return Err("snapshot-pack.chunk".into()); };
        if in_reply_to != seq || reply != *handle { return Err("snapshot-pack.chunk-owner".into()); }
        if data.len() > CHUNK || data.len() > total.saturating_sub(bytes.len()) || terminal && !data.is_empty() || !terminal && data.is_empty() {
            return Err("snapshot-pack.chunk-bounds".into());
        }
        if terminal {
            *settled = true;
            if bytes.len() != total { return Err("snapshot-pack.incomplete".into()); }
            if cancelled() || peer.current(owner.app_instance_id).await? != *owner || cancelled() {
                return Err("snapshot-pack.owner-changed".into());
            }
            return Ok(bytes);
        }
        if cancelled() { return Err("snapshot-pack.cancelled".into()); }
        bytes.extend_from_slice(&data);
        progress(bytes.len() as u64, total as u64);
        semio_framework_async::yield_once().await;
    }
    Err("snapshot-pack.chunk-limit".into())
}

#[cfg(test)]
#[path = "snapshot-pack-tests.rs"]
mod tests;
