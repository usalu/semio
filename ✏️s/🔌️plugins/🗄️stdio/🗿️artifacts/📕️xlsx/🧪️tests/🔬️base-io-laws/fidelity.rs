//! 🎨 Imported worksheet formatting survives a real editor edit and natural-file export.

use semio_plugin::{ArtifactEditor, ArtifactView, BuiltNode, Component, Effect, HistoryView, TreeWindows, Trigger, UiValue};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{modes::edit::windows::main, XlsxEditor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, XlsxMutation};
use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor;
use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor;

fn cell_commit(node: &BuiltNode) -> Option<&semio_plugin::plugin_app_close_prelude::UiMap> {
    let binding = node.bindings.iter().find(|binding| binding.trigger == Trigger::Commit && binding.action.name.as_str() == "set-cell");
    if let (Component::Input(_), Some(UiValue::Map(arguments))) = (&node.component, binding.and_then(|binding| binding.args.as_ref())) { return Some(arguments); }
    node.children.iter().find_map(cell_commit)
}

fn run<E: ArtifactEditor<Snapshot = XlsxSnapshot, Mutation = XlsxMutation>>(case: &serde_json::Value, law: &serde_json::Value) {
    use semio_plugin::app::{Media, MediaPayload};
    use semio_plugin::{MediaClass, MediaForm, MediaType};
    let codec = E::natural_file_codec().unwrap();
    let media = Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Intrinsic { schema: codec.format_kind.into(), value: semio_framework_value::DslValue::Bytes(super::canonical_save_laws::canonical_fixture_zip(case)) } };
    let current = E::reference_birth().unwrap()().unwrap();
    let imported = E::import_media(semio_plugin::NATURAL_FILE_PORT, &media, &ArtifactView::new(&current, &HistoryView::empty())).unwrap();
    let [Effect::LoadDocument { pack, .. }] = imported.effects.as_slice() else { panic!("expected document load"); };
    let mut snapshot = <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).unwrap();
    let grid = main::render(&snapshot, semio_ui_locale::Locale::En, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(23)).unwrap();
    let mut arguments = semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |grid| {
        cell_commit(grid).unwrap().iter().map(|(key, value)| {
            let value = match value { UiValue::Text(text) => serde_json::json!(text.as_str()), UiValue::Number(number) => serde_json::json!(*number as u32), _ => panic!("unexpected argument") };
            (key.as_str().to_string(), value)
        }).collect::<serde_json::Map<_, _>>()
    });
    arguments.insert("value".into(), law["edit"].clone());
    let args = semio_framework_pack_json::from_json_str(&serde_json::Value::Object(arguments).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let command = E::command_from_action("set-cell", &mut Some(args), &mut None).unwrap();
    let emit = semio_plugin::artifact_app_laws::reduce_editor_command::<E>(&command, &snapshot).unwrap();
    assert!(!emit.artifact_mutations.is_empty());
    for mutation in &emit.artifact_mutations { apply_xlsx_mutation(&mut snapshot, mutation); }
    let bytes = E::encode_natural_file(&snapshot).unwrap();
    super::canonical_save_laws::assert_independent_canonical_package(&bytes, case, true);
    let reopened = E::decode_natural_file(&bytes).unwrap();
    assert_eq!(reopened.project_workbook().unwrap().sheets[0].cells[0].value, semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue::Number(99.25));
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::number_format::project_cell_number_format;
    for (row, column, expected) in [(1, 0, "explicitStyle"), (1, 3, "rowStyle"), (2, 0, "columnStyle")] {
        let format = project_cell_number_format(&reopened, "Data", row, column).unwrap().unwrap();
        assert_eq!(format.style_index as u64, law[expected].as_u64().unwrap());
        if expected == "columnStyle" { assert_eq!(format.format_code.as_deref(), law["columnFormat"].as_str()); }
    }
}

#[test]
fn all_editor_profiles_preserve_worksheet_fidelity_after_edit_and_reopen() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let law: serde_json::Value = serde_json::from_str(include_str!("fidelity.json")).unwrap();
    assert_eq!(law["schema"], "semio.xlsx.fidelity/v1");
    let fixture = super::canonical_save_laws::canonical_save_fixture();
    for original in fixture["cases"].as_array().unwrap() {
        let mut case = original.clone();
        let sheet = case["sheetPath"].as_str().unwrap().to_owned();
        let before = law["columnBefore"].as_str().unwrap();
        let after = law["columnAfter"].as_str().unwrap();
        let sheet_changes = |text: &str| {
            let prefix = if text.contains("<s:sheetData") { "s:" } else { "" };
            let close = format!("</{prefix}sheetData>");
            text.replace(before, after).replace(law["cellBefore"].as_str().unwrap(), law["cellAfter"].as_str().unwrap())
                .replace(&close, &format!("<{prefix}row r=\"2\"><{prefix}c r=\"A2\"><{prefix}v>4.5</{prefix}v></{prefix}c></{prefix}row>{close}"))
        };
        for part in case["parts"].as_array_mut().unwrap() {
            if part["path"] == sheet { part["text"] = sheet_changes(part["text"].as_str().unwrap()).into(); }
            if part["path"].as_str().unwrap().ends_with("styles.xml") {
                let text = part["text"].as_str().unwrap();
                let prefix = if text.contains("<s:cellXfs") { "s:" } else { "" };
                let text = text.replace(&format!("<{prefix}cellXfs count=\"2\">"), &format!("<{prefix}cellXfs count=\"3\">"));
                let close = format!("</{prefix}cellXfs>");
                part["text"] = text.replace(&close, &format!("<{prefix}xf numFmtId=\"2\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>{close}")).into();
            }
        }
        case["expectedSheetXml"] = sheet_changes(case["expectedSheetXml"].as_str().unwrap()).into();
        run::<XlsxEditor>(&case, &law);
        if case["id"].as_str().unwrap().starts_with("strict") { run::<XlsxStrictEditor>(&case, &law); }
        if case["id"].as_str().unwrap().starts_with("transitional") { run::<XlsxTransitionalEditor>(&case, &law); }
    }
}
