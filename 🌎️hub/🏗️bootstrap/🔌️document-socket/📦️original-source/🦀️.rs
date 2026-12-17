//! 📦️ Delivers one bounded original source over its owning document socket.

use std::{sync::{Arc, Weak, atomic::{AtomicBool, Ordering}}, time::Duration};

use directory::os_directory::ArtifactFrontier;
use directory::os_store::serialization::ArtifactOriginalQueryResult;
use protocol::{OriginalErrorCode, ServerFrame, ORIGINAL_PAGE_BYTES};
use semio_hub_artifact_authority::{AuthorityError, AuthorityLimits, AuthorityOperationControl, AuthorityProgress, OperationContext};
use semio_hub_artifact_checkin::DOCUMENT_CHECK_IN_STALL_BOUND_MS;
use semio_hub_ledgers::socket_grants::SocketLiveLeaseV1;
use semio_hub_state::HubState;
use tokio::sync::{mpsc, Notify};

use crate::check_in::{SessionOriginalBinding, query_session_original};

pub(super) struct OriginalControl(pub(super) Arc<AtomicBool>);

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

#[derive(Default)]
struct OriginalReadPosition {
    next_offset: u64,
    completed_passes: u8,
}

impl OriginalReadPosition {
    fn page_end(&self, total: u64, offset: u64, length: u32) -> Option<u64> {
        (self.completed_passes < 2).then_some(())?;
        original_page_end(self.next_offset, total, offset, length)
    }

    fn observe(&mut self, total: u64, offset: u64, length: u32) -> Option<u64> {
        let end = self.page_end(total, offset, length)?;
        if end == total {
            self.completed_passes += 1;
            self.next_offset = 0;
        } else {
            self.next_offset = end;
        }
        Some(end)
    }

    fn finished(&self) -> bool { self.completed_passes == 2 }
}

pub(super) struct DocumentOriginalResponse {
    pub frame: ServerFrame,
    pub authority: Option<Arc<SessionOriginalBinding>>,
}

impl DocumentOriginalResponse {
    pub(super) fn fenced(frame: ServerFrame, binding: &Arc<SessionOriginalBinding>) -> Self {
        Self { frame, authority: Some(binding.clone()) }
    }
}

fn original_terminal(request_id: u64, cancelled: bool, outcome: Result<Option<(bool, Arc<SessionOriginalBinding>)>, AuthorityError>) -> DocumentOriginalResponse {
    match outcome {
        Ok(Some((link_known, binding))) if !cancelled =>
            DocumentOriginalResponse::fenced(ServerFrame::OriginalMissing { request_id, link_known }, &binding),
        Ok(_) | Err(AuthorityError::Cancelled) if cancelled =>
            DocumentOriginalResponse { frame: ServerFrame::OriginalClosed { request_id }, authority: None },
        Ok(_) => DocumentOriginalResponse { frame: ServerFrame::OriginalClosed { request_id }, authority: None },
        Err(error) => {
            let code = match error {
                AuthorityError::InvalidFrontier => OriginalErrorCode::StaleFrontier,
                AuthorityError::BlobIntegrity(_) => OriginalErrorCode::Corrupt,
                AuthorityError::Cancelled => OriginalErrorCode::Canceled,
                _ => OriginalErrorCode::Unavailable,
            };
            DocumentOriginalResponse { frame: ServerFrame::OriginalError { request_id, code }, authority: None }
        }
    }
}

pub(super) struct DocumentOriginalWork {
    pub request_id: u64,
    cancelled: Arc<AtomicBool>,
    cancel_wake: Arc<Notify>,
    requests: mpsc::Sender<PageRequest>,
    responses: mpsc::Receiver<DocumentOriginalResponse>,
    _task: tokio::task::JoinHandle<()>,
    length: Option<u64>,
    position: OriginalReadPosition,
    awaiting_page: bool,
    protocol_error: bool,
}

impl DocumentOriginalWork {
    pub(super) fn start(state: HubState, live: Weak<SocketLiveLeaseV1>, request_id: u64, expected: ArtifactFrontier, link: String, socket_witness: Option<String>) -> Self {
        let cancelled = Arc::new(AtomicBool::new(false));
        let (requests, page_requests) = mpsc::channel(1);
        let (reply, responses) = mpsc::channel(2);
        let control = OriginalControl(cancelled.clone());
        let cancel_wake = Arc::new(Notify::new());
        let task_wake = cancel_wake.clone();
        let task_cancelled = cancelled.clone();
        let task = tokio::spawn(async move {
            let outcome = serve_original(&state, live, request_id, expected, link, socket_witness, control, task_wake, page_requests, &reply).await;
            let terminal = original_terminal(request_id, task_cancelled.load(Ordering::Acquire), outcome);
            let _ = reply.send(terminal).await;
        });
        Self { request_id, cancelled, cancel_wake, requests, responses, _task: task, length: None, position: OriginalReadPosition::default(), awaiting_page: false, protocol_error: false }
    }

    pub(super) fn cancel(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        self.cancel_wake.notify_one();
    }

    pub(super) fn is_cancelled(&self) -> bool { self.cancelled.load(Ordering::Acquire) }

    pub(super) fn read(&mut self, offset: u64, length: u32) -> bool {
        if self.is_cancelled() || self.awaiting_page || self.length.and_then(|total| self.position.page_end(total, offset, length)).is_none() {
            return false;
        }
        if self.requests.try_send(PageRequest { offset, length }).is_err() { return false; }
        self.awaiting_page = true;
        true
    }

    pub(super) async fn next(&mut self) -> Option<DocumentOriginalResponse> {
        loop {
            let mut result = self.responses.recv().await?;
            if self.is_cancelled() {
                match &result.frame {
                    ServerFrame::OriginalProgress { .. } | ServerFrame::OriginalOpened { .. } | ServerFrame::OriginalPage { .. } => continue,
                    ServerFrame::OriginalClosed { .. } | ServerFrame::OriginalMissing { .. } if self.protocol_error => {
                        let frame = ServerFrame::OriginalError { request_id: self.request_id, code: OriginalErrorCode::Corrupt };
                        result = DocumentOriginalResponse { frame, authority: None };
                    }
                    ServerFrame::OriginalMissing { .. } => result = DocumentOriginalResponse { frame: ServerFrame::OriginalClosed { request_id: self.request_id }, authority: None },
                    _ => {},
                }
            }
            match &result.frame {
                ServerFrame::OriginalOpened { length, .. } => self.length = Some(*length),
                ServerFrame::OriginalPage { offset, bytes, .. } => {
                    self.awaiting_page = false;
                    if self.length.and_then(|total| self.position.observe(total, *offset, bytes.len() as u32)).is_none() {
                        self.protocol_error = true;
                        self.cancel();
                        continue;
                    }
                }
                _ => {}
            }
            return Some(result);
        }
    }

    pub(super) fn finished(&self, response: &ServerFrame) -> bool {
        matches!(response, ServerFrame::OriginalClosed { .. } | ServerFrame::OriginalMissing { .. } | ServerFrame::OriginalError { .. })
    }
}

impl Drop for DocumentOriginalWork {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn diagnostic_digest(parts: &[&[u8]]) -> String {
    let mut hash = semio_framework_hash::Hasher::new();
    for part in parts { hash.update(&(part.len() as u64).to_le_bytes()); hash.update(part); }
    hash.finalize().to_hex()
}

pub(super) fn original_socket_witness(session: &str) -> String {
    directory::os_directory::io::binary::artifact_hash::hex_lower(&protocol::wire::original_socket_witness(session))
}

fn original_authorization_detail(frontier: &ArtifactFrontier, link: &str, hash: &[u8;32], length: u64, socket_witness: Option<&str>) -> String {
    let document = diagnostic_digest(&[b"canvas-original-document/v1",frontier.document_id.as_bytes()]);
    let link = diagnostic_digest(&[b"canvas-original-link/v1",link.as_bytes()]);
    let ordinal = frontier.head_edit_ordinal.to_le_bytes();
    let commit = frontier.last_commit_seq.to_le_bytes();
    let exact = diagnostic_digest(&[b"canvas-original-frontier/v1",frontier.document_id.as_bytes(),&ordinal,frontier.head_edit_id.as_bytes(),&commit,&frontier.chain_hash.0]);
    let source = directory::os_directory::io::binary::artifact_hash::hex_lower(hash);
    let socket = socket_witness.map_or_else(String::new, |value| format!(" socket={value}"));
    format!("document={document} link={link} frontier={exact} ordinal={} commit={} source=blake3:{source} length={length}{socket}",frontier.head_edit_ordinal,frontier.last_commit_seq)
}

async fn serve_original(
    state: &HubState,
    live: Weak<SocketLiveLeaseV1>,
    request_id: u64,
    expected: ArtifactFrontier,
    link: String,
    socket_witness: Option<String>,
    control: OriginalControl,
    cancel_wake: Arc<Notify>,
    mut requests: mpsc::Receiver<PageRequest>,
    reply: &mpsc::Sender<DocumentOriginalResponse>,
) -> Result<Option<(bool, Arc<SessionOriginalBinding>)>, AuthorityError> {
    let context = OperationContext::stall_bounded(DOCUMENT_CHECK_IN_STALL_BOUND_MS, AuthorityLimits::maximum(), &control)?;
    let proof = query_session_original(state, live, &expected, &link, control.0.clone(), &context).await?;
    let binding = proof.binding.clone();
    let Some(ArtifactOriginalQueryResult::Available(hash)) = proof.result else {
        return Ok(Some((proof.result.is_some(), binding)));
    };
    let mut last_verified = None;
    let Some(mut source) = proof.open_payload(state, &context, |verified_bytes, total_bytes| {
        if last_verified != Some(verified_bytes) {
            last_verified = Some(verified_bytes);
            let frame = ServerFrame::OriginalProgress { request_id, verified_bytes, total_bytes };
            let _ = reply.try_send(DocumentOriginalResponse::fenced(frame, &binding));
        }
    }).await? else { return Err(AuthorityError::BlobIntegrity("document original proof")); };
    let length = source.length();
    let outcome = async {
        if control.is_cancelled() { return Err(AuthorityError::Cancelled); }
        if semio_framework_trace::runtime_diagnostics_enabled() && state.tracer.enabled(semio_framework_trace::record::TraceLevel::Debug) {
            let mut record = semio_framework_trace::record::TraceRecord::new("server.document.original-authorized",semio_framework_trace::record::TraceOutcome::Ok);
            record.level = semio_framework_trace::record::TraceLevel::Debug;
            record.request_id = Some(request_id.to_string());
            record.detail = Some(original_authorization_detail(&expected,&link,&hash,length,socket_witness.as_deref()));
            state.tracer.emit(record);
        }
        let opened = DocumentOriginalResponse::fenced(ServerFrame::OriginalOpened { request_id, length, hash }, &binding);
        if reply.send(opened).await.is_err() || length == 0 { return Ok(()); }
        let idle = Duration::from_millis(DOCUMENT_CHECK_IN_STALL_BOUND_MS);
        let mut position = OriginalReadPosition::default();
        loop {
            if control.is_cancelled() { return Err(AuthorityError::Cancelled); }
            let request = tokio::select! {
                biased;
                _ = cancel_wake.notified() => return Err(AuthorityError::Cancelled),
                request = tokio::time::timeout(idle, requests.recv()) => match request {
                    Ok(Some(request)) => request,
                    _ => return Ok(()),
                },
            };
            position.observe(length, request.offset, request.length).ok_or(AuthorityError::BlobIntegrity("document original read position"))?;
            let bytes = read_original_bytes(&mut source, state, request, &context).await?;
            if control.is_cancelled() { return Err(AuthorityError::Cancelled); }
            let frame = DocumentOriginalResponse::fenced(ServerFrame::OriginalPage { request_id, offset: request.offset, bytes }, &binding);
            if reply.send(frame).await.is_err() || position.finished() { return Ok(()); }
        }
    }.await;
    source.close().await.map_err(|error| AuthorityError::Store(error.to_string()))?;
    outcome?;
    Ok(None)
}

async fn read_original_bytes(
    source: &mut crate::check_in::SessionOriginalSource,
    state: &HubState,
    request: PageRequest,
    context: &OperationContext<'_>,
) -> Result<Vec<u8>, AuthorityError> {
    let mut pages = source.read_page(state, request.offset, request.length, context).await?;
    let mut bytes = Vec::with_capacity(request.length as usize);
    let mut missing_page = false;
    for index in 0..pages.page_count() {
        if let Some(page) = pages.page(index) { bytes.extend_from_slice(page); }
        else { missing_page = true; break; }
    }
    while !pages.terminal_is_empty() {
        pages.close_step().map_err(|error| AuthorityError::Store(error.to_string()))?;
        semio_framework_async::yield_once().await;
    }
    if missing_page { return Err(AuthorityError::BlobIntegrity("document original page")); }
    context.checkpoint()?;
    if bytes.len() != request.length as usize { return Err(AuthorityError::BlobIntegrity("document original page extent")); }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    #[test]
    fn original_socket_witness_matches_independent_vectors() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔗️socket-witness/🔣️.json")).unwrap();
        for (session, expected) in law["sessions"].as_array().unwrap().iter().zip(law["digests"].as_array().unwrap()) {
            let session = session.as_str().unwrap();
            let digest = super::original_socket_witness(session);
            assert_eq!(digest, expected.as_str().unwrap());
            assert!(!digest.contains(session));
        }
        assert_ne!(super::original_socket_witness("socket-a"), super::original_socket_witness("socket-b"));
    }
    #[test]
    fn original_authorization_trace_correlates_without_private_identifiers() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/📦️original-diagnostic.json")).unwrap();
        let frontier = directory::os_directory::ArtifactFrontier { document_id: law["document"].as_str().unwrap().into(), head_edit_ordinal: law["frontierOrdinal"].as_u64().unwrap(), head_edit_id: law["frontierEdit"].as_str().unwrap().into(), last_commit_seq: law["frontierCommit"].as_u64().unwrap(), chain_hash: directory::os_directory::ArtifactHash([law["frontierChainByte"].as_u64().unwrap() as u8;32]) };
        let detail = super::original_authorization_detail(&frontier, law["link"].as_str().unwrap(), &[0xab;32], 512, None);
        assert!(detail.contains(law["documentDigest"].as_str().unwrap()));
        assert!(detail.contains(law["linkDigest"].as_str().unwrap()));
        assert!(detail.contains(law["frontierDigest"].as_str().unwrap()));
        assert!(detail.contains("ordinal=2") && detail.contains("commit=3") && detail.contains("length=512"));
        assert!(!detail.contains("private-document") && !detail.contains("image-1") && !detail.contains("edit-1"));
        let socket = super::original_socket_witness("socket-a");
        let traced = super::original_authorization_detail(&frontier, law["link"].as_str().unwrap(), &[0xab;32], 512, Some(&socket));
        assert!(traced.contains(&format!("socket={socket}")) && !traced.contains("socket-a"));
    }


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

    #[tokio::test]
    async fn cancellation_discards_stale_pages_and_preserves_terminal_failures() {
        use super::{DocumentOriginalResponse, DocumentOriginalWork, OriginalReadPosition};
        use protocol::{OriginalErrorCode, ServerFrame};
        use std::sync::{Arc, atomic::AtomicBool};
        use tokio::sync::{mpsc, Notify};
        fn work() -> (DocumentOriginalWork, mpsc::Sender<DocumentOriginalResponse>) {
            let (requests, _receive) = mpsc::channel(1);
            let (reply, responses) = mpsc::channel(4);
            let task = tokio::spawn(async {});
            (DocumentOriginalWork { request_id: 7, cancelled: Arc::new(AtomicBool::new(false)), cancel_wake: Arc::new(Notify::new()), requests, responses, _task: task, length: None, position: OriginalReadPosition::default(), awaiting_page: false, protocol_error: false }, reply)
        }
        let wrap = |frame| DocumentOriginalResponse { frame, authority: None };
        let (mut owner, reply) = work();
        assert!(reply.send(wrap(ServerFrame::OriginalOpened { request_id: 7, length: 3, hash: [3; 32] })).await.is_ok());
        assert!(reply.send(wrap(ServerFrame::OriginalPage { request_id: 7, offset: 0, bytes: vec![1, 2, 3] })).await.is_ok());
        assert!(reply.send(wrap(ServerFrame::OriginalClosed { request_id: 7 })).await.is_ok());
        owner.cancel(); owner.cancel();
        assert!(owner.is_cancelled());
        assert!(matches!(owner.next().await.unwrap().frame, ServerFrame::OriginalClosed { request_id: 7 }));
        let (mut owner, reply) = work();
        assert!(reply.send(wrap(ServerFrame::OriginalMissing { request_id: 7, link_known: true })).await.is_ok());
        owner.cancel();
        assert!(matches!(owner.next().await.unwrap().frame, ServerFrame::OriginalClosed { request_id: 7 }));
        let (mut owner, reply) = work();
        assert!(reply.send(wrap(ServerFrame::OriginalError { request_id: 7, code: OriginalErrorCode::Unavailable })).await.is_ok());
        owner.cancel();
        assert!(matches!(owner.next().await.unwrap().frame, ServerFrame::OriginalError { request_id: 7, code: OriginalErrorCode::Unavailable }));
    }

    #[tokio::test]
    async fn corrupt_page_waits_for_terminal_and_preserves_cleanup_failure() {
        use super::{DocumentOriginalResponse, DocumentOriginalWork, OriginalReadPosition};
        use protocol::{OriginalErrorCode, ServerFrame};
        use std::{sync::{Arc, atomic::AtomicBool}, time::Duration};
        use tokio::sync::{mpsc, Notify};
        fn work() -> (DocumentOriginalWork, mpsc::Sender<DocumentOriginalResponse>) {
            let (requests, _receive) = mpsc::channel(1);
            let (reply, responses) = mpsc::channel(4);
            let owner = DocumentOriginalWork { request_id: 7, cancelled: Arc::new(AtomicBool::new(false)), cancel_wake: Arc::new(Notify::new()), requests, responses, _task: tokio::spawn(async {}), length: Some(3), position: OriginalReadPosition::default(), awaiting_page: true, protocol_error: false };
            (owner, reply)
        }
        let wrap = |frame| DocumentOriginalResponse { frame, authority: None };
        let (mut owner, reply) = work();
        assert!(reply.send(wrap(ServerFrame::OriginalPage { request_id: 7, offset: 1, bytes: vec![1, 2, 3] })).await.is_ok());
        assert!(tokio::time::timeout(Duration::from_millis(20), owner.next()).await.is_err(), "a corrupt page cannot finish before worker cleanup");
        assert!(owner.is_cancelled());
        assert!(reply.send(wrap(ServerFrame::OriginalClosed { request_id: 7 })).await.is_ok());
        assert!(matches!(owner.next().await.unwrap().frame, ServerFrame::OriginalError { request_id: 7, code: OriginalErrorCode::Corrupt }));
        let (mut owner, reply) = work();
        assert!(reply.send(wrap(ServerFrame::OriginalPage { request_id: 7, offset: 1, bytes: vec![1, 2, 3] })).await.is_ok());
        assert!(reply.send(wrap(ServerFrame::OriginalError { request_id: 7, code: OriginalErrorCode::Unavailable })).await.is_ok());
        assert!(matches!(owner.next().await.unwrap().frame, ServerFrame::OriginalError { request_id: 7, code: OriginalErrorCode::Unavailable }), "a genuine cleanup failure is preserved");
    }

    #[tokio::test]
    async fn dropping_original_work_wakes_the_detached_worker() {
        use super::{DocumentOriginalResponse, DocumentOriginalWork, OriginalReadPosition};
        use std::{sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};
        use tokio::sync::{mpsc, oneshot, Notify};
        let cancelled = Arc::new(AtomicBool::new(false));
        let cancel_wake = Arc::new(Notify::new());
        let task_cancelled = cancelled.clone();
        let task_wake = cancel_wake.clone();
        let (finished, observed) = oneshot::channel();
        let task = tokio::spawn(async move {
            task_wake.notified().await;
            let _ = finished.send(task_cancelled.load(Ordering::Acquire));
        });
        let (requests, _receive) = mpsc::channel(1);
        let (_reply, responses) = mpsc::channel::<DocumentOriginalResponse>(1);
        let owner = DocumentOriginalWork { request_id: 7, cancelled, cancel_wake, requests, responses, _task: task, length: None, position: OriginalReadPosition::default(), awaiting_page: false, protocol_error: false };
        drop(owner);
        assert!(tokio::time::timeout(Duration::from_secs(2), observed).await.expect("detached worker woke").expect("detached worker completed"));
    }

    #[derive(Deserialize)]
    struct ReplayCase { offset: u64, length: u32, end: Option<u64>, passes: u8 }

    #[derive(Deserialize)]
    struct ReplayFixture { length: u64, cases: Vec<ReplayCase> }

    #[test]
    fn original_source_allows_one_complete_replay() {
        let fixture: ReplayFixture = serde_json::from_str(include_str!("🔣️source-replay.json")).expect("replay cases");
        let mut position = super::OriginalReadPosition::default();
        for case in fixture.cases {
            assert_eq!(position.observe(fixture.length, case.offset, case.length), case.end);
            assert_eq!(position.completed_passes, case.passes);
        }
        assert!(position.finished());
    }
}
