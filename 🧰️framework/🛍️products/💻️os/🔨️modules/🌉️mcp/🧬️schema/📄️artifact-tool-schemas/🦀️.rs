//! 📄️ Artifact tool schemas of the os.mcp registry: the open, create, validate, snapshot and export input and output shapes. See [`super`].

use super::*;

//#region 🔖️ToolSchemas
//#region 🔖️ArtifactToolSchemas
/// 🆔️ The one artifact id grammar every gateway input and resource uri enforces; the language-agnostic fixture and the AJV oracle live under `🧪️tests/🆔️artifact-id`.
pub const ARTIFACT_ID_PATTERN: &str = "^[A-Za-z0-9]([A-Za-z0-9._-]{0,126}[A-Za-z0-9_-])?$";
pub const ARTIFACT_ID_MAX_LENGTH: usize = 128;

pub fn artifact_id_shape() -> serde_json::Value {
    serde_json::json!({ "type": "string", "minLength": 1, "maxLength": ARTIFACT_ID_MAX_LENGTH, "pattern": ARTIFACT_ID_PATTERN })
}

pub fn is_artifact_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    let (Some(&first), Some(&last)) = (bytes.first(), bytes.last()) else { return false };
    bytes.len() <= ARTIFACT_ID_MAX_LENGTH
        && first.is_ascii_alphanumeric()
        && (last.is_ascii_alphanumeric() || last == b'_' || last == b'-')
        && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/// 🚫️ The refusal for an id outside [`ARTIFACT_ID_PATTERN`]; it never echoes the id, which may be a stringified reply.
pub fn invalid_artifact_id(_id: &str) -> GatewayError {
    GatewayError::new(GatewayErrorCode::InputInvalid, format!("artifact id must match {ARTIFACT_ID_PATTERN} and be at most {ARTIFACT_ID_MAX_LENGTH} characters"))
}

/// 🧷️ A digest of a document's current content alone: the head snapshot and every owned member, never the history, so equal
/// content has an equal stamp whatever was edited, undone or redone on the way. It never guards a write: a stale base is
/// refused on the history position, `expectedRevision`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SnapshotContentStamp {
    pub kind: String,
    pub artifact_id: String,
    pub content_sha256: String,
}

/// 🔏️ The stamp of a document without members: its current snapshot pack, hashed in bounded chunks, stopping when its
/// caller withdraws the request.
pub fn snapshot_content_stamp(artifact_id: &str, pack: &[u8], cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    composition_content_stamp(artifact_id, pack, &[], cancelled)
}

/// 🪆️ The stamp of a composed document: its current snapshot pack followed by every owned member's key and pack, so a change
/// in a member changes the stamp. A document without members stamps exactly as its snapshot.
pub fn composition_content_stamp(artifact_id: &str, pack: &[u8], children: &[(String, Vec<u8>)], mut cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    let mut hash = framework_hash::Sha256::new();
    hash.update(b"semio.mcp.snapshot-content/v1\0");
    for part in std::iter::once(pack).chain(children.iter().flat_map(|(name, bytes)| [name.as_bytes(), bytes.as_slice()])) {
        if cancelled() { return None; }
        hash.update(&(part.len() as u64).to_be_bytes());
        for chunk in part.chunks(65536) {
            if cancelled() { return None; }
            hash.update(chunk);
        }
    }
    if cancelled() { return None; }
    Some(SnapshotContentStamp { kind: "snapshot-content/v1".into(), artifact_id: artifact_id.into(), content_sha256: framework_hash::hex_lower(&hash.finalize()) })
}

pub fn snapshot_content_stamp_shape() -> serde_json::Value {
    serde_json::json!({"type":"object","description":"Digest of the current content alone: equal content, equal stamp, whatever the history did. Guard a write with expectedRevision, never with this. — Prüfsumme nur des aktuellen Inhalts: gleicher Inhalt, gleicher Stempel, unabhängig vom Verlauf. Einen Schreibzugriff mit expectedRevision absichern, nie damit.","properties":{"kind":{"const":"snapshot-content/v1"},"artifactId":artifact_id_shape(),"contentSha256":{"type":"string","pattern":"^[0-9a-f]{64}$"}},"required":["kind","artifactId","contentSha256"],"additionalProperties":false})
}

pub fn artifact_open_input_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "artifactId": artifact_id_shape() }, "required": ["artifactId"], "additionalProperties": false })
}

pub fn artifact_open_input_schema() -> serde_json::Value {
    wire("artifact.open", "input", artifact_open_input_shape())
}

/// 📐️ Deliberately NOT the resource's full-body shape (`semio://artifact/{id}` — packBytes/sprBytes/
/// historyBasePackBase64/sprBase64): `artifact_open` answers identity/kind/content stamp/size, never the whole body.
pub fn artifact_open_output_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "artifactId": { "type": "string" },
            "kind": { "type": ["string", "null"] },
            "artifactKind": { "type": ["string", "null"] },
            "contentStamp": { "anyOf": [snapshot_content_stamp_shape(), {"type":"null"}] },
            "sizeBytes": { "type": ["integer", "null"] },
            "sessionDocument": session_document_shape(),
        },
    })
}

/// 🌎️ What `artifact_open` binding a HUB document reports back: which plugin's guest now holds this [Design notes](README.md#source-notes-31).
pub fn session_document_shape() -> serde_json::Value {
    serde_json::json!({
        "type": ["object", "null"],
        "properties": {
            "pluginId": { "type": "string" },
            "appId": { "type": "string" },
            "surfaceId": { "type": ["string", "null"] },
            "packBytes": { "type": "integer" },
            "sprBytes": { "type": "integer" },
            "writePath": { "type": "string" },
            "relayedBatches": { "type": "integer" },
            "sync": {
                "type": "object",
                "description": "What the hub document's own actor last reported: its link, the local mutations the hub has not acknowledged, whether the head is acknowledged, and the last coded fault (e.g. a link that expired).",
                "properties": { "remote": { "type": "string" }, "pendingMutations": { "type": "integer" }, "acknowledged": { "type": "boolean" }, "lastFault": { "type": ["string", "null"] } },
            },
        },
    })
}

pub fn artifact_open_output_schema() -> serde_json::Value {
    wire("artifact.open", "output", artifact_open_output_shape())
}

/// 📐️ `artifact_create`'s DIRECT-tool input (`🗿️artifact`), distinct from
/// [`artifact_create_template_input_shape`] — the catalog-compiled `artifact.create` capability that
/// enumerates every plugin's declared example templates.
pub fn artifact_create_input_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "artifactId": artifact_id_shape(), "kind": { "type": "string", "description": "Declared artifact schema, kind, dialect coordinate or editor app coordinate; use an exact coordinate when a kind has multiple owners.", "examples": ["s.stdio.json@rfc8259/i-json"] }, "initial": {} }, "required": ["artifactId", "kind"], "additionalProperties": false })
}

pub fn artifact_create_input_schema() -> serde_json::Value {
    wire("artifact.create", "input", artifact_create_input_shape())
}

/// 📐️ A successful create returns a session-owned job handle; active request cancellation uses the notification scope.
pub fn artifact_create_output_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "jobHandle": { "type": "string" }, "jobId": { "type": "string" }, "status": { "enum": ["SUCCEEDED", "CANCELLED"] }, "artifactId": { "type": "string" }, "kind": { "type": "string" }, "pluginId": { "type": "string" }, "appId": { "type": "string" }, "sizeBytes": { "type": "integer", "minimum": 0 }, "contentStamp": { "anyOf": [snapshot_content_stamp_shape(), {"type":"null"}] } }, "required": ["jobId", "status", "artifactId", "kind"] })
}

pub fn artifact_create_output_schema() -> serde_json::Value {
    wire("artifact.create", "output", artifact_create_output_shape())
}

pub fn artifact_validate_input_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "artifactId": artifact_id_shape() }, "required": ["artifactId"], "additionalProperties": false })
}

pub fn artifact_validate_input_schema() -> serde_json::Value {
    wire("artifact.validate", "input", artifact_validate_input_shape())
}

/// 🔎️ Owner-codec validation of the complete canonical pair, with untrusted diagnostics.
pub fn artifact_validate_output_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "artifactId": { "type": "string" }, "schema": { "type": "string" },
            "validation": { "const": "canonical-pair" }, "valid": { "type": "boolean" },
            "jobHandle": { "type": "string" },
            "jobId": { "type": "string" },
            "untrusted": untrusted_content_shape_with(serde_json::json!({ "type": "object", "properties": { "diagnostics": { "type": "array", "items": { "type": "string" } } }, "required": ["diagnostics"], "additionalProperties": false })),
        },
        "required": ["artifactId", "schema", "validation", "valid", "untrusted"],
        "additionalProperties": false,
    })
}

pub fn artifact_validate_output_schema() -> serde_json::Value {
    wire("artifact.validate", "output", artifact_validate_output_shape())
}

pub fn artifact_snapshot_input_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "artifactId": artifact_id_shape(), "contentStamp": snapshot_content_stamp_shape() }, "required": ["artifactId"], "additionalProperties": false })
}

pub fn artifact_snapshot_input_schema() -> serde_json::Value {
    wire("artifact.snapshot", "input", artifact_snapshot_input_shape())
}

/// 🧊️ Both halves of the document, because one of them can never move. A `.spk` pack is [Design notes](README.md#source-notes-121).
pub fn artifact_snapshot_output_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": { "artifactId": { "type": "string" }, "packBytes": { "type": "integer" }, "historyBasePackBytes": { "type": "integer" }, "sprBytes": { "type": "integer" }, "contentStamp": { "anyOf": [snapshot_content_stamp_shape(), {"type":"null"}] }, "packUnavailable": pack_unavailable_shape(), "untrusted": untrusted_content_shape_with(untrusted_artifact_body_shape()) },
        "required": ["artifactId", "historyBasePackBytes", "sprBytes", "contentStamp", "untrusted"],
    })
}

/// 🚫️ Why a document's current pack is absent from its body.
fn pack_unavailable_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "code": { "const": "PLUGIN_UNAVAILABLE" }, "message": { "type": "object", "properties": { "en": { "type": "string" }, "de": { "type": "string" } }, "required": ["en", "de"], "additionalProperties": false } }, "required": ["code", "message"], "additionalProperties": false })
}

pub fn artifact_snapshot_output_schema() -> serde_json::Value {
    wire("artifact.snapshot", "output", artifact_snapshot_output_shape())
}

pub fn artifact_export_input_shape() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": { "artifactId": artifact_id_shape(), "format": { "type": "string" } }, "required": ["artifactId"], "additionalProperties": false })
}

pub fn artifact_export_input_schema() -> serde_json::Value {
    wire("artifact.export", "input", artifact_export_input_shape())
}

/// 📐️ The owning app's own media-out bytes for the artifact. They render the document, so they
/// travel only inside `untrusted` (`content.contentBase64`); `contentBytes` is the gateway's count.
pub fn artifact_export_output_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "jobHandle": { "type": "string" },
            "artifactId": { "type": "string" },
            "format": { "type": "string" },
            "mimeType": { "type": ["string", "null"] },
            "pluginId": { "type": "string" },
            "contentBytes": { "type": "integer" },
            "descriptorBytes": { "type": "integer" },
            "availablePorts": { "type": "array", "items": { "type": "string" } },
            "declaredExportFormats": { "type": "array", "items": { "type": "string" } },
            "untrusted": untrusted_content_shape_with(serde_json::json!({ "type": "object", "properties": { "contentBase64": { "type": "string" } }, "required": ["contentBase64"], "additionalProperties": false })),
        },
        "required": ["artifactId", "format", "contentBytes", "untrusted"],
    })
}

pub fn artifact_export_output_schema() -> serde_json::Value {
    wire("artifact.export", "output", artifact_export_output_shape())
}
//#endregion 🔖️ArtifactToolSchemas
//#endregion 🔖️ToolSchemas

#[cfg(test)]
mod snapshot_content_laws {
    use super::*;

    /// 🪆️ The fixture digests were computed independently with Python's `hashlib`.
    #[test]
    fn member_digests_follow_fixture_and_each_change_is_visible() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("snapshot-composition-cases.json")).unwrap();
        let pack: Vec<u8> = serde_json::from_value(fixture["pack"].clone()).unwrap();
        let spr: Vec<u8> = serde_json::from_value(fixture["spr"].clone()).unwrap();
        let artifact_id = fixture["artifactId"].as_str().unwrap();
        let mut seen = std::collections::BTreeSet::new();
        for case in fixture["cases"].as_array().unwrap() {
            let children: Vec<(String, Vec<u8>)> = serde_json::from_value(case["children"].clone()).unwrap();
            let stamp = composition_content_stamp(artifact_id, &pack, &spr, &children, || false).unwrap();
            assert_eq!(stamp.content_sha256, case["digest"].as_str().unwrap(), "{}", case["name"]);
            if children.is_empty() {
                assert_eq!(Some(&stamp), snapshot_content_stamp(artifact_id, &pack, &spr, || false).as_ref());
            }
            assert!(seen.insert(stamp.content_sha256), "{}", case["name"]);
        }
    }

    #[test]
    fn framed_digest_and_cancellation_follow_fixture() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("snapshot-content-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let pack: Vec<u8> = serde_json::from_value(row["pack"].clone()).unwrap();
            let spr: Vec<u8> = serde_json::from_value(row["spr"].clone()).unwrap();
            let stamp = snapshot_content_stamp(row["artifactId"].as_str().unwrap(), &pack, &spr, || false).unwrap();
            assert_eq!(stamp.content_sha256, row["digest"].as_str().unwrap());
            assert!(snapshot_content_stamp("doc", &pack, &spr, || true).is_none());
        }
        let mut checkpoints = 0;
        let pack = vec![1; 2 * 65536];
        assert!(snapshot_content_stamp("doc", &pack, &[], || { checkpoints += 1; checkpoints == 3 }).is_none());
        assert_eq!(checkpoints, 3);
    }
}
