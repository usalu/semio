pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_en1992_editor::modes::edit::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_en1992_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn en1992_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_en1992_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<En1992PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<En1992PlayApp>>;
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
        let mut app = new_app_with_registry::<EditorApp<En1992PlayApp>>(en1992_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta("local").instance_id));
        NormApp(app, scope)
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it was
    /// driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
    pub fn close(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }
    
    pub async fn dispatch(app: &mut NormApp, command: En1992Command) -> InvocationResult {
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

    /// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does, draining
    /// EVERY result page: a bare `maintenance_step` loop retires nothing and turns a publication fault
    /// into a silent timeout, which is exactly how ticket 26/09/18 slice B2b lost the real cause.
    pub async fn settle(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
    }
    
    pub async fn render(app: &mut NormApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &semio_s_plugin_norm_app_surface::headless_view(body_key), app.1.cx()).await.expect("render projection")
    }
}

use crate::*;
use semio_plugin::PluginApp;
use semio_s_artifact_norm_en1992_editor::commands::selected_check;
use semio_s_artifact_norm_en1992_editor::commands::set_field;
use semio_s_artifact_norm_en1992_editor::modes::edit::windows::standard::standard;
use semio_s_artifact_norm_en1992_editor::modes::edit::windows::diagrams;
use semio_s_artifact_norm_en1992_editor::modes::edit::windows::viewport;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_artifact_norm_en1992_editor::panels::catalogue as catalogue_panel;
use semio_s_artifact_norm_en1992_editor::panels::document as document_panel;
use semio_s_artifact_norm_en1992_editor::panels::inspection as inspection_panel;
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_plugin::InteractiveJobClassification;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_en1992_app();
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

//#region ðï¸CommandSurface
/// 🎯️ One value per `En1992Command` row â the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<En1992Command> {
    vec![
        En1992Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(En1992Command::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids, vec!["setSelectedCheckId"]);
}

/// 🧷️ The permanent wire guard: every row round-trips textâbinary and prints under its own declared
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
/// could have silently rewritten â the fieldless `Evaluate` (was a unit variant) and both `Option`
/// cases of `SetSelectedCheckId`. Hex is the pinned baseline;
/// these bytes are identical for all fifteen norm apps because none
/// of the three payload shapes involves the per-standard `En1992Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pinned_wire_bytes() {
    let hex = |command: &En1992Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&En1992Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&En1992Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion ðï¸CommandSurface

//#region ðï¸Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_en1992_app();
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
    let ports = create_en1992_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, "norm.en1992.play.nope").await.contains("Unknown body"));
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
//#endregion ðï¸Manifest

//#region ðï¸Behavior
#[test]
fn outliner_selection_declares_the_same_results_target_as_publication() {
    use semio_plugin::{ArtifactEditor, ViewModel, ViewWindowInstance};
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("outliner".into());
    view.window_instances = vec![ViewWindowInstance { id: "outliner".into(), window_kind_id: "outliner-kind".into() }, ViewWindowInstance { id: "results".into(), window_kind_id: standard().window_id(StandardWindow::Checks).into() }];
    let target = En1992PlayApp::retained_window_config_target("setSelectedCheckId", Some(&view)).unwrap().unwrap();
    assert_eq!(target, ("results", standard().window_id(StandardWindow::Checks)));
    assert_eq!(view.window_id.as_deref(), Some("outliner"));
    assert!(En1992PlayApp::retained_window_config_target("setField", Some(&view)).unwrap().is_none());
    view.window_instances.pop();
    assert!(En1992PlayApp::retained_window_config_target("setSelectedCheckId", Some(&view)).is_err());
}

/// 🧮️ `setSelectedCheckId` is Results-window-config-only â it must dispatch cleanly and never touch the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    let result = context::dispatch(&mut app, En1992Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert!(result.mutations.is_empty(), "a Results-window-config-only command must emit no document operations");
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let result = context::dispatch(&mut app, En1992Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c1".into()) })).await;
    assert!(result.mutations.is_empty());
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1992Command::SetField(set_field::SetField { path: "title".into(), value_json: "\"wave3\"".to_string() })).await;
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
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut app.0, "report:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export report:out");
    let semio_plugin::MediaPayload::Structured { schema, json } = media.payload else { panic!("expected a structured payload") };
    assert_eq!(schema, semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT));
    let value: serde_json::Value = serde_json::from_str(&json).expect("report json parses");
    let checks = value.get("checks").or_else(|| value.get("Checks")).expect("checks array");
    assert!(checks.as_array().map(|a| !a.is_empty()).unwrap_or(false));
    context::close(&mut app);
}
//#endregion ðï¸Behavior

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1992Command::SetField(set_field::SetField { path: "title".into(), value_json: "\"wave3\"".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_plugin_norm_compliance::incremental_evaluation::owned::<En1992Family>(&edited, semio_s_artifact_norm_en1992_inferences::evaluate(&edited));
    assert_eq!(*<En1992Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold filed under its owners");
    use semio_s_plugin_norm_compliance::CheckStatus;
    let applicable = |check: &semio_s_plugin_norm_compliance::CheckResult| check.status != CheckStatus::NotApplicable;
    let worst = expected.checks.iter().enumerate().min_by(|(i, a), (j, b)| applicable(b).cmp(&applicable(a)).then(b.utilization.total_cmp(&a.utilization)).then(i.cmp(j))).map(|(_, check)| check).expect("the edited document still has checks");
    let rendered = context::render(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let document = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let entity = document.members[0].id.clone();
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1992Family>::new(document, None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}
//#endregion 🛰️LiveWiring

semio_plugin::history_edit_acceptance_law!("norm", crate::En1992PlayApp, || semio_plugin::App { definition: crate::create_en1992_app(), examples: Vec::new() }, "../../..");

//#region ♿️ScreenReader
/// ♿️ Every check row, scene entity, handle and diagram of the default document has an accessible node (label, role, value or position) in English and German.
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = <En1992Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities, &<En1992Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live()));
    let diagrams = semio_s_artifact_norm_en1992_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

/// 🎪️ The full showcase populates every collection and every nested collection of the snapshot, and the palette offers it.
#[test]
fn the_full_showcase_populates_every_collection_and_is_in_the_palette() {
    let d = semio_s_artifact_norm_en1992_showcase::full_showcase();
    assert!(!d.concrete_grades.is_empty() && !d.reinforcement_grades.is_empty() && !d.prestress_steels.is_empty() && !d.members.is_empty() && !d.anchors.is_empty() && !d.placements.is_empty() && !d.cases.is_empty());
    assert!(d.members.iter().any(|m| !m.stud_rows.is_empty()) && d.members.iter().any(|m| !m.openings.is_empty()) && d.members.iter().any(|m| !m.section_points.is_empty() && !m.bars.is_empty() && !m.tendon_points.is_empty()));
    assert!(<En1992PlayApp as semio_plugin::ArtifactEditor>::examples().iter().any(|e| e.id() == "full-showcase"));
}

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<En1992PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
