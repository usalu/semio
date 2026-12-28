//! 🗺️ Laws of the JSON export as a full copy of the document: every part is written, and an import inserts every part as one
//! step. The document with all parts is one language-agnostic file; `serde_json` reads it and the exports independently.

use super::*;
use semio_plugin::ArtifactView;
use semio_ui_locale::{Locale, Terminology};
use semio_s_artifact_cad_cad_io::import_admission::CadImportFormat;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use serde_json::Value;

const COPY: &str = include_str!("../../../🧪️tests/🧫️fixtures/🗺️document-copy/🔣️.json");
const LISTS: [&str; 5] = ["drawings", "layers", "nodes", "constructionPlanes", "annotations"];

fn copy_file() -> Value {
    serde_json::from_str(COPY).unwrap()
}

async fn run(app: &mut CadFixtureApp, command: CadCommand) {
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the command is admitted");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), 1 << 20).await.expect("the command settles");
}

async fn import(app: &mut CadFixtureApp, payload: String) {
    println!("IMPORT {} bytes", payload.len());
    run(app, CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "model.json".into(), payload })).await;
}

async fn history(app: &mut CadFixtureApp, verb: &'static str) {
    settle_history_verb(&mut app.0, verb, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 📤️ The document as the editor's JSON export writes it.
fn exported(app: &CadFixtureApp) -> String {
    let snapshot = app.snapshot().expect("snapshot");
    let children = app.test_child_content_view();
    let view = semio_s_artifact_cad_cad_kit::CadPlayView::of(&snapshot, &children, Default::default(), Default::default());
    semio_framework_pack_json::to_json_string(&semio_s_artifact_cad_cad_kit::export_spatial_json(&view, &children, "modelspace", None).expect("the document exports"))
}

/// 🖼️ Everything the document holds, part by part and field by field, read from its stores: identities are replaced by what
/// they name (a layer by its name, a group by its label, an object by its pane, name and place), so two documents that hold
/// the same things read the same.
async fn portrait(app: &CadFixtureApp) -> Vec<(&'static str, Vec<String>)> {
    let snapshot = app.snapshot().expect("snapshot");
    let children = app.test_child_content_view();
    let layer = |id: &str| snapshot.layers.iter().find(|row| row.id == id).map_or_else(|| id.to_string(), |row| row.name.clone());
    let node = |id: &str| snapshot.nodes.iter().find(|row| row.id == id).map_or_else(|| id.to_string(), |row| row.label.clone());
    let mut names: Vec<(String, String)> = Vec::new();
    let mut objects = Vec::new();
    for pane in CadPaneId::all() {
        for mut object in pane_objects(app, pane).await {
            names.push((object.id.clone(), format!("{pane:?} {:?} {:?}", object.label, object.origin)));
            let topology = object.solid_handle.take().and_then(|id| children.typed_read::<SemioBrepSnapshot>("breps", &id).ok().map(|brep| format!("{:?}", *brep)));
            object.id.clear();
            object.primitives.clear();
            object.styling.layer = object.styling.layer.take().map(|id| layer(&id));
            object.styling.node = object.styling.node.take().map(|id| node(&id));
            objects.push(format!("{pane:?} {object:?} {topology:?}"));
        }
    }
    let named = |id: &str| names.iter().find(|(known, _)| known == id).map_or_else(|| id.to_string(), |(_, name)| name.clone());
    let layers = snapshot.layers.iter().map(|row| format!("{:?}", semio_s_artifact_cad_cad_model::snapshot::CadLayer { id: String::new(), ..row.clone() })).collect();
    let nodes = snapshot.nodes.iter().map(|row| format!("{} {}", row.label, row.kind)).collect();
    let planes = snapshot.construction_planes.iter().map(|row| format!("{:?}", semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane { id: String::new(), layer: layer(&row.layer), ..row.clone() })).collect();
    let annotations = snapshot.annotations.iter().map(|row| {
        let mut row = row.clone();
        row.id.clear();
        row.layer = layer(&row.layer);
        row.anchors.iter_mut().for_each(|anchor| anchor.object_id = named(&anchor.object_id));
        format!("{row:?}")
    }).collect();
    let references = snapshot.references_by_model_definition_id.iter().flat_map(|(definition, rows)| rows.iter().map(move |row| format!("{definition} {:?}", semio_s_artifact_cad_cad_model::snapshot::CadReference { id: String::new(), ..row.clone() }))).collect();
    let drawings = snapshot.drawings.iter().map(|child| format!("{:?}", *children.typed_read::<SemioDrawingSnapshot>("drawings", &child.child_id).expect("the drawing is readable"))).collect();
    vec![("objects", objects), ("layers", layers), ("nodes", nodes), ("constructionPlanes", planes), ("annotations", annotations), ("references", references), ("drawings", drawings)]
}

/// 🔢️ The parts a modelspace file lists, counted by `serde_json`.
fn counts(file: &str) -> Vec<(String, usize)> {
    let file: Value = serde_json::from_str(file).unwrap();
    let mut counts: Vec<(String, usize)> = LISTS.iter().map(|key| (key.to_string(), file[*key].as_array().unwrap().len())).collect();
    counts.push(("objects".into(), file["models"].as_array().unwrap().iter().map(|model| model["semioModel"]["elements"].as_array().unwrap().len()).sum()));
    counts.push(("references".into(), file["references"].as_object().unwrap().values().map(|rows| rows.as_array().unwrap().len()).sum()));
    counts.sort();
    counts
}

/// 🔣️ `value` with every number read as a float, so that `1` and `1.0` compare equal.
fn floats(value: &Value) -> Value {
    match value {
        Value::Number(number) => serde_json::json!(number.as_f64()),
        Value::Array(rows) => Value::Array(rows.iter().map(floats).collect()),
        Value::Object(rows) => Value::Object(rows.iter().map(|(key, value)| (key.clone(), floats(value))).collect()),
        other => other.clone(),
    }
}

/// 🧺️ `rows` in one order, so that two lists compare as the same things.
fn sorted<'a>(rows: impl IntoIterator<Item = &'a String>) -> Vec<&'a String> {
    let mut rows: Vec<&String> = rows.into_iter().collect();
    rows.sort();
    rows
}

fn sizes(portrait: &[(&'static str, Vec<String>)]) -> Vec<(String, usize)> {
    let mut sizes: Vec<(String, usize)> = portrait.iter().map(|(key, rows)| (key.to_string(), rows.len())).collect();
    sizes.sort();
    sizes
}

#[semio_framework_async_macros::async_test]
async fn a_document_with_every_part_comes_back_from_its_export_field_by_field() {
    let mut source = new_app().await;
    let started = portrait(&source).await;
    import(&mut source, COPY.to_string()).await;
    let held = portrait(&source).await;
    for ((key, rows), (_, before)) in held.iter().zip(&started) {
        assert_eq!(rows.len() - before.len(), counts(COPY).iter().find(|(listed, _)| listed.as_str() == *key).unwrap().1, "{key}: every listed part is in the document");
    }
    let file = exported(&source);
    println!("EXPORT {file}");
    assert_eq!(counts(&file), sizes(&held), "every part of the document is in the file");
    let read: Value = serde_json::from_str(&file).unwrap();
    let written = copy_file();
    let nameless = |value: &Value, key: &str| value[key].as_array().unwrap().iter().map(|row| { let mut row = floats(row); row.as_object_mut().unwrap().remove("id"); row }).collect::<Vec<_>>();
    for key in ["layers", "nodes"] {
        let rows = nameless(&read, key);
        assert!(nameless(&written, key).iter().all(|row| rows.contains(row)), "{key}: {rows:?}");
    }
    assert_eq!(floats(&read["drawings"][0]["snapshot"]), floats(&written["drawings"][0]["snapshot"]), "the drawing is written whole");
    let mut target = new_app().await;
    let standing = portrait(&target).await;
    import(&mut target, file).await;
    for (((key, carried), (_, source)), (_, standing)) in portrait(&target).await.iter().zip(&held).zip(&standing) {
        if *key == "layers" {
            assert_eq!(carried, source, "layers of the same name and settings are joined");
        } else {
            assert_eq!(sorted(carried), sorted(standing.iter().chain(source)), "{key}: everything arrives beside what was there");
        }
    }
    close(&mut target);
    close(&mut source);
}

#[semio_framework_async_macros::async_test]
async fn a_copy_inserts_beside_what_is_there_twice_and_undoes_and_redoes_as_one_step() {
    let mut app = new_app().await;
    let before = portrait(&app).await;
    import(&mut app, COPY.to_string()).await;
    let once = portrait(&app).await;
    import(&mut app, COPY.to_string()).await;
    let twice = portrait(&app).await;
    let added = |part: usize| counts(COPY).iter().find(|(key, _)| key == before[part].0).unwrap().1;
    for part in 0..before.len() {
        let key = before[part].0;
        assert_eq!(once[part].1.len(), before[part].1.len() + added(part), "{key}: the first import adds every part");
        let again = if key == "layers" { 0 } else { added(part) };
        assert_eq!(twice[part].1.len(), once[part].1.len() + again, "{key}: the second import adds them again and joins the layers of the same name");
        assert!(before[part].1.iter().all(|row| once[part].1.contains(row)), "{key}: nothing that was there changed");
        assert!(once[part].1.iter().all(|row| twice[part].1.contains(row)), "{key}: nothing that was there changed");
    }
    let snapshot = app.snapshot().expect("snapshot");
    let references = snapshot.references_by_model_definition_id.iter().flat_map(|(definition, rows)| rows.iter().map(move |row| format!("{definition} {}", row.id)));
    let mut ids: Vec<String> = snapshot.layers.iter().map(|row| row.id.clone()).chain(snapshot.nodes.iter().map(|row| row.id.clone())).chain(snapshot.annotations.iter().map(|row| row.id.clone())).chain(snapshot.construction_planes.iter().map(|row| row.id.clone())).chain(snapshot.drawings.iter().map(|child| child.child_id.clone())).chain(snapshot.breps.iter().map(|child| child.child_id.clone())).chain(references).collect();
    let total = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), total, "every identity is its own");
    for (verb, expected) in [("undo", &once), ("undo", &before), ("redo", &once), ("redo", &twice)] {
        history(&mut app, verb).await;
        for (held, expected) in portrait(&app).await.iter().zip(expected.iter()) {
            assert_eq!(held, expected, "{verb}");
        }
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn what_cannot_be_taken_over_ends_in_one_notice_with_counts() {
    let mut app = new_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let standing = snapshot.layers.first().expect("the new document has layers").clone();
    let mut file = copy_file();
    file["layers"][0]["name"] = Value::String(standing.name.clone());
    file["annotations"][0]["anchors"][1]["objectId"] = Value::String("object-elsewhere".into());
    file["annotations"][1]["layer"] = Value::String("layer-elsewhere".into());
    let history = semio_plugin::HistoryView::empty();
    for (locale, words) in [(Locale::En, ["1 layer(s)", "1 annotation point(s)", "1 reference(s)"]), (Locale::De, ["1 Ebene(n)", "1 Anmerkungspunkt(e)", "1 Verweis(e)"])] {
        let doc = ArtifactView::with_children(&snapshot, &history, app.test_child_content_view());
        let payload = semio_framework_value::DslValue::String(file.to_string());
        let (emit, _) = import_cad_file::import_value_emit(CadImportFormat::Scene, &payload, CadPaneId::Shape, &doc, "[]", Some((locale, Terminology::Native))).expect("the file imports");
        let [semio_framework::kernel::Effect::Notify { message }] = emit.effects.as_slice() else { panic!("one notice: {:?}", emit.effects.len()) };
        for word in words {
            assert!(message.contains(word), "{message}");
        }
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_file_of_another_version_is_refused_by_name_and_changes_nothing() {
    let mut app = new_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let history = semio_plugin::HistoryView::empty();
    for revision in [serde_json::json!(1), serde_json::json!(3), serde_json::json!("next")] {
        let mut file = copy_file();
        file["revision"] = revision.clone();
        let doc = ArtifactView::with_children(&snapshot, &history, app.test_child_content_view());
        let fault = import_cad_file::import_value_emit(CadImportFormat::Scene, &semio_framework_value::DslValue::String(file.to_string()), CadPaneId::Shape, &doc, "[]", None).err().expect("another version is refused");
        assert_eq!(fault.code.0, "cad.import.unknown-version", "{revision}");
    }
    close(&mut app);
}
