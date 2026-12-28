//! 🧪️ The Base XLSX editor reaches its real mounted Store through the registered host.

extern crate semio_os_kernel as store;

mod clipboard;
mod formula_paste;
mod publish;
mod shared;
mod sumproduct;

#[path = "worksheet-pin.rs"]
mod worksheet_pin;
#[path = "worksheet-slot.rs"]
mod worksheet_slot;
#[path = "candidate-source.rs"]
mod worksheet_slot_candidate_source;
#[path = "append-roster-law.rs"]
mod append_roster_law;
#[path = "array-command-fixture.rs"]
mod array_command_fixture;
#[path = "owned-cells-law.rs"]
mod owned_cells_law;
#[path = "workbook-roster-law.rs"]
mod worksheet_slot_workbook_roster;

use semio_plugin::ArtifactEditor;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{create_xlsx_editor, XlsxEditor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxSnapshot, XlsxWorkbook, STDIO_XLSX_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::xlsx_cell_vacancy_address, XlsxMutation};
use semio_plugin::artifact_app_laws as mounted_laws;
use semio_plugin::{App, EditorApp, PluginApp as _, VcsArtifactApp};
use semio_plugin::app::TypedOperationResultLane;
use store::os_store::snapshot_read::SnapshotRead;

struct MountedXlsx(VcsArtifactApp<EditorApp<XlsxEditor>>, mounted_laws::OriginalFixtureScope);

fn mounted_xlsx_manifest() -> App {
    App { definition: create_xlsx_editor(), examples: Vec::new() }
}

async fn mounted_xlsx() -> MountedXlsx {
    let scope = mounted_laws::OriginalFixtureScope::admit();
    let mut app = mounted_laws::new_app_with_registry::<EditorApp<XlsxEditor>>(
        mounted_xlsx_manifest,
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
        mounted_laws::fixture_mounted_policy(),
        &mut mounted_laws::fixture_identity(),
    ).await;
    app.bind_instance_id(mounted_laws::meta("local").instance_id).await;
    MountedXlsx(app, scope)
}

impl Drop for MountedXlsx {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            mounted_laws::close_registered_fixture_app(&mut self.0, mounted_laws::fixture_mounted_policy(), self.1.cx()).expect("mounted owner close");
        }
    }
}

async fn mounted_dispatch(app: &mut MountedXlsx, command: &str, args: serde_json::Value) {
    let meta = mounted_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress {
        owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: semio_plugin::ArtifactApp::instance_id(&app.0.app).await.to_string() },
        command_id: command.to_owned(),
    };
    mounted_laws::dispatch_fixture_command(
        &mut app.0, &address, Some(semio_framework_value::DslValue::from(&args)), None,
        &meta, &mut mounted_laws::fixture_identity(), app.1.cx(),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
    ).await.expect("real mounted command admission");
}

async fn mounted_history_action(app: &mut MountedXlsx, action: &str) {
    let policy = mounted_laws::fixture_mounted_policy();
    let admitted = mounted_laws::dispatch_fixture_action(
        &mut app.0, action, None, &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close,
    ).await.expect("admit reserved history action");
    mounted_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())
        .await.expect("commit reserved history action");
    let receipt = mounted_settle(app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
}

async fn mounted_settle(app: &mut MountedXlsx) -> mounted_laws::TypedOperationFixtureReceipt {
    let result = mounted_laws::settle_registered_typed_operation(
        &mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(),
        &mut mounted_laws::fixture_identity(), app.1.cx(),
    ).await;
    result.unwrap_or_else(|error| {
        let progress = app.0.tools.operation_progress_snapshot();
        let cx = app.1.cx();
        panic!("mounted operation failed to settle in stage {} with {:?} lifetime authority and {progress:?}: {error:?}", cx.stage(), cx.original_total_retained_grant())
    })
}

async fn mounted_edits(app: &mut MountedXlsx) -> usize {
    app.0.history_snapshot().await.expect("history").upserts.iter().filter(|e| e.kind == "mutation" && e.applied).count()
}

async fn mounted_load_workbook(app: &mut MountedXlsx, case: &serde_json::Value) {
    mounted_load_workbook_with_empty_row(app, case, None).await;
}

async fn mounted_load_workbook_with_empty_row(app: &mut MountedXlsx, case: &serde_json::Value, empty_row: Option<(&str, u32)>) {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
    mounted_load_workbook_with(app, case, |snapshot| {
        if let Some((sheet, row)) = empty_row {
            let address = xlsx_worksheet_address(snapshot, sheet).unwrap();
            let root = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
            let XmlNode::Element { children, .. } = root else { panic!("worksheet root missing"); };
            let XmlNode::Element { children: rows, .. } = &mut children[address.node_path[0]] else { panic!("sheetData missing"); };
            rows.push(XmlNode::Element { name: "row".into(), attrs: vec![XmlAttr { name: "r".into(), value: row.to_string() }], children: Vec::new() });
        }
    }).await;
}

async fn mounted_load_workbook_with(app: &mut MountedXlsx, case: &serde_json::Value, configure: impl FnOnce(&mut XlsxSnapshot)) {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let count = case["sheetCount"].as_u64().unwrap() as usize;
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: (0..count).map(|i| XlsxSheet { name: format!("Sheet {i}"), cells: Vec::new() }).collect(),
        ..Default::default()
    });
    configure(&mut snapshot);
    let pack = snapshot.encode_pack();
    let envelope = store::os_store::document_materialize::create_document_envelope::<XlsxSnapshot, XlsxMutation>(
        STDIO_XLSX_DOCUMENT_SCHEMA, "xlsx", snapshot, None,
        &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    ).into_owners();
    let spr = store::os_store::text_format::print_document_spr(&envelope).await.expect("workbook SPR");
    let files = store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() };
    mounted_load_archive(app, &files).await;
}

async fn mounted_load_archive(app: &mut MountedXlsx, files: &store::os_store::serialization::ArtifactPackFiles) {
    let (grant, _) = app.1.cx().original_turn_ceiling();
    let mut identity = mounted_laws::fixture_identity();
    if files.pack.capacity().max(files.spr.capacity()) > grant.maximum_release_bytes {
        mounted_laws::load_paged_document(&mut app.0, files, &mut identity, app.1.cx()).await
    } else {
        mounted_laws::load_document(&mut app.0, files, &mut identity, app.1.cx()).await
    }.expect("workbook crosses Store archive door");
}

/// 🧪️ Edits, undoes, and redoes a scalar through the mounted workbook's history.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_fixture_scalar_smoke() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    for value in case["scalar"]["values"].as_array().unwrap() {
        for existing in case["scalar"]["initiallyEmptyRow"].as_array().unwrap() {
            mounted_xlsx_scalar_history(&case, value, existing.as_bool().unwrap()).await;
        }
    }
}


/// 🔗 Publishes an authored relationship using the registered workbook Store catalog.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_relationship_publication_reopens() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_relationship::SetRelationship;
    use std::io::{Cursor, Read};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let case = &fixture["relationship"];
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, case, |_| {}).await;
    let initial = app.0.snapshot().unwrap();
    let sheet = initial.project_workbook().unwrap().sheets[0].name.clone();
    let vacancy = xlsx_cell_vacancy_address(&initial, &sheet, 1, 0).unwrap();
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": 1, "column": 0, "revision": vacancy.worksheet.revision,
        "value": case["scalarValue"].as_str().unwrap(), "locale": "en"
    })).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    let before = app.0.snapshot().unwrap();
    assert_ne!(before, initial);
    assert_eq!(mounted_edits(&mut app).await, 1);
    let owner = before.worksheet_part_paths().into_iter().next().unwrap();
    assert!(before.opc.relationships.relationships(&owner).is_none());
    let id = case["id"].as_str().unwrap();
    let rel_type = case["type"].as_str().unwrap();
    let target = case["target"].as_str().unwrap();
    let mutation = XlsxMutation::SetRelationship(SetRelationship {
        owner: owner.clone(), id: id.into(), rel_type: rel_type.into(), target: target.into(), external: true, index: Some(0),
    });
    publish::publish_mutation(&mut app.0.stores.store, &mut app.1, mutation);

    let after = app.0.snapshot().unwrap();
    let rows = after.opc.relationships.relationships(&owner).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].id.as_str(), rows[0].rel_type.as_str(), rows[0].target.as_str()), (id, rel_type, target));
    assert_eq!(mounted_edits(&mut app).await, 2);
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let (parent, name) = owner.rsplit_once('/').unwrap();
    let mut relationships = String::new();
    archive.by_name(&format!("{parent}/_rels/{name}.rels")).unwrap().read_to_string(&mut relationships).unwrap();
    assert!(relationships.contains(target) && relationships.contains("TargetMode=\"External\""));
    assert_eq!(XlsxEditor::decode_natural_file(&bytes).unwrap().opc.relationships, after.opc.relationships);

    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    let saved = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted_xlsx().await;
    mounted_laws::load_document(&mut reopened.0, &saved, &mut mounted_laws::fixture_identity(), reopened.1.cx()).await.unwrap();
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    mounted_history_action(&mut reopened, "undo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
    mounted_history_action(&mut reopened, "undo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), initial);
}

/// 🧮 Drives registered calculation-property insertion, replacement and removal through history.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_calculation_properties_reopen() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::calculation_properties::SetCalculationProperties;
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    for case in fixture["calculation"].as_array().unwrap() {
        let prefix = case["prefix"].as_str();
        let calc_name = prefix.map_or_else(|| "calcPr".to_owned(), |prefix| format!("{prefix}:calcPr"));
        let calc_node = |mode: &str| XmlNode::Element {
            name: calc_name.clone(),
            attrs: vec![XmlAttr { name: "calcMode".into(), value: mode.into() }],
            children: Vec::new(),
        };
        let old_mode = case["previousMode"].as_str();
        let authored_mode = case["authoredMode"].as_str();
        let id = case["id"].as_str().unwrap();
        let mut app = mounted_xlsx().await;
        mounted_load_workbook_with(&mut app, case, |snapshot| {
            let path = snapshot.workbook_part_path().unwrap();
            let root = snapshot.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
            let XmlNode::Element { attrs, children, .. } = root else { panic!("workbook element") };
            if let Some(prefix) = prefix {
                let namespace = attrs.iter().find(|attr| attr.name == "xmlns").unwrap().value.clone();
                attrs.push(XmlAttr { name: format!("xmlns:{prefix}"), value: namespace });
            }
            children.retain(|node| !matches!(node, XmlNode::Element { name, .. } if name == "calcPr" || name == "extLst"));
            if let Some(mode) = old_mode { children.push(calc_node(mode)); }
            children.push(XmlNode::Element { name: "extLst".into(), attrs: Vec::new(), children: Vec::new() });
        }).await;

        let before = app.0.snapshot().unwrap();
        let part = before.workbook_part_path().unwrap();
        assert_eq!(mounted_calculation_mode(&before, &part, &calc_name), old_mode, "{id}");
        let mutation = XlsxMutation::SetCalculationProperties(SetCalculationProperties {
            part_path: part.clone(), node: authored_mode.map(calc_node), index: None,
        });
        assert!(mutation.uses_retained_package_preparation(), "{id} retained calculation preparation");
        publish::publish_mutation(&mut app.0.stores.store, &mut app.1, mutation);
        let after = app.0.snapshot().unwrap();
        assert_eq!(mounted_calculation_mode(&after, &part, &calc_name), authored_mode, "{id}");
        assert_eq!(mounted_edits(&mut app).await, 1, "{id}");

        let (before_bytes, before_members) = mounted_natural_members(&before);
        let (after_bytes, after_members) = mounted_natural_members(&after);
        if old_mode == authored_mode {
            assert_eq!(after, before, "{id} snapshot");
            assert_eq!(before_members, after_members, "{id} saved workbook members");
        } else {
            assert_ne!(before_bytes, after_bytes, "{id}");
        }
        assert_eq!(before_members.keys().collect::<Vec<_>>(), after_members.keys().collect::<Vec<_>>(), "{id}");
        for (name, value) in before_members.iter().filter(|(name, _)| name.as_str() != part.as_str()) {
            assert_eq!(Some(value), after_members.get(name), "{id} changed {name}");
        }
        let natural = XlsxEditor::decode_natural_file(&after_bytes).unwrap();
        assert_eq!(mounted_calculation_mode(&natural, &part, &calc_name), authored_mode, "{id}");

        mounted_history_action(&mut app, "undo").await;
        assert_eq!(app.0.snapshot().unwrap(), before, "{id} undo");
        mounted_history_action(&mut app, "redo").await;
        assert_eq!(app.0.snapshot().unwrap(), after, "{id} redo");
        let archive = app.0.stores.store.snapshot_pack().await.unwrap();
        let mut reopened = mounted_xlsx().await;
        mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx()).await.unwrap();
        assert_eq!(reopened.0.snapshot().unwrap(), after, "{id} reopen");
        mounted_history_action(&mut reopened, "undo").await;
        assert_eq!(reopened.0.snapshot().unwrap(), before, "{id} reopened undo");
    }
}

fn mounted_calculation_mode<'a>(snapshot: &'a XlsxSnapshot, part: &str, calc_name: &str) -> Option<&'a str> {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

    let root = snapshot.xml_part(part).unwrap().document.root.as_ref().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
    let extensions = children.iter().position(|node| matches!(node, XmlNode::Element { name, .. } if name == "extLst")).unwrap();
    let mut selected = children.iter().enumerate().filter_map(|(index, node)| match node {
        XmlNode::Element { name, attrs, .. } if name == "calcPr" || name == calc_name => {
            assert_eq!(name, calc_name, "calculation properties retain their qualified name");
            Some((index, attrs))
        }
        _ => None,
    });
    let mode = selected.next().map(|(index, attrs)| {
        assert!(index < extensions, "calculation properties precede workbook extensions");
        attrs.iter().find(|attr| attr.name == "calcMode").expect("calcMode").value.as_str()
    });
    assert!(selected.next().is_none(), "workbook has at most one calcPr");
    mode
}

fn mounted_natural_members(snapshot: &XlsxSnapshot) -> (Vec<u8>, std::collections::BTreeMap<String, Vec<u8>>) {
    use std::io::{Cursor, Read};

    let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
    let entries = {
        let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        (0..archive.len()).map(|index| {
            let mut member = archive.by_index(index).unwrap();
            let name = member.name().to_owned();
            let mut data = Vec::new();
            member.read_to_end(&mut data).unwrap();
            (name, data)
        }).collect()
    };
    (bytes, entries)
}

async fn mounted_xlsx_scalar_history(case: &serde_json::Value, value: &serde_json::Value, existing_empty_row: bool) {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
    use std::io::{Cursor, Read};

    let scalar = &case["scalar"];
    let sheet = case["targetSheet"].as_str().unwrap();
    let row = u32::try_from(scalar["row"].as_u64().unwrap()).unwrap();
    let column = u32::try_from(scalar["column"].as_u64().unwrap()).unwrap();
    let expected = match value {
        serde_json::Value::Bool(flag) => Data::Bool(*flag),
        serde_json::Value::Number(number) => Data::Float(number.as_f64().unwrap()),
        _ => panic!("expected direct scalar fixture"),
    };
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with_empty_row(&mut app, case, existing_empty_row.then_some((sheet,row))).await;
    let before = app.0.snapshot().unwrap();
    let vacancy = xlsx_cell_vacancy_address(&before, sheet, row, column).unwrap();
    let target_part = vacancy.worksheet.part_path.clone();
    let baseline = XlsxEditor::encode_natural_file(&before).unwrap();
    let mut baseline_zip = zip::ZipArchive::new(Cursor::new(&baseline)).unwrap();
    let count = case["sheetCount"].as_u64().unwrap() as usize;
    let untouched = [0, count / 2].map(|index| {
        let name = format!("Sheet {index}");
        let path = xlsx_worksheet_address(&before, &name).unwrap().part_path;
        assert_ne!(path, target_part);
        let mut bytes = Vec::new();
        baseline_zip.by_name(&path).unwrap().read_to_end(&mut bytes).unwrap();
        (name, path, bytes)
    });
    let edits = mounted_edits(&mut app).await;
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column, "revision": vacancy.worksheet.revision,
        "value": value.to_string(), "locale": "en"
    })).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(mounted_edits(&mut app).await, edits + 1);
    let after = app.0.snapshot().unwrap();
    assert_ne!(before, after);
    let check_saved_cell = |snapshot: &XlsxSnapshot, present: bool| {
        let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
        let reopened = XlsxEditor::decode_natural_file(&bytes).unwrap();
        assert_eq!(xlsx_worksheet_address(&reopened, sheet).unwrap().part_path, target_part);
        let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        for (name, path, expected_bytes) in &untouched {
            assert_eq!(&xlsx_worksheet_address(&reopened, name).unwrap().part_path, path);
            let mut actual = Vec::new();
            archive.by_name(path).unwrap().read_to_end(&mut actual).unwrap();
            assert_eq!(&actual, expected_bytes, "untouched worksheet {name}");
        }
        let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(bytes)).unwrap();
        assert_eq!(reader.sheet_names().len() as u64, case["sheetCount"].as_u64().unwrap());
        let range = reader.worksheet_range(sheet).unwrap();
        let cell = range.get_value((row - 1, column));
        if present {
            assert_eq!(cell, Some(&expected));
        } else {
            assert!(matches!(cell, None | Some(Data::Empty)));
        }
    };
    check_saved_cell(&after, true);
    for phase in scalar["history"].as_array().unwrap() {
        let verb = phase["verb"].as_str().unwrap();
        let present = phase["present"].as_bool().unwrap();
        mounted_history_action(&mut app, verb).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, if present { &after } else { &before }, "snapshot after {verb}");
        assert_eq!(mounted_edits(&mut app).await, edits + usize::from(present));
        check_saved_cell(&current, present);
    }
}

fn install_mounted_row(snapshot: &mut XlsxSnapshot, sheet: &str, xml: &str) {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    let address = xlsx_worksheet_address(snapshot, sheet).unwrap();
    let root = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("worksheet root missing"); };
    let XmlNode::Element { children: rows, .. } = &mut children[address.node_path[0]] else { panic!("sheetData missing"); };
    rows.push(xml_document_from_text(xml).unwrap().root.unwrap());
}

/// 🔄 Preserves an implicit successor's original cell coordinate through delete, undo and redo.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_delete_cell_preserves_implicit_successor() {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
    use std::io::{Cursor, Read};

    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let fixture = &case["implicitSuccessor"];
    let sheet = case["targetSheet"].as_str().unwrap();
    let row = u32::try_from(fixture["row"].as_u64().unwrap()).unwrap();
    let column = u32::try_from(fixture["column"].as_u64().unwrap()).unwrap();
    let original_xml = fixture["originalRowXml"].as_str().unwrap();
    let removed_xml = fixture["removedRowXml"].as_str().unwrap();
    let replaced_xml = fixture["replacedRowXml"].as_str().unwrap();
    let successor_value = fixture["successorValue"].as_f64().unwrap();
    let replacement_value = fixture["replacementValue"].as_f64().unwrap();

    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &case, |snapshot| install_mounted_row(snapshot, sheet, original_xml)).await;
    let before = app.0.snapshot().unwrap();
    let address = xlsx_cell_address(&before, sheet, row, column).unwrap();
    let part_path = &address.part_path;
    let initial = mounted_edits(&mut app).await;
    let check_saved = |snapshot: &XlsxSnapshot, original_cell: bool, successor: f64, expected_row: &str| {
        let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
        let mut members = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut raw = String::new();
        members.by_name(part_path).unwrap().read_to_string(&mut raw).unwrap();
        assert!(raw.contains(expected_row), "{raw}");
        let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(&bytes)).unwrap();
        let cells = book.worksheet_range(sheet).unwrap();
        assert_eq!(cells.get_value((row - 1, column + 1)), Some(&Data::Float(successor)));
        let selected = cells.get_value((row - 1, column));
        if original_cell {
            assert_eq!(selected, Some(&Data::Float(fixture["removedCellValue"].as_f64().unwrap())));
        } else {
            assert!(matches!(selected, None | Some(Data::Empty)));
        }
    };
    check_saved(&before, true, successor_value, original_xml);
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column, "revision": address.revision,
        "value": "", "locale": "en"
    })).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(mounted_edits(&mut app).await, initial + 1);
    let after = app.0.snapshot().unwrap();
    check_saved(&after, false, successor_value, removed_xml);
    for (verb, removed) in [("undo", false), ("redo", true)] {
        mounted_history_action(&mut app, verb).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, if removed { &after } else { &before }, "snapshot after {verb}");
        assert_eq!(mounted_edits(&mut app).await, initial + usize::from(removed));
        check_saved(&current, !removed, successor_value, if removed { removed_xml } else { original_xml });
    }

    let successor = xlsx_cell_address(&after, sheet, row, column + 1).unwrap();
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column + 1, "revision": successor.revision,
        "value": replacement_value.to_string(), "locale": "en"
    })).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(mounted_edits(&mut app).await, initial + 2);
    let replaced = app.0.snapshot().unwrap();
    check_saved(&replaced, false, replacement_value, replaced_xml);
    for (verb, replacement) in [("undo", false), ("redo", true)] {
        mounted_history_action(&mut app, verb).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, if replacement { &replaced } else { &after }, "replacement snapshot after {verb}");
        assert_eq!(mounted_edits(&mut app).await, initial + 1 + usize::from(replacement));
        let (value, xml) = if replacement { (replacement_value, replaced_xml) } else { (successor_value, removed_xml) };
        check_saved(&current, false, value, xml);
    }
}

/// 🧪 Preserves an implicit reference when its cell is replaced directly through mounted Store history.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_replaces_implicit_cell_without_moving_it() {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
    use std::io::{Cursor, Read};

    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let fixture = &case["implicitSuccessor"];
    let sheet = case["targetSheet"].as_str().unwrap();
    let row = u32::try_from(fixture["row"].as_u64().unwrap()).unwrap();
    let column = u32::try_from(fixture["column"].as_u64().unwrap()).unwrap() + 1;
    let original_xml = fixture["originalRowXml"].as_str().unwrap();
    let amended_xml = fixture["replacedImplicitRowXml"].as_str().unwrap();
    let first = fixture["removedCellValue"].as_f64().unwrap();
    let original = fixture["successorValue"].as_f64().unwrap();
    let replacement = fixture["replacementValue"].as_f64().unwrap();

    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &case, |snapshot| install_mounted_row(snapshot, sheet, original_xml)).await;
    let before = app.0.snapshot().unwrap();
    let address = xlsx_cell_address(&before, sheet, row, column).unwrap();
    let edits = mounted_edits(&mut app).await;
    let check = |snapshot: &XlsxSnapshot, expected: f64, expected_row: &str| {
        let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
        let mut members = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut raw = String::new();
        members.by_name(&address.part_path).unwrap().read_to_string(&mut raw).unwrap();
        assert!(raw.contains(expected_row), "{raw}");
        let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(&bytes)).unwrap();
        let cells = book.worksheet_range(sheet).unwrap();
        assert_eq!(cells.get_value((row - 1, column - 1)), Some(&Data::Float(first)));
        assert_eq!(cells.get_value((row - 1, column)), Some(&Data::Float(expected)));
    };
    check(&before, original, original_xml);

    mounted_dispatch(&mut app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column, "revision": &address.revision,
        "value": replacement.to_string(), "locale": "en"
    })).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert_eq!(mounted_edits(&mut app).await, edits + 1);
    let after = app.0.snapshot().unwrap();
    let next_address = xlsx_cell_address(&after, sheet, row, column).unwrap();
    assert_eq!(next_address.node_path, address.node_path);
    {
        let (forwards, inverses, _) = app.0.stores.store.edit_mutations().expect("applied replacement");
        let XlsxMutation::SetCell(forward) = forwards.last().expect("authored replacement") else { panic!("replacement kind changed") };
        assert_eq!(forward.address, address);
        assert_eq!(forward.value, XlsxCellValue::Number(replacement));
        let XlsxMutation::SetCell(inverse) = inverses.get(inverses.len().checked_sub(1).expect("inverse row")).unwrap() else { panic!("replacement inverse kind changed") };
        assert_eq!(inverse.address, next_address);
        assert_eq!(inverse.value, XlsxCellValue::Number(original));
    }
    check(&after, replacement, amended_xml);
    for (verb, present) in [("undo", false), ("redo", true)] {
        mounted_history_action(&mut app, verb).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, if present { &after } else { &before });
        assert_eq!(mounted_edits(&mut app).await, edits + usize::from(present));
        let (value, xml) = if present { (replacement, amended_xml) } else { (original, original_xml) };
        check(&current, value, xml);
        if !present {
            let unchanged = xlsx_cell_address(&current, sheet, row, column).unwrap();
            let revision = app.0.stores.store.content_revision();
            mounted_dispatch(&mut app, "set-cell", serde_json::json!({
                "sheetName": sheet, "row": row, "column": column, "revision": &unchanged.revision,
                "value": original.to_string(), "locale": "en"
            })).await;
            let receipt = mounted_settle(&mut app).await;
            assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
            assert!(!app.0.has_pending_typed_operations());
            assert_eq!(app.0.stores.store.content_revision(), revision);
            assert_eq!(app.0.snapshot().unwrap(), current);
            assert_eq!(mounted_edits(&mut app).await, edits);
        }
    }

    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let xlsx = XlsxEditor::decode_natural_file(&bytes).unwrap();
    check(&xlsx, replacement, amended_xml);
    assert_eq!(xlsx_cell_address(&xlsx, sheet, row, column).unwrap(), next_address);

    let archive = app.0.stores.store.snapshot_pack().await.expect("save mounted history");
    drop(app);
    let mut reopened = mounted_xlsx().await;
    mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx())
        .await.expect("reopen mounted history");
    let reopened_snapshot = reopened.0.snapshot().unwrap();
    assert_eq!(reopened_snapshot, after);
    assert_eq!(mounted_edits(&mut reopened).await, edits + 1);
    check(&reopened_snapshot, replacement, amended_xml);
    for (verb, present) in [("undo", false), ("redo", true)] {
        mounted_history_action(&mut reopened, verb).await;
        let current = reopened.0.snapshot().unwrap();
        assert_eq!(&current, if present { &after } else { &before });
        assert_eq!(mounted_edits(&mut reopened).await, edits + usize::from(present));
    }
}

/// 🧷 Cancelling a retained worksheet lookup returns the same mounted Store read and leaves history intact.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_retained_lookup_returns_original_cancelled_read() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::RevisionPollTurn;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{WorksheetAddressCursor, WorksheetAddressStatus};
    use std::{future::Future, sync::{Arc, Mutex}, task::{Context, Poll, Waker}};

    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let sheet = case["targetSheet"].as_str().unwrap();
    let max_turns = case["maxTurns"].as_u64().unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook(&mut app, &case).await;
    let edits = mounted_edits(&mut app).await;
    let store = &app.0.stores.store;
    let (generation, revision) = (store.generation(), store.content_revision());
    let owner = store.snapshot_root();
    let outstanding = store.outstanding_snapshot_read_count();
    let source = store.snapshot_read_original().expect("mounted original read");
    let lease = source.lease_identity().expect("mounted read lease identity");
    assert_eq!(store.outstanding_snapshot_read_count(), outstanding + 1);
    assert!(std::ptr::eq(source.get(), owner.as_ref()));

    let mut cursor = Box::new(WorksheetAddressCursor::for_snapshot(&owner));
    let cursor_address = std::ptr::from_ref(cursor.as_ref());
    let mut budget = 1;
    for _ in 0..max_turns {
        if cursor.revision_target(&owner).unwrap().is_some() { break; }
        let (_, _, step) = cursor.advance(&owner, sheet, budget, usize::MAX).unwrap();
        match step {
            WorksheetAddressStatus::NeedBudget(required) => budget = required,
            WorksheetAddressStatus::Progress => {}
            WorksheetAddressStatus::Complete => panic!("missed the untouched revision"),
            demand => { cursor.reserve(demand).unwrap(); }
        }
    }
    assert!(cursor.revision_target(&owner).unwrap().is_some());
    let control = Mutex::new(RevisionPollTurn::default());
    let mut future = Box::pin(cursor.into_retained_revision(source, SnapshotRead::get, &control, |read| {
        read.lease_identity() == Some(lease) && read.commit_authority_matches(generation, revision)
    }));
    let mut context = Context::from_waker(Waker::noop());
    let mut allocation = 0;
    let mut release = 0;
    let mut saw_frame_work = false;
    let mut result = None;
    for _ in 0..max_turns {
        {
            let mut turn = control.lock().unwrap();
            turn.funded = true;
            turn.cancel = saw_frame_work;
            turn.copy_bytes = usize::MAX;
            turn.capacity_bytes = usize::MAX;
            turn.release_bytes = usize::MAX;
        }
        let step = future.as_mut().poll(&mut context);
        let receipt = control.lock().unwrap();
        assert!(receipt.work <= 1);
        saw_frame_work |= allocation > 0 && receipt.work == 1;
        allocation += receipt.reserved;
        release += receipt.released;
        if let Poll::Ready(value) = step { result = Some(value); break; }
    }
    drop(future);
    let (mut cursor, source, outcome) = result.expect("cancelled lookup must finish retirement");
    assert!(saw_frame_work);
    assert_eq!(outcome, Err("worksheet revision source retired"));
    assert_eq!(std::ptr::from_ref(cursor.as_ref()), cursor_address);
    assert!(allocation > 0);
    assert_eq!(release, allocation);
    assert!(cursor.advance(&owner, sheet, 1, 0).is_err());
    while let bytes @ 1.. = cursor.next_release_bytes() {
        assert_eq!(cursor.release_storage(bytes), bytes);
    }
    cursor.retire_snapshot_binding(&owner).unwrap();
    assert_eq!(source.lease_identity(), Some(lease));
    assert!(source.commit_authority_matches(generation, revision));
    assert!(std::ptr::eq(source.get(), owner.as_ref()));
    assert!(Arc::ptr_eq(&store.snapshot_root(), &owner));
    assert_eq!((store.generation(), store.content_revision()), (generation, revision));

    let bytes = XlsxEditor::encode_natural_file(&owner).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(oracle.sheet_names().len() as u64, case["sheetCount"].as_u64().unwrap());
    assert!(oracle.worksheet_range(sheet).unwrap().is_empty());
    drop(owner);
    reclaim_mounted_read(&mut app, source, max_turns);
    let store = &app.0.stores.store;
    assert_eq!(store.outstanding_snapshot_read_count(), outstanding);
    assert_eq!((store.generation(), store.content_revision()), (generation, revision));
    assert_eq!(mounted_edits(&mut app).await, edits);
    assert!(!app.0.has_pending_typed_operations());
}

/// ♻️ Returns and reclaims the original lease through the mounted Store's retirement issuer.
fn reclaim_mounted_read(app: &mut MountedXlsx, source: SnapshotRead<XlsxSnapshot>, maximum_turns: u64) {
    use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
    use semio_plugin::retained_command::__job::close_original_effect_step;
    use std::mem::size_of;
    use store::os_store::snapshot_read::{ErasedSnapshotRead, SnapshotReadReturn, artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands};

    let MountedXlsx(mounted, scope) = app;
    let store = &mut mounted.stores.store;
    let returned = store.returned_snapshot_read_count();
    let mut typed = Some(source);
    let mut erased = None;
    let copy_bytes = size_of::<Option<SnapshotRead<XlsxSnapshot>>>() + size_of::<Option<ErasedSnapshotRead>>();
    let erase_demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
    close_original_effect_step(scope.cx(), erase_demand, |effect| {
        let result = effect.performed(1).map(|admitted| {
            if !admitted { return RetainedCloneStep::Progress(Default::default()); }
            erased = typed.take().map(SnapshotRead::into_erased);
            RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })
        });
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).expect("funded erasure of the original read");
    assert!(typed.is_none());

    let mut witness = None;
    let copy_bytes = size_of::<SnapshotReadReturn>() + size_of::<u64>() + size_of::<usize>();
    let return_demand = RetirementDemand { copy_bytes, depth: 2, ..Default::default() };
    close_original_effect_step(scope.cx(), return_demand, |effect| {
        let read = erased.take().expect("erasure preserves the original read");
        let result = match read.try_return_to_registry_witness(effect) {
            Ok((returned, progress)) => { witness = Some(returned); Ok(RetainedCloneStep::Progress(progress)) }
            Err((error, read)) => { erased = Some(read); Err(error) }
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).expect("funded return of the original read");
    assert!(!witness.as_ref().unwrap().terminal_is_empty());
    assert_eq!(store.returned_snapshot_read_count(), returned + 1);

    let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = None;
    for _ in 0..maximum_turns {
        if active.is_none() && witness.as_ref().unwrap().terminal_is_empty() { break; }
        let cx = scope.cx();
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(owner) = active.as_ref() {
            close_original_effect_step(cx, artifact_retirement_box_demands(owner, body).unwrap(), |effect| {
                artifact_retirement_box_close_step(&mut active, body, effect)
            }).expect("funded retirement of the Store alias");
        } else {
            let demand = store.returned_snapshot_read_retirement_demand().unwrap();
            close_original_effect_step(cx, demand, |effect| {
                let result = store.take_returned_snapshot_read_retirement(effect).map(|(owner, progress)| {
                    active = owner;
                    RetainedCloneStep::Progress(progress)
                });
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            }).expect("Store admits the exact returned read");
        }
    }
    assert!(active.is_none() && witness.as_ref().unwrap().terminal_is_empty());
    assert!(store.returned_snapshot_read_count() <= returned);

    for _ in 0..maximum_turns {
        if active.is_none() && witness.is_none() { break; }
        let cx = scope.cx();
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(owner) = active.as_ref() {
            close_original_effect_step(cx, artifact_retirement_box_demands(owner, body).unwrap(), |effect| {
                artifact_retirement_box_close_step(&mut active, body, effect)
            }).expect("funded retirement of the lease witness");
        } else {
            let demand = artifact_retirement_owned_birth_demands(&witness).unwrap();
            close_original_effect_step(cx, demand, |effect| {
                let turn: RetainedWorkOutcome<RetainedCloneStep, ValueError> = artifact_retirement_admit_owned(&mut witness, &mut active, effect);
                RetainedWorkPoll::Complete(turn)
            }).expect("funded admission of the lease witness");
        }
    }
    assert!(active.is_none() && witness.is_none());
}

/// ➕ Exercises the mounted array gesture and its history with and without a pre-existing empty row.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_array_creation_reopens_with_exact_range() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    for existing in case["arrayHistoryInitiallyEmptyRow"].as_array().unwrap() {
        mounted_xlsx_array_history(&case, existing.as_bool().unwrap()).await;
    }
}

/// 🧮 Requests native workbook recalculation after an array edit invalidates cached values.
#[semio_framework_async_macros::async_test]
async fn mounted_array_edit_requests_calculation_and_reopens() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
        calculation_properties::plan_array_calculation_on_load, cell_address::xlsx_cell_address,
    };

    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let sheet = "Sheet1";
    let range = case["range"].as_str().unwrap();
    let expression = case["deferredArrayFormula"].as_str().unwrap();
    let row = u32::try_from(case["arrayBounds"][0].as_u64().unwrap()).unwrap();
    let column = u32::try_from(case["arrayBounds"][1].as_u64().unwrap()).unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &case, |snapshot| {
        use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
        *snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🧮️array-creation/created.xlsx")).unwrap();
        let path = snapshot.workbook_part_path().unwrap();
        let workbook = snapshot.part_text(&path).unwrap().replace(r#"fullCalcOnLoad="1""#, r#"fullCalcOnLoad="0""#);
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&workbook).unwrap();
    }).await;
    let loaded = app.0.snapshot().unwrap();
    let address = xlsx_cell_address(&loaded, sheet, row, column).unwrap();
    mounted_dispatch(&mut app, "set-array-formula", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column, "revision": address.revision,
        "value": case["formula"], "range": range, "locale": "en",
    })).await;
    assert!(!mounted_settle(&mut app).await.lanes.contains(&TypedOperationResultLane::Fault));
    let before = app.0.snapshot().unwrap();
    assert!(plan_array_calculation_on_load(&before).unwrap().is_some(), "the supported array leaves no recalculation request");
    let bytes = XlsxEditor::encode_natural_file(&before).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(&bytes)).unwrap();
    let values = oracle.worksheet_range(sheet).unwrap();
    for (offset, expected) in case["constantCachedValues"].as_array().unwrap().iter().enumerate() {
        assert_eq!(values.get_value((row - 1 + offset as u32, column)), Some(&calamine::Data::Float(expected.as_f64().unwrap())));
    }
    let address = xlsx_cell_address(&before, sheet, row, column).unwrap();
    mounted_dispatch(&mut app, "set-array-formula", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column, "revision": address.revision,
        "value": expression, "range": range, "locale": "en",
    })).await;
    assert!(!mounted_settle(&mut app).await.lanes.contains(&TypedOperationResultLane::Fault));
    let after = app.0.snapshot().unwrap();
    assert!(plan_array_calculation_on_load(&after).unwrap().is_none(), "the unsupported array requests calculation on open");

    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(&bytes)).unwrap();
    assert_eq!(oracle.worksheet_formula(sheet).unwrap().get_value((row - 1, column)).map(String::as_str), expression.strip_prefix('='));
    let reopened_snapshot = XlsxEditor::decode_natural_file(&bytes).unwrap();
    assert!(plan_array_calculation_on_load(&reopened_snapshot).unwrap().is_none());

    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    let archive = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted_xlsx().await;
    mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx()).await.unwrap();
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    mounted_history_action(&mut reopened, "undo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
}

async fn mounted_xlsx_array_history(case: &serde_json::Value, existing_empty_row: bool) {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{array_groups::array_formula_groups, xlsx_worksheet_address};

    let sheet = case["targetSheet"].as_str().unwrap();
    let mut app = mounted_xlsx().await;
    let row = u32::try_from(case["arrayBounds"][0].as_u64().unwrap()).unwrap();
    mounted_load_workbook_with_empty_row(&mut app, case, existing_empty_row.then_some((sheet, row))).await;
    let before = app.0.snapshot().unwrap();
    let edits = mounted_edits(&mut app).await;
    let input = serde_json::json!({ "sheetName": sheet, "range": case["range"], "value": case["formula"] });
    mounted_dispatch(&mut app, "create-array-formula", input.clone()).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert_eq!(receipt.completions, 1);
    assert!(!app.0.has_pending_typed_operations());
    let committed = mounted_edits(&mut app).await;
    assert!(committed > edits);

    let after = app.0.snapshot().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(&bytes)).unwrap();
    assert_eq!(oracle.sheet_names().len() as u64, case["sheetCount"].as_u64().unwrap());
    let [row, column, last_row, last_column] = case["arrayBounds"].as_array().unwrap().as_slice() else { panic!("array bounds") };
    let coordinate = |value: &serde_json::Value| u32::try_from(value.as_u64().unwrap()).unwrap();
    let (row, column, last_row, last_column) = (coordinate(row), coordinate(column), coordinate(last_row), coordinate(last_column));
    let formulas = oracle.worksheet_formula(sheet).unwrap();
    assert_eq!(formulas.get_value((row - 1, column)).map(String::as_str), case["formula"].as_str().unwrap().strip_prefix('='));
    assert_eq!(formulas.used_cells().count(), 1);

    let reopened = XlsxEditor::decode_natural_file(&bytes).unwrap();
    let worksheet = xlsx_worksheet_address(&reopened, sheet).unwrap();
    let root = reopened.xml_part(&worksheet.part_path).unwrap().document.root.as_ref().unwrap();
    let groups = array_formula_groups(root).unwrap();
    let [group] = groups.as_slice() else { panic!("expected exactly one reopened array") };
    assert_eq!((group.first_row, group.first_col, group.last_row, group.last_col), (row, column, last_row, last_column));

    for phase in case["arrayHistory"].as_array().unwrap() {
        let verb = phase["verb"].as_str().unwrap();
        let present = phase["arrayPresent"].as_bool().unwrap();
        mounted_history_action(&mut app, verb).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, if present { &after } else { &before }, "snapshot after {verb}");
        assert_eq!(mounted_edits(&mut app).await, if present { committed } else { edits });
        let saved = XlsxEditor::encode_natural_file(&current).unwrap();
        let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(saved)).unwrap();
        let formula = reader.worksheet_formula(sheet).unwrap();
        assert_eq!(formula.used_cells().count(), usize::from(present), "saved formula count after {verb}");
        if present {
            assert_eq!(formula.get_value((row - 1, column)).map(String::as_str), case["formula"].as_str().unwrap().strip_prefix('='));
        }
    }

    mounted_dispatch(&mut app, "create-array-formula", input).await;
    let repeated = mounted_laws::settle_registered_typed_operation(
        &mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(),
        &mut mounted_laws::fixture_identity(), app.1.cx(),
    ).await.err().expect("occupied range fault after acknowledging its page");
    assert_eq!(repeated.plain_refusal().map(|fault| fault.code.0.as_str()), Some("stdio.xlsx.array-create-unavailable"));
    mounted_settle(&mut app).await;
    assert_eq!(mounted_edits(&mut app).await, committed);
    assert_eq!(app.0.snapshot().unwrap(), after);
}

#[path = "direct.rs"]
mod direct_tests;

#[path = "retained-source.rs"]
mod retained_source_tests;

#[path = "cancellation.rs"]
mod cancellation_tests;

#[path = "array-transaction.rs"]
mod array_transaction;

#[path = "dynamic-history.rs"]
mod dynamic_history;

#[semio_framework_async_macros::async_test]
async fn workbook_commands_publish_through_the_mounted_store_and_archive() {
    use calamine::Reader;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/workbook-commands.json")).unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook(&mut app, &serde_json::json!({"sheetCount": 1})).await;
    let initial = app.0.snapshot().unwrap();
    for row in fixture.as_array().unwrap().iter().filter(|row| row["refused"].as_bool() != Some(true)) {
        let action = row["action"].as_str().unwrap();
        mounted_dispatch(&mut app, action, row["args"].clone()).await;
        assert!(!mounted_settle(&mut app).await.lanes.contains(&TypedOperationResultLane::Fault), "{action}");
        let snapshot = app.0.snapshot().unwrap();
        let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
        let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let expected: Vec<_> = row["sheets"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        assert_eq!(reference.sheet_names(), expected, "{action}");
    }
    let final_snapshot = app.0.snapshot().unwrap();
    assert_eq!(mounted_edits(&mut app).await, 4);
    let archive = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted_xlsx().await;
    mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx()).await.unwrap();
    assert_eq!(reopened.0.snapshot().unwrap(), final_snapshot);
    for _ in 0..4 {
        mounted_history_action(&mut reopened, "undo").await;
    }
    assert_eq!(reopened.0.snapshot().unwrap(), initial);
}
