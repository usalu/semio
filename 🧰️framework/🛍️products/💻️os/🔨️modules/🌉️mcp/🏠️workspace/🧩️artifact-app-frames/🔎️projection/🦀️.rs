//! 🔎️ Pure plugin frame and effect projections.

#[cfg(not(target_arch = "wasm32"))]
extern crate semio_os_kernel as store;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_port::channel_port::Fault;

/// 🔢️ Every `AppCommand` variant's own leading `seq`, as a place to WRITE. The kernel envelope's [Design notes](README.md#source-notes-12).
#[cfg(not(target_arch = "wasm32"))]
pub fn app_command_seq_mut(command: &mut store::AppCommand) -> &mut u64 {
    match command {
        store::AppCommand::ConfigCommand { seq, .. }
        | store::AppCommand::Command { seq, .. }
        | store::AppCommand::CommandText { seq, .. }
        | store::AppCommand::ContextMenu { seq, .. }
        | store::AppCommand::LocalInteractionQuery { seq, .. }
        | store::AppCommand::ArtifactCommand { seq, .. }
        | store::AppCommand::ApplyEnvelopes { seq, .. }
        | store::AppCommand::ReadDocument { seq }
        | store::AppCommand::LoadDocumentArchive { seq, .. }
        | store::AppCommand::CopyDocumentArchive { seq, .. }
        | store::AppCommand::InspectDocumentArchive { seq, .. }
        | store::AppCommand::ReadDocumentArchive { seq }
        | store::AppCommand::PollDocumentArchiveLoad { seq, .. }
        | store::AppCommand::CancelDocumentArchiveLoad { seq, .. }
        | store::AppCommand::AcknowledgeDocumentArchiveLoad { seq, .. }
        | store::AppCommand::LoadConfig { seq, .. }
        | store::AppCommand::ReadConfig { seq }
        | store::AppCommand::LoadWindowConfig { seq, .. }
        | store::AppCommand::ReadWindowConfigs { seq }
        | store::AppCommand::MediaIn { seq, .. }
        | store::AppCommand::MediaOut { seq, .. }
        | store::AppCommand::MediaFingerprint { seq, .. }
        | store::AppCommand::PureCommand { seq, .. }
        | store::AppCommand::LoadChildren { seq, .. }
        | store::AppCommand::ReadChildren { seq }
        | store::AppCommand::ReadHistory { seq }
        | store::AppCommand::TransactionPrepare { seq, .. }
        | store::AppCommand::TransactionCommit { seq, .. }
        | store::AppCommand::TransactionRollback { seq, .. }
        | store::AppCommand::TransactionUndo { seq, .. }
        | store::AppCommand::TransactionRedo { seq, .. }
        | store::AppCommand::OpenArtifact { seq, .. }
        | store::AppCommand::SetDefaultApp { seq, .. }
        | store::AppCommand::ClearDefaultApp { seq, .. }
        | store::AppCommand::SetMergePolicy { seq, .. }
        | store::AppCommand::ResolveConflict { seq, .. }
        | store::AppCommand::ReadConflicts { seq }
        | store::AppCommand::Presence { seq, .. }
        | store::AppCommand::SubmitMediaExport { seq, .. }
        | store::AppCommand::PollMediaExport { seq, .. }
        | store::AppCommand::CancelMediaExport { seq, .. }
        | store::AppCommand::ReadDocumentIdentity { seq }
        | store::AppCommand::ReadChildHeads { seq }
        | store::AppCommand::ReadDraft { seq }
        | store::AppCommand::ReplayCoverage { seq, .. }
        | store::AppCommand::ReadState { seq, .. }
        | store::AppCommand::ApplyViewOps { seq, .. }
        | store::AppCommand::BeginProjectionCapture { seq, .. }
        | store::AppCommand::PollProjectionCapture { seq, .. }
        | store::AppCommand::ReadProjectionCapturePage { seq, .. }
        | store::AppCommand::CancelProjectionCapture { seq, .. }
        | store::AppCommand::AcknowledgeProjectionCapture { seq, .. }
        | store::AppCommand::MergeDocumentArchive { seq, .. }
        | store::AppCommand::TakeMediaExportChunk { seq, .. } => seq,
    }
}

/// 📬️ Which command an `AppFrame` answers, when it answers one at all. [Design notes](README.md#source-notes-67).
#[cfg(not(target_arch = "wasm32"))]
pub fn app_frame_reply_seq(frame: &store::AppFrame) -> Option<u64> {
    match frame {
        store::AppFrame::Done { in_reply_to }
        | store::AppFrame::Invocation { in_reply_to, .. }
        | store::AppFrame::Document { in_reply_to, .. }
        | store::AppFrame::Config { in_reply_to, .. }
        | store::AppFrame::WindowConfigs { in_reply_to, .. }
        | store::AppFrame::ContextMenu { in_reply_to, .. }
        | store::AppFrame::Media { in_reply_to, .. }
        | store::AppFrame::MediaFingerprint { in_reply_to, .. }
        | store::AppFrame::Emit { in_reply_to, .. }
        | store::AppFrame::Draft { in_reply_to, .. }
        | store::AppFrame::Children { in_reply_to, .. }
        | store::AppFrame::HistorySnapshot { in_reply_to, .. }
        | store::AppFrame::TransactionProposal { in_reply_to, .. }
        | store::AppFrame::DocumentArchive { in_reply_to, .. }
        | store::AppFrame::DocumentArchiveLoad { in_reply_to, .. }
        | store::AppFrame::MediaExportSubmitted { in_reply_to, .. }
        | store::AppFrame::MediaExportStatus { in_reply_to, .. }
        | store::AppFrame::DocumentIdentity { in_reply_to, .. }
        | store::AppFrame::ChildHeads { in_reply_to, .. }
        | store::AppFrame::ReplayCoverage { in_reply_to, .. }
        | store::AppFrame::State { in_reply_to, .. }
        | store::AppFrame::ProjectionCaptureStatus { in_reply_to, .. }
        | store::AppFrame::ProjectionCapturePage { in_reply_to, .. }
        | store::AppFrame::MediaExportChunk { in_reply_to, .. } => Some(*in_reply_to),
        store::AppFrame::Error { in_reply_to, .. } | store::AppFrame::MergeReport { in_reply_to, .. } | store::AppFrame::Conflicts { in_reply_to, .. } | store::AppFrame::UiPatch { in_reply_to, .. } => *in_reply_to,
        store::AppFrame::DocumentChanged { .. }
        | store::AppFrame::ConfigChanged { .. }
        | store::AppFrame::Ephemeral { .. }
        | store::AppFrame::TransactionPrepared { .. }
        | store::AppFrame::TransactionCommitted { .. }
        | store::AppFrame::TransactionRolledBack { .. }
        | store::AppFrame::UiSnapshotEnd { .. }
        | store::AppFrame::OperationCompleted { .. }
        | store::AppFrame::LocalInteractionQuery { .. } => None,
    }
}

/// 📬️ Whether a frame with no `in_reply_to` is still THIS command's terminal answer. The three
/// transaction terminals are: `transaction_prepare`/`commit`/`rollback` are answered by
/// `TransactionPrepared`/`TransactionCommitted`/`TransactionRolledBack`, which correlate on the
/// `txn_id` the caller itself sent (and which the caller's own arm checks) rather than on a
/// sequence. Everything else without a reply sequence is an unsolicited push and is never an answer.
#[cfg(not(target_arch = "wasm32"))]
pub fn app_frame_is_transaction_terminal(frame: &store::AppFrame) -> bool {
    matches!(frame, store::AppFrame::TransactionPrepared { .. } | store::AppFrame::TransactionCommitted { .. } | store::AppFrame::TransactionRolledBack { .. })
}

/// 📬️ One frame's variant name, for a fault that has to say what came back without quoting a
/// guest's bytes.
#[cfg(not(target_arch = "wasm32"))]
pub fn app_frame_tag(frame: &store::AppFrame) -> &'static str {
    match frame {
        store::AppFrame::Done { .. } => "Done",
        store::AppFrame::Invocation { .. } => "Invocation",
        store::AppFrame::DocumentChanged { .. } => "DocumentChanged",
        store::AppFrame::Document { .. } => "Document",
        store::AppFrame::Config { .. } => "Config",
        store::AppFrame::WindowConfigs { .. } => "WindowConfigs",
        store::AppFrame::ConfigChanged { .. } => "ConfigChanged",
        store::AppFrame::ContextMenu { .. } => "ContextMenu",
        store::AppFrame::Media { .. } => "Media",
        store::AppFrame::MediaFingerprint { .. } => "MediaFingerprint",
        store::AppFrame::Error { .. } => "Error",
        store::AppFrame::Emit { .. } => "Emit",
        store::AppFrame::Draft { .. } => "Draft",
        store::AppFrame::Children { .. } => "Children",
        store::AppFrame::Ephemeral { .. } => "Ephemeral",
        store::AppFrame::HistorySnapshot { .. } => "HistorySnapshot",
        store::AppFrame::TransactionProposal { .. } => "TransactionProposal",
        store::AppFrame::TransactionPrepared { .. } => "TransactionPrepared",
        store::AppFrame::TransactionCommitted { .. } => "TransactionCommitted",
        store::AppFrame::TransactionRolledBack { .. } => "TransactionRolledBack",
        store::AppFrame::MergeReport { .. } => "MergeReport",
        store::AppFrame::Conflicts { .. } => "Conflicts",
        store::AppFrame::UiPatch { .. } => "UiPatch",
        store::AppFrame::UiSnapshotEnd { .. } => "UiSnapshotEnd",
        store::AppFrame::OperationCompleted { .. } => "OperationCompleted",
        store::AppFrame::LocalInteractionQuery { .. } => "LocalInteractionQuery",
        store::AppFrame::DocumentIdentity { .. } => "DocumentIdentity",
        store::AppFrame::ChildHeads { .. } => "ChildHeads",
        store::AppFrame::ReplayCoverage { .. } => "ReplayCoverage",
        store::AppFrame::State { .. } => "State",
        store::AppFrame::ProjectionCaptureStatus { .. } => "ProjectionCaptureStatus",
        store::AppFrame::ProjectionCapturePage { .. } => "ProjectionCapturePage",
        store::AppFrame::DocumentArchive { .. } => "DocumentArchive",
        store::AppFrame::DocumentArchiveLoad { .. } => "DocumentArchiveLoad",
        store::AppFrame::MediaExportSubmitted { .. } => "MediaExportSubmitted",
        store::AppFrame::MediaExportStatus { .. } => "MediaExportStatus",
        store::AppFrame::MediaExportChunk { .. } => "MediaExportChunk",
    }
}

/// 🧾️ The guest's own reason for refusing a command's ingress, read off the turn that reported it.
/// The reactor mints these two ways — a real `Fault` encoded through `dsl::encode_fault_bytes`, and
/// a handful of bare ASCII codes for the structural refusals (`plugin.command-page-invalid`,
/// `plugin.command-cancelled-by-close`, …) — so both are decoded, in that order, and neither is
/// ever silently dropped.
#[cfg(not(target_arch = "wasm32"))]
pub fn ingress_fault_text(status: &semio_framework::kernel::CommandIngressStatus) -> String {
    let semio_framework::kernel::CommandIngressStatus::Fault { fault, .. } = status else {
        return format!("the driver reported a fault while the guest reported {status:?}");
    };
    if let Ok(text) = std::str::from_utf8(fault) {
        if !text.is_empty() && text.chars().all(|character| character.is_ascii_graphic() || character == ' ') {
            return text.to_string();
        }
    }
    let decoded = decode_guest_fault(fault);
    format!("{}: {}", decoded.code, decoded.message)
}

/// 📨️ The `AppFrame` bytes one `Shell{instance}` send-message carries, or `None` when the effect is
/// not an app-frame message addressed at this instance. The endpoint carries three languages — a
/// command's answer and an interactive job's result page/ack — so the two job languages are told
/// apart by their own magic prefix rather than by a failed decode.
#[cfg(not(target_arch = "wasm32"))]
pub fn shell_app_frame_payload(instance: u32, effect: &semio_framework::kernel::Effect) -> Option<&[u8]> {
    let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload , .. } = effect else {
        return None;
    };
    if addressed.0 != instance.to_string() || payload.starts_with(TYPED_OPERATION_PAGE_MAGIC) || payload.starts_with(TYPED_OPERATION_ACK_MAGIC) {
        return None;
    }
    Some(payload.as_slice())
}

/// 🧵️ One effect's document-backbone payload, when it is one addressed at `actor_label` — the guest's
/// own `BackboneMessage::Mutations` bytes on their way to the document actor. The uri check is the
/// same ownership fence `route_document_backbone_effects` applies in the wgpu shell: a guest that
/// addresses another actor's backbone is publishing into a document this channel does not own, and
/// its bytes must not be relayed as if it did.
#[cfg(not(target_arch = "wasm32"))]
pub fn document_backbone_payload<'a>(actor_label: &str, effect: &'a semio_framework::kernel::Effect) -> Option<&'a [u8]> {
    let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Backbone { uri }, payload , .. } = effect else {
        return None;
    };
    (uri == actor_label).then(|| payload.as_slice())
}

/// 🧯️ The refusal a guest answered on `instance`'s shell lane, if `effect` is one: an `AppFrame::Error`
/// that is neither a typed-operation page nor an acknowledgement.
#[cfg(not(target_arch = "wasm32"))]
pub fn shell_lane_fault(instance: u32, effect: &semio_framework::kernel::Effect) -> Option<Fault> {
    let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload , .. } = effect else {
        return None;
    };
    if addressed.0 != instance.to_string() || payload.starts_with(TYPED_OPERATION_PAGE_MAGIC) || payload.starts_with(TYPED_OPERATION_ACK_MAGIC) {
        return None;
    }
    match ::semio_framework_async::poll::resolve_ready(store::decode_app_frame(payload)) {
        Ok(store::AppFrame::Error { fault, .. }) => Some(decode_guest_fault(&fault)),
        _ => None,
    }
}

/// 🧾️ One effect named by SHAPE, never by payload — what a fault says the guest published instead
/// of the answer it owed. A shell message is named with the instance it addresses, because
/// "addressed at another instance" and "addressed at this one but unreadable" are different defects
/// and a fault that collapses them costs the next reader the measurement all over again.
#[cfg(not(target_arch = "wasm32"))]
pub fn effect_shape(instance: u32, effect: &semio_framework::kernel::Effect) -> String {
    match effect {
        semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload , .. } => {
            let lane = if payload.starts_with(TYPED_OPERATION_PAGE_MAGIC) {
                "typed-operation-page".to_string()
            } else if payload.starts_with(TYPED_OPERATION_ACK_MAGIC) {
                "typed-operation-ack".to_string()
            } else {
                match ::semio_framework_async::poll::resolve_ready(store::decode_app_frame(payload)) {
                    Ok(frame) => match app_frame_reply_seq(&frame) {
                        Some(reply) => format!("{}(in_reply_to {reply})", app_frame_tag(&frame)),
                        None => format!("{}(unsolicited)", app_frame_tag(&frame)),
                    },
                    Err(error) => format!("undecodable app-frame ({error})"),
                }
            };
            let mine = addressed.0 == instance.to_string();
            format!("sendMessage(shell:{}{}, {lane}, {} B)", addressed.0, if mine { "" } else { " — NOT this instance" }, payload.len())
        }
        semio_framework::kernel::Effect::SendMessage { target, .. } => format!("sendMessage({target:?})"),
        semio_framework::kernel::Effect::Respond { req, .. } => format!("respond(req {})", req.0),
        semio_framework::kernel::Effect::PublishEvent { topic, .. } => format!("publishEvent({topic})"),
        other => format!("{}", EffectTag(other)),
    }
}

/// 🧾️ A `Debug` rendering cut at its variant name — the payload of an effect is a guest's bytes and
/// has no place in an agent-facing fault.
#[cfg(not(target_arch = "wasm32"))]
struct EffectTag<'a>(pub &'a semio_framework::kernel::Effect);

#[cfg(not(target_arch = "wasm32"))]
impl std::fmt::Display for EffectTag<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rendered = format!("{:?}", self.0);
        let head: String = rendered.chars().take_while(|character| character.is_alphanumeric()).collect();
        formatter.write_str(if head.is_empty() { "effect" } else { &head })
    }
}

/// 🧾️ The shapes above, joined — or an explicit "nothing", because an empty list in a fault message
/// reads as a truncation rather than as a measurement.
#[cfg(not(target_arch = "wasm32"))]
pub fn named_shapes(shapes: &[String]) -> String {
    if shapes.is_empty() {
        "no effects at all".to_string()
    } else {
        shapes.join(", ")
    }
}

/// 📨️ The two non-`AppFrame` languages that ride the SAME `Shell{instance}` endpoint [Design notes](README.md#source-notes-281).
#[cfg(not(target_arch = "wasm32"))]
const TYPED_OPERATION_PAGE_MAGIC: &[u8] = b"semio.typed-operation-page.v1\0";

#[cfg(not(target_arch = "wasm32"))]
const TYPED_OPERATION_ACK_MAGIC: &[u8] = b"semio.typed-operation-ack.v1\0";

/// 🧯️ Best-effort decode of a real guest `AppFrame::Error`/`TransactionPrepared.rejection` fault [Design notes](README.md#source-notes-314).
/// A guest reports the canonical Diagnostic fault JSON; a pack wire value is read second, and bytes that are neither
/// surface as bounded escaped text, never as a bare byte count.
/// @see ../../../../../../🔨️modules/⚠️diagnostic/🦀️.rs — `encode_fault_bytes`, the guest side that encodes it
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_guest_fault(bytes: &[u8]) -> Fault {
    if let Some(fault) = semio_framework_diagnostic::try_decode_fault_bytes(bytes) {
        return Fault { code: fault.code.0.clone(), message: fault.message.clone() };
    }
    if let Ok(value) = store::pack_rt::decode_wire_value(bytes) {
        let code = value.get("code").and_then(semio_framework_value::DslValue::as_str).unwrap_or("app.command.rejected").to_string();
        let message = value.get("message").and_then(semio_framework_value::DslValue::as_str).map(str::to_string).unwrap_or_else(|| semio_framework_pack_json::to_json_string(&value));
        return Fault { code, message };
    }
    const PREVIEW_BYTES: usize = 480;
    let head = &bytes[..bytes.len().min(PREVIEW_BYTES)];
    let text: String = String::from_utf8_lossy(head).chars().flat_map(char::escape_debug).collect();
    let hex: String = head.iter().take(24).map(|byte| format!("{byte:02x}")).collect();
    Fault { code: "app.command.rejected".to_string(), message: format!("guest rejected the command with {} bytes of fault detail that are neither a canonical fault nor a pack value (head hex {hex}; text {text})", bytes.len()) }
}


#[cfg(not(target_arch = "wasm32"))]
#[path = "📨️capture/🦀️.rs"]
mod backbone_capture;
#[cfg(not(target_arch = "wasm32"))]
pub use backbone_capture::*;
