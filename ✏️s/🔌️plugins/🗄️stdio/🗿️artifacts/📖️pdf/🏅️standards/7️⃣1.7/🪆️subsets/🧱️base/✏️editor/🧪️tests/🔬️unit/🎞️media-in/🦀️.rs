//! 🎞️ PDF 1.7 editor media-in laws: shard fuel, real-runtime mounts, stall faulting, the bachelor thesis and declared window surfaces.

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
async fn shard_fuel_open_through_the_paged_natural_source_with_a_warm_head() { shard_fuel_open(PdfIntake::NaturalSource, true).await }

#[semio_framework_async_macros::async_test]
async fn shard_fuel_open_through_the_paged_natural_source_with_a_cold_head() { shard_fuel_open(PdfIntake::NaturalSource, false).await }

#[semio_framework_async_macros::async_test]
async fn shard_fuel_open_through_the_media_route_with_a_warm_head() { shard_fuel_open(PdfIntake::Media, true).await }

#[semio_framework_async_macros::async_test]
async fn shard_fuel_open_through_the_media_route_with_a_cold_head() { shard_fuel_open(PdfIntake::Media, false).await }

#[semio_framework_async_macros::async_test]
async fn media_in_of_a_small_pdf_reaches_its_mount_through_the_real_runtime_under_the_shard_budget() { shard_media_in_law(false).await }

#[semio_framework_async_macros::async_test]
async fn media_in_of_a_small_pdf_reaches_its_mount_through_the_real_runtime_under_the_interactive_grant() { shard_media_in_law(true).await }

/// 🛑️ LAW: the reactor counts the consecutive quiet turns of one retained command (no work, no retained stock, no output) and calls it stalled exactly when they exhaust the idle limit; any progressing turn, and any other command, restarts the count. Past the limit the reactor faults the command with the named `plugin.command-stalled` fault instead of spinning until the shell's 300 s wall.
#[test]
fn a_quiet_retained_command_is_faulted_as_stalled_by_the_reactor() {
    use semio_plugin::reactor_turn_laws::{command_stalled, note_command_turn, set_command_idle_turn_limit, COMMAND_IDLE_TURN_LIMIT};
    set_command_idle_turn_limit(48);
    let streaks: Vec<bool> = (0..48).map(|_| command_stalled(note_command_turn(7, 90, true))).collect();
    assert!(streaks[..47].iter().all(|stalled| !stalled) && streaks[47], "the 48th consecutive quiet turn exhausts the limit of 48");
    assert!(!command_stalled(note_command_turn(7, 90, false)), "a progressing turn restarts the count");
    assert!(!(0..47).any(|_| command_stalled(note_command_turn(7, 90, true))), "47 quiet turns after a progressing one stay below the limit");
    assert!(!command_stalled(note_command_turn(7, 91, true)), "another command of the same instance starts its own count");
    assert!(!command_stalled(note_command_turn(8, 91, true)), "another instance starts its own count");
    assert_eq!(semio_plugin::reactor_turn_laws::COMMAND_STALLED_FAULT_CODE, "plugin.command-stalled");
    set_command_idle_turn_limit(COMMAND_IDLE_TURN_LIMIT);
}

/// 🛑️ LAW: a `MediaIn` that keeps making progress is never faulted as stalled, even under an idle limit of eight turns: its descriptor, payload, metadata and import custody never leaves the reactor eight consecutive turns without work or retained stock moving.
#[semio_framework_async_macros::async_test]
async fn a_progressing_media_in_is_never_faulted_as_stalled() {
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    semio_plugin::reactor_turn_laws::set_command_idle_turn_limit(8);
    let open = shard_media_in_open(pdf17_shard_host, Some(input), SHARD_MEDIA_IN_TURN_LIMIT, false, &[], pdf17_document_pages, async |_, _| {}).await;
    semio_plugin::reactor_turn_laws::set_command_idle_turn_limit(semio_plugin::reactor_turn_laws::COMMAND_IDLE_TURN_LIMIT);
    assert!(open.fault.is_none() && open.completed, "a progressing MediaIn was stopped: {:?} {}", open.fault, shard_census(&open));
}

/// 💾️ LAW: a PDF the browser opens through `AppCommand::MediaIn` (the real `PluginRuntime`, shard budget) keeps its original bytes in the local custody, so editing it and saving appends to the opened file (exact byte prefix, lopdf reads the edit) and a second Save stacks on the first, exactly as the natural-source route does.
#[semio_framework_async_macros::async_test]
async fn media_in_of_a_small_pdf_then_edit_and_save_appends_to_the_opened_file() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let saved = std::cell::RefCell::new(Vec::new());
    let open = shard_media_in_open(pdf17_shard_host, Some(input), SHARD_MEDIA_IN_TURN_LIMIT, false, &[], pdf17_document_pages, async |app: &mut ShardApp, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope| {
        assert_eq!(custody_file(app).as_deref(), Some(&input[..]), "MediaIn retains the original file bytes");
        edit_instance_pdf(app, scope, 4_022, vec![title_edit("Edited Title"), insert_text_edit(1.0, "Hello")]).await;
        let first = save_natural_bytes(app, scope, 4_022, &*codec.format_kind, &*codec.media_type, false).await;
        edit_instance_pdf(app, scope, 4_022, vec![insert_text_edit(2.0, "World")]).await;
        let second = save_natural_bytes(app, scope, 4_022, &*codec.format_kind, &*codec.media_type, false).await;
        saved.borrow_mut().extend([first, second]);
    }).await;
    assert!(open.completed && open.fault.is_none(), "MediaIn did not mount the document: {:?} {}", open.fault, shard_census(&open));
    let saved = saved.into_inner();
    let [first, second] = <[Vec<u8>; 2]>::try_from(saved).unwrap_or_else(|saved| panic!("two Saves ran, got {}", saved.len()));
    assert_appended(input, &first, 16 * 1024);
    assert_eq!(oracle::reference_page_count(&first).unwrap(), 2);
    assert!(oracle::reference_page_operator_names(&first).unwrap()[0].iter().any(|operator| operator == "Tj"), "lopdf reads the inserted text on page one");
    assert!(oracle::project_pdf_1_7(&first).unwrap().to_string().contains("Edited Title"));
    assert_appended(&first, &second, 16 * 1024);
    assert!(oracle::reference_page_operator_names(&second).unwrap()[1].iter().any(|operator| operator == "Tj"), "lopdf reads the inserted text on page two");
}

/// 🎓️ LAW: the 6.3 MB, 65-page bachelor thesis the browser file chooser hands over through `AppCommand::MediaIn` (the real `PluginRuntime`, the shell's only open route) is admitted under the natural-file decode ceiling instead of the 8 MiB ordinary media ceiling, mounts all 65 pages, and a title edit plus inserted text Save appends to the opened file (exact byte prefix) that lopdf reads with every page.
#[semio_framework_async_macros::async_test]
async fn media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let input = fixture_bytes!("../../../../../../🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
    assert!(input.len() > 6 << 20, "the thesis is the real 6.3 MB document");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let decoded: usize = oracle::reference_stream_bodies(input).unwrap().iter().map(Vec::len).sum();
    let turn_limit = real_world_turn_limit(decoded);
    let saved = std::cell::RefCell::new(None);
    let open = shard_media_in_open_with_wall(pdf17_shard_host, Some(input), turn_limit, false, &[], pdf17_document_pages, std::time::Duration::from_secs(600), async |app: &mut ShardApp, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope| {
        assert_eq!(custody_file(app).as_deref(), Some(&input[..]), "MediaIn retains the original file bytes");
        edit_instance_pdf(app, scope, 4_022, vec![title_edit("Edited Thesis"), insert_text_edit(1.0, "Hello")]).await;
        *saved.borrow_mut() = Some(save_natural_bytes(app, scope, 4_022, &*codec.format_kind, &*codec.media_type, false).await);
    }).await;
    assert!(open.fault.is_none(), "the thesis MediaIn faulted: {:?}", open.fault);
    assert!(open.completed, "the thesis MediaIn did not complete within {turn_limit} turns ({decoded} decoded stream bytes): {}", shard_census(&open));
    assert_eq!(open.document_pages, Some(65), "every thesis page is visible in the app: {}", shard_census(&open));
    println!("thesis MediaIn: {} turns, peak work {}", open.log.len(), open.peak_work);
    let saved = saved.into_inner().expect("the Save ran");
    assert_appended(input, &saved, 256 * 1024);
    assert_eq!(oracle::reference_page_count(&saved).unwrap(), 65, "lopdf reads every page of the saved thesis");
    assert!(oracle::project_pdf_1_7(&saved).unwrap().to_string().contains("Edited Thesis"));
    assert!(oracle::reference_page_operator_names(&saved).unwrap()[0].iter().any(|operator| operator == "Tj"), "lopdf reads the inserted text on page one");
}

/// 💾️ LAW: a PDF the browser opens through `AppCommand::MediaIn` (the real `PluginRuntime`, shard budget) and whose archive the first persistence loads back into the instance before the Save still appends to the opened file: the archive round trip keeps the document identity and the retained graph (its custody digest), the custody still holds the original, and the Save starts with the original bytes.
#[semio_framework_async_macros::async_test]
async fn media_in_then_archive_reload_then_edit_and_save_appends_to_the_opened_file() {
    use crate::standards::v1_7::subsets::base::io::import::original_custody as custody;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    use semio_plugin::PluginApp as _;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let saved = std::cell::RefCell::new(None);
    let open = shard_media_in_open(pdf17_shard_host, Some(input), SHARD_MEDIA_IN_TURN_LIMIT, false, &[], pdf17_document_pages, async |app: &mut ShardApp, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope| {
        let identity = app.document_identity().unwrap();
        let opened = app.snapshot().unwrap().objects.clone();
        reload_document_archive(app, scope).await;
        let reloaded = app.snapshot().unwrap().objects.clone();
        assert_eq!(reloaded, opened, "the archive round trip keeps every retained object");
        assert_eq!(app.document_identity().unwrap(), identity, "the archive round trip keeps the document identity");
        assert_eq!(custody::objects_digest(&reloaded), custody::objects_digest(&opened), "the archive round trip keeps the retained graph the custody is keyed by");
        assert_eq!(custody_file(app).as_deref(), Some(&input[..]), "the custody still holds the opened file after the reload");
        edit_instance_pdf(app, scope, 4_022, vec![title_edit("Edited Title"), insert_text_edit(1.0, "Hello")]).await;
        *saved.borrow_mut() = Some(save_natural_bytes(app, scope, 4_022, &*codec.format_kind, &*codec.media_type, false).await);
    }).await;
    assert!(open.completed && open.fault.is_none(), "MediaIn did not mount the document: {:?} {}", open.fault, shard_census(&open));
    let saved = saved.into_inner().expect("the Save ran");
    assert_appended(input, &saved, 16 * 1024);
    assert_eq!(oracle::reference_page_count(&saved).unwrap(), 2);
    assert!(oracle::reference_page_operator_names(&saved).unwrap()[0].iter().any(|operator| operator == "Tj"), "lopdf reads the inserted text on page one");
    assert!(oracle::project_pdf_1_7(&saved).unwrap().to_string().contains("Edited Title"));
}

#[semio_framework_async_macros::async_test]
async fn every_declared_pdf17_window_publishes_its_surface_before_and_after_the_document_mounts() {
    every_declared_window_publishes_its_surface(pdf17_shard_host, fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf"), pdf17_document_pages).await
}

#[semio_framework_async_macros::async_test]
async fn every_declared_pdf14_window_publishes_its_surface_before_and_after_the_document_mounts() {
    let mut snapshot = crate::standards::v1_4::subsets::base::schema::snapshot::PdfSnapshot::default();
    snapshot.pages[0].text = "Hello".into();
    let bytes = <crate::editor::pdf14::Pdf14Editor as ArtifactEditor>::encode_natural_file(&snapshot).expect("the PDF 1.4 page model saves");
    every_declared_window_publishes_its_surface(pdf14_shard_host, &bytes, pdf14_document_pages).await
}

/// 🪶️ A freshly born PDF editor app owns its stores, registries and queues as page tables only, so its whole live heap stays inside the bounded footprint the language-neutral law names before any document opens.
#[semio_framework_async_macros::async_test]
async fn a_freshly_born_pdf_app_and_its_stores_hold_only_a_small_bounded_heap_footprint() {
    use semio_plugin::{artifact_app_laws as laws, EditorApp};
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🪶️fresh-app-footprint/🔣️.json")).unwrap();
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let before = semio_framework_trace::retained_heap_bytes_on_this_thread();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    let born = semio_framework_trace::retained_heap_bytes_on_this_thread() - before;
    assert!(born > 0 && (born as u64) <= law["maximumBornBytes"].as_u64().unwrap(), "a fresh app births page tables, not slot bodies: {born} bytes");
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}
