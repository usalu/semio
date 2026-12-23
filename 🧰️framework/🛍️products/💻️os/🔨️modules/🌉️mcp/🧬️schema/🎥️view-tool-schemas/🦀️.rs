//! 🎥️ View tool schemas of the os.mcp registry: the `view_get` and `view_apply` input and output shapes. See [`super`].

use super::*;

/// 🗂️ The facets `view_get` can answer.
pub const VIEW_FACETS: [&str; 6] = ["view", "selection", "config", "windowConfigs", "draft", "verbs"];

/// 📏️ The default and the largest page of the verb facet.
pub const VIEW_VERB_PAGE: (u64, u64) = (50, 200);

fn view_target_properties() -> serde_json::Map<String, serde_json::Value> {
    serde_json::json!({
        "artifactRef": artifact_id_shape(),
        "instanceId": { "type": "string" },
        "locale": { "enum": ["en", "de"] },
        "terminology": { "enum": ["native", "reuse"] },
    })
    .as_object()
    .expect("object literal")
    .clone()
}

fn view_input_shape(extra: serde_json::Value) -> serde_json::Value {
    let mut properties = view_target_properties();
    properties.extend(extra.as_object().expect("object literal").clone());
    serde_json::json!({ "type": "object", "properties": properties, "required": ["artifactRef", "locale"], "additionalProperties": false })
}

pub fn view_verb_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "verbId": { "type": "string" },
            "kind": { "enum": ["action", "command"] },
            "audience": { "enum": ["agent", "input", "chrome"] },
            "title": { "type": "string" },
            "framework": { "type": "boolean" },
            "windowKindId": { "type": ["string", "null"] },
            "modeId": { "type": ["string", "null"] },
            "inputSchema": { "type": "object" },
        },
        "required": ["verbId", "kind", "audience", "title", "framework", "inputSchema"],
        "additionalProperties": false,
    })
}

pub fn view_get_input_shape() -> serde_json::Value {
    view_input_shape(serde_json::json!({
        "facets": { "type": "array", "items": { "enum": VIEW_FACETS }, "uniqueItems": true },
        "cursor": { "type": "string", "pattern": "^[0-9]+$" },
        "limit": { "type": "integer", "minimum": 1, "maximum": VIEW_VERB_PAGE.1 },
        "verbQuery": { "type": "string" },
    }))
}

pub fn view_get_output_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "artifactRef": { "type": "string" },
            "pluginId": { "type": "string" },
            "appId": { "type": "string" },
            "session": { "enum": ["attached", "headless"] },
            "instanceId": { "type": "string" },
            "view": { "type": "object" },
            "activeWindow": { "type": ["object", "null"] },
            "mode": { "type": ["string", "null"] },
            "tool": { "type": ["string", "null"] },
            "utility": { "type": ["string", "null"] },
            "roster": { "type": "object" },
            "verbs": {
                "type": "object",
                "properties": { "items": { "type": "array", "items": view_verb_shape() }, "total": { "type": "integer" }, "nextCursor": { "type": ["string", "null"] } },
                "required": ["items", "total", "nextCursor"],
                "additionalProperties": false,
            },
            "untrusted": untrusted_content_shape_with(serde_json::json!({ "type": "object" })),
        },
        "required": ["artifactRef", "pluginId", "appId", "session"],
        "additionalProperties": false,
    })
}

pub fn view_apply_input_shape() -> serde_json::Value {
    view_input_shape(serde_json::json!({
        "mode": { "type": "string" },
        "tool": { "type": ["string", "null"] },
        "utility": { "type": ["string", "null"] },
        "window": { "type": "string" },
        "verbId": { "type": "string" },
        "input": { "type": "object" },
        "expectedRevision": revision_stamp_shape(),
        "idempotencyKey": { "type": "string", "minLength": 1, "maxLength": 128, "description": "Repeat it only to retry this exact call. — Nur wiederholen, um genau diesen Aufruf erneut zu versuchen." },
        "approvalHandle": { "type": "string" },
    }))
}

pub fn view_apply_output_shape() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "artifactRef": { "type": "string" },
            "pluginId": { "type": "string" },
            "appId": { "type": "string" },
            "session": { "enum": ["attached", "headless"] },
            "instanceId": { "type": "string" },
            "view": { "type": "object" },
            "changed": { "type": "array", "items": { "enum": ["mode", "tool", "utility", "window"] } },
            "audience": { "enum": ["agent", "input", "chrome", null] },
            "invocation": { "type": ["object", "null"] },
        },
        "required": ["artifactRef", "session", "view", "changed", "audience", "invocation"],
        "additionalProperties": false,
    })
}

pub fn view_get_input_schema() -> serde_json::Value {
    wire("view.get", "input", view_get_input_shape())
}

pub fn view_get_output_schema() -> serde_json::Value {
    wire("view.get", "output", view_get_output_shape())
}

pub fn view_apply_input_schema() -> serde_json::Value {
    wire("view.apply", "input", view_apply_input_shape())
}

pub fn view_apply_output_schema() -> serde_json::Value {
    wire("view.apply", "output", view_apply_output_shape())
}
