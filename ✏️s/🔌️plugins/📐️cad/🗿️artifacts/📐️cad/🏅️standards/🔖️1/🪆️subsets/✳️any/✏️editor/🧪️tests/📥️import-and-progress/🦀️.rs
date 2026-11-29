//! 📥️ CAD import admission, bilingual import faults and per-window operation progress, driven by one language-agnostic fixture.

use super::*;
use semio_plugin::{ArtifactEditor, ArtifactOperationProgress, ArtifactView, ConfigView, HistoryView, ViewModel};
use semio_s_artifact_cad_cad_io::import_admission::{admit_cad_import, cad_import_slices, decode_cad_import_scene, CadImportFormat, CadImportRefusal, CAD_IMPORT_MAXIMUM_BYTES, CAD_IMPORT_SLICE_BYTES};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📥️import-admission/🔣️.json")).unwrap()
}

fn find<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node["key"] == key {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find(child, key))
}

fn has_text(value: &Value, text: &str) -> bool {
    match value {
        Value::String(value) => value == text,
        Value::Array(values) => values.iter().any(|value| has_text(value, text)),
        Value::Object(values) => values.values().any(|value| has_text(value, text)),
        _ => false,
    }
}

#[test]
fn import_admission_follows_the_fixture() {
    let fixture = fixture();
    assert_eq!(fixture["maximumBytes"].as_u64().unwrap() as usize, CAD_IMPORT_MAXIMUM_BYTES);
    assert_eq!(fixture["sliceBytes"].as_u64().unwrap() as usize, CAD_IMPORT_SLICE_BYTES);
    for case in fixture["admission"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let outcome = case["outcome"].as_str().unwrap();
        match admit_cad_import(name, case["bytes"].as_u64().unwrap() as usize) {
            Ok(format) => assert_eq!(format.id(), outcome, "{name}"),
            Err(refusal) => assert_eq!(refusal.code(), outcome, "{name}"),
        }
    }
    for case in fixture["slices"].as_array().unwrap() {
        assert_eq!(cad_import_slices(case["bytes"].as_u64().unwrap() as usize), case["slices"].as_u64().unwrap() as usize);
    }
    assert_eq!(CadImportFormat::ALL.map(CadImportFormat::id), ["step", "obj", "stl", "glb", "scene", "dwg"]);
}

#[test]
fn open_file_accepts_exactly_the_declared_stdio_kinds_one_fixture_case_per_kind() {
    let fixture = fixture();
    let mut offered: Vec<&str> = CadImportFormat::ALL.iter().map(|format| format.stdio_kind()).collect();
    offered.sort_unstable();
    assert_eq!(offered, semio_s_artifact_cad_cad_model::snapshot::CAD_IMPORT_STDIO_KINDS, "Open File offers what the artifact declares");
    let kinds = fixture["kinds"].as_object().unwrap();
    assert_eq!(kinds.keys().map(String::as_str).collect::<Vec<_>>(), semio_s_artifact_cad_cad_model::snapshot::CAD_IMPORT_STDIO_KINDS, "the fixture has a case set per declared kind");
    for (kind, names) in kinds {
        assert!(!names.as_array().unwrap().is_empty(), "{kind} has at least one name");
        for name in names.as_array().unwrap() {
            let format = admit_cad_import(name.as_str().unwrap(), 1).unwrap_or_else(|refusal| panic!("{name} is admitted: {refusal:?}"));
            assert_eq!(format.stdio_kind(), kind, "{name}");
        }
    }
}

#[test]
fn dwg_import_is_typed_for_unreadable_drawings_and_reads_a_real_exported_drawing() {
    use semio_s_artifact_cad_cad_io::import_admission::decode_cad_import_dwg;
    use semio_s_artifact_cad_cad_io::{export_solids_as, CAD_SOLID_EXPORT_DIALECT_DWG};
    for case in fixture()["dwgPayloads"].as_array().unwrap() {
        let result = decode_cad_import_dwg(&semio_framework_value::DslValue::String(case["text"].as_str().unwrap().into()));
        assert_eq!(result.is_ok(), case["readable"].as_bool().unwrap());
        if let Err(refusal) = result {
            assert_eq!(refusal, CadImportRefusal::Unreadable(CadImportFormat::Dwg));
        }
    }
    use semio_framework_3d_brep_engine::BrepKernel as _;
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_DWG, "box").expect("dwg export");
    let semio_framework_value::DslValue::String(encoded) = export.data else { panic!("base64 text") };
    let command = import_cad_file::ImportCadFile { name: "box.dwg".into(), payload: format!("data:application/acad;base64,{encoded}") };
    let snapshot = forest_play_scene();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, Default::default());
    let emit = import_cad_file::handle(&command, &doc, &cfg, &mut ctx).expect("a real drawing imports as a document");
    assert!(matches!(emit.effects.first(), Some(semio_framework::kernel::Effect::LoadDocument { .. })));
    let broken = import_cad_file::ImportCadFile { name: "broken.dwg".into(), payload: "AAAA".into() };
    let fault = import_cad_file::handle(&broken, &doc, &cfg, &mut ctx).err().expect("an unreadable drawing is refused");
    assert_eq!(fault.code.0, "cad.import.unreadable");
    assert_eq!(fault.param("format"), Some("dwg"));
}

#[test]
fn scene_decoding_never_falls_back_to_a_raw_string_and_agrees_with_serde_json() {
    for case in fixture()["scenePayloads"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let ours = decode_cad_import_scene(text);
        assert_eq!(ours.is_ok(), serde_json::from_str::<Value>(text).is_ok(), "{text:?}");
        assert_eq!(ours.is_ok(), case["json"].as_bool().unwrap(), "{text:?}");
        if let Err(refusal) = ours {
            assert_eq!(refusal, CadImportRefusal::Unreadable(CadImportFormat::Scene));
        }
    }
}

#[test]
fn import_notices_match_the_fixture_and_fill_in_both_languages_from_the_fault() {
    let notices = <CadPlayApp as ArtifactEditor>::fault_notices();
    let table = semio_framework::fault_notice_definitions(notices);
    assert!(semio_framework::validate_fault_notices(&table).is_empty());
    let expected = fixture()["notices"].as_array().unwrap().clone();
    assert_eq!(notices.len(), expected.len());
    for (case, (code, label)) in expected.iter().zip(notices) {
        assert_eq!(case["code"].as_str().unwrap(), *code);
        assert_eq!(label.resolve(Terminology::Native, Locale::En), case["en"].as_str().unwrap());
        assert_eq!(label.resolve(Terminology::Native, Locale::De), case["de"].as_str().unwrap());
    }
    let faults = [
        CadImportRefusal::Oversize { bytes: CAD_IMPORT_MAXIMUM_BYTES + 1 }.fault("big.step"),
        CadImportRefusal::UnknownFormat.fault("notes.txt"),
        CadImportRefusal::Unreadable(CadImportFormat::Obj).fault("broken.obj"),
    ];
    for fault in faults {
        for locale in [Locale::En, Locale::De] {
            let shown = semio_framework::fault_notice_text(&table, &fault.code.0, fault.params.as_deref(), Terminology::Native, locale).unwrap_or_else(|| panic!("{} fills in {locale:?}", fault.code.0));
            assert!(shown.contains(fault.param("name").unwrap()), "{shown}");
        }
    }
    let german = semio_framework::fault_notice_text(&table, "cad.import.unknown-format", CadImportRefusal::UnknownFormat.fault("notes.txt").params.as_deref(), Terminology::Native, Locale::De).unwrap();
    assert!(german.contains("keine unterstützte CAD-Datei"), "{german}");
}

#[test]
fn import_cad_file_refuses_instead_of_guessing() {
    let cases = [
        ("notes.txt", "hello".to_string(), "cad.import.unknown-format"),
        ("scene.json", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_string(), "cad.import.unreadable"),
        ("part.step", "this is not STEP".to_string(), "cad.import.unreadable"),
        ("mesh.obj", "x".repeat(CAD_IMPORT_MAXIMUM_BYTES + 1), "cad.import.oversize"),
    ];
    for (name, payload, code) in cases {
        let command = import_cad_file::ImportCadFile { name: name.into(), payload };
        let snapshot = forest_play_scene();
        let history = HistoryView::empty();
        let doc = ArtifactView::new(&snapshot, &history);
        let config = CadConfig::default();
        let cfg = ConfigView { snapshot: &config, window: None };
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, Default::default());
        let fault = import_cad_file::handle(&command, &doc, &cfg, &mut ctx).err().unwrap_or_else(|| panic!("{name} is refused"));
        assert_eq!(fault.code.0, code, "{name}");
        assert_eq!(fault.param("name"), Some(name));
    }
}

fn scene(body: &str, locale: Locale, window: Option<&str>, operations: &[ArtifactOperationProgress]) -> Value {
    let snapshot = forest_play_scene();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history).with_operations(operations);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut view = ViewModel::new(locale, Terminology::Native);
    view.window_id = window.map(str::to_string);
    let tree = CadPlayApp::render(body, &doc, &cfg, &view).unwrap();
    serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap()).unwrap()
}

#[test]
fn world_windows_show_localized_progress_and_cancel_only_for_their_own_operations() {
    let fixture = fixture();
    let progress = &fixture["progress"];
    assert_eq!(progress["controller"], semio_s_artifact_cad_cad_kit::CAD_PLAY_CONTROLLER_ID);
    assert_eq!(progress["cancelAction"], "cancelTypedOperation");
    let operation = |window: Option<&str>, cancelling: bool| ArtifactOperationProgress {
        tool_id: "importCadFile".into(),
        actor: "local".into(),
        app_instance_id: 1,
        window_id: window.map(str::to_string),
        operation_id: 0x12,
        generation: 0x34,
        label: LocalizedLabel::native("Importing", "Importieren"),
        completed_units: 7,
        cancelling,
    };
    let key = "framework.operation.0000000000000012";
    for (locale, cancelling, caption, label) in [(Locale::En, false, "Working · Completed units: 7", "Importing"), (Locale::De, true, "Wird abgebrochen · Abgeschlossene Schritte: 7", "Importieren")] {
        for body in progress["bodies"].as_array().unwrap() {
            let body = body.as_str().unwrap();
            let own = scene(body, locale, Some("window-a"), &[operation(Some("window-a"), cancelling)]);
            assert_eq!(own["key"], format!("{body}.with-progress"));
            assert!(find(&own, body).is_some(), "{body} keeps its own surface");
            assert!(has_text(&find(&own, &key).unwrap()["accessibility"], label));
            assert_eq!(find(&own, &format!("{key}.status")).unwrap()["accessibility"]["live"], "polite");
            assert!(has_text(&find(&own, &format!("{key}.status")).unwrap()["component"], caption));
            let foreign = scene(body, locale, Some("window-b"), &[operation(Some("window-a"), cancelling)]);
            assert!(find(&foreign, &key).is_none(), "{body} of another window shows nothing");
        }
    }
    let unowned = scene("cad.play.shape", Locale::En, Some("window-b"), &[operation(None, false)]);
    assert!(find(&unowned, key).is_some(), "an operation no window started appears in the Shape window");
    let building = scene("cad.play.building", Locale::En, Some("window-b"), &[operation(None, false)]);
    assert!(find(&building, key).is_none());
    for body in progress["excludedBodies"].as_array().unwrap() {
        let panel = scene(body.as_str().unwrap(), Locale::En, Some("window-a"), &[operation(Some("window-a"), false)]);
        assert!(find(&panel, key).is_none(), "{body} is a panel, not a window");
    }
}

#[test]
fn the_operation_progress_scope_names_exactly_the_world_windows() {
    use semio_framework::kernel::UiDirtyScope;
    let UiDirtyScope::Partial { window_bodies, panel_bodies, .. } = <CadPlayApp as ArtifactEditor>::operation_progress_scope() else { panic!("a partial scope") };
    assert_eq!(window_bodies, fixture()["progress"]["bodies"].as_array().unwrap().iter().map(|body| body.as_str().unwrap().to_string()).collect::<Vec<_>>());
    assert!(panel_bodies.is_empty());
}
