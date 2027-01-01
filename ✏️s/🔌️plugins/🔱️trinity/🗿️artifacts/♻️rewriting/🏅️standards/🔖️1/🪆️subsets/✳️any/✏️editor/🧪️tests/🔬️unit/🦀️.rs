//! 🔬️ App laws of the rewriting editor: the command wire, one undo per gesture, refusals, menus and both languages.

use crate::editor::rewriting::ids::*;
use crate::editor::rewriting::retained_document_commands::{REWRITING_CHILD_EDIT_TOOL_IDS, REWRITING_DOCUMENT_TOOL_IDS};
use crate::editor::rewriting::*;
use crate::standards::v1::subsets::any::schema::model::{REWRITE_RULE_SCHEMA, TRINITY_REWRITING_DIALECT};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule_state;
use protocol::{OpBinary, OpText};
use semio_plugin::artifact_app_laws;
use semio_plugin::{App, ContextMenuRequest, EditorApp, Fault, PluginApp, VcsArtifactApp, ViewModel};
use semio_ui_locale::{Locale, Terminology};

/// 🎫️ See `jack`'s `trinity_jack_manifest_for_tests` doc comment for why this wrapper exists
/// (SDK gap, `artifact_app_laws::new_app_with_registry`'s signature is still `fn(manifest: fn() -> App)`).
fn trinity_rewriting_manifest_for_tests() -> App {
    App { definition: create_rewriting_app(), examples: Vec::new() }
}

semio_plugin::history_edit_acceptance_law!("trinity", TrinityRewritingPlayApp, trinity_rewriting_manifest_for_tests, "../..");
semio_plugin::composed_reload_law!("trinity", TrinityRewritingPlayApp, trinity_rewriting_manifest_for_tests, "../..");
semio_plugin::composed_child_history_law!("trinity", TrinityRewritingPlayApp, trinity_rewriting_manifest_for_tests, [("addWorkingNode", r#"{"kind":"Piece","name":"core","x":0.0,"y":0.0}"#), ("patchNodes", r#"{"nodeIds":["n0"],"field":"name","value":"Renamed core"}"#)]);

fn meta(actor: &str) -> semio_plugin::ActionMeta {
    artifact_app_laws::meta(actor)
}

/// 🕹️ Registry-backed (not the bare `artifact_app_laws::new_app`): `interactionSelect`/`interactionHover`
/// resolve the dispatching app's declared `AppActionRegistry.interactions`, so any test exercising
/// domain "graph" selection needs the real manifest's `.interaction(...)` declaration present.
/// 🔌️ Mounted (`bind_instance_id`): `dispatch_typed` refuses `interactive-job.live-instance` for an
/// unbound app, and the mounted app answers BEFORE its retained typed operation publishes, so a
/// dispatching test settles through `settle(&mut app)` before reading the projection.
/// 🔚 Self-closing: the store's `Drop` demands the terminal-empty witness, so the guard retires the
/// app through the framework's exact close loop (skipped while unwinding).
async fn new_app() -> RewritingTestApp {
    let mut app = new_empty_app().await;
    load_rule_fixture(&mut app.0, app.1.cx()).await;
    app
}

async fn new_empty_app() -> RewritingTestApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = artifact_app_laws::new_app_with_registry_and_members::<EditorApp<TrinityRewritingPlayApp>, semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>(trinity_rewriting_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(REWRITING_TEST_INSTANCE).await;
    RewritingTestApp(app, scope)
}

/// 🧫️ Loads the independently selected composed test input after creating an empty runtime app.
async fn load_rule_fixture(app: &mut VcsArtifactApp<EditorApp<TrinityRewritingPlayApp>, semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>, cx: &mut semio_plugin::StepContext<'_>) {
    let state = fixture_rule_state();
    let files = store::os_store::serialization::ArtifactPackFiles { pack: pack::snapshot::ArtifactPack::encode_pack(&state), spr: store::os_store::text_format::empty_document_spr("rewriting", REWRITE_RULE_SCHEMA).await, ops: String::new() };
    let mut archive = PluginApp::document_load_archive(app, &files).expect("stamp test input");
    let reference = state.working_graph.content.target.clone();
    let owner = store::OwnerRef {
        parent: semio_framework_artifact_reference::ArtifactRef { artifact_id: PluginApp::document_identity(app).expect("runtime identity"), dialect: TRINITY_REWRITING_DIALECT.into() },
        slot: crate::standards::v1::subsets::any::content::WORKING_CHILD_SLOT.into(), child_id: state.working_graph.content.child_id.clone(),
    };
    let pack = crate::standards::v1::subsets::any::content::genesis_working_child_pack(&state, &owner.slot, &owner.child_id).unwrap().unwrap();
    let envelope_pack = store::os_store::text_format::genesis_member_envelope_pack("stdio.semio", &reference, &owner, &pack).await.expect("owned child envelope");
    archive.members.push(protocol::OwnedDocumentMemberPackEntry {
        ordinal: 0,
        reference: protocol::DocumentArchiveArtifactRef { artifact_id: reference.artifact_id, artifact_kind: reference.dialect.artifact_kind, standard: reference.dialect.standard, subset: reference.dialect.subset },
        owner: protocol::DocumentArchiveOwnerRef { parent: protocol::DocumentArchiveArtifactRef { artifact_id: owner.parent.artifact_id, artifact_kind: owner.parent.dialect.artifact_kind, standard: owner.parent.dialect.standard, subset: owner.parent.dialect.subset }, slot: owner.slot, child_id: owner.child_id },
        envelope_pack,
    });
    let operation = artifact_app_laws::LAW_DOCUMENT_LOAD_OPERATION;
    artifact_app_laws::admit_document_archive_load(app, operation, archive, cx).expect("admit composed test input");
    artifact_app_laws::settle_document_archive_load(app, operation, &mut artifact_app_laws::fixture_identity(), cx).await.expect("load composed test input");
}

const REWRITING_TEST_INSTANCE: u32 = 1;

/// ✍️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct RewritingTestApp(pub VcsArtifactApp<EditorApp<TrinityRewritingPlayApp>, semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for RewritingTestApp {
    type Target = VcsArtifactApp<EditorApp<TrinityRewritingPlayApp>, semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for RewritingTestApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for RewritingTestApp {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::content::trinity_mounted_owner_policy(), self.1.cx()).expect("original caller paid app close");
        }
    }
}

/// 📬️ Drives the mounted app's retained typed operation to quiescence — the receipt carries the
/// lanes, effects and events the host would have seen.
async fn settle(app: &mut RewritingTestApp) -> artifact_app_laws::TypedOperationFixtureReceipt {
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, REWRITING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation")
}

/// ↩️ Dispatches a framework-reserved history verb (`undo`/`redo`) and settles its reserved job.
async fn history(app: &mut RewritingTestApp, verb: &str) {
    artifact_app_laws::settle_history_verb(&mut app.0, verb, REWRITING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🖼️ Projects a rendered body through the fixture transport — a bare `serde_json::to_string(&tree.root)`
/// fails `BuiltChildren requires retained page transport`.
async fn render(app: &mut RewritingTestApp, body_key: &str, view: &ViewModel) -> String {
    artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, view, app.1.cx()).await.expect("project semantic UI test tree")
}

/// 🕹️ Dispatches the framework-injected `interactionSelect` verb against one domain. On a mounted app the verb is
/// admitted as a framework-reserved job and publishes later, so both are settled here.
async fn select(app: &mut RewritingTestApp, domain: &str, ids: &[&str]) {
    let targets: Vec<semio_framework_pack_json::Value> = ids.iter().map(|id| semio_framework_pack_json::json!({ "granularity": "node", "id": id })).collect();
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": domain, "targets": semio_framework_pack_json::to_json_string(&targets) }));
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "interactionSelect", Some(args.clone()), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("interactionSelect");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("interactionSelect reserved-job commit");
    settle(app).await;
}

/// 🧸️ The live `workingGraph` member — the working graph's single truth (design §20.15), never the parent's genesis owner.
async fn live_working(app: &RewritingTestApp) -> semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot {
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
    use store::{snapshot::ArtifactPack, ReferenceSpaceMember};
    let snapshot = app.snapshot().expect("rewriting parent projection");
    let bytes = app.child_store(crate::standards::v1::subsets::any::content::WORKING_CHILD_SLOT, &snapshot.working_graph.content.child_id).await.expect("working child").document_pack_bytes().await.expect("working child pack");
    SemioGraphSnapshot::decode_pack(&bytes).expect("working child snapshot")
}

/// 🧩️ The parent projection composed with its live working child, as every reader sees the rule.
async fn composed_state(app: &RewritingTestApp) -> RewritingSnapshot {
    let mut state = app.snapshot().expect("rewriting parent projection");
    semio_s_artifact_trinity_jack_semio_content::materialize_jack_snapshot(&mut state.working_graph.content, live_working(app).await);
    state
}

async fn working_node_ids(app: &RewritingTestApp) -> Vec<String> {
    live_working(app).await.nodes.iter().map(|node| node.id.value.clone()).collect()
}

async fn working_node_label(app: &RewritingTestApp, id: &str) -> String {
    live_working(app).await.nodes.iter().find(|node| node.id.value == id).map(|node| node.label.clone()).expect("node")
}

/// 🕹️ Dispatches one rail press and settles its retained job; a refusal surfaces as the fault.
async fn dispatch_rail(app: &mut RewritingTestApp, action: &str, args: &[(&str, &str)]) -> Result<artifact_app_laws::TypedOperationFixtureReceipt, Fault> {
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::Value::Object(args.iter().map(|(key, value)| ((*key).to_string(), semio_framework_pack_json::Value::String((*value).to_string()))).collect()));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(args.clone()), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.map_err(|failure| failure.primary_fault().cloned().unwrap_or_else(|| semio_plugin::Fault::from(format!("{failure:?}"))))?;
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, REWRITING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|failure| failure.contained_fault().unwrap_or_else(|| semio_plugin::Fault::from(format!("{failure:?}"))))
}

/// 📜️ The edited history rows of the document.
async fn edit_rows(app: &mut RewritingTestApp) -> usize {
    use semio_plugin::PluginApp;
    app.history_snapshot().await.expect("history").upserts.into_iter().filter(|row| row.edit_id.is_some()).count()
}

fn child_lane(receipt: &artifact_app_laws::TypedOperationFixtureReceipt) -> bool {
    receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Child)
}


/// 🎫️ Every command round-trips through its binary and text codecs.
#[semio_framework_async_macros::async_test]
async fn command_text_and_binary_round_trip() {
    let ids = vec!["a".to_owned()];
    let commands = vec![
        TrinityRewritingCommand::ApplyBoardEvents { surface_id: TRINITY_REWRITING_PLAY_SURFACE_LHS.into(), events_json: "[]".into(), window_id: Some("rule-window-1".into()) },
        TrinityRewritingCommand::SetRole { role: "delete".into(), ids: ids.clone() },
        TrinityRewritingCommand::DeleteElements { side: "right".into(), ids: ids.clone() },
        TrinityRewritingCommand::SetParameter { name: "label".into(), value: "hi".into(), commit: false },
        TrinityRewritingCommand::SetStrategy { field: "mode".into(), value: "all".into() },
        TrinityRewritingCommand::ApplyRewrite { confirmed: true },
        TrinityRewritingCommand::RuleFromSelection { ids },
        TrinityRewritingCommand::SelectMatch { to: "next".into() },
        TrinityRewritingCommand::CancelPreview,
        TrinityRewritingCommand::ExportGraph { format: "graphml".into() },
        TrinityRewritingCommand::ImportGraphRequest,
        TrinityRewritingCommand::ImportGraph { name: "g.json".into(), payload: "{}".into() },
    ];
    for command in commands {
        assert_eq!(TrinityRewritingCommand::decode_op(&command.encode_op().expect("encode")).expect("decode"), command);
        assert_eq!(TrinityRewritingCommand::parse_op(&command.print_op()).expect("parse"), command);
    }
}

#[test]
fn every_document_verb_is_declared_and_titled_in_both_languages() {
    let definition = create_rewriting_app();
    for id in REWRITING_DOCUMENT_TOOL_IDS.iter().chain(REWRITING_CHILD_EDIT_TOOL_IDS) {
        let actions = definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| &window.actions)).filter(|action| action.id == *id).map(|action| &action.label);
        let mut labels = actions.chain(definition.commands.iter().filter(|command| command.id == *id).map(|command| &command.label)).peekable();
        assert!(labels.peek().is_some(), "{id} is declared");
        assert!(labels.all(|label| !label.has_blank_cell()), "{id}");
    }
}

async fn rule_of(app: &RewritingTestApp) -> crate::standards::v1::subsets::any::schema::rule::Rule {
    app.snapshot().expect("rewriting parent projection").rule
}

#[semio_framework_async_macros::async_test]
async fn each_gesture_is_one_history_row_and_undo_restores_the_rule() {
    let mut app = new_app().await;
    let before = rule_of(&app).await;
    let gestures: [(&str, &[(&str, &str)]); 6] = [
        ("addRuleNode", &[("kind", "Piece")]),
        ("setRole", &[("role", "delete"), ("ids", "a")]),
        ("deleteRuleElements", &[("side", "left"), ("ids", "b")]),
        ("renameVariable", &[("var", "a"), ("name", "core")]),
        ("setCondition", &[("value", "a.name = 'x'")]),
        ("setStrategy", &[("field", "mode"), ("value", "exhaustive")]),
    ];
    for (action, args) in gestures {
        let rows = edit_rows(&mut app).await;
        dispatch_rail(&mut app, action, args).await.unwrap_or_else(|fault| panic!("{action}: {}", fault.message));
        assert_eq!(edit_rows(&mut app).await, rows + 1, "{action} is one row");
        assert_ne!(rule_of(&app).await, before, "{action} changed the rule");
        history(&mut app, "undo").await;
        assert_eq!(rule_of(&app).await, before, "{action} undoes exactly");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_refused_gesture_names_its_reason_and_leaves_the_rule() {
    let mut app = new_app().await;
    let before = rule_of(&app).await;
    let fault = dispatch_rail(&mut app, "renameVariable", &[("var", "a"), ("name", "b")]).await.err().expect("a taken name is refused");
    assert_eq!(fault.code.0, "trinity.rewriting.name-taken");
    assert_eq!(rule_of(&app).await, before);
}

#[semio_framework_async_macros::async_test]
async fn a_rule_from_the_selection_is_one_edit_over_the_selected_nodes() {
    let mut app = new_app().await;
    let before = rule_of(&app).await;
    let ids = working_node_ids(&app).await;
    select(&mut app, GRAPH_DOMAIN, &[&ids[0], &ids[1]]).await;
    dispatch_rail(&mut app, "ruleFromSelection", &[]).await.expect("a selection becomes a rule");
    assert_eq!(rule_of(&app).await.nodes.len(), 2);
    history(&mut app, "undo").await;
    assert_eq!(rule_of(&app).await, before);
}

#[semio_framework_async_macros::async_test]
async fn every_body_renders_in_both_languages() {
    let mut app = new_app().await;
    for locale in [Locale::En, Locale::De] {
        for body in [TRINITY_REWRITING_PLAY_BODY_LHS, TRINITY_REWRITING_PLAY_BODY_RHS, TRINITY_REWRITING_PLAY_BODY_BEFORE, TRINITY_REWRITING_PLAY_BODY_AFTER, TRINITY_REWRITING_PLAY_BODY_PARAMETERS, TRINITY_REWRITING_PLAY_BODY_JACK, TRINITY_REWRITING_PLAY_BODY_EXPRESSION, TRINITY_REWRITING_PLAY_BODY_INSPECTION, TRINITY_REWRITING_PLAY_BODY_CATALOGUE] {
            let text = render(&mut app, body, &ViewModel::new(locale, Terminology::Native)).await;
            assert!(!text.is_empty(), "{body}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_rule_menu_says_what_deleting_does_on_each_side() {
    let mut app = new_app().await;
    let fixture = semio_framework_pack_json::parse(include_str!("board-delete-menu.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let intent = fixture.get("intent").unwrap().as_str();
    for row in fixture.get("rule").unwrap().as_array().unwrap() {
        let surface = row.get("surface").unwrap().as_str().unwrap();
        let words = row.get("label").unwrap().as_str().unwrap();
        let request = ContextMenuRequest {
            menu: semio_plugin::UiMenuRef { id: "board2d".into(), args: None },
            surface: Some(semio_plugin::ContextMenuSurfaceTarget { surface_id: surface.into(), kind: "board2d".into(), hits: Vec::new(), selection: vec![semio_plugin::ContextMenuSelectionGroup { domain: "node".into(), ids: vec!["a".into()] }], text: None }),
            window_instance_id: None,
            point: None,
        };
        let menu = app.0.context_menu(&request, &ViewModel::new(Locale::En, Terminology::Native)).await;
        let encoded = semio_framework_pack_json::to_json_string(&menu);
        let wire = semio_framework_pack_json::parse(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let shortcuts: Vec<_> = wire.as_array().unwrap().iter().filter(|item| item.get("intent").and_then(semio_framework_pack_json::Value::as_str) == intent).collect();
        let [delete] = shortcuts.as_slice() else { panic!("exactly one selection Delete intent: {menu:?}") };
        assert_eq!(delete.get("label").unwrap().as_str(), Some(words));
        assert_eq!(delete.get("action").unwrap().as_str(), Some("deleteRuleElements"));
        let args = delete.get("args").unwrap();
        assert_eq!(args.get("side"), row.get("side"));
        assert_eq!(args.get("ids").unwrap().as_array().unwrap()[0].as_str(), Some("a"));
        for action in ["addRuleNode", "addConnectedNode", "connectSelected", "deleteRuleElements"] {
            assert!(menu.iter().any(|item| item.action.as_deref() == Some(action) && item.args.is_some()), "{action}: {menu:?}");
        }
    }
    for row in fixture.get("untargetable").unwrap().as_array().unwrap() {
        let field = |key| row.get(key).unwrap().as_str().unwrap().to_owned();
        let request = ContextMenuRequest {
            menu: semio_plugin::UiMenuRef { id: "board2d".into(), args: None },
            surface: Some(semio_plugin::ContextMenuSurfaceTarget { surface_id: field("surface"), kind: "board2d".into(), hits: Vec::new(), selection: vec![semio_plugin::ContextMenuSelectionGroup { domain: field("domain"), ids: vec![field("id")] }], text: None }),
            window_instance_id: None,
            point: None,
        };
        let menu = app.0.context_menu(&request, &ViewModel::new(Locale::En, Terminology::Native)).await;
        assert!(menu.iter().all(|item| item.intent.is_none()), "{menu:?}");
    }
}

#[test]
fn rule_delete_checks_the_requested_side_against_the_current_rule() {
    use crate::standards::v1::subsets::any::schema::rule::RuleRole;
    let mut state = fixture_rule_state();
    let mut hidden = state.rule.nodes[0].clone();
    hidden.var = "only-left-now".into();
    hidden.role = RuleRole::Delete;
    let ids = vec![hidden.var.clone()];
    state.rule.nodes.push(hidden);
    let command = |side: &str| TrinityRewritingCommand::DeleteElements { side: side.into(), ids: ids.clone() };
    let edit = |side| crate::editor::rewriting::commands::rule_edits::rule_edit(&state, &command(side), &[]).unwrap();
    assert!(edit("right").is_empty());
    assert_eq!(edit("left").len(), 1);
}

#[test]
fn delete_menu_command_accepts_exact_opaque_selection_ids() {
    let fixture = semio_framework_pack_json::parse(include_str!("board-delete-menu.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let targets: Vec<_> = fixture.get("scope").unwrap().get("targets").unwrap().as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "side": "right", "ids": &targets }));
    let command = crate::editor::rewriting::args_bridge::command_from_action("deleteRuleElements", Some(&args)).unwrap();
    let TrinityRewritingCommand::DeleteElements { side, ids } = command else { panic!("expected the declared Delete command") };
    assert_eq!(side, "right");
    assert_eq!(ids, targets);
}

#[semio_framework_async_macros::async_test]
async fn a_never_terminating_example_leaves_the_editor_serving_commands() {
    let mut app = new_app().await;
    dispatch_rail(&mut app, "setActiveExample", &[("exampleId", crate::examples::grow_chain::ID)]).await.expect("the example loads");
    dispatch_rail(&mut app, "setStrategy", &[("field", "steps"), ("value", "5")]).await.expect("an edit is served");
}

/// 🖥️ Plays the plugin host, preview run included, until the run of the current document has finished.
async fn preview_completes(app: &mut RewritingTestApp) {
    let view = ViewModel::new(Locale::En, Terminology::Native);
    let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), instance_id: REWRITING_TEST_INSTANCE, ..meta("local") };
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let (app, cx) = (&mut app.0, app.1.cx());
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        if app.tool_run_presence().is_some_and(|run| matches!(run.state.wire_name(), "complete" | "finalized")) {
            return;
        }
        artifact_app_laws::fixture_next_host_turn(cx).expect("fresh host turn");
        let stock = artifact_app_laws::OriginalFixtureCaller::event_stock();
        if cx.original_total_retained_grant().maximum_copy_bytes <= stock.maximum_copy_bytes / 4 {
            artifact_app_laws::fixture_succeed_event_stock(cx, stock).expect("successor event stock");
            artifact_app_laws::fixture_next_host_turn(cx).expect("funded host turn");
        }
        let mut receipts = Vec::new();
        artifact_app_laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("host receipts");
        app.maintenance_step(cx, policy.maintenance).expect("maintenance grant");
        artifact_app_laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("maintenance receipts");
        artifact_app_laws::fixture_next_host_turn(cx).expect("publication grant");
        let grant = cx.retained_grant().restricted_by(policy.preparation);
        artifact_app_laws::fixture_renew_turn(cx, artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("publication turn");
        app.advance_typed_operation_publication(&mut artifact_app_laws::fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("driver turn faulted: {fault:?}"));
        artifact_app_laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("publication receipts");
        artifact_app_laws::fixture_next_host_turn(cx).expect("page turn");
        while let Some(mut page) = artifact_app_laws::take_fixture_result_page(app, REWRITING_TEST_INSTANCE, policy.preparation, cx).expect("result page") {
            let token = artifact_app_laws::close_fixture_result_page(&mut page, policy.close, cx).expect("close result page");
            assert!(app.acknowledge_typed_operation_result(token).expect("result ack"), "the exact result ack is admitted");
        }
        let mut effects = app.pending_effects(Some(&view), cx).await.expect("pending effects").unwrap_or_default();
        while let Some(effect) = app.take_typed_operation_effect() {
            effects.push(effect);
        }
        while app.take_typed_operation_event().is_some() {}
        while app.take_typed_operation_ui_scope().is_some() {}
        while app.take_typed_operation_completion().await.expect("completion").is_some() {}
        while app.take_local_interaction_query_reply().is_some() {}
        for effect in effects {
            if let semio_plugin::Effect::DispatchAction { action, args, .. } = effect {
                if semio_plugin::is_tool_run_action_id(&action) {
                    Box::pin(artifact_app_laws::dispatch_fixture_action(app, &action, args.clone(), &meta, &mut artifact_app_laws::fixture_identity(), cx, policy.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
                }
            }
        }
    }
    panic!("the preview never finished: {:?}", app.tool_run_presence());
}

/// 🪆️ One working-graph command through the real job: it completes on the child lane, changes the working graph and one undo restores it.
async fn assert_child_edit(app: &mut RewritingTestApp, command: TrinityRewritingCommand) {
    let action = command.action_id();
    let before = live_working(app).await;
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    let receipt = settle(app).await;
    assert!(child_lane(&receipt), "{action} publishes on the child lane: {:?}", receipt.lanes);
    assert_ne!(live_working(app).await, before, "{action} changed the working graph");
    history(app, "undo").await;
    assert_eq!(live_working(app).await, before, "{action} undoes exactly");
}

#[semio_framework_async_macros::async_test]
async fn adding_a_working_node_edits_the_child_and_undoes() {
    let mut app = new_app().await;
    assert_child_edit(&mut app, TrinityRewritingCommand::AddWorkingNode { kind: Some("Piece".into()), name: Some("core".into()), x: 0.0, y: 0.0 }).await;
}

#[semio_framework_async_macros::async_test]
async fn catalogue_drop_places_working_node_and_undoes() {
    let mut app = new_app().await;
    let before = live_working(&app).await;
    let args = semio_framework_pack_json::json!({ "surfaceId": TRINITY_REWRITING_PLAY_SURFACE_BEFORE, "kind": "Piece", "x": 117.0, "y": -63.0 });
    artifact_app_laws::dispatch_fixture_action(&mut app.0, "addNode", Some(semio_framework_pack_json::to_dsl_value(&args)), &meta("local"), &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("catalogue drop");
    let receipt = settle(&mut app).await;
    assert!(child_lane(&receipt));
    let after = live_working(&app).await;
    assert_eq!(after.nodes.len(), before.nodes.len() + 1);
    let added = after.nodes.iter().find(|node| !before.nodes.iter().any(|old| old.id == node.id)).unwrap();
    assert_eq!((added.position.x, added.position.y), (117.0, -63.0));
    history(&mut app, "undo").await;
    assert_eq!(live_working(&app).await, before);
}

#[semio_framework_async_macros::async_test]
async fn patching_a_node_edits_the_child_and_undoes() {
    let mut app = new_app().await;
    let id = working_node_ids(&app).await[0].clone();
    assert_child_edit(&mut app, TrinityRewritingCommand::PatchNodes { node_ids: vec![id], field: "name".into(), value: "Renamed core".into() }).await;
}

#[semio_framework_async_macros::async_test]
async fn a_graph_edit_on_the_before_canvas_edits_the_child_and_undoes() {
    let mut app = new_app().await;
    let id = working_node_ids(&app).await[0].clone();
    let fixture = semio_framework_pack_json::parse(include_str!("board-delete-menu.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let row = fixture.get("before").unwrap();
    let surface = row.get("surface").unwrap().as_str().unwrap();
    let request = ContextMenuRequest {
        menu: semio_plugin::UiMenuRef { id: "board2d".into(), args: None },
        surface: Some(semio_plugin::ContextMenuSurfaceTarget { surface_id: surface.into(), kind: "board2d".into(), hits: Vec::new(), selection: vec![semio_plugin::ContextMenuSelectionGroup { domain: "node".into(), ids: vec![id.clone()] }], text: None }),
        window_instance_id: None,
        point: None,
    };
    let menu = app.0.context_menu(&request, &ViewModel::new(Locale::En, Terminology::Native)).await;
    let shortcuts: Vec<_> = menu.iter().filter(|item| item.intent.is_some()).collect();
    let [delete] = shortcuts.as_slice() else { panic!("one Before delete intent: {menu:?}") };
    let action = delete.action.as_deref().unwrap();
    assert_eq!(Some(action), row.get("action").unwrap().as_str());
    let args = delete.args.as_ref().unwrap();
    let command = crate::editor::rewriting::args_bridge::command_from_action(action, Some(args)).unwrap();
    let TrinityRewritingCommand::DeleteWorkingSelection { revision, nodes, edges } = &command else { panic!("one revision-bound Before deletion") };
    assert_eq!(base64_codec::base64_url_decode(revision).unwrap().len(), row.get("revisionBytes").unwrap().as_u64().unwrap() as usize);
    assert_eq!(nodes.as_slice(), &[row.get("firstNode").unwrap().as_str().unwrap()]);
    assert!(edges.is_empty());
    assert_child_edit(&mut app, command.clone()).await;
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &TrinityRewritingCommand::AddWorkingNode { kind: Some("Piece".into()), name: Some("later".into()), x: 0.0, y: 0.0 }, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    settle(&mut app).await;
    let changed = live_working(&app).await;
    let before = edit_rows(&mut app).await;
    let admission = artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert!(admission.is_err() || artifact_app_laws::settle_registered_typed_operation(&mut app.0, REWRITING_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.is_err());
    assert_eq!(live_working(&app).await, changed, "a stale revision must never delete later graph content");
    assert_eq!(edit_rows(&mut app).await, before);
}


#[semio_framework_async_macros::async_test]
async fn board_link_closes_a_directed_cycle_and_undoes() {
    let mut app = new_app().await;
    let payload = r#"<?xml version="1.0"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed"><node id="a"/><node id="b"/><node id="c"/><edge id="ab" source="a" target="b"/><edge id="bc" source="b" target="c"/></graph></graphml>"#;
    let import = TrinityRewritingCommand::ImportGraph { name: "chain.graphml".into(), payload: payload.into() };
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &import, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("import chain");
    settle(&mut app).await;
    let before = live_working(&app).await;
    assert_eq!(before.edges.len(), 2);

    let handle = crate::viewer::rewriting::rule_canvas::board_wildcard_handle_id;
    let payload = semio_framework_pack_json::json!({ "id": "board-ca", "source": handle("c", false), "target": handle("a", true) });
    let args = semio_framework_pack_json::json!({ "surfaceId": TRINITY_REWRITING_PLAY_SURFACE_BEFORE, "eventsJson": semio_framework_pack_json::json!([
        { "name": "edgeCreate", "payload": payload.clone() },
        { "name": "proximityConnect", "payload": payload }
    ]).to_string() });
    let rows = edit_rows(&mut app).await;
    artifact_app_laws::dispatch_fixture_action(&mut app.0, "applyBoardEvents", Some(semio_framework_pack_json::to_dsl_value(&args)), &meta("local"), &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("board releases a closing edge");
    settle(&mut app).await;
    let after = live_working(&app).await;
    assert_eq!(after.edges.len(), 3);
    assert!(after.edges.iter().any(|edge| edge.source.value == "c" && edge.target.value == "a"));
    assert_eq!(edit_rows(&mut app).await, rows + 1);
    history(&mut app, "undo").await;
    assert_eq!(live_working(&app).await, before);
}

#[semio_framework_async_macros::async_test]
async fn importing_a_graph_edits_the_child_and_undoes() {
    let mut app = new_app().await;
    let payload = r#"<?xml version="1.0"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed"><node id="p"/><node id="q"/><edge source="p" target="q"/></graph></graphml>"#;
    assert_child_edit(&mut app, TrinityRewritingCommand::ImportGraph { name: "pair.graphml".into(), payload: payload.into() }).await;
}

#[semio_framework_async_macros::async_test]
async fn applying_the_rewrite_edits_the_child_and_undoes() {
    let mut app = new_app().await;
    preview_completes(&mut app).await;
    assert_child_edit(&mut app, TrinityRewritingCommand::ApplyRewrite { confirmed: true }).await;
}
