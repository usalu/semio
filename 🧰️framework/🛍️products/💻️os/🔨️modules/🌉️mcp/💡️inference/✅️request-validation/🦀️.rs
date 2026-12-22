//! ✅️ Request validation of inference runs: the run payload bytes and result value, the request validation, the contract fields and the artifact document resolution. See [`super`].

use super::*;

//#region 💡️InferenceJobTools
/// 📦️ The canonical request body one `inference_run` call carries into the guest. The gateway never
/// interprets it: whatever JSON the caller supplies is encoded as UTF-8 JSON and handed to the
/// plugin's own inference schema verbatim, because only that plugin's guest understands its own
/// canonical payload (the same host-opaque rule `🏠️workspace`'s module doc states for documents).
pub(super) fn inference_run_payload_bytes(arguments: &serde_json::Value) -> Vec<u8> {
    match arguments.get("payload") {
        None | Some(serde_json::Value::Null) => b"{}".to_vec(),
        Some(value) => serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec()),
    }
}

/// 📜️ The published contract check, BEFORE a single guest is touched. Three named refusals, each [Design notes](README.md#source-notes-23).
pub(crate) fn validate_inference_request(item: &DeclaredInference, payload: Option<&serde_json::Value>, artifact_id: Option<&str>) -> Result<(), GatewayError> {
    let Some(contract) = item.payload.as_ref() else {
        if payload.is_none() {
            return Err(inference_field_invalid(
                "payload",
                format!("`{}/{}` publishes no payload contract, so this gateway cannot build its request body — send `payload` yourself, or have `{}` declare one on its inference metadata and be re-described", item.artifact_kind, item.inference_schema, item.route_plugin_id()),
            ));
        }
        return Ok(());
    };
    let binding = contract.artifact_binding.as_ref();
    if binding.is_some_and(|binding| binding.encoding == semio_framework::INFERENCE_ARTIFACT_PACK_BYTES) {
        if payload.is_some_and(|value| value.as_object().is_none_or(|object| !object.is_empty())) {
            return Err(inference_field_invalid("payload", format!("`{}` takes no payload: the gateway binds the artifact's pack as the whole body (contract `{}`)", item.inference_schema, contract.payload_schema_id)));
        }
        if artifact_id.is_none() {
            return Err(inference_field_invalid("artifactId", format!("`{}` runs ON an artifact: name it with `artifactId` (contract `{}`)", item.inference_schema, contract.payload_schema_id)));
        }
        return Ok(());
    }
    if let Some(body) = payload.filter(|value| value.as_object().is_none_or(|object| !object.is_empty())) {
        let Some(object) = body.as_object() else {
            return Err(inference_field_invalid("payload", format!("`{}` takes a JSON object body, per `{}`", item.inference_schema, contract.payload_schema_id)));
        };
        for field in contract_required_fields(&contract.input_schema) {
            if object.contains_key(&field) {
                continue;
            }
            if binding.is_some_and(|binding| binding.field == field) && artifact_id.is_some() {
                continue;
            }
            return Err(inference_field_invalid(&field, format!("`{}` requires `payload.{}` (contract `{}`)", item.inference_schema, field, contract.payload_schema_id)));
        }
        return Ok(());
    }
    if let Some(binding) = binding.filter(|binding| binding.required && artifact_id.is_none()) {
        return Err(inference_field_invalid(
            "artifactId",
            format!("`{}` runs ON an artifact: name it with `artifactId` and this gateway binds its document into `payload.{}` for you (contract `{}`)", item.inference_schema, binding.field, contract.payload_schema_id),
        ));
    }
    let bound = binding.filter(|_| artifact_id.is_some()).map(|binding| binding.field.as_str());
    if let Some(field) = contract_required_fields(&contract.input_schema).into_iter().find(|field| Some(field.as_str()) != bound) {
        return Err(inference_field_invalid(&field, format!("`{}` requires `payload.{}` (contract `{}`)", item.inference_schema, field, contract.payload_schema_id)));
    }
    Ok(())
}

/// 🔍️ The same check for a read, which names only the artifact: a missing caller input is remedied by `inference_run`
/// with a `payload` of the published input schema.
pub(crate) fn validate_inference_read(item: &DeclaredInference, artifact_id: &str) -> Result<(), GatewayError> {
    validate_inference_request(item, None, Some(artifact_id)).map_err(|error| {
        let field = inference_error_field(&error);
        let input_schema = item.payload.as_ref().and_then(|contract| serde_json::from_str::<serde_json::Value>(&contract.input_schema).ok());
        let remedy = serde_json::json!({
            "en": format!("A read carries no input. Call `inference_run` with `artifactId`, `inferenceSchema` and a `payload` that satisfies the input schema, including `{field}`."),
            "de": format!("Ein Lesezugriff trägt keine Eingabe. `inference_run` mit `artifactId`, `inferenceSchema` und einer `payload` nach dem Eingabeschema aufrufen, einschließlich `{field}`."),
        });
        GatewayError::new(error.code, format!("{} — call `inference_run` with `payload.{field}`", error.message)).with_details(serde_json::json!({ "field": field, "tool": "inference_run", "inputSchema": input_schema, "remedy": remedy }))
    })
}

/// ✍️ Whether a run of this contract takes values from its caller: any required or optional body field the gateway does not bind itself.
pub(super) fn contract_takes_caller_input(contract: &semio_framework::InferencePayloadContract) -> bool {
    let binding = contract.artifact_binding.as_ref();
    if binding.is_some_and(|binding| binding.encoding == semio_framework::INFERENCE_ARTIFACT_PACK_BYTES) {
        return false;
    }
    let declared = serde_json::from_str::<serde_json::Value>(&contract.input_schema).ok().and_then(|schema| schema.get("properties").and_then(serde_json::Value::as_object).map(|properties| properties.keys().cloned().collect::<Vec<_>>())).unwrap_or_default();
    declared.into_iter().chain(contract_required_fields(&contract.input_schema)).any(|field| binding.is_none_or(|binding| binding.field != field))
}

/// 🧾️ The top-level `required` names of a JSON Schema document carried as TEXT. A schema this
/// gateway cannot parse declares nothing here rather than refusing every call — the plugin's own
/// guest is still the authority on its body.
fn contract_required_fields(input_schema: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(input_schema)
        .ok()
        .and_then(|schema| schema.get("required").and_then(serde_json::Value::as_array).cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| value.as_str().map(str::to_string))
        .collect()
}

/// 🏷️ The field a refusal already named, so folding the job identity onto its details never loses
/// it. `details` is a plain value here, not a map the two writers share, so the name is read back
/// rather than threaded through every construction site.
pub(super) fn inference_error_field(error: &GatewayError) -> String {
    error.details.get("field").and_then(serde_json::Value::as_str).unwrap_or("artifactId").to_string()
}

/// 🚧️ `INPUT_INVALID` that NAMES the field — the difference between a client that can retry and one
/// that can only guess. `details.field` is machine-readable on purpose.
pub(super) fn inference_field_invalid(field: &str, message: impl Into<String>) -> GatewayError {
    GatewayError::new(GatewayErrorCode::InputInvalid, message).with_details(serde_json::json!({ "field": field }))
}

/// 🔗️ The named artifact's canonical pair, for an inference whose contract binds one. `None` when [Design notes](README.md#source-notes-103).
pub(super) fn resolve_inference_artifact_document(workspace: &Arc<HeadlessWorkspace>, item: &DeclaredInference, artifact_id: Option<&str>, job_id: &str, cancel: &semio_framework_async::CancelToken) -> Result<Option<ArtifactDocumentBinding>, GatewayError> {
    let Some(artifact_id) = artifact_id else { return Ok(None) };
    if item.payload.as_ref().and_then(|contract| contract.artifact_binding.as_ref()).is_none() {
        return Ok(None);
    }
    let job_id = job_id.to_string();
    let scope = ActivationScope::new(cancel.clone(), move |phase, fraction| {
        job_registry().report_progress(&job_id, INFERENCE_BINDING_PROGRESS_START + INFERENCE_BINDING_PROGRESS_SPAN * phase.at(fraction), Some(format!("binding: {}", phase.id())));
    });
    match workspace.bind_artifact_composition_cancellably(artifact_id, scope)? {
        Some(document) => Ok(Some(document)),
        None => Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no readable document for artifact `{artifact_id}` — open or create it before running an inference on it"))),
    }
}
//#endregion 💡️InferenceJobTools
