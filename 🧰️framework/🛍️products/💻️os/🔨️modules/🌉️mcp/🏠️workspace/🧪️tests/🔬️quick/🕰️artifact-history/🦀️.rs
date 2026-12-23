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

/// 📌️ The head a history verb is decided on.
fn head(workspace: &HeadlessWorkspace, caller: &semio_os_mcp_workspace::artifact_history::HistoryCaller<'_>, artifact_id: &str) -> semio_os_mcp_foundation::reports::RevisionStamp {
    serde_json::from_value(workspace.artifact_history(caller, artifact_id, None, None).expect("head")["revision"].clone()).expect("revision stamp")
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
    workspace.apply_artifact_history(&caller, "history-r", "commitCheckpoint", serde_json::json!({}), Some(&head(&workspace, &caller, "history-r"))).expect("checkpoint");
    workspace.apply_probe_mutation("history-r", serde_json::json!({ "n": 2 }).into()).await.expect("second edit");
    let document = |at: Option<serde_json::Value>| {
        workspace.artifact_state(&caller, "history-r", &["document".to_string()], at.as_ref(), None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"]["value"]["json"].clone()
    };
    let checkpoint = workspace.artifact_history(&caller, "history-r", None, None).expect("history")["untrusted"]["content"]["checkpoints"][0]["id"].clone();
    assert_eq!(document(Some(serde_json::json!({ "editOrdinal": 1 }))), serde_json::json!({ "n": 1 }));
    assert_eq!(document(Some(serde_json::json!({ "checkpointId": checkpoint }))), serde_json::json!({ "n": 1 }));
    assert_eq!(document(None), serde_json::json!({ "n": 2 }), "a past read leaves the head alone");
    let entry = workspace.artifact_history(&caller, "history-r", None, None).expect("history")["untrusted"]["content"]["entries"][0]["editId"].clone();
    let restore = || workspace.apply_artifact_history(&caller, "history-r", "restore", serde_json::json!({ "editId": entry }), Some(&head(&workspace, &caller, "history-r"))).expect("restore");
    assert_eq!(restore()["reason"]["code"], "entry-still-applied");
    workspace.apply_artifact_history(&caller, "history-r", "undo", serde_json::json!({}), Some(&head(&workspace, &caller, "history-r"))).expect("undo");
    workspace.apply_probe_mutation("history-r", serde_json::json!({ "n": 3 }).into()).await.expect("an edit that clears redo");
    let restored = restore();
    assert_eq!(restored["changed"], true, "{restored}");
    assert_eq!(restore()["reason"]["code"], "entry-already-restored", "restoring twice would apply the operations twice");
    assert_eq!(document(None), serde_json::json!({ "n": 2 }));
}

/// 🔁️ Retrying a history verb never runs it twice: the head it names has moved, or its key replays the first answer.
#[tokio::test(flavor = "multi_thread")]
async fn a_retried_history_verb_runs_once() {
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = std::sync::Arc::new(folder_test_workspace(dir.path().to_path_buf(), Vec::new()));
    workspace.ensure_probe_artifact("history-i", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    workspace.apply_probe_mutation("history-i", serde_json::json!({ "n": 2 }).into()).await.expect("second edit");
    let actions = std::sync::Arc::new(semio_os_mcp_dispatch::actions::ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Unbound(semio_os_mcp_port::channel_port::UnboundArtifactChannel)), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.read".to_string(), "artifacts.write".to_string()], None);
    let mut registry = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
    semio_os_mcp_tools_gateway::history::register_history_tools(&mut registry, Some(workspace), actions, principal, SessionHandle::new("history-retry"), now_ms);
    let call = |tool: &str, arguments: serde_json::Value| registry.call(tool, arguments).expect("answers").structured_content.expect("typed result");
    let read = || call("history_get", serde_json::json!({ "artifactRef": "history-i" }));
    let apply = |verb: &str, extra: serde_json::Value| {
        let mut arguments = extra;
        arguments["artifactRef"] = serde_json::json!("history-i");
        arguments["verb"] = serde_json::json!(verb);
        call("history_apply", arguments)
    };
    assert_eq!(apply("undo", serde_json::json!({}))["details"]["reason"], "expectedRevisionRequired");
    let decided = read()["revision"].clone();
    assert_eq!(apply("undo", serde_json::json!({ "expectedRevision": decided }))["changed"], true);
    assert_eq!(apply("undo", serde_json::json!({ "expectedRevision": decided }))["code"], "REVISION_CONFLICT");
    let head = read()["revision"].clone();
    assert_eq!(apply("commitCheckpoint", serde_json::json!({ "expectedRevision": head }))["details"]["reason"], "idempotencyKeyRequired");
    let checkpoint = serde_json::json!({ "expectedRevision": head, "idempotencyKey": "checkpoint-1" });
    let first = apply("commitCheckpoint", checkpoint.clone());
    assert_eq!(apply("commitCheckpoint", checkpoint), first);
    assert_eq!(read()["untrusted"]["content"]["checkpoints"].as_array().map(Vec::len), Some(1));
    assert_eq!(apply("commitCheckpoint", serde_json::json!({ "expectedRevision": head, "idempotencyKey": "checkpoint-1", "message": "other" }))["details"]["reason"], "idempotencyKeyReused");
}

/// 📄️ A page cursor names an entry, so an edit arriving between two pages neither repeats nor skips a row.
#[tokio::test(flavor = "multi_thread")]
async fn history_pages_stay_stable_while_edits_arrive() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-pages");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let workspace = folder_test_workspace(dir.path().to_path_buf(), Vec::new());
    workspace.ensure_probe_artifact("history-q", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    for n in 2..4 {
        workspace.apply_probe_mutation("history-q", serde_json::json!({ "n": n }).into()).await.expect("edit");
    }
    let page = |cursor: Option<&str>| workspace.artifact_history(&caller, "history-q", cursor, Some(2)).expect("page");
    let rows = |page: &serde_json::Value| page["untrusted"]["content"]["entries"].as_array().unwrap().iter().map(|entry| entry["entrySeq"].as_u64().unwrap()).collect::<Vec<_>>();
    let first = page(None);
    workspace.apply_probe_mutation("history-q", serde_json::json!({ "n": 9 }).into()).await.expect("an edit between pages");
    let second = page(first["nextCursor"].as_str());
    let (first, second) = (rows(&first), rows(&second));
    assert!(second.iter().all(|seq| *seq < first[1]) && second.first() == Some(&(first[1] - 1)), "{first:?} then {second:?}");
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
        let report = workspace.apply_artifact_history(&caller, "history-a", verb, args, Some(&head(&workspace, &caller, "history-a"))).unwrap_or_else(|error| panic!("{verb}: {error:?}"));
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
            let applied = workspace.apply_artifact_history(&caller, "history-b", verb, serde_json::Value::Object(args), Some(&head(&workspace, &caller, "history-b")));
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
    let content = history()["untrusted"]["content"].clone();
    let verbs: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/history-verbs.json")).expect("fixture");
    for source in verbs["argumentSources"].as_array().expect("argument sources") {
        let (list, member) = (source["list"].as_str().unwrap(), source["member"].as_str().unwrap());
        let value = content[list].as_array().expect("list").iter().find_map(|row| row.get(member).filter(|value| !value.is_null())).unwrap_or_else(|| panic!("history_get answers no {source}: {content}"));
        let args = serde_json::Value::Object([(source["argument"].as_str().unwrap().to_string(), value.clone())].into_iter().collect());
        assert!(semio_os_mcp_workspace::artifact_history::validate_history_verb(source["verb"].as_str().unwrap(), &args).is_ok(), "{source}: {args}");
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
    let definition = semio_os_mcp_capabilities::capability_declarations::history_capabilities().into_iter().find(|definition| definition.id.as_str() == "conflict.resolve").expect("declared");
    let call = |arguments: &serde_json::Value, handle: Option<&str>| {
        let mut arguments = arguments.clone();
        if let Some(handle) = handle {
            arguments["approvalHandle"] = serde_json::json!(handle);
        }
        match semio_os_mcp_tools_gateway::history::approve_discard(&actions, &principal, &session, &definition, &arguments, now_ms()) {
            Ok(()) => serde_json::json!({ "code": null }),
            Err(error) => error.to_tool_error_payload(),
        }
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
    assert_eq!(admitted["code"], serde_json::Value::Null, "the approval of exactly this call passes: {admitted}");
}

/// 🚧️ A discard that could not be carried out is refused before any human is asked about it.
#[tokio::test(flavor = "multi_thread")]
async fn an_impossible_discard_asks_nobody() {
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = std::sync::Arc::new(folder_test_workspace(dir.path().to_path_buf(), Vec::new()));
    workspace.ensure_probe_artifact("history-p", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let actions = std::sync::Arc::new(semio_os_mcp_dispatch::actions::ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Unbound(semio_os_mcp_port::channel_port::UnboundArtifactChannel)), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let call = |workspace: Option<std::sync::Arc<HeadlessWorkspace>>, arguments: serde_json::Value| {
        let mut registry = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
        semio_os_mcp_tools_gateway::history::register_history_tools(&mut registry, workspace, actions.clone(), principal.clone(), SessionHandle::new("history-impossible"), now_ms);
        registry.call("conflict_resolve", arguments).expect("answers").structured_content.expect("typed result")["code"].clone()
    };
    let discard = |artifact: &str| serde_json::json!({ "artifactRef": artifact, "conflictId": "c1", "resolution": "discard" });
    assert_eq!(call(None, discard("history-p")), "PLUGIN_UNAVAILABLE");
    assert_eq!(call(Some(workspace.clone()), discard("history-absent")), "NOT_FOUND");
    assert_eq!(call(Some(workspace.clone()), discard("history-p")), "PRECONDITION_FAILED");
    assert_eq!(call(Some(workspace), serde_json::json!({ "artifactRef": "history-p", "resolution": "discard" })), "INPUT_INVALID");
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
    workspace.apply_artifact_history(&caller, "history-d", "commitCheckpoint", serde_json::json!({}), Some(&head(&workspace, &caller, "history-d"))).expect("checkpoint");
    workspace.apply_probe_mutation("history-d", serde_json::json!({ "n": 2 }).into()).await.expect("later edit");
    workspace.apply_artifact_history(&caller, "history-d", "commitCheckpoint", serde_json::json!({}), Some(&head(&workspace, &caller, "history-d"))).expect("checkpoint");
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
        workspace.apply_artifact_history(&caller, "history-d", row["verb"].as_str().unwrap(), bind(&row["arguments"]), Some(&head(&workspace, &caller, "history-d"))).expect("verb");
        assert_eq!(read()["totalEntries"], entries, "no entry disappears: {row}");
        workspace.apply_artifact_history(&caller, "history-d", row["back"].as_str().unwrap(), bind(&row["backArguments"]), Some(&head(&workspace, &caller, "history-d"))).expect("way back");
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
    let other = "agent:history-b@folder";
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
        who.0.apply_artifact_history(&caller, "history-actor", "undo", serde_json::json!({}), Some(&head(&who.0, &caller, "history-actor"))).expect("undo answers")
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

/// 🏃️ History verbs are jobs the guest spawns: the headless host runs them, so each verb changes the real `note` document
/// it was asked to change, and a cancelled call cancels its job.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn history_verbs_run_as_guest_jobs_on_a_real_document() {
    use semio_os_mcp_dispatch::actions::ActionAdapter;
    use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
    use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
    use semio_os_mcp_port::channel_port::MutationOrigin;

    let add = semio_os_mcp_capabilities::core_capabilities::build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock")).expect("`note` publishes addBlock");
    let root = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = std::sync::Arc::new(history_test_workspace(root.path().to_path_buf(), "agent:history-j"));
    let actions = std::sync::Arc::new(ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(workspace.open_routing_channel())), std::sync::Arc::new(HandleTable::new()), std::sync::Arc::new(IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
    workspace.bind_root_action_adapter(actions.clone());
    let principal = AgentPrincipal::from_scope_names("agent:history-j".to_string(), "history test", &["artifacts.write".to_string()], None);
    let handle = SessionHandle::new("history-jobs");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &handle, scope: &scope, now_ms: now_ms() };
    let kind = workspace.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
    workspace.create_plugin_artifact("history-jobs", &kind, None, &scope).expect("create");
    for y in [20, 60] {
        let exchange = |command: AppCommand| actions.artifact_exchange(&principal, &handle, "history-jobs", command, &scope, now_ms()).expect("guest exchange");
        let AppFrame::Emit { ops, .. } = exchange(AppCommand::PureCommand { capability_id: add.clone(), input: serde_json::json!({ "kind": "text", "x": 40, "y": y }), view_state: None }) else { panic!("the verb previews operations") };
        let txn_id = format!("add-{y}");
        exchange(AppCommand::TransactionPrepare { txn_id: txn_id.clone(), ops, origin: MutationOrigin::Agent { principal: handle.to_string(), invocation_id: txn_id.clone() } });
        exchange(AppCommand::TransactionCommit { txn_id });
    }
    let apply = |verb: &str, args: serde_json::Value| {
        let report = workspace.apply_artifact_history(&caller, "history-jobs", verb, args, Some(&head(&workspace, &caller, "history-jobs"))).unwrap_or_else(|error| panic!("{verb}: {error:?}"));
        assert_eq!(report["changed"], true, "{verb}: {report}");
    };
    let history = || workspace.artifact_history(&caller, "history-jobs", None, None).expect("history");
    apply("undo", serde_json::json!({}));
    apply("redo", serde_json::json!({}));
    apply("commitCheckpoint", serde_json::json!({ "message": "two blocks" }));
    let checkpoint = history()["untrusted"]["content"]["checkpoints"][0]["id"].clone();
    apply("createAlternative", serde_json::json!({ "name": "branch" }));
    let branch = history()["activeAlternativeId"].clone();
    apply("undo", serde_json::json!({}));
    apply("checkoutCheckpoint", serde_json::json!({ "checkpointId": checkpoint }));
    let trunk = history()["untrusted"]["content"]["alternatives"].as_array().expect("alternatives").iter().find(|alternative| alternative["trunk"] == true).expect("trunk")["id"].clone();
    apply("switchAlternative", serde_json::json!({ "alternativeId": trunk }));
    apply("switchAlternative", serde_json::json!({ "alternativeId": branch }));
    let cancelled = semio_os_mcp_port::channel_port::ActivationScope::detached().with_cancel_check(|| true);
    let error = actions.artifact_exchange(&principal, &handle, "history-jobs", AppCommand::HistoryVerb { verb: "undo".into(), args: serde_json::json!({}) }, &cancelled, now_ms()).expect_err("a cancelled job");
    assert_eq!(error.code, GatewayErrorCode::Cancelled);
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
    workspace.apply_artifact_history(&caller, "history-p", "commitCheckpoint", serde_json::json!({}), Some(&head(&workspace, &caller, "history-p"))).expect("checkpoint");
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
    workspace.apply_artifact_history(&caller, "history-p", "undo", serde_json::json!({}), Some(&head(&workspace, &caller, "history-p"))).expect("leave the checkpoint's line");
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
    let edit = log.edits.iter().filter(|edit| edit.actor.as_deref() == Some("agent:history-b@folder")).last().expect("the other replica's edit");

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

/// 📥️ A whole-document load keeps the earlier history behind one record: undoing the load brings the earlier document and
/// its checkpoints back, redoing it shows the loaded one again.
#[tokio::test(flavor = "multi_thread")]
async fn checkpoints_from_before_a_load_return_with_the_undone_load() {
    use semio_os_kernel::os_spr::{ActorId, DocumentArchivePack, HybridLogicalTimestamp};
    use semio_os_kernel::os_store::text_format::{keep_replaced_document, restore_kept_document};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/history-load.json")).expect("fixture");
    let principal = AgentPrincipal::from_scope_names("agent:test".to_string(), "history test", &["artifacts.write".to_string()], None);
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-load");
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
    let earlier = semio_os_store_test_support::tempdir().expect("tempdir");
    let incoming = semio_os_store_test_support::tempdir().expect("tempdir");
    let storage = |path: &std::path::Path| semio_os_kernel::sync::FolderEventLogStorage::new(path.to_path_buf());
    let workspace = history_test_workspace(earlier.path().to_path_buf(), "agent:test");
    workspace.ensure_probe_artifact("history-l", serde_json::json!({ "n": fixture["checkpointed"] }).into()).await.expect("seed");
    workspace.apply_artifact_history(&caller, "history-l", "commitCheckpoint", serde_json::json!({}), Some(&head(&workspace, &caller, "history-l"))).expect("checkpoint");
    workspace.apply_probe_mutation("history-l", serde_json::json!({ "n": fixture["replaced"] }).into()).await.expect("edit");
    let checkpoint = workspace.artifact_history(&caller, "history-l", None, None).expect("history")["untrusted"]["content"]["checkpoints"][0]["id"].clone();
    drop(workspace);
    let workspace = history_test_workspace(incoming.path().to_path_buf(), "agent:test");
    workspace.ensure_probe_artifact("history-l", serde_json::json!({ "n": fixture["loaded"] }).into()).await.expect("loaded document");
    drop(workspace);
    let pair = |path: std::path::PathBuf| async move {
        let (parent_pack, parent_spr) = storage(&path).read("history-l").await.expect("read").expect("stored pair");
        DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }
    };
    let current = pair(earlier.path().to_path_buf()).await;
    let loaded = pair(incoming.path().to_path_buf()).await;
    let actor = ActorId("agent:test".into());
    let mut document = current.clone();
    for (step, row) in fixture["steps"].as_array().expect("steps").iter().enumerate() {
        let at = HybridLogicalTimestamp::new(1, step as u64 + 1);
        document = match row["verb"].as_str().expect("verb") {
            "load" => keep_replaced_document(loaded.clone(), &document, &actor, at).await.expect("keep the replaced document"),
            verb => restore_kept_document(&document, verb == "redo", &actor, at).await.expect("restore").expect("a load record").archive,
        };
        storage(earlier.path()).write("history-l", PROBE_SCHEMA, &document.parent_pack, &document.parent_spr).await.expect("save");
        let workspace = history_test_workspace(earlier.path().to_path_buf(), "agent:test");
        let history = workspace.artifact_history(&caller, "history-l", None, None).expect("history");
        let read = |at: Option<serde_json::Value>| {
            workspace.artifact_state(&caller, "history-l", &["document".to_string()], at.as_ref(), None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"]["value"]["json"].clone()
        };
        assert_eq!(read(None), serde_json::json!({ "n": row["n"] }), "{row}");
        let checkpoints = history["untrusted"]["content"]["checkpoints"].as_array().expect("checkpoints");
        assert_eq!(checkpoints.len() as u64, row["checkpoints"].as_u64().expect("count"), "{row}: {history}");
        if let Some(found) = checkpoints.first() {
            assert_eq!(found["id"], checkpoint, "{row}");
            assert_eq!(read(Some(serde_json::json!({ "checkpointId": checkpoint }))), serde_json::json!({ "n": fixture["checkpointed"] }), "{row}");
        }
        assert!(history["untrusted"]["content"]["transitions"].as_array().expect("transitions").iter().any(|transition| transition["kind"] == "load"), "{row}: {history}");
    }
}

/// 📇️ A real `note` document on a folder, edited through the channel whose head courier the law observes.
struct HeadLaw {
    _root: semio_os_store_test_support::TempDir,
    workspace: std::sync::Arc<HeadlessWorkspace>,
    actions: std::sync::Arc<semio_os_mcp_dispatch::actions::ActionAdapter>,
    probe: std::sync::Arc<semio_os_mcp_routing::routing_and_shell_routed::HeadProbe>,
    principal: AgentPrincipal,
    session: semio_os_mcp_foundation::handles::SessionHandle,
}

impl HeadLaw {
    const ARTIFACT: &str = "head-law";

    fn open() -> Self {
        use semio_os_mcp_foundation::audit::ClientInfo;
        let root = semio_os_store_test_support::tempdir().expect("tempdir");
        let workspace = std::sync::Arc::new(history_test_workspace(root.path().to_path_buf(), "agent:history-h"));
        let channel = workspace.open_routing_channel();
        let probe = channel.head_probe();
        let actions = std::sync::Arc::new(semio_os_mcp_dispatch::actions::ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(channel)), std::sync::Arc::new(semio_os_mcp_foundation::handles::HandleTable::new()), std::sync::Arc::new(semio_os_mcp_foundation::handles::IdempotencyStore::new()), std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
        workspace.bind_root_action_adapter(actions.clone());
        let kind = workspace.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
        workspace.create_plugin_artifact(Self::ARTIFACT, &kind, None, &semio_os_mcp_port::channel_port::ActivationScope::detached()).expect("create");
        let principal = AgentPrincipal::from_scope_names("agent:history-h".to_string(), "history test", &["artifacts.write".to_string()], None);
        Self { _root: root, workspace, actions, probe, principal, session: semio_os_mcp_foundation::handles::SessionHandle::new("history-head") }
    }

    fn exchange(&self, command: AppCommand) -> AppFrame {
        self.actions.artifact_exchange(&self.principal, &self.session, Self::ARTIFACT, command, &semio_os_mcp_port::channel_port::ActivationScope::detached(), now_ms()).expect("guest exchange")
    }

    fn prepare(&self, y: u64) -> semio_os_mcp_port::channel_port::PreparedOps {
        let add = semio_os_mcp_capabilities::core_capabilities::build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock")).expect("`note` publishes addBlock");
        let AppFrame::Emit { ops, .. } = self.exchange(AppCommand::PureCommand { capability_id: add, input: serde_json::json!({ "kind": "text", "x": 40, "y": y }), view_state: None }) else { panic!("the verb previews operations") };
        ops
    }

    fn commit(&self, ops: semio_os_mcp_port::channel_port::PreparedOps, txn_id: &str) {
        let origin = semio_os_mcp_port::channel_port::MutationOrigin::Agent { principal: self.session.to_string(), invocation_id: txn_id.to_string() };
        self.exchange(AppCommand::TransactionPrepare { txn_id: txn_id.to_string(), ops, origin });
        self.exchange(AppCommand::TransactionCommit { txn_id: txn_id.to_string() });
    }

    fn state(&self) -> (serde_json::Value, serde_json::Value, serde_json::Value) {
        let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
        let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &self.principal, session: &self.session, scope: &scope, now_ms: now_ms() };
        let history = self.workspace.artifact_history(&caller, Self::ARTIFACT, None, None).expect("history");
        let state = self.workspace.artifact_state(&caller, Self::ARTIFACT, &["document".to_string()], None, None, None, |_, _| {}).expect("state");
        (history["revision"].clone(), history["untrusted"]["content"]["entries"].clone(), state["untrusted"]["content"]["facets"]["document"].clone())
    }

    fn until(&self, what: &str, reached: impl Fn(&Self) -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !reached(self) {
            assert!(std::time::Instant::now() < deadline, "never {what}: {} reads, {} drops", self.probe.reads(), self.probe.drops());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    fn stays_quiet(&self) {
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}

/// 🪤️ A guest that traps inside the background head read loses nothing: the document and its history stay those of the last
/// acknowledged edit, the guest is replaced once, the same content is not read again, and the next edit works and may be read.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_trap_in_the_background_head_read_loses_nothing() {
    let law = HeadLaw::open();
    law.probe.trap_next_reads(1);
    law.commit(law.prepare(20), "head-first");
    let acknowledged = law.state();
    law.until("trapped", |law| law.probe.drops() == 1);
    assert_eq!(law.state(), acknowledged);
    law.stays_quiet();
    assert_eq!((law.probe.reads(), law.probe.drops()), (1, 1), "the same content is not read again, and one guest was replaced");
    law.commit(law.prepare(60), "head-second");
    assert_eq!(law.state().1.as_array().map(Vec::len), acknowledged.1.as_array().map(|entries| entries.len() + 1));
    law.until("read the newer content", |law| law.probe.reads() == 2);
    assert_eq!(law.probe.drops(), 1);
}

/// 🚧️ No head read starts while a prepared action is pending, however long the gateway stays quiet; it starts once none is.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn no_head_is_read_while_an_action_is_prepared() {
    let law = HeadLaw::open();
    let pending = law.prepare(100);
    law.commit(law.prepare(20), "head-committed");
    law.stays_quiet();
    assert_eq!(law.probe.reads(), 0);
    law.commit(pending, "head-pending");
    law.until("read the head", |law| law.probe.reads() >= 1);
}

/// ✂️ Cancelling a call at any point of its prepare or its commit leaves a document the next edit works on, and nothing of the
/// cancelled call in the guest that serves it.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn an_edit_after_a_cancelled_call_works_at_every_cancel_point() {
    let law = HeadLaw::open();
    let mut expected = 0;
    for (round, milliseconds) in [0_u64, 50, 200, 1_000, 3_000, 8_000].into_iter().enumerate() {
        for cancel_commit in [false, true] {
            let token = semio_framework_async::CancelToken::root_now();
            let scope = semio_os_mcp_port::channel_port::ActivationScope::new(token.clone(), |_, _| {});
            let ops = cancel_commit.then(|| law.prepare(20 * round as u64));
            let canceller = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(milliseconds));
                token.cancel_now();
            });
            let txn_id = format!("cancelled-{round}-{cancel_commit}");
            let run = |command: AppCommand| law.actions.artifact_exchange(&law.principal, &law.session, HeadLaw::ARTIFACT, command, &scope, now_ms());
            let outcome = match ops {
                Some(ops) => {
                    let origin = semio_os_mcp_port::channel_port::MutationOrigin::Agent { principal: law.session.to_string(), invocation_id: txn_id.clone() };
                    run(AppCommand::TransactionPrepare { txn_id: txn_id.clone(), ops, origin }).and_then(|_| run(AppCommand::TransactionCommit { txn_id: txn_id.clone() }))
                }
                None => {
                    let add = semio_os_mcp_capabilities::core_capabilities::build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock")).expect("`note` publishes addBlock");
                    run(AppCommand::PureCommand { capability_id: add, input: serde_json::json!({ "kind": "text", "x": 1, "y": 1 }), view_state: None })
                }
            };
            canceller.join().expect("canceller");
            expected += usize::from(cancel_commit && outcome.is_ok());
            let held = law.state().1.as_array().map(Vec::len).expect("entries");
            assert!(held == expected || (cancel_commit && held == expected + 1), "a cancelled call adds its own edit or nothing: {held} entries, {expected} acknowledged");
            expected = held;
            law.commit(law.prepare(10 + round as u64), &format!("after-{round}-{cancel_commit}"));
            expected += 1;
            assert_eq!(law.state().1.as_array().map(Vec::len), Some(expected), "the edit after a cancel at {milliseconds} ms");
        }
    }
}

/// 🔚️ However a command ends (refused, cancelled before or during its run, out of time, or its guest trapped and dropped), the
/// next command works, on the same document and on another one. `SEMIO_END_ROUNDS` sets the rounds of each ending, 100 by default.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn every_end_of_a_command_leaves_the_channel_usable() {
    use semio_os_mcp_port::channel_port::ActivationScope;
    let rounds: usize = std::env::var("SEMIO_END_ROUNDS").ok().and_then(|value| value.parse().ok()).unwrap_or(100);
    let law = HeadLaw::open();
    let kind = law.workspace.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
    law.workspace.create_plugin_artifact("end-other", &kind, None, &ActivationScope::detached()).expect("a second document");
    let read = |artifact: &str, scope: &ActivationScope| law.actions.artifact_exchange(&law.principal, &law.session, artifact, AppCommand::ReadHistoryPatch, scope, now_ms());
    for ending in ["refused", "cancelled-before", "cancelled-during", "out-of-time", "trapped-and-dropped"] {
        for round in 0..rounds {
            match ending {
                "refused" => {
                    law.actions.artifact_exchange(&law.principal, &law.session, HeadLaw::ARTIFACT, AppCommand::TransactionCommit { txn_id: format!("unknown-{round}") }, &ActivationScope::detached(), now_ms()).expect_err("an unknown transaction");
                }
                "cancelled-before" | "cancelled-during" => {
                    let token = semio_framework_async::CancelToken::root_now();
                    let scope = ActivationScope::new(token.clone(), |_, _| {});
                    let delay = std::time::Duration::from_millis(if ending == "cancelled-before" { 0 } else { 1 + (round % 40) as u64 * 5 });
                    if delay.is_zero() {
                        token.cancel_now();
                    }
                    let canceller = std::thread::spawn(move || {
                        std::thread::sleep(delay);
                        token.cancel_now();
                    });
                    let _ = read(HeadLaw::ARTIFACT, &scope);
                    canceller.join().expect("canceller");
                }
                "out-of-time" => {
                    let _ = read(HeadLaw::ARTIFACT, &ActivationScope::detached().with_deadline(std::time::Instant::now() + std::time::Duration::from_millis(1)));
                }
                _ => {
                    let drops = law.probe.drops();
                    law.probe.trap_next_reads(1);
                    law.commit(law.prepare(20 + round as u64), &format!("trap-{round}"));
                    law.until("trapped", |law| law.probe.drops() > drops);
                }
            }
            for artifact in [HeadLaw::ARTIFACT, "end-other"] {
                read(artifact, &ActivationScope::detached()).unwrap_or_else(|error| panic!("{ending} round {round}: `{artifact}` stopped answering: {error:?}"));
            }
        }
    }
}

