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
pub use semio_os_mcp_frame_projection::{McpBackboneCapture, McpBackboneCaptureError, McpOwnedBackboneMessage, McpBackboneTurnCapture, McpBackboneTurnError, app_command_seq_mut, app_frame_reply_seq, app_frame_is_transaction_terminal, app_frame_tag, ingress_fault_text, shell_app_frame_payload, shell_lane_fault, effect_shape, named_shapes, decode_guest_fault, document_backbone_payload};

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

    /// ➕️ The history log to save after `stored`, read as the guest's new records only; `None` asks for the whole pair. The joined log counts
    /// only when its digest is the guest's own, so a guest whose earlier history differs never passes as an append.
    pub fn read_history_since(&mut self, instance: u32, stored: &[u8]) -> Result<Option<Vec<u8>>, Fault> {
        let decode = |bytes: &[u8]| semio_framework_async::block_on(store::os_spr::decode_history(bytes, &store::os_spr::DecodeOptions::default())).ok();
        let Some(held) = decode(stored) else { return Ok(None) };
        let query = serde_json::json!({ "part": "records", "edits": held.edits.len(), "transitions": held.transitions.len() });
        let records = self.read_state_whole(instance, query, &ActivationScope::detached())?;
        let Some((spr, joined)) = joined_records(stored, &records).and_then(|spr| decode(&spr).map(|joined| (spr, joined))) else { return Ok(None) };
        let revision = self.read_state_whole(instance, serde_json::json!({ "part": "revision", "history": true }), &ActivationScope::detached())?;
        let edits = joined.edits.iter().map(|edit| edit.id.as_str()).collect::<Vec<_>>();
        let transitions = joined.transitions.iter().map(|transition| transition.id.as_str()).collect::<Vec<_>>();
        let digest = semio_framework::kernel::history_digest(semio_framework::kernel::RunningIds::default().advance(edits.len(), |at| edits[at]), semio_framework::kernel::RunningIds::default().advance(transitions.len(), |at| transitions[at]));
        Ok(serde_json::from_slice::<serde_json::Value>(&revision).is_ok_and(|revision| revision["history"] == digest.as_str()).then_some(spr))
    }

    /// 🚧️ Whether a prepared action or an open transaction lives in this guest, which a trap inside a head build would lose.
    pub fn head_build_forbidden(&self) -> bool {
        !self.held_view_lanes.is_empty() || !self.previewed_tickets.is_empty()
    }

    /// 📇️ The guest's head state of exactly `edits` edits and `transitions` transitions; `None` when `given_way` asked for the guest between two
    /// pieces. The guest refuses it with `history.head-moved` once its history moved on.
    pub fn read_history_head(&mut self, instance: u32, edits: u64, transitions: u64, given_way: &dyn Fn() -> bool) -> Result<Option<Vec<u8>>, Fault> {
        let mut join = store::ChunkedReadJoin::default();
        loop {
            if given_way() {
                let _ = self.exchange_one_real(instance, store::AppCommand::ReadState { seq: 0, query: serde_json::json!({ "part": "head", "release": true }).to_string().into_bytes() });
                return Ok(None);
            }
            let query = serde_json::json!({ "part": "head", "edits": edits, "transitions": transitions, "offset": join.offset(), "length": store::CHUNKED_READ_BYTES });
            let answer = match self.exchange_one_real(instance, store::AppCommand::ReadState { seq: 0, query: query.to_string().into_bytes() })? {
                store::AppFrame::State { state, .. } => state,
                store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
                other => return Err(unexpected_frame("ReadState", other)),
            };
            if join.push(&answer).map_err(|refusal| Self::not_wired("ReadState", format!("{refusal:?}")))? {
                return join.finish().map(Some).map_err(|refusal| Self::not_wired("ReadState", format!("{refusal:?}")));
            }
        }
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

/// 🕰️ The framework's stateful session verbs (history editing, tool runs): the guest drives them on its command lane only and
/// has no transaction preview for them, so their preview is the view session's and `action_invoke` runs them there.
#[cfg(not(target_arch = "wasm32"))]
pub fn runs_only_in_view_session(capability_id: &str) -> bool {
    capability_id.strip_prefix("framework.").is_some_and(|verb| verb.starts_with("historyEdit") || verb.starts_with("toolRun"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod session_verb_tests {
    #[test]
    fn the_stateful_session_verbs_are_the_ones_the_shared_cases_name() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/session-verbs.json")).expect("corpus");
        for (expected, key) in [(true, "session"), (false, "other")] {
            for id in cases[key].as_array().expect(key) {
                assert_eq!(super::runs_only_in_view_session(id.as_str().expect("id")), expected, "{id}");
            }
        }
    }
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

/// ➕️ The records after the one the stored history ends with, from an answer that starts with that record (as far as `same` says); `None` when it
/// starts with another one.
#[cfg(not(target_arch = "wasm32"))]
fn past_overlap<'a, T: Clone + 'a>(stored_last: Option<&T>, mut records: impl Iterator<Item = &'a T>, same: impl Fn(&T, &T) -> bool) -> Option<Vec<T>> {
    if stored_last.is_some_and(|last| !records.next().is_some_and(|first| same(last, first))) { return None; }
    Some(records.cloned().collect())
}

/// 🧷️ Whether `print` holds every stored record, in order, as `equal` says. Only the last stored one may have grown, as far as `grown` says it is
/// still that record.
#[cfg(not(target_arch = "wasm32"))]
fn keeps_records<'a, T: 'a>(stored: impl Iterator<Item = &'a T>, mut print: impl Iterator<Item = &'a T>, equal: impl Fn(&T, &T) -> bool, grown: impl Fn(&T, &T) -> bool) -> bool {
    let mut stored = stored.peekable();
    while let Some(held) = stored.next() {
        let Some(printed) = print.next() else { return false };
        if !equal(held, printed) && !(stored.peek().is_none() && grown(held, printed)) {
            return false;
        }
    }
    true
}

/// ↩️ Whether two records are one authored edit: the inverse is derived from the forward operations and the transitions, a replay rewrites it in
/// place, so it is no part of the history.
#[cfg(not(target_arch = "wasm32"))]
fn same_authored_edit(held: &store::os_spr::HistoryEdit, printed: &store::os_spr::HistoryEdit) -> bool {
    held.id == printed.id && store::os_spr::HistoryEdit { inverse: Default::default(), ..held.clone() } == store::os_spr::HistoryEdit { inverse: Default::default(), ..printed.clone() }
}

/// 🛡️ Whether a freshly printed history log may replace the stored one: every stored edit and transition stays, in the same order, and the last
/// edit may have gained operations after the ones it held. An inverse alone may differ: a replay recalculates it, and the print holds the one
/// undo needs. A stored log that does not decode holds no history.
#[cfg(not(target_arch = "wasm32"))]
pub fn keeps_history(stored: &[u8], print: &[u8]) -> bool {
    let decode = |bytes: &[u8]| semio_framework_async::block_on(store::os_spr::decode_history(bytes, &store::os_spr::DecodeOptions::default())).ok();
    let Some(held) = decode(stored) else { return true };
    decode(print).is_some_and(|printed| {
        keeps_records(held.edits.iter(), printed.edits.iter(), same_authored_edit, |held, printed| held.id == printed.id && printed.ops.len() >= held.ops.len() && held.ops.iter().eq(printed.ops.iter().take(held.ops.len())))
            && keeps_records(held.transitions.iter(), printed.transitions.iter(), |held, printed| held == printed, |_, _| false)
    })
}

/// 🚦️ Whether new records leave every earlier one as it replays: only edits at the tail by the author of the stored last one, and no transition.
/// An undo or redo, a checkout, an alternative switch, a supersession or another author's edits make a replay recalculate earlier inverses, which
/// only a full print writes.
#[cfg(not(target_arch = "wasm32"))]
fn appendable<'a, A: PartialEq + 'a>(new_transitions: usize, tail_author: Option<&A>, mut new_authors: impl Iterator<Item = &'a A>) -> bool {
    new_transitions == 0 && tail_author.is_none_or(|author| new_authors.all(|new| new == author))
}

/// 🧵️ The stored history log with a `records` answer joined to it; `None` when the answer does not continue it, or brings a transition: a
/// transition can change what earlier edits replay to and so their inverses, which only a full print holds.
#[cfg(not(target_arch = "wasm32"))]
fn joined_records(stored: &[u8], records: &[u8]) -> Option<Vec<u8>> {
    let decode = |bytes: &[u8]| semio_framework_async::block_on(store::os_spr::decode_history(bytes, &store::os_spr::DecodeOptions::default())).ok();
    let (held, answer) = (decode(stored)?, decode(records)?);
    if held.composition != answer.composition || held.conflicts != answer.conflicts || held.viewer_line != answer.viewer_line || held.viewer_checkpoint != answer.viewer_checkpoint { return None; }
    let edits = past_overlap(held.edits.iter().last(), answer.edits.iter(), same_authored_edit)?;
    let transitions = past_overlap(held.transitions.last(), answer.transitions.iter(), |held, printed| held == printed)?;
    if !appendable(transitions.len(), held.edits.iter().last().map(|edit| &edit.actor), edits.iter().map(|edit| &edit.actor)) { return None; }
    semio_framework_async::block_on(store::os_store::text_format::append_history_events_to_spr(stored, &edits, &[])).ok()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod records_overlap_tests {
    #[test]
    fn a_records_answer_continues_the_stored_history_as_the_shared_cases_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/records-overlap.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let records = |value: &serde_json::Value| serde_json::from_value::<Vec<(String, String)>>(value.clone()).expect("records");
            let (stored, answer) = (records(&case["stored"]), records(&case["answer"]));
            assert_eq!(super::past_overlap(stored.last(), answer.iter(), |held, printed| held == printed), (!case["new"].is_null()).then(|| records(&case["new"])), "{}", case["id"]);
        }
    }

    #[test]
    fn records_are_appended_only_when_no_earlier_record_replays_differently() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/records-appendable.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let authors = case["newAuthors"].as_array().expect("authors").iter().map(|author| author.as_str().expect("author").to_string()).collect::<Vec<_>>();
            let tail = case["tailAuthor"].as_str().map(str::to_string);
            let appended = super::appendable(case["newTransitions"].as_u64().expect("transitions") as usize, tail.as_ref(), authors.iter());
            assert_eq!(appended, case["appended"].as_bool().expect("appended"), "{}", case["id"]);
        }
    }

    #[test]
    fn history_digests_are_the_shared_ones_carried_forward_or_rebuilt() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/history-digest.json")).expect("corpus");
        let (mut edits, mut transitions) = (semio_framework::kernel::RunningIds::default(), semio_framework::kernel::RunningIds::default());
        for case in cases.as_array().expect("cases") {
            let ids = |field: &str| case[field].as_array().expect("ids").iter().map(|id| id.as_str().expect("id")).collect::<Vec<_>>();
            let (listed, moved) = (ids("edits"), ids("transitions"));
            let digest = semio_framework::kernel::history_digest(edits.advance(listed.len(), |at| listed[at]), transitions.advance(moved.len(), |at| moved[at]));
            assert_eq!(digest, case["digest"].as_str().expect("digest"), "{}", case["id"]);
        }
    }

    #[test]
    fn a_full_print_replaces_a_stored_history_only_when_it_keeps_every_record() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/history-containment.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let records = |field: &str| serde_json::from_value::<Vec<(String, Vec<String>, String)>>(case[field].clone()).expect("records");
            let (stored, print) = (records("stored"), records("print"));
            let authored = |held: &(String, Vec<String>, String), printed: &(String, Vec<String>, String)| held.0 == printed.0 && held.1 == printed.1;
            let grown = |held: &(String, Vec<String>, String), printed: &(String, Vec<String>, String)| held.0 == printed.0 && printed.1.starts_with(&held.1);
            assert_eq!(super::keeps_records(stored.iter(), print.iter(), authored, grown), case["kept"].as_bool().expect("kept"), "{}", case["id"]);
        }
    }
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
        Ok(RevisionStamp { artifact_id: self.stamped_artifact_id(), head_edit_id, cursor, line: None })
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
            let invocation = self.addressed_action_invocation(&format!("framework.{verb}"), None, || Ok(arguments))?;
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
                AppCommand::PureCommand { capability_id, .. } if runs_only_in_view_session(&capability_id) => view_session_preview(),
                AppCommand::PureCommand { capability_id, input, view_state } => {
                    let arguments = action_input_arguments(&input).map_err(|detail| Self::not_wired("PureCommand", detail))?;
                    let invocation = if let Some(invocation) = self.addressed_command_invocation(&capability_id, arguments.clone()) {
                        semio_framework::kernel::PureInvocation::Command(invocation)
                    } else {
                        let invocation = self.addressed_action_invocation(&capability_id, view_state.as_deref(), || Ok(arguments))?;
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
