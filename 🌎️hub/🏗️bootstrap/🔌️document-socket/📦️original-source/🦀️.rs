//! 📦️ Delivers one bounded original source over its owning document socket.

use std::{future::Future, pin::Pin, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};

use directory::os_directory::ArtifactFrontier;
use directory::os_store::serialization::ArtifactOriginalQueryResult;
use protocol::{OriginalErrorCode, ServerFrame, ORIGINAL_PAGE_BYTES};
use semio_hub_artifact_authority::{AuthorityError, AuthorityLimits, AuthorityOperationControl, AuthorityProgress, OperationContext};
use semio_hub_artifact_checkin::DOCUMENT_CHECK_IN_STALL_BOUND_MS;
use semio_hub_ledgers::socket_grants::SocketLiveLeaseV1;
use semio_hub_state::HubState;
use tokio::sync::mpsc;

use crate::check_in::query_session_original;

struct OriginalControl(Arc<AtomicBool>);

impl AuthorityOperationControl for OriginalControl {
    fn now_ms(&self) -> u64 { semio_hub_runtime::support::now_ms().max(0) as u64 }
    fn is_cancelled(&self) -> bool { self.0.load(Ordering::Acquire) }
    fn report(&self, _: AuthorityProgress) {}
}

#[derive(Clone, Copy)]
struct PageRequest {
    offset: u64,
    length: u32,
}

fn original_page_end(cursor: u64, total: u64, offset: u64, length: u32) -> Option<u64> {
    let end = offset.checked_add(u64::from(length))?;
    (offset == cursor && length > 0 && length as usize <= ORIGINAL_PAGE_BYTES && end <= total).then_some(end)
}

pub(super) struct DocumentOriginalWork<'a> {
    pub request_id: u64,
    cancelled: Arc<AtomicBool>,
    requests: mpsc::Sender<PageRequest>,
    responses: mpsc::Receiver<ServerFrame>,
    task: Pin<Box<dyn Future<Output = ()> + Send + 'a>>,
    length: Option<u64>,
    next_offset: u64,
    awaiting_page: bool,
}

impl<'a> DocumentOriginalWork<'a> {
    pub(super) fn start(state: &'a HubState, live: &'a SocketLiveLeaseV1, request_id: u64, expected: ArtifactFrontier, link: String) -> Self {
        let cancelled = Arc::new(AtomicBool::new(false));
        let (requests, page_requests) = mpsc::channel(1);
        let (reply, responses) = mpsc::channel(2);
        let control = OriginalControl(cancelled.clone());
        let task = Box::pin(async move {
            if let Err(error) = serve_original(state, live, request_id, expected, link, control, page_requests, &reply).await {
                let code = match error {
                    AuthorityError::InvalidFrontier => OriginalErrorCode::StaleFrontier,
                    AuthorityError::BlobIntegrity(_) => OriginalErrorCode::Corrupt,
                    AuthorityError::Cancelled => OriginalErrorCode::Canceled,
                    _ => OriginalErrorCode::Unavailable,
                };
                let _ = reply.send(ServerFrame::OriginalError { request_id, code }).await;
            }
        });
        Self { request_id, cancelled, requests, responses, task, length: None, next_offset: 0, awaiting_page: false }
    }

    pub(super) fn read(&mut self, offset: u64, length: u32) -> bool {
        if self.awaiting_page || self.length.and_then(|total| original_page_end(self.next_offset, total, offset, length)).is_none() {
            return false;
        }
        if self.requests.try_send(PageRequest { offset, length }).is_err() { return false; }
        self.awaiting_page = true;
        true
    }

    pub(super) async fn next(&mut self) -> Option<ServerFrame> {
        let result = tokio::select! {
            biased;
            item = self.responses.recv() => item,
            _ = &mut self.task => self.responses.recv().await,
        };
        match &result {
            Some(ServerFrame::OriginalOpened { length, .. }) => self.length = Some(*length),
            Some(ServerFrame::OriginalPage { offset, bytes, .. }) => {
                self.next_offset = offset + bytes.len() as u64;
                self.awaiting_page = false;
            }
            _ => {}
        }
        result
    }

    pub(super) fn finished(&self, response: &ServerFrame) -> bool {
        matches!(response, ServerFrame::OriginalClosed { .. } | ServerFrame::OriginalMissing { .. } | ServerFrame::OriginalError { .. })
            || matches!(response, ServerFrame::OriginalOpened { .. } | ServerFrame::OriginalPage { .. }) && self.length == Some(self.next_offset)
    }
}

impl Drop for DocumentOriginalWork<'_> {
    fn drop(&mut self) { self.cancelled.store(true, Ordering::Release); }
}

async fn serve_original(
    state: &HubState,
    live: &SocketLiveLeaseV1,
    request_id: u64,
    expected: ArtifactFrontier,
    link: String,
    control: OriginalControl,
    mut requests: mpsc::Receiver<PageRequest>,
    reply: &mpsc::Sender<ServerFrame>,
) -> Result<(), AuthorityError> {
    let context = OperationContext::stall_bounded(DOCUMENT_CHECK_IN_STALL_BOUND_MS, AuthorityLimits::maximum(), &control)?;
    let Some(proof) = query_session_original(state, live, &expected, &link, control.0.clone(), &context).await? else {
        let _ = reply.send(ServerFrame::OriginalMissing { request_id, link_known: false }).await;
        return Ok(());
    };
    let ArtifactOriginalQueryResult::Available(hash) = proof.result else {
        drop(proof);
        let _ = reply.send(ServerFrame::OriginalMissing { request_id, link_known: true }).await;
        return Ok(());
    };
    let mut last_verified = None;
    let Some(mut source) = proof.open_payload(state, &context, |verified_bytes, total_bytes| {
        if last_verified != Some(verified_bytes) {
            last_verified = Some(verified_bytes);
            let _ = reply.try_send(ServerFrame::OriginalProgress { request_id, verified_bytes, total_bytes });
        }
    }).await? else { return Err(AuthorityError::BlobIntegrity("document original proof")); };
    let length = source.length();
    if length == 0 {
        source.close().await.map_err(|error| AuthorityError::Store(error.to_string()))?;
        let _ = reply.send(ServerFrame::OriginalOpened { request_id, length, hash }).await;
        return Ok(());
    }
    if reply.send(ServerFrame::OriginalOpened { request_id, length, hash }).await.is_err() { return Ok(()); }

    let idle = Duration::from_millis(DOCUMENT_CHECK_IN_STALL_BOUND_MS);
    while let Ok(Some(request)) = tokio::time::timeout(idle, requests.recv()).await {
        let bytes = read_original_bytes(&mut source, state, request, &context).await?;
        let frame = ServerFrame::OriginalPage { request_id, offset: request.offset, bytes };
        if request.offset + u64::from(request.length) == length {
            source.close().await.map_err(|error| AuthorityError::Store(error.to_string()))?;
            let _ = reply.send(frame).await;
            return Ok(());
        }
        if reply.send(frame).await.is_err() { return Ok(()); }
    }
    source.close().await.map_err(|error| AuthorityError::Store(error.to_string()))?;
    let _ = reply.send(ServerFrame::OriginalClosed { request_id }).await;
    Ok(())
}

async fn read_original_bytes(
    source: &mut crate::check_in::SessionOriginalSource<'_>,
    state: &HubState,
    request: PageRequest,
    context: &OperationContext<'_>,
) -> Result<Vec<u8>, AuthorityError> {
    let mut pages = source.read_page(state, request.offset, request.length, context).await?;
    let mut bytes = Vec::with_capacity(request.length as usize);
    for index in 0..pages.page_count() {
        bytes.extend_from_slice(pages.page(index).ok_or(AuthorityError::BlobIntegrity("document original page"))?);
    }
    while !pages.terminal_is_empty() {
        pages.close_step().map_err(|error| AuthorityError::Store(error.to_string()))?;
        semio_framework_async::yield_once().await;
    }
    context.checkpoint()?;
    if bytes.len() != request.length as usize { return Err(AuthorityError::BlobIntegrity("document original page extent")); }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Case { name: String, cursor: u64, total: u64, offset: u64, length: u32, max: usize, end: Option<u64> }

    #[test]
    fn original_pages_require_exact_contiguous_bounded_extents() {
        let cases: Vec<Case> = serde_json::from_str(include_str!("🔣️page-cursor.json")).expect("page cases");
        for case in cases {
            assert_eq!(super::ORIGINAL_PAGE_BYTES, case.max, "{}", case.name);
            assert_eq!(super::original_page_end(case.cursor, case.total, case.offset, case.length), case.end, "{}", case.name);
        }
    }
}
