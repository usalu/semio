extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use semio_s_artifact_lowpoly_lowpoly_commands::media::*;
use semio_s_artifact_lowpoly_lowpoly_io::scene::snapshot_from_scene;
use semio_s_artifact_lowpoly_lowpoly_io::exchange::{import_file, ImportLoss};
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_framework::kernel::Effect;
use crate::context::{app, committed_edits, dispatch};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;

const QUAD: &str = "o Quad\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";

fn faces(snapshot: &LowpolySnapshot) -> usize {
    snapshot.objects.iter().map(|object| object.mesh_state.as_ref().map_or_else(|| semio_framework_3d::mesh::HalfedgeMesh::from_json(&object.mesh_content).expect("mesh").face_count(), |state| state.faces.len())).sum()
}

/// 📤️ Every editor format answers one download, commits nothing and, where it can be read, comes back with its faces.
#[semio_framework_async_macros::async_test]
async fn export_downloads_one_file_and_leaves_the_document_alone() {
    let mut a = app().await;
    let document = a.snapshot().expect("projection");
    let expected = faces(&document);
    assert!(expected > 0, "the boot document carries real faces");
    let edits = committed_edits(&mut a).await;
    for format in ["obj", "ply", "stl", "glb", "dxf"] {
        let payload = export_mesh::ExportMesh { format: format.into(), ..Default::default() };
        let history = semio_plugin::HistoryView::empty();
        let doc = semio_plugin::ArtifactView::new(&document, &history);
        let cfg = semio_plugin::ConfigView { snapshot: &Default::default(), window: None };
        let emit = export_mesh::handle(&payload, &doc, &cfg, &mut Default::default()).expect("export");
        let Some(Effect::DownloadMediaExport { filename, data, encoding, .. }) = emit.effects.first() else { panic!("expected a download") };
        let bytes = semio_framework::kernel::media_export_bytes(data, encoding.as_deref()).expect("bytes");
        let imported = snapshot_from_scene(import_file(filename, &bytes).expect("re-import")).expect("document");
        assert!(faces(&imported) >= expected, "{format} keeps the surface");
    }
    dispatch(&mut a, LowpolyCommand::ExportMesh(export_mesh::ExportMesh { format: "obj".into(), ..Default::default() })).await;
    assert_eq!(committed_edits(&mut a).await, edits, "an export commits nothing");
    assert_eq!(a.snapshot().expect("projection"), document, "an export leaves the document untouched");
}

/// 📥️ A data-url payload (what the shell hands back for `readAs: dataUrl`) decodes like raw text.
#[semio_framework_async_macros::async_test]
async fn opened_file_bytes_reads_raw_text_and_base64_data_urls() {
    assert_eq!(opened_file_bytes(QUAD).expect("raw"), QUAD.as_bytes());
    let data_url = format!("data:model/obj;base64,{}", base64_codec::base64_standard_encode(QUAD.as_bytes()));
    assert_eq!(opened_file_bytes(&data_url).expect("data url"), QUAD.as_bytes());
}

/// 📥️ Add keeps the existing objects, replace removes them; both are plain mutations of one edit.
#[semio_framework_async_macros::async_test]
async fn import_adds_to_or_replaces_the_scene_with_mutations() {
    let document = app().await.snapshot().expect("projection");
    let added = import_mutations(&document, "quad.obj", QUAD.as_bytes(), false, "test-seed").expect("add").0;
    assert_eq!(added.len(), 1);
    assert!(matches!(&added[0], LowpolyMutation::CreateObject(create) if create.index == document.objects.len() && create.object.name == "Quad"));
    let replaced = import_mutations(&document, "quad.obj", QUAD.as_bytes(), true, "test-seed").expect("replace").0;
    assert_eq!(replaced.len(), document.objects.len() + 1);
    assert_eq!(replaced.iter().filter(|mutation| matches!(mutation, LowpolyMutation::DeleteObject(_))).count(), document.objects.len());
    let refused = import_mutations(&document, "scene.step", QUAD.as_bytes(), false, "test-seed").expect_err("unknown format");
    assert_eq!(refused.problem, LowpolyFaultKind::MediaFormat);
}

/// 🌱️ A model window without objects offers the first steps instead of an empty canvas.
#[semio_framework_async_macros::async_test]
async fn an_empty_document_offers_the_first_steps() {
    let mut a = app().await;
    let rows: Vec<String> = a.snapshot().expect("projection").objects.iter().map(|object| semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(&object.id)).collect();
    crate::context::select(&mut a, &rows.iter().map(|row| ("object", row.as_str())).collect::<Vec<_>>()).await;
    crate::context::command(&mut a, "deleteSelection", serde_json::json!({})).await;
    assert!(a.snapshot().expect("projection").objects.is_empty());
    let shown = crate::context::render(&mut a, "lowpoly.play.main").await;
    for step in ["lowpoly.empty.addPrimitive", "lowpoly.empty.loadMeshRequest"] {
        assert!(shown.contains(step), "{step} is missing: {shown}");
    }
}

/// 📣️ A window learns in its language what a transfer left out; a headless run has nothing to tell.
#[semio_framework_async_macros::async_test]
async fn losses_become_one_localized_notice() {
    let losses = [ImportLoss::Skipped { kinds: "LINE".into(), count: 2 }];
    assert!(import_notice("plan.dxf", &losses, None).is_none());
    let file = semio_s_artifact_lowpoly_lowpoly_io::exchange::export_file(&app().await.snapshot().expect("projection"), "stl", &Default::default()).expect("export");
    for (locale, skipped, names) in [(semio_ui_locale::Locale::En, "were skipped", "object names"), (semio_ui_locale::Locale::De, "übersprungen", "Objektnamen")] {
        let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let Some(Effect::Notify { message }) = import_notice("plan.dxf", &losses, Some(&view)) else { panic!("import notice") };
        assert!(message.starts_with("plan.dxf: 2 ") && message.contains(skipped) && message.contains("LINE"), "{message}");
        let Some(Effect::Notify { message }) = export_notice(&file, Some(&view)) else { panic!("export notice") };
        assert!(message.contains(&file.name) && message.contains(names), "{message}");
    }
}
