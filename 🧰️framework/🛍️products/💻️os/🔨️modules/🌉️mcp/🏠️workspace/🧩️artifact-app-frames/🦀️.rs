//! 🧩️ App-command and app-frame helpers plus the `ArtifactChannel` implementation of the plugin channel.

#[cfg(not(target_arch = "wasm32"))]
use crate::plugin_artifact_channel::{PREVIEWED_TICKETS_MAXIMUM, PluginArtifactChannel, ViewLanes, checked_archive_carrier, headless_agent_ops};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::base64_codec::encode_base64;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::reports::RevisionStamp;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_port::channel_port::{NOTICE_WARNING_PREFIX, VIEW_SESSION_WARNING, ViewReply, ViewRequest, AGENT_LANE_VIEW_ONLY_FAULT_CODE, COMMAND_NO_EFFECT_FAULT_CODE, ACTIVATION_CANCELLED_FAULT_CODE, ActivationPhase, ActivationScope, AppCommand, AppFrame, ArtifactChannel, DocumentReplacement, Fault, InferCommand, PreparedOps, REPLACEMENT_NOTICE, action_input_arguments};

#[cfg(not(target_arch = "wasm32"))]
pub use semio_os_mcp_frame_projection::{app_command_seq_mut, app_frame_reply_seq, app_frame_is_transaction_terminal, app_frame_tag, ingress_fault_text, shell_app_frame_payload, shell_lane_fault, effect_shape, named_shapes, decode_guest_fault, document_backbone_payload};

#[cfg(not(target_arch = "wasm32"))]
fn framework_history_wire(action: semio_os_mcp_port::channel_port::FrameworkHistoryAction) -> Vec<u8> {
    use semio_os_mcp_port::channel_port::FrameworkHistoryAction;
    use semio_framework_value::DslValue;
    let (verb, args) = match action {
        FrameworkHistoryAction::CreateAlternative { name } => ("createAlternative", vec![("name".into(), DslValue::String(name))]),
        FrameworkHistoryAction::CommitCheckpoint { message } => ("commitCheckpoint", message.into_iter().map(|message| ("message".into(), DslValue::String(message))).collect()),
    };
    store::pack_rt::encode_wire_value(&DslValue::Object(vec![
        ("action".into(), DslValue::String(verb.into())),
        ("args".into(), DslValue::Object(args)),
    ]))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod framework_history_wire_tests {
    use super::*;
    use semio_os_mcp_port::channel_port::FrameworkHistoryAction;
    #[test]
    fn history_actions_encode_the_guest_artifact_action_contract() {
        for (action, expected) in [
            (FrameworkHistoryAction::CreateAlternative { name: "Branch α".into() }, serde_json::json!({"action":"createAlternative","args":{"name":"Branch α"}})),
            (FrameworkHistoryAction::CommitCheckpoint { message: None }, serde_json::json!({"action":"commitCheckpoint","args":{}})),
            (FrameworkHistoryAction::CommitCheckpoint { message: Some("Review α".into()) }, serde_json::json!({"action":"commitCheckpoint","args":{"message":"Review α"}})),
        ] {
            let decoded = store::pack_rt::decode_wire_value(&framework_history_wire(action)).expect("packed action");
            assert_eq!(serde_json::Value::from(decoded), expected);
        }
    }
}

/// 🔁️ What one `exchange_one_turn` produced: the command's terminal frame, or an honest "this
/// command owes another turn". Keeping these apart from `Fault` is what lets the loop above bound
/// the NUMBER of turns without having to read a fault's code to decide whether to continue.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum CommandTurn {
    Settled(store::AppFrame),
    MoreWork,
}

/// 📤️ Splits the replacement a preview reports inside its output from what the caller reads.
#[cfg(not(target_arch = "wasm32"))]
fn take_replacement(output: &mut semio_framework_value::DslValue) -> Result<Option<DocumentReplacement>, String> {
    use semio_framework_value::DslValue;
    let DslValue::Object(fields) = output else { return Ok(None) };
    let Some(index) = fields.iter().position(|(key, _)| key == "replacement") else { return Ok(None) };
    let DslValue::Object(parts) = fields.remove(index).1 else { return Err("the previewed replacement is no record".to_string()) };
    let bytes = |name: &str| match parts.iter().find(|(key, _)| key == name) {
        Some((_, DslValue::Bytes(bytes))) => Ok(bytes.clone()),
        _ => Err(format!("the previewed replacement has no {name} bytes")),
    };
    Ok(Some(DocumentReplacement { pack: bytes("pack")?, spr: bytes("spr")? }))
}

/// 🛂️ Whether this process may submit a command envelope into a guest's paged ingress at all — the [Design notes](README.md#source-notes-302).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn persistent_command_completion_port_ready() -> bool {
    semio_framework::kernel::COMMAND_MAXIMUM_PAGES != 0 && semio_framework::kernel::COMMAND_MAXIMUM_BYTES >= semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES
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
    if binding.encoding != semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER {
        return Err(Fault {
            code: "app.command.rejected".to_string(),
            message: format!("`{}` declares artifact binding encoding `{}`, which this gateway has no writer for (it writes `{}` and `{}`)", declared.inference_schema, binding.encoding, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, semio_framework::INFERENCE_ARTIFACT_PACK_BYTES),
        });
    }
    let body = if command.canonical_payload.is_empty() { b"{}".to_vec() } else { command.canonical_payload.clone() };
    if binding.required && command.artifact_document.is_none() {
        return Err(Fault {
            code: "app.command.rejected".to_string(),
            message: format!("`{}` is artifact-bound: name the artifact to run it on with `artifactId`", declared.inference_schema),
        });
    }
    Ok(body)
}

/// 🧳️ The dependency members of one inference request: every owned member of the bound document and, for a parameterised binding, its snapshot pack.
#[cfg(not(target_arch = "wasm32"))]
pub fn inference_dependencies<'c>(declared: &semio_framework::ContributedInferenceMetadata, command: &'c InferCommand) -> Vec<(String, &'c [u8])> {
    let Some(document) = command.artifact_document.as_ref() else { return Vec::new() };
    let member = declared.payload.as_ref().and_then(|contract| contract.artifact_binding.as_ref()).is_some_and(|binding| binding.encoding == semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER);
    let own = member.then(|| (semio_framework::INFERENCE_DOCUMENT_DEPENDENCY.to_string(), document.pack.as_slice()));
    own.into_iter().chain(document.children.iter().map(|(name, pack)| (name.clone(), pack.as_slice()))).collect()
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 📤️ Loads the original pair before reading the real guest's media under the same caller scope.
    pub fn export_media_scoped(&mut self, instance: u32, port: String, document: Vec<u8>, document_spr: Vec<u8>, scope: &ActivationScope) -> Result<AppFrame, Fault> {
        let outcome = self.drive_export_media(instance, port, document, document_spr, None, scope);
        match outcome {
            Err(fault) if fault.code == ACTIVATION_CANCELLED_FAULT_CODE => Err(self.settle_instance_cancellation(instance, fault)),
            outcome => outcome,
        }
    }

    /// 📦️ Exports through the selected canonical pair and its sealed owned-member archive.
    pub fn export_media_with_archive_scoped(&mut self, instance: u32, port: String, document: Vec<u8>, document_spr: Vec<u8>, archive: &[u8], scope: &ActivationScope) -> Result<AppFrame, Fault> {
        let outcome = self.drive_export_media(instance, port, document, document_spr, Some(archive), scope);
        match outcome {
            Err(fault) if fault.code == ACTIVATION_CANCELLED_FAULT_CODE => Err(self.settle_instance_cancellation(instance, fault)),
            outcome => outcome,
        }
    }

    fn drive_export_media(&mut self, instance: u32, port: String, document: Vec<u8>, document_spr: Vec<u8>, archive: Option<&[u8]>, scope: &ActivationScope) -> Result<AppFrame, Fault> {
        self.ensure_export_instance(instance, scope)?;
        self.session_documents.remove(&instance);
        scope.enter(ActivationPhase::LoadingDocument)?;
        let carrier = match archive {
            Some(bytes) => checked_archive_carrier(bytes, &document, &document_spr)?,
            None => store::DocumentArchivePack { parent_pack: document, parent_spr: document_spr, members: Vec::new() },
        };
        self.load_archive_carrier(instance, carrier, scope)?;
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
        self.read_artifact_pair_scoped(instance, &ActivationScope::detached())
    }

    /// 📖️ [`Self::read_artifact_pair`] under `scope`'s progress and cancel.
    pub fn read_artifact_pair_scoped(&mut self, instance: u32, scope: &ActivationScope) -> Result<(Vec<u8>, Vec<u8>), Fault> {
        let value = self.read_state_whole(instance, serde_json::json!({ "part": "files" }), scope)?;
        store::decode_document_files(&value).map_err(|refusal| Self::not_wired("ReadArtifact", format!("{refusal:?}")))
    }

    /// 🪓️ One `ReadState` value of any size, joined from bounded pieces. It starts again when the value changes underneath,
    /// reports the joined share as it goes, and releases the guest's held value when it is cancelled.
    pub fn read_state_whole(&mut self, instance: u32, query: serde_json::Value, scope: &ActivationScope) -> Result<Vec<u8>, Fault> {
        self.read_state_in_pieces(instance, query, store::CHUNKED_READ_BYTES, scope)
    }

    /// 🧩️ [`Self::read_state_whole`] with pieces of at most `piece_bytes`.
    pub fn read_state_in_pieces(&mut self, instance: u32, query: serde_json::Value, piece_bytes: u64, scope: &ActivationScope) -> Result<Vec<u8>, Fault> {
        for _ in 0..CHUNKED_READ_ATTEMPTS {
            let mut join = store::ChunkedReadJoin::default();
            loop {
                if let Err(fault) = scope.checkpoint() {
                    let release = serde_json::json!({ "part": query["part"], "release": true });
                    let _ = self.exchange_one_real(instance, store::AppCommand::ReadState { seq: 0, query: release.to_string().into_bytes() });
                    return Err(fault);
                }
                let mut piece = query.clone();
                piece["offset"] = join.offset().into();
                piece["length"] = piece_bytes.into();
                let answer = match self.exchange_one_real_scoped(instance, store::AppCommand::ReadState { seq: 0, query: piece.to_string().into_bytes() }, scope)? {
                    store::AppFrame::State { state, .. } => state,
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(unexpected_frame("ReadState", other)),
                };
                match join.push(&answer) {
                    Ok(done) => {
                        let _ = scope.advance(ActivationPhase::ReadingDocument, join.fraction());
                        if done {
                            return join.finish().map_err(|refusal| Self::not_wired("ReadState", format!("{refusal:?}")));
                        }
                    }
                    Err(store::ChunkedReadRefusal::Changed) => break,
                    Err(refusal) => return Err(Self::not_wired("ReadState", format!("{refusal:?}"))),
                }
            }
        }
        Err(Fault { code: semio_os_mcp_port::channel_port::READ_KEPT_CHANGING_FAULT_CODE.to_string(), message: format!("the value changed during each of {CHUNKED_READ_ATTEMPTS} reads") })
    }
}

/// 🔁️ How often a read that keeps changing underneath starts again.
#[cfg(not(target_arch = "wasm32"))]
const CHUNKED_READ_ATTEMPTS: usize = 4;

/// 🚨️ The fault a guest answered, or a named refusal for a frame this command never expects.
#[cfg(not(target_arch = "wasm32"))]
fn unexpected_frame(command: &str, frame: store::AppFrame) -> Fault {
    match frame {
        store::AppFrame::Error { fault, .. } => decode_guest_fault(&fault),
        other => PluginArtifactChannel::not_wired(command, format!("unexpected real AppFrame variant {other:?}")),
    }
}

/// 🪟️ Whether a previewing guest's refusal means the verb has no transaction to preview and runs statefully in the view
/// session: it changes only view state, or in this state only presents something.
#[cfg(not(target_arch = "wasm32"))]
pub fn runs_in_view_session_instead(fault_code: &str) -> bool {
    fault_code == AGENT_LANE_VIEW_ONLY_FAULT_CODE || fault_code == COMMAND_NO_EFFECT_FAULT_CODE
}

/// 🎞️ The preview of such a verb: no operation, marked to run in the view session.
#[cfg(not(target_arch = "wasm32"))]
fn view_session_preview() -> AppFrame {
    AppFrame::Emit { ops: PreparedOps::default(), warnings: vec![VIEW_SESSION_WARNING.to_string()], output: None }
}

/// ⏳️ The packed `ArtifactCommand` of one document history verb.
#[cfg(not(target_arch = "wasm32"))]
fn history_verb_wire(verb: &str, args: &serde_json::Value) -> Vec<u8> {
    use semio_framework_value::DslValue;
    let args = action_input_arguments(args).unwrap_or_default();
    store::pack_rt::encode_wire_value(&DslValue::Object(vec![
        ("action".into(), DslValue::String(verb.into())),
        ("args".into(), DslValue::Object(args.into_iter().collect())),
    ]))
}

/// 📖️ The head edit id and command cursor of a `revision` state part; `None` when the bytes are not one.
#[cfg(not(target_arch = "wasm32"))]
fn revision_of(bytes: &[u8]) -> Option<(String, String)> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    Some((value["headEditId"].as_str()?.to_string(), value["cursor"].as_u64()?.to_string()))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod revision_part_tests {
    #[test]
    fn a_revision_part_reads_as_the_shared_cases_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/revision-part.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let read = super::revision_of(case["part"].to_string().as_bytes());
            assert_eq!(read.map(|(head, cursor)| serde_json::json!({ "headEditId": head, "cursor": cursor })), (!case["stamp"].is_null()).then(|| case["stamp"].clone()), "{}", case["id"]);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 🏷️ The guest's revision stamp, read through the constant-size `revision` state part instead of the whole history patch.
    fn read_revision_stamp(&mut self, instance: u32, scope: &ActivationScope) -> Result<RevisionStamp, Fault> {
        let bytes = self.read_state_whole(instance, serde_json::json!({ "part": "revision" }), scope)?;
        let (head_edit_id, cursor) = revision_of(&bytes).ok_or_else(|| Self::not_wired("ReadState", "the revision part is not a revision"))?;
        Ok(RevisionStamp { artifact_id: self.stamped_artifact_id(), head_edit_id, cursor })
    }

    fn read_history_patch(&mut self, instance: u32, scope: &ActivationScope) -> Result<serde_json::Value, Fault> {
        match self.exchange_one_real_scoped(instance, store::AppCommand::ReadHistory { seq: 0 }, scope)? {
            store::AppFrame::HistorySnapshot { history_patch, .. } => store::pack_rt::decode_wire_value(&history_patch).map(serde_json::Value::from).map_err(|error| Self::not_wired("decoding HistoryPatch", error)),
            other => Err(unexpected_frame("ReadHistory", other)),
        }
    }

    fn run_history_verb(&mut self, instance: u32, verb: &str, args: &serde_json::Value, scope: &ActivationScope) -> Result<(), Fault> {
        let command = if matches!(verb, "revertToCommand" | "setHistoryCommandFilter") {
            let arguments = action_input_arguments(args).map_err(|detail| Self::not_wired("HistoryVerb", detail))?;
            let invocation = self.addressed_action_invocation(&format!("framework.{verb}"), || Ok(arguments))?;
            let mut view = semio_framework::ViewModel::new(semio_framework::Locale::En, semio_framework::Terminology::Native);
            view.active_mode_id = Some(invocation.address.mode_id.clone());
            view.window_instances = vec![semio_framework::ViewWindowInstance { id: invocation.address.window_instance_id.clone(), window_kind_id: invocation.address.window_instance_id.clone() }];
            let view_state = semio_os_mcp_port::channel_port::OwnedViewModel::from(view);
            store::AppCommand::Command { seq: 0, command: store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation)), view_state: store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&view_state)) }
        } else {
            store::AppCommand::ArtifactCommand { seq: 0, command: history_verb_wire(verb, args) }
        };
        match self.exchange_one_real_scoped(instance, command, scope)? {
            store::AppFrame::Invocation { .. } => Ok(()),
            other => Err(unexpected_frame("HistoryVerb", other)),
        }
    }

    /// 📥️ Plays the host for a history verb that crossed a document load; answers whether a document was loaded back.
    fn load_restored_documents(&mut self, instance: u32, scope: &ActivationScope) -> Result<bool, Fault> {
        let restored = self.take_restored_documents();
        for effect in &restored {
            let semio_framework::kernel::Effect::LoadDocument { pack, .. } = effect else { continue };
            let archive = ::semio_framework_async::poll::resolve_ready(store::decode_document_archive_bytes(pack)).map_err(|error| Self::not_wired("decoding the restored document", error))?;
            self.load_archive_carrier(instance, archive, scope)?;
        }
        Ok(!restored.is_empty())
    }

    fn hold_view_lanes(&mut self, instance: u32, txn_id: &str, lanes: ViewLanes) {
        if !lanes.config.is_empty() || !lanes.draft.is_empty() || lanes.held != 0 {
            self.held_view_lanes.insert((instance, txn_id.to_string()), lanes);
        }
    }

    /// 🪟️ Applies the view lanes of a committed verb; a refused apply undoes the document commit, so a verb
    /// takes effect whole or not at all.
    fn apply_held_view_lanes(&mut self, instance: u32, txn_id: &str, scope: &ActivationScope) -> Result<(), Fault> {
        let Some(ViewLanes { config, draft, held }) = self.held_view_lanes.remove(&(instance, txn_id.to_string())) else { return Ok(()) };
        let command = store::AppCommand::ApplyViewOps { seq: 0, held, config_ops: store::os_spr::io::binary::causal::encode_ops_vec(&config), draft_ops: store::os_spr::io::binary::causal::encode_ops_vec(&draft) };
        let fault = match self.exchange_one_real_scoped(instance, command, scope) {
            Ok(store::AppFrame::Done { .. }) => return Ok(()),
            Ok(other) => unexpected_frame("ApplyViewOps", other),
            Err(fault) => fault,
        };
        self.exchange_one_real_scoped(instance, store::AppCommand::TransactionUndo { seq: 0, group_id: txn_id.to_string() }, scope)?;
        Err(fault)
    }

    fn conflict_state(&mut self, instance: u32, command: store::AppCommand, scope: &ActivationScope) -> Result<AppFrame, Fault> {
        match self.exchange_one_real_scoped(instance, command, scope)? {
            store::AppFrame::Conflicts { conflicts, .. } => store::pack_rt::decode_wire_value(&conflicts).map(|value| AppFrame::State(value.into())).map_err(|error| Self::not_wired("decoding conflicts", error)),
            other => Err(unexpected_frame("ReadConflicts", other)),
        }
    }

    /// 🗳️ Tells a fresh guest a merge choice (`SetMergePolicy` or `ResolveConflict`) its session already made.
    pub fn replay_merge_choice(&mut self, instance: u32, choice: AppCommand, scope: &ActivationScope) -> Result<(), Fault> {
        let command = match choice {
            AppCommand::SetMergePolicy { policy } => store::AppCommand::SetMergePolicy { seq: 0, policy },
            AppCommand::ResolveConflict { conflict_id, resolution } => store::AppCommand::ResolveConflict { seq: 0, conflict_id, resolution },
            _ => return Err(Self::not_wired("merge choice replay", "the command makes no merge choice")),
        };
        self.conflict_write(instance, command, scope)
    }

    fn conflict_write(&mut self, instance: u32, command: store::AppCommand, scope: &ActivationScope) -> Result<(), Fault> {
        match self.exchange_one_real_scoped(instance, command, scope)? {
            store::AppFrame::Error { fault, .. } => Err(decode_guest_fault(&fault)),
            _ => Ok(()),
        }
    }
}

impl ArtifactChannel for PluginArtifactChannel {
    /// 💡️ `Infer` never touches the retained command-page lane, so it must not be gated on the [Design notes](README.md#source-notes-456).
    async fn exchange(&mut self, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
        self.exchange_scoped(instance, commands, &ActivationScope::detached()).await
    }

    async fn exchange_scoped(&mut self, instance: u32, commands: Vec<AppCommand>, scope: &ActivationScope) -> Result<Vec<AppFrame>, Fault> {
        scope.checkpoint()?;
        if commands.len() != 1 {
            return Err(Self::not_wired("exchange", format!("expected exactly one command, received {}", commands.len())));
        }
        if !matches!(commands.first(), Some(AppCommand::Infer(_) | AppCommand::ExportMedia { .. })) {
            self.ensure_instance_scoped(instance, scope)?;
        }
        let mut frames = Vec::with_capacity(commands.len());
        for command in commands {
            let frame = match command {
                AppCommand::View(ViewRequest::Run { capability_id, input, view_state }) => AppFrame::View(self.run_view_verb(instance, &capability_id, &input, view_state, scope)?),
                AppCommand::View(ViewRequest::ReadSelection) => AppFrame::View(ViewReply::Selection(self.read_view_selection(instance, scope)?)),
                AppCommand::ReadHistory => AppFrame::HistorySnapshot(self.read_revision_stamp(instance, scope)?),
                AppCommand::FrameworkHistory { action } => {
                    let command = framework_history_wire(action);
                    match self.exchange_one_real_scoped(instance, store::AppCommand::ArtifactCommand { seq: 0, command }, scope)? {
                        store::AppFrame::Invocation { .. } => {},
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("FrameworkHistory", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                    AppFrame::HistorySnapshot(self.read_revision_stamp(instance, scope)?)
                },
                AppCommand::PureCommand { capability_id, input, view_state } => {
                    let arguments = action_input_arguments(&input).map_err(|detail| Self::not_wired("PureCommand", detail))?;
                    let invocation = if let Some(invocation) = self.addressed_command_invocation(&capability_id, arguments.clone()) {
                        semio_framework::kernel::PureInvocation::Command(invocation)
                    } else {
                        let invocation = self.addressed_action_invocation(&capability_id, || Ok(arguments))?;
                        semio_framework::kernel::PureInvocation::Action(invocation)
                    };
                    let mut request = semio_framework::kernel::PureCommandRequest { invocation, view_state: view_state.as_deref().cloned(), expected_document_witness: None };
                    let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&request));
                    drop(request.view_state.take().map(semio_os_mcp_port::channel_port::OwnedViewModel::from));
                    let reply = self.exchange_one_real_scoped(instance, store::AppCommand::PureCommand { seq: 0, command, head: Vec::new() }, scope);
                    match reply {
                    Err(fault) if runs_in_view_session_instead(&fault.code) => view_session_preview(),
                    reply => match reply? {
                        store::AppFrame::Emit { document_ops, config_ops, draft_ops, child_ops, output, .. } => {
                            let (ops, warnings) = headless_agent_ops(PreparedOps { document: ops_pack_lane(document_ops)?, config: ops_pack_lane(config_ops)?, draft: ops_pack_lane(draft_ops)?, children: child_ops });
                            let mut replacement = None;
                            let output: Option<serde_json::Value> = if output.is_empty() {
                                None
                            } else {
                                let mut value = store::pack_rt::decode_wire_value(&output).map_err(|error| Self::not_wired("decoding command output", error))?;
                                replacement = take_replacement(&mut value).map_err(|detail| Self::not_wired("PureCommand", detail))?;
                                Some(value.into())
                            };
                            let mut warnings = warnings;
                            if let Some(output) = &output {
                                warnings.extend(output["notices"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str).map(|notice| format!("{NOTICE_WARNING_PREFIX}{notice}")));
                                if let Some(ticket) = output["heldViewLanes"].as_str().and_then(|ticket| ticket.parse::<u64>().ok()).filter(|ticket| *ticket != 0) {
                                    self.previewed_tickets.push_back((instance, ops.clone(), ticket));
                                    while self.previewed_tickets.len() > PREVIEWED_TICKETS_MAXIMUM {
                                        self.previewed_tickets.pop_front();
                                    }
                                }
                            }
                            match replacement {
                                Some(replacement) => {
                                    warnings.push(REPLACEMENT_NOTICE.to_string());
                                    AppFrame::Replacement { ops, replacement, warnings, output }
                                }
                                None => AppFrame::Emit { ops, warnings, output },
                            }
                        }
                        store::AppFrame::Error { fault, .. } => {
                            let fault = decode_guest_fault(&fault);
                            if !runs_in_view_session_instead(&fault.code) {
                                return Err(fault);
                            }
                            view_session_preview()
                        }
                        other => return Err(Self::not_wired("PureCommand", format!("unexpected real AppFrame variant {other:?}"))),
                    },
                    }
                }
                AppCommand::ReplaceDocument { pack, spr } => {
                    self.replace_document(instance, &pack, &spr, scope)?;
                    AppFrame::DocumentReplaced
                }
                AppCommand::ApproveReplacement { .. } => return Err(Self::not_wired("ApproveReplacement", "a headless replacement is loaded with ReplaceDocument".to_string())),
                AppCommand::TransactionPrepare { txn_id, ops, origin: _origin } => {
                    let held = self.previewed_tickets.iter().rposition(|(previewed, previewed_ops, _)| *previewed == instance && *previewed_ops == ops).and_then(|index| self.previewed_tickets.remove(index)).map_or(0, |(_, _, ticket)| ticket);
                    let view_lanes = ViewLanes { config: ops.config, draft: ops.draft, held };
                    match self.exchange_one_real_scoped(
                        instance,
                        store::AppCommand::TransactionPrepare { seq: 0, txn_id: txn_id.clone(), mutation_id: String::new(), payload: Vec::new(), prepared_ops: ops.document, origin: Vec::new(), prepared_child_ops: ops.children },
                        scope,
                    )? {
                        store::AppFrame::TransactionPrepared { txn_id, rejection, .. } if rejection.is_empty() => {
                            self.hold_view_lanes(instance, &txn_id, view_lanes);
                            AppFrame::TransactionPrepared { txn_id }
                        }
                        store::AppFrame::TransactionPrepared { rejection, .. } => return Err(decode_guest_fault(&rejection)),
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("TransactionPrepare", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                }
                AppCommand::TransactionCommit { txn_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionCommit { seq: 0, txn_id: txn_id.clone() }, scope)? {
                    store::AppFrame::TransactionCommitted { txn_id, edit_id } => {
                        self.apply_held_view_lanes(instance, &txn_id, scope)?;
                        AppFrame::TransactionCommitted { txn_id, edit_id, relay: None, output: None, follow_up: false }
                    }
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionCommit", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::TransactionRollback { txn_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionRollback { seq: 0, txn_id: txn_id.clone() }, scope)? {
                    store::AppFrame::TransactionRolledBack { txn_id } => {
                        self.held_view_lanes.remove(&(instance, txn_id.clone()));
                        AppFrame::TransactionRolledBack { txn_id }
                    }
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionRollback", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::TransactionUndo { group_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionUndo { seq: 0, group_id: group_id.clone() }, scope)? {
                    store::AppFrame::Done { .. } => AppFrame::TransactionUndone { group_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionUndo", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::Infer(command) => {
                    let (result, payload) = Box::pin(self.infer_real(&command)).await?;
                    AppFrame::Inferred { inference_schema: result.inference_schema, complete: result.complete, payload }
                }
                AppCommand::TransactionRedo { group_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionRedo { seq: 0, group_id: group_id.clone() }, scope)? {
                    store::AppFrame::Done { .. } => AppFrame::TransactionRedone { group_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionRedo", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::ExportMedia { port, document, document_spr } => self.export_media_scoped(instance, port, document, document_spr, scope)?,
                AppCommand::ReadArtifact => {
                    let (pack, spr) = self.read_artifact_pair_scoped(instance, scope)?;
                    AppFrame::Artifact { pack, spr }
                }
                AppCommand::ReadChildHeads => AppFrame::ChildHeads(self.read_child_heads(instance, scope)?),
                AppCommand::ReadHistoryPatch => AppFrame::State(self.read_history_patch(instance, scope)?),
                AppCommand::HistoryVerb { verb, args } => {
                    self.take_restored_documents();
                    self.run_history_verb(instance, &verb, &args, scope)?;
                    let patch = self.read_history_patch(instance, scope)?;
                    AppFrame::State(if self.load_restored_documents(instance, scope)? { self.read_history_patch(instance, scope)? } else { patch })
                }
                AppCommand::ReadConfigState => match self.exchange_one_real_scoped(instance, store::AppCommand::ReadConfig { seq: 0 }, scope)? {
                    store::AppFrame::Config { pack, spr, ops, .. } => AppFrame::State(serde_json::json!({ "ops": ops, "pack": encode_base64(&pack), "spr": encode_base64(&spr) })),
                    other => return Err(unexpected_frame("ReadConfig", other)),
                },
                AppCommand::ReadDraftState => match self.exchange_one_real_scoped(instance, store::AppCommand::ReadDraft { seq: 0 }, scope)? {
                    store::AppFrame::Draft { pack, spr, ops, .. } => AppFrame::State(serde_json::json!({ "ops": ops, "pack": encode_base64(&pack), "spr": encode_base64(&spr) })),
                    other => return Err(unexpected_frame("ReadDraft", other)),
                },
                AppCommand::ReadSnapshotPack { query } => AppFrame::SnapshotPack(self.read_state_whole(instance, query, scope)?),
                AppCommand::ReadWindowConfigState => match self.exchange_one_real_scoped(instance, store::AppCommand::ReadWindowConfigs { seq: 0 }, scope)? {
                    store::AppFrame::WindowConfigs { entries, .. } => AppFrame::State(entries.iter().map(|entry| serde_json::json!({ "windowId": entry.window_id, "windowKindId": entry.window_kind_id, "envelope": encode_base64(&entry.envelope_pack) })).collect()),
                    other => return Err(unexpected_frame("ReadWindowConfigs", other)),
                },
                AppCommand::ReadDecodedState { query } => AppFrame::State(serde_json::from_slice(&self.read_state_whole(instance, query, scope)?).map_err(|error| Self::not_wired("decoding the app state", error))?),
                AppCommand::ReadConflictState => self.conflict_state(instance, store::AppCommand::ReadConflicts { seq: 0 }, scope)?,
                AppCommand::ResolveConflict { conflict_id, resolution } => {
                    self.conflict_write(instance, store::AppCommand::ResolveConflict { seq: 0, conflict_id, resolution }, scope)?;
                    self.conflict_state(instance, store::AppCommand::ReadConflicts { seq: 0 }, scope)?
                }
                AppCommand::SetMergePolicy { policy } => {
                    self.conflict_write(instance, store::AppCommand::SetMergePolicy { seq: 0, policy }, scope)?;
                    self.conflict_state(instance, store::AppCommand::ReadConflicts { seq: 0 }, scope)?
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod view_session_refusal_laws {
    /// 🪟️ Which preview refusals send a verb to the view session, as the language-neutral corpus names them.
    #[test]
    fn preview_refusals_route_to_the_view_session_as_the_corpus_says() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/view-only-refusals.json")).expect("corpus");
        for row in rows.as_array().expect("rows") {
            assert_eq!(super::runs_in_view_session_instead(row["code"].as_str().expect("code")), row["viewSession"] == true, "{row}");
        }
    }
}
