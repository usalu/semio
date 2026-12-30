pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_din16798_editor::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    /// ✏️ Adapts `create_din16798_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects (framework test context gap,
    /// see w0-f-report.md gap 3 — swap for the canonical helper once it lands).
    pub fn din16798_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_din16798_app(), examples: Vec::new() }
    }
    
    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<Din16798PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<Din16798PlayApp>>;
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
        let mut app = new_app_with_registry::<EditorApp<Din16798PlayApp>>(din16798_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta("local").instance_id));
        NormApp(app, scope)
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it was
    /// driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
    pub fn close(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }
    
    pub async fn dispatch(app: &mut NormApp, command: Din16798Command) -> InvocationResult {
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
use semio_s_plugin_norm_compliance::NormHost;
use semio_s_artifact_norm_din16798_editor::commands::selected_check;
use semio_s_artifact_norm_din16798_editor::commands::set_field;
use semio_s_artifact_norm_din16798_editor::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_artifact_norm_din16798_editor::windows::diagrams;
use semio_s_artifact_norm_din16798_editor::windows::viewport;
use semio_s_artifact_norm_din16798_editor::panels::catalogue as catalogue_panel;
use semio_s_artifact_norm_din16798_editor::panels::document as document_panel;
use semio_s_artifact_norm_din16798_editor::panels::inspection as inspection_panel;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_plugin::InteractiveJobClassification;

#[path = "hourly-original-producer.rs"]
mod hourly_original_producer;
#[path = "hourly-source-destination.rs"]
mod hourly_source_destination;
#[path = "hourly-store-publication.rs"]
mod hourly_store_publication;

#[test]
fn retained_command_dispositions_match_the_language_neutral_oracle() {
    semio_s_plugin_norm_app_surface::retained_disposition_oracle::assert_fixture(VARIANT);
    let definition = create_din16798_app();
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
/// 🎯️ One value per `Din16798Command` row â the whole-command-surface laws below iterate it, so a new row
/// that is not listed here fails `command_ids_cover_every_row`.
fn every_command() -> Vec<Din16798Command> {
    vec![
        Din16798Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_cover_every_row_and_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(Din16798Command::command_id).collect();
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

/// 🧷️ Pins the exact pre-migration bytes for the rows whose shape the `app_commands!` decomposition
/// could have silently rewritten â the fieldless `Evaluate` (was a unit variant) and both `Option`
/// cases of `SetSelectedCheckId`. Hex copied verbatim from the ticket's
/// `ð§ªï¸wire-baseline-before.txt`; these bytes are identical for all fifteen norm apps because none
/// of the three payload shapes involves the per-standard `Din16798Snapshot`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let hex = |command: &Din16798Command| semio_os_kernel::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&Din16798Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })), "01000102633201000600");
    assert_eq!(hex(&Din16798Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: None })), "01000000");
}
//#endregion ðï¸CommandSurface

//#region ðï¸Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_din16798_app();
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
    let ports = create_din16798_app().io.ports;
    assert!(ports.iter().any(|port| port.id == "model:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let report_out = ports.iter().find(|port| port.id == "report:out").expect("report:out declared");
    assert_eq!(report_out.kind_id.as_deref(), Some(semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT).as_str()));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, "norm.din16798.play.nope").await.contains("Unknown body"));
    context::close(&mut app);
}

/// 📝️ The records with a draft editor in the Properties window have no second, empty row in the tree above it.
#[semio_framework_async_macros::async_test]
async fn records_with_a_draft_editor_have_no_row_in_the_properties_tree() {
    let mut app = context::app_with_registry().await;
    let properties = context::render(&mut app, standard().body_key(StandardWindow::Properties, false)).await;
    assert!(properties.contains("norm-inputs.annex"), "the document rows are shown");
    for (key, draft) in [("envelopePressureTest", "din16798-envelope-pressure-test.draft"), ("siteWind", "din16798-site-wind.draft"), ("steadyPressure", "din16798-steady-pressure.draft")] {
        assert!(!properties.contains(&format!("norm-inputs.{key}")), "{key} has a row in the tree");
        assert!(properties.contains(draft), "{key} has its draft editor");
    }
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
#[semio_framework_async_macros::async_test]
async fn evaluate_commits_a_host_backed_report() {
    let mut app = context::app_with_registry().await;
    context::settle(&mut app).await;
    let mut host = NormHost::<DinEn16798Family>::live(app.snapshot().expect("projection"), &live());
    host.evaluate();
    assert!(!host.report().checks.is_empty());
    context::close(&mut app);
}

/// 🧮️ `setSelectedCheckId` is Results-window-config-only â it must dispatch cleanly and never touch the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din16798Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din16798Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c1".into()) })).await;
    assert_eq!(app.snapshot().expect("projection"), before, "a view action leaves the document unchanged");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: "annex".into(), value_json: "\"En\"".into() })).await;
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
    assert!(!checks.is_empty(), "exported report must contain computed checks");
    context::close(&mut app);
}
//#endregion ðï¸Behavior

semio_plugin::history_edit_acceptance_law!("norm", crate::Din16798PlayApp, || semio_plugin::App { definition: crate::create_din16798_app(), examples: Vec::new() }, "../../..");

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<Din16798PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: "zones[id=zone-office].co2Ppm".into(), value_json: "1700".into() })).await;
    let edited = app.snapshot().expect("projection");
    assert_eq!(edited.zones[0].co2_ppm, 1700.0, "the edit reached the document");
    let expected = semio_s_artifact_norm_din16798_inferences::evaluate(&edited);
    assert_eq!(*<DinEn16798Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), semio_s_plugin_norm_compliance::incremental_evaluation::owned::<DinEn16798Family>(&edited, expected.clone()), "the retained session equals the full fold");
    let rendered = context::render(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let co2 = expected.checks.iter().find(|check| check.id == "din16798-1.co2.zone-office").expect("the CO2 check");
    assert!(co2.status == semio_s_plugin_norm_compliance::CheckStatus::Fail, "1700 ppm is above every category");
    assert!(rendered.contains(&co2.title.en.replace('\\', "\\\\").replace('"', "\\\"")), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&Din16798Snapshot::default());
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<DinEn16798Family>::new(Din16798Snapshot::default(), None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}
//#endregion 🛰️LiveWiring

//#region ♿️ScreenReader
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = Din16798Snapshot::default();
    let report = <DinEn16798Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities);
    let diagrams = semio_s_artifact_norm_din16798_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

//#region 🏗️ScaledDocument
/// 🏗️ The scaled document of the latency bench, checked for content in every build: it reaches the size of the bench, the live scene holds the same entities as the one projected from scratch, and a handle with a free range commits an edit.
#[test]
fn the_scaled_bench_document_projects_alike_live_and_in_full_and_commits_a_drag() {
    use semio_s_plugin_norm_app_surface::direct_manipulation::writes_for;
    use semio_s_plugin_norm_app_surface::{latency_bench, live_set_fields, viewport3d::picking::granularity, NormLiveEditor};
    let request = live();
    let document = latency_bench::scaled::<Din16798PlayApp>(&Din16798Snapshot::default());
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
    let ids = |scene: &semio_s_plugin_norm_structural_scene::StructuralScene| scene.entities.iter().map(|entity| (granularity(entity.entity.kind), entity.entity.id.clone())).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids(&viewport::scene_of(&document, &report)), ids(&viewport::full_scene_of(&document, &report)));
    let entities = <Din16798PlayApp as NormLiveEditor>::live_entities(&document, &request);
    assert!(entities.len() >= latency_bench::MIN_ENTITIES, "{} entities", entities.len());
    let (entity, handle, lo, hi) = entities
        .iter()
        .find_map(|entity| {
            <Din16798PlayApp as NormLiveEditor>::live_handles(&document, std::slice::from_ref(entity), &request).into_iter().find_map(|handle| {
                let (lo, hi) = handle.limits.as_ref().map_or((0.0, 1.0), |limits| (limits.clamp(-1.0e9), limits.clamp(1.0e9)));
                (writes_for(&handle, lo) != writes_for(&handle, hi)).then_some((entity, handle, lo, hi))
            })
        })
        .expect("a handle with a free range");
    let commits = |s: f64, origin: f64| {
        let gesture = format!(r#"{{"entity":{{"kind":"{}","id":"{}"}},"handle":"{}","s":{s},"origin":{origin},"phase":"commit"}}"#, granularity(entity.kind), entity.id, handle.id);
        !live_set_fields::<Din16798PlayApp>(&document, "[]", Some(&gesture), None, &request).expect("the drag commits").artifact_mutations.is_empty()
    };
    assert!(commits(hi, lo) || commits(lo, hi), "a drag of {} edits the document", handle.id);
}
//#endregion 🏗️ScaledDocument

#[test]
fn visible_examples_have_distinct_bilingual_labels_and_documents() {
    use semio_plugin::ArtifactEditor;
    use semio_ui_locale::{Locale, Terminology};
    let examples = <Din16798PlayApp as semio_plugin::ArtifactEditor>::examples();
    let expected = include_str!("🧫️fixtures/examples.tsv").lines().map(|line| line.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(examples.len(), expected.len());
    let mut bodies = std::collections::BTreeSet::new();
    for (source, row) in examples.iter().zip(expected) {
        assert_eq!(source.id(), row[0]);
        assert_eq!(source.label().resolve(Terminology::Native, Locale::En), row[1]);
        assert_eq!(source.label().resolve(Terminology::Native, Locale::De), row[2]);
        assert!(bodies.insert(source.document()), "duplicated document for {}", source.id());
    }
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

#[test]
fn hourly_evidence_draft_routes_raw_json_without_quoting_or_truncation() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::value_arg_json;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧪️tests/🧫️hourly-comfort/🔣️.json")).unwrap();
    let mut evidence = fixture["evidence"].clone();
    evidence["samples"] = serde_json::Value::Array(vec![fixture["sample"].clone(); 8760]);
    let raw_json = serde_json::to_string(&evidence).unwrap();
    assert!(raw_json.len() > 65_536);
    let args = DslValue::object([("path".into(), DslValue::String("zones[id=zone-office].hourlyComfort".into())), ("valueJson".into(), DslValue::String(raw_json.clone()))]);
    let routed = value_arg_json(Some(&args));
    assert_eq!(routed, raw_json);
    let parsed = semio_framework_pack_json::from_json_str::<DslValue>(&routed, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(parsed.get("samples").and_then(DslValue::as_array).unwrap().len(), 8760);
    assert!(semio_framework_pack_json::from_json_str::<DslValue>("{not json", semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());
    let document = Din16798Snapshot::default();
    let path = "zones[id=zone-office].hourlyComfort";
    let dispatch = |json: &str| semio_s_plugin_norm_app_surface::dispatch_set_field(&document, path, json, |doc, edit| semio_s_artifact_norm_din16798_mutations::resolve_edit(doc, edit));
    assert!(dispatch("{not json").is_err());
    let emitted = dispatch(&raw_json).expect("valid JSON resolves to one replace mutation");
    assert_eq!(emitted.artifact_mutations.len(), 1);
    let op = &emitted.artifact_mutations[0];
    let result = <semio_s_artifact_norm_din16798_mutations::Din16798Mutation as semio_os_kernel::ColdMutation<Din16798Snapshot>>::diff(op, &document);
    assert!(result.worst_level().is_none());
    evidence["samples"].as_array_mut().unwrap().pop();
    let refused = dispatch(&serde_json::to_string(&evidence).unwrap()).map_or(true, |short| <semio_s_artifact_norm_din16798_mutations::Din16798Mutation as semio_os_kernel::ColdMutation<Din16798Snapshot>>::diff(&short.artifact_mutations[0], &document).worst_level().is_some());
    assert!(refused, "a year with a missing hour is refused, by its record or by its mutation");
}

#[test]
fn local_comfort_field_actions_create_edit_clear_and_remove() {
    use semio_s_artifact_norm_din16798_mutations::Din16798Mutation;
    use semio_s_plugin_norm_app_surface::dispatch_set_field;
    let mut document = Din16798Snapshot::default();
    let base = "zones[id=zone-office].localThermalComfort";
    let initial = r#"{"occupiedZoneBasis":"","headAirTemperatureC":null,"ankleAirTemperatureC":null,"floorSurfaceTemperatureC":null,"warmCeilingAsymmetryK":null,"coolWallAsymmetryK":null,"coolCeilingAsymmetryK":null,"warmWallAsymmetryK":null}"#;
    let dispatch = |doc: &Din16798Snapshot, path: &str, value: &str| dispatch_set_field(doc, path, value, |document, edit| semio_s_artifact_norm_din16798_mutations::resolve_edit(document, edit)).unwrap().artifact_mutations;
    let mut result = dispatch(&document, base, initial);
    assert_eq!(result.len(), 1);
    let Din16798Mutation::ChangeZoneLocalThermalComfort(added) = result.remove(0) else { panic!("expected replace event") };
    assert!(added.new_local_thermal_comfort.head_air_temperature_c.is_none());
    document.zones[0].local_thermal_comfort = Some(added.new_local_thermal_comfort);
    let head = format!("{base}.headAirTemperatureC");
    let Din16798Mutation::ChangeZoneLocalThermalComfort(edited) = dispatch(&document, &head, "24").remove(0) else { panic!("expected field replace event") };
    assert_eq!(edited.new_local_thermal_comfort.head_air_temperature_c, Some(24.0));
    document.zones[0].local_thermal_comfort = Some(edited.new_local_thermal_comfort);
    let Din16798Mutation::ChangeZoneLocalThermalComfort(cleared) = dispatch(&document, &head, "null").remove(0) else { panic!("expected field clear event") };
    assert!(cleared.new_local_thermal_comfort.head_air_temperature_c.is_none());
    assert!(matches!(dispatch(&document, base, "null").remove(0), Din16798Mutation::ClearZoneLocalThermalComfort(_)));
}

#[test]
fn inspection_evidence_field_actions_create_edit_and_remove() {
    use semio_s_artifact_norm_din16798_mutations::{Din16798Mutation, resolve_edit};
    use semio_s_plugin_norm_app_surface::dispatch_set_field;

    let mut document = Din16798Snapshot::default();
    let base = "ventSystems[id=vent-central].inspectionEvidence";
    let initial = r#"{"originalDocuments":"unknown","subsequentAlterations":"unknown","originalDocumentsBasis":"","subsequentAlterationsBasis":"","designDocumentation":"","systemCharacteristics":"","operationsAndMaintenance":"","visualSurvey":"","inspectionReport":"","recommendations":""}"#;
    let dispatch = |doc: &Din16798Snapshot, path: &str, value: &str| dispatch_set_field(doc, path, value, resolve_edit).unwrap().artifact_mutations;
    let mut result = dispatch(&document, base, initial);
    assert_eq!(result.len(), 1);
    let Din16798Mutation::ChangeVentInspectionEvidence(added) = result.remove(0) else { panic!("expected creation event") };
    assert_eq!(added.new_inspection_evidence.original_documents, semio_s_artifact_norm_din16798_model::OriginalDocumentsState::Unknown);
    document.vent_systems[0].inspection_evidence = Some(added.new_inspection_evidence);

    let status_path = format!("{base}.subsequentAlterations");
    let Din16798Mutation::ChangeVentInspectionEvidence(updated) = dispatch(&document, &status_path, r#""noneKnown""#).remove(0) else { panic!("expected edit event") };
    assert_eq!(updated.new_inspection_evidence.subsequent_alterations, semio_s_artifact_norm_din16798_model::SubsequentAlterationsState::NoneKnown);
    assert_eq!(updated.new_inspection_evidence.original_documents, semio_s_artifact_norm_din16798_model::OriginalDocumentsState::Unknown);
    document.vent_systems[0].inspection_evidence = Some(updated.new_inspection_evidence);
    assert!(matches!(dispatch(&document, base, "null").remove(0), Din16798Mutation::ClearVentInspectionEvidence(_)));
}

#[test]
fn monthly_fan_and_extended_inspection_edits_preserve_sibling_evidence() {
    use semio_s_artifact_norm_din16798_mutations::{Din16798Mutation, resolve_edit};
    use semio_s_plugin_norm_app_surface::dispatch_set_field;
    let mut document = Din16798Snapshot::default();
    let dispatch = |doc: &Din16798Snapshot, path: &str, value: &str| dispatch_set_field(doc, path, value, resolve_edit).unwrap().artifact_mutations.remove(0);
    let base = "ventSystems[id=vent-central].monthlyFanEvidence";
    let initial = r#"{"scope":"slovenianSimplified","reference":"plan A","year":2024,"m01Hours":null,"m02Hours":null,"m03Hours":42,"m04Hours":20,"m05Hours":null,"m06Hours":null,"m07Hours":null,"m08Hours":null,"m09Hours":null,"m10Hours":null,"m11Hours":null,"m12Hours":null,"supplyPowerKw":0.4,"extractPowerKw":0.2,"controlFactor":0.85}"#;
    let Din16798Mutation::ChangeVentMonthlyFanEvidence(added) = dispatch(&document, base, initial) else { panic!("expected monthly event") };
    document.vent_systems[0].monthly_fan_evidence = Some(added.new_monthly_fan_evidence);
    let Din16798Mutation::ChangeVentMonthlyFanEvidence(edited) = dispatch(&document, &format!("{base}.m04Hours"), "720") else { panic!("expected monthly edit") };
    assert_eq!(edited.new_monthly_fan_evidence.m03_hours, Some(42.0));
    assert_eq!(edited.new_monthly_fan_evidence.m04_hours, Some(720.0));
    document.vent_systems[0].monthly_fan_evidence = Some(edited.new_monthly_fan_evidence);
    assert!(matches!(dispatch(&document, base, "null"), Din16798Mutation::ClearVentMonthlyFanEvidence(_)));
    let mut evidence = semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence::default();
    evidence.fan_power_reference = Some("meter".into());
    document.vent_systems[0].inspection_evidence = Some(evidence);
    let Din16798Mutation::ChangeVentInspectionEvidence(edited) = dispatch(&document, "ventSystems[id=vent-central].inspectionEvidence.fanPowerKw", "1.25") else { panic!("expected inspection edit") };
    assert_eq!(edited.new_inspection_evidence.fan_power_kw, Some(1.25));
    assert_eq!(edited.new_inspection_evidence.fan_power_reference.as_deref(), Some("meter"));
    document.vent_systems[0].inspection_evidence = Some(edited.new_inspection_evidence);
    let path = "ventSystems[id=vent-central].inspectionEvidence.fanPerformanceTestReference";
    let Din16798Mutation::ChangeVentInspectionEvidence(edited) = dispatch(&document, path, r#""Operating point A""#) else { panic!("expected common test reference edit") };
    assert_eq!(edited.new_inspection_evidence.fan_performance_test_reference.as_deref(), Some("Operating point A"));
    assert_eq!(edited.new_inspection_evidence.fan_power_kw, Some(1.25));
    document.vent_systems[0].inspection_evidence = Some(edited.new_inspection_evidence);
    let Din16798Mutation::ChangeVentInspectionEvidence(cleared) = dispatch(&document, path, "null") else { panic!("expected common test reference clear") };
    assert!(cleared.new_inspection_evidence.fan_performance_test_reference.is_none());
    assert_eq!(cleared.new_inspection_evidence.fan_power_reference.as_deref(), Some("meter"));
}
