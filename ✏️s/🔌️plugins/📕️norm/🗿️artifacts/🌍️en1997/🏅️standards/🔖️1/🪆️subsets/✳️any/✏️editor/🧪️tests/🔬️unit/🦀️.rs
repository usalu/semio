pub(crate) mod context {
    use crate::*;
    use crate::modes::edit::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_en1997_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn en1997_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_en1997_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<En1997PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<En1997PlayApp>>;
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
        let mut app = new_app_with_registry::<EditorApp<En1997PlayApp>>(en1997_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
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
    
    pub async fn dispatch(app: &mut NormApp, command: En1997Command) -> InvocationResult {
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
use crate::commands::selected_check;
use crate::commands::set_field;
use crate::modes::edit::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use crate::modes::edit::windows::diagrams;
use crate::modes::edit::windows::viewport;
use crate::panels::catalogue as catalogue_panel;
use crate::panels::document as document_panel;
use crate::panels::inspection as inspection_panel;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
use semio_plugin::InteractiveJobClassification;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_en1997_app();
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
/// 🎯️ One value per `En1997Command` row â the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<En1997Command> {
    vec![
        En1997Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(En1997Command::command_id).collect();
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
/// of the three payload shapes involves the per-standard `En1997Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pinned_wire_bytes() {
    let hex = |command: &En1997Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&En1997Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&En1997Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_en1997_app();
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
    let ports = create_en1997_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, "norm.en1997.play.nope").await.contains("Unknown body"));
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
/// 🧮️ `setSelectedCheckId` only changes the config of the Results window: it dispatches cleanly and never touches the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1997Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    for id in [Some("c1".into()), None] {
        context::dispatch(&mut app, En1997Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id })).await;
        assert_eq!(before, app.snapshot().expect("projection"), "a view action must never mutate the document");
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: "designApproach".into(), value_json: "\"da3\"".to_string() })).await;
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
    let report: semio_s_plugin_norm_compliance::CheckReport = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("report json parses");
    assert!(!report.checks.is_empty());
    context::close(&mut app);
}
//#endregion 🔖️Behavior

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: "designApproach".into(), value_json: "\"da3\"".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_plugin_norm_compliance::incremental_evaluation::owned::<En1997Family>(&edited, semio_s_artifact_norm_en1997_inferences::evaluate(&edited));
    assert_eq!(*<En1997Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold");
    let worst = expected.checks.iter().max_by(|a, b| a.utilization.total_cmp(&b.utilization)).expect("the edited document still has checks");
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let report = semio_s_artifact_norm_en1997_inferences::evaluate(&En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1997Family>::new(En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}
//#endregion 🛰️LiveWiring

semio_plugin::history_edit_acceptance_law!("norm", crate::En1997PlayApp, || semio_plugin::App { definition: crate::create_en1997_app(), examples: Vec::new() }, "../../..");

//#region ♿️ScreenReader
/// ♿️ Every check row, scene entity, handle and diagram of the default document has an accessible node (label, role, value or position) in English and German.
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = <En1997Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities);
    let diagrams = semio_s_artifact_norm_en1997_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

/// 🎪️ The full showcase populates every collection (investigations with readings, characteristic bases, layer waters, uplift/heave cases) and the palette offers it.
#[test]
fn the_full_showcase_populates_every_collection_and_is_in_the_palette() {
    let d = semio_s_artifact_norm_en1997_showcase::full_showcase();
    assert!(!d.layers.is_empty() && !d.footings.is_empty() && !d.piles.is_empty() && !d.retaining_walls.is_empty() && !d.slopes.is_empty() && !d.uplift_cases.is_empty() && !d.anchors.is_empty() && !d.embedded_walls.is_empty() && !d.pile_groups.is_empty() && !d.lab_tests.is_empty() && !d.layer_waters.is_empty() && !d.placements.is_empty() && !d.cases.is_empty() && !d.characteristic_bases.is_empty());
    assert!(d.investigations.iter().any(|i| !i.readings.is_empty()) && d.investigations.len() >= 3);
    assert!(<En1997PlayApp as semio_plugin::ArtifactEditor>::examples().iter().any(|e| e.id() == "full-showcase"));
}

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<En1997PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

#[test]
fn registered_family_routes_owned_selection_to_its_committed_live_pool() {
    use semio_s_plugin_norm_compliance::{NormEvaluationFamily, NormFamily, NormOwnedSelection};
    use semio_s_plugin_norm_compliance::incremental_evaluation::{CancelToken, EvaluationSource, SelectionAdvance};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("family-selected.json")).unwrap();
    assert!(<En1997PlayApp as semio_s_plugin_norm_app_surface::NormRetainedEditor>::TOOL_IDS.contains(&fixture["tool"].as_str().unwrap()));
    let source = EvaluationSource { app_instance_id: fixture["instance"].as_u64().unwrap() as u32, generation: fixture["generation"].as_u64().unwrap(), canonical_revision: [fixture["revisionOctet"].as_u64().unwrap() as u8; 32] };
    let request = semio_s_plugin_norm_compliance::LiveRequest::new("window:en1997-owned-family-test", CancelToken::never()).with_source(Some(source));
    let document = En1997Snapshot::default();
    <En1997Family as NormFamily>::live_responsive(&document, std::time::Duration::from_secs(1), &request);
    let mut ids = Vec::with_capacity(4); ids.extend(fixture["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()));
    let allocation = ids.as_ptr(); let capacity = ids.capacity();
    let invalid = EvaluationSource { canonical_revision: [fixture["invalidRevisionOctet"].as_u64().unwrap() as u8; 32], ..source };
    let (error, recovered) = match <En1997Family as NormEvaluationFamily>::admit_owned_selection(request.owner(), invalid, Some(ids), &CancelToken::never(), &|| true) { Err(value) => value, Ok(_) => panic!("wrong source was admitted") };
    assert_eq!(error, fixture["refusal"].as_str().unwrap()); let ids = recovered.unwrap(); assert_eq!((ids.as_ptr(), ids.capacity()), (allocation, capacity));
    let mut run = match <En1997Family as NormEvaluationFamily>::admit_owned_selection(request.owner(), source, Some(ids), &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("committed source was refused") };
    assert_eq!(NormOwnedSelection::step(&mut run, &|| true, &mut |_| {}), SelectionAdvance::Finished);
    let (_, ids, _, _) = NormOwnedSelection::close(run).into_parts(); let ids = ids.unwrap();
    assert_eq!((ids.as_ptr(), ids.capacity()), (allocation, capacity)); assert_eq!(fixture["result"], "finished");
    <En1997Family as NormFamily>::retire_live(request.owner());
}

#[test]
fn registered_family_reservation_does_not_keep_retired_or_evicted_sessions_alive() {
    use semio_s_plugin_norm_compliance::{NormEvaluationFamily, NormFamily};
    use semio_s_plugin_norm_compliance::incremental_evaluation::{CancelToken, EvaluationSource, ReservationPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("family-selected.json")).unwrap();
    let expected: serde_json::Value = serde_json::from_str(include_str!("family-reservation.json")).unwrap();
    let source = EvaluationSource { app_instance_id: fixture["instance"].as_u64().unwrap() as u32, generation: fixture["generation"].as_u64().unwrap(), canonical_revision: [fixture["revisionOctet"].as_u64().unwrap() as u8; 32] };
    let document = En1997Snapshot::default();
    let paint = |window: &str| {
        let request = semio_s_plugin_norm_compliance::LiveRequest::new(&format!("window:{window}"), CancelToken::never()).with_source(Some(source));
        <En1997Family as NormFamily>::live_responsive(&document, std::time::Duration::from_secs(1), &request);
    };
    let window = "en1997-reservation-retire";
    paint(window);
    let mut reservation = match <En1997Family as NormEvaluationFamily>::reserve_window(window, source, Some(Vec::new()), &|| true) { Ok(value) => value, Err(_) => panic!("reservation refused") };
    assert_eq!(<En1997Family as NormEvaluationFamily>::poll_window(window, &mut reservation, false), ReservationPoll::Ready);
    assert_eq!(expected["initial"], "ready");
    <En1997Family as NormFamily>::retire_live(&format!("window:{window}"));
    paint(window);
    assert_eq!(<En1997Family as NormEvaluationFamily>::poll_window(window, &mut reservation, false), ReservationPoll::Superseded);
    assert_eq!(expected["retired"], "superseded");
    assert!(reservation.close().unwrap().is_empty());
    <En1997Family as NormFamily>::retire_live(&format!("window:{window}"));

    let pool = semio_s_plugin_norm_compliance::incremental_evaluation::SessionPool::<En1997Family>::new();
    let window = "en1997-reservation-evict";
    let original = pool.session_of(&format!("window:{window}"), || document.clone());
    original.report_for(&document, &CancelToken::never());
    assert!(original.background_from_source(&document, source).unwrap().is_none());
    drop(original);
    let mut reservation = match pool.reserve_window(window, source, None, &|| true) { Ok(value) => value, Err(_) => panic!("reservation refused") };
    for index in 0..semio_s_plugin_norm_compliance::incremental_evaluation::SessionPool::<En1997Family>::MAX_OWNERS {
        pool.session_of(&format!("window:en1997-reservation-other-{index}"), || document.clone());
    }
    assert_eq!(pool.poll_window(window, &mut reservation, false), ReservationPoll::Superseded);
    assert_eq!(expected["evicted"], "superseded");
    assert!(reservation.close().is_none());
}

#[test]
fn evaluation_request_donates_and_retires_the_original_selection() {
    use semio_framework_action_bus::{admit_original_tool_construction_settled, ToolJobAdmissionDemand};
    use semio_framework_job::{Generation, OperationId, OriginalConstructionAdmission, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use semio_s_plugin_norm_app_surface::{EvaluateUnitsArguments, OriginalEvaluateRequest};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("evaluation-custody.json")).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1997001), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    let mut decoder = caller.admitted_decoder();
    let mut admission = OriginalConstructionAdmission::default();
    let mut output = None;
    let bytes = 2 * std::mem::size_of::<OriginalEvaluateRequest>();
    while output.is_none() {
        caller.turn_with_decoder(stock, &mut decoder, |cx| admit_original_tool_construction_settled(cx, &mut admission, &mut output, ToolJobAdmissionDemand { items: 1, copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: 1 }, |scope| Ok((OriginalEvaluateRequest::new(scope.identity()), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))).unwrap();
    }
    let mut custody = output.unwrap();
    let ids = fixture["units"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let pointer = ids.as_ptr();
    let mut command = En1997Command::EvaluateUnits(EvaluateUnitsArguments { units: Some(ids), reason: fixture["reason"].as_str().unwrap().to_owned() });
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
    assert!(!caller.bare_turn(denied, |cx| custody.receive::<En1997PlayApp>(&mut command, cx)).unwrap());
    let En1997Command::EvaluateUnits(arguments) = &command else { panic!("command") };
    assert_eq!(arguments.units.as_ref().unwrap().as_ptr() == pointer, fixture["deniedPreservesOwner"].as_bool().unwrap());
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(1997002), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    assert_eq!(foreign.turn(stock, |cx| custody.receive::<En1997PlayApp>(&mut command, cx)).is_err(), fixture["foreignRefused"].as_bool().unwrap());
    assert!(caller.turn(stock, |cx| custody.receive::<En1997PlayApp>(&mut command, cx)).unwrap());
    assert_eq!(custody.reason(), Some("manual"));
    let mut loan = None;
    assert!(caller.turn(stock, |cx| custody.take_selection(&mut loan, cx)).unwrap());
    assert_eq!(loan.as_ref().unwrap().as_ref().unwrap().as_ptr(), pointer);
    assert!(custody.close_demand(4096).is_err());
    caller.cancel().cancel_now();
    assert!(caller.turn(stock, |cx| custody.return_selection(&mut loan, cx)).unwrap());
    assert_eq!(fixture["cancelReturnsOwner"], true);
    for _ in 0..65536 { if custody.terminal_is_empty() { break; } caller.turn(stock, |cx| custody.close_step(cx)).unwrap(); }
    assert!(custody.terminal_is_empty());
    for _ in 0..65536 { if admission.terminal_is_empty() { break; } caller.turn_with_decoder(stock, &mut decoder, |cx| admission.close_step(cx)).unwrap(); }
    assert!(admission.terminal_is_empty());
    caller.close_decoder(&mut decoder, stock);
    caller.retire(stock);
    foreign.retire(stock);
}

#[test]
fn evaluation_selection_returns_empty_original_after_cancellation() {
    use semio_framework_action_bus::{admit_original_tool_construction_settled, ToolJobAdmissionDemand};
    use semio_framework_job::{Generation, OperationId, OriginalConstructionAdmission, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use semio_s_plugin_norm_app_surface::{EvaluateUnitsArguments, NormEvaluationSelection, NormSelectionStep};
    use semio_s_plugin_norm_compliance::{NormFamily, incremental_evaluation::{CancelToken, EvaluationSource, LiveRequest}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("evaluation-custody.json")).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1997003), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    let mut decoder = caller.admitted_decoder();
    let mut admission = OriginalConstructionAdmission::default(); let mut output = None;
    let bytes = 2 * std::mem::size_of::<NormEvaluationSelection>();
    while output.is_none() {
        caller.turn_with_decoder(stock, &mut decoder, |cx| admit_original_tool_construction_settled(cx, &mut admission, &mut output, ToolJobAdmissionDemand { items: 1, copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: 1 }, |scope| Ok((NormEvaluationSelection::new(scope.identity()), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))).unwrap();
    }
    let mut selection = output.unwrap();
    let mut command = En1997Command::EvaluateUnits(EvaluateUnitsArguments { units: Some(Vec::new()), reason: "manual".into() });
    assert!(caller.turn(stock, |cx| selection.receive::<En1997PlayApp>(&mut command, cx)).unwrap());
    let source = EvaluationSource { app_instance_id: 37, generation: 9, canonical_revision: [23; 32] };
    let window = "en1997-empty-custody";
    let request = LiveRequest::new("window:en1997-empty-custody", CancelToken::never()).with_source(Some(source));
    <En1997Family as NormFamily>::live_responsive(&En1997Snapshot::default(), std::time::Duration::from_secs(1), &request);
    let mut finished = false;
    for _ in 0..65536 {
        match caller.turn(stock, |cx| selection.advance::<En1997Family>(window, source, "unused", &|| true, cx)).unwrap() {
            NormSelectionStep::Pending => {}, NormSelectionStep::Finished => { finished = true; break; }, _ => panic!("empty selection was not accepted"),
        }
    }
    assert!(finished); assert_eq!(fixture["emptySelection"], "finished");
    let mut producer = Some(String::from("original-paid-owner")); let pointer = producer.as_ref().unwrap().as_ptr();
    let mut displaced: Option<Vec<semio_s_plugin_norm_compliance::CheckResult>> = None;
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(1997004), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    let refused = foreign.turn(stock, |cx| selection.handoff::<En1997Family, String>(window, &mut producer, &mut displaced, &|| true, |_| panic!("foreign dispatch transferred producer"), cx));
    assert!(refused.is_err()); assert_eq!(producer.as_ref().unwrap().as_ptr() == pointer, fixture["foreignHandoffPreserved"].as_bool().unwrap()); assert!(displaced.is_none());
    caller.cancel().cancel_now();
    for _ in 0..65536 { if selection.terminal_is_empty() { break; } caller.turn(stock, |cx| selection.close_step(cx)).unwrap(); }
    assert!(selection.terminal_is_empty());
    <En1997Family as NormFamily>::retire_live(request.owner());
    for _ in 0..65536 { if admission.terminal_is_empty() { break; } caller.turn_with_decoder(stock, &mut decoder, |cx| admission.close_step(cx)).unwrap(); }
    assert!(admission.terminal_is_empty());
    caller.close_decoder(&mut decoder, stock);
    caller.retire(stock);
    foreign.retire(stock);
}

/// 🛂️ A value the document refuses never reaches the store: the command is refused, nothing changes and the app takes the next edit.
#[semio_framework_async_macros::async_test]
async fn a_refused_value_is_refused_before_the_store_and_the_app_lives_on() {
    let mut app = context::app_with_registry().await;
    let receiver = semio_plugin::artifact_app_laws::meta("local").instance_id;
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: "geotechnicalCategory".into(), value_json: "1".into() })).await;
    let base = app.snapshot().expect("projection");
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &En1997Command::SetField(set_field::SetField { path: "geotechnicalCategory".into(), value_json: "6".into() }), &semio_plugin::artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let refusal = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.err().expect("the value is refused");
    assert!(format!("{refusal:?}").contains("norm.editor.value-refused"), "{refusal:?}");
    assert_eq!(app.snapshot().expect("projection"), base);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let undone = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: "geotechnicalCategory".into(), value_json: "3".into() })).await;
    assert_ne!(app.snapshot().expect("projection"), undone, "the app takes the next edit");
    context::close(&mut app);
}
