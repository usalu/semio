//! 📥️ Drives the native Save client through the existing controlled SPR media exchange.

use super::sink::{NativeDownloadSink, NativeMemorySink};
use semio_os_kernel::{AppCommand, AppDocumentIdentity, AppFrame, MediaExportHandleWire, MediaExportStateWire, pack_rt};
use semio_plugin::app::{MediaArtifactDescriptor, MediaWireFormat};
use semio_renderer_wgpu_contracts::ProgramFault;
use semio_framework_value::FromValue;
use std::{path::Path, time::{Duration, Instant}};

pub(super) const CHUNK: usize = semio_plugin::ArtifactOutputChunks::CHUNK_BYTES;
pub(super) const MAX_TOTAL: usize = semio_plugin::ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES;
pub(super) const MAX_DESCRIPTOR: usize = 4096;
const DECLINED: &str = "media-export.reference-required";

pub(super) struct NativeMediaFormat<'a> {
    pub port: &'a str,
    pub kind: &'a str,
    pub mime: &'a str,
    pub media_type: semio_framework::MediaType,
    pub reference: bool,
    pub variant: u32,
}

pub(super) struct NativeSaveSelection<'a> {
    pub instance: u32,
    pub port: &'a str,
    pub document: &'a str,
    pub revision: u64,
    pub generation: u64,
    pub variant: u32,
    pub window_id: Option<&'a str>,
    pub window_config_generation: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeSaveOutcome {
    Delivered,
    Cancelled,
    ReferenceRequired,
}

pub(super) enum NativeMediaRequestFault {
    Exchange(ProgramFault),
    Answer(ProgramFault),
}

impl NativeMediaRequestFault {
    pub(super) fn terminal_app_refusal(&self) -> bool {
        matches!(self, Self::Answer(error) if error.fault.as_ref().is_some_and(|fault|
            fault.origin == semio_framework::FaultOrigin::App && semio_framework::manifest::is_fault_notice_code(&fault.code.0)
        ))
    }

    fn program_fault(self, expose_app_notice: bool) -> ProgramFault {
        let trusted = expose_app_notice && self.terminal_app_refusal();
        let mut fault = match self { Self::Exchange(fault) | Self::Answer(fault) => fault };
        if !trusted { fault.fault = None; }
        fault
    }
}

impl From<NativeMediaRequestFault> for ProgramFault {
    fn from(error: NativeMediaRequestFault) -> Self { error.program_fault(false) }
}

pub(super) trait NativeMediaPeer {
    fn next_seq(&mut self) -> u64;
    async fn request(&mut self, command: AppCommand, sequence: u64) -> Result<AppFrame, NativeMediaRequestFault>;
    async fn current(&mut self, instance: u32) -> Result<AppDocumentIdentity, String>;
}

pub(super) enum SaveDestination<'a> {
    File(&'a Path),
    Zip { path: &'a Path, member: &'a str },
    Memory { maximum: usize, output: &'a mut Option<Vec<u8>> },
}

enum SaveSink { File(NativeDownloadSink), Zip(super::zip::NativeStoredZipSink), Memory(NativeMemorySink) }

pub(super) async fn save(
    peer: &mut impl NativeMediaPeer,
    owner: &AppDocumentIdentity,
    format: &NativeMediaFormat<'_>,
    selection: Option<&NativeSaveSelection<'_>>,
    mut destination: SaveDestination<'_>,
    duration: Duration,
    cancelled: impl Fn() -> bool,
    mut progress: impl FnMut(u64),
) -> Result<NativeSaveOutcome, ProgramFault> {
    let deadline = Instant::now().checked_add(duration).ok_or("invalid Save duration")?;
    let current = || !cancelled() && Instant::now() < deadline;
    let mut observed = 0;
    let mut progress = |completed| {
        observed = u64::max(observed, completed);
        progress(observed);
    };
    if !current() { return Ok(NativeSaveOutcome::Cancelled); }
    let document = owner.parent_document_id.as_deref().ok_or("Save requires an attached document")?;
    if selection.is_some_and(|selected| selected.instance != owner.app_instance_id || selected.port != semio_plugin::app::MEDIA_PLAYBACK_OUTPUT_PORT || selected.port != format.port
        || selected.document != document || selected.revision != owner.base_revision || selected.generation == 0) {
        return Err("Save selection does not match the attached document".into());
    }
    let port = match selection.map(|selected| (selected.window_id, selected.window_config_generation)) {
        None | Some((None, None)) => format.port.to_owned(),
        Some((Some(window), Some(generation))) => semio_os_kernel::qualify_media_export_port(format.port, window, generation).map_err(str::to_owned)?,
        _ => return Err("Save selection has incomplete window scope".into()),
    };
    let seq = peer.next_seq();
    let submitted = match peer.request(AppCommand::SubmitMediaExport {
        seq, port, expected_parent_document_id: document.into(),
        expected_base_revision: owner.base_revision, checkpoint_id: None, variant: selection.map_or(format.variant, |selected| selected.variant),
    }, seq).await {
        Ok(frame) => frame,
        Err(error) => {
            if error.terminal_app_refusal() && (!current() || peer.current(owner.app_instance_id).await.as_ref() != Ok(owner) || !current()) {
                return Ok(NativeSaveOutcome::Cancelled);
            }
            return Err(error.program_fault(true));
        }
    };
    let AppFrame::MediaExportSubmitted { in_reply_to, handle } = submitted else { return Err("invalid Save submission result".into()); };
    if in_reply_to != seq || handle.app_instance_id != owner.app_instance_id || handle.parent_document_id != document
        || handle.base_revision != owner.base_revision || handle.operation_id == 0 || handle.generation == 0
    { return Err("Save submission does not match the attached document".into()); }
    let mut settled = false;
    let result = if selection.is_some_and(|selected| selected.generation != handle.generation) {
        Err("Save submission does not match the mounted selection".into())
    } else {
        drive(peer, owner, &handle, format, &mut destination, &current, &mut progress, &mut settled).await
    };
    if settled {
        if matches!(result, Ok(NativeSaveOutcome::ReferenceRequired)) && format.reference && selection.is_none() {
            match destination {
                SaveDestination::File(path) => return super::reference::save_reference(peer, owner, format, path, &current, &mut progress).await,
                SaveDestination::Zip { .. } => return Err("ZIP Save requires a streamed natural output".into()),
                SaveDestination::Memory { .. } => {},
            }
        }
        return result;
    }
    let seq = peer.next_seq();
    let stopped = peer.request(AppCommand::CancelMediaExport { seq, handle }, seq).await;
    if !matches!(stopped, Ok(AppFrame::Done { in_reply_to }) if in_reply_to == seq) {
        return match result {
            Err(mut reason) => {
                reason.text = format!("Save cancellation did not settle its operation ({reason})");
                Err(reason)
            }
            _ => Err("Save cancellation did not settle its operation".into()),
        };
    }
    result
}

async fn drive(
    peer: &mut impl NativeMediaPeer,
    owner: &AppDocumentIdentity,
    handle: &MediaExportHandleWire,
    format: &NativeMediaFormat<'_>,
    destination: &mut SaveDestination<'_>,
    current: &impl Fn() -> bool,
    progress: &mut impl FnMut(u64),
    settled: &mut bool,
) -> Result<NativeSaveOutcome, ProgramFault> {
    let mut applied = 0;
    let (total, mime_type, descriptor) = loop {
        if !current() { return Ok(NativeSaveOutcome::Cancelled); }
        let seq = peer.next_seq();
        let frame = match peer.request(AppCommand::PollMediaExport { seq, handle: handle.clone() }, seq).await {
            Ok(frame) => frame,
            Err(error) => {
                if error.terminal_app_refusal() {
                    *settled = true;
                    if !current() || peer.current(owner.app_instance_id).await.as_ref() != Ok(owner) || !current() {
                        return Ok(NativeSaveOutcome::Cancelled);
                    }
                }
                return Err(error.program_fault(true));
            }
        };
        let AppFrame::MediaExportStatus { in_reply_to, handle: answered, state, applied_progress, mime_type, total_bytes, descriptor, detail, .. } = frame else {
            return Err("invalid Save status result".into());
        };
        if in_reply_to != seq || answered != *handle { return Err("foreign Save status result".into()); }
        applied = applied.max(applied_progress);
        progress(applied);
        match state {
            MediaExportStateWire::Running => semio_framework_async::yield_once().await,
            MediaExportStateWire::Cancelled => { *settled = true; return Ok(NativeSaveOutcome::Cancelled); }
            MediaExportStateWire::Failed => {
                *settled = true;
                if total_bytes == 0 && descriptor.is_empty() && detail == DECLINED { return Ok(NativeSaveOutcome::ReferenceRequired); }
                return Err(detail.into());
            }
            MediaExportStateWire::Complete => break (total_bytes, mime_type, descriptor),
        }
    };
    if !current() { return Ok(NativeSaveOutcome::Cancelled); }
    let mut refusal = if mime_type != format.mime || total > MAX_TOTAL as u64 || !descriptor_matches(&descriptor, format) {
        Some("Save output does not match the declared media format".to_owned())
    } else { None };
    let mut sink = if current() && refusal.is_none() {
        let created = match &mut *destination {
            SaveDestination::File(path) => NativeDownloadSink::create(path, total).map(SaveSink::File),
            SaveDestination::Zip { path, member } => super::zip::NativeStoredZipSink::create(path, member, total).map(SaveSink::Zip),
            SaveDestination::Memory { maximum, .. } => usize::try_from(total).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))
                .and_then(|total| NativeMemorySink::new(total, *maximum)).map(SaveSink::Memory),
        };
        match created {
            Ok(sink) => Some(sink),
            Err(error) => { refusal = Some(error.to_string()); None }
        }
    } else { None };
    let mut written = 0;
    let maximum_pages = MAX_TOTAL.div_ceil(CHUNK);
    for page in 0..=maximum_pages {
        if !current() { return Ok(NativeSaveOutcome::Cancelled); }
        let seq = peer.next_seq();
        let frame = peer.request(AppCommand::TakeMediaExportChunk { seq, handle: handle.clone() }, seq).await?;
        let AppFrame::MediaExportChunk { in_reply_to, handle: answered, data, terminal } = frame else { return Err("invalid Save page result".into()); };
        if in_reply_to != seq || answered != *handle { return Err("foreign Save page result".into()); }
        if terminal { *settled = true; }
        if !current() { return Ok(NativeSaveOutcome::Cancelled); }
        if !terminal && data.is_empty() {
            return Err("Save returned an empty continuation page".into());
        }
        if data.len() > CHUNK || terminal && !data.is_empty() || page == maximum_pages && !terminal {
            return Err("Save page exceeds its admitted bounds".into());
        }
        written = u64::try_from(data.len()).ok().and_then(|extent| u64::checked_add(written, extent))
            .ok_or("Save length overflow")?;
        if written > total || terminal && written != total {
            return Err("incomplete Save page sequence".into());
        }
        if current() && refusal.is_none() && !data.is_empty() {
            let active = sink.as_mut().ok_or("Save lost its staged destination")?;
            let result = match active { SaveSink::File(sink) => sink.write_page(&data), SaveSink::Zip(sink) => sink.write_page(&data), SaveSink::Memory(sink) => sink.write_page(&data) };
            if let Err(error) = result { refusal = Some(error.to_string()); }
        }
        progress(written.max(applied));
        if terminal {
            if !current() { return Ok(NativeSaveOutcome::Cancelled); }
            if let Some(error) = refusal { return Err(error.into()); }
            let active = sink.ok_or("Save lost its staged destination")?;
            match active {
                SaveSink::File(sink) => {
                    let ready = sink.prepare().map_err(|error| error.to_string())?;
                    if !current() || peer.current(owner.app_instance_id).await? != *owner || !current() { return Ok(NativeSaveOutcome::Cancelled); }
                    ready.commit().map_err(|error| error.to_string())?;
                }
                SaveSink::Zip(sink) => {
                    let Some(ready) = sink.finish(current).map_err(|error| error.to_string())? else { return Ok(NativeSaveOutcome::Cancelled); };
                    if !current() || peer.current(owner.app_instance_id).await? != *owner || !current() { return Ok(NativeSaveOutcome::Cancelled); }
                    ready.commit_checked().map_err(|error| error.to_string())?;
                }
                SaveSink::Memory(sink) => {
                    let bytes = sink.finish().map_err(|error| error.to_string())?;
                    if !current() || peer.current(owner.app_instance_id).await? != *owner || !current() { return Ok(NativeSaveOutcome::Cancelled); }
                    let SaveDestination::Memory { output, .. } = destination else { return Err("Save lost its memory destination".into()); };
                    **output = Some(bytes);
                }
            }
            return Ok(NativeSaveOutcome::Delivered);
        }
        semio_framework_async::yield_once().await;
    }
    Err(refusal.unwrap_or_else(|| "Save page sequence has no terminal reply".into()).into())
}

pub(super) fn descriptor_matches(bytes: &[u8], format: &NativeMediaFormat<'_>) -> bool {
    if bytes.is_empty() || bytes.len() > MAX_DESCRIPTOR { return false; }
    let Ok(value) = pack_rt::decode_wire_value(bytes) else { return false; };
    let Ok(descriptor) = MediaArtifactDescriptor::from_value(value) else { return false; };
    descriptor.port_id.as_deref() == Some(format.port) && descriptor.media_type == Some(format.media_type)
        && matches!(descriptor.wire, MediaWireFormat::Binary { format_kind } if format_kind == format.kind)
}

/// 🧷 Admits one exact Save reply from the KernelClient's decoded frame batch.
pub(super) fn one_save_reply(
    frames: Vec<AppFrame>, sequence: u64, fault: impl FnOnce(&[u8], &[u8]) -> ProgramFault,
) -> Result<AppFrame, NativeMediaRequestFault> {
    let mut replies = frames.into_iter().filter(|frame| matches!(frame,
        AppFrame::MediaExportSubmitted { .. } | AppFrame::MediaExportStatus { .. } |
        AppFrame::MediaExportChunk { .. } | AppFrame::Media { .. } | AppFrame::Done { .. } | AppFrame::Error { .. }));
    let answer = replies.next().ok_or_else(|| NativeMediaRequestFault::Exchange("native Save received no protocol answer".into()))?;
    if replies.next().is_some() { return Err(NativeMediaRequestFault::Exchange("native Save received multiple protocol answers".into())); }
    match &answer {
        AppFrame::Error { in_reply_to: Some(seq), fault: body, report } if *seq == sequence => Err(NativeMediaRequestFault::Answer(fault(body, report))),
        AppFrame::MediaExportSubmitted { in_reply_to, .. } | AppFrame::MediaExportStatus { in_reply_to, .. } |
        AppFrame::MediaExportChunk { in_reply_to, .. } | AppFrame::Media { in_reply_to, .. } | AppFrame::Done { in_reply_to }
        if *in_reply_to == sequence => Ok(answer),
        _ => Err(NativeMediaRequestFault::Exchange("native Save received a foreign protocol answer".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{future::Future, pin::pin, task::{Context, Poll, Waker}};

    #[derive(Default)]
    struct Submission(Option<AppCommand>);

    impl NativeMediaPeer for Submission {
        fn next_seq(&mut self) -> u64 { 7 }

        async fn request(&mut self, command: AppCommand, _: u64) -> Result<AppFrame, NativeMediaRequestFault> {
            self.0 = Some(command);
            Err(NativeMediaRequestFault::Exchange("stop after submission".into()))
        }

        async fn current(&mut self, _: u32) -> Result<AppDocumentIdentity, String> {
            unreachable!("the submission spy never delivers bytes")
        }
    }

    #[test]
    fn native_save_submits_the_declared_variant_for_the_attached_owner() {
        let owner = AppDocumentIdentity { app_instance_id: 3, base_revision: 10, parent_document_id: Some("room".into()) };
        let format = NativeMediaFormat { port: "geometry:out", kind: "stdio.stl", mime: "model/stl",
            media_type: semio_framework::MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh },
            reference: false, variant: 1 };
        let mut peer = Submission::default();
        let reply = pin!(save(&mut peer, &owner, &format, None, SaveDestination::File(Path::new("room.stl")),
            Duration::from_secs(1), || false, |_| {})).poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(reply, Poll::Ready(Err("stop after submission".into())));
        assert!(matches!(peer.0, Some(AppCommand::SubmitMediaExport {
            seq: 7, ref port, ref expected_parent_document_id, expected_base_revision: 10, checkpoint_id: None, variant: 1,
        }) if port == "geometry:out" && expected_parent_document_id == "room"));
    }

    #[test]
    fn native_document_capture_submits_exact_analysis_owner() {
        let owner = AppDocumentIdentity { app_instance_id: 3, base_revision: 10, parent_document_id: Some("room".into()) };
        let format = NativeMediaFormat { port: "analysis:out", kind: "s.stdio.csv@rfc4180", mime: "text/csv",
            media_type: semio_framework::MediaType { class: semio_framework::MediaClass::Data, form: semio_framework::MediaForm::Value },
            reference: false, variant: 0 };
        let mut peer = Submission::default();
        let mut output = None;
        let reply = pin!(save(&mut peer, &owner, &format, None, SaveDestination::Memory { maximum: 1024, output: &mut output },
            Duration::from_secs(1), || false, |_| {})).poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(reply, Poll::Ready(Err("stop after submission".into())));
        assert!(matches!(peer.0, Some(AppCommand::SubmitMediaExport {
            seq: 7, ref port, ref expected_parent_document_id, expected_base_revision: 10, checkpoint_id: None, variant: 0,
        }) if port == "analysis:out" && expected_parent_document_id == "room"));
        assert!(output.is_none());
    }

    #[test]
    fn native_capture_retires_an_owned_submission_with_stale_selection_generation() {
        struct StaleSelection { stopped: bool, next: u64 }
        impl NativeMediaPeer for StaleSelection {
            fn next_seq(&mut self) -> u64 { self.next += 1; self.next }
            async fn request(&mut self, command: AppCommand, seq: u64) -> Result<AppFrame, NativeMediaRequestFault> {
                match command {
                    AppCommand::SubmitMediaExport { .. } => Ok(AppFrame::MediaExportSubmitted {
                        in_reply_to: seq, handle: MediaExportHandleWire {
                            app_instance_id: 3, parent_document_id: "room".into(), base_revision: 10, operation_id: 4, generation: 11,
                        },
                    }),
                    AppCommand::CancelMediaExport { handle, .. } => {
                        assert_eq!((handle.operation_id, handle.generation), (4, 11));
                        self.stopped = true;
                        Ok(AppFrame::Done { in_reply_to: seq })
                    }
                    _ => panic!("a stale selection may only cancel the admitted export"),
                }
            }
            async fn current(&mut self, _: u32) -> Result<AppDocumentIdentity, String> { unreachable!() }
        }
        let owner = AppDocumentIdentity { app_instance_id: 3, base_revision: 10, parent_document_id: Some("room".into()) };
        let format = NativeMediaFormat { port: "playback:out", kind: "s.stdio.wav@riff-pcm", mime: "audio/wav",
            media_type: semio_framework::MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh },
            reference: false, variant: 0 };
        let selected = NativeSaveSelection { instance: 3, port: "playback:out", document: "room", revision: 10,
            generation: 9, variant: 1, window_id: Some("listener-a"), window_config_generation: Some(5) };
        let mut peer = StaleSelection { stopped: false, next: 7 };
        let mut output = None;
        let reply = pin!(save(&mut peer, &owner, &format, Some(&selected), SaveDestination::Memory { maximum: 1024, output: &mut output },
            Duration::from_secs(1), || false, |_| {})).poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(reply, Poll::Ready(Err("Save submission does not match the mounted selection".into())));
        assert!(peer.stopped && output.is_none());
    }

    #[test]
    fn correlated_app_refusals_preserve_the_diagnostic_and_only_transport_failures_cancel() {
        use semio_framework::{Fault, FaultCode, FaultOrigin};
        use semio_framework_value::ToValue;
        use super::super::super::wasm_program_exchange::app_frame_program_fault;

        const CODE: &str = "acoustic.playback.spatial-source-duration-limit";
        struct Peer { submit_refusal: bool, foreign_poll: bool, stale_revision: bool, cancellations: usize, seq: u64 }
        impl NativeMediaPeer for Peer {
            fn next_seq(&mut self) -> u64 { self.seq += 1; self.seq }
            async fn request(&mut self, command: AppCommand, seq: u64) -> Result<AppFrame, NativeMediaRequestFault> {
                let frame = match command {
                    AppCommand::SubmitMediaExport { .. } if !self.submit_refusal => AppFrame::MediaExportSubmitted {
                        in_reply_to: seq, handle: MediaExportHandleWire {
                            app_instance_id: 3, parent_document_id: "room".into(), base_revision: 10, operation_id: 4, generation: 11,
                        },
                    },
                    AppCommand::SubmitMediaExport { .. } | AppCommand::PollMediaExport { .. } => {
                        let fault = Fault::new(FaultOrigin::App, FaultCode::new(CODE), "private producer diagnostic");
                        AppFrame::Error { in_reply_to: Some(seq + u64::from(self.foreign_poll)), fault: pack_rt::encode_wire_value(&fault.to_value()), report: Vec::new() }
                    }
                    AppCommand::CancelMediaExport { handle, .. } => {
                        assert_eq!((handle.operation_id, handle.generation), (4, 11));
                        self.cancellations += 1;
                        AppFrame::Done { in_reply_to: seq }
                    }
                    _ => panic!("a refused export must not deliver bytes"),
                };
                one_save_reply(vec![frame], seq, app_frame_program_fault)
            }
            async fn current(&mut self, _: u32) -> Result<AppDocumentIdentity, String> {
                Ok(AppDocumentIdentity { app_instance_id: 3, base_revision: 10 + u64::from(self.stale_revision), parent_document_id: Some("room".into()) })
            }
        }

        let owner = AppDocumentIdentity { app_instance_id: 3, base_revision: 10, parent_document_id: Some("room".into()) };
        let format = NativeMediaFormat { port: "playback:out", kind: "s.stdio.wav@riff-pcm", mime: "audio/wav",
            media_type: semio_framework::MediaType { class: semio_framework::MediaClass::Presentation, form: semio_framework::MediaForm::Sequence },
            reference: false, variant: 0 };
        let cases = [(true, false, false), (false, false, false), (false, true, false), (true, false, true), (false, false, true)];
        for (submit_refusal, foreign_poll, stale_revision) in cases {
            let mut peer = Peer { submit_refusal, foreign_poll, stale_revision, cancellations: 0, seq: 0 };
            let mut output = None;
            let reply = pin!(save(&mut peer, &owner, &format, None, SaveDestination::Memory { maximum: 1024, output: &mut output },
                Duration::from_secs(1), || false, |_| {})).poll(&mut Context::from_waker(Waker::noop()));
            if stale_revision {
                assert_eq!(reply, Poll::Ready(Ok(NativeSaveOutcome::Cancelled)));
            } else {
                let Poll::Ready(Err(error)) = reply else { panic!("expected a settled refusal") };
                assert_eq!(error.fault.as_ref().map(|fault| fault.code.0.as_str()), (!foreign_poll).then_some(CODE));
            }
            assert_eq!(peer.cancellations, usize::from(foreign_poll));
            assert!(output.is_none());
        }
    }

    #[test]
    fn native_save_submits_exact_window_scope() {
        let owner = AppDocumentIdentity { app_instance_id: 3, base_revision: 10, parent_document_id: Some("room".into()) };
        let format = NativeMediaFormat { port: "playback:out", kind: "stdio.wav", mime: "audio/wav",
            media_type: semio_framework::MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh },
            reference: false, variant: 0 };
        let mut selected = NativeSaveSelection { instance: 3, port: "playback:out", document: "room", revision: 10, generation: 9, variant: 1,
            window_id: Some("window:#other"), window_config_generation: Some(u64::MAX) };
        let mut peer = Submission::default();
        let reply = pin!(save(&mut peer, &owner, &format, Some(&selected), SaveDestination::File(Path::new("room.wav")),
            Duration::from_secs(1), || false, |_| {})).poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(reply, Poll::Ready(Err("stop after submission".into())));
        assert!(matches!(peer.0, Some(AppCommand::SubmitMediaExport { ref port, variant: 1, .. })
            if port == "playback:out#window-config=18446744073709551615:window:#other"));
        selected.window_id = None;
        peer.0 = None;
        let reply = pin!(save(&mut peer, &owner, &format, Some(&selected), SaveDestination::File(Path::new("room.wav")),
            Duration::from_secs(1), || false, |_| {})).poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(reply, Poll::Ready(Err("Save selection has incomplete window scope".into())));
        assert!(peer.0.is_none());
    }

}
