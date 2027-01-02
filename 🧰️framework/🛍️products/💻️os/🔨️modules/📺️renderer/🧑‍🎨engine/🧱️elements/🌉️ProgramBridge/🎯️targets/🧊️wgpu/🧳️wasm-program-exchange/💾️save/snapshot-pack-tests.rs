use super::*;
use semio_os_kernel::pack_rt;
use semio_plugin::app::{MediaArtifactDescriptor, MediaWireFormat};
use semio_framework_value::ToValue;
use std::{cell::Cell, future::Future, pin::pin, task::{Context, Poll, Waker}};

fn descriptor() -> Vec<u8> {
    let descriptor = MediaArtifactDescriptor {
        edge_id: None, port_id: Some(PORT.into()), kind_id: None,
        media_type: Some(MediaType { class: MediaClass::Data, form: MediaForm::Document }),
        wire: MediaWireFormat::Binary { format_kind: SCHEMA.into() }, blob_hash: None,
    };
    pack_rt::encode_wire_value(&descriptor.to_value())
}

fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    loop { if let Poll::Ready(value) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) { return value; } }
}

#[derive(Clone, Copy)]
enum Scenario { Good, Oversized, Foreign, Changed, Polling, EmptyPage }
struct Peer { seq: u64, reads: usize, takes: usize, cancellations: usize, scenario: Scenario }
impl Peer { fn new(scenario: Scenario) -> Self { Self { seq: 0, reads: 0, takes: 0, cancellations: 0, scenario } } }
fn owner() -> AppDocumentIdentity { AppDocumentIdentity { app_instance_id: 3, parent_document_id: Some("document".into()), base_revision: 7 } }
fn handle() -> MediaExportHandleWire {
    MediaExportHandleWire { app_instance_id: 3, parent_document_id: "document".into(), base_revision: 7, generation: 18, operation_id: 9 }
}
impl NativeMediaPeer for Peer {
    fn next_seq(&mut self) -> u64 { self.seq += 1; self.seq }
    async fn current(&mut self, _: u32) -> Result<AppDocumentIdentity, String> {
        self.reads += 1;
        let mut identity = owner();
        if matches!(self.scenario, Scenario::Changed) && self.reads > 1 { identity.base_revision += 1; }
        Ok(identity)
    }
    async fn request(&mut self, command: AppCommand, seq: u64) -> Result<AppFrame, String> {
        match command {
            AppCommand::SubmitMediaExport { port, expected_parent_document_id, expected_base_revision, .. } => {
                assert_eq!((port.as_str(), expected_parent_document_id.as_str(), expected_base_revision), (PORT, "document", 7));
                Ok(AppFrame::MediaExportSubmitted { in_reply_to: seq, handle: handle() })
            }
            AppCommand::PollMediaExport { .. } => {
                let mut reply = handle();
                if matches!(self.scenario, Scenario::Foreign) { reply.generation += 1; }
                Ok(AppFrame::MediaExportStatus {
                    in_reply_to: seq, handle: reply,
                    state: if matches!(self.scenario, Scenario::Polling) { MediaExportStateWire::Running } else { MediaExportStateWire::Complete },
                    applied_progress: 1, checkpoint_available: false, mime_type: MIME.into(),
                    total_bytes: if matches!(self.scenario, Scenario::Oversized) { MAX_BYTES as u64 + 1 } else { 3 },
                    detail: String::new(), descriptor: descriptor(),
                })
            }
            AppCommand::TakeMediaExportChunk { .. } => {
                self.takes += 1;
                Ok(AppFrame::MediaExportChunk { in_reply_to: seq, handle: handle(),
                    data: if self.takes == 1 && !matches!(self.scenario, Scenario::EmptyPage) { vec![1, 2, 3] } else { vec![] },
                    terminal: self.takes > 1 })
            }
            AppCommand::CancelMediaExport { .. } => { self.cancellations += 1; Ok(AppFrame::Done { in_reply_to: seq }) }
            _ => panic!("unexpected command"),
        }
    }
}

#[test]
fn matching_pack_is_bounded_and_checks_identity_after_terminal() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("snapshot-pack.fixture.json")).unwrap();
    let mut peer = Peer::new(Scenario::Good);
    let bytes = run(collect(&mut peer, &owner(), &|| false, &mut |_, _| {})).unwrap();
    assert_eq!(bytes, serde_json::from_value::<Vec<u8>>(fixture["bytes"].clone()).unwrap());
    assert_eq!((peer.reads, peer.takes, peer.cancellations), (2, 2, 0));
}

#[test]
fn oversized_foreign_and_malformed_exports_are_cancelled() {
    for scenario in [Scenario::Oversized, Scenario::Foreign, Scenario::EmptyPage] {
        let mut peer = Peer::new(scenario);
        assert!(run(collect(&mut peer, &owner(), &|| false, &mut |_, _| {})).is_err());
        assert_eq!(peer.cancellations, 1);
    }
}

#[test]
fn cancellation_during_poll_and_changed_document_are_refused() {
    let flag = Cell::new(false);
    let mut peer = Peer::new(Scenario::Polling);
    assert!(run(collect(&mut peer, &owner(), &|| flag.get(), &mut |_, _| flag.set(true))).is_err());
    assert_eq!(peer.cancellations, 1);
    let mut changed = Peer::new(Scenario::Changed);
    assert!(run(collect(&mut changed, &owner(), &|| false, &mut |_, _| {})).is_err());
    assert_eq!(changed.reads, 2);
}
