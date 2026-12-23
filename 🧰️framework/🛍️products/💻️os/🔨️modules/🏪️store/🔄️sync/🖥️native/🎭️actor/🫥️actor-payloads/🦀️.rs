//! 🫥️ The referenced payloads of one hub document: a batch too large for the hub's log waits until its payload blobs
//! are stored over HTTP, and a frame that carries references waits, with every later frame of the document, until its
//! blobs are fetched and verified. See [`super`].

use super::*;
use semio_os_spr::payload_reference::{payload_reference, reference_payloads, restore_payload, PayloadReference, PAYLOAD_SLOTS};
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::io::Read;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// 🚚️ Bytes one read moves between two looks at the cancellation flag.
const PAYLOAD_PAGE_BYTES: usize = 65_536;
/// ⏱️ How long one socket read or write of a blob may stall.
const PAYLOAD_STALL: Duration = Duration::from_secs(30);

/// 📊️ The bytes a transfer has moved, and whether a person or the actor cancelled it.
#[derive(Debug, Default)]
pub struct PayloadMeter {
    moved: AtomicU64,
    finished: AtomicU64,
    cancelled: AtomicBool,
}

impl PayloadMeter {
    /// ➕️ Counts `bytes`; refuses once cancelled.
    pub fn advance(&self, bytes: usize) -> Result<(), PayloadTransferFault> {
        self.moved.fetch_add(bytes as u64, Ordering::Relaxed);
        if self.cancelled.load(Ordering::Relaxed) { Err(PayloadTransferFault::Cancelled) } else { Ok(()) }
    }

    /// 📏️ The bytes moved so far.
    pub fn moved(&self) -> u64 {
        self.moved.load(Ordering::Relaxed)
    }

    /// ✅️ Counts one blob as moved and passes its result on.
    fn finish<T>(&self, result: Result<T, PayloadTransferFault>) -> Result<T, PayloadTransferFault> {
        self.finished.fetch_add(u64::from(result.is_ok()), Ordering::Relaxed);
        result
    }

    /// 🛑️ Stops the transfer at its next page.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// ⛔️ Why a payload blob could not be moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadTransferFault {
    Cancelled,
    Unreachable,
    Refused,
    Absent,
    Damaged,
}

impl PayloadTransferFault {
    /// 🏷️ The stable fault code a shell localizes.
    pub fn code(self) -> &'static str {
        match self {
            Self::Cancelled => "payloadTransferCancelled",
            Self::Unreachable => "payloadTransferUnreachable",
            Self::Refused => "payloadTransferRefused",
            Self::Absent => "payloadBlobAbsent",
            Self::Damaged => "payloadBlobDamaged",
        }
    }
}

/// 🚪️ The blocking blob lane of one hub; runs on the actor pool's I/O lane.
pub trait HubPayloadTransport: Send + Sync {
    /// ⬆️ Stores `bytes` at `url` unless the hub already holds them; returns only once the hub acknowledged.
    fn put(&self, url: &str, bearer: &str, bytes: &[u8], meter: &PayloadMeter) -> Result<(), PayloadTransferFault>;
    /// ⬇️ Reads at most `length + 1` bytes of the blob at `url`; the caller verifies them.
    fn get(&self, url: &str, bearer: &str, length: u64, meter: &PayloadMeter) -> Result<Vec<u8>, PayloadTransferFault>;
}

/// 🌐️ The HTTP lane over `ureq`.
pub struct UreqPayloadTransport;

struct Metered<'a> {
    bytes: &'a [u8],
    meter: &'a PayloadMeter,
}

impl Read for Metered<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let count = buffer.len().min(self.bytes.len()).min(PAYLOAD_PAGE_BYTES);
        self.meter.advance(count).map_err(|_| std::io::Error::other("cancelled"))?;
        buffer[..count].copy_from_slice(&self.bytes[..count]);
        self.bytes = &self.bytes[count..];
        Ok(count)
    }
}

impl UreqPayloadTransport {
    fn request(method: &str, url: &str, bearer: &str) -> ureq::Request {
        ureq::AgentBuilder::new().timeout_connect(PAYLOAD_STALL).timeout_read(PAYLOAD_STALL).timeout_write(PAYLOAD_STALL).build().request(method, url).set("Authorization", &format!("Bearer {bearer}"))
    }

    fn fault(error: ureq::Error, meter: &PayloadMeter) -> PayloadTransferFault {
        if meter.cancelled.load(Ordering::Relaxed) {
            return PayloadTransferFault::Cancelled;
        }
        match error {
            ureq::Error::Status(404, _) => PayloadTransferFault::Absent,
            ureq::Error::Status(_, _) => PayloadTransferFault::Refused,
            ureq::Error::Transport(_) => PayloadTransferFault::Unreachable,
        }
    }
}

impl HubPayloadTransport for UreqPayloadTransport {
    fn put(&self, url: &str, bearer: &str, bytes: &[u8], meter: &PayloadMeter) -> Result<(), PayloadTransferFault> {
        match Self::request("HEAD", url, bearer).call() {
            Ok(_) => return meter.advance(bytes.len()),
            Err(ureq::Error::Status(404, _)) => {}
            Err(error) => return Err(Self::fault(error, meter)),
        }
        Self::request("PUT", url, bearer)
            .set("Content-Type", "application/octet-stream")
            .set("Content-Length", &bytes.len().to_string())
            .send(Metered { bytes, meter })
            .map(|_| ())
            .map_err(|error| Self::fault(error, meter))
    }

    fn get(&self, url: &str, bearer: &str, length: u64, meter: &PayloadMeter) -> Result<Vec<u8>, PayloadTransferFault> {
        let mut reader = Self::request("GET", url, bearer).call().map_err(|error| Self::fault(error, meter))?.into_reader().take(length + 1);
        let mut bytes = Vec::new();
        let mut page = vec![0; PAYLOAD_PAGE_BYTES];
        loop {
            let count = reader.read(&mut page).map_err(|_| PayloadTransferFault::Unreachable)?;
            if count == 0 {
                return Ok(bytes);
            }
            meter.advance(count)?;
            bytes.extend_from_slice(&page[..count]);
        }
    }
}

type Fetched = HashMap<[u8; 32], Vec<u8>>;

/// 🧵️ One transfer on the I/O lane, moving its blobs in order.
struct PayloadJob<T> {
    meter: Arc<PayloadMeter>,
    count: usize,
    result: Pin<Box<dyn Future<Output = Result<T, PayloadTransferFault>> + Send>>,
}

impl<T> Drop for PayloadJob<T> {
    fn drop(&mut self) {
        self.meter.cancel();
    }
}

impl<T> PayloadJob<T> {
    fn poll(&mut self, readiness: Option<&Arc<dyn Fn() + Send + Sync>>) -> Option<Result<T, PayloadTransferFault>> {
        let waker = readiness.map_or_else(|| std::task::Waker::noop().clone(), |readiness| std::task::Waker::from(Arc::new(ArtifactReadinessWake(readiness.clone()))));
        match self.result.as_mut().poll(&mut std::task::Context::from_waker(&waker)) {
            std::task::Poll::Ready(result) => Some(result),
            std::task::Poll::Pending => None,
        }
    }

    fn status(&self, paused: bool) -> BlobUploadStatus {
        BlobUploadStatus { completed: self.meter.finished.load(Ordering::Relaxed) as usize, total: self.count, sent_bytes: self.meter.moved(), paused, fault: None }
    }
}

/// 🗃️ Both directions of one document's payload transfers.
pub(super) struct PayloadTransfers {
    transport: Arc<dyn HubPayloadTransport>,
    /// ⏸️ A batch waits in the outbox for its payload blobs.
    awaiting_upload: bool,
    upload: Option<PayloadJob<Vec<[u8; 32]>>>,
    stored: HashSet<[u8; 32]>,
    frames: VecDeque<ServerFrame>,
    download: Option<PayloadJob<Fetched>>,
    fault: Option<PayloadTransferFault>,
}

impl Default for PayloadTransfers {
    fn default() -> Self {
        Self { transport: Arc::new(UreqPayloadTransport), awaiting_upload: false, upload: None, stored: HashSet::new(), frames: VecDeque::new(), download: None, fault: None }
    }
}

fn frame_envelopes(frame: &mut ServerFrame) -> Vec<&mut MutationEnvelope> {
    match frame {
        ServerFrame::Commands { envelopes, .. } => envelopes.iter_mut().collect(),
        ServerFrame::Ack { stages, .. } => stages
            .iter_mut()
            .filter_map(|stage| match stage {
                AckStage::Applied { outcome } => match outcome.as_mut() {
                    ApplyOutcome::Transformed { envelope } => Some(envelope.as_mut()),
                    _ => None,
                },
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

impl ArtifactActor {
    //#region 🔖️Payloads
    /// 🔌️ Replaces the blob lane, for another HTTP stack or a test hub.
    pub fn set_payload_transport(&mut self, transport: Arc<dyn HubPayloadTransport>) {
        self.payloads.transport = transport;
    }

    fn payload_lane(&self) -> Option<(String, String)> {
        let base = self.hub_base_url.as_deref()?.trim_end_matches('/');
        let credential = self.credential.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone()?;
        if credential.hub_origin().trim_end_matches('/') != base {
            return None;
        }
        Some((format!("{base}/spaces/{}/blobs/", self.hub_space_id.as_deref()?), credential.capability().ok()?.to_string()))
    }

    fn start_payload_job<T: Send + 'static>(&self, count: usize, run: impl FnOnce(&dyn HubPayloadTransport, &PayloadMeter) -> Result<T, PayloadTransferFault> + Send + 'static) -> PayloadJob<T> {
        let meter = Arc::new(PayloadMeter::default());
        let (sender, receiver) = semio_framework_async_sync::oneshot::channel();
        let (transport, job_meter) = (self.payloads.transport.clone(), meter.clone());
        self.pool.submit_at(self.pool.now_ms(), semio_framework_async::Lane::Io, Box::new(move || {
            let _ = sender.send(run(transport.as_ref(), &job_meter));
        }));
        PayloadJob { meter, count, result: Box::pin(async move { receiver.await.unwrap_or(Err(PayloadTransferFault::Unreachable)) }) }
    }

    /// ✂️ References the large payloads of a batch about to be sent; `true` while the batch must wait for their blobs.
    pub(super) fn defer_for_payloads(&mut self, wire_envelopes: &mut [MutationEnvelope]) -> bool {
        let pending: Vec<(PayloadReference, Vec<u8>)> = reference_payloads(wire_envelopes).into_iter().filter(|(reference, _)| !self.payloads.stored.contains(&reference.hash)).collect();
        if pending.is_empty() {
            return false;
        }
        self.payloads.awaiting_upload = true;
        if self.payloads.upload.is_none() && !self.upload_paused && self.payloads.fault.is_none() {
            match self.payload_lane() {
                Some((prefix, bearer)) => {
                    self.payloads.upload = Some(self.start_payload_job(pending.len(), move |transport, meter| {
                        pending.iter().map(|(reference, bytes)| meter.finish(transport.put(&format!("{prefix}{}", reference.address()), &bearer, bytes, meter).map(|()| reference.hash))).collect()
                    }));
                }
                None => self.fail_payloads(PayloadTransferFault::Refused),
            }
        }
        true
    }

    /// ⏸️ Whether an earlier batch still waits for its payload blobs.
    pub(super) fn awaits_payload_upload(&self) -> bool {
        self.payloads.awaiting_upload
    }

    /// 📥️ Keeps a frame back when it carries references, or when an earlier one of the document still waits.
    pub(super) fn hold_for_payloads(&mut self, mut frame: ServerFrame) -> Option<ServerFrame> {
        let ordered = matches!(frame, ServerFrame::Commands { .. } | ServerFrame::Ack { .. } | ServerFrame::RebootstrapRequired { .. } | ServerFrame::ArtifactBootstrapChunk { .. } | ServerFrame::ArtifactBootstrapDone { .. });
        if !ordered || (self.payloads.frames.is_empty() && self.missing_payloads(&mut frame).is_empty()) {
            return Some(frame);
        }
        self.payloads.frames.push_back(frame);
        self.start_payload_download();
        None
    }

    fn missing_payloads(&self, frame: &mut ServerFrame) -> Vec<PayloadReference> {
        let mut missing: Vec<PayloadReference> = Vec::new();
        let echoes = matches!(frame, ServerFrame::Commands { .. });
        for envelope in frame_envelopes(frame) {
            if echoes && self.applied_op_ids.contains(&envelope.mutation_id.0) {
                continue;
            }
            for slot in PAYLOAD_SLOTS {
                match payload_reference(envelope, slot) {
                    Ok(Some(reference)) if !missing.contains(&reference) => missing.push(reference),
                    _ => {}
                }
            }
        }
        missing
    }

    fn start_payload_download(&mut self) {
        if self.payloads.download.is_some() || self.upload_paused || self.payloads.fault.is_some() {
            return;
        }
        let Some(mut frame) = self.payloads.frames.pop_front() else { return };
        let missing = self.missing_payloads(&mut frame);
        self.payloads.frames.push_front(frame);
        if missing.is_empty() {
            return;
        }
        let Some((prefix, bearer)) = self.payload_lane() else { return self.fail_payloads(PayloadTransferFault::Refused) };
        self.payloads.download = Some(self.start_payload_job(missing.len(), move |transport, meter| {
            missing.iter().map(|reference| meter.finish(transport.get(&format!("{prefix}{}", reference.address()), &bearer, reference.length, meter).map(|bytes| (reference.hash, bytes)))).collect()
        }));
    }

    fn fail_payloads(&mut self, fault: PayloadTransferFault) {
        if fault == PayloadTransferFault::Cancelled || self.payloads.fault.is_some() {
            return;
        }
        self.payloads.fault = Some(fault);
        self.emit(ArtifactEvent::Conflict(MutationMessage { level: semio_framework_diagnostic::Severity::Warning, code: semio_framework_diagnostic::FaultCode::new(fault.code()), message: "a large edit could not be transferred; it is kept and can be resumed".into(), target: vec![self.document_id.clone()], op_index: None }));
    }

    /// 👣️ Collects a finished transfer, sends the batch that waited and applies the frames that can now be applied.
    pub(super) async fn advance_payloads(&mut self) {
        let readiness = self.readiness.clone();
        if let Some(result) = self.payloads.upload.as_mut().and_then(|job| job.poll(readiness.as_ref())) {
            self.payloads.upload = None;
            match result {
                Ok(stored) => {
                    self.payloads.stored.extend(stored);
                    self.payloads.awaiting_upload = false;
                    self.flush_outbox().await;
                }
                Err(fault) => self.fail_payloads(fault),
            }
            self.emit_status_if_changed().await;
        }
        if let Some(result) = self.payloads.download.as_mut().and_then(|job| job.poll(readiness.as_ref())) {
            self.payloads.download = None;
            match result {
                Ok(fetched) => self.apply_waiting_frames(fetched).await,
                Err(fault) => self.fail_payloads(fault),
            }
            self.emit_status_if_changed().await;
        }
    }

    async fn apply_waiting_frames(&mut self, fetched: Fetched) {
        while let Some(mut frame) = self.payloads.frames.pop_front() {
            for envelope in frame_envelopes(&mut frame) {
                for slot in PAYLOAD_SLOTS {
                    let Ok(Some(reference)) = payload_reference(envelope, slot) else { continue };
                    let Some(bytes) = fetched.get(&reference.hash) else { continue };
                    if restore_payload(envelope, slot, bytes).is_err() {
                        self.payloads.frames.push_front(frame);
                        return self.fail_payloads(PayloadTransferFault::Damaged);
                    }
                }
            }
            if !self.missing_payloads(&mut frame).is_empty() {
                self.payloads.frames.push_front(frame);
                return self.start_payload_download();
            }
            self.apply_hub_frame(frame).await;
        }
    }

    /// 📊️ The upload a waiting batch needs, `None` while none waits.
    pub(super) fn payload_upload_status(&self) -> Option<BlobUploadStatus> {
        if !self.payloads.awaiting_upload {
            return None;
        }
        let fault = self.payloads.fault.map(|fault| fault.code().to_string());
        Some(match &self.payloads.upload {
            Some(job) => BlobUploadStatus { fault, ..job.status(self.upload_paused) },
            None => BlobUploadStatus { completed: 0, total: 0, sent_bytes: 0, paused: self.upload_paused, fault },
        })
    }

    /// 📊️ The download waiting frames need, `None` while none waits.
    pub(super) fn payload_download_status(&self) -> Option<BlobUploadStatus> {
        if self.payloads.frames.is_empty() {
            return None;
        }
        let fault = self.payloads.fault.map(|fault| fault.code().to_string());
        Some(match &self.payloads.download {
            Some(job) => BlobUploadStatus { fault, ..job.status(self.upload_paused) },
            None => BlobUploadStatus { completed: 0, total: 0, sent_bytes: 0, paused: self.upload_paused, fault },
        })
    }

    /// 🛑️ A person cancelled: both transfers stop at their next page; the edit stays queued and the frames stay held.
    pub(super) fn cancel_payload_jobs(&mut self) {
        self.payloads.upload = None;
        self.payloads.download = None;
    }

    /// ⏯️ Forgets a fault and restarts what waits.
    pub(super) async fn resume_payload_jobs(&mut self) {
        self.payloads.fault = None;
        if self.payloads.awaiting_upload && self.payloads.upload.is_none() {
            self.payloads.awaiting_upload = false;
            self.flush_outbox().await;
        }
        if self.payloads.download.is_none() {
            self.apply_waiting_frames(Fetched::new()).await;
        }
    }

    /// 🔌️ A new or lost socket: held frames are dropped, because the hub replays them from the unadvanced frontier.
    pub(super) fn drop_payload_frames(&mut self) {
        self.payloads.frames.clear();
        self.payloads.download = None;
        self.payloads.awaiting_upload &= self.payloads.upload.is_some();
        self.payloads.fault = None;
    }

    /// 📭️ The hub lacks blobs it was said to hold: they are stored again.
    pub(super) fn forget_stored_payloads(&mut self) {
        self.payloads.stored.clear();
    }
    //#endregion 🔖️Payloads
}
