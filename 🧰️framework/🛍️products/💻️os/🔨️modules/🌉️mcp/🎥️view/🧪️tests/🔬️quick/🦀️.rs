//! 🔬️ The view session laws over the language-agnostic fixture, with the JSON Schema validator as the oracle of the tool shapes.

use crate::view::session::{apply_view_change, default_view, page_verbs};
use semio_os_mcp_schema::schema::{compile_validator, validate, view_apply_input_schema, view_apply_output_schema, view_get_input_schema, view_get_output_schema};
use serde_json::{Value, json};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/view-session.json")).expect("fixture")
}

fn accepts(schema: Value, instance: &Value) -> bool {
    validate(&compile_validator(&schema).expect("schema compiles"), instance).is_ok()
}

#[test]
fn the_default_view_is_the_one_a_shell_opens_first_and_a_real_view_model() {
    let fixture = fixture();
    let view = default_view(&fixture["app"], "de", "native");
    assert_eq!(view, fixture["defaultView"]);
    serde_json::from_value::<semio_os_mcp_port::channel_port::OwnedViewModel>(view).expect("the default view decodes as a view model");
}

#[test]
fn host_owned_changes_apply_as_the_fixture_says_or_refuse_whole() {
    let fixture = fixture();
    let view = default_view(&fixture["app"], "de", "native");
    for row in fixture["changes"].as_array().expect("changes") {
        match apply_view_change(&fixture["app"], &view, &row["change"]) {
            Ok((next, changed)) => {
                assert_eq!(json!(changed), row["changed"], "{}", row["id"]);
                for (key, expected) in row["expect"].as_object().expect("expect") {
                    assert_eq!(&next[key], expected, "{} {key}", row["id"]);
                }
            }
            Err(message) => assert!(message.contains(row["error"].as_str().unwrap_or("<no error expected>")), "{}: {message}", row["id"]),
        }
    }
}

#[test]
fn verbs_page_without_silent_truncation() {
    let fixture = fixture();
    let verbs = fixture["verbs"].as_array().expect("verbs");
    for row in fixture["pages"].as_array().expect("pages") {
        let page = page_verbs(verbs, row["query"].as_str(), row["cursor"].as_str(), usize::try_from(row["limit"].as_u64().expect("limit")).expect("limit"));
        let ids: Vec<&Value> = page["items"].as_array().expect("items").iter().map(|verb| &verb["verbId"]).collect();
        assert_eq!(json!(ids), row["items"], "{}", row["id"]);
        assert_eq!((&page["total"], &page["nextCursor"]), (&row["total"], &row["nextCursor"]), "{}", row["id"]);
    }
}

#[test]
fn the_tool_shapes_accept_what_the_tools_take_and_answer() {
    assert!(accepts(view_get_input_schema(), &json!({ "artifactRef": "doc", "locale": "en", "facets": ["selection", "verbs"], "cursor": "50", "limit": 200 })));
    assert!(!accepts(view_get_input_schema(), &json!({ "artifactRef": "doc" })), "no default language");
    assert!(!accepts(view_get_input_schema(), &json!({ "artifactRef": "doc", "locale": "en", "limit": 201 })));
    assert!(accepts(view_apply_input_schema(), &json!({ "artifactRef": "doc", "locale": "de", "tool": null, "verbId": "a.b.c", "input": {} })));
    assert!(!accepts(view_apply_input_schema(), &json!({ "artifactRef": "doc", "locale": "de", "selection": [] })));
    assert!(accepts(view_get_output_schema(), &json!({ "artifactRef": "doc", "pluginId": "p", "appId": "a", "session": "headless", "verbs": page_verbs(&[], None, None, 1) })));
    assert!(accepts(view_apply_output_schema(), &json!({ "artifactRef": "doc", "session": "attached", "view": {}, "changed": ["tool"], "audience": null, "invocation": null })));
}

/// 🔐️ The person's live session is read only with `shell.observe` and changed only with `shell.control`.
#[test]
fn the_live_session_needs_the_shell_scope_of_what_the_call_does() {
    let slot: semio_os_mcp_bridge::shell_command_dispatch::BridgeSlot = Default::default();
    let handle = std::sync::Arc::new(semio_os_mcp_bridge::session::BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (connection, _outbox) = handle.register();
    handle.record_hello(connection, semio_os_mcp_bridge_codec::bridge::BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    handle.record(connection, semio_os_mcp_bridge_codec::bridge::ShellToGateway::Instances { entries: vec![semio_os_mcp_bridge_codec::bridge::BridgeInstanceRef { plugin_id: "note".into(), app_id: "note".into(), instance_id: "i1".into(), artifact_ref: "a".into(), window_ids: vec!["w1".into()] }] });
    let principal = |scopes: &[&str]| semio_os_mcp_port::policy::AgentPrincipal::from_scope_names("agent:test", "test", &scopes.iter().map(|scope| scope.to_string()).collect::<Vec<_>>(), None);
    let attached = |scopes: &[&str], applies: bool, arguments: Value| crate::view::attached_session(Some(&slot), &principal(scopes), applies, &arguments).map(|session| session.is_some()).map_err(|error| error.code);
    let read = json!({ "artifactRef": "a" });
    assert_eq!(attached(&["artifacts.write"], true, read.clone()), Ok(false));
    assert_eq!(attached(&["artifacts.write", "shell.observe"], true, read.clone()), Ok(false));
    assert_eq!(attached(&["artifacts.write", "shell.control"], true, read.clone()), Ok(true));
    assert_eq!(attached(&["artifacts.read"], false, read.clone()), Ok(false));
    assert_eq!(attached(&["artifacts.read", "shell.observe"], false, read), Ok(true));
    assert_eq!(attached(&["artifacts.read"], false, json!({ "artifactRef": "a", "instanceId": "i1" })), Err(semio_os_mcp_foundation::errors::GatewayErrorCode::PermissionDenied));
}

/// 🚶️ Every verb `view_get` publishes is one `view_apply` can run: the resolver of the selected view session admits each.
#[test]
fn every_published_verb_is_admitted_by_the_resolver_view_apply_runs_through() {
    use semio_os_mcp_routing::routing_and_shell_routed::{AppRoute, admit_target_run};
    let source = semio_os_mcp_capabilities::source_builders::note_and_cad_source();
    let mut walked = 0;
    for descriptor in &source.descriptors {
        let mut descriptor = descriptor.clone();
        descriptor.manifest = descriptor.manifest.resolved();
        let single = semio_os_mcp_catalog::catalog::CatalogSource { descriptors: vec![descriptor.clone()], os_commands: Vec::new(), shell: Vec::new(), gateway: Vec::new() };
        let catalog = semio_os_mcp_catalog::catalog::compile_with_audiences(&single, semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native, semio_os_mcp_catalog::catalog::ALL_AUDIENCES).expect("compiles");
        for app in &descriptor.manifest.apps {
            let route = AppRoute { plugin_id: descriptor.manifest.plugin_id.clone(), app_id: Some(app.id.clone()) };
            for row in crate::view::verb_rows(&descriptor, app, &catalog, &serde_json::json!("en"), &serde_json::json!("native")).expect("verbs") {
                let verb_id = row["verbId"].as_str().expect("verb id");
                assert_eq!(admit_target_run(&catalog, &route, verb_id).map_err(|fault| fault.message), Ok(()), "{verb_id}");
                walked += 1;
            }
            assert_eq!(admit_target_run(&catalog, &route, "framework.interactionSelect").map_err(|fault| fault.message), Ok(()));
            assert!(admit_target_run(&catalog, &route, "another.plugin.verb").is_err(), "a foreign verb stays refused");
        }
    }
    assert!(walked > 0, "the source publishes no verb to walk");
}

/// ⛩️ A declared view or shell verb runs in the view session and still passes its scope and approval gate; a declared mutation goes to `action_invoke`, which gates it itself.
#[test]
fn every_verb_of_the_view_session_is_gated() {
    for (framework, kind, gated) in [(true, "interaction", true), (true, "mutation", true), (false, "view", true), (false, "shell", true), (false, "interaction", true), (false, "mutation", false)] {
        assert_eq!(crate::view::needs_view_gate(&json!({ "framework": framework, "actionKind": kind })), gated, "framework {framework}, {kind}");
    }
}

#[test]
fn a_pick_the_editor_did_not_keep_is_refused_as_the_fixture_says() {
    let rows: Value = serde_json::from_str(include_str!("../🧫️fixtures/picks.json")).expect("fixture");
    for row in rows.as_array().expect("picks") {
        let dropped = match crate::view::require_kept_pick(&row["input"], &row["selection"]) {
            Ok(()) => json!([]),
            Err(error) => error.details["dropped"].clone(),
        };
        assert_eq!(dropped, row["dropped"], "{}", row["id"]);
    }
}

#[test]
fn only_the_domains_with_positional_ids_are_marked_with_their_revision() {
    let revision = json!({ "artifactId": "a", "headEditId": "e", "cursor": "1" });
    let domain = |id: &str, kind: &str| json!({ "id": id, "hierarchy": { "kind": kind } });
    let marked = crate::view::positional_ids(&json!({ "interactions": [domain("blocks", "topology"), domain("artifact-tree", "uiTree")] }), &revision).expect("marked");
    assert_eq!((&marked["domainIds"], &marked["expectedRevision"]), (&json!(["artifact-tree"]), &revision));
    assert_eq!(crate::view::positional_ids(&json!({ "interactions": [domain("blocks", "topology")] }), &revision), None);
}
