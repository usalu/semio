//! 🧩️ App-command and app-frame helpers plus the `ArtifactChannel` implementation of the plugin channel.

#[cfg(not(target_arch = "wasm32"))]
use crate::plugin_artifact_channel::{PluginArtifactChannel, checked_archive_carrier, headless_agent_ops};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::base64_codec::encode_base64;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::reports::RevisionStamp;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_port::channel_port::{ACTIVATION_CANCELLED_FAULT_CODE, ActivationPhase, ActivationScope, AppCommand, AppFrame, ArtifactChannel, Fault, InferCommand, PreparedOps, action_input_arguments};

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
                AppCommand::ReadHistory => match self.exchange_one_real_scoped(instance, store::AppCommand::ReadHistory { seq: 0 }, scope)? {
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
                AppCommand::FrameworkHistory { action } => {
                    let command = framework_history_wire(action);
                    match self.exchange_one_real_scoped(instance, store::AppCommand::ArtifactCommand { seq: 0, command }, scope)? {
                        store::AppFrame::Invocation { .. } => {},
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("FrameworkHistory", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                    match self.exchange_one_real_scoped(instance, store::AppCommand::ReadHistory { seq: 0 }, scope)? {
                        store::AppFrame::HistorySnapshot { history_patch, .. } => {
                            let value = store::pack_rt::decode_wire_value(&history_patch).map_err(|error| Self::not_wired("decoding HistoryPatch", error))?;
                            let patch: semio_framework::kernel::HistoryPatch = semio_framework_value::FromValue::from_value(value).map_err(|error| Self::not_wired("decoding HistoryPatch", error))?;
                            AppFrame::HistorySnapshot(RevisionStamp {
                                artifact_id: self.stamped_artifact_id(),
                                head_edit_id: patch.upserts.iter().find(|entry| entry.applied).map(|entry| entry.action_id.clone()).unwrap_or_default(),
                                cursor: patch.cursor.to_string(),
                            })
                        }
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("ReadHistory", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                },
                AppCommand::PureCommand { capability_id, input, view_state } => {
                    let arguments = action_input_arguments(&input).map_err(|detail| Self::not_wired("PureCommand", detail))?;
                    let invocation = if let Some(invocation) = self.addressed_command_invocation(&capability_id, arguments.clone()) {
                        semio_framework::kernel::PureInvocation::Command(invocation)
                    } else {
                        let invocation = self.addressed_action_invocation(&capability_id, || Ok(arguments))?;
                        semio_framework::kernel::PureInvocation::Action(invocation)
                    };
                    let request = semio_framework::kernel::PureCommandRequest { invocation, view_state, expected_document_witness: None };
                    let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&request));
                    match self.exchange_one_real_scoped(
                        instance,
                        store::AppCommand::PureCommand { seq: 0, command, head: Vec::new() },
                        scope,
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
                    match self.exchange_one_real_scoped(
                        instance,
                        store::AppCommand::TransactionPrepare { seq: 0, txn_id: txn_id.clone(), mutation_id: String::new(), payload: Vec::new(), prepared_ops: ops.document, origin: Vec::new(), prepared_child_ops: ops.children },
                        scope,
                    )? {
                        store::AppFrame::TransactionPrepared { txn_id, rejection, .. } if rejection.is_empty() => AppFrame::TransactionPrepared { txn_id },
                        store::AppFrame::TransactionPrepared { rejection, .. } => return Err(decode_guest_fault(&rejection)),
                        store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                        other => return Err(Self::not_wired("TransactionPrepare", format!("unexpected real AppFrame variant {other:?}"))),
                    }
                }
                AppCommand::TransactionCommit { txn_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionCommit { seq: 0, txn_id: txn_id.clone() }, scope)? {
                    store::AppFrame::TransactionCommitted { txn_id, edit_id } => AppFrame::TransactionCommitted { txn_id, edit_id, relay: None, output: None },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionCommit", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::TransactionRollback { txn_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionRollback { seq: 0, txn_id: txn_id.clone() }, scope)? {
                    store::AppFrame::TransactionRolledBack { txn_id } => AppFrame::TransactionRolledBack { txn_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionRollback", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::TransactionUndo { group_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionUndo { seq: 0, group_id: group_id.clone() }, scope)? {
                    store::AppFrame::Done { .. } => AppFrame::TransactionUndone { group_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionUndo", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::Infer(command) => {
                    let result = Box::pin(self.infer_real(&command)).await?;
                    AppFrame::Inferred { inference_schema: result.inference_schema, complete: result.complete, payload: result.canonical_payload }
                }
                AppCommand::TransactionRedo { group_id } => match self.exchange_one_real_scoped(instance, store::AppCommand::TransactionRedo { seq: 0, group_id: group_id.clone() }, scope)? {
                    store::AppFrame::Done { .. } => AppFrame::TransactionRedone { group_id },
                    store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                    other => return Err(Self::not_wired("TransactionRedo", format!("unexpected real AppFrame variant {other:?}"))),
                },
                AppCommand::ExportMedia { port, document, document_spr } => self.export_media_scoped(instance, port, document, document_spr, scope)?,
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
