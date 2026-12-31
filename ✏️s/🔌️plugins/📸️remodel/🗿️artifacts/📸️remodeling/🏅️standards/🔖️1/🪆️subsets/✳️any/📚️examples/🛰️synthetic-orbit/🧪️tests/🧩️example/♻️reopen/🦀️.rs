// ♻️ Documents whose one edit holds large binary operations, saved and opened again.

//#region ♻️Reopen
use super::*;
use crate::editor::remodeling::unit_tests::context::test_window;

/// 📦️ A committed sample capture of the remodel playground.
fn sample(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets").join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// 🖱️ Sends a picked file as a file picker does: as the action, which takes a file of any size, where the command wire does not.
async fn picked(app: &mut RemodelingApp, action: &str, arguments: Vec<(String, semio_plugin::DslValue)>) {
    let view_state = Some(std::sync::Arc::new(test_window(semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES)));
    let meta = semio_plugin::ActionMeta { view_state, ..semio_plugin::artifact_app_laws::meta("local") };
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(semio_plugin::DslValue::Object(arguments)), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} settle: {fault:?}"));
    settle(app, action).await;
}

/// 🔭️ The value of `key` in a load diagnostic.
fn told<'a>(diagnostic: &'a str, key: &str) -> Option<&'a str> {
    diagnostic.split_once(key).map(|(_, rest)| rest.split([' ', ']']).next().unwrap_or(rest))
}

/// 🔁️ Saves `app`'s document, opens it in a fresh instance and answers that instance's snapshot, printing the polls and the time
/// each hydration phase took. The history must be cleaned up within a bounded number of polls.
async fn reopened(app: &mut RemodelingApp, what: &str) -> RemodelingSnapshot {
    let files = semio_plugin::PluginApp::document_pack(&app.0).await.expect("the document saves");
    eprintln!("[reopen] {what}: pack {} B, history {} B", files.pack.len(), files.spr.len());
    let mut fresh = app_with_registry().await;
    let archive = semio_plugin::PluginApp::document_load_archive(&fresh.0, &files).expect("the saved pair is an archive");
    semio_plugin::artifact_app_laws::admit_document_archive_load(&mut fresh.0, semio_plugin::artifact_app_laws::LAW_DOCUMENT_LOAD_OPERATION, archive, fresh.1.cx()).expect("the load is admitted");
    let mut phases: Vec<(String, usize, std::time::Duration, String)> = Vec::new();
    let mut since = std::time::Instant::now();
    let mut longest = (std::time::Duration::ZERO, String::new());
    let measure = semio_plugin::artifact_app_laws::settle_document_archive_load_observed(&mut fresh.0, semio_plugin::artifact_app_laws::LAW_DOCUMENT_LOAD_OPERATION, &mut semio_plugin::artifact_app_laws::fixture_identity(), fresh.1.cx(), |loading, _, _| {
        let diagnostic = semio_plugin::PluginApp::document_load_diagnostic(loading, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance);
        let phase = told(&diagnostic, "phase=").unwrap_or("-").to_string();
        let retired = told(&diagnostic, "retired=").unwrap_or("-").to_string();
        let spent = since.elapsed();
        since = std::time::Instant::now();
        if spent > longest.0 {
            longest = (spent, phase.clone());
        }
        match phases.last_mut() {
            Some(last) if last.0 == phase => {
                last.1 += 1;
                last.2 += spent;
                last.3 = retired;
            }
            _ => phases.push((phase, 1, spent, retired)),
        }
    })
    .await;
    for (phase, polls, spent, retired) in &phases {
        eprintln!("[reopen] {what}: {phase} {polls} polls {spent:?} retired={retired}");
    }
    eprintln!("[reopen] {what}: longest gap between two polls {:?}, ending in {}", longest.0, longest.1);
    let measure = measure.expect("the saved document opens again");
    eprintln!("[reopen] {what}: ready after {} polls, {} of {}", measure.polls, measure.completed, measure.total);
    let cleaning: usize = phases.iter().filter(|phase| phase.0.starts_with("Retire")).map(|phase| phase.1).sum();
    assert!(cleaning <= 256, "{what}: the clean-up took {cleaning} polls");
    let snapshot = fresh.snapshot().expect("reopened snapshot");
    close(fresh);
    snapshot
}

/// ⚖️ LAW: an imported textured model, one edit of large content leaves, opens again with the same content.
#[semio_framework_async_macros::async_test]
async fn a_saved_imported_model_reopens() {
    let mut app = app_with_registry().await;
    let payload = format!("data:model/gltf-binary;base64,{}", base64_codec::base64_standard_encode(&sample("figure.glb")));
    picked(&mut app, "importModelFile", vec![("payload".into(), semio_plugin::DslValue::String(payload)), ("name".into(), semio_plugin::DslValue::String("figure.glb".into()))]).await;
    let saved = app.snapshot().expect("imported snapshot");
    assert_eq!(reopened(&mut app, "figure.glb").await, saved);
    close(app);
}

/// ⚖️ LAW: a capture of twenty-four photos opens again with the same content.
#[semio_framework_async_macros::async_test]
async fn a_saved_capture_of_twenty_four_photos_reopens() {
    let mut app = app_with_registry().await;
    for index in 0..24_u32 {
        let name = format!("figure-{index:02}.jpg");
        let payload = format!("data:image/jpeg;base64,{}", base64_codec::base64_standard_encode(&sample(&name)));
        let arguments = vec![
            ("payload".into(), semio_plugin::DslValue::String(payload)),
            ("name".into(), semio_plugin::DslValue::String(name)),
            ("index".into(), semio_framework_value::ToValue::to_value(&index)),
            ("total".into(), semio_framework_value::ToValue::to_value(&24_u32)),
        ];
        picked(&mut app, "importFramePayload", arguments).await;
    }
    let saved = app.snapshot().expect("imported snapshot");
    assert_eq!(reopened(&mut app, "24 photos").await, saved);
    close(app);
}
//#endregion ♻️Reopen
