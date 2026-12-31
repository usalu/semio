//! 🧵️ Backbone worker wire and history envelopes: the backbone worker wire, the operation ids, the history edit and envelope conversions and the hub socket url. See [`super`].

use super::*;

//#region 🔖️BackboneWorkerWire
/// 🧵️ Binary worker seam: `MAGIC` + `crate::os_pack::pack_rt::encode_wire_value` over a `DslValue`
/// tree (serde-shaped), shared by the wasm `store_worker` and `🏪️store/👷️worker/🟦️.ts`.
pub mod backbone_worker_wire {
    use crate::{ArtifactActorConfig, ArtifactActorMsg, ArtifactEvent, PersistenceBinding};
    
    use semio_framework_value_derive::{FromValue, ToValue};

    pub const MAGIC: u8 = 0x01;

    /// 🛑️ A prepared close and its exact document-owner receipt, shared with the browser worker.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
    #[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
    pub enum CloseWireV1 {
        PrepareClose { document_id: String, client_instance_id: String, request_id: String, #[value(default, skip_serializing_if = "Option::is_none")] space_id: Option<String> },
        CloseReceipt { document_id: String, client_instance_id: String, request_id: String, #[value(default, skip_serializing_if = "Option::is_none")] space_id: Option<String>, status: String },
    }

    impl CloseWireV1 {
        /// 🛂️ Checks the nonempty identity and the three defined outcomes.
        pub fn valid(&self) -> bool {
            let (document, client, request, space, status) = match self {
                Self::PrepareClose { document_id, client_instance_id, request_id, space_id } => (document_id, client_instance_id, request_id, space_id, None),
                Self::CloseReceipt { document_id, client_instance_id, request_id, space_id, status } => (document_id, client_instance_id, request_id, space_id, Some(status.as_str())),
            };
            !document.is_empty() && !client.is_empty() && !request.is_empty() && space.as_ref().is_none_or(|value| !value.is_empty()) && status.is_none_or(|value| matches!(value, "ready" | "unsaved" | "stale"))
        }
    }

    #[cfg(test)]
    mod close_wire_tests {
        use super::*;

        #[test]
        fn shared_close_wire_vectors_match_the_json_oracle() {
            use semio_framework_value::{DslValue, FromValue, ToValue};
            let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🛰️backbone/📨️worker-messages/🛑️close-receipt/🧪️tests/🔣️.json")).unwrap();
            for case in cases["cases"].as_array().unwrap() {
                let text = serde_json::to_string(&case["value"]).unwrap();
                let value: DslValue = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
                let parsed = CloseWireV1::from_value(value);
                let accepted = parsed.as_ref().is_ok_and(CloseWireV1::valid);
                assert_eq!(accepted, case["accepted"].as_bool().unwrap(), "{}", case["id"]);
                if accepted {
                    let mut expected = case["value"].clone();
                    if expected.get("spaceId").is_some_and(serde_json::Value::is_null) { expected.as_object_mut().unwrap().remove("spaceId"); }
                    let encoded = semio_framework_pack_json::to_json_string(&parsed.unwrap().to_value());
                    assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap(), expected);
                }
            }
        }

        #[test]
        fn exact_close_identity_round_trips() {
            let request = CloseWireV1::PrepareClose { document_id: "d".into(), client_instance_id: "c".into(), request_id: "r".into(), space_id: None };
            let receipt = CloseWireV1::CloseReceipt { document_id: "d".into(), client_instance_id: "c".into(), request_id: "r".into(), space_id: Some("s".into()), status: "ready".into() };
            for value in [request, receipt] {
                assert!(value.valid());
                let bytes = semio_os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&value));
                let decoded = semio_os_pack::pack_rt::decode_wire_value(&bytes).unwrap();
                let decoded: CloseWireV1 = semio_framework_value::FromValue::from_value(decoded).unwrap();
                assert_eq!(decoded, value);
            }
            assert!(!CloseWireV1::CloseReceipt { document_id: "d".into(), client_instance_id: "c".into(), request_id: "r".into(), space_id: None, status: "success".into() }.valid());
        }
    }

    #[derive(Clone, Debug, ToValue, FromValue)]
    #[value(tag = "kind", rename_all = "camelCase")]
    pub enum BackboneWorkerRequest {
        #[value(rename = "folder-capture-prepare")]
        FolderCapturePrepare { #[value(rename = "documentId")] document_id: String, #[value(rename = "clientInstanceId")] client_instance_id: String, #[value(rename = "requestId")] request_id: String, #[value(rename = "spaceId", default, skip_serializing_if = "Option::is_none")] space_id: Option<String>, source: String },
        #[value(rename = "folder-capture-cancel")]
        FolderCaptureCancel { #[value(rename = "documentId")] document_id: String, #[value(rename = "clientInstanceId")] client_instance_id: String, #[value(rename = "requestId")] request_id: String, #[value(rename = "spaceId", default, skip_serializing_if = "Option::is_none")] space_id: Option<String> },
        #[value(rename = "folder-capture-submit")]
        FolderCaptureSubmit { #[value(rename = "documentId")] document_id: String, #[value(rename = "clientInstanceId")] client_instance_id: String, #[value(rename = "requestId")] request_id: String, #[value(rename = "spaceId", default, skip_serializing_if = "Option::is_none")] space_id: Option<String>, #[value(rename = "permitId")] permit_id: String, archive: Vec<u8> },
        Open {
            document_id: String,
            #[value(default, skip_serializing_if = "Option::is_none")]
            client_instance_id: Option<String>,
            schema: String,
            bindings: Vec<PersistenceBinding>,
            #[value(default, skip_serializing_if = "Option::is_none")]
            watch_external: Option<bool>,
            actor: String,
            actor_identity_grant: semio_framework_value::RetainedCloneGrant,
        },
        Close {
            document_id: String,
            #[value(default, skip_serializing_if = "Option::is_none")]
            client_instance_id: Option<String>,
        },
        Send {
            document_id: String,
            #[value(default, skip_serializing_if = "Option::is_none")]
            client_instance_id: Option<String>,
            message: Box<ArtifactActorMsg>,
        },
    }

    #[derive(Clone, Debug, ToValue, FromValue)]
    #[value(tag = "kind", rename_all = "camelCase")]
    pub enum BackboneWorkerResponse {
        #[value(rename = "folder-capture-prepared")]
        FolderCapturePrepared { #[value(rename = "documentId")] document_id: String, #[value(rename = "clientInstanceId")] client_instance_id: String, #[value(rename = "requestId")] request_id: String, #[value(rename = "spaceId", default, skip_serializing_if = "Option::is_none")] space_id: Option<String>, outcome: String },
        #[value(rename = "folder-capture-cancelled")]
        FolderCaptureCancelled { #[value(rename = "documentId")] document_id: String, #[value(rename = "clientInstanceId")] client_instance_id: String, #[value(rename = "requestId")] request_id: String, #[value(rename = "spaceId", default, skip_serializing_if = "Option::is_none")] space_id: Option<String>, outcome: String },
        #[value(rename = "folder-capture-terminal")]
        FolderCaptureTerminal { #[value(rename = "documentId")] document_id: String, #[value(rename = "clientInstanceId")] client_instance_id: String, #[value(rename = "requestId")] request_id: String, #[value(rename = "spaceId", default, skip_serializing_if = "Option::is_none")] space_id: Option<String>, #[value(rename = "permitId")] permit_id: String, result: FolderCaptureUnavailableV1 },
        Event { document_id: String, client_instance_id: String, event: ArtifactEvent },
        Ready,
    }

    #[derive(Clone, Debug, ToValue, FromValue)]
    #[value(tag = "kind", rename_all = "camelCase")]
    pub enum FolderCaptureUnavailableV1 { Unavailable }

    fn capture_fields_valid(value: &semio_framework_value::DslValue) -> bool {
        use semio_framework_value::DslValue;
        let DslValue::Object(fields) = value else { return true };
        let kind = fields.iter().find_map(|(name, value)| if name == "kind" { if let DslValue::String(value) = value { Some(value.as_str()) } else { None } } else { None });
        let extras: &[&str] = match kind {
            Some("folder-capture-prepare") => &["source"],
            Some("folder-capture-cancel") => &[],
            Some("folder-capture-submit") => &["permitId", "archive"],
            _ => return true,
        };
        let required = ["kind", "documentId", "clientInstanceId", "requestId"];
        let count = |key: &str| fields.iter().filter(|(name, _)| name == key).count();
        required.iter().chain(extras.iter()).all(|key| count(key) == 1)
            && count("spaceId") <= 1
            && fields.iter().all(|(name, value)| required.contains(&name.as_str()) || extras.contains(&name.as_str()) || (name == "spaceId" && matches!(value, DslValue::String(_))))
    }

    fn capture_id(value: &str) -> bool {
        !value.is_empty() && value.len() <= 256 && !value.bytes().any(|byte| byte < 0x20 || byte == 0x7f)
    }

    fn capture_uuid(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() == 36 && bytes.iter().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => *byte == b'-',
            14 => *byte == b'4',
            19 => matches!(*byte, b'8' | b'9' | b'a' | b'b'),
            _ => byte.is_ascii_digit() || matches!(*byte, b'a'..=b'f'),
        })
    }

    fn capture_request_id(value: &str) -> bool {
        value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')) && value.bytes().any(|byte| byte != b'0')
    }

    /// 🚫️ Refuses folder custody when the Rust worker has no folder capture owner.
    pub fn folder_capture_unavailable_v1(request: &BackboneWorkerRequest) -> Option<BackboneWorkerResponse> {
        match request {
            BackboneWorkerRequest::FolderCapturePrepare { document_id, client_instance_id, request_id, space_id, .. } => Some(BackboneWorkerResponse::FolderCapturePrepared { document_id: document_id.clone(), client_instance_id: client_instance_id.clone(), request_id: request_id.clone(), space_id: space_id.clone(), outcome: "unavailable".into() }),
            BackboneWorkerRequest::FolderCaptureCancel { document_id, client_instance_id, request_id, space_id } => Some(BackboneWorkerResponse::FolderCaptureCancelled { document_id: document_id.clone(), client_instance_id: client_instance_id.clone(), request_id: request_id.clone(), space_id: space_id.clone(), outcome: "unavailable".into() }),
            BackboneWorkerRequest::FolderCaptureSubmit { document_id, client_instance_id, request_id, space_id, permit_id, .. } => Some(BackboneWorkerResponse::FolderCaptureTerminal { document_id: document_id.clone(), client_instance_id: client_instance_id.clone(), request_id: request_id.clone(), space_id: space_id.clone(), permit_id: permit_id.clone(), result: FolderCaptureUnavailableV1::Unavailable }),
            _ => None,
        }
    }

    #[cfg(test)]
    mod folder_capture_wire_tests {
        use super::*;
        use semio_framework_value::{FromValue, ToValue};

        #[test]
        fn unavailable_capture_is_correlated_and_never_issues_a_permit() {
            let request = BackboneWorkerRequest::FolderCapturePrepare { document_id: "d".into(), client_instance_id: "4e8d77f5-0b78-43c6-ae82-0cd9d0664e53".into(), request_id: "c367142d1c374036851004aece0b59b4".into(), space_id: None, source: "auto".into() };
            assert!(request.valid_capture());
            let mut malformed = request.to_value();
            if let semio_framework_value::DslValue::Object(ref mut fields) = malformed { fields.push(("extra".into(), semio_framework_value::DslValue::Bool(true))); }
            assert!(!capture_fields_valid(&malformed));
            let decoded = BackboneWorkerRequest::from_value(request.to_value()).unwrap();
            assert!(decoded.valid_capture());
            let response = folder_capture_unavailable_v1(&decoded).unwrap();
            let text = semio_framework_pack_json::to_json_string(&response.to_value());
            let value: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(value["kind"], "folder-capture-prepared");
            assert_eq!(value["outcome"], "unavailable");
            assert_eq!(value["requestId"], "c367142d1c374036851004aece0b59b4");
            assert!(value.get("permitId").is_none());
        }
    }

    impl BackboneWorkerRequest {
        fn valid_capture(&self) -> bool {
            let (document, client, request, space, source, submit) = match self {
                Self::FolderCapturePrepare { document_id, client_instance_id, request_id, space_id, source } => (document_id, client_instance_id, request_id, space_id, Some(source.as_str()), None),
                Self::FolderCaptureCancel { document_id, client_instance_id, request_id, space_id } => (document_id, client_instance_id, request_id, space_id, None, None),
                Self::FolderCaptureSubmit { document_id, client_instance_id, request_id, space_id, permit_id, archive } => (document_id, client_instance_id, request_id, space_id, None, Some((permit_id, archive))),
                _ => return true,
            };
            capture_id(document) && capture_uuid(client) && capture_request_id(request) && space.as_ref().is_none_or(|value| capture_id(value)) && source.is_none_or(|value| matches!(value, "auto" | "manual")) && submit.is_none_or(|(permit, archive)| capture_uuid(permit) && !archive.is_empty() && archive.len() <= semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES && archive[0] == 1)
        }
        pub async fn actor_config(&self) -> Option<ArtifactActorConfig> {
            let Self::Open { document_id, schema, bindings, watch_external, actor, actor_identity_grant, .. } = self else {
                return None;
            };
            Some(ArtifactActorConfig { document_id: document_id.clone(), schema: schema.clone(), bindings: bindings.clone(), watch_external: watch_external.unwrap_or(true), actor: actor.clone(), actor_identity_grant: *actor_identity_grant })
        }
    }

    pub fn encode_request(request: &BackboneWorkerRequest) -> Vec<u8> {
        let dsl = semio_framework_value::ToValue::to_value(request);
        let mut bytes = vec![MAGIC];
        bytes.extend(semio_os_pack::pack_rt::encode_wire_value(&dsl));
        bytes
    }

    pub async fn decode_request(bytes: &[u8]) -> Result<BackboneWorkerRequest, String> {
        let (magic, payload) = bytes.split_first().ok_or_else(|| "backbone worker wire: empty".to_string())?;
        if *magic != MAGIC {
            return Err(format!("backbone worker wire: unknown magic {magic}"));
        }
        let dsl = semio_os_pack::pack_rt::decode_wire_value(payload).map_err(|error| error.to_string())?;
        if !capture_fields_valid(&dsl) { return Err("backbone worker: invalid folder capture fields".into()); }
        let request: BackboneWorkerRequest = semio_framework_value::FromValue::from_value(dsl).map_err(|error| error.to_string())?;
        if !request.valid_capture() { return Err("backbone worker: invalid folder capture request".into()); }
        Ok(request)
    }

    pub fn encode_response(response: &BackboneWorkerResponse) -> Vec<u8> {
        let dsl = semio_framework_value::ToValue::to_value(response);
        let mut bytes = vec![MAGIC];
        bytes.extend(semio_os_pack::pack_rt::encode_wire_value(&dsl));
        bytes
    }

    pub async fn decode_response(bytes: &[u8]) -> Result<BackboneWorkerResponse, String> {
        let (magic, payload) = bytes.split_first().ok_or_else(|| "backbone worker wire: empty".to_string())?;
        if *magic != MAGIC {
            return Err(format!("backbone worker wire: unknown magic {magic}"));
        }
        let dsl = semio_os_pack::pack_rt::decode_wire_value(payload).map_err(|error| error.to_string())?;
        semio_framework_value::FromValue::from_value(dsl).map_err(|error| error.to_string())
    }
}
//#endregion 🔖️BackboneWorkerWire

//#region 🔖️Endpoints
/// 🆔️ One `HistoryEdit`'s op ids, matching `crate::os_spr::mutation_envelope_from_edit`'s own
/// fallback convention (`meta[i].op_id` when present, else `"{edit.id}#{i}"`) so this is the SAME
/// id a live-dispatched envelope for this edit already carries. This is the ONE id domain the
/// actor's dedup set uses — computed here and ONLY here, so a locally-flushed edit's spr entry
/// and the envelope built from re-reading that same spr always agree, fixing the actor's old
/// self-re-ingest bug (mixing envelope op ids with raw JSON edit ids) by construction.
fn op_ids_of(edit: &semio_os_spr::HistoryEdit) -> Vec<String> {
    match &edit.meta {
        Some(metas) if metas.len() == edit.ops.len() => metas.iter().enumerate().map(|(index, meta)| meta.op_id.clone().unwrap_or_else(|| format!("{}#{index}", edit.id))).collect(),
        _ => (0..edit.ops.len()).map(|index| format!("{}#{index}", edit.id)).collect(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn document_archive_hash(archive: &[u8]) -> String {
    semio_framework_hash::hash_bytes(archive)
}

/// 🆔️ Every event id in an spr byte log — each edit's op ids and each transition's id — the
/// actor's dedup/known-ids set, read directly off the binary history (NEVER via
/// `parse_document_spr`, whose meta-absent branch mints fresh random ids on every read).
#[cfg(not(target_arch = "wasm32"))]
pub async fn spr_op_ids(spr: &[u8]) -> Result<std::collections::HashSet<String>, String> {
    let log = semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.map_err(|error| error.to_string())?;
    let mut ids = std::collections::HashSet::new();
    for edit in &log.edits {
        ids.extend(op_ids_of(edit));
    }
    ids.extend(log.transitions.iter().map(|transition| transition.id.clone()));
    Ok(ids)
}

/// 🚧️ How many leading envelopes of a received batch a folder file holding `log` can take without holding more than `limit`
/// causal identities when it is opened again; one it already `known`s costs nothing.
#[cfg(not(target_arch = "wasm32"))]
pub fn received_that_fit(log: &semio_os_spr::HistoryLog, known: &std::collections::HashSet<String>, received: &[MutationEnvelope], limit: usize) -> usize {
    let mut held = semio_os_spr::MutationDag::history_identities(log.edits.iter().map(|edit| edit.ops.len()), log.transitions.len());
    received
        .iter()
        .take_while(|envelope| {
            let fresh = !known.contains(&envelope.mutation_id.0);
            held += usize::from(fresh);
            !fresh || held <= limit
        })
        .count()
}

/// 📜️ Every event an spr byte log persists, as the causal envelopes a store ingests: each
/// edit's operations in log order, then every history transition — a persisted document IS its
/// genesis pack plus exactly these events.
pub async fn spr_history(spr: &[u8]) -> Result<semio_os_spr::HistoryLog, String> {
    semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.map_err(|error| error.to_string())
}

/// 🧮️ The identity leases `history_events` mints: one per forward operation.
pub fn history_identity_units(log: &semio_os_spr::HistoryLog) -> usize {
    log.edits.iter().map(|edit| edit.ops.len()).sum()
}

/// 📜️ Every decoded history event as the causal envelopes a store ingests, charged to the calling turn's effect.
pub fn history_events(log: &semio_os_spr::HistoryLog, document_id: &str, schema: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Vec<MutationEnvelope>, String> {
    let mut events = Vec::new();
    for edit in &log.edits {
        events.extend(envelopes_from_history_edit(edit, document_id, schema, effect)?);
    }
    events.extend(log.transitions.iter().map(|transition| transition.to_envelope(document_id)));
    Ok(events)
}

/// 🪙️ Mints the whole history through one host-funded identity turn.
pub fn history_events_in_turn(log: &semio_os_spr::HistoryLog, document_id: &str, schema: &str, grant: semio_framework_value::RetainedCloneGrant) -> Result<Vec<MutationEnvelope>, String> {
    actor_identity_turn(history_identity_units(log), grant, |effect| history_events(log, document_id, schema, effect).map_err(|message| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message))).map_err(ValueError::into_message)
}

/// 📦️ Rebuilds real {@link MutationEnvelope}s (one per forward op, genuine `OpBinary`
/// payloads straight from the edit's own binary `OpPayload`s — no codec, no JSON) from one
/// `HistoryEdit` decoded off the spr bytes, so an appended external edit can flow through the
/// store's causal DAG (`ingest_remote` → `edit_from_operation_envelope_cold`). A binary-less op payload
/// is a hard error — `.spr` is binary-only since B1, so every real op has one.
pub fn envelopes_from_history_edit(edit: &semio_os_spr::HistoryEdit, document_id: &str, schema: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Vec<MutationEnvelope>, String> {
    if !actor_identity_batch_admits(edit.ops.len(),effect){return Err("original history identity batch exceeds caller lease authority".into());}
    for index in 0..edit.ops.len(){if edit.meta.as_ref().and_then(|metas|metas.get(index)).and_then(|meta|meta.author_id.as_ref()).or(edit.actor.as_ref()).is_none(){return Err(format!("edit {} op {index} has no authentic actor identity",edit.id));}}
    let op_ids = op_ids_of(edit);
    let mut envelopes = Vec::with_capacity(edit.ops.len());
    for (index, op) in edit.ops.iter().enumerate() {
        let payload = op.binary.as_deref().ok_or_else(|| format!("edit {} op {index} has no binary payload", edit.id)).and_then(|bytes| semio_os_spr::CausalPayload::try_from_slice(bytes).map_err(ValueError::into_message))?;
        let meta = edit.meta.as_ref().and_then(|metas| metas.get(index));
        let dependencies = meta.map(|m| m.dependencies.iter().cloned().map(MutationId).collect()).unwrap_or_default();
        let original_actor=meta.and_then(|meta|meta.author_id.as_ref()).or(edit.actor.as_ref()).expect("original actor presence validated before envelope birth");
        let(actor,_)=original_actor.admit_clone(effect).result.map_err(ValueError::into_message)?;
        let references = meta.and_then(|meta| meta.references.clone());
        let timestamp = match meta.and_then(|meta| meta.hlt) {
            Some((actor, physical_ms, logical)) => semio_os_spr::HybridLogicalTimestamp { actor, physical_ms: u64::try_from(physical_ms).map_err(|_| format!("edit {} op {index} has a negative hybrid-clock physical time", edit.id))?, logical },
            None => semio_os_spr::HybridLogicalTimestamp::new(0, 0),
        };
        envelopes.push(MutationEnvelope {
            mutation_id: MutationId(op_ids[index].clone()),
            document_id: ArtifactId(document_id.to_string()),
            actor: ActorId(actor),
            dependencies,
            observed: None,
            target: Vec::new(),
            diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId(schema.to_string()), payload },
            inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId(schema.to_string()), payload: Default::default() },
            timestamp,
            transaction: meta.and_then(|meta| meta.transaction.clone()), verb: edit.verb.clone(), line: edit.line.clone(),
            references,
        });
    }
    Ok(envelopes)
}

/// 📦️ The inverse of {@link envelopes_from_history_edit}: one `MutationEnvelope` -> one
/// `HistoryEdit` with a real binary `OpPayload` and populated meta (`op_id` == the envelope's own
/// id, so a later `op_ids_of` re-read agrees) — the byte-level twin of
/// `crate::os_store::ledger::edit_from_operation_envelope_cold`, for appending a locally-flushed envelope to the spr log.
///
/// 🎞️ `crate::os_spr::causal::MutationEnvelope` (this fn's input) carries no group_id —
/// same precedent as its already-absent `semantic_kind`/`label`/`undo_policy`, see
/// `command::MutationMeta.group_id`'s doc comment. A remote-ingested edit is therefore
/// never a recognized composite-gesture member; group undo degrades it to a foreign/
/// solitary edit, matching how this whole envelope is already `undo_policy: 0`-flattened.
///
/// 🔀️ A remote-ingested envelope carries no provenance of its own: the authoring peer
/// already resolved any contribution or transaction locally and shipped the resulting
/// OWNER ops, so this side records exactly what it receives — an owner edit.
#[cfg(not(target_arch = "wasm32"))]
pub async fn history_edit_from_envelope(envelope: &MutationEnvelope) -> semio_os_spr::HistoryEdit {
    semio_os_spr::HistoryEdit::from_envelope(envelope, now_ms().await.to_string())
}

/// 🔗️ Derives a semio_hub WebSocket URL: `remote://host:port` (or `http(s)://`, `ws(s)://`) →
/// `ws(s)://host:port/scopes/{space_id}%2F{document_id}/document/ws`, with an out-of-band
/// `?surface=` appended when the binding carries one (contract §C0's presence scope, ticket
/// 26/08/16/HUB-SPACES-…: `(space_id, document_id, surface)` — `surface` rides outside the wire
/// protocol rather than widening `PresencePeer`'s already-full flag byte). Actor identity is never
/// a query parameter — the server binds it from the session credential.
pub async fn hub_ws_url(base_url: &str, space_id: &str, document_id: &str, surface: Option<&str>) -> String {
    let secure = base_url.starts_with("https://") || base_url.starts_with("wss://");
    let authority = base_url.split_once("://").map(|(_, rest)| rest).unwrap_or(base_url).split('/').next().unwrap_or(base_url);
    let scheme = if secure { "wss" } else { "ws" };
    let scope = semio_os_directory_client::encode_url_component(&format!("{space_id}/{document_id}"));
    match surface {
        Some(surface) => format!("{scheme}://{authority}/scopes/{scope}/document/ws?surface={}", semio_os_directory_client::encode_url_component(surface)),
        None => format!("{scheme}://{authority}/scopes/{scope}/document/ws"),
    }
}
//#endregion 🔖️Endpoints
