//! 🧩️ App-command and app-frame helpers plus the `ArtifactChannel` implementation of the plugin channel.

#[cfg(not(target_arch = "wasm32"))]
use crate::plugin_artifact_channel::{PluginArtifactChannel, headless_agent_ops};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::base64_codec::encode_base64;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::reports::RevisionStamp;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_port::channel_port::{ACTIVATION_CANCELLED_FAULT_CODE, ActivationPhase, ActivationScope, AppCommand, AppFrame, ArtifactChannel, Fault, InferCommand, PreparedOps, action_input_arguments};

/// 🔢️ Every `AppCommand` variant's own leading `seq`, as a place to WRITE. The kernel envelope's [Design notes](README.md#source-notes-12).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn app_command_seq_mut(command: &mut store::AppCommand) -> &mut u64 {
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
        | store::AppCommand::MergeDocumentArchive { seq, .. }
        | store::AppCommand::TakeMediaExportChunk { seq, .. } => seq,
    }
}

/// 📬️ Which command an `AppFrame` answers, when it answers one at all. [Design notes](README.md#source-notes-67).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn app_frame_reply_seq(frame: &store::AppFrame) -> Option<u64> {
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
pub(crate) fn app_frame_is_transaction_terminal(frame: &store::AppFrame) -> bool {
    matches!(frame, store::AppFrame::TransactionPrepared { .. } | store::AppFrame::TransactionCommitted { .. } | store::AppFrame::TransactionRolledBack { .. })
}

/// 📬️ One frame's variant name, for a fault that has to say what came back without quoting a
/// guest's bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn app_frame_tag(frame: &store::AppFrame) -> &'static str {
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
pub(crate) fn ingress_fault_text(status: &semio_framework::kernel::CommandIngressStatus) -> String {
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
pub(crate) fn shell_app_frame_payload(instance: u32, effect: &semio_framework::kernel::Effect) -> Option<&[u8]> {
    let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload } = effect else {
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
    let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Backbone { uri }, payload } = effect else {
        return None;
    };
    (uri == actor_label).then(|| payload.as_slice())
}

/// 🧯️ The refusal a guest answered on `instance`'s shell lane, if `effect` is one: an `AppFrame::Error`
/// that is neither a typed-operation page nor an acknowledgement.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn shell_lane_fault(instance: u32, effect: &semio_framework::kernel::Effect) -> Option<Fault> {
    let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload } = effect else {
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
pub(crate) fn effect_shape(instance: u32, effect: &semio_framework::kernel::Effect) -> String {
    match effect {
        semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload } => {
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
pub(crate) fn named_shapes(shapes: &[String]) -> String {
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

/// 🔁️ What one `exchange_one_turn` produced: the command's terminal frame, or an honest "this
/// command owes another turn". Keeping these apart from `Fault` is what lets the loop above bound
/// the NUMBER of turns without having to read a fault's code to decide whether to continue.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum CommandTurn {
    Settled(store::AppFrame),
    MoreWork,
}

/// 🛂️ Whether this process may submit a command envelope into a guest's paged ingress at all — the [Design notes](README.md#source-notes-302).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn persistent_command_completion_port_ready() -> bool {
    semio_framework::kernel::COMMAND_MAXIMUM_PAGES != 0 && semio_framework::kernel::COMMAND_MAXIMUM_BYTES >= semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES
}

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

/// 📤️ Splits one wire ops-pack blob into this port's own `Vec<Vec<u8>>` lane shape — **one element [Design notes](README.md#source-notes-333).
#[cfg(not(target_arch = "wasm32"))]
fn ops_pack_lane(bytes: Vec<u8>) -> Result<Vec<Vec<u8>>, Fault> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    store::os_spr::io::binary::causal::decode_ops_vec(&bytes).map_err(|error| PluginArtifactChannel::not_wired("decoding the guest's emitted ops", format!("{error:?}")))
}

/// 📤️ Every OUT port one editor app can actually be exported through, in the order an export picks [Design notes](README.md#source-notes-355).
#[cfg(not(target_arch = "wasm32"))]
pub fn app_media_out_ports(app: &semio_framework::AppDefinition) -> Vec<String> {
    let declared: Vec<String> = app
        .media_outputs
        .iter()
        .chain(app.io.ports.iter())
        .filter(|port| port.direction == semio_framework::MediaPortDirection::Out)
        .map(|port| port.id.clone())
        .collect();
    let commands: Vec<&str> = app.commands.iter().map(|command| command.id.as_str()).collect();
    media_out_port_ids(declared, &commands)
}

/// 📄️ The media-out ports of one app from its declared out ports and command ids: an app that declares the natural-file `saveArtifactFile` command also offers [`semio_framework::NATURAL_FILE_PORT_ID`] (its plain file, such as `.txt`), ahead of the whole-document `artifact:out` archive every app offers.
#[cfg(not(target_arch = "wasm32"))]
pub fn media_out_port_ids(declared: Vec<String>, command_ids: &[&str]) -> Vec<String> {
    let mut ports = declared;
    if command_ids.contains(&semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID) {
        ports.push(semio_framework::NATURAL_FILE_PORT_ID.to_string());
    }
    ports.push("artifact:out".to_string());
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    ports.retain(|port| seen.insert(port.clone()));
    ports
}

/// 🪆️ One inference dependency per owned child of a composed document (design §20.15): key `child:<slot>/<childId>`
/// (`semio_plugin::inference_child_dependency`, the key the guest's request validation accepts), value the child's
/// HEAD snapshot pack, in the guest's slot/id order.
#[cfg(not(target_arch = "wasm32"))]
pub fn child_head_dependencies(entries: Vec<store::ChildHeadPackEntry>) -> Vec<(String, Vec<u8>)> {
    entries.into_iter().map(|entry| (semio_plugin::inference_child_dependency(&entry.slot, &entry.child_id), entry.head_pack)).collect()
}

/// 🔗️ Folds the artifact this inference is being run ON into the canonical request body, under the [Design notes](README.md#source-notes-393).
#[cfg(not(target_arch = "wasm32"))]
pub fn bind_inference_document(declared: &semio_framework::ContributedInferenceMetadata, command: &InferCommand) -> Result<Vec<u8>, Fault> {
    let Some(binding) = declared.payload.as_ref().and_then(|contract| contract.artifact_binding.as_ref()) else {
        return Ok(command.canonical_payload.clone());
    };
    if binding.encoding == semio_framework::INFERENCE_ARTIFACT_PACK_BYTES {
        return match command.artifact_document.as_ref() {
            Some(document) => Ok(document.pack.clone()),
            None => Err(Fault {
                code: "app.command.rejected".to_string(),
                message: format!("`{}` is artifact-bound: name the artifact to run it on with `artifactId`", declared.inference_schema),
            }),
        };
    }
    if binding.encoding != semio_framework::INFERENCE_ARTIFACT_PACK_BASE64 {
        return Err(Fault {
            code: "app.command.rejected".to_string(),
            message: format!("`{}` declares artifact binding encoding `{}`, which this gateway has no writer for (it writes `{}` and `{}`)", declared.inference_schema, binding.encoding, semio_framework::INFERENCE_ARTIFACT_PACK_BASE64, semio_framework::INFERENCE_ARTIFACT_PACK_BYTES),
        });
    }
    let mut body = if command.canonical_payload.is_empty() {
        semio_framework_pack_json::json!({})
    } else {
        semio_framework_pack_json::parse_bytes(&command.canonical_payload, semio_framework_pack_json::JsonMemberPolicy::Replace).map_err(|error| Fault { code: "app.command.rejected".to_string(), message: format!("`{}` payload is not a JSON object: {error}", declared.inference_schema) })?
    };
    let Some(object) = body.as_object_mut() else {
        return Err(Fault { code: "app.command.rejected".to_string(), message: format!("`{}` payload is not a JSON object", declared.inference_schema) });
    };
    if object.contains_key(&binding.field) {
        return Ok(semio_framework_pack_json::to_string(&body).into_bytes());
    }
    match command.artifact_document.as_ref() {
        Some(document) => {
            object.insert(binding.field.clone(), semio_framework_pack_json::json!({ "pack": encode_base64(&document.pack), "spr": encode_base64(&document.spr) }));
        }
        None if binding.required && object.is_empty() => {
            return Err(Fault {
                code: "app.command.rejected".to_string(),
                message: format!("`{}` is artifact-bound: name the artifact to run it on with `artifactId`, or supply `payload.{}` yourself", declared.inference_schema, binding.field),
            })
        }
        None => {}
    }
    Ok(semio_framework_pack_json::to_string(&body).into_bytes())
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 📤️ Loads the original pair before reading the real guest's media under the same caller scope.
    pub fn export_media_scoped(&mut self, instance: u32, port: String, document: Vec<u8>, document_spr: Vec<u8>, scope: &ActivationScope) -> Result<AppFrame, Fault> {
        let outcome = self.drive_export_media(instance, port, document, document_spr, scope);
        match outcome {
            Err(fault) if fault.code == ACTIVATION_CANCELLED_FAULT_CODE => Err(self.settle_instance_cancellation(instance, fault)),
            outcome => outcome,
        }
    }

    fn drive_export_media(&mut self, instance: u32, port: String, document: Vec<u8>, document_spr: Vec<u8>, scope: &ActivationScope) -> Result<AppFrame, Fault> {
        self.ensure_export_instance(instance, scope)?;
        self.session_documents.remove(&instance);
        scope.enter(ActivationPhase::LoadingDocument)?;
        self.load_archive_carrier(instance, store::DocumentArchivePack { parent_pack: document, parent_spr: document_spr, members: Vec::new() }, scope)?;
        scope.enter(ActivationPhase::ReadingDocument)?;
        self.drive_headless_evaluation(instance, &port, scope)?;
        let frame = self.exchange_one_real_scoped(instance, store::AppCommand::MediaOut { seq: 0, port, request: Vec::new() }, scope)?;
        scope.checkpoint()?;
        match frame {
            store::AppFrame::Media { port, descriptor, data, .. } => Ok(AppFrame::Exported { port, descriptor, data }),
            store::AppFrame::Error { fault, .. } => Err(decode_guest_fault(&fault)),
            other => Err(Self::not_wired("ExportMedia/MediaOut", format!("unexpected real AppFrame variant {other:?}"))),
        }
    }

    /// 📖️ The guest session's live canonical `pack`/`spr` pair — one synchronous guest turn, no reply to wait on.
    pub fn read_artifact_pair(&mut self, instance: u32) -> Result<(Vec<u8>, Vec<u8>), Fault> {
        match self.exchange_one_real(instance, store::AppCommand::ReadDocument { seq: 0 })? {
            store::AppFrame::Document { pack, spr, .. } => Ok((pack, spr)),
            store::AppFrame::Error { fault, .. } => Err(decode_guest_fault(&fault)),
            other => Err(Self::not_wired("ReadArtifact", format!("unexpected real AppFrame variant {other:?}"))),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ArtifactChannel for PluginArtifactChannel {
    /// 💡️ `Infer` never touches the retained command-page lane, so it must not be gated on the [Design notes](README.md#source-notes-456).
    async fn exchange(&mut self, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
        if commands.len() != 1 {
            return Err(Self::not_wired("exchange", format!("expected exactly one command, received {}", commands.len())));
        }
        if !matches!(commands.first(), Some(AppCommand::Infer(_) | AppCommand::ExportMedia { .. })) {
            self.ensure_instance(instance)?;
        }
        let mut frames = Vec::with_capacity(commands.len());
        for command in commands {
            let frame = match command {
                AppCommand::ReadHistory => match self.exchange_one_real(instance, store::AppCommand::ReadHistory { seq: 0 })? {
                    store::AppFrame::HistorySnapshot { history_patch, .. } => {
                        let value = store::pack_rt::decode_wire_value(&history_patch).map_err(|error| Self::not_wired("decoding HistoryPatch", error))?;
                        let patch: semio_framework::kernel::HistoryPatch = semio_framework_value::FromValue::from_value(value).map_err(|error| Self::not_wired("decoding HistoryPatch", error))?;
                        AppFrame::HistorySnapshot(RevisionStamp {
                            artifact_id: self.stamped_artifact_id(),
                            head_edit_id: patch.upserts.iter().find(|entry| entry.applied).map(|entry| entry.action_id.clone()).unwrap_or_default(),
                            cursor: patch.cursor.to_string(),
                        })
                    }
                    other => return Err(Self::not_wired("ReadHistory", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::PureCommand { capability_id, input, view_state } => {
                    let arguments = action_input_arguments(&input).map_err(|detail| Self::not_wired("PureCommand", detail))?;
                    let invocation = if let Some(invocation) = self.addressed_command_invocation(&capability_id, arguments.clone()) {
                        semio_framework::kernel::PureInvocation::Command(invocation)
                    } else {
                        let invocation = self.addressed_action_invocation(&capability_id, || Ok(arguments))?;
                        semio_framework::kernel::PureInvocation::Action(invocation)
                    };
                    let request = semio_framework::kernel::PureCommandRequest { invocation, view_state };
                    let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&request));
                    match self.exchange_one_real(
                        instance,
                        store::AppCommand::PureCommand { seq: 0, command, head: Vec::new() },
                    )? {
                        store::AppFrame::Emit { document_ops, config_ops, draft_ops, child_ops, output, .. } => {
                            let (ops, warnings) = headless_agent_ops(&capability_id, PreparedOps { document: ops_pack_lane(document_ops)?, config: ops_pack_lane(config_ops)?, draft: ops_pack_lane(draft_ops)?, children: child_ops })?;
                            let output = if output.is_empty() {
                                None
                            } else {
                                let value = store::pack_rt::decode_wire_value(&output).map_err(|error| Self::not_wired("decoding command output", error))?;
                                Some(value.into())
                            };
                            AppFrame::Emit { ops, warnings, output }
                        }
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("PureCommand", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                }
                AppCommand::TransactionPrepare { txn_id, ops, origin: _origin } => {
                    if !ops.config.is_empty() || !ops.draft.is_empty() {
                        return Err(Self::not_wired("TransactionPrepare", "a headless agent's transaction carries document operations only; its preview (`headless_agent_ops`) already kept config/draft view state in the shell"));
                    }
                    match self.exchange_one_real(
                        instance,
                        store::AppCommand::TransactionPrepare { seq: 0, txn_id: txn_id.clone(), mutation_id: String::new(), payload: Vec::new(), prepared_ops: ops.document, origin: Vec::new(), prepared_child_ops: ops.children },
                    )? {
                        store::AppFrame::TransactionPrepared { txn_id, rejection, .. } if rejection.is_empty() => AppFrame::TransactionPrepared { txn_id },
                        store::AppFrame::TransactionPrepared { rejection, .. } => return Err(decode_guest_fault(&rejection)),
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("TransactionPrepare", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                }
                AppCommand::TransactionCommit { txn_id } => match self.exchange_one_real(instance, store::AppCommand::TransactionCommit { seq: 0, txn_id: txn_id.clone() })? {
                    store::AppFrame::TransactionCommitted { txn_id, edit_id } => AppFrame::TransactionCommitted { txn_id, edit_id, relay: None, output: None },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionCommit", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::TransactionRollback { txn_id } => match self.exchange_one_real(instance, store::AppCommand::TransactionRollback { seq: 0, txn_id: txn_id.clone() })? {
                    store::AppFrame::TransactionRolledBack { txn_id } => AppFrame::TransactionRolledBack { txn_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionRollback", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::TransactionUndo { group_id } => match self.exchange_one_real(instance, store::AppCommand::TransactionUndo { seq: 0, group_id: group_id.clone() })? {
                    store::AppFrame::Done { .. } => AppFrame::TransactionUndone { group_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionUndo", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::Infer(command) => {
                    let result = Box::pin(self.infer_real(&command)).await?;
                    AppFrame::Inferred { inference_schema: result.inference_schema, complete: result.complete, payload: result.canonical_payload }
                }
                AppCommand::TransactionRedo { group_id } => match self.exchange_one_real(instance, store::AppCommand::TransactionRedo { seq: 0, group_id: group_id.clone() })? {
                    store::AppFrame::Done { .. } => AppFrame::TransactionRedone { group_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionRedo", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::ExportMedia { port, document, document_spr } => self.export_media_scoped(instance, port, document, document_spr, &ActivationScope::detached())?,
                AppCommand::ReadArtifact => {
                    let (pack, spr) = self.read_artifact_pair(instance)?;
                    AppFrame::Artifact { pack, spr }
                }
            };
            frames.push(frame);
        }
        Ok(frames)
    }

    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        self.ensure_instance_scoped(instance, scope)
    }
}
