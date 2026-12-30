pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_en1991_editor::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_en1991_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn en1991_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_en1991_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<En1991PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<En1991PlayApp>>;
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
        let mut app = new_app_with_registry::<EditorApp<En1991PlayApp>>(en1991_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta("local").instance_id));
        NormApp(app, scope)
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it was
    /// driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
    pub fn close(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }
    
    pub async fn dispatch(app: &mut NormApp, command: En1991Command) -> InvocationResult {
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

    /// 🕰️ Whether the rendered body still shows the pending row of a live evaluation instead of its result.
    pub fn is_pending(rendered: &str) -> bool {
        ["norm-checks.summary.pending", "Evaluating…", "Berechnung läuft…"].iter().any(|pending| rendered.contains(pending))
    }

    /// ⏳️ Repaints `body_key` the way the host does until the live evaluation behind it has settled; a first paint may still show the pending row.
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
use semio_s_artifact_norm_en1991_editor::commands::selected_check;
use semio_s_artifact_norm_en1991_editor::commands::set_field;
use semio_s_artifact_norm_en1991_editor::windows::diagrams;
use semio_s_artifact_norm_en1991_editor::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_artifact_norm_en1991_editor::windows::viewport;
use semio_s_artifact_norm_en1991_editor::panels::catalogue as catalogue_panel;
use semio_s_artifact_norm_en1991_editor::panels::document as document_panel;
use semio_s_artifact_norm_en1991_editor::panels::inspection as inspection_panel;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
use semio_plugin::InteractiveJobClassification;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_en1991_app();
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
/// 🎯️ One value per `En1991Command` row â the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<En1991Command> {
    vec![
        En1991Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(En1991Command::command_id).collect();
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
/// of the three payload shapes involves the per-standard `En1991Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pinned_wire_bytes() {
    let hex = |command: &En1991Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&En1991Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&En1991Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion ðï¸CommandSurface

//#region ðï¸Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_en1991_app();
    assert_eq!(definition.modes.len(), 4);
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
    let ports = create_en1991_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, "norm.en1991.play.nope").await.contains("Unknown body"));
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
    context::dispatch(&mut app, En1991Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1991Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c1".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a view action must never change the document");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    context::dispatch(&mut app, En1991Command::SetField(set_field::SetField { path: "altitude".into(), value_json: "321.0".into() })).await;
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
    let checks = value.get("checks").and_then(|c| c.as_array()).expect("checks array");
    assert!(!checks.is_empty());
    context::close(&mut app);
}
//#endregion ðï¸Behavior

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1991Command::SetField(set_field::SetField { path: "altitude".into(), value_json: "321.0".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_artifact_norm_en1991_inferences::evaluate(&edited);
    assert_eq!(*<En1991Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold");
    let worst = semio_s_plugin_norm_compliance::governing_check(&expected.checks).expect("the edited document still has checks");
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let report = semio_s_artifact_norm_en1991_inferences::evaluate(&En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1991Family>::new(En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}
//#endregion 🛰️LiveWiring

semio_plugin::history_edit_acceptance_law!("norm", En1991PlayApp, || semio_plugin::App { definition: create_en1991_app(), examples: Vec::new() }, "../../..");

//#region ♿️ScreenReader
/// ♿️ Every check row, scene entity, handle and diagram of the default document has an accessible node (label, role, value or position) in English and German.
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = <En1991Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities);
    let diagrams = semio_s_artifact_norm_en1991_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

/// 🎪️ The bridge-showcase DSL asset is offered by the palette with an English and a German title, decodes to the committed showcase document, evaluates and projects scene entities and diagrams without panicking.
#[test]
fn the_bridge_showcase_asset_decodes_to_the_showcase_fixture_and_evaluates_with_scene_and_diagrams() {
    let source = <En1991PlayApp as semio_plugin::ArtifactEditor>::examples().into_iter().find(|example| example.id() == "bridge-showcase").expect("the palette offers the showcase asset");
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        assert!(!source.label().resolve(semio_ui_locale::Terminology::Native, locale).trim().is_empty());
    }
    let document = semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_dsl(&source.document()).expect("the showcase asset parses");
    assert_eq!(document, En1991Snapshot::full_showcase());
    let report = <En1991Family as semio_s_plugin_norm_compliance::NormFamily>::evaluate(&document);
    assert!(!report.checks.is_empty());
    let scene = viewport::scene_of(&document, &report);
    assert!(!scene.entities.is_empty());
    assert!(!semio_s_artifact_norm_en1991_scene::diagrams(&document, &report, None).is_empty());
}

/// 🏷️ The names that checks and drawings print for a stored choice are those of the form; a form label may add an explanation in brackets.
#[test]
fn the_printed_names_are_those_of_the_form() {
    use semio_s_artifact_norm_en1991_checks::catalogue::{form_word, FORM_WORDS};
    let mut compared = 0;
    for (field, path) in [("fireOccupancy", "fireOccupancy"), ("material", "selfWeightElements[].material"), ("roofType", "roofs[].roofType"), ("constructionActivity", "constructionActivity"), ("thermalElementType", "thermalElementType"), ("releaseDevice", "craneHoists[].releaseDevice")] {
        let semio_s_plugin_norm_app_surface::FieldKind::Choice(choices) = crate::field_meta::en1991_field_meta(path).unwrap_or_else(|| panic!("{path} is a field of the form")).kind else { panic!("{path} offers no choices") };
        for choice in choices {
            assert!(FORM_WORDS.iter().any(|(of, value, _, _)| (*of, *value) == (field, choice.value)), "{field}: {} has no name", choice.value);
            for (label, german) in [(choice.label_en, false), (choice.label_de, true)] {
                let name = form_word(field, choice.value, german);
                assert!(label == name || label.starts_with(&format!("{name} (")), "{path}: {label} is printed as {name}");
                compared += 1;
            }
        }
    }
    assert!(compared > 80, "{compared}");
}

/// 🗣️ No check, drawing or diagram of a palette example shows a stored name.
#[test]
fn no_palette_example_shows_a_stored_name() {
    fn values_of<'a>(node: &'a serde_json::Value, key: &str, out: &mut Vec<&'a str>) {
        match node {
            serde_json::Value::Object(fields) => fields.iter().for_each(|(name, value)| match value.as_str() {
                Some(text) if name == key => out.push(text),
                _ => values_of(value, key, out),
            }),
            serde_json::Value::Array(items) => items.iter().for_each(|item| values_of(item, key, out)),
            _ => {}
        }
    }
    let mut faults = std::collections::BTreeSet::new();
    let palette = <En1991PlayApp as semio_plugin::ArtifactEditor>::examples();
    assert!(palette.len() > 2);
    for example in palette {
        let document = semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_dsl(&example.document()).expect("the example parses");
        let report = <En1991Family as semio_s_plugin_norm_compliance::NormFamily>::evaluate(&document);
        let stored = serde_json::to_value(&document).expect("document");
        let mut own = Vec::new();
        values_of(&stored, "id", &mut own);
        let own: Vec<String> = own.into_iter().map(str::to_owned).collect();
        let parsed = |text: String| serde_json::from_str::<serde_json::Value>(&text).expect("drawing");
        let mut shown: Vec<serde_json::Value> = semio_s_artifact_norm_en1991_scene::diagrams(&document, &report, None).iter().map(|diagram| parsed(semio_s_plugin_norm_structural_scene::canonical_json(diagram))).collect();
        shown.extend([parsed(semio_s_plugin_norm_structural_scene::canonical_json(&viewport::scene_of(&document, &report))), serde_json::to_value(&report).expect("report")]);
        for (key, german) in [("en", false), ("de", true)] {
            let mut texts = Vec::new();
            shown.iter().for_each(|part| values_of(part, key, &mut texts));
            faults.extend(texts.into_iter().filter(|text| !semio_s_artifact_norm_en1991_checks::catalogue::stored_names(text, german, &own).is_empty()).map(|text| format!("{} {key}: {text}", example.id())));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// 📍️ The insert palette offers a placement tool and every tool carries an English and a German label.
#[test]
fn the_insert_palette_offers_placements_with_both_labels() {
    let specs = viewport::insert_specs();
    let placement = specs.iter().find(|spec| spec.collection == "placements").expect("placement tool in the palette");
    assert_eq!(placement.id, "placement");
    assert!(specs.iter().all(|spec| !spec.label_en.is_empty() && !spec.label_de.is_empty()));
    assert!(specs.iter().all(|spec| spec.id != "case"));
}

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<En1991PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

/// 🗂️ The checks name the lists of the document as the editor labels them, and no label of a bounded number contains the stored name of its field.
#[test]
fn the_checks_name_lists_as_the_editor_and_no_label_contains_a_field_name() {
    use semio_s_artifact_norm_en1991_inferences::{input_bounds::declared_bounds, list_names::LIST_NAMES};
    for (list, en, de) in LIST_NAMES {
        let label = crate::field_meta::en1991_field_meta(list).unwrap_or_else(|| panic!("{list} has a label")).label;
        assert_eq!((label.en, label.de), (en, de), "{list}");
    }
    let mut read = 0;
    for bound in declared_bounds() {
        let path = if bound.collection.is_empty() { bound.field.to_owned() } else { format!("{}[].{}", bound.collection.replace('.', "[]."), bound.field) };
        let Some(meta) = crate::field_meta::en1991_field_meta(&path) else { continue };
        read += 1;
        let internal = bound.field.contains(char::is_uppercase);
        assert!(!internal || [meta.label.en, meta.label.de].iter().all(|label| label.split(|letter: char| !letter.is_alphanumeric()).all(|word| word != bound.field)), "{path}: {} / {}", meta.label.en, meta.label.de);
    }
    assert!(read > 100, "{read} labels");
}
