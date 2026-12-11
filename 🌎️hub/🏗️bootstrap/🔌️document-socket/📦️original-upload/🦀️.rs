//! 📥️ Ordered original capture owned by one live document socket.
use std::{sync::{Arc, Weak, atomic::{AtomicBool, Ordering}}, time::Duration};

use db::storage::PayloadStorage as _;
use directory::os_directory::ArtifactFrontier;
use protocol::{OriginalErrorCode, ServerFrame, ORIGINAL_PAGE_BYTES};
use semio_hub_artifact_authority::{AuthorityError, AuthorityLimits, OperationContext};
use semio_hub_artifact_checkin::DOCUMENT_CHECK_IN_STALL_BOUND_MS;
use semio_hub_ledgers::{pair_blobs::{BlobUpload, HUB_BLOB_MAX_BYTES}, socket_grants::SocketLiveLeaseV1};
use semio_hub_state::HubState;
use tokio::sync::mpsc;

use crate::check_in::admit_session_original_capture;
use super::original_source::{DocumentOriginalResponse, OriginalControl};

enum CaptureCommand {
    Page { offset: u64, bytes: Vec<u8> },
    Commit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureStage {
    Opening,
    Ready,
    AwaitPage { end: u64 },
    Committing,
}

pub(super) struct DocumentOriginalUpload {
    pub request_id: u64,
    canceled: Arc<AtomicBool>,
    commands: mpsc::Sender<CaptureCommand>,
    responses: mpsc::Receiver<DocumentOriginalResponse>,
    task: tokio::task::JoinHandle<()>,
    length: u64,
    offset: u64,
    stage: CaptureStage,
}

pub(super) fn valid_capture_offer(length: u64, media_type: &str) -> bool {
    fn token(value: &str) -> bool {
        !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&byte))
    }
    length > 0 && length <= HUB_BLOB_MAX_BYTES as u64 && media_type.len() <= 127
        && media_type.split_once('/').is_some_and(|(kind, subtype)| token(kind) && token(subtype))
}

fn capture_page_end(cursor: u64, total: u64, offset: u64, bytes: usize) -> Option<u64> {
    let end = offset.checked_add(u64::try_from(bytes).ok()?)?;
    (offset == cursor && (1..=ORIGINAL_PAGE_BYTES).contains(&bytes) && end <= total).then_some(end)
}

impl DocumentOriginalUpload {
    pub(super) fn start(state: HubState, live: Weak<SocketLiveLeaseV1>, request_id: u64, expected: ArtifactFrontier, length: u64) -> Self {
        let canceled = Arc::new(AtomicBool::new(false));
        let control = OriginalControl(canceled.clone());
        let (commands, inbox) = mpsc::channel(1);
        let (reply, responses) = mpsc::channel(2);
        let task = tokio::spawn(async move {
            if let Err(error) = serve_capture(&state, live, request_id, expected, length, control, inbox, &reply).await {
                let code = match error {
                    AuthorityError::InvalidFrontier => OriginalErrorCode::StaleFrontier,
                    AuthorityError::BlobIntegrity(_) => OriginalErrorCode::Corrupt,
                    AuthorityError::Cancelled => OriginalErrorCode::Canceled,
                    _ => OriginalErrorCode::Unavailable,
                };
                let _ = reply.send(DocumentOriginalResponse { frame: ServerFrame::OriginalUploadError { request_id, code }, authority: None }).await;
            }
        });
        Self { request_id, canceled, commands, responses, task, length, offset: 0, stage: CaptureStage::Opening }
    }

    pub(super) fn page(&mut self, offset: u64, bytes: Vec<u8>) -> bool {
        if self.stage != CaptureStage::Ready { return false; }
        let Some(end) = capture_page_end(self.offset, self.length, offset, bytes.len()) else { return false; };
        if self.commands.try_send(CaptureCommand::Page { offset, bytes }).is_err() { return false; }
        self.stage = CaptureStage::AwaitPage { end };
        true
    }

    pub(super) fn commit(&mut self) -> bool {
        if self.stage != CaptureStage::Ready || self.offset != self.length || self.commands.try_send(CaptureCommand::Commit).is_err() {
            return false;
        }
        self.stage = CaptureStage::Committing;
        true
    }
    pub(super) async fn next(&mut self) -> Option<DocumentOriginalResponse> {
        let response = self.responses.recv().await?;
        match &response.frame {
            ServerFrame::OriginalUploadOpened { .. } if self.stage == CaptureStage::Opening => self.stage = CaptureStage::Ready,
            ServerFrame::OriginalUploadAccepted { next_offset, .. } if self.stage == (CaptureStage::AwaitPage { end: *next_offset }) => {
                self.offset = *next_offset;
                self.stage = CaptureStage::Ready;
            }
            ServerFrame::OriginalUploadCommitted { length, .. } if self.stage == CaptureStage::Committing && *length == self.length => {}
            ServerFrame::OriginalUploadClosed { .. } | ServerFrame::OriginalUploadError { .. } => {}
            _ => return Some(DocumentOriginalResponse {
                frame: ServerFrame::OriginalUploadError { request_id: self.request_id, code: OriginalErrorCode::Corrupt },
                authority: None,
            }),
        }
        Some(response)
    }

    pub(super) fn finished(frame: &ServerFrame) -> bool {
        matches!(frame, ServerFrame::OriginalUploadCommitted { .. } | ServerFrame::OriginalUploadClosed { .. } | ServerFrame::OriginalUploadError { .. })
    }
}

impl Drop for DocumentOriginalUpload {
    fn drop(&mut self) {
        self.canceled.store(true, Ordering::Release);
        self.task.abort();
    }
}

async fn serve_capture(
    state: &HubState,
    live: Weak<SocketLiveLeaseV1>,
    request_id: u64,
    expected: ArtifactFrontier,
    length: u64,
    control: OriginalControl,
    mut inbox: mpsc::Receiver<CaptureCommand>,
    reply: &mpsc::Sender<DocumentOriginalResponse>,
) -> Result<(), AuthorityError> {
    let context = OperationContext::stall_bounded(DOCUMENT_CHECK_IN_STALL_BOUND_MS, AuthorityLimits::maximum(), &control)?;
    let binding = admit_session_original_capture(state, live, &expected, &context).await?;
    let mut capture = BlobUpload::new(Some(length)).map_err(|error| AuthorityError::Store(error.to_string()))?;
    let opened = ServerFrame::OriginalUploadOpened { request_id };
    if reply.send(DocumentOriginalResponse::fenced(opened, &binding)).await.is_err() { return Ok(()); }

    let idle = Duration::from_millis(DOCUMENT_CHECK_IN_STALL_BOUND_MS);
    while let Ok(Some(command)) = tokio::time::timeout(idle, inbox.recv()).await {
        binding.check(state, &context).await?;
        let frame = match command {
            CaptureCommand::Page { offset, bytes } => {
                capture.append_page(offset, &bytes).map_err(|_| AuthorityError::BlobIntegrity("document original upload page"))?;
                ServerFrame::OriginalUploadAccepted { request_id, next_offset: capture.written() as u64 }
            }
            CaptureCommand::Commit => {
                let (address, pages) = capture.seal(None).await.map_err(|_| AuthorityError::BlobIntegrity("document original upload extent"))?;
                binding.check(state, &context).await?;
                let committed = state.db.storage().await.payload().await.put(pages).await
                    .map_err(|error| AuthorityError::Store(error.to_string()))?;
                if committed != address { return Err(AuthorityError::BlobIntegrity("document original upload address")); }
                context.checkpoint()?;
                let frame = ServerFrame::OriginalUploadCommitted { request_id, length, hash: address.0 };
                let _ = reply.send(DocumentOriginalResponse::fenced(frame, &binding)).await;
                return Ok(());
            }
        };
        if reply.send(DocumentOriginalResponse::fenced(frame, &binding)).await.is_err() { return Ok(()); }
    }

    let frame = ServerFrame::OriginalUploadClosed { request_id };
    let _ = reply.send(DocumentOriginalResponse { frame, authority: None }).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn original_capture_obeys_the_shared_page_and_offer_contract() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️capture.json")).unwrap();
        for row in cases["offers"].as_array().unwrap() {
            assert_eq!(super::valid_capture_offer(row[0].as_u64().unwrap(), row[1].as_str().unwrap()), row[2].as_bool().unwrap(), "{row}");
        }
        for row in cases["pages"].as_array().unwrap() {
            assert_eq!(super::capture_page_end(row[0].as_u64().unwrap(), row[1].as_u64().unwrap(), row[2].as_u64().unwrap(), row[3].as_u64().unwrap() as usize), row[4].as_u64(), "{row}");
        }
    }
}
