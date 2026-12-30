pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_en1998_editor::modes::edit::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_en1998_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn en1998_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_en1998_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<En1998PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<En1998PlayApp>>;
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
        let mut app = new_app_with_registry::<EditorApp<En1998PlayApp>>(en1998_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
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
    
    pub async fn dispatch(app: &mut NormApp, command: En1998Command) -> InvocationResult {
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

    /// 🔁️ Repaints `body_key` the way the host does until the live evaluation behind it has settled: one paint waits only `PAINT_BUDGET` for it.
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
use semio_s_artifact_norm_en1998_editor::commands::selected_check;
use semio_s_artifact_norm_en1998_editor::commands::set_field;
use semio_s_artifact_norm_en1998_editor::modes::edit::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_artifact_norm_en1998_editor::modes::edit::windows::diagrams;
use semio_s_artifact_norm_en1998_editor::modes::edit::windows::viewport;
use semio_s_artifact_norm_en1998_editor::panels::catalogue as catalogue_panel;
use semio_s_artifact_norm_en1998_editor::panels::document as document_panel;
use semio_s_artifact_norm_en1998_editor::panels::inspection as inspection_panel;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_plugin::InteractiveJobClassification;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_en1998_app();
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
/// 🎯️ One value per `En1998Command` row â the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<En1998Command> {
    vec![
        En1998Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(En1998Command::command_id).collect();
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
/// of the three payload shapes involves the per-standard `En1998Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pinned_wire_bytes() {
    let hex = |command: &En1998Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&En1998Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&En1998Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion ðï¸CommandSurface

//#region ðï¸Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_en1998_app();
    assert_eq!(definition.modes.len(), 3);
    assert_eq!(definition.window_kinds.len(), 8);
    for body_key in [document_panel::BODY_ARTIFACT, catalogue_panel::BODY_CATALOGUE, inspection_panel::BODY_INSPECTION] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT)));
}

/// 🔌️ Port recipe: every norm app declares `model:in`/`report:out` alongside the implicit document
/// ports, and `report:out` is pinned to this family's already-declared artifact kind.
#[semio_framework_async_macros::async_test]
async fn declares_model_in_and_report_out_ports() {
    let ports = create_en1998_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, "norm.en1998.play.nope").await.contains("Unknown body"));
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
/// 🧮️ `setSelectedCheckId` is Results-window-config-only â it must dispatch cleanly and never touch the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1998Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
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
    context::dispatch(&mut app, En1998Command::SetField(set_field::SetField { path: "annex".into(), value_json: "\"En\"".into() })).await;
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
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1998Command::SetField(set_field::SetField { path: "annex".into(), value_json: "\"De\"".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_artifact_norm_en1998_inferences::evaluate(&edited);
    assert_eq!(*<En1998Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold");
    let worst = semio_s_plugin_norm_compliance::governing_check(&expected.checks).expect("the edited document still has checks");
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!context::is_pending(&rendered), "the live evaluation of the edited document settles: {rendered}");
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let report = semio_s_artifact_norm_en1998_inferences::evaluate(&En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1998Family>::new(En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}
//#endregion 🛰️LiveWiring

semio_plugin::history_edit_acceptance_law!("norm", crate::En1998PlayApp, || semio_plugin::App { definition: crate::create_en1998_app(), examples: Vec::new() }, "../../..");

#[test]
fn every_handle_write_of_the_structures_subject_resolves_to_a_typed_set_field_rule() {
    let document = En1998Snapshot::compliant_de_structures();
    let report = semio_s_artifact_norm_en1998_inferences::evaluate(&document);
    let scene = viewport::scene_of(&document, &report);
    let selection: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let rules = semio_s_artifact_norm_en1998_mutations::EDIT_RULES;
    let normalised = |path: &str| {
        let mut out = String::new();
        let mut rest = path;
        while let Some(start) = rest.find("[id=") {
            let end = rest[start..].find(']').map_or(rest.len(), |i| start + i);
            out.push_str(&rest[..start]);
            out.push_str("[]");
            rest = &rest[(end + 1).min(rest.len())..];
        }
        out + rest
    };
    let handles = viewport::handles_of(&document, &selection);
    assert!(handles.iter().any(|h| h.id == "pier-1:h") && handles.iter().any(|h| h.id == "tk-1:t") && handles.iter().any(|h| h.id == "tw-1:base:k"));
    let mut unresolved = Vec::new();
    for handle in &handles {
        for write in handle.writes_at(0.0) {
            let path = normalised(&write.path);
            if !rules.set_field.iter().any(|rule| rule.path == path) {
                unresolved.push(format!("{}: {path}", handle.id));
            }
        }
    }
    assert!(unresolved.is_empty(), "handle writes without a typed kind: {unresolved:?}");
    for annotation in &scene.annotations {
        if let semio_s_plugin_norm_structural_scene::Annotation::Dimension { binding: Some(binding), .. } = annotation {
            let path = normalised(&binding.path);
            assert!(rules.set_field.iter().any(|rule| rule.path == path), "dimension {} writes {path}", annotation.id());
        }
    }
}

#[test]
fn every_handle_write_dimension_and_marker_binding_has_a_bilingual_typed_field_spec() {
    use semio_s_plugin_norm_app_surface::FieldKind;
    let document = En1998Snapshot::full_showcase();
    let report = semio_s_artifact_norm_en1998_inferences::evaluate(&document);
    let scene = viewport::scene_of(&document, &report);
    let selection: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let mut paths: Vec<String> = Vec::new();
    for handle in viewport::handles_of(&document, &selection) {
        paths.extend(handle.writes_at(0.0).into_iter().map(|write| write.path));
    }
    for annotation in &scene.annotations {
        if let semio_s_plugin_norm_structural_scene::Annotation::Dimension { binding: Some(binding), .. } = annotation {
            paths.push(binding.path.clone());
        }
    }
    for diagram in semio_s_artifact_norm_en1998_scene::diagrams(&document, &report, None) {
        paths.extend(diagram.markers.iter().filter_map(|marker| marker.binding.as_ref().map(|binding| binding.path.clone())));
    }
    assert!(!paths.is_empty());
    let mut bad = Vec::new();
    for path in paths {
        let mut templated = String::new();
        let mut rest = path.as_str();
        while let Some(start) = rest.find("[id=") {
            let end = rest[start..].find(']').map_or(rest.len(), |i| start + i);
            templated.push_str(&rest[..start]);
            templated.push_str("[0]");
            rest = &rest[(end + 1).min(rest.len())..];
        }
        templated.push_str(rest);
        match crate::field_meta::en1998_field_meta(&templated) {
            Some(spec) if !spec.label.en.is_empty() && !spec.label.de.is_empty() && !matches!(spec.kind, FieldKind::Inferred | FieldKind::Text) => {}
            _ => bad.push(path),
        }
    }
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "bound paths without a bilingual typed FieldSpec: {bad:?}");
}

#[test]
fn the_new_document_palette_offers_the_full_showcase_and_its_dsl_round_trips_to_the_committed_fixture() {
    let source = <En1998PlayApp as semio_plugin::ArtifactEditor>::examples().into_iter().find(|example| example.id() == "full-showcase").expect("the palette offers the full showcase");
    let showcase = En1998Snapshot::full_showcase();
    assert_eq!(semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(&source.document()).expect("the palette entry parses"), showcase);
    assert_eq!(semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_snapshot_json(&semio_s_artifact_norm_en1998_io::text::snapshot::encode_en1998_snapshot_json(&showcase)).expect("the JSON twin parses"), showcase);
}

//#region ♿️ScreenReader
/// ♿️ Every check row, scene entity, handle and diagram of the default document has an accessible node (label, role, value or position) in English and German.
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = <En1998Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities);
    let diagrams = semio_s_artifact_norm_en1998_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

/// 🎪️ The seismic-showcase DSL asset is offered by the palette with an English and a German title, decodes to the committed showcase document, evaluates and projects scene entities and diagrams without panicking.
#[test]
fn the_seismic_showcase_asset_decodes_to_the_showcase_fixture_and_evaluates_with_scene_and_diagrams() {
    let source = <En1998PlayApp as semio_plugin::ArtifactEditor>::examples().into_iter().find(|example| example.id() == "seismic-showcase").expect("the palette offers the showcase asset");
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        assert!(!source.label().resolve(semio_ui_locale::Terminology::Native, locale).trim().is_empty());
    }
    let document = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(&source.document()).expect("the showcase asset parses");
    assert_eq!(document, En1998Snapshot::full_showcase());
    let report = <En1998Family as semio_s_plugin_norm_compliance::NormFamily>::evaluate(&document);
    assert!(!report.checks.is_empty());
    let scene = viewport::scene_of(&document, &report);
    assert!(!scene.entities.is_empty());
    assert!(!semio_s_artifact_norm_en1998_scene::diagrams(&document, &report, None).is_empty());
}

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<En1998PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

/// 🔤️ The form offers every load category with the names the drawing shows, from the same fixture.
#[test]
fn the_form_names_load_categories_as_the_drawing_does() {
    use semio_s_plugin_norm_app_surface::FieldKind;
    let names: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/drawing-names.json")).expect("names");
    let expected: Vec<_> = names["categories"].as_array().expect("rows").iter().map(|row| [row["value"].as_str(), row["en"].as_str(), row["de"].as_str()].map(Option::unwrap)).collect();
    for path in ["buildings[0].storeys[0].variables[0].category", "bridges[0].variables[0].category", "towers[0].variables[0].category"] {
        let Some(FieldKind::Choice(choices)) = crate::field_meta::en1998_field_meta(path).map(|spec| spec.kind) else { panic!("{path}") };
        assert_eq!(choices.iter().map(|choice| [choice.value, choice.label_en, choice.label_de]).collect::<Vec<_>>(), expected, "{path}");
    }
}
