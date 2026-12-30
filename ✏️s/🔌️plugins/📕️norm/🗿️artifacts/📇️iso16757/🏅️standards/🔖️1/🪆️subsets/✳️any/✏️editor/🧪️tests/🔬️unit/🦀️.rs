pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_iso16757_editor::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_iso16757_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn iso16757_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_iso16757_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<Iso16757PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<Iso16757PlayApp>>;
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
        let mut app = new_app_with_registry::<EditorApp<Iso16757PlayApp>>(iso16757_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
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
    
    pub async fn dispatch(app: &mut NormApp, command: Iso16757Command) -> InvocationResult {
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

    /// ⏳️ Whether a rendered checks tree still shows the pending evaluation row.
    pub fn is_pending(rendered: &str) -> bool {
        rendered.contains("norm-checks.summary.pending") || rendered.contains("Evaluating…") || rendered.contains("Berechnung läuft…")
    }

    /// ⏳️ Repaints `body_key` the way the host does, until the live evaluation behind it has settled: a paint waits only `PAINT_BUDGET` for the retained session, so the first paint of a heavy document shows the pending state and a later one the finished checks. Bounded, so a stuck evaluation fails the caller instead of hanging it.
    pub async fn render_settled(app: &mut NormApp, body_key: &str) -> String {
        let mut rendered = render(app, body_key).await;
        for _ in 0..600 {
            if !is_pending(&rendered) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            rendered = render(app, body_key).await;
        }
        rendered
    }
}

use crate::*;
use semio_plugin::PluginApp;
use semio_s_artifact_norm_iso16757_editor::commands::selected_check;
use semio_s_artifact_norm_iso16757_editor::commands::set_field;
use semio_s_artifact_norm_iso16757_editor::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_artifact_norm_iso16757_editor::windows::{diagrams, viewport};
use semio_s_artifact_norm_iso16757_editor::panels::catalogue as catalogue_panel;
use semio_s_artifact_norm_iso16757_editor::panels::document as document_panel;
use semio_s_artifact_norm_iso16757_editor::panels::inspection as inspection_panel;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_plugin::InteractiveJobClassification;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_iso16757_app();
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
/// 🎯️ One value per `Iso16757Command` row — the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<Iso16757Command> {
    vec![
        Iso16757Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
        Iso16757Command::SetField(crate::commands::set_field::SetField { path: "partNumberInputs.dn".into(), value_json: "50".into() }),
        Iso16757Command::InsertItem(crate::commands::insert_item::InsertItem { path: "catalogue.productGroups".into(), index: 0, value_json: None }),
        Iso16757Command::RemoveItem(crate::commands::remove_item::RemoveItem { path: "catalogue.productGroups".into(), index: 0 }),
        Iso16757Command::ApplyRemedy(crate::commands::apply_remedy::ApplyRemedy { check_id: String::new(), remedy_index: 0 }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(Iso16757Command::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids, vec!["setSelectedCheckId", "setField", "insertItem", "removeItem", "applyRemedy"]);
}

/// 🧷️ The permanent wire guard: every row round-trips text↔binary and prints under its own declared
/// kebab wire keyword (which is deliberately NOT the camelCase `command_id`).
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary_under_its_declared_wire_keyword() {
    let keywords = ["selected-check", "set-field", "insert-item", "remove-item", "apply-remedy"];
    for (command, keyword) in every_command().into_iter().zip(keywords) {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
        let printed = semio_os_kernel::OpText::print_op(&command);
        assert!(printed.starts_with(keyword), "row {} printed {printed:?}, expected keyword {keyword}", command.command_id());
    }
}

/// 🧷️ Pins the exact pre-migration bytes for the rows whose shape the `app_commands!` decomposition
/// could have silently rewritten — the fieldless `Evaluate` (was a unit variant) and both `Option`
/// cases of `SetSelectedCheckId`. Hex copied verbatim from the ticket's
/// `🧪️wire-baseline-before.txt`; these bytes are identical for all fifteen norm apps because none
/// of the three payload shapes involves the per-standard `Iso16757Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let hex = |command: &Iso16757Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&Iso16757Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&Iso16757Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_iso16757_app();
    assert_eq!(definition.modes.len(), 3);
    assert_eq!(definition.window_kinds.len(), 7);
    for body_key in [document_panel::BODY_ARTIFACT, catalogue_panel::BODY_CATALOGUE, inspection_panel::BODY_INSPECTION] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT)));
}

/// 🔌️ Port recipe: every norm app declares `model:in`/`report:out` alongside the implicit document
/// ports, and `report:out` is pinned to this family's already-declared artifact kind.
#[semio_framework_async_macros::async_test]
async fn declares_model_in_and_report_out_ports() {
    let ports = create_iso16757_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    assert!(crate::unit_tests::context::render(&mut app, "norm.iso16757.play.nope").await.contains("Unknown body"));
    crate::unit_tests::context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn every_declared_body_key_renders() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let signature: Vec<String> = semio_s_artifact_norm_iso16757_editor::handcrafted::SIGNATURE_ROLES.iter().map(|role| semio_s_artifact_norm_iso16757_editor::handcrafted::Surface::Play.body_key(role)).collect();
    for body_key in signature.iter().map(String::as_str).chain([viewport::BODY_VIEWPORT, diagrams::BODY_DIAGRAMS, standard().body_key(StandardWindow::Checks, false), document_panel::BODY_ARTIFACT, catalogue_panel::BODY_CATALOGUE, inspection_panel::BODY_INSPECTION]) {
        assert!(!crate::unit_tests::context::render(&mut app, body_key).await.contains("Unknown body"), "{body_key} must render its own node");
    }
    crate::unit_tests::context::close(&mut app);
}
//#endregion 🔖️Manifest

//#region 🔖️Behavior
/// 🧩️ The `NormFamily` binding lives here now (it was in the constitutional `op` crate) it
/// names `evaluate`, so it belongs beside the compute it binds.
#[semio_framework_async_macros::async_test]
async fn norm_family_evaluate_matches_host() {
    let doc = Iso16757Snapshot::default();
    let host = Host::live(doc, &live());
    assert!(!host.report().checks.is_empty());
    assert_eq!(<Iso16757Family as semio_s_plugin_norm_compliance::NormFamily>::family_id(), semio_s_plugin_norm_compliance::NormFamilyId::Iso16757);
}

/// 🧮️ `setSelectedCheckId` is Results-window-config-only — it must dispatch cleanly and never touch the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    crate::unit_tests::context::dispatch(&mut app, Iso16757Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    crate::unit_tests::context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    crate::unit_tests::context::dispatch(&mut app, Iso16757Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c1".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a view action must never mutate the document");
    crate::unit_tests::context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    crate::unit_tests::context::dispatch(&mut app, Iso16757Command::SetField(set_field::SetField { path: "selection.classId".into(), value_json: "\"class-wave3\"".to_string() })).await;
    let edited = app.snapshot().expect("projection");
    assert_ne!(edited, base, "the concrete setter moved the document");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), base);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), edited);
    crate::unit_tests::context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn type5_draft_sets_and_clears_the_selected_variant() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    let product = &base.catalogue.products[0];
    let variant = &product.variants[0].id;
    let geometry = base.geometry.objects.keys().next().unwrap();
    let path = format!("catalogue.products[id={}].variants[id={variant}].type5Draft", product.id);
    let draft = |geometry: &str| format!("Geometry ID = {geometry}\nRecognition = \nAssessor = \nAssessed at (UTC) = ");
    context::dispatch(&mut app, Iso16757Command::SetField(set_field::SetField { path: path.clone(), value_json: draft(geometry) })).await;
    let authored = app.snapshot().expect("projection");
    assert_eq!(authored.catalogue.products[0].variants[0].type5.as_ref().unwrap().geometry_id, *geometry);
    assert_eq!(authored.catalogue.products[0].type5, product.type5);
    context::dispatch(&mut app, Iso16757Command::SetField(set_field::SetField { path, value_json: draft("") })).await;
    let cleared = app.snapshot().expect("projection");
    assert_eq!(cleared.catalogue.products[0].variants[0].type5, None);
    context::close(&mut app);
}

/// 🎞️ `report:out` dumps the currently computed `CheckReport` as a `Structured` media payload.
#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<Iso16757PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

/// 🛂️ A value the document refuses never reaches the store: the command is refused, nothing changes and the app takes the next edit.
#[semio_framework_async_macros::async_test]
async fn a_refused_value_is_refused_before_the_store_and_the_app_lives_on() {
    let mut app = context::app_with_registry().await;
    let receiver = semio_plugin::artifact_app_laws::meta("local").instance_id;
    context::dispatch(&mut app, Iso16757Command::InsertItem(crate::commands::insert_item::InsertItem { path: "catalogue.productGroups".into(), index: 0, value_json: None })).await;
    let base = app.snapshot().expect("projection");
    let first_row = |snapshot: &Iso16757Snapshot, path: &str| {
        let tree = semio_framework_value::ToValue::to_value(snapshot);
        let rows = path.split('.').fold(&tree, |node, key| node.get(key).expect("collection"));
        semio_framework_pack_json::to_json_string(&rows.as_array().expect("rows")[0])
    };
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &Iso16757Command::InsertItem(crate::commands::insert_item::InsertItem { path: "catalogue.productGroups".into(), index: 0, value_json: Some(first_row(&base, "catalogue.productGroups")) }), &semio_plugin::artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let refusal = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.err().expect("the value is refused");
    assert!(format!("{refusal:?}").contains("norm.editor.value-refused"), "{refusal:?}");
    assert_eq!(app.snapshot().expect("projection"), base);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let undone = app.snapshot().expect("projection");
    context::dispatch(&mut app, Iso16757Command::InsertItem(crate::commands::insert_item::InsertItem { path: "catalogue.productGroups".into(), index: 0, value_json: None })).await;
    assert_ne!(app.snapshot().expect("projection"), undone, "the app takes the next edit");
    context::close(&mut app);
}
