//! 🕰️ Artifact history and state of the headless workspace: full history reads, history verbs, state facets and conflict
//! resolution, for probe documents natively and for every plugin artifact through its own guest.

use std::sync::Arc;

use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::reports::RevisionStamp;
use semio_os_mcp_foundation::handles::{HandleKind, SessionHandle, mint_id};
use semio_os_mcp_port::channel_port::{ViewRequest, ActivationScope, AppCommand, AppFrame, HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE, MutationOrigin, PreparedOps, unacknowledged_relay_error};
use semio_os_mcp_port::policy::AgentPrincipal;
use semio_os_mcp_probe_document::probe_document::{PROBE_SCHEMA, ProbeMutation};
use semio_os_mcp_schema::schema::{ARTIFACT_STATE_FACETS, UntrustedSource, untrusted_content};
use serde_json::{Value, json};

use crate::headless_workspace_state::{HeadlessWorkspace, WorkspaceOrigin};

#[path = "⏪️edit-past/🦀️.rs"]
pub mod edit_past;

/// 📏️ History entries one page holds when the caller names no limit.
pub const HISTORY_PAGE_DEFAULT: usize = 100;

/// 🧱️ Edits one replay step covers before it reports progress and honours cancellation.
pub const REPLAY_CHUNK: u64 = 256;

/// 🎭️ Who asks, on which session, under which cancellation.
pub struct HistoryCaller<'a> {
    pub principal: &'a AgentPrincipal,
    pub session: &'a SessionHandle,
    pub scope: &'a ActivationScope,
    pub now_ms: u64,
}

/// 🗿️ Who owns an artifact's history: the host's probe store, or the plugin's own guest.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Subject {
    Probe,
    Guest,
}

/// 📸️ One read of an artifact's history: the pair it was folded from, its revision and the whole projected history.
struct HistoryRead {
    content_stamp: Value,
    revision: RevisionStamp,
    pack: Vec<u8>,
    spr: Vec<u8>,
    entries: Vec<Value>,
    checkpoints: Vec<Value>,
    alternatives: Vec<Value>,
    transitions: Vec<Value>,
    conflicts: Vec<Value>,
    head: Value,
}

impl HistoryRead {
    /// 🧭️ The fields a history verb can change, compared to say whether it changed anything.
    fn fingerprint(&self) -> (RevisionStamp, Value, usize, usize, usize) {
        (self.revision.clone(), self.head.clone(), self.entries.len(), self.checkpoints.len(), self.alternatives.len())
    }
}

/// ⛩️ Whether a history or state tool call drops somebody's change and so needs a human: only discarding a conflict
/// does. Every history verb appends to the event log or moves this replica's head, and removes no entry.
pub fn history_call_is_destructive(tool: &str, arguments: &Value) -> bool {
    tool == "conflict_resolve" && arguments.get("resolution").and_then(Value::as_str) == Some("discard")
}

/// 🌐️ A typed reason in both languages; neither is the default.
pub fn typed_reason(code: &str, en: &str, de: &str) -> Value {
    json!({ "code": code, "message": { "en": en, "de": de } })
}

fn unavailable(code: &str, en: &str, de: &str) -> Value {
    json!({ "available": false, "reason": typed_reason(code, en, de) })
}

fn without_dsl() -> Value {
    typed_reason("kind-without-dsl", "This kind of artifact has no text form.", "Diese Art von Artefakt hat keine Textform.")
}

fn available(value: Value) -> Value {
    json!({ "available": true, "value": value })
}

fn internal(context: &str, error: impl std::fmt::Display) -> GatewayError {
    GatewayError::new(GatewayErrorCode::Internal, format!("{context}: {error}"))
}

fn cancelled() -> GatewayError {
    GatewayError::new(GatewayErrorCode::Cancelled, "the request was cancelled")
}

fn required_argument(verb: &str, args: &Value, name: &str, valid: impl Fn(&Value) -> bool) -> Result<(), GatewayError> {
    args.get(name).filter(|value| valid(value)).map(|_| ()).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, format!("history verb `{verb}` requires `{name}`")))
}

/// ✅️ Checks a verb and its own arguments before anything is read or written.
pub fn validate_history_verb(verb: &str, args: &Value) -> Result<(), GatewayError> {
    let text = |value: &Value| value.as_str().is_some_and(|text| !text.is_empty());
    if !args.is_object() {
        return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "history verb arguments must be an object"));
    }
    match verb {
        "undo" | "redo" | "commitCheckpoint" | "createAlternative" => Ok(()),
        "switchAlternative" => required_argument(verb, args, "alternativeId", text),
        "checkoutCheckpoint" => required_argument(verb, args, "checkpointId", text),
        "revertToCommand" => required_argument(verb, args, "entrySeq", Value::is_u64),
        "restore" => required_argument(verb, args, "editId", text),
        "editPast" => required_argument(verb, args, "editId", text)
            .and_then(|()| required_argument(verb, args, "name", text))
            .and_then(|()| required_argument(verb, args, "inputs", |inputs| inputs.as_array().is_some_and(|inputs| !inputs.is_empty() && inputs.iter().all(|input| input["path"].is_string() && input.get("value").is_some())))),
        "setHistoryCommandFilter" => required_argument(verb, args, "value", |value| matches!(value.as_str(), Some("all" | "withoutMutations" | "onlyMutations"))),
        other => Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("unknown history verb `{other}`"))),
    }
}

/// 📄️ One page of `items` from `cursor` (an offset), with the next cursor while more remain.
pub fn page(items: &[Value], cursor: Option<&str>, limit: Option<usize>) -> Result<(Vec<Value>, Option<String>), GatewayError> {
    let start = match cursor {
        None => 0,
        Some(text) => text.parse::<usize>().map_err(|_| GatewayError::new(GatewayErrorCode::InputInvalid, "cursor is not one this tool returned"))?,
    };
    let end = start.saturating_add(limit.unwrap_or(HISTORY_PAGE_DEFAULT).max(1)).min(items.len());
    let start = start.min(end);
    Ok((items[start..end].to_vec(), (end < items.len()).then(|| end.to_string())))
}

impl HeadlessWorkspace {
    /// 🎫️ The workspace's own principal and session, for a read no tool call carries them into, such as a resource.
    pub fn resource_history(&self, artifact_id: &str, cursor: Option<&str>) -> Result<Value, GatewayError> {
        let principal = self.agent_principal();
        let session = SessionHandle(self.session_id.clone());
        let caller = HistoryCaller { principal: &principal, session: &session, scope: &ActivationScope::detached(), now_ms: semio_os_mcp_foundation::clock::now_ms() };
        self.artifact_history(&caller, artifact_id, cursor, None)
    }

    fn history_adapter(&self) -> Result<Arc<ActionAdapter>, GatewayError> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(actions) = self.root_actions.get() {
            return Ok(actions.clone());
        }
        self.action_adapter()
    }

    /// 🔎️ Finds who owns `artifact_id`'s history, binding or opening it as needed.
    pub(crate) fn history_subject(&self, artifact_id: &str) -> Result<Subject, GatewayError> {
        if !semio_os_mcp_schema::schema::is_artifact_id(artifact_id) {
            return Err(semio_os_mcp_schema::schema::invalid_artifact_id(artifact_id));
        }
        if self.has_open_probe(artifact_id) {
            return Ok(Subject::Probe);
        }
        let not_found = || GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}"));
        if matches!(self.origin, WorkspaceOrigin::Hub { .. }) {
            if self.plugin_artifact_binding(artifact_id).is_some_and(|binding| binding.document.is_some()) {
                return Ok(Subject::Guest);
            }
            if self.authenticated_probe_document_is_known(artifact_id)? {
                semio_framework_async::block_on(self.ensure_probe_artifact(artifact_id, semio_framework_value::DslValue::Null))?;
                return Ok(Subject::Probe);
            }
            return self.bind_hub_history(artifact_id);
        }
        let (pack, spr) = self.read_open_artifact_bytes(artifact_id)?.ok_or_else(not_found)?;
        if semio_framework_async::block_on(store::os_store::codec_registry::lane_schema_from_spr(&spr)).as_deref() == Some(PROBE_SCHEMA) {
            semio_framework_async::block_on(self.ensure_probe_artifact(artifact_id, semio_framework_value::DslValue::Null))?;
            return Ok(Subject::Probe);
        }
        self.bind_folder_session_document(artifact_id, &pack, &spr)?;
        Ok(Subject::Guest)
    }

    /// 🌎️ Binds a hub document for reading, exactly as `artifact_open` does.
    #[cfg(not(target_arch = "wasm32"))]
    fn bind_hub_history(&self, artifact_id: &str) -> Result<Subject, GatewayError> {
        let not_found = || GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}"));
        let (pack, spr) = self.read_artifact_bytes(artifact_id)?.ok_or_else(not_found)?;
        if !self.bind_hub_session_document(artifact_id, &pack, &spr)? {
            return Err(not_found());
        }
        self.await_hub_session_document_live(artifact_id);
        Ok(Subject::Guest)
    }

    #[cfg(target_arch = "wasm32")]
    fn bind_hub_history(&self, artifact_id: &str) -> Result<Subject, GatewayError> {
        Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("hub document `{artifact_id}` needs a native hub binding")))
    }

    fn history_frame(&self, caller: &HistoryCaller<'_>, artifact_id: &str, command: AppCommand) -> Result<Value, GatewayError> {
        match self.history_adapter()?.artifact_exchange(caller.principal, caller.session, artifact_id, command, caller.scope, caller.now_ms)? {
            AppFrame::State(value) => Ok(value),
            other => Err(internal("artifact channel answered a history command", format!("{other:?}"))),
        }
    }

    fn read_history(&self, caller: &HistoryCaller<'_>, artifact_id: &str, subject: Subject) -> Result<HistoryRead, GatewayError> {
        let patch = match subject {
            Subject::Guest => Some(self.history_frame(caller, artifact_id, AppCommand::ReadHistoryPatch)?),
            Subject::Probe => None,
        };
        let pair = match subject {
            Subject::Guest => self.read_history_bytes(artifact_id)?,
            Subject::Probe => self.read_open_artifact_bytes(artifact_id)?,
        };
        let (pack, spr) = pair.ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")))?;
        let content_stamp = self.content_stamp(artifact_id, None, &caller.scope)?.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("the current content of `{artifact_id}` cannot be read")))?;
        let log = semio_framework_async::block_on(store::os_spr::decode_history(&spr, &store::os_spr::DecodeOptions::default())).map_err(|error| internal("decoding the history log", error))?;
        let fold = log.fold().map_err(|error| internal("folding the history log", error))?;
        let checkpoints: Vec<Value> = fold.checkpoints.iter().map(|checkpoint| json!({
            "id": checkpoint.id,
            "parentId": checkpoint.parent_id,
            "message": checkpoint.message,
            "timestamp": checkpoint.timestamp,
            "authors": checkpoint.authors.iter().map(|author| json!({ "id": author.id, "name": author.name })).collect::<Vec<_>>(),
            "changeIds": checkpoint.change_ids,
        })).collect();
        let alternatives: Vec<Value> = fold.lines().map(|(id, checkpoint_ids)| json!({
            "id": id,
            "name": fold.alternatives.iter().find(|alternative| alternative.id == id).map(|alternative| alternative.name.clone()),
            "trunk": id == fold.trunk,
            "checkpointIds": checkpoint_ids,
        })).collect();
        let transitions = log.transitions.iter().map(|record| {
            let transition = store::os_spr::decode_history_transition(&record.payload).map_err(|error| internal("decoding a history transition", error))?;
            Ok(json!({ "id": record.id, "kind": transition.kind().name(), "author": record.actor.to_string(), "timestamp": record.hlt.1 }))
        }).collect::<Result<Vec<Value>, GatewayError>>()?;
        let conflicts: Vec<Value> = log.conflicts.iter().map(|conflict| json!({
            "id": conflict.id,
            "kind": conflict.kind,
            "status": conflict.status,
            "actors": conflict.actors.iter().map(|actor| actor.to_string()).collect::<Vec<_>>(),
            "editIds": conflict.edit_ids,
            "messages": conflict.messages.iter().map(|message| json!({ "level": message.level, "code": message.code, "message": message.message })).collect::<Vec<_>>(),
        })).collect();
        let actor = self.actor_label();
        let (entries, revision, cursor, can_undo, can_redo, filter, active, current) = match &patch {
            Some(patch) => {
                let entries = patch.get("upserts").and_then(Value::as_array).cloned().unwrap_or_default();
                let cursor = patch.get("cursor").and_then(Value::as_u64).unwrap_or_default();
                let head = stamped_head(&entries);
                (
                    entries,
                    RevisionStamp { artifact_id: artifact_id.to_string(), head_edit_id: head, cursor: cursor.to_string(), line: revision_line(patch["activeAlternativeId"].as_str(), &fold.trunk) },
                    cursor,
                    patch["canUndo"] == true,
                    patch["canRedo"] == true,
                    patch["commandFilter"].as_str().unwrap_or_default().to_string(),
                    patch["activeAlternativeId"].as_str().map(str::to_string),
                    patch["currentCheckpointId"].as_str().map(str::to_string),
                )
            }
            None => {
                let entries: Vec<Value> = log.edits.iter().enumerate().rev().map(|(seq, edit)| {
                    let applied = fold.applied.iter().any(|id| *id == edit.id);
                    let author = edit.actor.as_ref().map(|actor| actor.to_string());
                    json!({
                        "seq": seq,
                        "editId": edit.id,
                        "actionId": edit.verb,
                        "label": edit.verb.as_ref().map(|verb| json!({ "en": verb, "de": verb })),
                        "kind": "edit",
                        "timestamp": edit.started_at,
                        "opLines": edit.ops.iter().filter_map(|op| op.text.clone()).collect::<Vec<_>>(),
                        "opCount": edit.ops.len(),
                        "applied": applied,
                        "revertible": applied && author.as_deref() == Some(actor.as_str()),
                        "author": author,
                        "transaction": Value::Null,
                    })
                }).collect();
                let applied_count = fold.applied.len() as u64;
                (
                    entries,
                    RevisionStamp { artifact_id: artifact_id.to_string(), head_edit_id: fold.applied.last().cloned().unwrap_or_default(), cursor: applied_count.to_string(), line: revision_line(fold.alternative.as_deref(), &fold.trunk) },
                    applied_count,
                    !fold.applied.is_empty(),
                    !fold.redo.is_empty(),
                    "all".to_string(),
                    fold.alternative.clone(),
                    fold.checkpoint.clone(),
                )
            }
        };
        let head = json!({ "cursor": cursor, "canUndo": can_undo, "canRedo": can_redo, "commandFilter": filter, "activeAlternativeId": active, "currentCheckpointId": current });
        Ok(HistoryRead { content_stamp: serde_json::to_value(content_stamp).map_err(|error| internal("encoding the content stamp", error))?, revision, pack, spr, entries, checkpoints, alternatives, transitions, conflicts, head })
    }

    fn history_body(&self, artifact_id: &str, read: &HistoryRead, cursor: Option<&str>, limit: Option<usize>) -> Result<Value, GatewayError> {
        let (mut entries, next) = page_entries(&read.entries, cursor, limit)?;
        entries.iter_mut().for_each(name_entry_seq);
        let once = |rows: &[Value]| if cursor.is_none() { rows.to_vec() } else { Vec::new() };
        let provenance = self.untrusted_artifact_provenance(artifact_id, UntrustedSource::ArtifactBody, &[&read.pack, &read.spr])?;
        let mut body = json!({
            "artifactRef": artifact_id,
            "contentStamp": read.content_stamp,
            "revision": read.revision,
            "totalEntries": read.entries.len(),
            "nextCursor": next,
            "untrusted": untrusted_content(&provenance, json!({ "entries": entries, "checkpoints": once(&read.checkpoints), "alternatives": once(&read.alternatives), "transitions": once(&read.transitions) })),
        });
        merge(&mut body, &read.head);
        Ok(body)
    }

    /// 📜️ The artifact's history: a page of entries newest first and the head; the first page also carries every
    /// checkpoint, alternative and transition.
    pub fn artifact_history(&self, caller: &HistoryCaller<'_>, artifact_id: &str, cursor: Option<&str>, limit: Option<usize>) -> Result<Value, GatewayError> {
        let subject = self.history_subject(artifact_id)?;
        let read = self.read_history(caller, artifact_id, subject)?;
        self.history_body(artifact_id, &read, cursor, limit)
    }

    /// ⏳️ Applies one history verb, persisting through the same path as an action, and reports the head before and after.
    /// Every verb that changes the history names the head it was decided on as `expected`, so a repeated call is refused.
    pub fn apply_artifact_history(&self, caller: &HistoryCaller<'_>, artifact_id: &str, verb: &str, args: Value, expected: Option<&RevisionStamp>) -> Result<Value, GatewayError> {
        validate_history_verb(verb, &args)?;
        if expected.is_none() && verb != "setHistoryCommandFilter" {
            return Err(revision_required(verb));
        }
        static WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _writes = WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let subject = self.history_subject(artifact_id)?;
        let before = self.read_history(caller, artifact_id, subject)?;
        if expected.is_some_and(|expected| *expected != before.revision) {
            return Err(GatewayError::new(GatewayErrorCode::RevisionConflict, "the artifact's head moved; read history_get and retry").with_details(json!({ "expected": expected, "actual": before.revision })));
        }
        known_history_target(verb, &args, &before)?;
        caller.scope.checkpoint().map_err(|_| cancelled())?;
        let refused = match subject {
            Subject::Guest if verb == "editPast" => self.edit_past_entry(caller, artifact_id, &before, &args)?,
            Subject::Probe if verb == "editPast" => Some(typed_reason("probe-without-command-log", "A probe document records no operations with inputs to edit.", "Ein Prüfdokument zeichnet keine Operationen mit bearbeitbaren Eingaben auf.")),
            _ if verb == "restore" => self.restore_entry(caller, artifact_id, subject, &before, args.get("editId").and_then(Value::as_str).unwrap_or_default())?,
            Subject::Guest => {
                self.history_frame(caller, artifact_id, AppCommand::HistoryVerb { verb: verb.to_string(), args }).map_err(unacknowledged_outcome)?;
                None
            }
            Subject::Probe => self.apply_probe_history(artifact_id, verb, &args, &before)?,
        };
        let after = self.read_history(caller, artifact_id, subject)?;
        let changed = before.fingerprint() != after.fingerprint();
        let reason = refused.or_else(|| (!changed).then(|| unchanged_reason(verb, &before)));
        Ok(json!({
            "artifactRef": artifact_id,
            "verb": verb,
            "changed": changed,
            "reason": reason,
            "before": before.revision,
            "after": after.revision,
            "contentStamp": after.content_stamp,
            "head": after.head,
        }))
    }

    /// ⏪️ Runs `editPast` in the view session of the artifact's guest.
    fn edit_past_entry(&self, caller: &HistoryCaller<'_>, artifact_id: &str, before: &HistoryRead, args: &Value) -> Result<Option<Value>, GatewayError> {
        struct Session<'call> {
            adapter: Arc<ActionAdapter>,
            instance: u32,
            scope: &'call ActivationScope,
            view: semio_os_mcp_port::channel_port::OwnedViewModel,
        }
        impl edit_past::PastEditGuest for Session<'_> {
            fn verb(&mut self, verb: &str, input: Value) -> Result<(), GatewayError> {
                let request = ViewRequest::Run { capability_id: format!("framework.{verb}"), input, view_state: self.view.clone() };
                self.adapter.view_exchange(self.instance, AppCommand::View(request), self.scope).map(drop)
            }

            fn session(&mut self) -> Result<Value, GatewayError> {
                match self.adapter.view_exchange(self.instance, AppCommand::ReadDecodedState { query: json!({ "part": "sessions" }) }, self.scope)? {
                    AppFrame::State(value) => Ok(value["historyEdit"].clone()),
                    other => Err(internal("reading the open sessions", format!("{other:?}"))),
                }
            }
        }
        let adapter = self.history_adapter()?;
        let instance = adapter.select_artifact_instance(artifact_id, caller.scope)?;
        let view = adapter.view_session(instance).unwrap_or_else(|| semio_framework::ViewModel::new(semio_framework::Locale::En, semio_framework::Terminology::Native).into());
        let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default();
        let mutation_id = edit_past::mutation_of(&before.entries, text("editId"), args.get("opIndex").and_then(Value::as_u64).unwrap_or(0))?;
        let inputs = args["inputs"].as_array().map(Vec::as_slice).unwrap_or_default();
        edit_past::drive(&mut Session { adapter, instance, scope: caller.scope, view }, &edit_past::PastEdit { mutation_id, inputs, name: text("name") })
    }

    /// ♻️ Brings a withdrawn entry back as a new edit by the caller that applies the entry's recorded operations again.
    fn restore_entry(&self, caller: &HistoryCaller<'_>, artifact_id: &str, subject: Subject, before: &HistoryRead, edit_id: &str) -> Result<Option<Value>, GatewayError> {
        let log = semio_framework_async::block_on(store::os_spr::decode_history(&before.spr, &store::os_spr::DecodeOptions::default())).map_err(|error| internal("decoding the history log", error))?;
        let edit = log.edits.iter().find(|edit| edit.id == edit_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, format!("no history edit `{edit_id}`")))?;
        if log.fold().map_err(|error| internal("folding the history log", error))?.applied.iter().any(|id| *id == edit.id) {
            return Ok(Some(typed_reason("entry-still-applied", "This edit is still applied; there is nothing to bring back.", "Diese Änderung ist noch angewendet; es gibt nichts zurückzuholen.")));
        }
        let Some(operations) = edit.ops.iter().map(|op| op.binary.clone()).collect::<Option<Vec<_>>>().filter(|operations| !operations.is_empty()) else {
            return Ok(Some(typed_reason("entry-without-operations", "The log keeps no replayable operations for this edit.", "Das Protokoll hält für diese Änderung keine wiederholbaren Operationen.")));
        };
        let applied = log.fold().map_err(|error| internal("folding the history log", error))?.applied;
        let restored = log.edits.iter().skip_while(|later| later.id != edit.id).skip(1).any(|later| applied.iter().any(|id| *id == later.id) && later.ops.iter().map(|op| op.binary.as_ref()).eq(operations.iter().map(Some)));
        if restored {
            return Ok(Some(typed_reason("entry-already-restored", "A later applied edit already brings these operations back.", "Eine spätere angewendete Änderung hat diese Operationen bereits zurückgeholt.")));
        }
        match subject {
            Subject::Probe => {
                let mutations = operations.iter().map(|operation| <ProbeMutation as store::OpBinary>::decode_op(operation)).collect::<Result<Vec<_>, _>>().map_err(|error| internal("decoding a recorded operation", error))?;
                semio_framework_async::block_on(self.change_probe(artifact_id, ProbeHistoryCommand::Apply { mutations, transaction: None }, |_| Ok(())))?;
            }
            Subject::Guest => {
                let adapter = self.history_adapter()?;
                let exchange = |command: AppCommand| adapter.artifact_exchange(caller.principal, caller.session, artifact_id, command, caller.scope, caller.now_ms);
                let txn_id = mint_id(HandleKind::Transaction, caller.now_ms);
                let ops = PreparedOps { document: operations, ..PreparedOps::default() };
                exchange(AppCommand::TransactionPrepare { txn_id: txn_id.clone(), ops, origin: MutationOrigin::Agent { principal: caller.principal.id.clone(), invocation_id: txn_id.clone() } })?;
                match exchange(AppCommand::TransactionCommit { txn_id: txn_id.clone() }) {
                    Ok(AppFrame::TransactionCommitted { edit_id, relay: Some(relay), .. }) if !relay.acknowledged => {
                        let refusal = unacknowledged_relay_error(&edit_id, &relay);
                        return Err(match exchange(AppCommand::TransactionUndo { group_id: txn_id }) {
                            Ok(_) => refusal,
                            Err(_) => unacknowledged_outcome(refusal),
                        });
                    }
                    Ok(_) => {}
                    Err(error) => {
                        let _ = exchange(AppCommand::TransactionRollback { txn_id });
                        return Err(error);
                    }
                }
            }
        }
        Ok(None)
    }

    fn apply_probe_history(&self, artifact_id: &str, verb: &str, args: &Value, before: &HistoryRead) -> Result<Option<Value>, GatewayError> {
        let text = |name: &str| args.get(name).and_then(Value::as_str).map(str::to_string);
        let own_head = before.entries.iter().find(|entry| entry["applied"] == true).is_some_and(|entry| entry["revertible"] == true);
        match verb {
            "undo" if !own_head => return Ok(Some(unchanged_reason(verb, before))),
            "redo" if before.head["canRedo"] != true => return Ok(Some(unchanged_reason(verb, before))),
            "revertToCommand" | "setHistoryCommandFilter" => return Ok(Some(typed_reason("probe-without-command-log", "A probe document records no command log.", "Ein Prüfdokument führt kein Befehlsprotokoll."))),
            _ => {}
        }
        let command = match verb {
            "undo" => ProbeHistoryCommand::Undo,
            "redo" => ProbeHistoryCommand::Redo,
            "commitCheckpoint" => ProbeHistoryCommand::CommitCheckpoint { message: text("message"), authors: Vec::new() },
            "createAlternative" => ProbeHistoryCommand::CreateAlternative { name: text("name").unwrap_or_else(|| format!("alternative-{}", before.alternatives.len() + 1)) },
            "switchAlternative" => ProbeHistoryCommand::SwitchAlternative { alternative_id: text("alternativeId").unwrap_or_default() },
            "checkoutCheckpoint" => ProbeHistoryCommand::CheckoutCheckpoint { checkpoint_id: text("checkpointId").unwrap_or_default() },
            other => return Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("unknown history verb `{other}`"))),
        };
        semio_framework_async::block_on(self.change_probe(artifact_id, command, |_| Ok(())))?;
        Ok(None)
    }

    /// 🧩️ The requested state facets of one artifact, each its value or a typed reason why there is none. `at` reads the
    /// document at a past checkpoint or edit ordinal by replay; the live head never moves.
    pub fn artifact_state(&self, caller: &HistoryCaller<'_>, artifact_id: &str, facets: &[String], at: Option<&Value>, cursor: Option<&str>, limit: Option<usize>, progress: impl Fn(f64, &str)) -> Result<Value, GatewayError> {
        if let Some(unknown) = facets.iter().find(|facet| !ARTIFACT_STATE_FACETS.contains(&facet.as_str())) {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("unknown state facet `{unknown}`")));
        }
        let requested: Vec<Value> = if facets.is_empty() { ARTIFACT_STATE_FACETS.iter().map(|facet| json!(facet)).collect() } else { facets.iter().map(|facet| json!(facet)).collect() };
        let (selected, next) = page(&requested, cursor, Some(limit.unwrap_or(ARTIFACT_STATE_FACETS.len())))?;
        let subject = self.history_subject(artifact_id)?;
        let read = self.read_history(caller, artifact_id, subject)?;
        let mut values = serde_json::Map::new();
        for (index, facet) in selected.iter().filter_map(Value::as_str).enumerate() {
            caller.scope.checkpoint().map_err(|_| cancelled())?;
            let done = index as f64 / selected.len() as f64;
            progress(done, facet);
            let value = match at {
                Some(at) if facet == "document" => self.past_document_facet(caller, artifact_id, subject, at, |part| progress(done + part / selected.len() as f64, facet))?,
                Some(_) => unavailable("past-point-document-only", "Only the document has a history; read this facet without `at`.", "Nur das Dokument hat einen Verlauf; diese Facette ohne `at` lesen."),
                None => self.state_facet(caller, artifact_id, subject, &read, facet)?,
            };
            values.insert(facet.to_string(), value);
        }
        let mut provenance = self.untrusted_artifact_provenance(artifact_id, UntrustedSource::ArtifactBody, &[&read.pack, &read.spr])?;
        let mut body = json!({ "artifactRef": artifact_id, "contentStamp": read.content_stamp, "nextCursor": next });
        if let Some(at) = at {
            let past = serde_json::to_vec(&values).map_err(|error| internal("encoding the past state", error))?;
            provenance.revision.content_sha256 = semio_os_mcp_schema::schema::untrusted_content_sha256(&[&past]);
            provenance.revision.head_edit_id = self.edit_at(at, &read)?;
            provenance.revision.commit_seq = None;
            body["contentStamp"] = json!(match subject {
                Subject::Guest => self.content_stamp(artifact_id, Some(at), &caller.scope)?,
                Subject::Probe => None,
            });
            body["at"] = at.clone();
        }
        body["untrusted"] = untrusted_content(&provenance, json!({ "facets": values }));
        Ok(body)
    }

    /// 📍️ The edit that is the head at a past edit ordinal; a checkpoint names no single edit.
    fn edit_at(&self, at: &Value, read: &HistoryRead) -> Result<Option<String>, GatewayError> {
        let Some(ordinal) = at.get("editOrdinal").and_then(Value::as_u64).and_then(|ordinal| usize::try_from(ordinal).ok()) else { return Ok(None) };
        let log = semio_framework_async::block_on(store::os_spr::decode_history(&read.spr, &store::os_spr::DecodeOptions::default())).map_err(|error| internal("decoding the history log", error))?;
        let fold = log.fold().map_err(|error| internal("folding the history log", error))?;
        Ok(ordinal.checked_sub(1).and_then(|index| fold.applied.get(index)).map(ToString::to_string))
    }

    /// 🔬️ One decoded part of a plugin artifact from its own guest, or why the guest refused.
    fn decoded_part(&self, caller: &HistoryCaller<'_>, artifact_id: &str, query: Value) -> Result<Result<Value, Value>, GatewayError> {
        match self.history_frame(caller, artifact_id, AppCommand::ReadDecodedState { query }) {
            Ok(value) => Ok(Ok(value)),
            Err(error) if matches!(error.code, GatewayErrorCode::Cancelled) => Err(error),
            Err(error) => Ok(Err(typed_reason("guest-refused", &format!("The editor refused: {}", error.message), &format!("Der Editor hat abgelehnt: {}", error.message)))),
        }
    }

    fn past_document_facet(&self, caller: &HistoryCaller<'_>, artifact_id: &str, subject: Subject, at: &Value, progress: impl Fn(f64)) -> Result<Value, GatewayError> {
        let step = |done: u64, total: u64| -> Result<(), GatewayError> {
            caller.scope.checkpoint().map_err(|_| cancelled())?;
            progress(done as f64 / total as f64);
            Ok(())
        };
        if matches!(subject, Subject::Probe) {
            caller.scope.checkpoint().map_err(|_| cancelled())?;
            let value = self.probe_document_at(artifact_id, at, |done, total| step(done as u64, total as u64))?;
            return Ok(available(json!({ "schema": PROBE_SCHEMA, "at": at, "json": value, "dslReason": without_dsl() })));
        }
        let checkpoint = at.get("checkpointId").is_some();
        let total = match at.get("editOrdinal").and_then(Value::as_u64) {
            Some(ordinal) if !checkpoint => Some(ordinal),
            _ => self.decoded_part(caller, artifact_id, json!({ "part": "document", "at": at, "warm": true }))?.ok().and_then(|total| total.as_u64()),
        };
        if let Some(total) = total {
            for through in (REPLAY_CHUNK..total).step_by(REPLAY_CHUNK as usize) {
                caller.scope.checkpoint().map_err(|_| cancelled())?;
                let chunk = if checkpoint { at.clone() } else { json!({ "editOrdinal": through }) };
                if self.decoded_part(caller, artifact_id, json!({ "part": "document", "at": chunk, "warm": true, "through": through }))?.is_err() {
                    break;
                }
                step(through, total)?;
            }
        }
        caller.scope.checkpoint().map_err(|_| cancelled())?;
        let mut document = match self.decoded_part(caller, artifact_id, json!({ "part": "document", "at": at }))? {
            Ok(value) => available(json!({ "at": at, "json": value })),
            Err(reason) => json!({ "available": false, "reason": reason }),
        };
        caller.scope.checkpoint().map_err(|_| cancelled())?;
        self.describe_dsl(caller, artifact_id, Some(at), &mut document)?;
        Ok(document)
    }

    /// 📝️ Adds the guest's DSL text of the state it answered (the head, or `at`) as `dsl`, or why there is none as `dslReason`.
    fn describe_dsl(&self, caller: &HistoryCaller<'_>, artifact_id: &str, at: Option<&Value>, document: &mut Value) -> Result<(), GatewayError> {
        if document["available"] != true {
            return Ok(());
        }
        let query = match at {
            Some(at) => json!({ "part": "dsl", "at": at }),
            None => json!({ "part": "dsl" }),
        };
        match self.decoded_part(caller, artifact_id, query)? {
            Ok(Value::String(text)) => document["value"]["dsl"] = Value::String(text),
            Ok(_) => document["value"]["dslReason"] = without_dsl(),
            Err(reason) => document["value"]["dslReason"] = reason,
        }
        Ok(())
    }

    fn state_facet(&self, caller: &HistoryCaller<'_>, artifact_id: &str, subject: Subject, read: &HistoryRead, facet: &str) -> Result<Value, GatewayError> {
        let decoded = || -> Result<Value, GatewayError> {
            Ok(match self.decoded_part(caller, artifact_id, json!({ "part": facet }))? {
                Ok(value) => available(value),
                Err(reason) => json!({ "available": false, "reason": reason }),
            })
        };
        Ok(match (facet, subject) {
            ("notices", _) => available(json!(self.history_adapter()?.notices_of(artifact_id))),
            ("document", Subject::Probe) => {
                let value = self.probe_document_value(artifact_id)?;
                available(json!({ "schema": PROBE_SCHEMA, "json": value, "dslReason": without_dsl() }))
            }
            ("document", Subject::Guest) => {
                let mut document = self.guest_document_facet(artifact_id, read, caller.scope)?;
                match self.decoded_part(caller, artifact_id, json!({ "part": facet }))? {
                    Ok(value) if document["available"] == true => document["value"]["json"] = value,
                    Ok(value) => document = available(json!({ "json": value })),
                    Err(reason) if document["available"] == true => document["value"]["jsonReason"] = reason,
                    Err(_) => {}
                }
                self.describe_dsl(caller, artifact_id, None, &mut document)?;
                document
            }
            ("config" | "draft" | "windowConfigs" | "children", Subject::Guest) => decoded()?,
            ("conflicts", Subject::Guest) => available(self.history_frame(caller, artifact_id, AppCommand::ReadConflictState)?),
            ("conflicts", Subject::Probe) => available(json!(read.conflicts)),
            ("config" | "draft" | "windowConfigs" | "children", Subject::Probe) => unavailable("probe-without-facet", "A probe document has no such state.", "Ein Prüfdokument hat keinen solchen Zustand."),
            ("interaction", _) => unavailable("selection-in-view-session", "Selection belongs to the view session; read it with view_get (facet selection).", "Die Auswahl gehört zur Ansichtssitzung; mit view_get (Facette selection) lesen."),
            _ => self.presence_facet(artifact_id),
        })
    }

    /// 👥️ The hub's latest presence roster of a bound document, without this session.
    #[cfg(not(target_arch = "wasm32"))]
    fn presence_facet(&self, artifact_id: &str) -> Value {
        if matches!(self.origin, WorkspaceOrigin::Folder { .. }) {
            return unavailable("folder-without-presence", "A folder workspace has no presence source.", "Ein Ordner-Arbeitsbereich hat keine Anwesenheitsquelle.");
        }
        let relay = self.plugin_artifact_binding(artifact_id).map(|binding| binding.relay);
        let actor = relay.as_ref().and_then(|relay| relay.actor()).unwrap_or_else(|| self.actor_label());
        presence_value(relay.and_then(|relay| relay.peers()), &actor)
    }

    #[cfg(target_arch = "wasm32")]
    fn presence_facet(&self, _: &str) -> Value {
        unavailable("no-presence-source", "This runtime receives no presence.", "Diese Laufzeit empfängt keine Anwesenheit.")
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn guest_document_facet(&self, artifact_id: &str, read: &HistoryRead, scope: &ActivationScope) -> Result<Value, GatewayError> {
        let binding = self.plugin_artifact_binding(artifact_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("`{artifact_id}` is not bound")))?;
        let channel = semio_os_mcp_routing::routing_and_shell_routed::open_plugin_artifact_channel_scoped(self.plugin_components().as_ref(), &binding.plugin_id, Some(&binding.app_id), &self.actor_label(), scope, self.host_driver_policy, self.operation_policy)?;
        Ok(match semio_os_mcp_plugin_runtime::guest_document_codec::print_mirror_text(channel.runtime.as_ref(), &channel.compiled, &binding.schema, &read.pack, &read.spr, scope)? {
            Ok((_, ops)) => available(json!({ "schema": binding.schema, "ops": ops })),
            Err(refusal) => unavailable("owner-codec-refused", &refusal, &refusal),
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn guest_document_facet(&self, _: &str, _: &HistoryRead, _: &ActivationScope) -> Result<Value, GatewayError> {
        Ok(unavailable("no-guest-runtime", "This runtime runs no plugin guest.", "Diese Laufzeit führt kein Plugin aus."))
    }

    /// 🔎️ Whether a resolution can be carried out at all: it names something to do, the document holds conflicts and a
    /// named one is open. Judged before a human is asked about it.
    pub fn check_conflict_resolution(&self, caller: &HistoryCaller<'_>, artifact_id: &str, conflict_id: Option<&str>, sets_policy: bool) -> Result<(), GatewayError> {
        if conflict_id.is_none() && !sets_policy {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "name a conflictId with its resolution, a mergePolicy, or both"));
        }
        if self.history_subject(artifact_id)? == Subject::Probe {
            return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "a probe document holds no conflicts"));
        }
        let Some(conflict_id) = conflict_id else { return Ok(()) };
        let conflicts = self.history_frame(caller, artifact_id, AppCommand::ReadConflictState)?;
        if conflicts.as_array().is_some_and(|conflicts| conflicts.iter().any(|conflict| conflict["id"] == conflict_id && conflict["status"] == "open")) {
            return Ok(());
        }
        Err(GatewayError::new(GatewayErrorCode::NotFound, format!("`{artifact_id}` holds no open conflict `{conflict_id}`; read artifact_state with the facet `conflicts`")).with_details(json!({ "conflictId": conflict_id })))
    }

    /// 🤝️ Resolves one conflict and, when named, pins the merge policy; answers the open conflicts afterwards.
    pub fn resolve_artifact_conflict(&self, caller: &HistoryCaller<'_>, artifact_id: &str, resolution: Option<(&str, u8)>, policy: Option<u8>) -> Result<Value, GatewayError> {
        self.check_conflict_resolution(caller, artifact_id, resolution.map(|(conflict_id, _)| conflict_id), policy.is_some())?;
        let mut conflicts = Value::Null;
        if let Some(policy) = policy {
            conflicts = self.history_frame(caller, artifact_id, AppCommand::SetMergePolicy { policy })?;
            #[cfg(not(target_arch = "wasm32"))]
            self.persist_merge_policy(artifact_id, policy)?;
        }
        if let Some((conflict_id, resolution)) = resolution {
            conflicts = self.history_frame(caller, artifact_id, AppCommand::ResolveConflict { conflict_id: conflict_id.to_string(), resolution })?;
        }
        let read = self.read_history(caller, artifact_id, Subject::Guest)?;
        let provenance = self.untrusted_artifact_provenance(artifact_id, UntrustedSource::ArtifactBody, &[&read.pack, &read.spr])?;
        Ok(json!({ "artifactRef": artifact_id, "contentStamp": read.content_stamp, "revision": read.revision, "untrusted": untrusted_content(&provenance, json!({ "conflicts": conflicts })) }))
    }
}

/// 👥️ The presence facet of one hub document: every peer the hub's relay last named except this session's own actor, or
/// why none is known.
pub fn presence_value(peers: Option<Vec<store::os_spr::PresencePeer>>, own_actor: &str) -> Value {
    match peers {
        Some(peers) => available(peers.iter().filter(|peer| peer.actor != own_actor).map(|peer| json!({ "actor": peer.actor, "label": peer.label, "userId": peer.user_id, "role": peer.role, "surface": peer.surface, "color": peer.color, "connectedAtMs": peer.connected_at_ms })).collect()),
        None => unavailable("presence-not-received", "The hub has sent no presence for this document yet.", "Der Hub hat für dieses Dokument noch keine Anwesenheit gesendet."),
    }
}

/// 📌️ The refusal of a history change that names no head it was decided on.
fn revision_required(verb: &str) -> GatewayError {
    GatewayError::new(GatewayErrorCode::InputInvalid, format!("history verb `{verb}` requires `expectedRevision`")).with_details(json!({
        "reason": "expectedRevisionRequired",
        "remedy": {
            "en": "Read history_get and pass its `revision` as `expectedRevision`.",
            "de": "history_get lesen und dessen `revision` als `expectedRevision` übergeben.",
        },
    }))
}

/// 📮️ A history move the hub did not acknowledge stays in this session, so its effect is unknown and it must not be
/// repeated blindly.
fn unacknowledged_outcome(mut error: GatewayError) -> GatewayError {
    if error.details["faultCode"] != HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE {
        return error;
    }
    error.retryable = false;
    error.with_context(json!({ "outcome": "unknown", "acknowledged": false }))
}

/// 📄️ The entries older than the `cursor` entry, newest first. A cursor names the last entry answered, so edits that
/// arrive between two pages neither repeat nor skip a row.
pub fn page_entries(entries: &[Value], cursor: Option<&str>, limit: Option<usize>) -> Result<(Vec<Value>, Option<String>), GatewayError> {
    let below = cursor.map(|text| text.parse::<u64>().map_err(|_| GatewayError::new(GatewayErrorCode::InputInvalid, "cursor is not one this tool returned"))).transpose()?;
    let seq = |entry: &Value| entry["seq"].as_u64().unwrap_or_default();
    let mut rows: Vec<&Value> = entries.iter().filter(|entry| below.is_none_or(|below| seq(entry) < below)).collect();
    rows.sort_by_key(|entry| std::cmp::Reverse(seq(entry)));
    let limit = limit.unwrap_or(HISTORY_PAGE_DEFAULT).max(1);
    let next = (rows.len() > limit).then(|| seq(rows[limit - 1]).to_string());
    Ok((rows.into_iter().take(limit).cloned().collect(), next))
}

/// 🔖️ Answers an entry's sequence under the name `history_apply` takes it by.
fn name_entry_seq(entry: &mut Value) {
    if let Some(entry) = entry.as_object_mut() {
        if let Some(seq) = entry.remove("seq") {
            entry.insert("entrySeq".to_string(), seq);
        }
    }
}

/// 🔭️ Refuses a checkpoint or alternative the history does not hold, before anything runs.
fn known_history_target(verb: &str, args: &Value, before: &HistoryRead) -> Result<(), GatewayError> {
    let (argument, known) = match verb {
        "switchAlternative" => ("alternativeId", &before.alternatives),
        "checkoutCheckpoint" => ("checkpointId", &before.checkpoints),
        _ => return Ok(()),
    };
    let id = args.get(argument).and_then(Value::as_str).unwrap_or_default();
    if known.iter().any(|row| row["id"] == id) {
        return Ok(());
    }
    Err(GatewayError::new(GatewayErrorCode::NotFound, format!("this history holds no {argument} `{id}`; read history_get for the ids it holds")).with_details(json!({ argument: id })))
}

type ProbeHistoryCommand = store::os_store::store_schema::ArtifactCommand<ProbeMutation>;

/// 🚫️ Why a verb left the history as it was.
fn unchanged_reason(verb: &str, before: &HistoryRead) -> Value {
    match verb {
        "undo" | "revertToCommand" if before.head["canUndo"] != true => typed_reason("nothing-to-undo", "There is nothing to undo.", "Es gibt nichts rückgängig zu machen."),
        "undo" | "revertToCommand" if before.entries.iter().find(|entry| entry["applied"] == true).is_some_and(|entry| entry["revertible"] == false) => typed_reason("foreign-author", "Undo withdraws only this agent's own edits; withdraw another author's edit through the history-edit actions.", "Rückgängig nimmt nur eigene Änderungen dieses Agenten zurück; Änderungen anderer über die Verlaufsbearbeitung zurückziehen."),
        "redo" => typed_reason("nothing-to-redo", "There is nothing to redo.", "Es gibt nichts wiederherzustellen."),
        _ => typed_reason("unchanged", "The history already was in this state.", "Der Verlauf war bereits in diesem Zustand."),
    }
}

/// 🧷️ Copies `extra`'s members into `base`.
fn merge(base: &mut Value, extra: &Value) {
    if let (Some(base), Some(extra)) = (base.as_object_mut(), extra.as_object()) {
        base.extend(extra.iter().map(|(key, value)| (key.clone(), value.clone())));
    }
}

/// 🧷️ The head of the guest's history rows, by the one definition every host stamps.
fn stamped_head(entries: &[Value]) -> String {
    semio_framework::kernel::history_head_edit_id(entries.iter().map(|entry| (entry["seq"].as_u64().unwrap_or_default(), entry["editId"].as_str(), entry["applied"] == true)))
}

fn revision_line(active: Option<&str>, trunk: &str) -> Option<String> {
    active.filter(|line| *line != trunk).map(str::to_owned)
}

#[cfg(test)]
mod head_tests {
    use super::*;

    /// 🧷️ The head corpus shared with both shells.
    #[test]
    fn history_heads_match_the_shared_corpus() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/📖️shell-reads/🔣️.json")).unwrap();
        for case in fixture["heads"].as_array().unwrap() {
            assert_eq!(stamped_head(case["upserts"].as_array().unwrap()), case["head"].as_str().unwrap(), "{}", case["name"]);
        }
        for case in fixture["revisionLines"].as_array().unwrap() {
            assert_eq!(revision_line(case["active"].as_str(), case["trunk"].as_str().unwrap()).as_deref(), case["line"].as_str(), "{}", case["name"]);
        }
    }
}
