//! 💾️ PDF 1.7 editor incremental save laws on opened natural files: appends, cancellation, compact new documents and the output ceiling.

#![allow(dead_code, unused_imports)]

use crate::editor::pdf17::modes::edit;
use crate::editor::pdf17::modes::edit::windows::main;
use crate::standards::v1_7::subsets::base::schema::mutations::PdfMutation;
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfSnapshot, STDIO_PDF17_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactEditor, Editor};
use semio_framework_test_fixtures::{fixture_bytes, fixture_text};
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::PDF_ARTIFACT_SCHEMA_ID;
#[allow(unused_imports)]
use {semio_plugin::built_to_component_tree, semio_plugin::ArtifactView, semio_plugin::ComponentTree, semio_plugin::ConfigView, semio_framework_artifact_reference::Dialect, semio_plugin::DraftView, semio_plugin::Emit, semio_plugin::Fault, semio_plugin::NoConfig, semio_plugin::NoConfigMutation, semio_plugin::NoDraft, semio_plugin::NoDraftMutation, semio_plugin::NoPresence, semio_plugin::NoPresenceMutation, semio_plugin::NoTransient, semio_plugin::NoTransientMutation, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::editor::pdf17::*;


use semio_s_artifact_stdio_pdf_pdf17_editor_test_harness::*;

#[semio_framework_async_macros::async_test]
async fn natural_file_route_matches_independent_rotation_and_retains_other_pdf_objects() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📄️natural-file-edit/🔣️.json")).unwrap();
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    assert_eq!(codec.format_kind, fixture["codec"]["formatKind"].as_str().unwrap());
    assert_eq!(codec.extension, fixture["codec"]["extension"].as_str().unwrap());
    assert_eq!(codec.media_type, fixture["codec"]["mediaType"].as_str().unwrap());
    assert_eq!(codec.binary, fixture["codec"]["binary"].as_bool().unwrap());
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.to_vec(), 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let original = app.snapshot().unwrap().clone();
    let action = &fixture["action"];
    let args = semio_framework_value::DslValue::object([
        ("page".into(), semio_framework_value::DslValue::float(action["page"].as_f64().unwrap())),
        ("x".into(), semio_framework_value::DslValue::float(action["x"].as_f64().unwrap())),
    ]);
    semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
        &mut app, action["id"].as_str().unwrap(), Some(args.clone()), &meta, &mut identity, scope.cx(), policy.close
    ).await).unwrap();
    semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
        &mut app, meta.instance_id, policy, &mut identity, scope.cx()
    ).await).unwrap();
    let snapshot = app.snapshot().unwrap();
    let index = action["page"].as_u64().unwrap() as usize - 1;
    let rotation = action["x"].as_u64().unwrap() as u16;
    assert_eq!(snapshot.pages[0], original.pages[0], "an unedited page remains unchanged");
    let bytes = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    if let Some(path) = std::env::var_os("SEMIO_PDF_SAVE_ROTATED_OUTPUT") { std::fs::write(path, &bytes).unwrap(); }
    let revision = app.document_base_revision().unwrap();
    let document = app.document_identity().unwrap();
    assert_eq!(app.document_base_revision().unwrap(), revision);
    assert_eq!(app.document_identity().as_deref(), Some(document.as_str()));
    let reference_spec = semio_repo_test_host::parse_json(&fixture["mutation"].to_string()).unwrap();
    let reference = oracle::oracle_apply_mutation(input, &reference_spec).expect("lopdf independently edits the input");
    let observed = oracle::project_pdf_1_7(&bytes).expect("lopdf reads natural output");
    assert_eq!(observed, oracle::project_pdf_1_7(&reference).unwrap());
    let observed: serde_json::Value = serde_json::from_str(&observed.to_string()).unwrap();
    assert_eq!(observed["pageCount"], fixture["expected"]["pageCount"]);
    assert_eq!(observed["pages"][index]["rotate"], fixture["expected"]["rotation"]);
    let mut reopened_app = open_registered_pdf_through(bytes, 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let reopened = reopened_app.snapshot().unwrap();
    assert_eq!(reopened.pages[index].rotate, i32::from(rotation));
    assert_eq!(reopened.pages[0].text(), original.pages[0].text());
    assert_eq!(reopened.info, original.info);
    assert!(<Pdf17Editor as ArtifactEditor>::decode_natural_file(fixture["invalidText"].as_str().unwrap().as_bytes()).is_err());
    laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened editor closes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}


/// 🛡️ Upkeep between two Save turns never closes the live media export preparation; only a retained refusal or the closing app owns that close.
#[semio_framework_async_macros::async_test]
async fn maintenance_between_save_turns_keeps_the_live_media_export() {
    use semio_plugin::artifact_app_laws as laws;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.to_vec(), 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let bytes = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, true).await;
    assert!(bytes.starts_with(b"%PDF-"));
    assert_eq!(semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_page_count(&bytes).unwrap(), 2);
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 📂️ Opens an existing PDF, edits its title and inserts text on page one, saves it natively and reopens it with both pages intact; lopdf reads the same pages, title and text operators.
#[semio_framework_async_macros::async_test]
async fn natural_file_route_edits_title_and_inserts_text_then_saves_both_pages() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    use semio_plugin::artifact_app_laws as laws;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.to_vec(), 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let original = app.snapshot().unwrap().clone();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let number = |value: f64| semio_framework_value::DslValue::float(value);
    let edits = [
        ("set-info-field", semio_framework_value::DslValue::object([("object".into(), text("title")), ("field".into(), text("text")), ("value".into(), text("Edited Title"))])),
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
    let bytes = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    if let Some(path) = std::env::var_os("SEMIO_PDF_SAVE_IMPORTED_OUTPUT") { std::fs::write(path, &bytes).unwrap(); }
    assert_eq!(oracle::reference_page_count(&bytes).unwrap(), 2);
    let operators = oracle::reference_page_operator_names(&bytes).unwrap();
    assert!(operators[0].iter().any(|operator| operator == "Tj"), "lopdf reads the inserted text on page one: {operators:?}");
    assert!(operators[1].is_empty(), "page two keeps its empty content: {operators:?}");
    assert!(oracle::project_pdf_1_7(&bytes).unwrap().to_string().contains("Edited Title"));
    let mut reopened_app = open_registered_pdf_through(bytes, 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let reopened = reopened_app.snapshot().unwrap();
    assert_eq!(reopened.info.title.as_deref(), Some("Edited Title"));
    assert_eq!(reopened.info.author, original.info.author);
    assert!(crate::editor::page::objects(&reopened).iter().any(|object| object.text == "Hello"));
    assert_eq!(reopened.pages[1], original.pages[1]);
    assert_eq!(reopened.fonts, original.fonts);
    laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened editor closes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 💾️ The registered Save of an opened PDF appends to the retained original (exact prefix; lopdf reads the edit), a second Save stacks on the first, and editing the title back restores the retained Info.
#[semio_framework_async_macros::async_test]
async fn natural_file_route_save_appends_to_the_opened_file_and_stacks_the_second_save() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    use semio_plugin::artifact_app_laws as laws;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.to_vec(), 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let original = app.snapshot().unwrap().clone();
    assert_eq!(custody_file(&mut app).as_deref(), Some(&input[..]), "opening retains the original file bytes");
    let dump = |name: &str, bytes: &[u8]| if let Some(directory) = std::env::var_os("SEMIO_PDF_INCREMENTAL_DIR") { std::fs::write(std::path::Path::new(&directory).join(name), bytes).unwrap(); };

    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Edited Title"), insert_text_edit(1.0, "Hello")]).await;
    let first = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    dump("app-two-pages-first.pdf", &first);
    assert_appended(input, &first, 16 * 1024);
    assert_eq!(oracle::reference_page_count(&first).unwrap(), 2);
    let operators = oracle::reference_page_operator_names(&first).unwrap();
    assert!(operators[0].iter().any(|operator| operator == "Tj"), "lopdf reads the inserted text on page one: {operators:?}");
    assert!(operators[1].is_empty(), "page two keeps its empty content: {operators:?}");
    assert!(oracle::project_pdf_1_7(&first).unwrap().to_string().contains("Edited Title"));
    assert_eq!(custody_file(&mut app).as_deref(), Some(first.as_slice()), "the saved file is the next Save's base");

    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Second Title"), insert_text_edit(2.0, "World")]).await;
    let second = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    dump("app-two-pages-second.pdf", &second);
    assert_appended(&first, &second, 16 * 1024);
    assert!(second.starts_with(input));
    assert_eq!(oracle::reference_page_count(&second).unwrap(), 2);
    let operators = oracle::reference_page_operator_names(&second).unwrap();
    assert!(operators[0].iter().any(|operator| operator == "Tj") && operators[1].iter().any(|operator| operator == "Tj"), "both pages show their text: {operators:?}");
    assert!(oracle::project_pdf_1_7(&second).unwrap().to_string().contains("Second Title"));
    assert_eq!(custody_file(&mut app).as_deref(), Some(second.as_slice()));

    if let Some(title) = original.info.title.clone() {
        edit_open_pdf(&mut app, &mut scope, vec![title_edit(&title)]).await;
        let third = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
        assert_appended(&second, &third, 16 * 1024);
        let projection = oracle::project_pdf_1_7(&third).unwrap().to_string();
        assert!(projection.contains(&title) && !projection.contains("Second Title"), "the retained Info is restored: {projection}");
    }

    let mut reopened_app = open_registered_pdf_through(second, 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let reopened = reopened_app.snapshot().unwrap();
    assert_eq!(reopened.info.title.as_deref(), Some("Second Title"));
    let texts: Vec<_> = crate::editor::page::objects(&reopened).into_iter().map(|object| object.text).collect();
    assert!(texts.iter().any(|text| text == "Hello") && texts.iter().any(|text| text == "World"), "{texts:?}");
    laws::close_registered_fixture_app(&mut reopened_app, policy, scope.cx()).expect("reopened editor closes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 🌐️ The same append-then-stack Save on the generated 120 page document, every open, edit and Save turn under the browser's fuel and interactive grants.
#[semio_framework_async_macros::async_test]
async fn natural_source_route_save_appends_to_a_120_page_document_under_the_browser_grants() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    use semio_plugin::artifact_app_laws as laws;
    let spec = serde_json::json!({ "pageCount": 120, "segmentCount": 32, "labelPrefix": "Page", "font": { "name": "helv", "face": "Helvetica", "encoding": "WinAnsiEncoding" } });
    let input = large_pdf(&spec);
    assert!(input.len() >= 64 * 1024, "the native Save crosses a checkpoint");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let browser = Some((BROWSER_TURN_FUEL, policy.preparation));
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.clone(), 120, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    assert_eq!(custody_file(&mut app).as_deref(), Some(input.as_slice()), "opening retains the original file bytes");
    let dump = |name: &str, bytes: &[u8]| if let Some(directory) = std::env::var_os("SEMIO_PDF_INCREMENTAL_DIR") { std::fs::write(std::path::Path::new(&directory).join(name), bytes).unwrap(); };

    edit_open_pdf(&mut app, &mut scope, vec![insert_text_edit(1.0, "Hello")]).await;
    let (first, checkpoints) = save_natural_bytes_with_checkpoints(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false, browser).await;
    let expected: Vec<u64> = (1..=first.len() / (64 * 1024)).map(|index| (index * 64 * 1024) as u64).collect();
    assert_eq!(checkpoints, expected, "registered Save publishes every complete 64 KiB output checkpoint");
    dump("app-large-first.pdf", &first);
    assert_appended(&input, &first, 16 * 1024);
    assert_eq!(oracle::reference_page_count(&first).unwrap(), 120);
    let operators = oracle::reference_page_operator_names(&first).unwrap();
    assert!(operators[0].iter().any(|operator| operator == "Tj") && operators[119].iter().filter(|operator| *operator == "Tj").count() == 1, "only page one gained text");

    edit_open_pdf(&mut app, &mut scope, vec![insert_text_edit(120.0, "World")]).await;
    let second = save_natural_bytes_under(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false, browser).await;
    dump("app-large-second.pdf", &second);
    assert_appended(&first, &second, 16 * 1024);
    assert_eq!(oracle::reference_page_count(&second).unwrap(), 120);
    let operators = oracle::reference_page_operator_names(&second).unwrap();
    assert_eq!(operators[119].iter().filter(|operator| *operator == "Tj").count(), 2, "page 120 gained its text");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 🛑️ Cancelling a Save mid-way publishes nothing and leaves the custody base untouched; the next Save is the complete one.
#[semio_framework_async_macros::async_test]
async fn cancelling_an_opened_pdf_save_midway_publishes_nothing_and_keeps_the_base() {
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.to_vec(), 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Cancelled"), insert_text_edit(1.0, "Hello")]).await;
    let revision = app.document_base_revision().unwrap();
    let document = app.document_identity().unwrap();
    app.bind_instance_id(meta.instance_id).await;
    app.media.media_poll_budget_us = 0;
    let (fuel, grant) = (laws::OriginalFixtureCaller::turn_fuel(), scope.cx().retained_grant());
    let mut submitted = None;
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        laws::fixture_renew_turn(scope.cx(), fuel, grant).expect("PDF Save submission turn is funded");
        if app.submit_media_export_checked(semio_plugin::NATURAL_FILE_PORT, &document, revision, None, &mut submitted, scope.cx()).await.expect("checked PDF Save submission") { break }
    }
    let handle = submitted.expect("registered PDF Save handle");
    for _ in 0..2 {
        laws::fixture_renew_turn(scope.cx(), fuel, grant).expect("PDF Save poll turn is funded");
        assert!(matches!(laws::poll_fixture_media_export(&mut app, &handle, scope.cx()).await.expect("registered PDF Save poll"), semio_plugin::ArtifactMediaExportPoll::Running { .. }), "the Save must still be running when it is cancelled");
    }
    laws::fixture_renew_turn(scope.cx(), fuel, grant).expect("PDF Save cancel turn is funded");
    PluginApp::cancel_media_export(&mut app, &handle).await.expect("registered PDF Save cancels");
    let mut published = false;
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        laws::fixture_renew_turn(scope.cx(), fuel, grant).expect("PDF Save poll turn is funded");
        match laws::poll_fixture_media_export(&mut app, &handle, scope.cx()).await {
            Ok(semio_plugin::ArtifactMediaExportPoll::Running { .. }) => {}
            Ok(semio_plugin::ArtifactMediaExportPoll::Complete(_)) => { published = true; break }
            _ => break,
        }
    }
    assert!(!published, "a cancelled Save publishes no file");
    assert_eq!(custody_file(&mut app).as_deref(), Some(&input[..]), "a cancelled Save leaves the retained original untouched");
    let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, true).await;
    assert_appended(input, &saved, 16 * 1024);
    assert_eq!(custody_file(&mut app).as_deref(), Some(saved.as_slice()));
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 🆕️ A document that was never opened from a file has no retained original: its Save is the compact writer's and nothing is rebased.
#[semio_framework_async_macros::async_test]
async fn a_new_pdf_document_still_saves_compactly() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    use semio_plugin::{artifact_app_laws as laws, EditorApp};
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    laws::ensure_fixture_cancellation_issuer(&mut app, scope.cx()).expect("mounted PDF instance is born");
    app.render_ctx().refresh_cache().await.expect("mounted PDF head is projected");
    edit_open_pdf(&mut app, &mut scope, vec![title_edit("Brand New")]).await;
    let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    assert!(saved.starts_with(b"%PDF-"));
    assert_eq!(oracle::reference_page_count(&saved).unwrap(), 1);
    assert!(oracle::project_pdf_1_7(&saved).unwrap().to_string().contains("Brand New"));
    assert_ne!(custody_file(&mut app).as_deref(), Some(saved.as_slice()), "a compact Save is not rebased");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 🛑️ LAW: a document whose typed output is over the natural-file ceiling is refused with the ceiling's own message within the open's turn bound, although retiring what it already built takes thousands of turns: the fault page is published as soon as the decoder refuses, before its worker session retires (the thesis' refusal used to stay invisible for 3,800 turns behind that retirement). The file is a 30-page pymupdf-checked PDF (`over-ceiling-fixture.py`) of 14,000 save and restore operators per page, 17 KB in all, whose typed pages and role mirrors pass the ceiling after about 20 pages.
#[semio_framework_async_macros::async_test]
async fn registered_pdf_over_the_output_ceiling_is_refused_promptly_with_the_ceiling_message() {
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{reference_page_count, reference_stream_bodies};

    let spec: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🛑️over-ceiling/spec.json")).unwrap();
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/🛑️over-ceiling/over-ceiling.pdf");
    let pages = spec["pageCount"].as_u64().unwrap() as usize;
    assert_eq!(reference_page_count(input).unwrap(), pages, "lopdf reads every page");
    let decoded = spec["decodedBytesPerPage"].as_u64().unwrap() as usize * pages + spec["paddingBytes"].as_u64().unwrap() as usize;
    assert_eq!(reference_stream_bodies(input).unwrap().iter().map(Vec::len).sum::<usize>(), decoded, "lopdf inflates the streams to the spec's size");
    let ceiling = spec["ceiling"].as_u64().unwrap();
    let mut scope = laws::OriginalFixtureScope::admit();
    let started = std::time::Instant::now();
    let refusal = try_open_registered_pdf_with(input.to_vec(), pages, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL, true, 4096).await.err().expect("a document over the output ceiling is refused");
    assert!(refusal.contains(&format!("maximum is {ceiling}")) && refusal.contains("output bytes"), "the refusal names the ceiling: {refusal}");
    println!("over-ceiling refusal after {:?}: {}", started.elapsed(), refusal.chars().take(400).collect::<String>());
}
