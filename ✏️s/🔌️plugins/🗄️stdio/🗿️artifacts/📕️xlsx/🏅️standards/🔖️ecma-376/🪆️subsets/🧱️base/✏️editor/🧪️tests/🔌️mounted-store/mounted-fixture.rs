//! 🧪 Shared mounted XLSX Store fixture.
use super::*;

pub(super) struct MountedXlsx(pub(super) VcsArtifactApp<EditorApp<XlsxEditor>>, pub(super) mounted_laws::OriginalFixtureScope);

fn mounted_xlsx_manifest() -> App {
    App { definition: create_xlsx_editor(), examples: Vec::new() }
}

pub(super) async fn mounted_xlsx() -> MountedXlsx {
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


pub(super) async fn mounted_load_workbook(app: &mut MountedXlsx, case: &serde_json::Value) {
    mounted_load_workbook_with_empty_row(app, case, None).await;
}

pub(super) async fn mounted_load_workbook_with_empty_row(app: &mut MountedXlsx, case: &serde_json::Value, empty_row: Option<(&str, u32)>) {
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

pub(super) async fn mounted_load_workbook_with(app: &mut MountedXlsx, case: &serde_json::Value, configure: impl FnOnce(&mut XlsxSnapshot)) {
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

pub(super) async fn mounted_load_archive(app: &mut MountedXlsx, files: &store::os_store::serialization::ArtifactPackFiles) {
    let (grant, _) = app.1.cx().original_turn_ceiling();
    let mut identity = mounted_laws::fixture_identity();
    if files.pack.capacity().max(files.spr.capacity()) > grant.maximum_release_bytes {
        mounted_laws::load_paged_document(&mut app.0, files, &mut identity, app.1.cx()).await
    } else {
        mounted_laws::load_document(&mut app.0, files, &mut identity, app.1.cx()).await
    }.expect("workbook crosses Store archive door");
}


pub(super) fn install_mounted_row(snapshot: &mut XlsxSnapshot, sheet: &str, xml: &str) {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    let address = xlsx_worksheet_address(snapshot, sheet).unwrap();
    let root = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("worksheet root missing"); };
    let XmlNode::Element { children: rows, .. } = &mut children[address.node_path[0]] else { panic!("sheetData missing"); };
    rows.push(xml_document_from_text(xml).unwrap().root.unwrap());
}

