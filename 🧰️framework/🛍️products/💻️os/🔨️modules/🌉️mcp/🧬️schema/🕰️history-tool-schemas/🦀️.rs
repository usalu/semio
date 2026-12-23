//! 🕰️ History and state tool schemas of the os.mcp registry: the `artifact_state`, `history_get`, `history_apply` and
//! `conflict_resolve` input and output shapes. See [`super`].

use super::*;

/// 🧩️ The facets `artifact_state` can answer.
pub const ARTIFACT_STATE_FACETS: [&str; 9] = ["document", "config", "draft", "windowConfigs", "interaction", "children", "conflicts", "presence", "notices"];

/// 🎛️ The verbs `history_apply` accepts.
pub const HISTORY_APPLY_VERBS: [&str; 10] = ["editPast", "undo", "redo", "commitCheckpoint", "createAlternative", "switchAlternative", "checkoutCheckpoint", "revertToCommand", "setHistoryCommandFilter", "restore"];

fn closed_object(properties: serde_json::Value, required: &[&str]) -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

/// 📌️ The complete head stamp a mutating call was decided on.
pub fn revision_stamp_shape() -> serde_json::Value {
    closed_object(serde_json::json!({ "artifactId": { "type": "string" }, "headEditId": { "type": "string" }, "cursor": { "type": "string" } }), &["artifactId", "headEditId", "cursor"])
}

fn described(mut shape: serde_json::Value, description: &str) -> serde_json::Value {
    shape["description"] = serde_json::json!(description);
    shape
}

fn page_cursor_shape() -> serde_json::Value {
    serde_json::json!({ "type": "string", "pattern": "^[0-9]+$" })
}

fn next_cursor_shape() -> serde_json::Value {
    serde_json::json!({ "type": ["string", "null"] })
}

fn history_head_properties() -> serde_json::Value {
    serde_json::json!({
        "cursor": { "type": "integer", "minimum": 0 },
        "canUndo": { "type": "boolean" },
        "canRedo": { "type": "boolean" },
        "commandFilter": { "type": "string" },
        "activeAlternativeId": { "type": ["string", "null"] },
        "currentCheckpointId": { "type": ["string", "null"] },
    })
}

fn typed_reason_shape() -> serde_json::Value {
    closed_object(serde_json::json!({ "code": { "type": "string" }, "message": closed_object(serde_json::json!({ "en": { "type": "string" }, "de": { "type": "string" } }), &["en", "de"]) }), &["code", "message"])
}

/// 📑️ `shape`, or the summary of the pages it moved to when it is larger than one answer member may be.
fn paged_or(shape: serde_json::Value) -> serde_json::Value {
    let summary = closed_object(serde_json::json!({ "paged": { "const": true }, "resource": { "type": "string" }, "sha256": { "type": "string" }, "totalBytes": { "type": "integer" }, "pageBytes": { "type": "integer" }, "pageCount": { "type": "integer" }, "shape": { "type": "object" } }), &["paged", "resource", "sha256", "totalBytes", "pageBytes", "pageCount", "shape"]);
    serde_json::json!({ "anyOf": [shape, summary] })
}

/// 🕰️ A past point of one document: a checkpoint, or the number of applied edits.
pub fn history_point_shape() -> serde_json::Value {
    serde_json::json!({ "oneOf": [closed_object(serde_json::json!({ "checkpointId": { "type": "string", "minLength": 1 } }), &["checkpointId"]), closed_object(serde_json::json!({ "editOrdinal": { "type": "integer", "minimum": 0 } }), &["editOrdinal"])] })
}

pub fn artifact_state_input_shape() -> serde_json::Value {
    closed_object(serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "facets": { "type": "array", "items": { "enum": ARTIFACT_STATE_FACETS }, "uniqueItems": true },
        "at": history_point_shape(),
        "cursor": page_cursor_shape(),
        "limit": { "type": "integer", "minimum": 1, "maximum": ARTIFACT_STATE_FACETS.len() },
    }), &["artifactRef"])
}

pub fn artifact_state_output_shape() -> serde_json::Value {
    let facet = serde_json::json!({ "oneOf": [
        closed_object(serde_json::json!({ "available": { "const": true }, "value": {} }), &["available", "value"]),
        closed_object(serde_json::json!({ "available": { "const": false }, "reason": typed_reason_shape() }), &["available", "reason"]),
    ] });
    closed_object(serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "contentStamp": { "anyOf": [snapshot_content_stamp_shape(), { "type": "null" }] },
        "nextCursor": next_cursor_shape(),
        "at": history_point_shape(),
        "untrusted": untrusted_content_shape_with(closed_object(serde_json::json!({ "facets": { "type": "object", "propertyNames": { "enum": ARTIFACT_STATE_FACETS }, "additionalProperties": facet } }), &["facets"])),
    }), &["artifactRef", "contentStamp", "nextCursor", "untrusted"])
}

pub fn history_get_input_shape() -> serde_json::Value {
    closed_object(serde_json::json!({ "artifactRef": artifact_id_shape(), "cursor": page_cursor_shape(), "limit": { "type": "integer", "minimum": 1, "maximum": 1000 } }), &["artifactRef"])
}

pub fn history_get_output_shape() -> serde_json::Value {
    let mut properties = serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "contentStamp": snapshot_content_stamp_shape(),
        "revision": revision_stamp_shape(),
        "totalEntries": { "type": "integer", "minimum": 0 },
        "nextCursor": next_cursor_shape(),
        "untrusted": untrusted_content_shape_with(closed_object(serde_json::json!({
            "entries": paged_or(serde_json::json!({ "type": "array", "items": { "type": "object", "properties": { "entrySeq": { "type": "integer", "minimum": 0, "description": "What history_apply takes as `entrySeq` for revertToCommand. — Was history_apply für revertToCommand als `entrySeq` erwartet." }, "editId": { "type": ["string", "null"], "description": "What history_apply takes as `editId` for restore. — Was history_apply für restore als `editId` erwartet." } }, "required": ["entrySeq"] } })),
            "checkpoints": paged_or(serde_json::json!({ "type": "array", "items": { "type": "object" } })),
            "alternatives": paged_or(serde_json::json!({ "type": "array", "items": { "type": "object" } })),
            "transitions": paged_or(serde_json::json!({ "type": "array", "items": closed_object(serde_json::json!({ "id": { "type": "string" }, "kind": { "type": "string" }, "author": { "type": "string" }, "timestamp": { "type": "integer" } }), &["id", "kind", "author", "timestamp"]) })),
        }), &["entries", "checkpoints", "alternatives", "transitions"])),
    });
    let head = history_head_properties();
    properties.as_object_mut().expect("object literal").extend(head.as_object().expect("object literal").clone());
    closed_object(properties, &["artifactRef", "contentStamp", "revision", "totalEntries", "nextCursor", "cursor", "canUndo", "canRedo", "commandFilter", "untrusted"])
}

pub fn history_apply_input_shape() -> serde_json::Value {
    closed_object(serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "verb": { "enum": HISTORY_APPLY_VERBS },
        "message": { "type": "string" },
        "name": { "type": "string", "minLength": 1 },
        "alternativeId": { "type": "string", "minLength": 1 },
        "checkpointId": { "type": "string", "minLength": 1 },
        "entrySeq": { "type": "integer", "minimum": 0 },
        "editId": { "type": "string", "minLength": 1 },
        "opIndex": { "type": "integer", "minimum": 0, "description": "Which operation of the edit `editPast` changes; 0 when omitted. — Welche Operation der Änderung `editPast` ändert; ohne Angabe 0." },
        "inputs": { "type": "array", "minItems": 1, "items": { "type": "object", "properties": { "path": { "type": "string" }, "value": {} }, "required": ["path", "value"], "additionalProperties": false }, "description": "The new inputs of `editPast`: an RFC 6901 pointer inside the operation and its value. The later operations are replayed and the result is kept as a new alternative named `name`. — Die neuen Eingaben von `editPast`: ein RFC-6901-Zeiger in der Operation und sein Wert. Die späteren Operationen werden wiederholt, das Ergebnis bleibt als neue Alternative namens `name`." },
        "value": { "enum": ["all", "withoutMutations", "onlyMutations"] },
        "expectedRevision": described(revision_stamp_shape(), "The `revision` of history_get the verb was decided on. Required for every verb but setHistoryCommandFilter. — Die `revision` aus history_get, auf der die Entscheidung beruht. Für jedes Verb außer setHistoryCommandFilter erforderlich."),
        "idempotencyKey": { "type": "string", "minLength": 1, "maxLength": 128, "description": "Repeat it only to retry this exact call. Required for commitCheckpoint and createAlternative. — Nur wiederholen, um genau diesen Aufruf erneut zu versuchen. Für commitCheckpoint und createAlternative erforderlich." },
    }), &["artifactRef", "verb"])
}

pub fn history_apply_output_shape() -> serde_json::Value {
    closed_object(serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "verb": { "enum": HISTORY_APPLY_VERBS },
        "changed": { "type": "boolean" },
        "reason": { "oneOf": [typed_reason_shape(), { "type": "null" }] },
        "before": revision_stamp_shape(),
        "after": revision_stamp_shape(),
        "contentStamp": snapshot_content_stamp_shape(),
        "head": closed_object(history_head_properties(), &["cursor", "canUndo", "canRedo", "commandFilter"]),
    }), &["artifactRef", "verb", "changed", "reason", "before", "after", "contentStamp", "head"])
}

pub fn conflict_resolve_input_shape() -> serde_json::Value {
    closed_object(serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "conflictId": { "type": "string", "minLength": 1 },
        "resolution": { "enum": ["accept", "discard"] },
        "mergePolicy": { "enum": ["laissezFaire", "normal", "vigilant"] },
        "approvalHandle": { "type": "string" },
    }), &["artifactRef"])
}

pub fn conflict_resolve_output_shape() -> serde_json::Value {
    closed_object(serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "contentStamp": snapshot_content_stamp_shape(),
        "revision": revision_stamp_shape(),
        "untrusted": untrusted_content_shape_with(closed_object(serde_json::json!({ "conflicts": {} }), &["conflicts"])),
    }), &["artifactRef", "contentStamp", "revision", "untrusted"])
}

pub fn artifact_state_input_schema() -> serde_json::Value {
    wire("artifact.state", "input", artifact_state_input_shape())
}

pub fn artifact_state_output_schema() -> serde_json::Value {
    wire("artifact.state", "output", artifact_state_output_shape())
}

pub fn history_get_input_schema() -> serde_json::Value {
    wire("history.get", "input", history_get_input_shape())
}

pub fn history_get_output_schema() -> serde_json::Value {
    wire("history.get", "output", history_get_output_shape())
}

pub fn history_apply_input_schema() -> serde_json::Value {
    wire("history.apply", "input", history_apply_input_shape())
}

pub fn history_apply_output_schema() -> serde_json::Value {
    wire("history.apply", "output", history_apply_output_shape())
}

pub fn conflict_resolve_input_schema() -> serde_json::Value {
    wire("conflict.resolve", "input", conflict_resolve_input_shape())
}

pub fn conflict_resolve_output_schema() -> serde_json::Value {
    wire("conflict.resolve", "output", conflict_resolve_output_shape())
}
