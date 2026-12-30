//! 🔬️ Editor unit-test harness for EN 1999.

pub(crate) mod context {
    use crate::*;
    use semio_s_artifact_norm_en1999_editor::modes::edit::windows::standard::standard;
    use semio_s_plugin_norm_app_surface::StandardWindow;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};

    pub fn en1999_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_en1999_app(), examples: Vec::new() }
    }

    /// 📜️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the app's paid close.
    pub struct NormApp(pub VcsArtifactApp<EditorApp<En1999PlayApp>>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for NormApp {
        type Target = VcsArtifactApp<EditorApp<En1999PlayApp>>;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    
    impl std::ops::DerefMut for NormApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    pub async fn app_with_registry() -> NormApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<En1999PlayApp>>(en1999_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta("local").instance_id));
        NormApp(app, scope)
    }

    pub fn close(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }

    pub async fn dispatch(app: &mut NormApp, command: En1999Command) -> InvocationResult {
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

    /// 🖱️ Selects one node the way the app does: the framework's own `interactionSelect` with the encoded address of the node.
    pub async fn select(app: &mut NormApp, granularity: &str, address: &str) {
        use semio_framework_value::DslValue;
        let text = |value: &str| DslValue::String(value.to_owned());
        let targets = serde_json::json!([{ "granularity": granularity, "id": address }]).to_string();
        let args = DslValue::object(vec![("domainId".to_string(), DslValue::String(semio_s_plugin_norm_app_surface::interaction_domain_id("en1999"))), ("targets".to_string(), text(&targets)), ("merge".to_string(), text("replace")), ("method".to_string(), text("pick"))]);
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(args), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("interactionSelect");
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("interactionSelect commit");
        settle(app).await;
    }

    pub async fn settle(app: &mut NormApp) {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle");
    }

    pub async fn render(app: &mut NormApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &semio_s_plugin_norm_app_surface::headless_view(body_key), app.1.cx()).await.expect("render projection")
    }

    /// ⏳️ Whether a rendered checks tree still shows the pending evaluation row.
    pub fn is_pending(rendered: &str) -> bool {
        rendered.contains("norm-checks.summary.pending") || rendered.contains("Evaluating…") || rendered.contains("Berechnung läuft…")
    }

    /// ⏳️ Repaints `body_key` the way the host does until its live evaluation has settled: the first paint of a heavy document may show the pending state.
    pub async fn render_settled(app: &mut NormApp, body_key: &str) -> String {
        let mut rendered = render(app, body_key).await;
        for _ in 0..600 {
            if !is_pending(&rendered) { break; }
            std::thread::sleep(std::time::Duration::from_millis(50));
            rendered = render(app, body_key).await;
        }
        rendered
    }
}

use crate::*;
use semio_s_artifact_norm_en1999_editor::commands::set_field;
use semio_s_artifact_norm_en1999_editor::modes::edit::windows::diagrams;
use semio_s_artifact_norm_en1999_editor::modes::edit::windows::standard::standard;
use semio_s_artifact_norm_en1999_editor::modes::edit::windows::viewport;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_plugin::Editor;

#[test]
fn editor_module_links() {
    let _ = create_en1999_app();
}

#[test]
fn the_manifest_declares_the_five_visual_windows_and_the_signature_windows() {
    let definition = create_en1999_app();
    let ids: Vec<&str> = definition.window_kinds.iter().map(|window| window.id.as_str()).collect();
    for expected in [standard().window_id(StandardWindow::Outliner), standard().window_id(StandardWindow::Properties), viewport::WINDOW_VIEWPORT, diagrams::WINDOW_DIAGRAMS, standard().window_id(StandardWindow::Checks)] {
        assert!(ids.contains(&expected), "window {expected} missing in {ids:?}");
    }
    assert_eq!(ids.len(), 8);
}

#[semio_framework_async_macros::async_test]
async fn every_declared_body_key_renders_without_json() {
    let mut app = context::app_with_registry().await;
    for body_key in [standard().body_key(StandardWindow::Outliner, false), standard().body_key(StandardWindow::Properties, false), viewport::BODY_VIEWPORT, diagrams::BODY_DIAGRAMS, standard().body_key(StandardWindow::Checks, false)] {
        let rendered = context::render(&mut app, body_key).await;
        assert!(!rendered.contains("Unknown body"), "{body_key} must render its own node");
        assert!(!rendered.contains("\"annex\":"), "{body_key} must not dump the document as JSON: {rendered}");
    }
    context::close(&mut app);
}

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1999Command::SetField(set_field::SetField { path: "annex".into(), value_json: "\"De\"".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_artifact_norm_en1999_inferences::evaluate(&edited);
    assert_eq!(*<En1999Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold");
    let worst = semio_s_plugin_norm_compliance::governing_check(&expected.checks).expect("the edited document still has checks");
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let report = semio_s_artifact_norm_en1999_inferences::evaluate(&En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1999Family>::new(En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}

/// 🖱️ The app selects by encoded address (`scope:1:…`); the signature windows show the selected member, the member of a selected part and the member of a selected check.
#[semio_framework_async_macros::async_test]
async fn the_signature_windows_follow_a_selection_sent_as_an_encoded_address() {
    use semio_s_artifact_norm_en1999_editor::{commands::insert_item::InsertItem, handcrafted};
    use semio_s_plugin_norm_app_surface::{blocks, check_address, viewport3d::picking};
    use semio_s_plugin_norm_structural_scene::EntityKind;
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    let json: serde_json::Value = serde_json::from_str(&semio_s_artifact_norm_en1999_io::text::snapshot::encode_en1999_snapshot_json(&before)).expect("the snapshot is JSON");
    let (first, second) = (before.members[0].id.clone(), "second-member");
    let mut row = json["members"][0].clone();
    row["id"] = second.into();
    context::dispatch(&mut app, En1999Command::InsertItem(InsertItem { path: "members".into(), index: before.members.len() as u32, value_json: Some(row.to_string()) })).await;
    context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_en1999_inferences::evaluate(&document);
    let check = report.checks.iter().find(|check| check.subject.entity_id == second && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).expect("a check of the second member");
    let scene = viewport::scene_of(&document, &report);
    let part = scene.entities.iter().map(|drawn| &drawn.entity).find(|entity| entity.id.starts_with("second-member:")).expect("a drawn part of the second member");
    let address = |kind: EntityKind, id: &str| (picking::granularity(kind), picking::entity_address(kind, id).expect("address"));
    let of_first = address(EntityKind::Member, &first);
    let picks = [address(EntityKind::Member, second), address(part.kind, &part.id), (picking::GRANULARITY_CHECK, check_address(&check.id).expect("address"))];
    for pick in &picks {
        for (selected, shown, hidden) in [(&of_first, first.as_str(), second), (pick, second, first.as_str())] {
            assert!(selected.1.starts_with("scope:"), "{} is no encoded address", selected.1);
            context::select(&mut app, selected.0, &selected.1).await;
            for (role, field) in [(handcrafted::ROLE_ALLOY, "length"), (handcrafted::ROLE_BUCKLING, "bucklingLengthY")] {
                let rendered = context::render(&mut app, &blocks::body_key(handcrafted::VARIANT, false, role)).await;
                assert!(rendered.contains(&format!("members[id={shown}].{field}")), "{role} with {selected:?} does not show {shown}: {rendered}");
                assert!(!rendered.contains(&format!("members[id={hidden}].{field}")), "{role} with {selected:?} shows {hidden}: {rendered}");
            }
        }
    }
    context::close(&mut app);
}
//#endregion 🛰️LiveWiring

semio_plugin::history_edit_acceptance_law!("norm", crate::En1999PlayApp, || semio_plugin::App { definition: crate::create_en1999_app(), examples: Vec::new() }, "../../..");

#[test]
fn the_new_document_palette_offers_the_full_showcase_and_its_dsl_round_trips_to_the_committed_fixture() {
    let source = <En1999PlayApp as semio_plugin::ArtifactEditor>::examples().into_iter().find(|example| example.id() == "full-showcase").expect("the palette offers the full showcase");
    let showcase = En1999Snapshot::full_showcase();
    assert_eq!(semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_dsl(&source.document()).expect("the palette entry parses"), showcase);
    assert_eq!(semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json(&semio_s_artifact_norm_en1999_io::text::snapshot::encode_en1999_snapshot_json(&showcase)).expect("the JSON twin parses"), showcase);
}

//#region ♿️ScreenReader
/// ♿️ Every check row, scene entity, handle and diagram of the default document has an accessible node (label, role, value or position) in English and German.
#[test]
fn the_default_document_publishes_an_accessible_node_for_every_check_handle_and_diagram() {
    let document = En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = <En1999Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&document, &live());
    let scene = viewport::scene_of(&document, &report);
    let entities: Vec<_> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    let handles = viewport::handles_of(&document, &entities);
    let diagrams = semio_s_artifact_norm_en1999_scene::diagrams(&document, &report, None);
    let counts = semio_s_plugin_norm_app_surface::assert_default_document_nodes(&report, &scene, &handles, &diagrams);
    assert_eq!((counts.checks, counts.entities, counts.handles, counts.diagrams), (report.checks.len(), scene.entities.len(), handles.len(), diagrams.len()));
}
//#endregion ♿️ScreenReader

/// 🎪️ The aluminium-showcase DSL asset is offered by the palette with an English and a German title, decodes to the committed showcase document, evaluates and projects scene entities and diagrams without panicking.
#[test]
fn the_aluminium_showcase_asset_decodes_to_the_showcase_fixture_and_evaluates_with_scene_and_diagrams() {
    let source = <En1999PlayApp as semio_plugin::ArtifactEditor>::examples().into_iter().find(|example| example.id() == "aluminium-showcase").expect("the palette offers the showcase asset");
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        assert!(!source.label().resolve(semio_ui_locale::Terminology::Native, locale).trim().is_empty());
    }
    let document = semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_dsl(&source.document()).expect("the showcase asset parses");
    assert_eq!(document, En1999Snapshot::full_showcase());
    let report = <En1999Family as semio_s_plugin_norm_compliance::NormFamily>::evaluate(&document);
    assert!(!report.checks.is_empty());
    let scene = viewport::scene_of(&document, &report);
    assert!(!scene.entities.is_empty());
    assert!(!semio_s_artifact_norm_en1999_scene::diagrams(&document, &report, None).is_empty());
}

/// 🏷️ Every path of the document schema below `node`, lists as `list` and their rows as `list[]`, with the list or group it stands in.
fn schema_paths(schema: &serde_json::Value, node: &serde_json::Value, owner: &str, found: &mut Vec<(String, String)>) {
    let resolved = |node: &serde_json::Value| node["$ref"].as_str().map_or_else(|| node.clone(), |name| schema["$defs"][name.trim_start_matches("#/$defs/")].clone());
    for (key, value) in resolved(node)["properties"].as_object().into_iter().flatten() {
        let (path, value) = (if owner.is_empty() { key.clone() } else { format!("{owner}.{key}") }, resolved(value));
        found.push((path.clone(), owner.trim_end_matches("[]").to_owned()));
        if value["type"] == "array" { schema_paths(schema, &value["items"], &format!("{path}[]"), found) } else { schema_paths(schema, &value, &path, found) }
    }
}

#[test]
fn every_list_and_field_of_the_document_has_an_english_and_a_german_label_of_its_own() {
    use semio_s_plugin_norm_app_surface::{field_label, FieldKind};
    use semio_ui_locale::Locale;
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/📸️snapshot/🔣️.json")).expect("the document schema decodes");
    let mut paths = Vec::new();
    schema_paths(&schema, &schema, "", &mut paths);
    assert!(paths.len() >= 222, "the schema names only {} paths", paths.len());
    let mut wrong = Vec::new();
    for (path, owner) in &paths {
        let meta = field_meta::en1999_field_meta(path);
        let key = path.rsplit('.').next().unwrap_or(path);
        let labels = Locale::ALL.map(|locale| field_label(path, meta, locale));
        let inherited = !owner.is_empty() && labels == Locale::ALL.map(|locale| field_label(owner, field_meta::en1999_field_meta(owner), locale));
        if inherited || labels.iter().any(|label| label.trim().is_empty() || label == key) { wrong.push(format!("{path}: labels {labels:?}")); }
        if let Some(FieldKind::Choice(choices)) = meta.map(|meta| meta.kind) {
            wrong.extend(choices.iter().filter(|choice| [choice.label_en, choice.label_de].iter().any(|label| label.is_empty() || *label == choice.value)).map(|choice| format!("{path}: choice {:?} shows its stored value", choice.value)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 🏷️ The checks call every entry as the form does, except for a closing remark such as (0 = table).
#[test]
fn the_names_of_the_checks_are_the_labels_of_the_form() {
    for (path, en, de) in semio_s_artifact_norm_en1999_checks::FIELD_NAMES {
        let label = field_meta::en1999_field_meta(&path.replace("[]", "[0]")).unwrap_or_else(|| panic!("{path} has no label")).label;
        for (name, shown) in [(en, label.en), (de, label.de)] {
            assert!(!name.is_empty() && shown.strip_prefix(name).is_some_and(|rest| rest.is_empty() || rest.starts_with(" (")), "{path}: {name} / {shown}");
        }
    }
}

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<En1999PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

#[path = "../🖐️handcrafted/🦀️.rs"]
mod handcrafted_workspace_tests;

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
