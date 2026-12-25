//! 🗿️ Artifact tools read, create, validate, snapshot and export workspace documents.
//! Canonical pair reads and the owned probe codec do not require a plugin capability.
//! Validation uses the document owner codec; exports use the owning app media-out port.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use semio_os_mcp_capabilities::capability_declarations::artifact_capabilities;
use semio_os_mcp_catalog::capability_tools::tool_from_capability;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{Attachment, HandleKind, HandleTable, SessionHandle};
use semio_os_mcp_port::channel_port::ActivationScope;
use semio_os_mcp_port::policy::{AgentPrincipal, authorize_capability_scopes};
use semio_os_mcp_probe_document::probe_document::PROBE_SCHEMA;
use semio_os_mcp_schema::schema::{SnapshotContentStamp, UntrustedSource, untrusted_content};
use semio_os_mcp_wire::job_registry::{job_registry, JobRegistry};
use semio_os_mcp_wire::notify::{active_request_cancel_requested, publish_call_progress};
use semio_os_mcp_wire::protocol::{CallToolResult, ContentBlock, GatewayBackend, InMemoryToolRegistry};
use semio_os_mcp_workspace::headless_workspace_state::{HeadlessWorkspace, WorkspaceOrigin};

//#region 🔖️Tiering

/// 🥉️ Tier 1: no workspace bound at all — retryable, names exactly what binding closes the gap.
fn require_workspace(workspace: &Option<Arc<HeadlessWorkspace>>) -> Result<&Arc<HeadlessWorkspace>, GatewayError> {
    workspace.as_ref().ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "no workspace is bound to this session — start the gateway with --folder <dir> or --hub <url> --space <id> to use artifact tools").retryable())
}

/// 🥈️ `artifact_export` resolves a plugin before selecting installed export metadata.
fn require_resolvable_export_plugin(workspace: &HeadlessWorkspace, artifact_id: &str) -> Result<String, GatewayError> {
    if let Some(binding) = workspace.plugin_artifact_binding(artifact_id) {
        return Ok(binding.plugin_id);
    }
    if matches!(workspace.origin(), WorkspaceOrigin::Folder { .. }) {
        if let Some((pack,spr)) = workspace.read_open_artifact_bytes(artifact_id)? {
            if workspace.bind_folder_session_document(artifact_id,&pack,&spr)? {
                let binding = workspace.plugin_artifact_binding(artifact_id)
                    .ok_or_else(|| GatewayError::new(GatewayErrorCode::PreconditionFailed,"artifact owner changed during export admission").retryable())?;
                return Ok(binding.plugin_id);
            }
        }
    }
    let plugin_ids = workspace.catalog_plugin_ids();
    match plugin_ids.len() {
        0 => Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, "no plugin-owned capability is registered in this workspace's catalog — nothing to export against").retryable()),
        1 => Ok(plugin_ids.into_iter().next().expect("exactly one plugin id checked above")),
        count => Err(GatewayError::new(
            GatewayErrorCode::PreconditionFailed,
            format!("artifact `{artifact_id}` is not bound to any of this workspace's {count} registered plugins, so it has no export format — create or open it through a plugin-owned artifact kind first"),
        )
        .with_details(serde_json::json!({ "artifactId": artifact_id, "pluginCount": count }))),
    }
}

fn require_field<'a>(arguments: &'a serde_json::Value, field: &str) -> Result<&'a str, GatewayError> {
    arguments.get(field).and_then(serde_json::Value::as_str).filter(|value| !value.is_empty()).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, format!("{field} is required")))
}

//#endregion 🔖️Tiering

//#region 🔖️ArtifactMetadata

/// 🔎️ Best-effort real schema id for `artifact_id` — `None` when this workspace cannot answer (a
/// cold, disk-only artifact never opened this session, or the real wire protocol has no
/// schema-describe command for it yet). Built ONLY from the public `read_resource` API
/// (`semio://artifact/{id}/schema`) — never a second decoder for `🏠️workspace`'s own resource body.
fn resolve_artifact_schema_id(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str) -> Option<String> {
    artifact_schema_resource_field(workspace, artifact_id, "schema")
}

/// 🪢 The owning app's declared artifact kind — the id space `capabilities_search`'s
/// `artifactKind` filter and every capability row's own `artifactKind` are spelled in, which is NOT
/// the pack schema [`resolve_artifact_schema_id`] answers. They are two vocabularies of
/// one document; a workspace that knows only one of them answers `None` for the other rather than
/// passing the wrong one off as it.
fn resolve_artifact_kind_id(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str) -> Option<String> {
    artifact_schema_resource_field(workspace, artifact_id, "artifactKind")
}

fn artifact_schema_resource_field(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str, field: &str) -> Option<String> {
    let contents = workspace.read_resource(&format!("semio://artifact/{artifact_id}/schema")).ok()?;
    let text = contents.first()?.text.as_ref()?;
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value.get(field)?.as_str().map(str::to_string)
}

fn readback_content_stamp(workspace: &HeadlessWorkspace, artifact_id: &str) -> Option<SnapshotContentStamp> {
    workspace.content_stamp(artifact_id, None, &ActivationScope::detached()).ok().flatten()
}

//#endregion 🔖️ArtifactMetadata

#[derive(Clone)]
struct ArtifactJobOwner {
    handles: Arc<HandleTable>,
    session: SessionHandle,
}

/// 🎫️ Publishes a session-owned handle only when this registry job settles successfully.
fn finish_artifact_job(jobs: &JobRegistry, owner: &ArtifactJobOwner, job_id: &str, artifact_id: &str, mut result: serde_json::Value) -> serde_json::Value {
    let Some(fields) = result.as_object_mut() else { jobs.succeed(job_id, result.clone()); return result };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
    let handle = owner.handles.mint(HandleKind::Job, owner.session.clone(), Attachment::Artifact { artifact_id: artifact_id.to_string() }, serde_json::json!({ "version": 1, "kind": "artifact", "jobId": job_id, "artifactId": artifact_id }), now);
    fields.insert("jobHandle".to_string(), serde_json::json!(handle.clone()));
    if !jobs.succeed(job_id, result.clone()) {
        owner.handles.revoke(&handle);
        result.as_object_mut().expect("artifact result stays an object").remove("jobHandle");
    }
    result
}

//#region 🔖️Handlers

/// ⏱️ The wall one `artifact_export` call may take end to end: the MCP client's 240 s per-call budget less the margin its typed budget fault needs to travel back.
const EXPORT_CALL_WALL: std::time::Duration = std::time::Duration::from_secs(225);

/// 🌎️ Projects the binding `artifact_open` just minted for a HUB document — see
/// `crate::schema::session_document_shape` for why `writePath` is a fact the agent is owed before it
/// spends a mutation rather than a detail it discovers when one goes nowhere.
fn session_document_report(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str) -> Option<serde_json::Value> {
    let binding = workspace.plugin_artifact_binding(artifact_id)?;
    #[cfg(not(target_arch = "wasm32"))]
    let write_path = match (&binding.backbone, &binding.backbone_blocked_by) {
        (Some(_), _) => "open".to_string(),
        (None, Some(reason)) => reason.clone(),
        (None, None) if matches!(workspace.origin(), WorkspaceOrigin::Folder { .. }) => "folder-event-log".to_string(),
        (None, None) => "this document has no open document actor".to_string(),
    };
    #[cfg(target_arch = "wasm32")]
    let write_path = binding.backbone_blocked_by.clone().unwrap_or_else(|| "this target opens no document actor".to_string());
    Some(serde_json::json!({
        "pluginId": binding.plugin_id,
        "appId": binding.app_id,
        "surfaceId": binding.surface_id,
        "packBytes": binding.document.as_ref().map_or(0, |pair| pair.pack.len()),
        "sprBytes": binding.document.as_ref().map_or(0, |pair| pair.spr.len()),
        "writePath": write_path,
        "relayedBatches": binding.relayed.load(std::sync::atomic::Ordering::Relaxed),
        "sync": binding.relay.report(),
    }))
}

/// 🌎️ Opening a HUB document is what binds it to the plugin, app and surface the hub's own [Design notes](README.md#source-notes-140).
fn artifact_open_handler(workspace: &Option<Arc<HeadlessWorkspace>>, _owner: &ArtifactJobOwner, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    match workspace.authenticated_probe_document_is_known(&artifact_id) {
        Ok(true) => {
            if let Err(error) = ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact(&artifact_id, semio_framework_value::DslValue::Null)) {
                return CallToolResult::tool_error(&error);
            }
        }
        Ok(false) => {}
        Err(error) => return CallToolResult::tool_error(&error),
    }
    match workspace.read_open_artifact_bytes(&artifact_id) {
        Err(error) => CallToolResult::tool_error(&error),
        Ok(None) => CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}"))),
        Ok(Some((pack, spr))) => {
            let bound = match workspace.bind_hub_session_document(&artifact_id, &pack, &spr) {
                Ok(bound) => bound,
                Err(error) => return CallToolResult::tool_error(&error),
            };
            if bound {
                workspace.await_hub_session_document_live(&artifact_id);
            }
            let folder_bound = match workspace.bind_folder_session_document(&artifact_id, &pack, &spr) { Ok(bound) => bound, Err(error) => return CallToolResult::tool_error(&error) };
            let content_stamp = match workspace.content_stamp(&artifact_id, None, &ActivationScope::detached()) {
                Ok(content_stamp) => content_stamp,
                Err(error) => return CallToolResult::tool_error(&error),
            };
            let structured = serde_json::json!({
                "artifactId": artifact_id,
                "kind": resolve_artifact_schema_id(workspace, &artifact_id),
                "artifactKind": resolve_artifact_kind_id(workspace, &artifact_id).or_else(|| resolve_artifact_schema_id(workspace, &artifact_id).filter(|schema| schema == PROBE_SCHEMA)),
                "contentStamp": content_stamp,
                "sizeBytes": pack.len() + spr.len(),
                "sessionDocument": (bound || folder_bound).then(|| session_document_report(workspace, &artifact_id)).flatten(),
            });
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("opened {artifact_id}") }], Some(structured))
        }
    }
}

fn artifact_create_handler(workspace: &Option<Arc<HeadlessWorkspace>>, owner: &ArtifactJobOwner, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let kind = match require_field(&arguments, "kind") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    match workspace.workspace_artifact_ids() {
        Err(error) => return CallToolResult::tool_error(&error),
        Ok(existing) if existing.iter().any(|id| id == &artifact_id) => {
            return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("artifact `{artifact_id}` already exists")));
        }
        Ok(_) => {}
    }
    let initial = arguments.get("initial").cloned();
    if kind != PROBE_SCHEMA {
        let installed = match workspace.installed_artifact_kinds() {
            Ok(kinds) => kinds,
            Err(error) => return CallToolResult::tool_error(&error),
        };
        let declared = match HeadlessWorkspace::declared_artifact_owner(&kind, &installed) { Ok(value) => value, Err(error) => return CallToolResult::tool_error(&error) };
        let Some(declared) = declared.as_ref() else {
            let known: Vec<&str> = std::iter::once(PROBE_SCHEMA).chain(installed.iter().map(|row| row.schema.as_str())).collect();
            return CallToolResult::tool_error(
                &GatewayError::new(GatewayErrorCode::InputInvalid, format!("no installed plugin declares artifact kind `{kind}`"))
                    .with_details(serde_json::json!({ "requestedKind": kind, "installedKinds": known })),
            );
        };
        let jobs = job_registry();
        let job_id = jobs.begin("artifact.create");
        let cancel = semio_framework_async::CancelToken::root_now();
        let hook = cancel.clone();
        jobs.bind_cancel(&job_id, move || hook.cancel_now());
        let base = serde_json::json!({ "jobId": job_id, "artifactId": artifact_id, "kind": kind, "pluginId": declared.plugin_id, "appId": declared.app_id });
        let reporter = job_id.clone();
        let call = cancel.clone();
        let scope = ActivationScope::new(cancel, move |phase, fraction| {
            let (progress, message) = (ARTIFACT_CREATE_ACTIVATION_START + ARTIFACT_CREATE_ACTIVATION_SPAN * phase.at(fraction), format!("creating: {}", phase.id()));
            // the job handle of a deferred call carries the progress and the cancel the caller sees
            publish_call_progress(progress, &message);
            if active_request_cancel_requested() {
                call.cancel_now();
            }
            job_registry().report_progress(&reporter, progress, Some(message));
        });
        return match workspace.create_plugin_artifact_cancellably(&artifact_id, declared, initial, scope) {
            Err(_) if jobs.is_cancel_requested(&job_id) || active_request_cancel_requested() => {
                jobs.mark_cancelled(&job_id);
                CallToolResult::ok(vec![ContentBlock::Text { text: format!("artifact_create job {job_id} was cancelled") }], Some(merge_fields(base, serde_json::json!({ "status": "CANCELLED" }))))
            }
            Ok((pack_bytes, spr_bytes)) => {
                let structured = finish_artifact_job(jobs, owner, &job_id, &artifact_id, merge_fields(base, serde_json::json!({ "status": "SUCCEEDED", "sizeBytes": pack_bytes + spr_bytes, "contentStamp": readback_content_stamp(workspace, &artifact_id) })));
                CallToolResult::ok(vec![ContentBlock::Text { text: format!("created {artifact_id} as {kind}") }], Some(structured))
            }
            Err(error) => {
                let error = error.with_context(base);
                jobs.fail(&job_id, error.clone());
                CallToolResult::tool_error(&error)
            }
        };
    }
    let initial = initial.unwrap_or_else(|| serde_json::json!({}));
    let jobs = job_registry();
    let job_id = jobs.begin("artifact.create");
    match ::semio_framework_async::poll::resolve_ready(workspace.create_probe_artifact(&artifact_id, initial.into())) {
        Ok(_) => {
            let structured = finish_artifact_job(jobs, owner, &job_id, &artifact_id, serde_json::json!({ "jobId": job_id, "status": "SUCCEEDED", "artifactId": artifact_id, "kind": kind, "contentStamp": readback_content_stamp(workspace, &artifact_id) }));
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("created {artifact_id}") }], Some(structured))
        }
        Err(error) => {
            jobs.fail(&job_id, error.clone());
            CallToolResult::tool_error(&error)
        }
    }
}

/// 📈️ The span of `artifact_create`'s job progress the plugin session's activation reports into;
/// reading the guest's genesis document is its last phase, persisting follows.
const ARTIFACT_CREATE_ACTIVATION_START: f64 = 0.05;

const ARTIFACT_CREATE_ACTIVATION_SPAN: f64 = 0.9;

/// 🧩️ Folds the terminal fields onto the invariant ones, so the tool reply and the job registry's
/// retained result are the same value.
fn merge_fields(mut base: serde_json::Value, extra: serde_json::Value) -> serde_json::Value {
    if let (Some(base_map), Some(extra_map)) = (base.as_object_mut(), extra.as_object()) {
        for (key, value) in extra_map {
            base_map.insert(key.clone(), value.clone());
        }
    }
    base
}

fn artifact_validate_handler(workspace: &Option<Arc<HeadlessWorkspace>>, owner: &ArtifactJobOwner, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let jobs = job_registry();
    let job_id = jobs.begin("artifact.validate");
    let cancel = semio_framework_async::CancelToken::root_now();
    let hook = cancel.clone();
    jobs.bind_cancel(&job_id, move || hook.cancel_now());
    let reporter = job_id.clone();
    let scope = ActivationScope::new(cancel, move |phase, fraction| {
        job_registry().report_progress(&reporter, phase.at(fraction), Some(format!("validating: {}", phase.id())));
    });
    match workspace.validate_artifact_cancellably(&artifact_id, scope) {
        Ok(mut structured) => {
            structured["jobId"] = serde_json::json!(job_id);
            let structured = finish_artifact_job(jobs, owner, &job_id, &artifact_id, structured);
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("canonical pair validation of {artifact_id}: {}", structured["valid"]) }], Some(structured))
        }
        Err(error) => {
            if jobs.is_cancel_requested(&job_id) { jobs.mark_cancelled(&job_id); } else { jobs.fail(&job_id, error.clone()); }
            CallToolResult::tool_error(&error)
        }
    }
}

/// 📑️ Replaces each oversized string of an artifact body's untrusted content by a paged-result summary this session can read.
pub fn page_artifact_body(session: &SessionHandle, body: &mut serde_json::Value) {
    if let Some(content) = body.pointer_mut("/untrusted/content") {
        semio_os_mcp_wire::paged_result::paged_results().page_members(&session.0, content);
    }
}

fn artifact_snapshot_handler(workspace: &Option<Arc<HeadlessWorkspace>>, owner: &ArtifactJobOwner, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    if arguments.get("revision").is_some() {
        return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::InputInvalid, "artifact_snapshot accepts contentStamp, not an action revision"));
    }
    let requested = match arguments.get("contentStamp") {
        None => None,
        Some(value) => match serde_json::from_value::<SnapshotContentStamp>(value.clone()) {
            Ok(stamp) if stamp.kind == "snapshot-content/v1" && stamp.artifact_id == artifact_id && stamp.content_sha256.len() == 64 && stamp.content_sha256.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) => Some(stamp),
            _ => return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::InputInvalid, "contentStamp must name this artifact and a valid snapshot-content/v1 digest")),
        },
    };
    match workspace.read_resource(&format!("semio://artifact/{artifact_id}")) {
        Ok(contents) => {
            let Some(mut structured) = contents.first().and_then(|content| content.text.as_deref()).and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok()) else {
                return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, "artifact snapshot has no readable body"));
            };
            let current = structured.get("contentStamp").and_then(|value| serde_json::from_value::<SnapshotContentStamp>(value.clone()).ok());
            if requested.as_ref().is_some_and(|stamp| current.as_ref() != Some(stamp)) {
                return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::PreconditionFailed, "only the current snapshot content is retrievable").with_details(serde_json::json!({"requested":requested,"current":current})));
            }
            page_artifact_body(&owner.session, &mut structured);
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("snapshot of {artifact_id}") }], Some(structured))
        }
        Err(error) => CallToolResult::tool_error(&error),
    }
}

fn artifact_export_handler(workspace: &Option<Arc<HeadlessWorkspace>>, owner: &ArtifactJobOwner, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let requested_format = arguments.get("format").and_then(serde_json::Value::as_str).map(str::to_string);
    let installed = requested_format.as_ref().and_then(|_| workspace.installed_artifact_kinds().ok());
    if let (Some(format), Some(kinds)) = (requested_format.as_deref(), installed.as_ref()) {
        let known_ports = kinds.iter().flat_map(|row| row.media_out_ports.iter().map(String::as_str));
        if let Some(error) = unknown_export_format(format, known_ports) {
            return CallToolResult::tool_error(&error);
        }
    }
    let plugin_id = match require_resolvable_export_plugin(workspace, &artifact_id) {
        Ok(plugin_id) => plugin_id,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    match workspace.read_artifact_bytes(&artifact_id) {
        Err(error) => return CallToolResult::tool_error(&error),
        Ok(None) => return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}"))),
        Ok(Some(_)) => {}
    }
    let kinds = match installed.map_or_else(|| workspace.installed_artifact_kinds(), Ok) {
        Ok(kinds) => kinds,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let binding = workspace.plugin_artifact_binding(&artifact_id);
    let artifact_binding = binding.as_ref().map(|binding| (binding.schema.as_str(), binding.plugin_id.as_str(), binding.app_id.as_str()));
    let metadata = kinds.iter().map(|row| (row.schema.as_str(), row.plugin_id.as_str(), row.app_id.as_str(), row.media_out_ports.as_slice(), row.export_formats.as_slice()));
    let (ports, declared_formats) = select_export_metadata(metadata, &plugin_id, artifact_binding);
    let port = match &requested_format {
        Some(format) => match ports.iter().find(|port| *port == format) {
            Some(port) => port.clone(),
            None => {
                return CallToolResult::tool_error(
                    &GatewayError::new(GatewayErrorCode::InputInvalid, format!("plugin `{plugin_id}` exposes no output port `{format}` for `{artifact_id}`"))
                        .with_details(serde_json::json!({ "pluginId": plugin_id, "availablePorts": ports, "declaredExportFormats": declared_formats, "requestedFormat": format })),
                )
            }
        },
        None => match ports.first() {
            Some(port) => port.clone(),
            None => {
                return CallToolResult::tool_error(
                    &GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("plugin `{plugin_id}` declares no media output port to export `{artifact_id}` through"))
                        .with_details(serde_json::json!({ "pluginId": plugin_id, "declaredExportFormats": declared_formats }))
                        .retryable(),
                )
            }
        },
    };
    let jobs = job_registry();
    let job_id = jobs.begin("artifact.export");
    let cancel = semio_framework_async::CancelToken::root_now();
    let hook = cancel.clone();
    jobs.bind_cancel(&job_id, move || hook.cancel_now());
    let reporter = job_id.clone();
    let previous_progress = std::sync::Mutex::new(None);
    let scope = ActivationScope::new(cancel, move |phase, fraction| {
        let mut previous = previous_progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if previous.replace((phase, fraction)) == Some((phase, fraction)) { return; }
        job_registry().report_progress(&reporter, phase.at(fraction), Some(format!("exporting: {}", phase.id())));
    }).with_deadline(semio_framework_async::awake_instant() + EXPORT_CALL_WALL);
    let worker_job = job_id.clone();
    let worker_succeeded = Arc::new(AtomicBool::new(false));
    let settled = Arc::clone(&worker_succeeded);
    let exported = workspace.export_artifact_media_cancellably(&plugin_id, &artifact_id, &port, scope, move |outcome| {
        let jobs = job_registry();
        match outcome {
            Err(error) if error.code == GatewayErrorCode::Cancelled => { jobs.mark_cancelled(&worker_job); }
            Err(error) => { jobs.fail(&worker_job, error); }
            Ok(()) => {
                settled.store(true, Ordering::Release);
                if jobs.is_cancel_requested(&worker_job) { jobs.mark_cancelled(&worker_job); }
            }
        }
    }).and_then(|(descriptor, data, answered_port)| {
        if jobs.is_cancel_requested(&job_id) {
            jobs.mark_cancelled(&job_id);
            return Err(GatewayError::new(GatewayErrorCode::Cancelled, "the caller cancelled the artifact export"));
        }
        let provenance = workspace.untrusted_artifact_provenance(&artifact_id, UntrustedSource::ArtifactExport, &[&data])?;
        let text = format!("exported {artifact_id} through `{answered_port}` ({} byte(s))", data.len());
        let structured = serde_json::json!({
            "artifactId": artifact_id,
            "format": answered_port,
            "mimeType": serde_json::Value::Null,
            "pluginId": plugin_id,
            "contentBytes": data.len(),
            "descriptorBytes": descriptor.len(),
            "availablePorts": ports,
            "declaredExportFormats": declared_formats,
            "untrusted": untrusted_content(&provenance, serde_json::json!({ "contentBase64": base64_encode(&data) })),
        });
        Ok((text, structured))
    });
    match exported {
        Ok((text, structured)) => {
            let structured = finish_artifact_job(jobs, owner, &job_id, &artifact_id, structured);
            CallToolResult::ok(vec![ContentBlock::Text { text }], Some(structured))
        }
        Err(error) => {
            if error.code != GatewayErrorCode::Cancelled {
                jobs.fail(&job_id, error.clone());
            } else if worker_succeeded.load(Ordering::Acquire) {
                jobs.mark_cancelled(&job_id);
            }
            CallToolResult::tool_error(&error)
        }
    }
}

/// 🧾️ `format` names no output port any installed artifact kind declares: rejected before any plugin is
/// resolved, with the closed set of known ports so the next call can be right.
fn unknown_export_format<'a>(format: &str, known_ports: impl Iterator<Item = &'a str>) -> Option<GatewayError> {
    let known: std::collections::BTreeSet<_> = known_ports.collect();
    (!known.contains(format)).then(|| {
        GatewayError::new(GatewayErrorCode::InputInvalid, format!("`{format}` is not an export format any installed artifact kind declares"))
            .with_details(serde_json::json!({ "requestedFormat": format, "knownFormats": known }))
    })
}

/// 📤️ Resolves export metadata from the installed descriptor for the bound owner.
fn select_export_metadata<'a>(rows: impl Iterator<Item = (&'a str, &'a str, &'a str, &'a [String], &'a [String])>, plugin_id: &str, owner: Option<(&str, &str, &str)>) -> (Vec<String>, Vec<String>) {
    let mut ports = Vec::new();
    let mut formats = std::collections::BTreeSet::new();
    for (schema, plugin, app, row_ports, row_formats) in rows {
        if plugin != plugin_id || owner.is_some_and(|owner| owner != (schema, plugin, app)) { continue; }
        ports.extend(row_ports);
        formats.extend(row_formats.iter().cloned());
    }
    let mut seen = std::collections::BTreeSet::new();
    ports.retain(|port| seen.insert(*port));
    (ports.into_iter().cloned().collect(), formats.into_iter().collect())
}

/// 🔢️ Standard base64 of the exported bytes — the `contentBase64` field `artifact.export`'s own
/// output schema declares.
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let triple = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let packed = (u32::from(triple[0]) << 16) | (u32::from(triple[1]) << 8) | u32::from(triple[2]);
        out.push(ALPHABET[(packed >> 18) as usize & 63] as char);
        out.push(ALPHABET[(packed >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ALPHABET[(packed >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[packed as usize & 63] as char } else { '=' });
    }
    out
}

//#endregion 🔖️Handlers

//#region 🔖️Registration

/// 🗿️ Registers the five real artifact tools against `registry` — every tool is present regardless
/// of `workspace`; only a call's RESULT depends on the 3-tier contract (this file's own module doc).
pub fn register_artifact_tools(registry: &mut InMemoryToolRegistry, workspace: Option<Arc<HeadlessWorkspace>>, principal: AgentPrincipal, handles: Arc<HandleTable>, session: SessionHandle) {
    let owner = ArtifactJobOwner { handles, session };
    let capabilities = artifact_capabilities();
    let capability = |id: &str| capabilities.iter().find(|capability| capability.id.as_str() == id).cloned().expect("artifact_capabilities defines this id");
    let handlers: [(&str, &str, fn(&Option<Arc<HeadlessWorkspace>>, &ArtifactJobOwner, serde_json::Value) -> CallToolResult); 5] = [
        ("artifact.open", "artifact_open", artifact_open_handler),
        ("artifact.create", "artifact_create", artifact_create_handler),
        ("artifact.validate", "artifact_validate", artifact_validate_handler),
        ("artifact.snapshot", "artifact_snapshot", artifact_snapshot_handler),
        ("artifact.export", "artifact_export", artifact_export_handler),
    ];
    for (id, tool_name, handler) in handlers {
        let definition = capability(id);
        let tool = tool_from_capability(&definition, tool_name);
        let (workspace, principal, owner) = (workspace.clone(), principal.clone(), owner.clone());
        registry
            .register_admitted(tool, move || authorize_capability_scopes(&principal, &definition), move |arguments| handler(&workspace, &owner, arguments))
            .expect("artifact tool names are valid");
    }
}

//#endregion 🔖️Registration

//#region 🔖️Schemas
//#endregion 🔖️Schemas

//#region 🧪️Tests

#[cfg(test)]
mod tests {
    use super::select_export_metadata;

    #[test]
    fn an_oversized_pack_is_paged_inside_its_untrusted_envelope() {
        use semio_os_mcp_foundation::handles::SessionHandle;
        use semio_os_mcp_wire::paged_result::{paged_results, RESULT_INLINE_BYTES, RESULT_RESOURCE_PREFIX};
        let pack = "QUJD".repeat(RESULT_INLINE_BYTES / 2);
        let mut body = serde_json::json!({ "artifactId": "doc", "untrusted": { "provenance": { "source": "artifact-body" }, "content": { "packBase64": pack, "sprBase64": "QQ==" } } });
        let session = SessionHandle::new("reader");
        super::page_artifact_body(&session, &mut body);
        let summary = &body["untrusted"]["content"]["packBase64"];
        assert_eq!(body["untrusted"]["content"]["sprBase64"], "QQ==");
        assert_eq!(body["untrusted"]["provenance"]["source"], "artifact-body");
        let sha256 = summary["sha256"].as_str().unwrap();
        let pages: String = (0..summary["pageCount"].as_u64().unwrap()).map(|page| paged_results().read(&session.0, &format!("{sha256}/{page}")).unwrap()).collect();
        assert_eq!(serde_json::from_str::<String>(&pages).unwrap(), pack);
        assert_eq!(summary["resource"], format!("{RESULT_RESOURCE_PREFIX}{sha256}/{{page}}"));
        assert!(paged_results().read("another", &format!("{sha256}/0")).is_err());
    }

    #[test]
    fn artifact_job_handle_is_published_only_with_registered_success() {
        use super::{ArtifactJobOwner, finish_artifact_job};
        use semio_os_mcp_foundation::errors::GatewayErrorCode;
        use semio_os_mcp_foundation::handles::{Attachment, HandleTable, SessionHandle};
        use semio_os_mcp_wire::job_registry::JobRegistry;
        use std::sync::Arc;
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔬️quick/🧾️job-owner.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let jobs = JobRegistry::new();
            let table = Arc::new(HandleTable::new());
            let owner = ArtifactJobOwner { handles: table.clone(), session: SessionHandle::new("owner") };
            let id = if row["state"] == "missing" { "job_missing".to_string() } else { jobs.begin("artifact.validate") };
            if row["state"] == "cancelled" {
                let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let hook = called.clone();
                jobs.bind_cancel(&id, move || hook.store(true, std::sync::atomic::Ordering::SeqCst));
                jobs.request_cancel(&id).unwrap();
                assert!(called.load(std::sync::atomic::Ordering::SeqCst));
            }
            let value = finish_artifact_job(&jobs, &owner, &id, "artifact-a", serde_json::json!({"artifactId":"artifact-a"}));
            assert_eq!(value.get("jobHandle").is_some(), row["published"] == true);
            if let Some(handle) = value.get("jobHandle").and_then(serde_json::Value::as_str) {
                let record = table.resolve_job(handle, &owner.session, 1).unwrap();
                assert!(matches!(record.bound_to, Attachment::Artifact { ref artifact_id } if artifact_id == "artifact-a"));
                assert_eq!(record.payload["jobId"], id);
                assert_eq!(table.resolve_job(handle, &SessionHandle::new("foreign"), 1).unwrap_err().code, GatewayErrorCode::PermissionDenied);
                assert_eq!(jobs.snapshot(&id).unwrap().result.unwrap(), value);
            } else {
                assert!(table.is_empty(), "unsuccessful jobs must not retain a handle");
            }
        }
    }

    #[test]
    fn bound_export_metadata_never_leaks_another_owner() {
        let own_ports = vec!["map:out".to_string(), "artifact:out".to_string()];
        let own_formats = vec!["own-format".to_string()];
        let foreign_ports = vec!["foreign:out".to_string()];
        let foreign_formats = vec!["foreign-format".to_string()];
        let rows = [
            ("schema", "other", "app", foreign_ports.as_slice(), foreign_formats.as_slice()),
            ("schema", "plugin", "other-app", foreign_ports.as_slice(), foreign_formats.as_slice()),
            ("schema", "plugin", "app", own_ports.as_slice(), own_formats.as_slice()),
        ];
        assert_eq!(select_export_metadata(rows.into_iter(), "plugin", Some(("schema", "plugin", "app"))), (own_ports, own_formats));
    }
}
//#endregion 🧪️Tests
