/// 🕰️ Artifact history: verb and paging fixtures, the schema fixtures, and a restart that shows the same history.

use semio_os_mcp_wire::protocol::ToolRegistry;

#[test]
fn history_verbs_and_pages_follow_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/history-verbs.json")).expect("fixture");
    for row in fixture["verbs"].as_array().unwrap() {
        assert_eq!(semio_os_mcp_workspace::artifact_history::validate_history_verb(row["verb"].as_str().unwrap(), &row["args"]).is_ok(), row["accepted"].as_bool().unwrap(), "{row}");
    }
    for row in fixture["pages"].as_array().unwrap() {
        let (page, next) = semio_os_mcp_workspace::artifact_history::page(row["items"].as_array().unwrap(), row["cursor"].as_str(), row["limit"].as_u64().map(|limit| limit as usize)).expect("page");
        assert_eq!((serde_json::json!(page), serde_json::json!(next)), (row["page"].clone(), row["next"].clone()), "{row}");
    }
}

fn history_shape_admits(shape: &str, value: &serde_json::Value) -> bool {
    let shape = semio_os_mcp_schema::schema::schemas().into_iter().find(|(name, _)| *name == shape).expect("catalogued shape").1;
    let validator = semio_os_mcp_schema::schema::compile_validator(&shape).expect("shape compiles");
    semio_os_mcp_schema::schema::validate(&validator, value).is_ok()
}

#[test]
fn history_tool_inputs_follow_the_schema_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/🧪️tests/🕰️history-tools/🧫️fixtures/🔣️.json")).expect("fixture");
    for case in cases.as_array().unwrap() {
        assert_eq!(history_shape_admits(case["shape"].as_str().unwrap(), &case["value"]), case["valid"].as_bool().unwrap(), "{case}");
    }
}

fn history_test_workspace(path: std::path::PathBuf, principal: &str) -> HeadlessWorkspace {
    let kept = path.join(".merge-policy");
    let mut workspace = HeadlessWorkspace::open_folder(path, principal.into(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("folder workspace");
    workspace.merge_policy_dir = kept;
    workspace
}

/// 🪞️ Two principals on one folder, a past-point read that leaves the head alone, and a withdrawn edit brought back.
#[tokio::test(flavor = "multi_thread")]
async fn a_withdrawn_edit_returns_and_past_states_are_readable() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-restore");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let workspace = history_test_workspace(dir.path().to_path_buf(), "agent:test");
    workspace.ensure_probe_artifact("history-r", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    workspace.apply_artifact_history(&caller, "history-r", "commitCheckpoint", serde_json::json!({}), None).expect("checkpoint");
    workspace.apply_probe_mutation("history-r", serde_json::json!({ "n": 2 }).into()).await.expect("second edit");
    let document = |at: Option<serde_json::Value>| {
        workspace.artifact_state(&caller, "history-r", &["document".to_string()], at.as_ref(), None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"]["value"]["json"].clone()
    };
    let checkpoint = workspace.artifact_history(&caller, "history-r", None, None).expect("history")["untrusted"]["content"]["checkpoints"][0]["id"].clone();
    assert_eq!(document(Some(serde_json::json!({ "editOrdinal": 1 }))), serde_json::json!({ "n": 1 }));
    assert_eq!(document(Some(serde_json::json!({ "checkpointId": checkpoint }))), serde_json::json!({ "n": 1 }));
    assert_eq!(document(None), serde_json::json!({ "n": 2 }), "a past read leaves the head alone");
    let entry = workspace.artifact_history(&caller, "history-r", None, None).expect("history")["untrusted"]["content"]["entries"][0]["editId"].clone();
    let restore = || workspace.apply_artifact_history(&caller, "history-r", "restore", serde_json::json!({ "editId": entry }), None).expect("restore");
    assert_eq!(restore()["reason"]["code"], "entry-still-applied");
    workspace.apply_artifact_history(&caller, "history-r", "undo", serde_json::json!({}), None).expect("undo");
    workspace.apply_probe_mutation("history-r", serde_json::json!({ "n": 3 }).into()).await.expect("an edit that clears redo");
    let restored = restore();
    assert_eq!(restored["changed"], true, "{restored}");
    assert_eq!(document(None), serde_json::json!({ "n": 2 }));
}

#[tokio::test(flavor = "multi_thread")]
async fn history_verbs_persist_to_the_folder_and_survive_a_restart() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-test");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let first = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    first.ensure_probe_artifact("history-a", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    first.apply_probe_mutation("history-a", serde_json::json!({ "n": 2 }).into()).await.expect("second edit");
    let apply = |workspace: &HeadlessWorkspace, verb: &str, args: serde_json::Value| {
        let report = workspace.apply_artifact_history(&caller, "history-a", verb, args, None).unwrap_or_else(|error| panic!("{verb}: {error:?}"));
        assert!(history_shape_admits("HistoryApplyOutput", &report), "{report}");
        report
    };
    let undone = apply(&first, "undo", serde_json::json!({}));
    assert_eq!(undone["changed"], true, "{undone}");
    assert_eq!(undone["head"]["canRedo"], true, "{undone}");
    let redone = apply(&first, "redo", serde_json::json!({}));
    assert_eq!(redone["after"], undone["before"], "{redone}");
    apply(&first, "commitCheckpoint", serde_json::json!({ "message": "Prüfstand α" }));
    apply(&first, "createAlternative", serde_json::json!({ "name": "Zweig" }));
    let before = first.artifact_history(&caller, "history-a", None, None).expect("history");
    assert!(history_shape_admits("HistoryGetOutput", &before), "{before}");
    assert_eq!(before["totalEntries"], 2);
    assert_eq!(before["untrusted"]["content"]["checkpoints"][0]["message"], "Prüfstand α", "{before}");
    let paged = first.artifact_history(&caller, "history-a", None, Some(1)).expect("page");
    assert_eq!((&paged["nextCursor"], paged["untrusted"]["content"]["entries"].as_array().unwrap().len()), (&serde_json::json!("1"), 1));
    drop(first);

    let second = history_test_workspace(dir.path().to_path_buf(), "agent:test");
    let after = second.artifact_history(&caller, "history-a", None, None).expect("history after restart");
    for field in ["revision", "totalEntries", "canRedo", "activeAlternativeId", "currentCheckpointId", "contentStamp"] {
        assert_eq!(after[field], before[field], "{field}");
    }
    for field in ["checkpoints", "alternatives"] {
        assert_eq!(after["untrusted"]["content"][field], before["untrusted"]["content"][field], "{field}");
    }
    drop(second);

    let stranger = history_test_workspace(dir.path().to_path_buf(), "agent:other");
    let foreign = apply(&stranger, "undo", serde_json::json!({}));
    assert_eq!((&foreign["changed"], &foreign["reason"]["code"]), (&serde_json::json!(false), &serde_json::json!("foreign-author")), "{foreign}");
    drop(stranger);

    let second = history_test_workspace(dir.path().to_path_buf(), "agent:test");
    let own = apply(&second, "undo", serde_json::json!({}));
    assert_eq!(own["changed"], true, "the same principal withdraws its own edit in a new session: {own}");
    apply(&second, "redo", serde_json::json!({}));
    let state = second.artifact_state(&caller, "history-a", &[], None, None, None, |_, _| {}).expect("state");
    assert!(history_shape_admits("ArtifactStateOutput", &state), "{state}");
    assert_eq!(state["untrusted"]["content"]["facets"]["document"]["value"]["json"], serde_json::json!({ "n": 2 }));
    assert_eq!(state["untrusted"]["content"]["facets"]["presence"]["available"], false);
    let resource = second.read_resource("semio://artifact/history-a/history").expect("history resource");
    let body: serde_json::Value = serde_json::from_str(resource[0].text.as_ref().unwrap()).unwrap();
    assert_eq!(body["totalEntries"], after["totalEntries"]);
}

/// 🌿️ Checkpoints are checked out, alternatives switched and the command filter answered as the fixture says.
#[tokio::test(flavor = "multi_thread")]
async fn checkpoints_and_alternatives_follow_the_branch_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/history-branches.json")).expect("fixture");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-branches");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let workspace = history_test_workspace(dir.path().to_path_buf(), "agent:test");
    workspace.ensure_probe_artifact("history-b", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let history = || workspace.artifact_history(&caller, "history-b", None, None).expect("history");
    let mut checkpoints = std::collections::BTreeMap::<String, serde_json::Value>::new();
    for step in fixture["steps"].as_array().expect("steps") {
        if let Some(n) = step["edit"].as_u64() {
            workspace.apply_probe_mutation("history-b", serde_json::json!({ "n": n }).into()).await.expect("edit");
        } else {
            let mut args = step["args"].as_object().cloned().unwrap_or_default();
            if let Some(name) = step["checkpoint"].as_str() {
                args.insert("checkpointId".to_string(), checkpoints[name].clone());
            }
            if let Some(name) = step["alternative"].as_str() {
                let alternatives = history()["untrusted"]["content"]["alternatives"].clone();
                let found = alternatives.as_array().expect("alternatives").iter().find(|alternative| if name == "trunk" { alternative["trunk"] == true } else { alternative["name"] == name }).unwrap_or_else(|| panic!("no alternative {name}: {alternatives}"));
                args.insert("alternativeId".to_string(), found["id"].clone());
            }
            let verb = step["verb"].as_str().expect("verb");
            let applied = workspace.apply_artifact_history(&caller, "history-b", verb, serde_json::Value::Object(args), None);
            let report = match step["refused"].as_str() {
                Some(code) => {
                    assert_eq!(serde_json::json!(applied.expect_err("refused").code), code, "{step}");
                    serde_json::Value::Null
                }
                None => applied.unwrap_or_else(|error| panic!("{step}: {error:?}")),
            };
            if let Some(reason) = step["reason"].as_str() {
                assert_eq!(report["reason"]["code"], reason, "{step}: {report}");
            }
            if let Some(name) = step["rememberCheckpoint"].as_str() {
                checkpoints.insert(name.to_string(), history()["currentCheckpointId"].clone());
            }
        }
        let state = workspace.artifact_state(&caller, "history-b", &["document".to_string(), "draft".to_string()], None, None, None, |_, _| {}).expect("state");
        assert_eq!(state["untrusted"]["content"]["facets"]["document"]["value"]["json"], serde_json::json!({ "n": step["n"] }), "{step}");
        assert_eq!(state["untrusted"]["content"]["facets"]["draft"]["available"], false, "a probe document holds no draft");
        let notices = workspace.artifact_state(&caller, "history-b", &["notices".to_string()], None, None, None, |_, _| {}).expect("notices");
        assert_eq!(notices["untrusted"]["content"]["facets"]["notices"], serde_json::json!({ "available": true, "value": [] }), "a probe document runs no editor");
    }
}

fn approval_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/history-approval.json")).expect("fixture")
}

#[test]
fn only_a_discard_needs_a_human() {
    let fixture = approval_fixture();
    for row in fixture["calls"].as_array().unwrap() {
        assert_eq!(semio_os_mcp_workspace::artifact_history::history_call_is_destructive(row["tool"].as_str().unwrap(), &row["arguments"]), row["needsApproval"].as_bool().unwrap(), "{row}");
    }
    for verb in semio_os_mcp_schema::schema::HISTORY_APPLY_VERBS {
        assert!(fixture["calls"].as_array().unwrap().iter().any(|row| row["arguments"]["verb"] == verb), "{verb} has no approval case");
    }
}

#[test]
fn a_discard_approval_is_bound_to_its_artifact_and_conflict() {
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    let fixture = approval_fixture();
    let actions = std::sync::Arc::new(semio_os_mcp_dispatch::actions::ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Unbound(semio_os_mcp_port::channel_port::UnboundArtifactChannel)), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = SessionHandle::new("history-approval");
    let mut registry = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
    semio_os_mcp_tools_gateway::history::register_history_tools(&mut registry, None, actions.clone(), principal, session.clone(), now_ms);
    let call = |arguments: &serde_json::Value, handle: Option<&str>| {
        let mut arguments = arguments.clone();
        if let Some(handle) = handle {
            arguments["approvalHandle"] = serde_json::json!(handle);
        }
        registry.call("conflict_resolve", arguments).expect("answers").structured_content.expect("typed result")
    };
    let asked = &fixture["approval"]["arguments"];
    let approve = || {
        let refused = call(asked, None);
        assert_eq!(refused["code"], "APPROVAL_REQUIRED", "{refused}");
        actions.resolve_approval(&session, refused["details"]["approvalHandle"].as_str().expect("handle"), true, now_ms()).expect("approve")
    };
    for other in fixture["approval"]["otherArguments"].as_array().unwrap() {
        let refused = call(other, Some(&approve()));
        assert_eq!(refused["code"], "APPROVAL_REQUIRED", "{other}: {refused}");
    }
    let admitted = call(asked, Some(&approve()));
    assert_eq!(admitted["code"], "PLUGIN_UNAVAILABLE", "an approved call reaches the workspace: {admitted}");
}

#[tokio::test(flavor = "multi_thread")]
async fn history_verbs_can_be_walked_back_and_name_their_author() {
    let fixture = approval_fixture();
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-walk");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    workspace.ensure_probe_artifact("history-d", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    workspace.apply_artifact_history(&caller, "history-d", "commitCheckpoint", serde_json::json!({}), None).expect("checkpoint");
    workspace.apply_probe_mutation("history-d", serde_json::json!({ "n": 2 }).into()).await.expect("later edit");
    workspace.apply_artifact_history(&caller, "history-d", "commitCheckpoint", serde_json::json!({}), None).expect("checkpoint");
    let read = || workspace.artifact_history(&caller, "history-d", None, None).expect("history");
    let value = || workspace.artifact_state(&caller, "history-d", &["document".to_string()], None, None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"]["value"]["json"].clone();
    let history = read();
    let facet = workspace.artifact_state(&caller, "history-d", &["document".to_string()], None, None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"]["value"].clone();
    assert_eq!(facet["dslReason"]["code"], "kind-without-dsl");
    assert_eq!(facet.get("dsl"), None);
    let first_checkpoint = history["untrusted"]["content"]["checkpoints"][0]["id"].clone();
    let trunk = history["untrusted"]["content"]["alternatives"].as_array().unwrap().iter().find(|line| line["trunk"] == true).expect("trunk")["id"].clone();
    for row in fixture["reversible"].as_array().unwrap() {
        let bind = |arguments: &serde_json::Value| {
            let mut arguments = arguments.clone();
            for (field, placeholder, actual) in [("checkpointId", "$firstCheckpoint", &first_checkpoint), ("alternativeId", "$trunk", &trunk)] {
                if arguments[field] == placeholder {
                    arguments[field] = actual.clone();
                }
            }
            arguments
        };
        let (entries, content) = (read()["totalEntries"].clone(), value());
        workspace.apply_artifact_history(&caller, "history-d", row["verb"].as_str().unwrap(), bind(&row["arguments"]), None).expect("verb");
        assert_eq!(read()["totalEntries"], entries, "no entry disappears: {row}");
        workspace.apply_artifact_history(&caller, "history-d", row["back"].as_str().unwrap(), bind(&row["backArguments"]), None).expect("way back");
        assert_eq!(value(), content, "{row}");
    }
    let body = read();
    let transitions = body["untrusted"]["content"]["transitions"].as_array().unwrap();
    let reverts: Vec<_> = transitions.iter().filter(|transition| transition["kind"] == "revert").collect();
    assert!(!reverts.is_empty(), "{body}");
    for revert in reverts {
        assert!(revert["author"].as_str().unwrap().starts_with(fixture["undoAuthorPrefix"].as_str().unwrap()), "{revert}");
    }
}

/// 📁️ Copies a workspace folder, so a second author starts from the same history.
fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).expect("folder");
    for entry in std::fs::read_dir(from).expect("folder") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() { copy_folder(&entry.path(), &target) } else { std::fs::copy(entry.path(), target).expect("copy"); }
    }
}

/// 🔎️ The first array stored under `key` anywhere in `value`.
fn first_array<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a Vec<serde_json::Value>> {
    match value {
        serde_json::Value::Object(map) => map.get(key).and_then(serde_json::Value::as_array).or_else(|| map.values().find_map(|value| first_array(value, key))),
        serde_json::Value::Array(items) => items.iter().find_map(|value| first_array(value, key)),
        _ => None,
    }
}

/// 📦️ The wire envelope of one logged edit's first operation, as a hub relays it under `actor`.
fn relay_envelope(log: &store::os_spr::HistoryLog, edit: &store::os_spr::HistoryEdit, actor: &str) -> store::os_spr::MutationEnvelope {
    let meta = edit.meta.as_ref().and_then(|meta| meta.first()).expect("operation metadata");
    let (node, physical_ms, logical) = meta.hlt.expect("timestamp");
    let payload = |bytes: Option<&Vec<u8>>| semio_framework_value::paged::PagedBytes::try_from_slice(bytes.map_or(&[][..], Vec::as_slice)).ok().expect("payload");
    let schema = store::os_spr::SchemaId(log.schema.clone());
    store::os_spr::MutationEnvelope {
        mutation_id: store::os_spr::MutationId(meta.op_id.clone().expect("operation id")),
        document_id: store::os_spr::ArtifactId(log.doc_id.clone()),
        actor: store::os_spr::ActorId(actor.into()),
        dependencies: meta.dependencies.iter().cloned().map(store::os_spr::MutationId).collect(),
        observed: None,
        target: Vec::new(),
        diff: store::os_spr::ArtifactDiff { schema: schema.clone(), payload: payload(edit.ops[0].binary.as_ref()) },
        inverse: store::os_spr::InverseMutation { schema, payload: payload(edit.inverse.first().and_then(|op| op.binary.as_ref())) },
        timestamp: store::os_spr::HybridLogicalTimestamp { actor: node, physical_ms: physical_ms as u64, logical },
        transaction: None,
        verb: edit.verb.clone(),
        line: edit.line.clone(),
        references: None,
    }
}

/// ⚔️ Two authors delete the same note block: the second delete arrives at the first author's replica, is held as a
/// conflict under the chosen merge policy, and `conflict_resolve` accepts one and, with a human's approval, discards one.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn two_authors_conflict_resolves_through_conflict_resolve() {
    use semio_os_mcp_dispatch::actions::ActionAdapter;
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    use semio_os_mcp_routing::hub_relay::HubInbound;
    use store::OpBinary;
    use semio_os_mcp_port::channel_port::MutationOrigin;

    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    let note = find_plugin_entry(&registry, "note").expect("`note` in the plugin registry");
    resolve_plugin_wasm_path(&repo_root, note).expect("`note` component is not built");
    let add = semio_os_mcp_capabilities::core_capabilities::build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock")).expect("`note` publishes addBlock");
    let delete = add.replace("addBlock", "deleteBlock");

    let root = semio_os_store_test_support::tempdir().expect("tempdir");
    let (first_dir, second_dir) = (root.path().join("first"), root.path().join("second"));
    std::fs::create_dir_all(&first_dir).expect("folder");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let author = |path: std::path::PathBuf, name: &str| {
        let workspace = std::sync::Arc::new(history_test_workspace(path, name));
        let actions = std::sync::Arc::new(ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(workspace.open_routing_channel())), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
        workspace.bind_root_action_adapter(actions.clone());
        let principal = AgentPrincipal::from_scope_names(name.to_string(), "history test", &["artifacts.write".to_string()], None);
        (workspace, actions, principal, SessionHandle::new(name))
    };
    let run = |who: &(std::sync::Arc<HeadlessWorkspace>, std::sync::Arc<ActionAdapter>, AgentPrincipal, SessionHandle), capability_id: &str, input: serde_json::Value, txn_id: &str| {
        let exchange = |command: AppCommand| who.1.artifact_exchange(&who.2, &who.3, "history-conflict", command, &scope, now_ms()).expect("guest exchange");
        let AppFrame::Emit { ops, .. } = exchange(AppCommand::PureCommand { capability_id: capability_id.to_string(), input, view_state: None }) else { panic!("the verb previews operations") };
        exchange(AppCommand::TransactionPrepare { txn_id: txn_id.to_string(), ops, origin: MutationOrigin::Agent { principal: who.3.to_string(), invocation_id: txn_id.to_string() } });
        exchange(AppCommand::TransactionCommit { txn_id: txn_id.to_string() });
    };
    let tools = |who: &(std::sync::Arc<HeadlessWorkspace>, std::sync::Arc<ActionAdapter>, AgentPrincipal, SessionHandle)| {
        let mut registry = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
        semio_os_mcp_tools_gateway::history::register_history_tools(&mut registry, Some(who.0.clone()), who.1.clone(), who.2.clone(), who.3.clone(), now_ms);
        registry
    };

    let first = author(first_dir.clone(), "agent:history-a");
    let kind = first.0.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
    first.0.create_plugin_artifact("history-conflict", &kind, None, &scope).expect("create");
    run(&first, &add, serde_json::json!({ "kind": "text", "x": 40, "y": 40 }), "add-1");
    run(&first, &add, serde_json::json!({ "kind": "text", "x": 80, "y": 40 }), "add-2");
    let first_tools = tools(&first);
    let facet = |name: &str| first_tools.call("artifact_state", serde_json::json!({ "artifactRef": "history-conflict", "facets": [name] })).expect("answers").structured_content.expect("typed result")["untrusted"]["content"]["facets"][name].clone();
    let blocks: Vec<String> = first_array(&facet("document"), "blocks").expect("blocks").iter().map(|block| block["id"].as_str().expect("block id").to_string()).collect();
    assert_eq!(blocks.len(), 2);
    copy_folder(&first_dir, &second_dir);

    let second = author(second_dir, "agent:history-b");
    for (index, block) in blocks.iter().enumerate() {
        run(&second, &delete, serde_json::json!({ "blockId": block }), &format!("theirs-{index}"));
        run(&first, &delete, serde_json::json!({ "blockId": block }), &format!("ours-{index}"));
    }
    let (_, spr) = second.0.read_artifact_bytes("history-conflict").expect("read").expect("pair");
    let log = semio_framework_async::block_on(store::os_spr::decode_history(&spr, &store::os_spr::DecodeOptions::default())).expect("history");
    let other = "agent:agent:history-b@folder";
    let theirs: Vec<store::os_spr::MutationEnvelope> = log.edits.iter().filter(|edit| edit.actor.as_deref() == Some(other)).map(|edit| relay_envelope(&log, edit, other)).collect();
    assert_eq!(theirs.len(), 2);

    let call = |arguments: serde_json::Value| first_tools.call("conflict_resolve", arguments).expect("answers").structured_content.expect("typed result");
    let policy = call(serde_json::json!({ "artifactRef": "history-conflict", "mergePolicy": "vigilant" }));
    assert_eq!(policy["artifactRef"], "history-conflict", "{policy}");
    assert!(first.0.persisted_merge_policy("history-conflict").is_some(), "the next process takes the policy from this machine");
    let open = || facet("conflicts")["value"].as_array().expect("conflicts").iter().filter(|conflict| conflict["status"] == "open").cloned().collect::<Vec<_>>();
    let relay = |envelope: &store::os_spr::MutationEnvelope| {
        let batch = store::os_store::backbone::BackboneMessage::from_envelopes(std::slice::from_ref(envelope)).encode_op().expect("backbone batch");
        first.0.plugin_artifact_binding("history-conflict").expect("bound").relay.deliver(HubInbound::Backbone(batch));
        let held = open();
        assert_eq!(held.len(), 1, "{held:?}");
        held[0]["id"].as_str().expect("conflict id").to_string()
    };

    let accepted = relay(&theirs[0]);
    let report = call(serde_json::json!({ "artifactRef": "history-conflict", "conflictId": accepted, "resolution": "accept" }));
    assert_eq!(report["artifactRef"], "history-conflict", "{report}");
    assert!(open().is_empty());

    let discarded = relay(&theirs[1]);
    let asked = serde_json::json!({ "artifactRef": "history-conflict", "conflictId": discarded, "resolution": "discard" });
    let refused = call(asked.clone());
    assert_eq!(refused["code"], "APPROVAL_REQUIRED", "{refused}");
    assert_eq!(open().len(), 1, "nothing is discarded before the approval");
    let mut approved = asked;
    approved["approvalHandle"] = serde_json::json!(first.1.resolve_approval(&first.3, refused["details"]["approvalHandle"].as_str().expect("handle"), true, now_ms()).expect("approve"));
    let report = call(approved);
    assert_eq!(report["artifactRef"], "history-conflict", "{report}");
    assert!(open().is_empty());
    let bound = first.0.plugin_artifact_binding("history-conflict").expect("bound");
    bound.relay.record_actor("hub.v1.reloaded".to_string());
    assert!(open().is_empty(), "a reloaded guest takes the session's resolutions again");
    assert_eq!(bound.relay.choices().len(), 3);
}

/// 🌐️ On the authenticated hub double, history of an unknown document is not found and a document whose pair the hub
/// cannot deliver answers that error without binding anything.
/// 🪆️ A folder document no program session has touched yet still gives an inference its members: reading them binds it
/// into a guest first, and a probe has none.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the built `note` component: run with --ignored"]
async fn members_of_an_untouched_folder_document_are_read_from_a_guest_bound_for_it() {
    use semio_os_mcp_dispatch::actions::ActionAdapter;
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore};

    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    resolve_plugin_wasm_path(&repo_root, find_plugin_entry(&registry, "note").expect("`note` in the plugin registry")).expect("`note` component is not built");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let open = || {
        let workspace = std::sync::Arc::new(history_test_workspace(dir.path().to_path_buf(), "agent:members"));
        let actions = std::sync::Arc::new(ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(workspace.open_routing_channel())), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
        workspace.bind_root_action_adapter(actions.clone());
        (workspace, actions)
    };
    let first = open();
    let kind = first.0.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
    first.0.create_plugin_artifact("members", &kind, None, &scope).expect("create");

    let later = open();
    assert!(later.0.plugin_artifact_binding("members").is_none(), "nothing has bound it in this session");
    let principal = AgentPrincipal::from_scope_names("agent:members".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("members");
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    assert_eq!(later.0.artifact_children("members", &scope).expect("members"), Vec::new(), "a note owns no member");
    let document = later.0.artifact_state(&caller, "members", &["document".to_string()], None, None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"]["value"].clone();
    assert!(document["dsl"].as_str().is_some_and(|text| !text.is_empty()), "the guest prints the current state: {document}");
    assert!(later.0.plugin_artifact_binding("members").is_some(), "reading members bound it into a guest");
    later.0.ensure_probe_artifact("members-probe", serde_json::json!({}).into()).await.expect("probe");
    assert_eq!(later.0.artifact_children("members-probe", &scope).expect("members"), Vec::new());
}

/// 🗳️ A later process reads the merge policy an earlier one kept for this space and document, and no other; the file names
/// are the shared fixture's, computed with Python's `hashlib`.
#[tokio::test(flavor = "multi_thread")]
async fn a_kept_merge_policy_survives_the_process() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🗳️merge-policy/🧫️fixtures/🔣️.json")).expect("fixture");
    for row in fixture["rows"].as_array().expect("rows") {
        let text = |field: &str| row[field].as_str().expect("text");
        assert_eq!(semio_os_mcp_workspace::merge_policy::merge_policy_file_name(text("space"), text("documentId")), text("fileName"));
    }
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = history_test_workspace(dir.path().to_path_buf(), "agent:test");
    assert_eq!(workspace.persisted_merge_policy("kept"), None);
    std::fs::create_dir_all(&workspace.merge_policy_dir).expect("dir");
    let space = std::fs::canonicalize(dir.path()).expect("folder").to_string_lossy().into_owned();
    let record = serde_json::json!({ "space": space, "documentId": "kept", "mergePolicy": 2 });
    std::fs::write(workspace.merge_policy_dir.join(semio_os_mcp_workspace::merge_policy::merge_policy_file_name(&space, "kept")), record.to_string()).expect("record");
    let later = history_test_workspace(dir.path().to_path_buf(), "agent:other");
    assert_eq!(later.persisted_merge_policy("kept"), Some(2));
    assert_eq!(later.persisted_merge_policy("other"), None);
}

/// 🪪️ The guest authors as the actor the hub assigned, whatever the session calls itself: the same principal after a
/// restart withdraws its earlier edit, another principal does not.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_hub_assigned_actor_owns_its_edits_across_restarts() {
    use semio_os_mcp_dispatch::actions::ActionAdapter;
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    use semio_os_mcp_port::channel_port::MutationOrigin;

    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🌎️hub/🧪️tests/🧫️fixtures/🙋️principal-actor-v1/🔣️.json")).expect("fixture");
    let actor = |case: &str| rows["rows"].as_array().expect("rows").iter().find(|row| row["case"] == case).expect("case")["actorId"].as_str().expect("actor id").to_string();
    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    resolve_plugin_wasm_path(&repo_root, find_plugin_entry(&registry, "note").expect("`note` in the plugin registry")).expect("`note` component is not built");
    let add = semio_os_mcp_capabilities::core_capabilities::build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock")).expect("`note` publishes addBlock");
    let root = semio_os_store_test_support::tempdir().expect("tempdir");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let session = |claimed: &str, hub_actor: &str, create: bool| {
        let workspace = std::sync::Arc::new(history_test_workspace(root.path().to_path_buf(), claimed));
        let actions = std::sync::Arc::new(ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(workspace.open_routing_channel())), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
        workspace.bind_root_action_adapter(actions.clone());
        let principal = AgentPrincipal::from_scope_names(claimed.to_string(), "history test", &["artifacts.write".to_string()], None);
        let handle = SessionHandle::new(claimed);
        let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &handle, scope: &scope, now_ms: now_ms() };
        if create {
            let kind = workspace.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
            workspace.create_plugin_artifact("history-actor", &kind, None, &scope).expect("create");
        } else {
            workspace.artifact_history(&caller, "history-actor", None, None).expect("bind");
        }
        workspace.plugin_artifact_binding("history-actor").expect("bound").relay.record_actor(hub_actor.to_string());
        (workspace, actions, principal, handle)
    };
    let undo = |who: &(std::sync::Arc<HeadlessWorkspace>, std::sync::Arc<ActionAdapter>, AgentPrincipal, SessionHandle)| {
        let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &who.2, session: &who.3, scope: &scope, now_ms: now_ms() };
        who.0.apply_artifact_history(&caller, "history-actor", "undo", serde_json::json!({}), None).expect("undo answers")
    };

    let first = session("agent:before", &actor("first-session"), true);
    let exchange = |command: AppCommand| first.1.artifact_exchange(&first.2, &first.3, "history-actor", command, &scope, now_ms()).expect("guest exchange");
    let AppFrame::Emit { ops, .. } = exchange(AppCommand::PureCommand { capability_id: add, input: serde_json::json!({ "kind": "text", "x": 40, "y": 40 }), view_state: None }) else { panic!("the verb previews operations") };
    exchange(AppCommand::TransactionPrepare { txn_id: "add".into(), ops, origin: MutationOrigin::Agent { principal: first.3.to_string(), invocation_id: "add".into() } });
    exchange(AppCommand::TransactionCommit { txn_id: "add".into() });
    drop(first);

    let stranger = session("agent:before", &actor("another-account"), false);
    let refused = undo(&stranger);
    assert_eq!(refused["changed"], false, "another principal withdraws nothing: {refused}");
    drop(stranger);

    let later = session("agent:after", &actor("later-session"), false);
    let undone = undo(&later);
    assert_eq!(undone["changed"], true, "{undone}");
}

#[test]
fn a_hub_history_reads_only_what_the_hub_delivers() {
    let workspace = authenticated_hub_workspace_fixture();
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.read".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-hub");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    assert_eq!(workspace.artifact_history(&caller, "missing-doc", None, None).expect_err("unknown").code, GatewayErrorCode::NotFound);
    let refused = workspace.artifact_history(&caller, "shared-doc", None, None).expect_err("no hub to deliver the pair");
    assert_ne!(refused.code, GatewayErrorCode::NotFound, "{refused:?}");
    assert!(workspace.plugin_artifact_binding("shared-doc").is_none());
    workspace.hub_binding.as_ref().unwrap().invalidate_stream();
    assert!(workspace.artifact_history(&caller, "shared-doc", None, None).expect_err("stale authority").retryable);
}

/// 👥️ The hub relay's last roster is the presence facet, without this session's own actor.
#[test]
fn hub_presence_names_the_other_peers_the_relay_received() {
    let relay = HubRelay::default();
    let facet = |relay: &HubRelay| semio_os_mcp_workspace::artifact_history::presence_value(relay.peers(), "agent:test@space-a");
    let silent = facet(&relay);
    assert_eq!((&silent["available"], &silent["reason"]["code"]), (&serde_json::json!(false), &serde_json::json!("presence-not-received")));
    let mut other = agent_presence_peer("hub.v1.other");
    other.label = Some("Ada".to_string());
    other.role = Some("owner".to_string());
    relay.record_peers(vec![agent_presence_peer("agent:test@space-a"), other]);
    let present = facet(&relay);
    let peers = present["value"].as_array().expect("peers");
    assert_eq!(peers.len(), 1, "{present}");
    assert_eq!((&peers[0]["actor"], &peers[0]["label"], &peers[0]["role"]), (&serde_json::json!("hub.v1.other"), &serde_json::json!("Ada"), &serde_json::json!("owner")));
}

static PAST_READ_CANCELLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// ⏳️ A past read longer than one replay chunk reports progress between chunks, for an edit number as for a checkpoint on or off
/// the current line, and stops at the next chunk once cancelled.
#[tokio::test(flavor = "multi_thread")]
async fn past_reads_report_progress_and_stop_when_cancelled() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-progress");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached().with_cancel_check(|| PAST_READ_CANCELLED.load(std::sync::atomic::Ordering::SeqCst));
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let workspace = history_test_workspace(dir.path().to_path_buf(), "agent:test");
    workspace.ensure_probe_artifact("history-p", serde_json::json!({ "n": 0 }).into()).await.expect("seed");
    let edits = semio_os_mcp_workspace::artifact_history::REPLAY_CHUNK * 2 + 8;
    for n in 1..=edits {
        workspace.apply_probe_mutation("history-p", serde_json::json!({ "n": n }).into()).await.expect("edit");
    }
    workspace.apply_artifact_history(&caller, "history-p", "commitCheckpoint", serde_json::json!({}), None).expect("checkpoint");
    let checkpoint = workspace.artifact_history(&caller, "history-p", None, Some(1)).expect("history")["untrusted"]["content"]["checkpoints"][0]["id"].clone();
    let read = |at: serde_json::Value| {
        let reported = std::cell::RefCell::new(Vec::new());
        let state = workspace.artifact_state(&caller, "history-p", &["document".to_string()], Some(&at), None, None, |fraction, _| reported.borrow_mut().push(fraction));
        (state, reported.into_inner())
    };
    for at in [serde_json::json!({ "editOrdinal": edits }), serde_json::json!({ "checkpointId": checkpoint })] {
        let (state, reported) = read(at.clone());
        assert_eq!(state.expect("state")["untrusted"]["content"]["facets"]["document"]["value"]["json"], serde_json::json!({ "n": edits }), "{at}");
        assert!(reported.iter().filter(|fraction| **fraction > 0.0 && **fraction < 1.0).count() >= 2 && reported.windows(2).all(|pair| pair[0] <= pair[1]), "{at}: {reported:?}");
    }
    workspace.apply_artifact_history(&caller, "history-p", "undo", serde_json::json!({}), None).expect("leave the checkpoint's line");
    workspace.apply_probe_mutation("history-p", serde_json::json!({ "n": -1 }).into()).await.expect("another line");
    let (state, reported) = read(serde_json::json!({ "checkpointId": checkpoint }));
    assert_eq!(state.expect("state")["untrusted"]["content"]["facets"]["document"]["value"]["json"], serde_json::json!({ "n": edits }), "off the current line");
    assert!(reported.iter().filter(|fraction| **fraction > 0.0 && **fraction < 1.0).count() >= 2, "off the current line: {reported:?}");
    PAST_READ_CANCELLED.store(true, std::sync::atomic::Ordering::SeqCst);
    let (state, _) = read(serde_json::json!({ "checkpointId": checkpoint }));
    assert_eq!(state.expect_err("cancelled").code, GatewayErrorCode::Cancelled);
}

/// 🤝️ An edit the hub committed for an approver reaches a bound document through its relay, and `history_get` lists it
/// with the approver as its author.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn history_get_lists_a_hub_approved_edit_under_its_approver() {
    use semio_os_mcp_dispatch::actions::ActionAdapter;
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    use semio_os_mcp_port::channel_port::MutationOrigin;
    use semio_os_mcp_routing::hub_relay::HubInbound;
    use store::OpBinary;

    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    resolve_plugin_wasm_path(&repo_root, find_plugin_entry(&registry, "note").expect("`note` in the plugin registry")).expect("`note` component is not built");
    let add = semio_os_mcp_capabilities::core_capabilities::build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock")).expect("`note` publishes addBlock");
    let fixture = approval_fixture();
    let approver = fixture["hubApprover"].as_str().expect("approver actor");

    let root = semio_os_store_test_support::tempdir().expect("tempdir");
    let (first_dir, second_dir) = (root.path().join("first"), root.path().join("second"));
    std::fs::create_dir_all(&first_dir).expect("folder");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let author = |path: std::path::PathBuf, name: &str| {
        let workspace = std::sync::Arc::new(history_test_workspace(path, name));
        let actions = std::sync::Arc::new(ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(workspace.open_routing_channel())), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".to_string(), version: "0".to_string() }));
        workspace.bind_root_action_adapter(actions.clone());
        let principal = AgentPrincipal::from_scope_names(name.to_string(), "history test", &["artifacts.write".to_string()], None);
        (workspace, actions, principal, SessionHandle::new(name))
    };
    let run = |who: &(std::sync::Arc<HeadlessWorkspace>, std::sync::Arc<ActionAdapter>, AgentPrincipal, SessionHandle), input: serde_json::Value, txn_id: &str| {
        let exchange = |command: AppCommand| who.1.artifact_exchange(&who.2, &who.3, "history-approved", command, &scope, now_ms()).expect("guest exchange");
        let AppFrame::Emit { ops, .. } = exchange(AppCommand::PureCommand { capability_id: add.clone(), input, view_state: None }) else { panic!("the verb previews operations") };
        exchange(AppCommand::TransactionPrepare { txn_id: txn_id.to_string(), ops, origin: MutationOrigin::Agent { principal: who.3.to_string(), invocation_id: txn_id.to_string() } });
        exchange(AppCommand::TransactionCommit { txn_id: txn_id.to_string() });
    };

    let first = author(first_dir.clone(), "agent:history-a");
    let kind = first.0.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
    first.0.create_plugin_artifact("history-approved", &kind, None, &scope).expect("create");
    run(&first, serde_json::json!({ "kind": "text", "x": 40, "y": 40 }), "add-1");
    copy_folder(&first_dir, &second_dir);
    let second = author(second_dir, "agent:history-b");
    run(&second, serde_json::json!({ "kind": "text", "x": 80, "y": 40 }), "approved-1");
    let (_, spr) = second.0.read_artifact_bytes("history-approved").expect("read").expect("pair");
    let log = semio_framework_async::block_on(store::os_spr::decode_history(&spr, &store::os_spr::DecodeOptions::default())).expect("history");
    let edit = log.edits.iter().filter(|edit| edit.actor.as_deref() == Some("agent:agent:history-b@folder")).last().expect("the other replica's edit");

    let mut tools = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
    semio_os_mcp_tools_gateway::history::register_history_tools(&mut tools, Some(first.0.clone()), first.1.clone(), first.2.clone(), first.3.clone(), now_ms);
    let call = |name: &str, arguments: serde_json::Value| tools.call(name, arguments).expect("answers").structured_content.expect("typed result");
    let before = call("history_get", serde_json::json!({ "artifactRef": "history-approved" }));
    let batch = store::os_store::backbone::BackboneMessage::from_envelopes(std::slice::from_ref(&relay_envelope(&log, edit, approver))).encode_op().expect("backbone batch");
    first.0.plugin_artifact_binding("history-approved").expect("bound").relay.deliver(HubInbound::Backbone(batch));
    call("artifact_state", serde_json::json!({ "artifactRef": "history-approved", "facets": ["document"] }));
    let after = call("history_get", serde_json::json!({ "artifactRef": "history-approved" }));
    assert_eq!(after["totalEntries"].as_u64(), before["totalEntries"].as_u64().map(|total| total + 1), "{after}");
    assert!(after["untrusted"]["content"]["entries"].as_array().expect("entries").iter().any(|entry| entry["author"] == approver), "{after}");
}
