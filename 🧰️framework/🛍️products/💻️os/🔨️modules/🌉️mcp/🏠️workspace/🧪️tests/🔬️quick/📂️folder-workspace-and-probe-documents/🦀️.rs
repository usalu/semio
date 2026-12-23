/// 📂️ Folder workspace and probe documents: folder creation, the fresh folder listing, the probe artifact seed, context, resource reads and unknown-handle refusals.

#[test]
fn open_folder_creates_the_directory_if_missing() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let target = dir.path().join("nested").join("space");
    let workspace = folder_test_workspace(target.clone(), vec!["workspace.read".to_string()]);
    assert!(target.is_dir());
    assert_eq!(workspace.origin().describe(), format!("folder://{}", target.display()));
}

#[test]
fn a_fresh_folder_workspace_lists_zero_artifacts() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    assert_eq!(workspace.workspace_artifact_ids().expect("list"), Vec::<String>::new());
}

#[tokio::test]
async fn ensure_probe_artifact_seeds_a_real_revision_and_is_idempotent() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    let first = workspace.ensure_probe_artifact("probe-a", serde_json::json!({ "text": "hello" }).into()).await.expect("seed");
    assert_eq!(first.artifact_id, "probe-a");
    assert!(!first.head_edit_id.is_empty(), "a genuinely applied edit has a real edit id");
    let second = workspace.ensure_probe_artifact("probe-a", serde_json::json!({ "text": "should not apply" }).into()).await.expect("idempotent re-open");
    assert_eq!(first.head_edit_id, second.head_edit_id, "re-calling ensure_probe_artifact never double-commits");
}

#[tokio::test]
async fn resolve_context_reports_the_open_probe_artifact_as_active() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), vec!["workspace.read".to_string()]);
    workspace.ensure_probe_artifact("probe-b", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let summary = workspace.resolve_context("agent:test", "de").expect("resolve");
    assert_eq!(summary.principal, "agent:test");
    assert_eq!(summary.active_artifact_id.as_deref(), Some("probe-b"));
    assert!(!summary.session_id.is_empty());
}

#[tokio::test]
async fn read_resource_artifact_returns_real_bytes_after_a_commit() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    workspace.ensure_probe_artifact("probe-c", serde_json::json!({ "n": 42 }).into()).await.expect("seed");
    let contents = workspace.read_resource("semio://artifact/probe-c").expect("read");
    let body: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().expect("text body")).expect("json body");
    assert!(body["packBytes"].as_u64().unwrap_or(0) > 0, "a real committed edit persists non-empty pack bytes: {body}");
}

#[tokio::test]
async fn a_document_no_installed_program_holds_keeps_its_stored_history_readable() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    store::sync::FolderEventLogStorage::new(dir.path().to_path_buf()).write("unheld", "test.unheld/v1", b"base", b"log").await.expect("stored pair");
    let contents = workspace.read_resource("semio://artifact/unheld").expect("read");
    let body: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().expect("text body")).expect("json body");
    assert_eq!((body["historyBasePackBytes"].as_u64(), body["sprBytes"].as_u64()), (Some(4), Some(3)), "{body}");
    assert_eq!(body["untrusted"]["content"]["historyBasePackBase64"], "YmFzZQ==");
    assert_eq!(body["untrusted"]["content"]["sprBase64"], "bG9n");
    assert_eq!(body["packUnavailable"]["code"], "PLUGIN_UNAVAILABLE");
    assert!(body.get("packBytes").is_none() && body["untrusted"]["content"].get("packBase64").is_none(), "no current pack is invented: {body}");
}

#[test]
fn read_resource_on_an_unknown_artifact_is_not_found_not_fabricated() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    let error = workspace.read_resource("semio://artifact/does-not-exist").expect_err("must not fabricate");
    assert_eq!(error.code, GatewayErrorCode::NotFound);
}

#[test]
fn prepare_action_on_an_unknown_capability_is_not_found_not_a_panic() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    let prepare_error = workspace.prepare_action("cad.editor.cmd.translateSelection", serde_json::json!({}), None).expect_err("unknown capability in an empty catalog");
    assert_eq!(prepare_error.code, GatewayErrorCode::NotFound);
}

/// 🔀️ `action_adapter()` no longer needs to resolve ANY plugin just to be BUILT — routing is
/// now per-call (`RoutingArtifactChannel`), so this reaches the real `HandleTable` and gets a
/// real, typed `NOT_FOUND` for the bogus handle — never the old blanket `PLUGIN_UNAVAILABLE`
/// every mutation call used to short-circuit with before a plugin was even looked at (the exact
/// defect `📓️w8-capability-routing.md` fixes).
#[test]
fn invoke_action_on_an_unknown_handle_is_not_found_not_a_panic() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    let invoke_error = workspace.invoke_action("prep_x", None).expect_err("unknown handle");
    assert_eq!(invoke_error.code, GatewayErrorCode::NotFound);
}

fn note_and_cad_catalog() -> Arc<Catalog> {
    Arc::new(compile(&note_and_cad_source(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("note+cad fixture source compiles"))
}

#[tokio::test]
async fn folder_canonical_snapshot_events_refuse_stale_writers_and_reopen_after_undo_redo() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/folder-custody.json")).expect("neutral folder vectors");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let storage = store::sync::FolderEventLogStorage::new(dir.path().to_path_buf());
    let mut last = None;
    for row in fixture["commits"].as_array().expect("commits") {
        let expected = row["expected"].as_array().map(|pair| (pair[0].as_str().expect("pack").as_bytes(), pair[1].as_str().expect("spr").as_bytes()));
        let pack = row["pack"].as_str().expect("pack").as_bytes();
        let spr = row["spr"].as_str().expect("spr").as_bytes();
        let accepted = storage.write_if_current("artifact-a", "schema1", expected, pack, spr).await.expect("conditional append");
        assert_eq!(accepted, row["accepted"].as_bool().expect("accepted"), "{}", row["id"]);
        if accepted { last = Some((pack.to_vec(), spr.to_vec())); }
        assert_eq!(store::sync::FolderEventLogStorage::new(dir.path().to_path_buf()).read("artifact-a").await.expect("reopen"), last);
    }
}

#[test]
fn folder_schema_binding_requires_one_declared_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/folder-custody.json")).expect("neutral owners");
    for row in fixture["owners"].as_array().expect("owners") {
        let kinds = folder_declared_kinds(row);
        let selected = HeadlessWorkspace::declared_artifact_owner(row["schema"].as_str().expect("schema"), &kinds);
        assert_eq!(matches!(selected, Ok(Some(_))), row["accepted"].as_bool().expect("accepted"), "{}", row["id"]);
        assert_eq!(selected.ok().flatten().as_ref().map(|kind| kind.artifact_kind.as_str()), row["artifactKind"].as_str(), "{}", row["id"]);
    }
}

#[tokio::test]
async fn folder_snapshot_refuses_an_active_writer_and_io_failure_without_acknowledging() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let storage = store::sync::FolderEventLogStorage::new(dir.path().to_path_buf());
    storage.write("artifact", "schema", b"pack0", b"spr0").await.expect("seed");
    let file = std::fs::OpenOptions::new().read(true).write(true).open(storage.event_path()).expect("log");
    file.lock().expect("peer owns writer");
    assert!(storage.write_if_current("artifact", "schema", Some((b"pack0", b"spr0")), b"pack1", b"spr1").await.is_err());
    drop(file);
    assert_eq!(storage.read("artifact").await.expect("read"), Some((b"pack0".to_vec(), b"spr0".to_vec())));
    let failed = dir.path().join("failed");
    std::fs::create_dir(&failed).expect("folder");
    std::fs::write(failed.join(".semio"), b"not a directory").expect("blocked path");
    assert!(store::sync::FolderEventLogStorage::new(failed).write_if_current("artifact", "schema", None, b"pack1", b"spr1").await.is_err());
}

#[tokio::test]
async fn folder_create_uses_owner_spr_schema_instead_of_requested_kind_alias() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    workspace.ensure_probe_artifact("alias", serde_json::json!({"n":1}).into()).await.expect("actual canonical source");
    let (_, spr) = workspace.read_artifact_bytes("alias").expect("read").expect("pair");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/folder-custody.json")).expect("alias vector");
    let row = fixture["owners"].as_array().expect("owners").iter().find(|row| row["id"] == "requested-alias-actual-schema").expect("alias case");
    let kinds = folder_declared_kinds(row);
    let owner = HeadlessWorkspace::canonical_artifact_owner(&spr, &kinds).expect("actual declared owner");
    assert_eq!(owner.schema, row["schema"].as_str().unwrap());
    assert_eq!(Some(owner.artifact_kind.as_str()), row["artifactKind"].as_str());
    assert_ne!(owner.schema, owner.artifact_kind);
    assert_ne!(owner.schema, kinds[0].schema);
}

fn folder_declared_kinds(row: &serde_json::Value) -> Vec<semio_os_mcp_routing::hub_relay::InstalledArtifactKind> {
    row["declarations"].as_array().expect("declarations").iter().map(|value| semio_os_mcp_routing::hub_relay::InstalledArtifactKind {
        schema: value[0].as_str().unwrap().into(), dialect: value[3].as_str().unwrap().into(), activation_conflict: false, plugin_id: value[1].as_str().unwrap().into(), app_id: value[2].as_str().unwrap().into(), artifact_kind: value[3].as_str().unwrap().into(), media_out_ports: Vec::new(), export_formats: Vec::new(),
    }).collect()
}

#[tokio::test]
async fn folder_schema_resource_reads_durable_owner_without_opening_an_artifact() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/folder-custody.json")).expect("neutral folder vectors");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let path = dir.path().to_path_buf();
    let workspace = folder_test_workspace(path.clone(), Vec::new());
    workspace.ensure_probe_artifact("source", serde_json::json!({}).into()).await.expect("seed");
    let (pack, spr) = workspace.read_artifact_bytes("source").expect("read source").expect("pair");
    drop(workspace);

    let storage = store::sync::FolderEventLogStorage::new(path.clone());
    let fresh = folder_test_workspace(path, Vec::new());
    for row in fixture["schemaReads"].as_array().expect("schema reads") {
        let id = row["id"].as_str().unwrap();
        if row["live"].is_string() {
            fresh.ensure_probe_artifact(id, serde_json::json!({}).into()).await.expect("live probe");
        } else if let Some(alias) = row["storedAlias"].as_str() {
            let owner_spr = if row["ownerSchema"].is_string() { &spr[..] } else { b"invalid SPR" };
            assert!(storage.write_if_current(id, alias, None, &pack, owner_spr).await.expect("persist snapshot"));
        }
        let result = fresh.read_resource(&format!("semio://artifact/{id}/schema"));
        if let Some(schema) = row["schema"].as_str() {
            let contents = result.expect("schema resource");
            let body: serde_json::Value = serde_json::from_str(contents[0].text.as_deref().unwrap()).unwrap();
            assert_eq!(body, serde_json::json!({ "artifactId": id, "schema": schema }));
        } else {
            let error = result.expect_err("unavailable schema");
            assert_eq!(error.to_tool_error_payload()["code"], row["error"], "{id}");
            assert_eq!(error.retryable, row["retryable"].as_bool().expect("retryability"), "{id}");
        }
        assert!(fresh.plugin_artifact_binding(id).is_none());
        assert_eq!(fresh.has_open_probe(id), row["live"].is_string());
    }
}


fn folder_test_workspace(path: std::path::PathBuf, scopes: Vec<String>) -> HeadlessWorkspace {
    HeadlessWorkspace::open_folder(path, "agent:test".into(), scopes, empty_catalog(), serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("folder workspace")
}


#[test]
fn a_consumed_kind_is_owned_only_by_the_app_whose_dialect_it_is() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/installed-kind-owners.json")).expect("neutral owner vectors");
    let root = std::env::current_dir().unwrap().ancestors().find(|dir| dir.join("🌎️hub").is_dir()).expect("repo root").to_path_buf();
    let descriptors: Vec<_> = fixture["descriptors"].as_array().unwrap().iter().map(|path| load_package_descriptor(&root.join(path.as_str().unwrap())).expect("committed descriptor")).collect();
    let kinds = HeadlessWorkspace::installed_kinds_of(&descriptors);
    for row in fixture["owners"].as_array().unwrap() {
        let schema = row["schema"].as_str().unwrap();
        let owners: std::collections::BTreeSet<(String, String)> = kinds.iter().filter(|kind| kind.schema == schema).map(|kind| (kind.plugin_id.clone(), kind.app_id.clone())).collect();
        let expected: std::collections::BTreeSet<(String, String)> = row["owners"].as_array().unwrap().iter().map(|owner| (owner[0].as_str().unwrap().into(), owner[1].as_str().unwrap().into())).collect();
        assert_eq!(owners, expected, "{}", row["id"]);
        assert!(HeadlessWorkspace::declared_artifact_owner(schema, &kinds).expect("one owner").is_some(), "{}", row["id"]);
    }
}

#[test]
fn exact_dialect_owner_vectors_and_real_text_descriptor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/dialect-owners.json")).unwrap();
    let rows: Vec<_> = fixture["owners"].as_array().unwrap().iter().map(|row| semio_os_mcp_routing::hub_relay::InstalledArtifactKind {
        schema: row["schema"].as_str().unwrap().into(), artifact_kind: row["kind"].as_str().unwrap().into(), dialect: row["dialect"].as_str().unwrap().into(), activation_conflict: false, plugin_id: row["plugin"].as_str().unwrap().into(), app_id: row["app"].as_str().unwrap().into(), media_out_ports: Vec::new(), export_formats: Vec::new(),
    }).collect();
    for row in fixture["requests"].as_array().unwrap() {
        let answer = HeadlessWorkspace::declared_artifact_owner(row["query"].as_str().unwrap(), &rows);
        if row["error"].is_string() { assert!(answer.is_err()); } else { assert_eq!(answer.unwrap().map(|owner| owner.app_id), row["owner"].as_str().map(str::to_owned)); }
    }
    for row in fixture["histories"].as_array().unwrap() {
        let dialect = row["dialect"].as_str().map(|dialect| { let (kind, rest) = dialect.split_once('@').unwrap(); let (standard, subset) = rest.split_once('/').unwrap(); (kind.to_owned(), standard.to_owned(), subset.to_owned()) });
        let history = store::HistoryLog { doc_id: "document".into(), schema: row["schema"].as_str().unwrap().into(), composition: dialect.map(|dialect| store::HistoryComposition { owner: None, dialect: Some(dialect) }), ..Default::default() };
        let spr = semio_framework_async::block_on(store::encode_history(&history, &store::EncodeOptions::default())).unwrap();
        let answer = HeadlessWorkspace::canonical_artifact_owner(&spr, &rows);
        if row["error"].is_string() { assert!(answer.is_err()); } else { assert_eq!(Some(answer.unwrap().app_id), row["owner"].as_str().map(str::to_owned)); }
    }
    let root = std::env::current_dir().unwrap().ancestors().find(|dir| dir.join("🌎️hub").is_dir()).unwrap().to_path_buf();
    let descriptor = load_package_descriptor(&root.join("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component")).unwrap();
    let kinds = HeadlessWorkspace::installed_kinds_of(&[descriptor]);
    for dialect in ["s.stdio.json@rfc8259/*", "s.stdio.json@rfc8259/i-json", "s.stdio.xml@1.0/*", "s.stdio.xml@1.0/valid"] {
        let owner = HeadlessWorkspace::declared_artifact_owner(dialect, &kinds).unwrap().unwrap();
        assert_eq!(owner.dialect, dialect);
        let schema = if dialect.contains("json") { "stdio.json" } else { "stdio.xml" };
        let (kind, rest) = dialect.split_once('@').unwrap(); let (standard, subset) = rest.split_once('/').unwrap();
        let history = store::HistoryLog { doc_id: "document".into(), schema: schema.into(), composition: Some(store::HistoryComposition { owner: None, dialect: Some((kind.into(), standard.into(), subset.into())) }), ..Default::default() };
        let spr = semio_framework_async::block_on(store::encode_history(&history, &store::EncodeOptions::default())).unwrap();
        assert_eq!(HeadlessWorkspace::canonical_artifact_owner(&spr, &kinds).unwrap().app_id, owner.app_id);
    }
    assert!(HeadlessWorkspace::declared_artifact_owner("stdio.json", &kinds).is_err());
}

#[test]
fn composed_editor_requires_exact_activation_and_dependency_evidence() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/composed-publisher-owners.json")).unwrap();
    let root = std::env::current_dir().unwrap().ancestors().find(|dir| dir.join("🌎️hub").is_dir()).unwrap().to_path_buf();
    let host = load_package_descriptor(&root.join("🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component")).unwrap();
    let registry: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json")).unwrap()).unwrap();
    for (plugin, path, kind, app) in [
        ("sourcing", "🌎️hub/🧩️compositions/🪵️sourcing/🧩️component", "s.sourcing.curation", "s.sourcing.curation@1/*#editor"),
        ("process", "🌎️hub/🧩️compositions/🏭️process/🧩️component", "s.process.process3d", "s.process.process3d@1/*#editor"),
    ] {
        let owner = load_package_descriptor(&root.join(path)).unwrap();
        for row in rows.as_array().unwrap() {
            let mut host = host.clone();
            let mut owner = owner.clone();
            if !row["dependency"].as_bool().unwrap() { host.manifest.dependencies.retain(|dependency| dependency.plugin_id != plugin); }
            if !row["hosted"].as_bool().unwrap() { host.manifest.hosted_artifact_kinds.retain(|hosted| hosted.owner != plugin); }
            let alias = if plugin == "sourcing" { "catalogue.sourcing" } else { "3d.process" };
            if !row["appExact"].as_bool().unwrap() { owner.manifest.apps.retain(|candidate| candidate.id != app); }
            if !row["declaredActivation"].as_bool().unwrap() { owner.activation_events.clear(); }
            if !row["declaredKind"].as_bool().unwrap() { for candidate in &mut owner.manifest.apps { candidate.artifact_kinds.retain(|declared| declared.id != alias); } }
            let mut descriptors = vec![host];
            if row["ownerPresent"].as_bool().unwrap() { descriptors.push(owner); }
            let publisher = registry["plugins"].as_array().unwrap().iter().find(|entry| entry["pluginId"] == plugin).unwrap();
            let mut activations: Vec<(String, String)> = publisher["activationEvents"].as_array().unwrap().iter().filter_map(|event| event.as_str()?.strip_prefix("on-artifact-kind:").map(|kind| (kind.to_owned(), plugin.to_owned()))).collect();
            assert!(activations.iter().any(|(claimed, _)| claimed == kind));
            assert!(activations.iter().any(|(claimed, _)| claimed == alias));
            if row["claims"].as_u64().unwrap() == 0 { activations.retain(|(claimed, _)| claimed != kind); }
            if row["claims"].as_u64().unwrap() > 1 { activations.push((kind.to_owned(), "other".into())); }
            if !row["aliasClaim"].as_bool().unwrap() { activations.retain(|(claimed, _)| claimed != alias); }
            let selected = HeadlessWorkspace::installed_kinds_with_activation(&descriptors, &activations);
            let host_remains = selected.iter().any(|candidate| candidate.plugin_id == "demonstrator" && candidate.app_id == app);
            assert_eq!(!host_remains, row["suppressed"].as_bool().unwrap(), "{} {plugin}", row["id"]);
            if row["suppressed"].as_bool().unwrap() {
                assert_eq!(HeadlessWorkspace::declared_artifact_owner(app, &selected).unwrap().unwrap().plugin_id, plugin);
            } else if row["id"] == "missing-publisher-and-activation" {
                assert_eq!(HeadlessWorkspace::declared_artifact_owner(app, &selected).unwrap().unwrap().plugin_id, "demonstrator");
            } else {
                assert!(HeadlessWorkspace::declared_artifact_owner(app, &selected).is_err(), "{} {plugin}", row["id"]);
            }
        }
    }
}

#[test]
fn hosted_schema_alone_does_not_disqualify_a_standalone_editor() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/composed-hosted-identity.json")).unwrap();
    let root = std::env::current_dir().unwrap().ancestors().find(|dir| dir.join("🌎️hub").is_dir()).unwrap().to_path_buf();
    let host = load_package_descriptor(&root.join("🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component")).unwrap();
    let owner = load_package_descriptor(&root.join("🌎️hub/🧩️compositions/🏭️process/🧩️component")).unwrap();
    let app = "s.process.process3d@1/*#editor";
    for row in rows.as_array().unwrap() {
        let mut candidate = if row["sameKind"].as_bool().unwrap() { host.clone() } else { owner.clone() };
        let mut hosted = host.manifest.hosted_artifact_kinds.iter().find(|hosted| hosted.id == "3d.process").unwrap().clone();
        let mut dependency = host.manifest.dependencies.iter().find(|dependency| dependency.plugin_id == "process").unwrap().clone();
        if row["sameKind"].as_bool().unwrap() {
            let declared = owner.manifest.apps.iter().find(|item| item.id == app).unwrap().artifact_kinds.iter().find(|kind| kind.id == "3d.process").unwrap().clone();
            candidate.manifest.apps.iter_mut().find(|item| item.id == app).unwrap().artifact_kinds.push(declared);
        } else {
            hosted.id = "unrelated.foreign".into();
            hosted.owner = "other".into();
            dependency.plugin_id = "other".into();
            candidate.manifest.hosted_artifact_kinds.push(hosted.clone());
            candidate.manifest.dependencies.push(dependency);
        }
        let mut activations = Vec::new();
        if row["aliasClaim"].as_bool().unwrap() { activations.push((hosted.id.clone(), hosted.owner.clone())); }
        if row["canonicalClaim"].as_bool().unwrap() { activations.push(("s.process.process3d".into(), "other".into())); }
        let selected = HeadlessWorkspace::installed_kinds_with_activation(&[candidate], &activations);
        assert_eq!(HeadlessWorkspace::declared_artifact_owner(app, &selected).is_err(), row["conflict"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn installed_text_editor_exposes_its_io_export_format() {
    let root = std::env::current_dir().unwrap().ancestors().find(|dir| dir.join("🌎️hub").is_dir()).unwrap().to_path_buf();
    let descriptor = load_package_descriptor(&root.join("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component")).unwrap();
    let rows = HeadlessWorkspace::installed_kinds_of(&[descriptor]);
    assert!(rows.iter().any(|row| row.export_formats.iter().any(|format| format == "s.stdio.txt@utf-8")));
}
