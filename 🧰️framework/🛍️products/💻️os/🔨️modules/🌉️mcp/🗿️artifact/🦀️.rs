//! 🗿️ Artifact tools read, create, validate, snapshot and export workspace documents.
//! Canonical pair reads and the owned probe codec do not require a plugin capability.
//! Validation uses the document owner codec; exports use the owning app media-out port.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use semio_os_mcp_capabilities::capability_declarations::artifact_capabilities;
use semio_os_mcp_catalog::capability_tools::tool_from_capability;
use semio_os_mcp_catalog::plugin_paths_and_descriptor::{find_plugin_entry, find_repo_root, load_plugin_registry, load_registry_plugin_descriptor};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::reports::RevisionStamp;
use semio_os_mcp_port::channel_port::ActivationScope;
use semio_os_mcp_port::policy::{AgentPrincipal, authorize_capability_scopes};
use semio_os_mcp_probe_document::probe_document::PROBE_SCHEMA;
use semio_os_mcp_schema::schema::{UntrustedSource, untrusted_content};
use semio_os_mcp_wire::job_registry::job_registry;
use semio_os_mcp_wire::protocol::{CallToolResult, ContentBlock, GatewayBackend, InMemoryToolRegistry};
use semio_os_mcp_workspace::headless_workspace_state::{HeadlessWorkspace, WorkspaceOrigin};

//#region 🔖️Tiering

/// 🥉️ Tier 1: no workspace bound at all — retryable, names exactly what binding closes the gap.
fn require_workspace(workspace: &Option<Arc<HeadlessWorkspace>>) -> Result<&Arc<HeadlessWorkspace>, GatewayError> {
    workspace.as_ref().ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "no workspace is bound to this session — start the gateway with --folder <dir> or --hub <url> --space <id> to use artifact tools").retryable())
}

/// 🥈️ `artifact_export` alone needs a SPECIFIC plugin id (to read its committed `export_formats` [Design notes](README.md#source-notes-26).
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

/// 🔎️ Best-effort real `RevisionStamp` for `artifact_id`, derived from the same `appliedEditIds`
/// list `semio://artifact/{id}/history` already answers with — `None` under the same conditions as
/// [`resolve_artifact_schema_id`].
fn resolve_artifact_revision(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str) -> Option<RevisionStamp> {
    let contents = workspace.read_resource(&format!("semio://artifact/{artifact_id}/history")).ok()?;
    let text = contents.first()?.text.as_ref()?;
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let applied_edit_ids = value.get("appliedEditIds")?.as_array()?;
    let head_edit_id = applied_edit_ids.last()?.as_str()?.to_string();
    Some(RevisionStamp { artifact_id: artifact_id.to_string(), head_edit_id, cursor: applied_edit_ids.len().to_string() })
}

/// 🗂️ The resolved plugin's real, committed export formats (`ArtifactKindSpec.export_formats`,
/// unioned across every app it declares) — read straight from `🔣️.json` via
/// `🏠️workspace`'s own public plugin-path helpers, never invented.
fn resolve_plugin_export_formats(plugin_id: &str) -> Result<Vec<String>, GatewayError> {
    let repo_root = find_repo_root()?;
    let registry = load_plugin_registry(&repo_root)?;
    let entry = find_plugin_entry(&registry, plugin_id)?;
    let descriptor = load_registry_plugin_descriptor(&repo_root, entry)?;
    let mut formats = std::collections::BTreeSet::new();
    for app in &descriptor.manifest.apps {
        for artifact_kind in &app.artifact_kinds {
            formats.extend(artifact_kind.export_formats.iter().cloned());
        }
    }
    Ok(formats.into_iter().collect())
}

//#endregion 🔖️ArtifactMetadata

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
fn artifact_open_handler(workspace: &Option<Arc<HeadlessWorkspace>>, arguments: serde_json::Value) -> CallToolResult {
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
            let structured = serde_json::json!({
                "artifactId": artifact_id,
                "kind": resolve_artifact_schema_id(workspace, &artifact_id),
                "artifactKind": resolve_artifact_kind_id(workspace, &artifact_id).or_else(|| resolve_artifact_schema_id(workspace, &artifact_id).filter(|schema| schema == PROBE_SCHEMA)),
                "revision": resolve_artifact_revision(workspace, &artifact_id),
                "sizeBytes": pack.len() + spr.len(),
                "sessionDocument": (bound || folder_bound).then(|| session_document_report(workspace, &artifact_id)).flatten(),
            });
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("opened {artifact_id}") }], Some(structured))
        }
    }
}

fn artifact_create_handler(workspace: &Option<Arc<HeadlessWorkspace>>, arguments: serde_json::Value) -> CallToolResult {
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
        let scope = ActivationScope::new(cancel, move |phase, fraction| {
            job_registry().report_progress(&reporter, ARTIFACT_CREATE_ACTIVATION_START + ARTIFACT_CREATE_ACTIVATION_SPAN * phase.at(fraction), Some(format!("creating: {}", phase.id())));
        });
        return match workspace.create_plugin_artifact_cancellably(&artifact_id, declared, initial, scope) {
            Err(_) if jobs.is_cancel_requested(&job_id) => {
                jobs.mark_cancelled(&job_id);
                CallToolResult::ok(vec![ContentBlock::Text { text: format!("artifact_create job {job_id} was cancelled") }], Some(merge_fields(base, serde_json::json!({ "status": "CANCELLED" }))))
            }
            Ok((pack_bytes, spr_bytes)) => {
                let structured = merge_fields(base, serde_json::json!({ "status": "SUCCEEDED", "sizeBytes": pack_bytes + spr_bytes, "revision": resolve_artifact_revision(workspace, &artifact_id) }));
                jobs.succeed(&job_id, structured.clone());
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
        Ok(revision) => {
            let structured = serde_json::json!({ "jobId": job_id, "status": "SUCCEEDED", "artifactId": artifact_id, "kind": kind, "revision": revision });
            jobs.succeed(&job_id, structured.clone());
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

fn artifact_validate_handler(workspace: &Option<Arc<HeadlessWorkspace>>, arguments: serde_json::Value) -> CallToolResult {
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
            jobs.succeed(&job_id, structured.clone());
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("canonical pair validation of {artifact_id}: {}", structured["valid"]) }], Some(structured))
        }
        Err(error) => {
            if jobs.is_cancel_requested(&job_id) { jobs.mark_cancelled(&job_id); } else { jobs.fail(&job_id, error.clone()); }
            CallToolResult::tool_error(&error)
        }
    }
}

fn artifact_snapshot_handler(workspace: &Option<Arc<HeadlessWorkspace>>, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    if let Some(requested) = arguments.get("revision") {
        let Some(requested_stamp) = serde_json::from_value::<RevisionStamp>(requested.clone()).ok().filter(|stamp| stamp.artifact_id == artifact_id) else {
            return CallToolResult::tool_error(
                &GatewayError::new(GatewayErrorCode::InputInvalid, format!("revision must be a full stamp {{ artifactId: \"{artifact_id}\", headEditId, cursor }} of this artifact")).with_details(serde_json::json!({ "field": "revision", "requested": requested })),
            );
        };
        let requested_stamp = Some(requested_stamp);
        let current = resolve_artifact_revision(workspace, &artifact_id);
        if requested_stamp != current {
            return CallToolResult::tool_error(
                &GatewayError::new(GatewayErrorCode::PreconditionFailed, "only the artifact's current revision can be snapshotted — historical revision snapshots are not retrievable yet").with_details(serde_json::json!({ "requested": requested, "current": current })),
            );
        }
    }
    match workspace.read_resource(&format!("semio://artifact/{artifact_id}")) {
        Ok(contents) => {
            let structured = contents.first().and_then(|content| content.text.as_deref()).and_then(|text| serde_json::from_str(text).ok()).unwrap_or_else(|| serde_json::json!({}));
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("snapshot of {artifact_id}") }], Some(structured))
        }
        Err(error) => CallToolResult::tool_error(&error),
    }
}

fn artifact_export_handler(workspace: &Option<Arc<HeadlessWorkspace>>, arguments: serde_json::Value) -> CallToolResult {
    let artifact_id = match require_field(&arguments, "artifactId") {
        Ok(value) => value.to_string(),
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let workspace = match require_workspace(workspace) {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let requested_format = arguments.get("format").and_then(serde_json::Value::as_str).map(str::to_string);
    if let Some(error) = requested_format.as_deref().and_then(|format| unknown_export_format(workspace, format)) {
        return CallToolResult::tool_error(&error);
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
    let ports = match export_ports_for(workspace, &artifact_id, &plugin_id) {
        Ok(ports) => ports,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let declared_formats = resolve_plugin_export_formats(&plugin_id).unwrap_or_default();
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
    }).with_deadline(std::time::Instant::now() + EXPORT_CALL_WALL);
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
            jobs.succeed(&job_id, structured.clone());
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
fn unknown_export_format(workspace: &Arc<HeadlessWorkspace>, format: &str) -> Option<GatewayError> {
    let installed = workspace.installed_artifact_kinds().ok()?;
    let known: std::collections::BTreeSet<&str> = installed.iter().flat_map(|row| row.media_out_ports.iter().map(String::as_str)).collect();
    (!known.contains(format)).then(|| {
        GatewayError::new(GatewayErrorCode::InputInvalid, format!("`{format}` is not an export format any installed artifact kind declares"))
            .with_details(serde_json::json!({ "requestedFormat": format, "knownFormats": known }))
    })
}

/// 📤️ The output ports `artifact_id` can actually be exported through: the ports declared by the app
/// that owns this artifact's kind when this workspace minted it (`plugin_artifact_binding`), else
/// every port `plugin_id`'s editor apps declare. Real declared data either way — never a guess at a
/// port name.
fn export_ports_for(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str, plugin_id: &str) -> Result<Vec<String>, GatewayError> {
    let installed = workspace.installed_artifact_kinds()?;
    if let Some(binding) = workspace.plugin_artifact_binding(artifact_id) {
        if let Some(row) = installed.iter().find(|row| row.schema == binding.schema) {
            return Ok(row.media_out_ports.clone());
        }
    }
    let mut ports: Vec<String> = installed.iter().filter(|row| row.plugin_id == plugin_id).flat_map(|row| row.media_out_ports.iter().cloned()).collect();
    ports.dedup();
    Ok(ports)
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
pub fn register_artifact_tools(registry: &mut InMemoryToolRegistry, workspace: Option<Arc<HeadlessWorkspace>>, principal: AgentPrincipal) {
    let capabilities = artifact_capabilities();
    let capability = |id: &str| capabilities.iter().find(|capability| capability.id.as_str() == id).cloned().expect("artifact_capabilities defines this id");
    let handlers: [(&str, &str, fn(&Option<Arc<HeadlessWorkspace>>, serde_json::Value) -> CallToolResult); 5] = [
        ("artifact.open", "artifact_open", artifact_open_handler),
        ("artifact.create", "artifact_create", artifact_create_handler),
        ("artifact.validate", "artifact_validate", artifact_validate_handler),
        ("artifact.snapshot", "artifact_snapshot", artifact_snapshot_handler),
        ("artifact.export", "artifact_export", artifact_export_handler),
    ];
    for (id, tool_name, handler) in handlers {
        let definition = capability(id);
        let tool = tool_from_capability(&definition, tool_name);
        let (workspace, principal) = (workspace.clone(), principal.clone());
        registry
            .register(tool, move |arguments| match authorize_capability_scopes(&principal, &definition) {
                Ok(()) => handler(&workspace, arguments),
                Err(error) => CallToolResult::tool_error(&error),
            })
            .expect("artifact tool names are valid");
    }
}

//#endregion 🔖️Registration

//#region 🔖️Schemas
//#endregion 🔖️Schemas

//#region 🧪️Tests
//#endregion 🧪️Tests
