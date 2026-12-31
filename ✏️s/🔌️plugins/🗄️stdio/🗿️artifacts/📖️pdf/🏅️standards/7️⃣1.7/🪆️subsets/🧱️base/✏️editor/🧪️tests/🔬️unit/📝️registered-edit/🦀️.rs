//! 📝️ PDF 1.7 editor registered edits, fonts, images and real-world round trips against both reference readers.

#![allow(dead_code, unused_imports)]

use crate::editor::pdf17::modes::edit;
use crate::editor::pdf17::modes::edit::windows::main;
use crate::standards::v1_7::subsets::base::schema::mutations::PdfMutation;
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfSnapshot, STDIO_PDF17_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactEditor, Editor};
use semio_framework_test_fixtures::{fixture_bytes, fixture_text, repo_bytes};
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::PDF_ARTIFACT_SCHEMA_ID;
#[allow(unused_imports)]
use {semio_plugin::built_to_component_tree, semio_plugin::ArtifactView, semio_plugin::ComponentTree, semio_plugin::ConfigView, semio_framework_artifact_reference::Dialect, semio_plugin::DraftView, semio_plugin::Emit, semio_plugin::Fault, semio_plugin::NoConfig, semio_plugin::NoConfigMutation, semio_plugin::NoDraft, semio_plugin::NoDraftMutation, semio_plugin::NoPresence, semio_plugin::NoPresenceMutation, semio_plugin::NoTransient, semio_plugin::NoTransientMutation, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::editor::pdf17::*;


use semio_s_artifact_stdio_pdf_pdf17_editor_test_harness::*;

/// 🔑️ LAW: schema-addressed Info dictionary renames preserve values and order and refuse invalid targets.
#[test]
fn details_keyed_info_rename_matches_portable_corpus() {
    use semio_s_artifact_stdio_contract::editing::{SnapshotEditEvent, SnapshotEditingEditor};
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfDictEntry, PdfObject};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️rename.json")).unwrap();
    let mut snapshot = crate::standards::v1_7::subsets::base::io::export::blank_pdf_snapshot();
    snapshot.info.extra = corpus["entries"].as_array().unwrap().iter().map(|entry| PdfDictEntry { key: entry["key"].as_str().unwrap().into(), value: PdfObject::Name(entry["value"].as_str().unwrap().into()) }).collect();
    for row in corpus["cases"].as_array().unwrap() {
        let event = SnapshotEditEvent::RenameKey { path: row["path"].as_str().unwrap().into(), key: row["key"].as_str().unwrap().into() };
        if row["result"] == "invalid" {
            assert!(!<Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&event, &snapshot), "malformed pointer: {row}");
            continue;
        }
        assert!(<Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&event, &snapshot), "virtual dictionary address: {row}");
        let actual = <Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot);
        match row["result"].as_str().unwrap() {
            "changed" => {
                let emitted = actual.unwrap();
                let [PdfMutation::SetInfo(change)] = emitted.artifact_mutations.as_slice() else { panic!("one SetInfo expected: {row}") };
                let keys: Vec<_> = change.info.extra.iter().map(|entry| entry.key.as_str()).collect();
                let expected: Vec<_> = row["keys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
                assert_eq!(keys, expected);
                assert_eq!(change.info.extra.iter().map(|entry| &entry.value).collect::<Vec<_>>(), snapshot.info.extra.iter().map(|entry| &entry.value).collect::<Vec<_>>());
                let inverse = semio_os_kernel::ColdMutation::inverse(&emitted.artifact_mutations[0], &snapshot).unwrap();
                let mut after = snapshot.clone();
                crate::standards::v1_7::subsets::base::io::mutation_bridge::apply_pdf_mutation(&mut after, &emitted.artifact_mutations[0]);
                for mutation in &inverse { crate::standards::v1_7::subsets::base::io::mutation_bridge::apply_pdf_mutation(&mut after, mutation); }
                assert_eq!(after.info, snapshot.info, "undo restores the exact Info dictionary");
            }
            "unchanged" => assert!(actual.unwrap().artifact_mutations.is_empty()),
            _ => assert!(actual.is_err(), "rename must be refused: {row}"),
        }
    }
}

/// 💾️ LAW: the PDF 1.7 editor's `exportMediaFile` command names exactly one declared `out` port of its descriptor, with the format and media type the natural-file codec saves, which is the shell's `declaredMediaFileExportV1` rule: only then does the browser's Save take the revision-bound native export that appends to an opened file, instead of the reference fallback that re-encodes the whole document.
#[test]
fn the_pdf17_save_action_names_a_declared_native_output_port() {
    let definition = serde_json::to_value(create_pdf17_editor()).expect("the app definition serializes as the descriptor does");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let saves: Vec<_> = definition["commands"].as_array().into_iter().flatten().filter(|command| command["id"] == "exportMediaFile").collect();
    assert_eq!(saves.len(), 1, "the editor declares its Save as exactly one command");
    assert_eq!(saves[0]["inPalette"], true, "the localized PDF export command is discoverable");
    let declared_as_action = definition["actions"].as_array().into_iter().flatten().chain(definition["windowKinds"].as_array().into_iter().flatten().flat_map(|kind| kind["actions"].as_array().into_iter().flatten())).any(|action| action["id"] == "exportMediaFile");
    assert!(!declared_as_action, "the Save is no action");
    let argument = |action: &serde_json::Value, id: &str| action["args"].as_array().into_iter().flatten().find(|arg| arg["id"] == id).and_then(|arg| arg["default"].as_str()).map(str::to_owned);
    for save in &saves {
        let port = argument(save, "outputPort").expect("the Save action names its output port");
        assert_eq!(argument(save, "formatKind").as_deref(), Some(codec.format_kind));
        assert_eq!(argument(save, "mediaType").as_deref(), Some(codec.media_type));
        let declared: Vec<_> = definition["io"]["ports"].as_array().into_iter().flatten().filter(|declared| declared["id"] == port.as_str()).collect();
        assert_eq!(declared.len(), 1, "the Save action's port {port} is declared exactly once: {}", definition["io"]);
        assert_eq!(declared[0]["direction"], "out", "the Save action's port {port} is an output port");
    }
}
/// 🗂️ LAW: the Details pane sets a value inside a whole-value lane the snapshot does not hold yet (`/info/title` of an untitled document) and refuses an unknown field of that lane with the localized `stdio.pdf.unknown-field` fault at emission, instead of refusing both before any capacity is measured because the snapshot has no such pointer; every listed lane is one `special_edit` answers.
#[test]
fn a_details_value_inside_a_whole_value_lane_is_admitted_before_the_snapshot_holds_it() {
    use semio_s_artifact_stdio_contract::editing::{SnapshotEditEvent, SnapshotEditingEditor};
    use crate::standards::v1_7::subsets::base::schema::mutations::{special_edit, WHOLE_VALUE_LANES};
    let snapshot = crate::standards::v1_7::subsets::base::io::export::blank_pdf_snapshot();
    let title = SnapshotEditEvent::SetValue { path: "/info/title".into(), value: semio_framework_value::DslValue::String("Details Title".into()) };
    assert!(<Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&title, &snapshot), "an absent title is admitted");
    let emitted = <Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_emit(&title, &snapshot).expect("the title edit emits");
    assert_eq!(emitted.artifact_mutations.len(), 1, "the title edit is one set-info mutation");
    let unknown = SnapshotEditEvent::SetValue { path: "/info/nonexistent".into(), value: semio_framework_value::DslValue::String("x".into()) };
    assert!(<Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&unknown, &snapshot), "an unknown field reaches its localized refusal");
    let refusal = <Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_emit(&unknown, &snapshot).err().expect("an unknown field is refused");
    assert!(format!("{refusal:?}").contains("stdio.pdf.unknown-field"), "{refusal:?}");
    let outside = SnapshotEditEvent::SetValue { path: "/nonexistentLane/x".into(), value: semio_framework_value::DslValue::Null };
    assert!(!<Pdf17Editor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&outside, &snapshot), "a pointer outside the lanes still needs its snapshot address");
    let semio_framework_value::DslValue::Object(lanes) = semio_framework_value::ToValue::to_value(&snapshot) else { panic!("the snapshot is an object") };
    for lane in WHOLE_VALUE_LANES {
        let current = lanes.iter().find(|(key, _)| key == lane).map_or(semio_framework_value::DslValue::Null, |(_, value)| value.clone());
        assert!(matches!(special_edit(&SnapshotEditEvent::SetValue { path: format!("/{lane}"), value: current }, &snapshot), Ok(Some(_))), "special_edit answers the whole-value lane {lane}");
    }
}
#[semio_framework_async_macros::async_test]
async fn create_pdf17_editor_builds_a_definition_for_the_editor_role() {
    let def = create_pdf17_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, PDF17_DIALECT.into());
}
#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Pdf17Editor as ArtifactEditor>::DIALECT, PDF17_DIALECT);
}
#[semio_framework_async_macros::async_test]
async fn editor_declares_the_main_window() {
    let def = create_pdf17_editor();
    assert!(def.window_kinds.iter().any(|w| w.id == main::WINDOW_KIND_ID));
}
#[semio_framework_async_macros::async_test]
async fn missing_set_page_payload_is_rejected() {
    assert!(<Pdf17Editor as ArtifactEditor>::command_from_action("set-page", &mut None, &mut None).is_err());
}
#[semio_framework_async_macros::async_test]
async fn explicit_nonzero_page_payload_is_preserved() {
    let args = semio_framework_value::DslValue::Object(vec![
        ("page".into(), semio_framework_value::DslValue::float(3.0)),
        ("item".into(), semio_framework_value::DslValue::float(0.0)),
        ("revision".into(), semio_framework_value::DslValue::String("0123456789abcdef".into())),
        ("text".into(), semio_framework_value::DslValue::String("replacement".into())),
    ]);
    let command = <Pdf17Editor as ArtifactEditor>::command_from_action("set-page", &mut Some(args), &mut None).expect("typed payload");
    assert!(matches!(command, semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(Pdf17EditorCommand::SetPage { page: 3, item: 0, revision, text }) if revision == "0123456789abcdef" && text == "replacement"));
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_draft_publishes_once_refuses_stale_and_undoes_redoes() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfOp, PdfPage, PdfTextString};
    use semio_plugin::app::DocumentWindowKit;
    use semio_plugin::{artifact_app_laws, EditorApp, PluginApp};

    let mut original = PdfSnapshot::default();
    original.pages.push(PdfPage { content: vec![PdfOp::BeginText, PdfOp::ShowText { text: PdfTextString::text("before") }, PdfOp::EndText].into(), ..Default::default() });
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let semio_plugin::Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else { panic!("PDF fixture produces a document load") };
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_document(&mut app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()).await).unwrap();
    let loaded = app.snapshot().unwrap().clone();
    assert_eq!(loaded.pages[0].text(), "before");
    let meta = artifact_app_laws::meta("local");
    let arguments = |revision: String, text: &str| {
        semio_framework_value::DslValue::object([("page".into(), semio_framework_value::DslValue::float(0.0)), ("item".into(), semio_framework_value::DslValue::float(0.0)), ("revision".into(), semio_framework_value::DslValue::String(revision)), ("text".into(), semio_framework_value::DslValue::String(text.into()))])
    };

    let edit = arguments(DocumentWindowKit::text_revision("before"), "after");
    semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(&mut app, "set-page", Some(edit.clone()), &meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).unwrap();
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap();
    let expected = app.snapshot().unwrap().clone();
    assert_eq!(expected.pages[0].text(), "after");

    let no_op = arguments(DocumentWindowKit::text_revision("after"), "after");
    semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(&mut app, "set-page", Some(no_op.clone()), &meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).unwrap();
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap();
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "undo", meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(app.snapshot().unwrap(), loaded, "an identical Apply must not add a history entry");
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "redo", meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(app.snapshot().unwrap(), expected);

    let stale = arguments(DocumentWindowKit::text_revision("before"), "refused draft");
    semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(&mut app, "set-page", Some(stale.clone()), &meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).unwrap();
    assert!(semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).is_err());
    assert_eq!(app.snapshot().unwrap(), expected, "a refused draft must preserve every PDF page operator");
    artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_page_edit_publishes_and_undoes_redoes() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfOp;
    use semio_plugin::{artifact_app_laws, EditorApp, PluginApp};

    let mut original = crate::standards::v1_7::subsets::base::io::export::demo_pdf17_snapshot();
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let semio_plugin::Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else { panic!("PDF fixture produces a document load") };
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_document(&mut app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()).await).unwrap();
    let loaded = app.snapshot().unwrap().clone();
    let meta = artifact_app_laws::meta("local");
    let insert = semio_framework_value::DslValue::object([
        ("page".into(), semio_framework_value::DslValue::float(1.0)),
        ("x".into(), semio_framework_value::DslValue::float(12.0)),
        ("y".into(), semio_framework_value::DslValue::float(24.0)),
        ("width".into(), semio_framework_value::DslValue::float(30.0)),
        ("height".into(), semio_framework_value::DslValue::float(16.0)),
        ("red".into(), semio_framework_value::DslValue::float(0.2)),
        ("green".into(), semio_framework_value::DslValue::float(0.4)),
        ("blue".into(), semio_framework_value::DslValue::float(0.6)),
    ]);
    semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(&mut app, "insert-rectangle", Some(insert.clone()), &meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).unwrap();
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap();
    let edited = app.snapshot().unwrap().clone();
    assert!(edited.pages[0].content.iter().any(|op| matches!(op, PdfOp::Rectangle { x, y, width, height } if (*x - 12.0).abs() < 0.01 && (*y - 24.0).abs() < 0.01 && (*width - 30.0).abs() < 0.01 && (*height - 16.0).abs() < 0.01)));
    assert!(edited.pages[0].text().contains("Semio"));
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "undo", meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(app.snapshot().unwrap(), loaded);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "redo", meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(app.snapshot().unwrap(), edited);
    artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}

semio_plugin::history_edit_acceptance_law!("stdio", Pdf17Editor, || semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() }, "../../../../../..");
#[test]
fn every_pdf_17_subset_editor_opens_and_saves_the_same_natural_file() {
    use crate::editor::{pdf17a::Pdf17AEditor, pdf17e::Pdf17EEditor, pdf17h::Pdf17HEditor, pdf17ua::Pdf17UaEditor, pdf17vt::Pdf17VtEditor, pdf17x::Pdf17XEditor};
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let base = <Pdf17Editor as ArtifactEditor>::decode_natural_file(input).expect("natural PDF opens");
    let expected = <Pdf17Editor as ArtifactEditor>::encode_natural_file(&base).unwrap();
    macro_rules! assert_subset {
        ($editor:ty, $kind:expr) => {{
            let codec = <$editor as ArtifactEditor>::natural_file_codec().expect("every subset editor declares the natural PDF file");
            assert_eq!((codec.format_kind, codec.extension, codec.media_type, codec.binary), ($kind, ".pdf", "application/pdf", true));
            let opened = <$editor as ArtifactEditor>::decode_natural_file(input).expect("natural PDF opens");
            let saved = <$editor as ArtifactEditor>::encode_natural_file(&opened).unwrap();
            assert_eq!(saved, expected);
            qpdf_accepts(&saved, stringify!($editor));
            assert!(<$editor as ArtifactEditor>::decode_natural_file(b"%PDF-1.7 truncated").is_err());
        }};
    }
    assert_subset!(Pdf17AEditor, "s.stdio.pdf@1.7/a");
    assert_subset!(Pdf17EEditor, "s.stdio.pdf@1.7/e");
    assert_subset!(Pdf17HEditor, "s.stdio.pdf@1.7/h");
    assert_subset!(Pdf17UaEditor, "s.stdio.pdf@1.7/ua");
    assert_subset!(Pdf17VtEditor, "s.stdio.pdf@1.7/vt");
    assert_subset!(Pdf17XEditor, "s.stdio.pdf@1.7/x");
}
#[test]
fn text_layer_lists_the_current_page_of_a_real_document_with_localized_labels() {
    use semio_ui_locale::Locale;
    let snapshot = <Pdf17Editor as ArtifactEditor>::decode_natural_file(fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🔀️move-page/⬅️before.pdf")).expect("natural PDF opens");
    let texts = |lines: Vec<(String, String)>| lines.into_iter().map(|(_, line)| line).collect::<Vec<_>>();
    let english = texts(crate::editor::page::text_layer_lines(&snapshot, Locale::En, 0));
    let german = texts(crate::editor::page::text_layer_lines(&snapshot, Locale::De, 0));
    assert_eq!(english.len(), german.len());
    assert!(english.iter().any(|line| line.starts_with("Language: ")) && german.iter().any(|line| line.starts_with("Sprache: ")));
    assert!(english.iter().any(|line| line.starts_with("Tagged PDF: ")) && german.iter().any(|line| line.starts_with("Getaggtes PDF: ")));
    let first = english.iter().position(|line| line == "Page 1 / 2").expect("page one heading");
    assert_eq!(german.iter().position(|line| line == "Seite 1 / 2"), Some(first));
    assert!(!english.iter().any(|line| line == "Page 2 / 2"), "only the current page is listed");
    let page_one_text = snapshot.pages[0].text();
    let found = english.iter().position(|line| line.starts_with("Text: ") && page_one_text.contains(line.trim_start_matches("Text: "))).expect("page one text is listed");
    assert!(first < found);
    let second = texts(crate::editor::page::text_layer_lines(&snapshot, Locale::En, 1));
    assert!(second.iter().any(|line| line == "Page 2 / 2") && !second.iter().any(|line| line == "Page 1 / 2"));
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let panel = crate::editor::page::render_text_layer(&snapshot, "s.stdio.pdf@1.7/*#editor", 1, Some("p1:paper"), Locale::De).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(panel), |panel| {
        let heading = panel.children.iter().position(|child| child.style.highlighted).expect("the hovered page heading is highlighted");
        let page_two = &panel.children[heading];
        let binding = &page_two.bindings[0];
        assert_eq!(binding.action.scope.as_str(), "s.stdio.pdf@1.7/*#editor");
        assert_eq!(binding.action.name.as_str(), semio_plugin::INTERACTION_SELECT_ACTION_ID);
        let Some(semio_ui_contract::UiValue::Map(args)) = &binding.args else { panic!("accessible page selection") };
        assert!(args.iter().any(|(key, value)| key.as_str() == "targets" && matches!(value, semio_ui_contract::UiValue::Text(text) if text.as_str().contains("p1:paper"))));
        let hover = page_two.bindings.iter().find(|binding| binding.trigger == semio_ui_contract::Trigger::HoverPreview).unwrap();
        assert_eq!(hover.action.name.as_str(), semio_plugin::INTERACTION_HOVER_ACTION_ID);
        let Some(semio_ui_contract::UiValue::Map(args)) = &hover.args else { panic!("accessible page hover") };
        assert!(args.iter().any(|(key, value)| key.as_str() == "targets" && matches!(value, semio_ui_contract::UiValue::Text(text) if text.as_str().contains("p1:paper"))));
    });
}

/// 📖 The 65-page bachelor thesis stays within the window node budget on every page, in both locales, and still lists the document facts.
#[test]
fn text_layer_and_thumbnails_of_the_thesis_stay_within_the_window_budget_on_every_page() {
    use semio_ui_locale::Locale;
    let snapshot = <Pdf17Editor as ArtifactEditor>::decode_natural_file(repo_bytes!("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf")).expect("thesis opens");
    assert!(snapshot.pages.len() > 40);
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for page in [0, snapshot.pages.len() / 2, snapshot.pages.len() - 1, snapshot.pages.len() + 7] {
        for locale in [Locale::En, Locale::De] {
            let rows = crate::editor::page::text_layer_lines(&snapshot, locale, page);
            assert!(rows.len() < semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET, "page {page}: {} rows", rows.len());
            let layer = crate::editor::page::render_text_layer(&snapshot, "s.stdio.pdf@1.7/*#editor", page, None, locale).expect("the text layer admits a large document");
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(layer), |layer| assert_eq!(layer.children.len(), rows.len()));
            let requested = page.min(snapshot.pages.len() - 1);
            let view = semio_plugin::ViewModel { tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: crate::editor::page::THUMBNAILS_BODY_KEY.into(), node_key: "pdf-thumbnails-pages".into(), open: Some(true), offset: requested as u32, rows: 1 }], ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
            let windows = semio_plugin::TreeWindows::for_body(&view, crate::editor::page::THUMBNAILS_BODY_KEY);
            let strip = crate::editor::page::render_thumbnail_strip(&snapshot, &windows, "s.stdio.pdf@1.7/*#editor", crate::editor::page::OBJECT_DOMAIN, locale);
            let strip = strip.unwrap_or_else(|error| panic!("page {page} {locale:?} thumbnail strip admits a large document: {error:?}"));
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip), |strip| {
                let section = strip.children.get(0).expect("page section");
                let semio_ui_contract::Component::TreeSection(props) = &section.component else { panic!("page section") };
                let window = props.window.as_ref().expect("full page axis");
                assert_eq!((window.total as usize, window.offset as usize), (snapshot.pages.len(), requested));
                assert_eq!(section.children.len(), 1);
                assert_eq!(section.children.get(0).unwrap().key.as_str(), format!("pdf-thumbnail-{requested}"));
            });
        }
    }
}

#[test]
fn details_root_add_window_is_served_for_the_real_edited_pdf() {
    use semio_s_artifact_stdio_contract::editing::{render_snapshot_details_provider_revisioned, DslSnapshotDetailsProvider, SNAPSHOT_DETAILS_BODY_KEY};
    fn find<'a>(node: &'a semio_ui_contract::BuiltNode, key: &str) -> Option<&'a semio_ui_contract::BuiltNode> {
        if node.key.as_str() == key { return Some(node); }
        node.children.iter().find_map(|child| find(child, key))
    }
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let mut snapshot = <Pdf17Editor as ArtifactEditor>::decode_natural_file(input).expect("natural PDF opens");
    snapshot.pages[0].crop_box = Some([10.0, 20.0, 510.0, 720.0]);
    snapshot.pages.swap(0, 1);
    snapshot.info.title = Some("Replaced deti-en".into());
    let parent = "stdio-snapshot-details-fields";
    let separator = semio_ui_contract::TREE_WINDOW_PATH_SEPARATOR;
    let requests = vec![
        (parent.to_string(), 33),
        (format!("{parent}{separator}sd-06f1029987ef0604"), 1),
        (format!("{parent}{separator}sd-145f6a03be890102"), 2),
        (format!("{parent}{separator}stdio-snapshot-details-root-add-untyped"), 7),
    ];
    let view = semio_plugin::ViewModel { tree_windows: requests.into_iter().map(|(node_key, rows)| semio_plugin::TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows }).collect(), tree_viewport_rows: Some(39), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let provider = DslSnapshotDetailsProvider::new_with_schema_hint(&snapshot, Some("s.stdio.pdf@1.7/*#editor"));
    let windows = semio_plugin::TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY);
    let _ = semio_plugin::take_arena_unbuilt_rows();
    let strip = render_snapshot_details_provider_revisioned(&provider, semio_ui_contract::UiPublicationRevision(1), semio_ui_locale::Locale::En, "s.stdio.pdf@1.7/*#editor", &windows).expect("PDF details");
    let unbuilt = semio_plugin::take_arena_unbuilt_rows();
    let remaining = (windows.nodes_remaining(), windows.items_remaining());
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip), |root| {
        let add = find(root, "stdio-snapshot-details-root-add-untyped").expect("root Add section");
        assert_eq!(add.children.len(), 7, "all seven requested variants must be published; arena-unbuilt={unbuilt}, remaining={remaining:?}");
        assert!(find(add, "stdio-snapshot-details-root-add-0").is_some());
        assert!(find(add, "stdio-snapshot-details-root-add-6").is_some());
    });
    assert!((0..1_000_000).any(|_| semio_ui_contract::close_built_node_page_one()), "Details built-child retirement did not empty");
}

//#region 🧪️Controlled image natural file
#[semio_framework_async_macros::async_test]
async fn registered_pdf_font_change_preserves_encoded_text_and_the_next_line() {
    use crate::editor::page::{objects, ObjectKind};
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfOp, PdfTextArrayItem};
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    use semio_framework_value::DslValue;
    use serde_json::json;

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📄️natural-file-edit/🔣️.json")).unwrap();
    let case = &fixture["fontReassignment"];
    let size = &fixture["fontSize"];
    let byte = case["sourceCode"].as_u64().unwrap();
    let adjust = case["kerning"].as_f64().unwrap();
    let alternate = case["sourceAlternateCode"].as_u64().unwrap();
    let program = format!("BT /Fsrc {} Tf 10 50 Td 24 TL [<{byte:02X}> {adjust} <{byte:02X}>] TJ [<{}> -20] TJ T* ({}) Tj ET", size["before"], size["sameLineCode"].as_str().unwrap(), size["followingLine"].as_str().unwrap());
    let input = pdf_fixture_file(vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 180 90] /Resources << /Font << /Fsrc 5 0 R /Fdst 6 0 R >> >> /Contents 4 0 R >>".to_vec(),
        pdf_fixture_stream(program.as_bytes()),
        format!("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding << /BaseEncoding /WinAnsiEncoding /Differences [{alternate} /eacute] >> >>").into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /Encoding /MacRomanEncoding >>".to_vec(),
    ]);
    let mut scope = laws::OriginalFixtureScope::admit();
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut app = open_registered_pdf(input, 1, &mut scope).await;
    let text_objects = |snapshot: &PdfSnapshot| objects(snapshot).into_iter().filter(|object| object.kind == ObjectKind::Text).collect::<Vec<_>>();
    let before = text_objects(&app.snapshot().unwrap());
    assert_eq!(before[0].text.as_str(), case["firstLine"].as_str().unwrap());
    assert_eq!(before[1].text.as_str(), size["sameLine"].as_str().unwrap());
    assert_eq!(before[2].text.as_str(), size["followingLine"].as_str().unwrap());
    let first = before[0].id.as_str();
    let original_same_line = app.snapshot().unwrap().pages[0].content[before[1].end].clone();
    for (action, args) in [
        ("set-font", json!({"page": 1, "object": first, "text": case["targetFont"]})),
        ("set-font-size", json!({"page": 1, "object": first, "field": "size", "value": size["after"]})),
    ] {
        semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
            &mut app, action, Some(DslValue::from(args.clone())), &meta, &mut identity, scope.cx(), policy.close
        ).await).unwrap();
        semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
            &mut app, meta.instance_id, policy, &mut identity, scope.cx()
        ).await).unwrap();
    }

    let verify = |snapshot: &PdfSnapshot, from_original: bool| {
        let after = text_objects(snapshot);
        assert_eq!(after[0].text, before[0].text);
        assert_eq!((after[0].x, after[0].y), (before[0].x, before[0].y));
        assert_eq!(after[0].font_size, size["after"].as_f64().unwrap());
        assert_eq!(after.len(), before.len());
        assert_eq!(snapshot.pages[0].content[after[1].end], original_same_line);
        for (after, before) in after[1..].iter().zip(&before[1..]) {
            assert_eq!((&after.text, after.font_size), (&before.text, before.font_size));
            assert!((after.x - before.x).abs() < 1e-5 && (after.y - before.y).abs() < 1e-5);
        }
        for (object, expected) in after.iter().zip(["targetFont", "sourceFont", "sourceFont"]) {
            assert_eq!(snapshot.font(&object.font).unwrap().base_font(), case[expected].as_str().unwrap());
        }
        let PdfOp::ShowTextArray { items } = &snapshot.pages[0].content[after[0].end] else { panic!("the edited text array retains its spacing"); };
        assert!(items.iter().any(|item| matches!(item, PdfTextArrayItem::Adjust { amount } if *amount == adjust)));
        if from_original {
            assert!(matches!(&items[0], PdfTextArrayItem::Text { text } if text == "é"));
        }
    };
    verify(&app.snapshot().unwrap(), true);
    let saved = semio_s_artifact_stdio_contract::testing::with_encoding_async(async |owner| {
        PluginApp::produce_media(&mut app, semio_plugin::NATURAL_FILE_PORT, owner, scope.cx()).await
    }).await.unwrap().unwrap();
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).unwrap();
    let mut reopened = open_registered_pdf(saved.data, 1, &mut scope).await;
    verify(&reopened.snapshot().unwrap(), false);
    laws::close_registered_fixture_app(&mut reopened, policy, scope.cx()).unwrap();
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_with_several_fonts_images_and_inherited_resources_opens_like_both_reference_readers() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::PdfOp};
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{project_pdf_1_7, reference_page_resources};

    let spec: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🧩️multi-resource/spec.json")).unwrap();
    let inputs = [("generated", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🧩️multi-resource/generated.pdf")), ("report", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🧩️multi-resource/report.pdf"))];
    for (name, input) in inputs {
        let case = &spec[name];
        let pages = case["pages"].as_array().unwrap();
        let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let sorted = |mut values: Vec<String>| { values.sort(); values.dedup(); values };
        let cold = decode_pdf(input).unwrap_or_else(|error| panic!("{name}: the cold reader refuses the fixture: {error:?}"));
        let independent = reference_page_resources(input).unwrap();
        let projected: serde_json::Value = serde_json::from_str(&project_pdf_1_7(input).unwrap().to_string()).unwrap();
        assert_eq!(independent.len(), pages.len(), "{name}");
        assert_eq!(projected["pageCount"].as_u64().unwrap() as usize, pages.len(), "{name}");

        let mut scope = laws::OriginalFixtureScope::admit();
        let mut app = open_registered_pdf(input.to_vec(), pages.len(), &mut scope).await;
        let mounted = app.snapshot().unwrap().clone();
        assert_eq!(mounted.pages, cold.pages, "{name}: pages");
        assert_eq!(mounted.fonts, cold.fonts, "{name}: fonts");
        assert_eq!(mounted.images, cold.images, "{name}: images");
        assert_eq!(mounted.admitted_stream_roles, cold.admitted_stream_roles, "{name}: roles");
        assert_eq!(mounted.objects, cold.objects, "{name}: objects");
        assert_eq!(mounted.trailer, cold.trailer, "{name}: trailer");
        assert_eq!(mounted.fonts.len() as u64, case["fontCount"].as_u64().unwrap(), "{name}");
        assert_eq!(mounted.images.len() as u64, case["imageCount"].as_u64().unwrap(), "{name}");
        assert_eq!(mounted.ext_g_states, cold.ext_g_states, "{name}: graphics states");
        assert_eq!(mounted.properties, cold.properties, "{name}: property lists");
        assert_eq!(mounted.ext_g_states.len() as u64, case["extGStateCount"].as_u64().unwrap(), "{name}");
        assert_eq!(mounted.properties.len() as u64, case["propertiesCount"].as_u64().unwrap(), "{name}");

        for (index, expected) in pages.iter().enumerate() {
            let (declared_fonts, declared_images) = &independent[index];
            assert_eq!(declared_fonts, &sorted(strings(&expected["fonts"])), "{name} page {}: lopdf font resources", index + 1);
            assert_eq!(declared_images, &sorted(strings(&expected["images"])), "{name} page {}: lopdf image resources", index + 1);
            let content = &mounted.pages[index].content;
            let used = sorted(content.iter().filter_map(|operator| if let PdfOp::SetFont { name, .. } = operator { Some(name.clone()) } else { None }).collect());
            assert_eq!(used, sorted(strings(&expected["usedFonts"])), "{name} page {}: fonts selected by the content", index + 1);
            for font in &used {
                assert!(declared_fonts.contains(font), "{name} page {}: {font} is declared by the page resources", index + 1);
                assert!(mounted.font(font).is_some(), "{name} page {}: {font} is a typed font", index + 1);
            }
            let painted = sorted(content.iter().filter_map(|operator| if let PdfOp::PaintXObject { name } = operator { Some(name.clone()) } else { None }).collect());
            assert_eq!(painted, sorted(strings(&expected["paintedImages"])), "{name} page {}: images painted by the content", index + 1);
            for image in &painted {
                assert!(declared_images.contains(image), "{name} page {}: {image} is declared by the page resources", index + 1);
                assert!(mounted.image(image).is_some(), "{name} page {}: {image} is a typed image", index + 1);
            }
            let shown: Vec<String> = content.iter().filter_map(|operator| match operator {
                PdfOp::ShowText { text: crate::standards::v1_7::subsets::base::schema::snapshot::PdfTextString::Text { text } } => Some(text.clone()),
                _ => None,
            }).collect();
            assert_eq!(shown, strings(&expected["text"]), "{name} page {}: decoded text", index + 1);
            if expected["independentText"].as_bool().unwrap() {
                let reference: Vec<String> = projected["pages"][index]["text"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
                assert_eq!(shown, reference, "{name} page {}: lopdf text", index + 1);
                let operators = projected["pages"][index]["contentOperators"].as_array().unwrap();
                assert_eq!(operators.iter().filter(|operator| operator.as_str() == Some("Do")).count(), painted.len(), "{name} page {}: lopdf image paints", index + 1);
            }
        }
        laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("multi-resource editor closes");
    }
}
/// 🖼️ LAW: Insert Image through the real `PluginRuntime` and the browser shell's original-media exchange. The action publishes exactly one PNG file picker whose arguments are the `originalMedia` capsule (loan of this instance, document and revision; the private placement never crosses the wire); a picker whose document changed before the file arrived answers `Stale` and the shell retires it with nothing published; the picked PNG then inserts its image and soft mask on the one-based page as one revision-guarded edit, its loan never applies twice, one undo removes the whole edit, redo restores it, and the registered Save writes both sample planes and the paint on page one (lopdf).
/// 🧭️ A real-world-style document with outlines, a name tree, catalog destinations, page labels, an open action, viewer preferences, XMP metadata, a structure root, Info extras, an indirect page group and ten link annotations opens through the registered browser route like both reference readers; a title edit and an inserted text then save incrementally and keep every retained navigation feature.
#[semio_framework_async_macros::async_test]
async fn registered_pdf_with_outlines_names_labels_and_links_opens_and_saves_incrementally_like_the_reference_readers() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::PdfOutlineItem};
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{reference_navigation, reference_page_count};

    fn flatten(items: &[PdfOutlineItem], depth: usize, into: &mut Vec<(usize, String)>) {
        for item in items { into.push((depth, item.title.clone())); flatten(&item.children, depth + 1, into); }
    }
    let spec: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🧭️navigation/spec.json")).unwrap();
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🧭️navigation/navigation.pdf");
    let pages = spec["pageCount"].as_u64().unwrap() as usize;
    let cold = decode_pdf(input).unwrap();
    let independent = reference_navigation(input).unwrap();
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let dump = |name: &str, bytes: &[u8]| if let Some(directory) = std::env::var_os("SEMIO_PDF_NAVIGATION_DIR") { std::fs::write(std::path::Path::new(&directory).join(name), bytes).unwrap(); };

    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf(input.to_vec(), pages, &mut scope).await;
    let mounted = app.snapshot().unwrap().clone();
    assert_eq!(mounted.pages, cold.pages, "pages");
    assert_eq!(mounted.outlines, cold.outlines, "outlines");
    assert_eq!(mounted.named_destinations, cold.named_destinations, "named destinations");
    assert_eq!(mounted.page_labels, cold.page_labels, "page labels");
    assert_eq!(mounted.open_action, cold.open_action, "open action");
    assert_eq!(mounted.viewer_preferences, cold.viewer_preferences, "viewer preferences");
    assert_eq!(mounted.metadata, cold.metadata, "metadata");
    assert_eq!(mounted.catalog_extra, cold.catalog_extra, "catalog extras");
    assert_eq!(mounted.info, cold.info, "info");
    assert_eq!(mounted.admitted_stream_roles, cold.admitted_stream_roles, "roles");
    assert_eq!(mounted.objects, cold.objects, "retained objects");
    assert_eq!(mounted.trailer, cold.trailer, "trailer");
    let mut outline = Vec::new();
    flatten(&mounted.outlines, 1, &mut outline);
    assert_eq!(outline, independent.outline.iter().map(|(depth, title, _)| (*depth, title.clone())).collect::<Vec<_>>(), "lopdf outline");
    assert_eq!(mounted.named_destinations.len(), independent.named.len(), "lopdf named destinations");
    assert_eq!(mounted.page_labels.len(), independent.labels.len(), "lopdf page labels");
    assert_eq!(mounted.pages.iter().map(|page| page.annotations.len()).collect::<Vec<_>>(), independent.annotations, "lopdf link annotations");

    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Edited navigation"), insert_text_edit_at(1.0, 72.0, 72.0, "Hello")]).await;
    assert!(custody_file(&mut app).is_some_and(|held| held == input), "the editor retains the original navigation PDF before Save");
    let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    dump("navigation-saved.pdf", &saved);
    assert_appended(input, &saved, 16 * 1024);
    assert_eq!(reference_page_count(&saved).unwrap(), pages);
    assert_eq!(reference_navigation(&saved).unwrap(), independent, "lopdf reads every navigation lane of the saved file unchanged");

    let mut reopened_app = open_registered_pdf(saved, pages, &mut scope).await;
    let reopened = reopened_app.snapshot().unwrap().clone();
    assert_eq!(reopened.info.title.as_deref(), Some("Edited navigation"));
    assert_eq!(reopened.info.extra, mounted.info.extra);
    assert_eq!((&reopened.outlines, &reopened.named_destinations, &reopened.page_labels), (&mounted.outlines, &mounted.named_destinations, &mounted.page_labels));
    assert_eq!((&reopened.open_action, &reopened.viewer_preferences, &reopened.metadata, &reopened.catalog_extra), (&mounted.open_action, &mounted.viewer_preferences, &mounted.metadata, &mounted.catalog_extra));
    assert_eq!(reopened.pages[1..], mounted.pages[1..]);
    let texts: Vec<_> = crate::editor::page::objects(&reopened).into_iter().map(|object| object.text).collect();
    assert!(texts.iter().any(|text| text == "Hello"), "{texts:?}");
    laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened navigation editor closes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("navigation editor closes");
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_with_type3_embedded_and_composite_fonts_opens_edits_and_saves_like_the_reference_readers() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::PdfFontKind};
    use crate::editor::page::{apply_payload, edit_from_action, objects, PdfFault};
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{reference_page_count, reference_page_fonts};

    let spec: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🔤️fonts/spec.json")).unwrap();
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🔤️fonts/fonts.pdf");
    let pages = spec["pages"].as_array().unwrap().len();
    let cold = decode_pdf(input).unwrap();
    let independent = reference_page_fonts(input).unwrap();
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let dump = |name: &str, bytes: &[u8]| if let Some(directory) = std::env::var_os("SEMIO_PDF_FONTS_DIR") { std::fs::write(std::path::Path::new(&directory).join(name), bytes).unwrap(); };

    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf(input.to_vec(), pages, &mut scope).await;
    let mounted = app.snapshot().unwrap().clone();
    assert_eq!(mounted.fonts, cold.fonts, "fonts");
    assert_eq!(mounted.pages, cold.pages, "pages");
    assert_eq!(mounted.admitted_stream_roles, cold.admitted_stream_roles, "roles");
    assert_eq!(mounted.objects, cold.objects, "retained objects");
    assert_eq!(mounted.trailer, cold.trailer, "trailer");
    assert_eq!(mounted.fonts.len() as u64, spec["fontCount"].as_u64().unwrap());
    for (index, declared) in independent.iter().enumerate() {
        for (name, subtype, _) in declared {
            let font = mounted.fonts.iter().find(|font| font.id == *name).unwrap_or_else(|| panic!("page {index}: {name} is typed"));
            let typed = match &font.kind { PdfFontKind::Type0 { .. } => "Type0", PdfFontKind::TrueType { .. } => "TrueType", PdfFontKind::Type3 { .. } => "Type3", PdfFontKind::Type1 { .. } => "Type1" };
            assert_eq!(typed, subtype, "lopdf agrees on {name}");
        }
    }

    let runs = objects(&mounted);
    for (font, text) in [("T3", "XYZ"), ("CM", "7")] {
        let run = runs.iter().find(|object| object.font == font).unwrap_or_else(|| panic!("a text run in {font}"));
        let edit = edit_from_action("set-text", Some(&semio_framework_value::DslValue::object([("page".into(), semio_framework_value::DslValue::float(1.0)), ("object".into(), semio_framework_value::DslValue::String(run.id.clone())), ("text".into(), semio_framework_value::DslValue::String(text.into()))]))).unwrap();
        let fault = apply_payload(&mounted, &edit.action, &edit.payload).expect_err("the subset has no glyph for the text");
        assert_eq!((fault.code.as_str(), fault.param("font")), (PdfFault::GlyphsMissing.code(), Some(font)), "{font}");
    }

    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Edited fonts"), insert_text_edit(1.0, "Hello")]).await;
    let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    dump("fonts-saved.pdf", &saved);
    assert_appended(input, &saved, 16 * 1024);
    assert_eq!(reference_page_count(&saved).unwrap(), pages);
    let resaved = reference_page_fonts(&saved).unwrap();
    for (before, after) in independent.iter().zip(&resaved) {
        for font in before { assert!(after.contains(font), "lopdf still reads {font:?} after the save"); }
    }

    let mut reopened_app = open_registered_pdf(saved, pages, &mut scope).await;
    let reopened = reopened_app.snapshot().unwrap().clone();
    assert_eq!(reopened.info.title.as_deref(), Some("Edited fonts"));
    for font in &mounted.fonts { assert!(reopened.fonts.contains(font), "{} is retained", font.id); }
    assert_eq!(reopened.pages[1..], mounted.pages[1..]);
    assert!(objects(&reopened).iter().any(|object| object.text == "Hello"));
    laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened font editor closes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("font editor closes");
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_reassigns_embedded_font_and_saves_with_browser_stock() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::PdfFontKind};
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_page_fonts;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🔤️fonts/embedded-reference.pdf");
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf(input.to_vec(), 1, &mut scope).await;
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().unwrap();
    let text = |s: &str| semio_framework_value::DslValue::String(s.into());
    let reference = "pdf:s.stdio.font.truetype:sha256:aceb7945f25f1fd3fa18aedc1ad4bcd34c3fcf3ed04dd6acf2bcb6da5d419845";
    let args = semio_framework_value::DslValue::object([("object".into(), text("helv")), ("text".into(), text("truetype")), ("extra".into(), text(reference))]);
    edit_open_pdf(&mut app, &mut scope, vec![("set-font-reference", args)]).await;
    let saved = save_natural_bytes_under(&mut app, &mut scope, laws::meta("local").instance_id, &codec.format_kind, &codec.media_type, true, Some((BROWSER_TURN_FUEL, policy.preparation))).await;
    assert!(reference_page_fonts(&saved).unwrap()[0].iter().any(|(name, kind, _)| name == "helv" && kind == "TrueType"));
    let decoded = decode_pdf(&saved).unwrap();
    let font = decoded.fonts.iter().find(|font| font.id == "helv").unwrap();
    let PdfFontKind::TrueType { program: Some(program), .. } = &font.kind else { panic!("missing embedded font program") };
    assert_eq!(program.reference().artifact_id, reference);
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).unwrap();
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_with_a_nested_page_tree_saves_edits_on_both_nodes_incrementally() {
    use crate::standards::v1_7::subsets::base::io::import::decode_pdf;
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{reference_navigation, reference_page_count};

    let spec: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🌳️nested-tree/spec.json")).unwrap();
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🌳️nested-tree/nested.pdf");
    let pages = spec["pageCount"].as_u64().unwrap() as usize;
    let cold = decode_pdf(input).unwrap();
    let independent = reference_navigation(input).unwrap();
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();

    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf(input.to_vec(), pages, &mut scope).await;
    let mounted = app.snapshot().unwrap().clone();
    assert_eq!((&mounted.pages, &mounted.outlines, &mounted.admitted_stream_roles), (&cold.pages, &cold.outlines, &cold.admitted_stream_roles));
    assert!(mounted.pages.iter().all(|page| page.media_box == [0.0, 0.0, 300.0, 300.0]), "the first node's MediaBox is inherited");
    for (page, text) in mounted.pages.iter().zip(spec["texts"].as_array().unwrap()) { assert!(page.text().contains(text.as_str().unwrap())); }

    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Edited nested"), insert_text_edit(1.0, "First"), insert_text_edit(5.0, "Fifth")]).await;
    let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    assert_appended(input, &saved, 16 * 1024);
    assert_eq!(reference_page_count(&saved).unwrap(), pages);
    assert_eq!(reference_navigation(&saved).unwrap().outline, independent.outline, "lopdf reads the outline into the second node unchanged");

    let mut reopened_app = open_registered_pdf(saved, pages, &mut scope).await;
    let reopened = reopened_app.snapshot().unwrap().clone();
    assert_eq!(reopened.info.title.as_deref(), Some("Edited nested"));
    assert_eq!(reopened.pages[1..4], mounted.pages[1..4]);
    assert_eq!(reopened.outlines, mounted.outlines);
    let texts: Vec<_> = crate::editor::page::objects(&reopened).into_iter().map(|object| (object.page, object.text)).collect();
    assert!(texts.contains(&(0, "First".into())) && texts.contains(&(4, "Fifth".into())), "{texts:?}");
    laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened nested editor closes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("nested editor closes");
}
#[semio_framework_async_macros::async_test]
async fn registered_real_world_site_plan_opens_edits_saves_and_reopens_like_the_reference_readers() {
    real_world_round_trip("site plan", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🌍️real-world/🗺️site.pdf"), 64 * 1024).await;
}
/// 🏰️ The institution diagram (1,345 form XObjects, 187 KB of streams) through the registered browser route, in turns and copy proportional to its file and its decoded streams.
#[semio_framework_async_macros::async_test]
async fn registered_real_world_institution_diagram_opens_edits_saves_and_reopens_like_the_reference_readers() {
    real_world_round_trip_monitored("institution diagram", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🌍️real-world/🏰️institution.pdf"), 64 * 1024).await;
}
/// 🎓️ The 65-page pdfTeX bachelor thesis (6.3 MB: Type 3 bitmap fonts, embedded Type 1 and TrueType programs, forms, soft-masked images, outlines, 511 links, a nested page tree) through the registered browser route, in turns and copy proportional to its file and its decoded streams.
#[semio_framework_async_macros::async_test]
async fn registered_bachelor_thesis_opens_edits_saves_and_reopens_like_the_reference_readers() {
    real_world_round_trip("bachelor thesis", fixture_bytes!("../../../../../../🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf"), 256 * 1024).await;
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_png_picker_publishes_an_atomic_revision_guarded_image_edit() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfFormXObject, PdfImage, PdfImageBody, PdfOp, PdfPage};
    use semio_framework_value::DslValue;
    use semio_plugin::{artifact_app_laws as laws, kernel::{Effect, OriginalMediaWireResult}, PluginApp as _};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🖼️local-png/🔣️.json")).unwrap();
    let samples = |key: &str| fixture[key].as_array().unwrap().iter().map(|sample| u8::try_from(sample.as_u64().unwrap()).unwrap()).collect::<Vec<_>>();
    let matrix: [f64; 6] = std::array::from_fn(|index| fixture["existing"]["insertPlacement"][index].as_f64().unwrap());
    let source_id = fixture["existing"]["images"][0].as_str().unwrap();
    let form_id = fixture["existing"]["forms"][0].as_str().unwrap();
    let image_id = fixture["expected"]["image"].as_str().unwrap();
    let mask_id = fixture["expected"]["mask"].as_str().unwrap();
    let png = semio_framework_io_base64::base64_standard_decode(fixture["png"].as_str().unwrap().as_bytes()).unwrap();
    let (width, height) = (u32::try_from(fixture["width"].as_u64().unwrap()).unwrap(), u32::try_from(fixture["height"].as_u64().unwrap()).unwrap());

    let mut composed = PdfSnapshot::default();
    let mut first = PdfPage::new(160.0, 120.0);
    first.content.push(PdfOp::PaintXObject { name: source_id.into() });
    first.content.push(PdfOp::PaintXObject { name: form_id.into() });
    composed.pages = vec![first.clone(), first];
    composed.images.push(PdfImage::gray8(source_id, 1, 1, vec![127]));
    composed.forms.push(PdfFormXObject::new(form_id, [0.0, 0.0, 1.0, 1.0], Vec::new()));
    let original = crate::standards::v1_7::subsets::base::io::import::decode_pdf(&crate::standards::v1_7::subsets::base::io::export::encode_pdf(&composed).unwrap()).unwrap();
    assert!(!original.objects.is_empty() && original.image(source_id).is_some() && original.forms.iter().any(|form| form.id == form_id), "the seed is a PDF file graph that keeps the fixture's existing image and form names");

    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let ShardHost { runtime, app_id, .. } = pdf17_shard_host();
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    let instance = 4_031;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let mut meta = laws::meta("local");
    meta.instance_id = instance;
    let Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else {
        panic!("the seed PDF can produce a document load");
    };
    let mut shell = ShellSide { instance, events: Default::default(), effects: Vec::new() };
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let cell = runtime.instances.borrow().get(instance).cloned().expect("the live PDF instance");
    {
        let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
        semio_plugin::with_authoring_identity!(|identity| laws::load_document(
            &mut host.app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()
        ).await).unwrap();
    }
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let loaded = shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone());
    let document_id = shell_host(&runtime, instance, |app| app.document_identity().expect("mounted document identity"));
    let insert = DslValue::object([
        ("page".into(), DslValue::float(1.0)),
        ("x".into(), DslValue::float(matrix[4])),
        ("y".into(), DslValue::float(matrix[5])),
        ("width".into(), DslValue::float(matrix[0])),
        ("height".into(), DslValue::float(matrix[3])),
    ]);
    let picked = |effects: Vec<Effect>| -> DslValue {
        let [Effect::RequestFileOpen { accept, read_as, import_action, multiple, args: Some(args), max_file_bytes, .. }] = effects.as_slice() else {
            panic!("Insert Image publishes exactly one file picker: {effects:?}");
        };
        assert_eq!(accept, "image/png,.png");
        assert_eq!(*read_as, None, "the original-media picker reads raw bytes");
        assert_eq!(import_action, "import-local-image");
        assert!(!*multiple);
        assert_eq!(max_file_bytes.map(u64::from), fixture["bounds"]["maxFileBytes"].as_u64());
        let request = args.get("originalMedia").expect("the picker arguments are the original-media capsule");
        assert_eq!(args.as_object().map(<[_]>::len), Some(1), "only the capsule crosses the wire: {args:?}");
        let loan = request.get("loan").expect("capsule loan");
        assert_eq!(loan.get("instanceId").and_then(DslValue::as_u64), Some(u64::from(instance)));
        assert_eq!(loan.get("documentId").and_then(DslValue::as_str), Some(document_id.as_str()));
        for (field, width) in [("operationId", 16), ("generation", 16), ("baseRevision", 64)] {
            let hex = loan.get(field).and_then(DslValue::as_str).unwrap_or_else(|| panic!("capsule {field}"));
            assert!(hex.len() == width && hex.bytes().all(|byte| byte.is_ascii_hexdigit()), "capsule {field} {hex}");
        }
        assert_eq!(request.get("kind").and_then(DslValue::as_u64), Some(u64::from(semio_plugin::original_media::ORIGINAL_MEDIA_COMMAND_KIND)));
        assert_eq!(request.get("maximumFileBytes").and_then(DslValue::as_u64), fixture["bounds"]["maxFileBytes"].as_u64());
        args.clone()
    };

    let superseded = picked(shell_action(&mut shell, &runtime, turn_state.as_ref(), &mut scope, "insert-image", insert.clone(), &meta).await);
    assert_eq!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), loaded, "opening the picker leaves the document unchanged");
    let rectangle = DslValue::object([("page".into(), DslValue::float(2.0)), ("x".into(), DslValue::float(10.0)), ("y".into(), DslValue::float(10.0)), ("width".into(), DslValue::float(20.0)), ("height".into(), DslValue::float(20.0))]);
    assert!(shell_action(&mut shell, &runtime, turn_state.as_ref(), &mut scope, "insert-rectangle", rectangle, &meta).await.is_empty());
    let moved = shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone());
    assert_ne!(moved, loaded);
    assert_eq!(shell.pick(&runtime, turn_state.as_ref(), &mut scope, &superseded, 1, "sample.png", "image/png", &png).await, OriginalMediaWireResult::Stale, "a picker whose document changed is stale");
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    assert_eq!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), moved, "a stale picker publishes nothing");
    {
        let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
        semio_plugin::with_authoring_identity!(|identity| laws::settle_history_verb_as(&mut host.app, "undo", &meta, instance, policy, &mut identity, scope.cx()).await);
        assert_eq!(host.app.snapshot().unwrap(), loaded);
    }

    let capsule = picked(shell_action(&mut shell, &runtime, turn_state.as_ref(), &mut scope, "insert-image", insert, &meta).await);
    let operation = |capsule: &DslValue| capsule.get("originalMedia").and_then(|request| request.get("loan")).and_then(|loan| loan.get("operationId")).and_then(DslValue::as_str).map(str::to_owned);
    assert_ne!(operation(&capsule), operation(&superseded), "every picker carries its own loan");
    assert_eq!(shell.pick(&runtime, turn_state.as_ref(), &mut scope, &capsule, 2, "sample.png", "image/png", &png).await, OriginalMediaWireResult::Accepted);
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let published = shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone());
    let image = published.image(image_id).unwrap_or_else(|| panic!("the picked image is published as {image_id}: {:?}", published.images));
    let mask = published.image(mask_id).unwrap_or_else(|| panic!("the picked alpha is published as {mask_id}: {:?}", published.images));
    assert_eq!(published.images.len(), loaded.images.len() + 2);
    assert_eq!((image.width, image.height, image.soft_mask.as_deref()), (width, height, Some(mask_id)));
    assert_eq!((mask.width, mask.height, mask.soft_mask.as_deref()), (width, height, None));
    assert!(matches!(&image.body, PdfImageBody::Artifact { .. }) && matches!(&mask.body, PdfImageBody::Artifact { .. }), "both planes reference the paged PNG graph rows");
    assert_eq!(published.image(source_id), loaded.image(source_id));
    assert_eq!(published.forms, loaded.forms);
    assert_eq!(published.pages[1], loaded.pages[1], "page two is untouched");
    assert!(published.pages[0].content.iter().zip(loaded.pages[0].content.iter()).all(|(published, loaded)| published == loaded));
    assert!(matches!(
        published.pages[0].content.iter().skip(loaded.pages[0].content.len()).collect::<Vec<_>>().as_slice(),
        [PdfOp::Save, PdfOp::Transform { matrix: applied }, PdfOp::PaintXObject { name }, PdfOp::Restore]
            if applied == &matrix && name == image_id
    ), "one-based page 1 receives the paint: {:?}", published.pages[0].content);
    let request = capsule.get("originalMedia").unwrap();
    let old_loan: semio_plugin::kernel::OriginalMediaWireLoan = semio_framework_value::FromValue::from_value(request.get("loan").unwrap().clone()).unwrap();
    let late_cancel = || (Some(semio_plugin::kernel::Event::OriginalMediaControl(semio_plugin::kernel::OriginalMediaControlEvent {
        loan: old_loan.clone(), owner: u64::from(instance), seq: 2,
        kind: u8::try_from(request.get("kind").and_then(DslValue::as_u64).unwrap()).unwrap(), extent: u32::try_from(png.len()).unwrap(),
        control: semio_plugin::kernel::OriginalMediaWireControl::Cancel,
    })), None);
    assert_eq!(shell.cross(&runtime, turn_state.as_ref(), &mut scope, semio_plugin::kernel::OriginalMediaWirePhase::Cancel, None, late_cancel).await, OriginalMediaWireResult::Stale, "cancelling a delivered picker is stale");
    assert_eq!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), published, "a late cancellation cannot undo a committed edit");
    assert_eq!(shell.pick(&runtime, turn_state.as_ref(), &mut scope, &capsule, 3, "sample.png", "image/png", &png).await, OriginalMediaWireResult::Stale, "a delivered picker loan never applies twice");
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    assert_eq!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), published);

    let saved = {
        let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
        semio_plugin::with_authoring_identity!(|identity| laws::settle_history_verb_as(&mut host.app, "undo", &meta, instance, policy, &mut identity, scope.cx()).await);
        assert_eq!(host.app.snapshot().unwrap(), loaded, "one undo removes the image, its mask, its graph rows and its paint");
        semio_plugin::with_authoring_identity!(|identity| laws::settle_history_verb_as(&mut host.app, "redo", &meta, instance, policy, &mut identity, scope.cx()).await);
        assert_eq!(host.app.snapshot().unwrap(), published, "redo restores the whole edit");
        let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().unwrap();
        save_natural_bytes(&mut host.app, &mut scope, instance, codec.format_kind, codec.media_type, false).await
    };
    drop(cell);
    let planes = oracle::reference_image_sample_streams(&saved).expect("lopdf reads the saved PDF");
    assert!(planes.contains(&(8, samples("rgb"))), "lopdf reads the picked RGB plane: {planes:?}");
    assert!(planes.contains(&(8, samples("softMask"))), "lopdf reads the picked soft mask: {planes:?}");
    let resources = oracle::reference_page_resources(&saved).expect("lopdf reads the saved page resources");
    assert!(resources[0].1.iter().any(|name| name == image_id) && !resources[1].1.iter().any(|name| name == image_id), "only page one declares the image: {resources:?}");
    let operators = oracle::reference_page_operator_names(&saved).expect("lopdf reads the saved content");
    assert!(operators[0].ends_with(&["q".to_owned(), "cm".to_owned(), "Do".to_owned(), "Q".to_owned()]), "lopdf reads the paint on page one: {operators:?}");
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime).await;
}
/// 🛑 A produced picker edit is cancelled on its original lease before Store publication.
#[semio_framework_async_macros::async_test]
async fn registered_pdf_picker_cancel_after_worker_completion_rejects_publication() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfPage;
    use semio_framework_value::{DslValue, FromValue};
    use semio_plugin::{artifact_app_laws as laws, PluginApp as _, kernel::{CommandIngressStatus, CommandPageCursor, Effect, Event, FixedCommandPage, OriginalMediaControlEvent, OriginalMediaWireControl as Control, OriginalMediaWireLoan, OriginalMediaWirePhase as Phase, OriginalMediaWireResult as ResultCode}};

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🖼️local-png/🔣️.json")).unwrap();
    let png = semio_framework_io_base64::base64_standard_decode(fixture["png"].as_str().unwrap().as_bytes()).unwrap();
    let mut source = PdfSnapshot::default();
    source.pages.push(PdfPage::new(160.0, 120.0));
    let original = crate::standards::v1_7::subsets::base::io::import::decode_pdf(&crate::standards::v1_7::subsets::base::io::export::encode_pdf(&source).unwrap()).unwrap();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let ShardHost { runtime, app_id, .. } = pdf17_shard_host();
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    let instance = 4_032;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let mut shell = ShellSide { instance, events: Default::default(), effects: Vec::new() };
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else { panic!("the PDF seed can be loaded") };
    let cell = runtime.instances.borrow().get(instance).cloned().unwrap();
    {
        let mut host = cell.host_instance().unwrap();
        semio_plugin::with_authoring_identity!(|identity| laws::load_document(&mut host.app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()).await).unwrap();
    }
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let before = shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone());
    let mut meta = laws::meta("local");
    meta.instance_id = instance;
    let args = DslValue::object([("page".into(), DslValue::float(1.0)), ("x".into(), DslValue::float(1.0)), ("y".into(), DslValue::float(1.0)), ("width".into(), DslValue::float(20.0)), ("height".into(), DslValue::float(20.0))]);
    let effects = shell_action(&mut shell, &runtime, turn_state.as_ref(), &mut scope, "insert-image", args, &meta).await;
    let [Effect::RequestFileOpen { args: Some(capsule), .. }] = effects.as_slice() else { panic!("insert image must issue its real picker") };
    let request = capsule.get("originalMedia").unwrap();
    let loan = OriginalMediaWireLoan::from_value(request.get("loan").unwrap().clone()).unwrap();
    let kind = u8::try_from(request.get("kind").and_then(DslValue::as_u64).unwrap()).unwrap();
    let extent = u32::try_from(png.len()).unwrap();
    let seq = 1;
    let owner = u64::from(instance);
    let control = |control| OriginalMediaControlEvent { loan: loan.clone(), owner, seq, kind, extent, control };
    let begin = || (Some(Event::OriginalMediaControl(control(Control::Begin { name: "sample.png".into(), media_type: "image/png".into() }))), None);
    assert_eq!(shell.cross(&runtime, turn_state.as_ref(), &mut scope, Phase::Begin, None, begin).await, ResultCode::Accepted);
    let chunks = png.chunks(semio_plugin::kernel::COMMAND_PAGE_MAXIMUM_BYTES).collect::<Vec<_>>();
    let generation = u64::from_str_radix(&loan.generation, 16).unwrap();
    for (index, chunk) in chunks.iter().enumerate() {
        let index = u32::try_from(index).unwrap();
        let cursor = CommandPageCursor { owner, generation, command_index: 0, command_count: 1, instance, seq, kind, page_index: index, page_count: u32::try_from(chunks.len()).unwrap(), item_count: 1, metadata: extent };
        let offer = || { let mut bytes = [0; semio_plugin::kernel::COMMAND_PAGE_MAXIMUM_BYTES]; bytes[..chunk.len()].copy_from_slice(chunk); (None, Some((cursor.clone(), FixedCommandPage::try_from_array(bytes, chunk.len() as u32).unwrap()))) };
        assert_eq!(shell.cross(&runtime, turn_state.as_ref(), &mut scope, Phase::Page, Some(index), offer).await, ResultCode::Accepted);
    }
    let renew = |scope: &mut laws::OriginalFixtureScope| {
        laws::fixture_succeed_event_stock(scope.cx(), laws::OriginalFixtureCaller::event_stock()).unwrap();
        let grant = scope.cx().original_turn_ceiling().0;
        laws::fixture_renew_turn(scope.cx(), SHARD_TURN_FUEL, grant).unwrap();
    };
    renew(&mut scope);
    {
        let host = cell.host_instance().unwrap();
        let live = host.app.original_media_live_document();
        let mut lifetimes = runtime.guest_lifetimes.borrow_mut();
        let slot = lifetimes.get_mut(instance).unwrap();
        let ack = slot.raw_media.control(&control(Control::Complete { preview: false }), live.as_ref(), scope.cx()).unwrap().unwrap();
        assert_eq!(ack.result, ResultCode::Pending);
    }
    let mut mounted_id = None;
    for _ in 0..SHARD_STALL_TURNS {
        renew(&mut scope);
        let mut host = cell.host_instance().unwrap();
        let mut lifetimes = runtime.guest_lifetimes.borrow_mut();
        let slot = lifetimes.get_mut(instance).unwrap();
        host.app.advance_original_media_format(&mut slot.raw_media.picker, &mut laws::fixture_identity(), scope.cx()).await.unwrap();
        if let Some(operation) = host.app.media.original_picker.as_ref().and_then(|owner| owner.operation) {
            mounted_id = Some(operation.operation.0);
            break;
        }
    }
    let mounted_id = mounted_id.expect("the real picker format must mount its worker");
    let mut produced = false;
    for _ in 0..SHARD_STALL_TURNS {
        renew(&mut scope);
        let mut host = cell.host_instance().unwrap();
        let mounted = host.app.tools.tool_operations.get_mut(mounted_id).unwrap();
        if mounted.terminal_seen { produced = true; break; }
        mounted.drive_worker_step(scope.cx()).unwrap();
    }
    assert!(produced, "the real worker must produce its emission before cancellation");
    {
        let mut host = cell.host_instance().unwrap();
        let mounted = host.app.tools.tool_operations.get(mounted_id).unwrap();
        assert!(!mounted.published_artifact && !mounted.user_cancel_requested);
        assert!(!mounted.cancellation_lease.as_ref().unwrap().publication_is_cancelled());
        assert_eq!(host.app.snapshot().unwrap(), before);
        let live = host.app.original_media_live_document();
        let mut lifetimes = runtime.guest_lifetimes.borrow_mut();
        let slot = lifetimes.get_mut(instance).unwrap();
        renew(&mut scope);
        let ack = slot.raw_media.control(&control(Control::Cancel), live.as_ref(), scope.cx()).unwrap().unwrap();
        assert_eq!(ack.result, ResultCode::Pending);
        renew(&mut scope);
        let denied = semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..scope.cx().retained_grant() };
        scope.cx().with_retained_loan(denied, |cx| semio_plugin::__async::poll::resolve_ready(std::pin::pin!(host.app.advance_original_media_format(&mut slot.raw_media.picker, &mut laws::fixture_identity(), cx)))).unwrap();
        let mounted = host.app.tools.tool_operations.get(mounted_id).unwrap();
        assert!(!mounted.user_cancel_requested && !mounted.cancellation_lease.as_ref().unwrap().publication_is_cancelled(), "unfunded cancellation cannot mutate its original lease");
        renew(&mut scope);
        host.app.advance_original_media_format(&mut slot.raw_media.picker, &mut laws::fixture_identity(), scope.cx()).await.unwrap();
        let mounted = host.app.tools.tool_operations.get(mounted_id).unwrap();
        assert!(mounted.user_cancel_requested && mounted.cancellation_lease.as_ref().unwrap().publication_is_cancelled(), "funded cancellation closes the exact publication lease");
    }
    let mut cancelled = false;
    for _ in 0..SHARD_STALL_TURNS {
        if let CommandIngressStatus::OriginalMediaAck(ack) = shell.turn(&runtime, turn_state.as_ref(), &mut scope, &mut None).await {
            if ack.phase == Phase::Cancel && ack.result == ResultCode::Accepted { cancelled = true; break; }
        }
    }
    assert!(cancelled, "the original picker cancellation must retire and acknowledge");
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    assert_eq!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), before, "a produced but cancelled edit never enters the Store");
    drop(cell);
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime).await;
}

#[test]
fn controlled_pdf_terminal_publication_requires_both_owned_headers() {
    use crate::standards::v1_7::subsets::base::io::import::retained_graph::PreparedPdfFile;
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, RetirementPollExit};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_plugin::{NaturalFileDecodeOwner, NaturalFileDecodeStep, ToolExecutionContract};
    use std::mem::{size_of, size_of_val};

    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let contract = ToolExecutionContract::resumable(input.len(), 16_384, 1, 16 << 20, 7_500, 1, 1);
    let quote = size_of::<PreparedPdfFile>() + size_of::<PdfSnapshot>();
    #[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
    assert_eq!(quote, 964);
    let stock = OriginalWorkFixture::stock();
    let run = |constrained_at: Option<usize>, paged: bool| {
        let mut scope = OriginalWorkFixture::new();
        let mut claimed = None;
        if paged {
            use crate::standards::v1_7::subsets::base::io::import::admit_pdf_paged_natural_decode;
            use semio_framework_value::paged::PagedBytes;
            use semio_plugin::NaturalFilePagedSource;
            let mut source = Some(NaturalFilePagedSource::retain(PagedBytes::try_from_slice(input).unwrap()));
            let smaller_wire_contract = ToolExecutionContract { max_raw_wire_bytes: 1, ..contract };
            let denied = RetainedCloneGrant { maximum_items: 0, ..stock };
            assert!(!scope.turn(denied, |cx| admit_pdf_paged_natural_decode(&mut source, smaller_wire_contract, &mut claimed, cx)).unwrap());
            assert!(source.as_ref().is_some_and(|owner| owner.original_is_untouched()));
            assert!(claimed.is_none());
            assert!(scope.turn(stock, |cx| admit_pdf_paged_natural_decode(&mut source, smaller_wire_contract, &mut claimed, cx)).unwrap());
            assert!(source.is_none(), "the original paged PDF owner transferred");
        } else {
            let mut source = Some(input.to_vec());
            assert!(scope.turn(stock, |cx| Pdf17Editor::admit_natural_file_decode_owner(&mut source, contract, &mut claimed, cx)).unwrap());
            assert!(source.is_none(), "the exact original PDF bytes transferred");
        }
        let Some(NaturalFileDecodeOwner::Controlled(decoder)) = claimed else {
            panic!("one-unit file contract must use the real controlled PDF decoder");
        };
        let mut decoder = Some(decoder);
        let mut complete = None;
        for turn in 0..200_000 {
            let owner = decoder.as_mut().unwrap();
            if constrained_at == Some(turn) {
                let short = RetainedCloneGrant { maximum_copy_bytes: quote - 1, ..stock };
                for _ in 0..2 {
                    scope.turn(short, |cx| {
                        let before = (cx.retained_progress(), cx.original_work_units_spent());
                        assert!(matches!(owner.advance(cx).unwrap(), NaturalFileDecodeStep::Yield));
                        assert_eq!((cx.retained_progress(), cx.original_work_units_spent()), before);
                        Ok(())
                    }).unwrap();
                }
            }
            let grant = RetainedCloneGrant { maximum_copy_bytes: if constrained_at == Some(turn) { quote } else { stock.maximum_copy_bytes }, ..stock };
            let (step, copied, items) = scope.turn(grant, |cx| {
                let before = cx.retained_progress();
                let step = owner.advance(cx).unwrap();
                let after = cx.retained_progress();
                Ok((step, after.copied_bytes - before.copied_bytes, after.copied_items - before.copied_items))
            }).unwrap();
            if let NaturalFileDecodeStep::Complete { snapshot, progress } = step {
                assert_eq!((copied, items), (quote, 1));
                if let Some(expected) = constrained_at { assert_eq!(turn, expected); }
                complete = Some((snapshot, progress, turn));
                break;
            }
            assert_ne!(Some(turn), constrained_at, "the exact quote must publish after the two refusals");
        }
        let (snapshot, progress, terminal_turn) = complete.expect("the original controlled PDF reached publication");
        let owner = decoder.as_mut().unwrap();
        owner.begin_close();
        for _ in 0..200_000 {
            if owner.terminal_is_empty() { break; }
            scope.turn(stock, |cx| {
                let demand = owner.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
                semio_plugin::__job::close_original_effect_step(cx, demand, |effect| {
                    let result = owner.close_chained(effect).map(|step| RetainedCloneStep::Progress(step.progress().unwrap_or_default())).map_err(Into::into);
                    RetirementPollExit::settle(effect, result)
                })?;
                Ok(())
            }).unwrap();
        }
        assert!(owner.terminal_is_empty());
        let demand = RetirementDemand {
            release_bytes: size_of_val(&**owner),
            copy_bytes: size_of_val(&decoder),
            depth: 1,
            ..Default::default()
        };
        scope.turn(stock, |cx| {
            semio_plugin::__job::close_original_retained_step(cx, demand, |_| {
                drop(decoder.take());
                RetainedWorkOutcome {
                    work: 1,
                    result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                        copied_items: 1,
                        copied_bytes: demand.copy_bytes,
                        released_bytes: demand.release_bytes,
                        ..Default::default()
                    })),
                }
            })?;
            Ok(())
        }).unwrap();
        assert!(decoder.is_none());
        (snapshot, progress, terminal_turn, scope)
    };

    let (reference, reference_progress, terminal_turn, mut reference_scope) = run(None, false);
    let (published, progress, _, mut scope) = run(Some(terminal_turn), false);
    let (paged, paged_progress, _, mut paged_scope) = run(None, true);
    assert_eq!(published, reference);
    assert_eq!(paged, reference);
    assert_eq!(progress, reference_progress);
    assert_eq!(paged_progress.consumed_input_bytes, input.len());
    paged_scope.retire_owned(paged, stock);
    paged_scope.finish();
    assert_eq!(published.pages.len(), 2);
    assert!(!published.objects.is_empty());
    assert!(!published.trailer.is_empty());
    scope.retire_owned(published, stock);
    scope.finish();
    reference_scope.retire_owned(reference, stock);
    reference_scope.finish();
}
#[semio_framework_async_macros::async_test]
async fn registered_pdf_page_and_authoring_actions_undo_and_redo_step_by_step() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfAcroForm, PdfAnnotation, PdfAnnotationKind, PdfFont, PdfFormField, PdfFormFieldKind, PdfPage};
    use semio_framework_value::DslValue;
    use semio_plugin::{artifact_app_laws, EditorApp, PluginApp};

    let mut original = PdfSnapshot::default();
    let mut first = PdfPage::new(200.0, 300.0);
    first.annotations.push(PdfAnnotation::new([10.0, 250.0, 110.0, 270.0], PdfAnnotationKind::Widget { field: Some("name".into()), highlight: None, characteristics: Vec::new(), action: None, additional_actions: Vec::new() }));
    original.pages = vec![first, PdfPage::new(100.0, 100.0)];
    original.fonts.push(PdfFont::standard("Helv", "Helvetica"));
    original.acro_form = Some(PdfAcroForm {
        fields: vec![PdfFormField { name: "name".into(), kind: PdfFormFieldKind::Text { value: None, default_value: None, max_length: None, rich_value: None }, flags: 0, alternate_name: None, mapping_name: None, default_appearance: Some("/Helv 12 Tf 0 g".into()), quadding: None, widgets: vec![[0, 0]], children: Vec::new(), additional_actions: Vec::new(), extra: Vec::new() }],
        ..Default::default()
    });
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let semio_plugin::Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else { panic!("PDF fixture produces a document load") };
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_document(&mut app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()).await).unwrap();
    let meta = artifact_app_laws::meta("local");
    let number = DslValue::float;
    let text = |value: &str| DslValue::String(value.into());
    macro_rules! step {
        ($action:expr, $entries:expr) => {{
            let arguments = DslValue::object($entries.into_iter().map(|(key, value): (&str, DslValue)| (key.to_string(), value)));
            semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(&mut app, $action, Some(arguments), &meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).unwrap();
            semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap();
            app.snapshot().unwrap().clone()
        }};
    }
    let loaded = app.snapshot().unwrap().clone();
    let mut states = vec![loaded];
    states.push(step!("insert-page", [("page", number(2.0)), ("width", number(50.0)), ("height", number(60.0))]));
    assert_eq!(states[1].pages.len(), 3);
    states.push(step!("move-page", [("page", number(1.0)), ("x", number(3.0))]));
    assert_eq!(states[2].acro_form.as_ref().unwrap().fields[0].widgets, vec![[2, 0]]);
    states.push(step!("create-annotation", [("page", number(3.0)), ("object", text("highlight")), ("x", number(10.0)), ("y", number(10.0)), ("width", number(80.0)), ("height", number(12.0))]));
    assert_eq!(states[3].pages[2].annotations.len(), 2);
    assert!(states[3].pages[2].annotations[1].appearance.is_some() && !states[3].forms.is_empty());
    states.push(step!("fill-form-field", [("object", text("name")), ("text", text("Ada"))]));
    assert!(states[4].pages[2].annotations[0].appearance.is_some());
    states.push(step!("replace-page", [("page", number(1.0)), ("width", number(33.0)), ("height", number(44.0))]));
    assert_eq!(states[5].pages[0].width(), 33.0);
    states.push(step!("remove-page", [("page", number(2.0))]));
    assert_eq!(states[6].pages.len(), 2);
    for index in (0..states.len() - 1).rev() {
        semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "undo", meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
        assert_eq!(app.snapshot().unwrap(), states[index], "undo to state {index}");
    }
    for index in 1..states.len() {
        semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "redo", meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
        assert_eq!(app.snapshot().unwrap(), states[index], "redo to state {index}");
    }
    artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}
/// 🪟️ The shell notes every window activation as a reserved `noteShellCommand` job; a typed edit after it still settles (browser: the text never appeared).
#[semio_framework_async_macros::async_test]
async fn typed_edit_after_a_reserved_shell_note_settles_through_the_registered_typed_operation() {
    use semio_plugin::{artifact_app_laws as laws, EditorApp};
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let number = |value: f64| semio_framework_value::DslValue::float(value);
    semio_plugin::with_authoring_identity!(|identity| laws::settle_reserved_action_as(
        &mut app, "noteShellCommand", Some(semio_framework_value::DslValue::object([("commandId".into(), text("command.activateWindow"))])), &meta, meta.instance_id, policy, &mut identity, scope.cx()
    ).await);
    let args = semio_framework_value::DslValue::object([("page".into(), number(1.0)), ("x".into(), number(72.0)), ("y".into(), number(700.0)), ("height".into(), number(12.0)), ("text".into(), text("Hello"))]);
    semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
        &mut app, "insert-text", Some(args), &meta, &mut identity, scope.cx(), policy.close
    ).await).unwrap_or_else(|fault| panic!("insert-text dispatch refused: {fault:?}"));
    semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
        &mut app, meta.instance_id, policy, &mut identity, scope.cx()
    ).await).unwrap_or_else(|fault| panic!("insert-text settlement refused: {fault:?}"));
    let snapshot = app.snapshot().expect("the blank PDF is ready");
    assert!(crate::editor::page::objects(&snapshot).iter().any(|object| object.text == "Hello"));
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("blank editor closes");
}
/// 🧯️ The browser's first edits of a blank PDF 1.7 document settle through the registered typed operation path.
#[semio_framework_async_macros::async_test]
async fn blank_document_first_edits_settle_through_the_registered_typed_operation() {
    use semio_plugin::{artifact_app_laws as laws, EditorApp};
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let number = |value: f64| semio_framework_value::DslValue::float(value);
    let edits = [
        ("set-info-field", semio_framework_value::DslValue::object([("object".into(), text("title")), ("field".into(), text("text")), ("value".into(), text("Quarterly report"))])),
        ("insert-text", semio_framework_value::DslValue::object([("page".into(), number(1.0)), ("x".into(), number(72.0)), ("y".into(), number(700.0)), ("height".into(), number(12.0)), ("text".into(), text("Hello"))])),
    ];
    for (action, args) in edits {
        semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
            &mut app, action, Some(args.clone()), &meta, &mut identity, scope.cx(), policy.close
        ).await).unwrap_or_else(|fault| panic!("{action} dispatch refused: {fault:?}"));
        semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
            &mut app, meta.instance_id, policy, &mut identity, scope.cx()
        ).await).unwrap_or_else(|fault| panic!("{action} settlement refused: {fault:?}"));
    }
    let snapshot = app.snapshot().expect("the blank PDF is ready");
    assert_eq!(snapshot.info.title.as_deref(), Some("Quarterly report"));
    assert!(crate::editor::page::objects(&snapshot).iter().any(|object| object.text == "Hello"));
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("blank editor closes");
}
/// 🚫️ A text edit naming a page the document lacks is refused with the localized range fault through the registered typed operation: the refusal is a fault the shell can tell, and the document stays as it was.
#[semio_framework_async_macros::async_test]
async fn an_out_of_range_page_edit_is_refused_with_the_range_fault_through_the_registered_typed_operation() {
    use semio_plugin::{artifact_app_laws as laws, EditorApp};
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    let before = app.snapshot().expect("the blank PDF is ready").clone();
    let number = |value: f64| semio_framework_value::DslValue::float(value);
    let args = semio_framework_value::DslValue::object([("page".into(), number(99.0)), ("x".into(), number(72.0)), ("y".into(), number(700.0)), ("height".into(), number(12.0)), ("text".into(), semio_framework_value::DslValue::String("Nowhere".into()))]);
    let dispatched = semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
        &mut app, "insert-text", Some(args), &meta, &mut identity, scope.cx(), policy.close
    ).await);
    let refusal = match dispatched {
        Err(fault) => format!("dispatch refused: {fault:?}"),
        Ok(_) => {
            let settled = semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
                &mut app, meta.instance_id, policy, &mut identity, scope.cx()
            ).await);
            settled.map(|_| "the refused edit settled without a fault".to_string()).unwrap_or_else(|fault| format!("settlement refused: {fault:?}"))
        }
    };
    assert!(refusal.contains("stdio.pdf.page-number-out-of-range"), "the range fault is told, got {refusal}");
    assert_eq!(app.snapshot().expect("the blank PDF stays ready"), before);
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("blank editor closes");
}
/// 🧷️ LAW: a document whose images sit inside form XObjects, whose pages declare colour spaces, shadings and patterns, or whose catalog carries an interactive form opens through the registered browser route exactly like the cold reader, names the same images, forms, resources, fields and widgets as lopdf, takes an edit, saves and reopens with every lane intact (the saved file is written to `SEMIO_PDF_REAL_WORLD_DIR` for the pymupdf oracle when set).
#[semio_framework_async_macros::async_test]
async fn registered_pdf_with_form_images_page_resources_and_an_acro_form_opens_like_both_readers_saves_and_reopens() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::{PdfAnnotationKind, PdfSnapshot}};
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;

    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let cases = [
        ("form-images", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🖼️form-images/form-images.pdf")),
        ("page-resources", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🎨️page-resources/page-resources.pdf")),
        ("acro-form", fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/📝️acro-form/acro-form.pdf")),
    ];
    let lanes = |snapshot: &PdfSnapshot| (
        snapshot.images.iter().map(|image| image.id.clone()).collect::<Vec<_>>(),
        snapshot.forms.iter().map(|form| form.id.clone()).collect::<Vec<_>>(),
        snapshot.color_spaces.iter().map(|space| space.name.clone()).collect::<Vec<_>>(),
        snapshot.shadings.iter().map(|shading| shading.id.clone()).collect::<Vec<_>>(),
        snapshot.patterns.iter().map(|pattern| pattern.id.clone()).collect::<Vec<_>>(),
        snapshot.acro_form.as_ref().map(|form| (form_field_shape(&form.fields), form.default_fonts.clone())),
    );
    for (name, input) in cases {
        let cold = decode_pdf(input).unwrap_or_else(|error| panic!("{name}: the cold reader refuses the fixture: {error:?}"));
        let mut scope = laws::OriginalFixtureScope::admit();
        let mut app = open_registered_pdf(input.to_vec(), 2, &mut scope).await;
        let mounted = app.snapshot().unwrap().clone();
        assert_eq!(mounted.pages, cold.pages, "{name}: pages");
        assert_eq!(mounted.images, cold.images, "{name}: images");
        assert_eq!(mounted.forms, cold.forms, "{name}: forms");
        assert_eq!(mounted.color_spaces, cold.color_spaces, "{name}: colour spaces");
        assert_eq!(mounted.shadings, cold.shadings, "{name}: shadings");
        assert_eq!(mounted.patterns, cold.patterns, "{name}: patterns");
        assert_eq!(mounted.fonts, cold.fonts, "{name}: fonts");
        assert_eq!(mounted.acro_form, cold.acro_form, "{name}: interactive form");
        assert_eq!(mounted.admitted_stream_roles, cold.admitted_stream_roles, "{name}: roles");
        assert_eq!(mounted.objects, cold.objects, "{name}: objects");
        assert_eq!(mounted.trailer, cold.trailer, "{name}: trailer");
        let (images, forms) = oracle::reference_reachable_xobjects(input).unwrap();
        match name {
            "form-images" => assert_eq!((mounted.images.len(), mounted.forms.len()), (images.len(), forms.len()), "{name}: lopdf reaches the same images and forms"),
            "page-resources" => {
                for (key, typed) in [("ColorSpace", mounted.color_spaces.len()), ("Shading", mounted.shadings.len()), ("Pattern", mounted.patterns.len())] {
                    let declared = oracle::reference_page_resource_names(input, key).unwrap();
                    assert!(typed >= declared.iter().map(Vec::len).max().unwrap_or(0), "{name}: every declared {key} is typed");
                }
            }
            _ => {
                let (fields, per_page) = oracle::reference_form_fields(input).unwrap();
                assert_eq!(form_field_shape(&mounted.acro_form.as_ref().expect("typed interactive form").fields), fields, "{name}: lopdf's field tree");
                let widgets: Vec<usize> = mounted.pages.iter().map(|page| page.annotations.iter().filter(|annotation| matches!(annotation.kind, PdfAnnotationKind::Widget { .. })).count()).collect();
                assert_eq!(widgets, per_page, "{name}: lopdf's widgets per page");
            }
        }

        let meta = laws::meta("local");
        edit_open_pdf(&mut app, &mut scope, vec![insert_text_edit(1.0, "Edited")]).await;
        let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
        if let Some(directory) = std::env::var_os("SEMIO_PDF_REAL_WORLD_DIR") { std::fs::write(std::path::Path::new(&directory).join(format!("{name}.saved.pdf")), &saved).unwrap(); }
        assert_eq!(oracle::reference_page_count(&saved).unwrap(), 2, "{name}: lopdf reads both saved pages");
        assert!(oracle::reference_page_operator_names(&saved).unwrap()[0].iter().any(|operator| operator == "Tj"), "{name}: lopdf reads the inserted text");
        let mut reopened_app = open_registered_pdf(saved.clone(), 2, &mut scope).await;
        let reopened = reopened_app.snapshot().unwrap().clone();
        assert_eq!(lanes(&reopened), lanes(&mounted), "{name}: the saved file reopens with the same images, forms, resources and fields");
        assert!(crate::editor::page::objects(&reopened).iter().any(|object| object.text == "Edited"), "{name}: the edit survives");
        assert_eq!(reopened.pages[1], mounted.pages[1], "{name}: the unedited page survives");
        let (saved_images, saved_forms) = oracle::reference_reachable_xobjects(&saved).unwrap();
        assert_eq!((saved_images.len(), saved_forms.len()), (images.len(), forms.len()), "{name}: lopdf reaches the same image and form objects in the saved file");
        if name == "acro-form" { assert_eq!(oracle::reference_form_fields(&saved).unwrap(), oracle::reference_form_fields(input).unwrap(), "{name}: lopdf reads the same field tree and widgets after Save"); }
        laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened editor closes");
        laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
    }
}
/// 🔭️ Every view and presence tool publishes the transient view and the presence follow, so the typed-operation unit does not refuse `zoom-in` with `plugin.internal` ("emitted a store lane absent from its exact factory publication contract").
#[test]
fn view_and_presence_tools_declare_the_transient_and_presence_lanes() {
    use semio_plugin::ArtifactToolPublicationLane::{Presence, Transient};
    let contracts = <Pdf17Editor as semio_s_artifact_stdio_contract::editing::BoundedNativeEditingEditor>::NATIVE_PUBLICATION_CONTRACTS;
    for tool in ["zoom-in", "zoom-out", "fit-page", "fit-width", "actual-size", "go-to-page", "set-query", "toggle-match-case", "next-hit", "previous-hit"] {
        let contract = contracts.iter().find(|contract| contract.tool_id == tool).unwrap_or_else(|| panic!("{tool} has no publication contract"));
        assert!(contract.lanes.contains(&Transient) && contract.lanes.contains(&Presence), "{tool}: {:?}", contract.lanes);
    }
}

/// 🔭️ Every window-scoped view action (zoom, fit, go to page, search) publishes its transient view through the registered typed operation and settles; the document stays as it was (browser: the rendered page never changed and the lifecycle stalled).
#[semio_framework_async_macros::async_test]
async fn window_view_actions_settle_through_the_registered_typed_operation_and_leave_the_document() {
    use semio_plugin::{artifact_app_laws as laws, EditorApp, PluginApp};
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    let before = app.snapshot().expect("the blank PDF is ready").clone();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let number = |value: f64| semio_framework_value::DslValue::float(value);
    let views = [
        ("zoom-in", None), ("zoom-out", None), ("fit-page", None), ("fit-width", None), ("actual-size", None),
        ("go-to-page", Some(semio_framework_value::DslValue::object([("page".into(), number(1.0))]))),
        ("set-query", Some(semio_framework_value::DslValue::object([("text".into(), text("a"))]))),
        ("toggle-match-case", None), ("next-hit", None), ("previous-hit", None),
    ];
    for (action, args) in views {
        semio_plugin::with_authoring_identity!(|identity| laws::dispatch_fixture_action(
            &mut app, action, args, &meta, &mut identity, scope.cx(), policy.close
        ).await).unwrap_or_else(|fault| panic!("{action} dispatch refused: {fault:?}"));
        semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
            &mut app, meta.instance_id, policy, &mut identity, scope.cx()
        ).await).unwrap_or_else(|fault| panic!("{action} settlement refused: {fault:?}"));
        assert_eq!(app.snapshot().expect("the PDF stays open"), before, "{action}: a view action never edits the document");
    }
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("blank editor closes");
}
/// 📏️ Host turns one shell command (its ingress pages, then every continuation until its typed operation settles) may spend: the wire floor is a page or two, so a command that needs more is a retained owner that stopped advancing.
const INGRESS_COMMAND_TURN_LIMIT: usize = 256;
/// 🐚️ One reactor turn of the shell side that, unlike [`ShellSide::turn`], also acknowledges every published patch on a later turn, as the browser shell acknowledges each installed patch.
async fn ingress_turn(shell: &mut ShellSide, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, page: &mut Option<(semio_plugin::kernel::CommandPageCursor, semio_plugin::kernel::FixedCommandPage)>) -> (semio_plugin::kernel::CommandIngressStatus, ShardTurn) {
    use semio_plugin::kernel::{CommandIngressStatus, Effect, Event, MessageEndpoint, PluginInstanceId};
    let mut event = shell.events.pop_front();
    let (mut result, report) = shard_turn(runtime, turn_state.as_ref(), scope, &mut event, page).await.expect("the shell turn is funded");
    if let Some(event) = event { shell.events.push_front(event) }
    if let Some(receipt) = result.ui_patch_receipt {
        for patch in result.ui_patches.iter() { shell.events.push_back(Event::PatchAck { receipt, surface: patch.surface.as_ref().to_string(), revision: patch.revision.0 }) }
    }
    for effect in std::mem::take(&mut result.effects) {
        match effect {
            Effect::SendMessage { target: MessageEndpoint::Shell { .. }, ref payload  , .. } if shell_ack_of(payload).is_some() => {
                let payload = shell_ack_of(payload).expect("typed-operation page");
                shell.events.push_back(Event::Message { source: MessageEndpoint::Shell { instance: PluginInstanceId(shell.instance.to_string()) }, payload });
            }
            Effect::SpawnJob { job, kind, input, .. } if kind == semio_plugin::kernel::FRAMEWORK_RESERVED_JOB_KIND => {
                let (output, _) = semio_plugin_reactor_jobs::reserved::drive_framework_reserved_registry_job(job, input, scope.cx(), &mut |_| Ok(())).expect("the host drives the reserved job to its output");
                shell.events.push_back(Event::JobCompleted { job, result: semio_plugin::kernel::RequestOutcome::Ok(output) });
            }
            effect => shell.effects.push(effect),
        }
    }
    (std::mem::replace(&mut result.command_ingress, CommandIngressStatus::Idle), report)
}
/// ⌨️ Sends one wire command (`AppCommand::Command`, its pages one per turn) exactly as the shell does, then turns until its typed operation settles and every acknowledgement is delivered; answers the turns it took, or the census of the turns of a command that never settled.
async fn ingress_command(shell: &mut ShellSide, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, seq: u64, wire: semio_framework_value::DslValue, view: &semio_plugin::ViewModel) -> Result<usize, String> {
    use semio_plugin::kernel::{CommandBatch, CommandBatchDriver, CommandBatchProgress, CommandEnvelope, CommandEnvelopeSet, COMMAND_PAGE_MAXIMUM_BYTES};
    use semio_plugin::PluginApp as _;
    let command = semio_os_kernel::AppCommand::Command { seq, command: semio_os_kernel::pack_rt::encode_wire_value(&wire), view_state: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(view)) };
    let encoded = semio_os_kernel::encode_app_command(&command).await.expect("the command encodes");
    let mut envelopes = CommandEnvelopeSet::try_new().expect("fixed command batch authority");
    envelopes.try_push(CommandEnvelope { instance: shell.instance, seq, command: encoded }).unwrap_or_else(|(fault, _)| panic!("admit command: {fault:?}"));
    let batch = CommandBatch::try_new(seq, envelopes).unwrap_or_else(|(fault, _)| panic!("admit command batch: {fault:?}"));
    let mut driver = CommandBatchDriver::new(seq, batch);
    let mut census = std::collections::BTreeMap::<String, usize>::new();
    let mut spans = std::collections::BTreeMap::<String, usize>::new();
    let mut turns = 0;
    loop {
        let mut page = driver.next_page().map_err(|fault| format!("{fault:?}"))?;
        let (status, report) = ingress_turn(shell, runtime, turn_state.as_ref(), scope, &mut page).await;
        *spans.entry(format!("{} {} spent={} copied={} released={}", report.status, report.sources, report.spent, report.retained.copied_bytes, report.retained.released_bytes)).or_default() += 1;
        turns += 1;
        *census.entry(format!("{status:?}").chars().take(96).collect()).or_default() += 1;
        match driver.observe(&status, COMMAND_PAGE_MAXIMUM_BYTES).map_err(|fault| format!("{fault:?}"))? {
            CommandBatchProgress::Complete => break,
            CommandBatchProgress::Faulted => return Err(format!("faulted after {turns} turns: {census:?}")),
            _ => {}
        }
        if turns >= INGRESS_COMMAND_TURN_LIMIT { return Err(format!("ingress did not complete in {turns} turns: {census:?} spans={spans:?} live={} diagnostic: {}", shell_host(runtime, shell.instance, |app| app.live_typed_operation_slots()), shell_host(runtime, shell.instance, |app| app.typed_operation_diagnostic()))) }
    }
    while shell.events.front().is_some() || shell_host(runtime, shell.instance, |app| app.has_pending_typed_operations() || app.store_constructor_is_pending()) {
        if turns >= INGRESS_COMMAND_TURN_LIMIT { return Err(format!("operation did not settle in {turns} turns: {census:?} {}", shell_host(runtime, shell.instance, |app| app.typed_operation_diagnostic()))) }
        ingress_turn(shell, runtime, turn_state.as_ref(), scope, &mut None).await;
        turns += 1;
    }
    if turns > 40 { eprintln!("slow command seq {seq}: {turns} turns {census:?} {spans:?}") }
    Ok(turns)
}
/// ⚖️ LAW: the reactor's quiet-turn verdict of a retained command matches the language-agnostic cases in `🧫️cases/🔇️quiet-turns.json`: a silent turn costing nothing is quiet; every other turn, however often it repeats the same price, is progress.
#[test]
fn the_quiet_turn_verdict_of_a_retained_command_matches_the_language_agnostic_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases/🔇️quiet-turns.json")).expect("the quiet turn cases are JSON");
    let number = |value: &serde_json::Value| value.as_u64().expect("a case number");
    for case in cases["cases"].as_array().expect("cases") {
        for (index, turn) in case["turns"].as_array().expect("turns").iter().enumerate() {
            let cost: Vec<u64> = turn["cost"].as_array().expect("cost").iter().map(number).collect();
            let verdict = semio_plugin::reactor_turn_laws::command_turn_is_quiet(turn["silent"].as_bool().expect("silent"), cost.try_into().expect("five cost counters"));
            assert_eq!(verdict, turn["quiet"].as_bool().expect("quiet"), "{} (turn {index})", case["name"]);
        }
    }
}
/// ⚖️ LAW: every shell command of a mounted PDF editor, however many came before it (104 here), completes its ingress and settles its typed operation within a bounded number of host turns, and the last quarter of the commands is never slower than the first. A retained command whose budget cannot advance it answers `more-work` forever and holds the plugin lane until the host's wall refuses it (`plugin.command-ingress-stalled`).
///
/// 🐢️ Drives the browser's own sequence: every window surface mounted, then per edit one `noteShellCommand` action and one public `set-info-field` command, each as paged `AppCommand::Command` wire frames with every published patch acknowledged.
#[semio_framework_async_macros::async_test]
async fn mounted_pdf_shell_commands_settle_in_bounded_turns_however_many_precede_them() {
    use semio_framework_value::DslValue;
    use semio_plugin::{artifact_app_laws as laws, kernel::Effect, PluginApp as _};
    let text = |value: &str| DslValue::String(value.into());
    let original = crate::standards::v1_7::subsets::base::io::import::decode_pdf(fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf")).unwrap();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let ShardHost { runtime, definition, app_id, .. } = pdf17_shard_host();
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    let instance = 4_033;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else { panic!("the PDF can produce a document load") };
    let mut shell = ShellSide { instance, events: Default::default(), effects: Vec::new() };
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let cell = runtime.instances.borrow().get(instance).cloned().expect("the live PDF instance");
    {
        let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
        semio_plugin::with_authoring_identity!(|identity| laws::load_document(&mut host.app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()).await).unwrap();
    }
    drop(cell);
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let windows = declared_windows(&definition);
    let mode = definition["defaultModeId"].as_str().expect("the app names its default mode").to_string();
    let mut surfaces = ShardShell::default();
    for index in 0..windows.len() {
        shard_request_surface(&runtime, turn_state.as_ref(), &mut scope, &mut surfaces, instance, &windows, index, &mode, semio_ui_locale::Locale::En).await.unwrap_or_else(|silent| panic!("{silent}"));
    }
    let (kind, _) = windows[0].clone();
    let view = semio_plugin::ViewModel { active_mode_id: Some(mode.clone()), active_window_kind_id: Some(kind.clone()), window_id: Some(kind.clone()), focused_window_id: Some(kind.clone()), window_instances: windows.iter().map(|(kind, _)| semio_plugin::ViewWindowInstance { id: kind.clone(), window_kind_id: kind.clone() }).collect(), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let owner = semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "stdio".into(), app_id: app_id.clone() };
    let fields = ["creator", "producer", "keywords", "subject"];
    let mut seq = 600;
    let mut spent = Vec::new();
    for round in 0..13 {
        for field in fields {
            let note = semio_framework::manifest::ActionInvocation {
                expected_document_revision: None,
                address: semio_framework::manifest::ActionAddress { plugin_id: "stdio".into(), app_id: app_id.clone(), mode_id: mode.clone(), window_kind_id: kind.clone(), window_instance_id: kind.clone(), action_id: "noteShellCommand".into() },
                arguments: [("commandId".to_string(), text("set-info-field")), ("label".to_string(), DslValue::object([("en".into(), text("Set Info Field")), ("de".into(), text("Infofeld setzen"))]))].into_iter().collect(),
            };
            seq += 1;
            let turns = ingress_command(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, semio_framework_value::ToValue::to_value(&note), &view).await.unwrap_or_else(|census| panic!("round {round} {field}: noteShellCommand after {} commands: {census}", spent.len()));
            spent.push(("noteShellCommand", turns, shell_host(&runtime, instance, |app| app.live_typed_operation_slots()))); eprintln!("ingress {:?}", spent.last());
            let edit = semio_framework::manifest::CommandInvocation {
                address: semio_framework::manifest::CommandAddress { owner: owner.clone(), command_id: "set-info-field".into() },
                arguments: [("object".to_string(), text(field)), ("text".to_string(), text(&format!("v{round}{field}")))].into_iter().collect(),
            };
            seq += 1;
            let before = shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone());
            let turns = ingress_command(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, semio_framework_value::ToValue::to_value(&edit), &view).await.unwrap_or_else(|census| panic!("round {round} {field}: set-info-field after {} commands: {census}", spent.len()));
            spent.push(("set-info-field", turns, shell_host(&runtime, instance, |app| app.live_typed_operation_slots()))); eprintln!("ingress {:?}", spent.last());
            assert_ne!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), before, "round {round}: set-info-field {field} edits the document");
        }
    }
    eprintln!("ingress turns per command: {spent:?}");
    let (head, tail) = spent.split_at(spent.len() / 4);
    let (head_slowest, tail_slowest) = (head.iter().map(|entry| entry.1).max().unwrap_or(0), tail[tail.len() - head.len()..].iter().map(|entry| entry.1).max().unwrap_or(0));
    assert!(tail_slowest <= head_slowest, "the slowest of the last {} commands ({tail_slowest} turns) exceeds the slowest of the first {} ({head_slowest}): a command's cost depends on how many came before it", head.len(), head.len());
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    fuel.settle(scope.cx());
    shard_hide_declared_surfaces(&runtime, turn_state.as_ref(), &mut scope, instance, &definition, &[semio_ui_locale::Locale::En]).await;
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime).await;
}
/// ⚖️ LAW: a refused command (a page rotation that is no multiple of 90, a page that does not exist) leaves no retained command or lane that spins: the `noteShellCommand` and the valid edit after it settle in bounded turns, round after round, and no typed-operation slot stays live.
#[semio_framework_async_macros::async_test]
async fn mounted_pdf_refused_commands_leave_no_spinning_lane_for_the_next_command() {
    use semio_framework_value::DslValue;
    use semio_plugin::{artifact_app_laws as laws, kernel::Effect, PluginApp as _};
    let text = |value: &str| DslValue::String(value.into());
    let original = crate::standards::v1_7::subsets::base::io::import::decode_pdf(fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf")).unwrap();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let ShardHost { runtime, definition, app_id, .. } = pdf17_shard_host();
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    let instance = 4_034;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let Effect::LoadDocument { pack, spr } = semio_s_artifact_stdio_contract::load_example_effect(&original, STDIO_PDF17_DOCUMENT_SCHEMA) else { panic!("the PDF can produce a document load") };
    let mut shell = ShellSide { instance, events: Default::default(), effects: Vec::new() };
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let cell = runtime.instances.borrow().get(instance).cloned().expect("the live PDF instance");
    {
        let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
        semio_plugin::with_authoring_identity!(|identity| laws::load_document(&mut host.app, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut identity, scope.cx()).await).unwrap();
    }
    drop(cell);
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    let windows = declared_windows(&definition);
    let mode = definition["defaultModeId"].as_str().expect("the app names its default mode").to_string();
    let mut surfaces = ShardShell::default();
    for index in 0..windows.len() {
        shard_request_surface(&runtime, turn_state.as_ref(), &mut scope, &mut surfaces, instance, &windows, index, &mode, semio_ui_locale::Locale::En).await.unwrap_or_else(|silent| panic!("{silent}"));
    }
    let (kind, _) = windows[0].clone();
    let view = semio_plugin::ViewModel { active_mode_id: Some(mode.clone()), active_window_kind_id: Some(kind.clone()), window_id: Some(kind.clone()), focused_window_id: Some(kind.clone()), window_instances: windows.iter().map(|(kind, _)| semio_plugin::ViewWindowInstance { id: kind.clone(), window_kind_id: kind.clone() }).collect(), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let owner = semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "stdio".into(), app_id: app_id.clone() };
    let note = |command: &str| semio_framework::manifest::ActionInvocation {
        expected_document_revision: None,
        address: semio_framework::manifest::ActionAddress { plugin_id: "stdio".into(), app_id: app_id.clone(), mode_id: mode.clone(), window_kind_id: kind.clone(), window_instance_id: kind.clone(), action_id: "noteShellCommand".into() },
        arguments: [("commandId".to_string(), text(command)), ("label".to_string(), DslValue::object([("en".into(), text(command)), ("de".into(), text(command))]))].into_iter().collect(),
    };
    let command = |id: &str, arguments: Vec<(&str, DslValue)>| semio_framework::manifest::CommandInvocation {
        address: semio_framework::manifest::CommandAddress { owner: owner.clone(), command_id: id.into() },
        arguments: arguments.into_iter().map(|(key, value)| (key.to_string(), value)).collect(),
    };
    let mut seq = 700;
    let mut spent = Vec::new();
    for round in 0..8 {
        let refused = if round % 2 == 0 {
            command("set-page-rotation", vec![("page", DslValue::float(1.0)), ("x", DslValue::float(45.0))])
        } else {
            command("insert-text", vec![("page", DslValue::float(99.0)), ("x", DslValue::float(72.0)), ("y", DslValue::float(700.0)), ("height", DslValue::float(12.0)), ("text", text("nowhere"))])
        };
        let before = shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone());
        seq += 1;
        let outcome = ingress_command(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, semio_framework_value::ToValue::to_value(&refused), &view).await;
        match outcome {
            Ok(turns) => spent.push(("refused", turns)),
            Err(census) if census.starts_with("faulted") => spent.push(("refused-fault", 0)),
            Err(census) => panic!("round {round}: refused command spun after {} commands: {census}", spent.len()),
        }
        assert_eq!(shell_host(&runtime, instance, |app| app.snapshot().unwrap().clone()), before, "round {round}: a refused command edits nothing");
        for (label, wire) in [("noteShellCommand", semio_framework_value::ToValue::to_value(&note("set-info-field"))), ("set-info-field", semio_framework_value::ToValue::to_value(&command("set-info-field", vec![("object", text("creator")), ("text", text(&format!("after{round}")))])))] {
            seq += 1;
            let turns = ingress_command(&mut shell, &runtime, turn_state.as_ref(), &mut scope, seq, wire, &view).await.unwrap_or_else(|census| panic!("round {round}: {label} after a refusal ({} commands): {census}", spent.len()));
            spent.push((label, turns));
        }
        eprintln!("refusal round {round}: {:?} live={}", &spent[spent.len() - 3..], shell_host(&runtime, instance, |app| app.live_typed_operation_slots()));
        assert_eq!(shell_host(&runtime, instance, |app| app.live_typed_operation_slots()), 0, "round {round}: a settled command owns no typed-operation slot");
    }
    shell.settle(&runtime, turn_state.as_ref(), &mut scope).await;
    fuel.settle(scope.cx());
    shard_hide_declared_surfaces(&runtime, turn_state.as_ref(), &mut scope, instance, &definition, &[semio_ui_locale::Locale::En]).await;
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime).await;
}
