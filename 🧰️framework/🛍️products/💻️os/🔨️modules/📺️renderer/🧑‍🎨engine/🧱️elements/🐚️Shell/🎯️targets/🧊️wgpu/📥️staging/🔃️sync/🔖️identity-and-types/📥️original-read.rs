//! 📥️ Reads one exact Hub original on mailbox readiness while the shell remains interactive.

use super::{CanvasOriginalWake, ShellDetached, ShellSyncOwner, store_sync, wake_canvas_original};
use semio_framework::kernel::document_original::DOCUMENT_ORIGINAL_PAGE_BYTES;
use std::future::{Future, poll_fn};
use std::task::Poll;
use store_sync::os_spr::ServerFrame;
use store_sync::sync::OriginalRequest;

struct CanvasOriginalDiagnostic { request: u64, instance: u32, generation: u64, owner: String, document: String, link: String, selector: String, source: String }

impl CanvasOriginalDiagnostic {
    fn capture(enabled: bool, request: u64, owner: &ShellSyncOwner, document: &str, surface: Option<&str>, link: &str, source: &str) -> Option<Self> {
        if !enabled { return None; }
        let instance = owner.instance_id.to_le_bytes();
        let generation = owner.binding_generation.to_le_bytes();
        Some(Self { request, instance: owner.instance_id, generation: owner.binding_generation,
            owner: diagnostic_digest(&[b"canvas-original-owner/v1",owner.plugin_id.as_bytes(),&instance,&generation,owner.actor_uri.as_bytes(),owner.document_key.as_bytes()]),
            document: diagnostic_digest(&[b"canvas-original-document/v1",document.as_bytes()]), link: diagnostic_digest(&[b"canvas-original-link/v1",link.as_bytes()]),
            selector: diagnostic_digest(&[b"canvas-original-selector/v1",surface.unwrap_or("").as_bytes(),link.as_bytes(),source.as_bytes()]), source: source.to_owned() })
    }
    fn line(&self, stage: &str, range: Option<(u64,u64)>, socket: Option<[u8; 32]>) -> String {
        let mut suffix = range.map_or_else(String::new, |(offset,length)| format!(" offset={offset} length={length}"));
        if let Some(socket) = socket { use std::fmt::Write; suffix.push_str(" socket="); for byte in socket { let _ = write!(suffix, "{byte:02x}"); } }
        format!("[TRACE] canvas-original stage={stage} request={} instance={} generation={} owner={} document={} link={} selector={} source={}{}", self.request,self.instance,self.generation,self.owner,self.document,self.link,self.selector,self.source,suffix)
    }
    fn emit(&self, stage: &str, range: Option<(u64,u64)>, socket: Option<[u8; 32]>) {
        if semio_framework_job::runtime_diagnostics_enabled() { semio_renderer_wgpu_host_base::log_debug_diagnostic(&self.line(stage,range,socket)); }
    }
}
fn diagnostic_digest(parts: &[&[u8]]) -> String {
    let mut hash = semio_framework_hash::Hasher::new();
    for part in parts { hash.update(&(part.len() as u64).to_le_bytes()); hash.update(part); }
    hash.finalize().to_hex().to_string()
}

pub(super) struct CanvasOriginalRead {
    cancel: Option<tokio::sync::oneshot::Sender<()>>,
    answer: ShellDetached<Option<Vec<u8>>>,
}

impl CanvasOriginalRead {
    pub(super) fn start(request: OriginalRequest, owner: &ShellSyncOwner, document: &str, surface: Option<&str>, link: &str, selector_hash: &str, maximum_bytes: u64, wake: CanvasOriginalWake) -> Option<Self> {
        let expected = parse_hash(selector_hash)?;
        let diagnostic = CanvasOriginalDiagnostic::capture(semio_framework_job::runtime_diagnostics_enabled(),request.id(),owner,document,surface,link,selector_hash);
        if let Some(trace) = &diagnostic { trace.emit("open", None, None); }
        let (cancel, canceled) = tokio::sync::oneshot::channel();
        let answer = ShellDetached::spawn_with_completion(
            read_original(request, expected, maximum_bytes, canceled, diagnostic),
            move || wake_canvas_original(wake),
        );
        Some(Self { cancel: Some(cancel), answer })
    }

    /// 🛑️ Cancels the body and keeps the response owner until the actor releases its route.
    pub(super) fn cancel(&mut self) {
        if let Some(cancel) = self.cancel.take() { let _ = cancel.send(()); }
    }

    pub(super) fn is_ready(&self) -> bool {
        self.answer.is_ready()
    }

    pub(super) fn take(&self) -> Option<Option<Vec<u8>>> {
        self.answer.take()
    }
}

fn parse_hash(hash: &str) -> Option<[u8; 32]> {
    let digits = hash.strip_prefix("blake3:")?;
    let mut hash = [0; 32];
    if digits.len() != 2 * hash.len() {
        return None;
    }
    for (byte, pair) in hash.iter_mut().zip(digits.as_bytes().chunks_exact(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(hash)
}

async fn read_original(
    mut request: OriginalRequest,
    expected: [u8; 32],
    maximum_bytes: u64,
    canceled: tokio::sync::oneshot::Receiver<()>,
    diagnostic: Option<CanvasOriginalDiagnostic>,
) -> Option<Vec<u8>> {
    let mut canceled = std::pin::pin!(canceled);
    let mut result = {
        let mut transfer = std::pin::pin!(read_exact_body(&mut request, expected, maximum_bytes, diagnostic.as_ref()));
        poll_fn(|cx| {
            if canceled.as_mut().poll(cx).is_ready() {
                Poll::Ready(None)
            } else {
                transfer.as_mut().poll(cx)
            }
        }).await
    };
    request.cancel().ok()?;
    loop {
        let frame = {
            let mut next = std::pin::pin!(request.next());
            poll_fn(|cx| {
                if result.is_some() && canceled.as_mut().poll(cx).is_ready() {
                    result = None;
                }
                next.as_mut().poll(cx)
            }).await
        };
        match frame {
            Some(ServerFrame::OriginalClosed { .. }) => { if let Some(trace) = &diagnostic { trace.emit(if result.is_some() { "closed-verified" } else { "closed-unverified" },None,request.socket_witness()); } return result; },
            Some(ServerFrame::OriginalMissing { .. } | ServerFrame::OriginalError { .. }) | None => return None,
            Some(_) => {}
        }
    }
}

async fn next_content_frame(request: &mut OriginalRequest) -> Option<ServerFrame> {
    loop {
        match request.next().await? {
            ServerFrame::OriginalProgress { .. } => {}
            frame => return Some(frame),
        }
    }
}

async fn read_exact_body(request: &mut OriginalRequest, expected: [u8; 32], maximum_bytes: u64, diagnostic: Option<&CanvasOriginalDiagnostic>) -> Option<Vec<u8>> {
    let ServerFrame::OriginalOpened { length, hash, .. } = next_content_frame(request).await? else { return None };
    if length == 0 || length > maximum_bytes || hash != expected {
        return None;
    }
    if let Some(trace) = diagnostic { trace.emit("opened",Some((0,length)),request.socket_witness()); }
    let total = usize::try_from(length).ok()?;
    let mut body = Vec::new();
    body.try_reserve_exact(total).ok()?;
    let mut digest = semio_framework_hash::Hasher::new();
    while body.len() < total {
        let start = body.len();
        let count = (total - start).min(DOCUMENT_ORIGINAL_PAGE_BYTES as usize);
        request.read_when_ready(start as u64, count as u32).await.ok()?;
        let ServerFrame::OriginalPage { offset, bytes, .. } = next_content_frame(request).await? else { return None };
        if offset != start as u64 || bytes.len() != count {
            return None;
        }
        if let Some(trace) = diagnostic { trace.emit("page",Some((offset,bytes.len() as u64)),request.socket_witness()); }
        digest.update(&bytes);
        body.extend_from_slice(&bytes);
    }
    if digest.finalize().as_bytes() != &expected { return None; }
    if let Some(trace) = diagnostic { trace.emit("verified",Some((0,length)),request.socket_witness()); }
    Some(body)
}


#[cfg(test)]
mod diagnostic_tests {
    use super::*;
    #[test]
    fn original_diagnostic_is_opt_in_bounded_and_hides_owner_payload() {
        let law: serde_json::Value = serde_json::from_str(include_str!("📦️original-diagnostic.json")).unwrap();
        let owner = super::super::ShellSyncOwner { plugin_id: law["plugin"].as_str().unwrap().into(), app_id: law["app"].as_str().unwrap().into(), instance_id: law["instance"].as_u64().unwrap() as u32, binding_generation: law["generation"].as_u64().unwrap(), actor_uri: law["actor"].as_str().unwrap().into(), document_key: law["document"].as_str().unwrap().into() };
        let make = |enabled| CanvasOriginalDiagnostic::capture(enabled, law["request"].as_u64().unwrap(), &owner, law["document"].as_str().unwrap(), Some(law["surface"].as_str().unwrap()), law["link"].as_str().unwrap(), law["source"].as_str().unwrap());
        assert!(make(false).is_none());
        let observation = make(true).unwrap();
        assert_eq!(observation.selector, law["selectorDigest"].as_str().unwrap());
        assert_eq!(observation.document, law["documentDigest"].as_str().unwrap());
        assert_eq!(observation.link, law["linkDigest"].as_str().unwrap());
        let line = observation.line("page", Some((law["offset"].as_u64().unwrap(),law["length"].as_u64().unwrap())), None);
        assert!(line.contains("request=17") && line.contains("generation=2") && line.contains("offset=1024 length=512"));
        assert!(!line.contains("actor://private") && !line.contains("private-document") && !line.contains("image-1"));
        let mut other = owner.clone(); other.binding_generation += 1;
        let different = CanvasOriginalDiagnostic::capture(true, 17, &other, "private-document", Some("layout-a"), "image-1", law["source"].as_str().unwrap()).unwrap();
        assert_ne!(observation.owner, different.owner);
    }
}
