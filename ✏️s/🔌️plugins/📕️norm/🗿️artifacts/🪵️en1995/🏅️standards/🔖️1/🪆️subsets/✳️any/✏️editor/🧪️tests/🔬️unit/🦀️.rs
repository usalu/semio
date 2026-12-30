pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_en1995_editor::modes::edit::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_en1995_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn en1995_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_en1995_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<En1995PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<En1995PlayApp>>;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    
    impl std::ops::DerefMut for NormApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }
    
    /// 🧬️ A wrapper carrying the real registry so kind discipline (View-emits-operations rejection) runs.
    pub async fn app_with_registry() -> NormApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<En1995PlayApp>>(en1995_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta("local").instance_id));
        NormApp(app, scope)
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it
    /// was driven to its terminal-empty shallow shell, so every fixture that mounts an app must end
    /// here.
    pub fn close(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }

    /// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does, draining
    /// EVERY result page: a bare `maintenance_step` loop retires nothing and turns a publication
    /// fault into a silent timeout.
    pub async fn settle(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
    }
    
    pub async fn dispatch(app: &mut NormApp, command: En1995Command) -> InvocationResult {
        let mut action_meta = meta("local");
        if command.command_id() == "setSelectedCheckId" {
            action_meta.view_state = Some(ViewModel {
                window_id: Some(standard().window_id(StandardWindow::Checks).into()),
                focused_window_id: Some(standard().window_id(StandardWindow::Checks).into()),
                window_instances: vec![ViewWindowInstance { id: standard().window_id(StandardWindow::Checks).into(), window_kind_id: standard().window_id(StandardWindow::Checks).into() }],
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            }.into());
        }
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        settle(app).await;
        result
    }
    
    pub async fn render(app: &mut NormApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &semio_s_plugin_norm_app_surface::headless_view(body_key), app.1.cx()).await.expect("render projection")
    }

    /// 🖱️ Selects one node the way the app does: the framework's own `interactionSelect` with the encoded address of the node.
    pub async fn select(app: &mut NormApp, granularity: &str, address: &str) {
        use semio_framework_value::DslValue;
        let text = |value: &str| DslValue::String(value.to_owned());
        let targets = serde_json::json!([{ "granularity": granularity, "id": address }]).to_string();
        let args = DslValue::object(vec![("domainId".to_string(), DslValue::String(semio_s_plugin_norm_app_surface::interaction_domain_id("en1995"))), ("targets".to_string(), text(&targets)), ("merge".to_string(), text("replace")), ("method".to_string(), text("pick"))]);
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(args), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("interactionSelect");
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("interactionSelect commit");
        settle(app).await;
    }

    /// ⏳️ Whether a rendered checks tree still shows the pending evaluation row.
    pub fn is_pending(rendered: &str) -> bool {
        rendered.contains("norm-checks.summary.pending")
    }

    /// 🔁️ Repaints the checks window the way the host does until the live evaluation behind it has settled: one paint waits only `PAINT_BUDGET`, so the first paint of a document may show the pending state.
    pub async fn render_settled_checks(app: &mut NormApp) -> String {
        let body_key = standard().body_key(StandardWindow::Checks, false);
        let mut rendered = render(app, body_key).await;
        for _ in 0..600 {
            if !is_pending(&rendered) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            rendered = render(app, body_key).await;
        }
        assert!(!is_pending(&rendered), "the evaluation settles: {rendered}");
        rendered
    }
}

use crate::*;
use semio_plugin::PluginApp;
use semio_s_plugin_norm_compliance::NormHost;
use semio_s_artifact_norm_en1995_editor::commands::selected_check;
use semio_s_artifact_norm_en1995_editor::commands::set_field;
use semio_s_artifact_norm_en1995_editor::modes::edit::windows::diagrams;
use semio_s_artifact_norm_en1995_editor::modes::edit::windows::standard::standard;
use semio_s_artifact_norm_en1995_editor::modes::edit::windows::viewport;
use semio_s_artifact_norm_en1995_editor::panels::catalogue as catalogue_panel;
use semio_s_artifact_norm_en1995_editor::panels::document as document_panel;
use semio_s_artifact_norm_en1995_editor::panels::inspection as inspection_panel;
use semio_s_artifact_norm_en1995_model::En1995Snapshot;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_plugin::InteractiveJobClassification;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_en1995_app();
    let mut classified = 0usize;
    for window in definition.window_kinds.iter() {
        let dispatchable = semio_framework::window_kind_actions(&definition, window);
        for id in semio_s_plugin_norm_app_surface::NORM_EDITOR_ACTION_IDS {
            let action = dispatchable.iter().find(|action| action.id == *id).unwrap_or_else(|| panic!("window {} must dispatch {id}", window.id));
            assert_eq!(action.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
            classified += 1;
        }
    }
    assert_eq!(classified, definition.window_kinds.len() * semio_s_plugin_norm_app_surface::NORM_EDITOR_ACTION_IDS.len());
    for id in semio_s_plugin_norm_app_surface::NORM_EDITOR_COMMAND_IDS {
        let command = definition.commands.iter().find(|command| command.id == *id).unwrap_or_else(|| panic!("the app must declare the command {id}"));
        assert_eq!(command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
        assert!(!definition.actions.iter().any(|action| action.id == *id), "{id} is a command and never an action");
    }
}

//#region 🔖️CommandSurface
/// 🎯️ One value per `En1995Command` row — the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<En1995Command> {
    vec![
        En1995Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(En1995Command::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids, vec!["setSelectedCheckId"]);
}

/// 🧷️ The permanent wire guard: every row round-trips text↔binary and prints under its own declared
/// kebab wire keyword (which is deliberately NOT the camelCase `command_id`).
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary_under_its_declared_wire_keyword() {
    let keywords = ["selected-check"];
    for (command, keyword) in every_command().into_iter().zip(keywords) {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
        let printed = semio_os_kernel::OpText::print_op(&command);
        assert!(printed.starts_with(keyword), "row {} printed {printed:?}, expected keyword {keyword}", command.command_id());
    }
}

/// 🧷️ Pins the exact wire bytes for the rows whose shape the `app_commands!` decomposition
/// could have silently rewritten — the fieldless `Evaluate` (was a unit variant) and both `Option`
/// cases of `SetSelectedCheckId`. Hex is the pinned baseline;
/// these bytes are identical for all fifteen norm apps because none
/// of the three payload shapes involves the per-standard `En1995Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pinned_wire_bytes() {
    let hex = |command: &En1995Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&En1995Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&En1995Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_en1995_app();
    assert_eq!(definition.modes.len(), 3);
    assert_eq!(definition.window_kinds.len(), 9);
    for body_key in [document_panel::BODY_ARTIFACT, catalogue_panel::BODY_CATALOGUE, inspection_panel::BODY_INSPECTION] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT)));
}

/// 🔌️ Port recipe: every norm app declares `model:in`/`report:out` alongside the implicit document
/// ports, and `report:out` is pinned to this family's already-declared artifact kind.
#[semio_framework_async_macros::async_test]
async fn declares_model_in_and_report_out_ports() {
    let ports = create_en1995_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, "norm.en1995.play.nope").await.contains("Unknown body"));
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn every_declared_body_key_renders() {
    let mut app = context::app_with_registry().await;
    for body_key in [standard().body_key(StandardWindow::Outliner, false), standard().body_key(StandardWindow::Properties, false), viewport::BODY_VIEWPORT, diagrams::BODY_DIAGRAMS, standard().body_key(StandardWindow::Checks, false), document_panel::BODY_ARTIFACT, catalogue_panel::BODY_CATALOGUE, inspection_panel::BODY_INSPECTION] {
        assert!(!context::render(&mut app, body_key).await.contains("Unknown body"), "{body_key} must render its own node");
    }
    context::close(&mut app);
}
//#endregion 🔖️Manifest

//#region 🔖️Behavior
/// 🧮️ `setSelectedCheckId` is Results-window-config-only — it must dispatch cleanly and never touch the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1995Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    for command in every_command() {
        let id = command.command_id();
        context::dispatch(&mut app, command).await;
        assert_eq!(app.snapshot().expect("projection"), before, "{id} leaves the document unchanged");
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1995Command::SetField(set_field::SetField { path: "annex".into(), value_json: "\"En\"".into() })).await;
    let edited = app.snapshot().expect("projection");
    assert_ne!(edited, base, "the concrete setter moved the document");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), base);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), edited);
    context::close(&mut app);
}

/// 🎞️ `report:out` dumps the currently computed `CheckReport` as a `Structured` media payload.
#[semio_framework_async_macros::async_test]
async fn report_out_exports_the_computed_check_report() {
    let mut app = context::app_with_registry().await;
    let mut host = NormHost::<En1995Family>::live(app.snapshot().expect("projection"), &live());
    host.evaluate();
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut app.0, "report:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export report:out");
    let semio_plugin::MediaPayload::Structured { schema, json } = media.payload else { panic!("expected a structured payload") };
    assert_eq!(schema, semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT));
    let value: serde_json::Value = serde_json::from_str(&json).expect("report json parses");
    let checks = value.get("checks").and_then(|c| c.as_array()).expect("checks array");
    assert!(!checks.is_empty());
    context::close(&mut app);
}
//#endregion 🔖️Behavior

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1995Command::SetField(set_field::SetField { path: "annex".into(), value_json: "\"De\"".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_artifact_norm_en1995_inferences::evaluate(&edited);
    assert_eq!(*<En1995Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold");
    let worst = semio_s_plugin_norm_compliance::governing_check(&expected.checks).expect("the edited document still has checks");
    let rendered = context::render_settled_checks(&mut app).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let report = semio_s_artifact_norm_en1995_inferences::evaluate(&En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1995Family>::new(En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}

/// 🖱️ The app selects by encoded address (`scope:1:…`); the signature windows show the selected member or connection, the owner of a selected part and the owner of a selected check.
#[semio_framework_async_macros::async_test]
async fn the_signature_windows_follow_a_selection_sent_as_an_encoded_address() {
    use semio_s_artifact_norm_en1995_editor::{commands::insert_item::InsertItem, handcrafted};
    use semio_s_plugin_norm_app_surface::{blocks, check_address, viewport3d::picking};
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    let json: serde_json::Value = serde_json::from_str(&semio_s_artifact_norm_en1995_io::text::snapshot::encode_en1995_snapshot_json(&before)).expect("the snapshot is JSON");
    for (collection, second) in [("members", "second-member"), ("connections", "second-connection")] {
        let mut row = json[collection][0].clone();
        row["id"] = second.into();
        context::dispatch(&mut app, En1995Command::InsertItem(InsertItem { path: collection.into(), index: json[collection].as_array().expect("rows").len() as u32, value_json: Some(row.to_string()) })).await;
    }
    context::render_settled_checks(&mut app).await;
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_en1995_inferences::evaluate(&document);
    let scene = viewport::scene_of(&document, &report);
    let base = |id: &str| id.split(':').next().unwrap_or(id).to_owned();
    for (collection, first, second, windows) in [
        ("members", before.members[0].id.as_str(), "second-member", vec![(handcrafted::ROLE_KMOD, "serviceClass"), (handcrafted::ROLE_NOTCH, "notchDepthM"), (handcrafted::ROLE_CHARRING, "fireDurationS")]),
        ("connections", before.connections[0].id.as_str(), "second-connection", vec![(handcrafted::ROLE_FASTENERS, "diameterM")]),
    ] {
        let check = |owner: &str| {
            let found = report.checks.iter().find(|check| base(&check.subject.entity_id) == owner && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).unwrap_or_else(|| panic!("a check of {owner}"));
            (picking::GRANULARITY_CHECK, check_address(&found.id).expect("address"))
        };
        let part = scene.entities.iter().map(|drawn| &drawn.entity).find(|entity| entity.id.contains(':') && base(&entity.id) == second).unwrap_or_else(|| panic!("a drawn part of {second}"));
        let whole = scene.entities.iter().map(|drawn| &drawn.entity).find(|entity| entity.id == second).unwrap_or_else(|| panic!("{second} is drawn"));
        let picks = [whole, part].map(|entity| (picking::granularity(entity.kind), picking::entity_address(entity.kind, &entity.id).expect("address"))).into_iter().chain([check(second)]).collect::<Vec<_>>();
        let of_first = check(first);
        for pick in &picks {
            for (selected, shown, hidden) in [(&of_first, first, second), (pick, second, first)] {
                assert!(selected.1.starts_with("scope:"), "{} is no encoded address", selected.1);
                context::select(&mut app, selected.0, &selected.1).await;
                for (role, field) in &windows {
                    let rendered = context::render(&mut app, &blocks::body_key(handcrafted::VARIANT, false, role)).await;
                    assert!(rendered.contains(&format!("{collection}[id={shown}].{field}")), "{role} with {selected:?} does not show {shown}: {rendered}");
                    assert!(!rendered.contains(&format!("{collection}[id={hidden}].{field}")), "{role} with {selected:?} shows {hidden}: {rendered}");
                }
            }
        }
    }
    context::close(&mut app);
}
//#endregion 🛰️LiveWiring

semio_plugin::history_edit_acceptance_law!("norm", crate::En1995PlayApp, || semio_plugin::App { definition: crate::create_en1995_app(), examples: Vec::new() }, "../../..");

//#region ♿️ScreenReader
/// ♿️ Every check row, scene entity, handle and diagram of the default document has an accessible node (label, role, value or position) in English and German.
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = <En1995Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities);
    let diagrams = semio_s_artifact_norm_en1995_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

#[test]
fn the_new_document_palette_offers_the_full_showcase_and_its_dsl_round_trips_to_the_committed_fixture() {
    let source = <En1995PlayApp as semio_plugin::ArtifactEditor>::examples().into_iter().find(|example| example.id() == "full-showcase").expect("the palette offers the full showcase");
    let showcase = En1995Snapshot::full_showcase();
    for rows in [showcase.tapers.len(), showcase.cutouts.len(), showcase.fasteners.len(), showcase.panels.len(), showcase.floors.len(), showcase.diaphragms.len(), showcase.trusses.len(), showcase.bracings.len(), showcase.decks.len()] {
        assert!(rows > 0, "every typed entity collection of the showcase is populated");
    }
    assert_eq!(semio_s_artifact_norm_en1995_io::text::snapshot::decode_en1995_dsl(&source.document()).expect("the palette entry parses"), showcase);
}

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<En1995PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

#[path = "../🖐️handcrafted/🦀️.rs"]
mod handcrafted_workspace_tests;

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

/// 🖼️ Evaluates `document` and draws all of it: the scene, the grips of every entity, the diagrams and the handcrafted drawings.
fn evaluate_and_draw(document: &En1995Snapshot) -> semio_s_plugin_norm_compliance::CheckReport {
    use semio_s_artifact_norm_en1995_scene::handcrafted;
    let report = semio_s_artifact_norm_en1995_schema::checks::timber::evaluate_structure(document);
    let scene = viewport::full_scene_of(document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    viewport::handles_of(document, &entities);
    semio_s_artifact_norm_en1995_scene::diagrams(document, &report, None);
    for member in &document.members {
        handcrafted::notch_elevation(document, member);
        handcrafted::char_section(document, member);
    }
    for connection in &document.connections {
        handcrafted::fastener_plan(document, connection);
    }
    report
}

/// 🔎️ The `collection.field` names of the numbers of a document tree that `wanted` picks by name and value.
fn number_fields(tree: &serde_json::Value, wanted: &dyn Fn(&str, &serde_json::Value) -> bool) -> std::collections::BTreeSet<(String, String)> {
    fn walk(tree: &serde_json::Value, collection: &str, wanted: &dyn Fn(&str, &serde_json::Value) -> bool, out: &mut std::collections::BTreeSet<(String, String)>) {
        match tree {
            serde_json::Value::Object(fields) => {
                for (name, value) in fields {
                    if value.is_number() && wanted(name, value) {
                        out.insert((collection.to_owned(), name.clone()));
                    }
                    walk(value, if value.is_array() { name } else { collection }, wanted, out);
                }
            }
            serde_json::Value::Array(rows) => rows.iter().for_each(|row| walk(row, collection, wanted, out)),
            _ => {}
        }
    }
    let mut out = std::collections::BTreeSet::new();
    walk(tree, "", wanted, &mut out);
    out
}

/// ✏️ The document with `field` of every row of `collection` set to `value`.
fn with_field(tree: &serde_json::Value, collection: &str, field: &str, value: &serde_json::Value) -> En1995Snapshot {
    fn set(tree: &mut serde_json::Value, inside: bool, collection: &str, field: &str, value: &serde_json::Value) {
        match tree {
            serde_json::Value::Object(fields) => {
                for (name, entry) in fields.iter_mut() {
                    if inside && name == field && entry.is_number() {
                        *entry = value.clone();
                    }
                    let inside = if entry.is_array() { name == collection } else { inside };
                    set(entry, inside, collection, field, value);
                }
            }
            serde_json::Value::Array(rows) => rows.iter_mut().for_each(|row| set(row, inside, collection, field, value)),
            _ => {}
        }
    }
    let mut changed = tree.clone();
    set(&mut changed, false, collection, field, value);
    serde_json::from_value(changed).unwrap_or_else(|e| panic!("{collection}.{field} = {value}: {e}"))
}

/// 📏️ Every length of the showcase at zero, below zero and very large: the document is evaluated and drawn without ending the app.
#[test]
fn every_length_at_zero_below_zero_and_very_large_is_evaluated_and_drawn() {
    let tree = serde_json::to_value(En1995Snapshot::full_showcase()).expect("json");
    let lengths = number_fields(&tree, &|name, value| name.ends_with('M') && !name.ends_with("PerM") && value.is_f64());
    assert!(lengths.len() >= 55, "{lengths:?}");
    for (collection, field) in &lengths {
        for value in [0.0, -1.0, 1e6] {
            evaluate_and_draw(&with_field(&tree, collection, field, &serde_json::json!(value)));
        }
    }
}

/// ⏱️ Every count and every duration of the showcase at 0, 1, 1e9 and the largest value: evaluated and drawn within a fixed time.
#[test]
fn every_count_and_duration_up_to_the_largest_is_evaluated_and_drawn_in_time() {
    const BUDGET: std::time::Duration = std::time::Duration::from_secs(20);
    let tree = serde_json::to_value(En1995Snapshot::full_showcase()).expect("json");
    let counts = number_fields(&tree, &|name, value| value.is_u64() && name != "serviceClass");
    let durations = number_fields(&tree, &|name, _| name.ends_with("DurationS") || name.ends_with("Years"));
    assert_eq!((counts.len(), durations.len()), (10, 3), "{counts:?} {durations:?}");
    let timed = |collection: &str, field: &str, value: serde_json::Value| {
        let document = with_field(&tree, collection, field, &value);
        let started = std::time::Instant::now();
        evaluate_and_draw(&document);
        assert!(started.elapsed() < BUDGET, "{collection}.{field} = {value}: {:?}", started.elapsed());
    };
    for (collection, field) in &counts {
        for value in [0, 1, 1_000_000_000, u32::MAX] {
            timed(collection, field, serde_json::json!(value));
        }
    }
    for (collection, field) in &durations {
        for value in [0.0, 1.0, 1e9, f64::MAX] {
            timed(collection, field, serde_json::json!(value));
        }
    }
}
