use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::refusal::XlsxError;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet};
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::{decode_xlsx, sniff_xlsx_bytes};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    column_index, column_letter, REL_TYPE_OFFICE_DOCUMENT_STRICT, REL_TYPE_SHARED_STRINGS, REL_TYPE_SHARED_STRINGS_STRICT, REL_TYPE_WORKSHEET, SHARED_STRINGS_CONTENT_TYPE, SHARED_STRINGS_PART, WORKBOOK_CONTENT_TYPE, WORKBOOK_PART,
    WORKSHEET_CONTENT_TYPE,
};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_s_artifact_stdio_zip::opc::{self, OpcPackage, RELS_CONTENT_TYPE, REL_TYPE_OFFICE_DOCUMENT};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;

#[test]
fn worksheet_window_validates_offscreen_values_and_resolves_offscreen_formula_master() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("projection.json")).unwrap();
    let xml = fixture["worksheet"].as_str().unwrap();
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
    let path = snapshot.worksheet_part_paths().remove(0);
    snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(xml).unwrap();
    let id = project_worksheet_index(&snapshot).unwrap()[0].0.clone();
    let sheet = prepare_selected_worksheet(&snapshot, &id).unwrap();
    let cells = sheet.project_window(0..1, 1..2).unwrap();
    assert_eq!(sheet.project_matching(|_| true, |row, column| row == 1 && column == 1).unwrap(), cells);
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].value, XlsxCellValue::Formula { expr: fixture["visibleFormula"].as_str().unwrap().into(), cached: Some(Box::new(XlsxCellValue::Number(fixture["visibleCached"].as_f64().unwrap()))) });
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&snapshot).unwrap())).unwrap();
    assert_eq!(oracle.worksheet_range("Sheet1").unwrap().get_value((0, 1)), Some(&calamine::Data::Float(fixture["visibleCached"].as_f64().unwrap())));
    for key in ["badNumber", "badSharedString"] {
        let invalid = xml.replace("</row>", &format!("{}</row>", fixture[key].as_str().unwrap()));
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&invalid).unwrap();
        assert!(prepare_selected_worksheet(&snapshot, &id).is_err(), "{key}");
    }
    let invalid = xml.replace("</row>", &format!("{}{}</row>", fixture["badNumber"].as_str().unwrap(), fixture["badAddress"].as_str().unwrap()));
    snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&invalid).unwrap();
    let expected = snapshot.project_workbook().unwrap_err().to_string();
    let actual = match prepare_selected_worksheet(&snapshot, &id) { Ok(_) => panic!("expected malformed address"), Err(error) => error.to_string() };
    assert_eq!(actual, expected);
}

/// 🪟️ A bounded row projection retains physical order, duplicates and offscreen dependencies.
#[test]
fn worksheet_window_skips_offscreen_row_cells_after_full_validation(){
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet,project_worksheet_index};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::visit_worksheet_cells;
    let law:serde_json::Value=serde_json::from_str(include_str!("projection-rows.json")).unwrap();let xml=law["worksheet"].as_str().unwrap();
    let mut snapshot=build_minimal_xlsx(XlsxWorkbook{sheets:vec![XlsxSheet{name:"Sheet1".into(),cells:Vec::new()}],..Default::default()});let path=snapshot.worksheet_part_paths().remove(0);snapshot.xml_part_mut(&path).unwrap().document=xml_document_from_text(xml).unwrap();
    let id=project_worksheet_index(&snapshot).unwrap()[0].0.clone();let sheet=prepare_selected_worksheet(&snapshot,&id).unwrap();
    for window in law["windows"].as_array().unwrap(){let start=window["start"].as_u64().unwrap() as usize;let end=window["end"].as_u64().unwrap() as usize;let left=window["columns"][0].as_u64().unwrap() as usize;let right=window["columns"][1].as_u64().unwrap() as usize;
        let actual=sheet.project_window(start..end,left..right).unwrap();let full=sheet.project_matching(|_| true, |row,col|(start..end).contains(&((row-1) as usize))&&(left..right).contains(&(col as usize))).unwrap();assert_eq!(actual,full);assert_eq!(actual.iter().map(|cell|cell.row).collect::<Vec<_>>(),window["rows"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u32).collect::<Vec<_>>());
        let cached=|cell:&XlsxCell|match &cell.value{XlsxCellValue::Number(n)=>*n,XlsxCellValue::Formula{cached:Some(value),..}=>match &**value{XlsxCellValue::Number(n)=>*n,_=>panic!("numeric cached value")},_=>panic!("numeric value")};assert_eq!(actual.iter().map(cached).collect::<Vec<_>>(),window["values"].as_array().unwrap().iter().map(|v|v.as_f64().unwrap()).collect::<Vec<_>>());}
    let follower=sheet.project_window(2..3,2..3).unwrap();assert!(matches!(&follower[0].value,XlsxCellValue::Formula{expr,..} if expr == "C3+1"));
    let doc=xml_document_from_text(xml).unwrap();let mut visited=0;visit_worksheet_cells(doc.root.as_ref().unwrap(),std::convert::identity,|row|row==2,|_,_,_,_|{visited+=1;Ok(())}).unwrap();assert_eq!(visited,2);
    let broken=xml.replace("<c r=\"A4\">","<c r=\"A3\">");let doc=xml_document_from_text(&broken).unwrap();assert!(visit_worksheet_cells(doc.root.as_ref().unwrap(),std::convert::identity,|row|row==2,|_,_,_,_|Ok(())).is_ok());assert!(visit_worksheet_cells(doc.root.as_ref().unwrap(),std::convert::identity,|_|true,|_,_,_,_|Ok(())).is_err());
    let bad=xml.replace("</sheetData>",&format!("<row r=\"2\">{}</row></sheetData>",law["badCell"].as_str().unwrap()));snapshot.xml_part_mut(&path).unwrap().document=xml_document_from_text(&bad).unwrap();assert!(prepare_selected_worksheet(&snapshot,&id).is_err());
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn cell(row: u32, col: u32, value: XlsxCellValue) -> XlsxCell {
    XlsxCell { row, col, value }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn workbook(snapshot: &XlsxSnapshot) -> XlsxWorkbook {
    snapshot.project_workbook().expect("the canonical XML parts project a workbook")
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_workbook() -> XlsxWorkbook {
    XlsxWorkbook { date_1904: false,
        sheets: vec![
            XlsxSheet {
                name: "Numbers".into(),
                cells: vec![
                    cell(1, 0, XlsxCellValue::SharedString(0)),
                    cell(1, 1, XlsxCellValue::SharedString(1)),
                    cell(2, 0, XlsxCellValue::SharedString(2)),
                    cell(2, 1, XlsxCellValue::Number(9.5)),
                    cell(3, 0, XlsxCellValue::SharedString(2)),
                    cell(3, 1, XlsxCellValue::Number(-3.0)),
                    cell(4, 0, XlsxCellValue::Boolean(true)),
                    cell(4, 1, XlsxCellValue::Empty),
                ],
            },
            XlsxSheet { name: "Second".into(), cells: vec![cell(1, 0, XlsxCellValue::SharedString(2))] },
        ],
        shared_strings: vec!["Name".into(), "Score".into(), "Alice".into()],
    }
}

#[semio_framework_async_macros::async_test]
async fn column_letters_follow_spreadsheet_convention() {
    assert_eq!(column_letter(0), "A");
    assert_eq!(column_letter(25), "Z");
    assert_eq!(column_letter(26), "AA");
    assert_eq!(column_letter(27), "AB");
    assert_eq!(column_letter(51), "AZ");
    assert_eq!(column_letter(52), "BA");
}

#[semio_framework_async_macros::async_test]
async fn column_index_is_the_real_inverse_of_column_letter() {
    for i in [0u32, 1, 25, 26, 27, 51, 52, 700] {
        assert_eq!(column_index(&column_letter(i)), Some(i), "round trip failed for {i}");
    }
    assert_eq!(column_index(""), None);
    assert_eq!(column_index("1A"), None);
}

#[semio_framework_async_macros::async_test]
async fn builder_produces_minimal_valid_package_that_decodes_back() {
    let snap = build_minimal_xlsx(sample_workbook());
    let bytes = encode_xlsx(&snap).expect("encode minimal package");
    assert!(opc::sniff_opc_bytes(&bytes));
    assert!(sniff_xlsx_bytes(&bytes));
    let decoded = decode_xlsx(&bytes).expect("decode minimal package");
    assert_eq!(workbook(&decoded), sample_workbook());
}

#[semio_framework_async_macros::async_test]
async fn shared_strings_are_carried_verbatim_never_resolved_or_deduped() {
    let snap = build_minimal_xlsx(sample_workbook());
    assert!(snap.xml_part(SHARED_STRINGS_PART).is_some(), "the SST is an authoritative XML part");
    xml_document_from_text(&snap.part_text(SHARED_STRINGS_PART).expect("sharedStrings.xml text")).expect("parse sst");
    let bytes = encode_xlsx(&snap).expect("encode");
    let re_decoded = workbook(&decode_xlsx(&bytes).expect("decode"));
    assert_eq!(re_decoded.shared_strings, vec!["Name".to_string(), "Score".to_string(), "Alice".to_string()]);
    assert_eq!(re_decoded.sheets[0].cells.iter().find(|c| c.row == 2 && c.col == 0).unwrap().value, XlsxCellValue::SharedString(2));
    assert_eq!(re_decoded.sheets[0].cells.iter().find(|c| c.row == 3 && c.col == 0).unwrap().value, XlsxCellValue::SharedString(2));
    assert_eq!(re_decoded.sheets[1].cells[0].value, XlsxCellValue::SharedString(2));
}

#[semio_framework_async_macros::async_test]
async fn decode_resolves_real_hand_built_package_with_every_cell_type() {
    let mut opc = OpcPackage::empty();
    opc.content_types.set_default("rels", RELS_CONTENT_TYPE);
    opc.content_types.set_default("xml", "application/xml");

    let sst_xml = concat!(r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="2" uniqueCount="2">"#, "<si><t>Quarter</t></si>", "<si><t>Revenue &amp; Profit</t></si>", "</sst>",);
    opc.set_part(SHARED_STRINGS_PART, SHARED_STRINGS_CONTENT_TYPE, sst_xml.as_bytes().to_vec());

    let sheet_xml = concat!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#,
        "<sheetData>",
        r#"<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c></row>"#,
        r#"<row r="2"><c r="A2"><v>4</v></c><c r="B2"><v>123.5</v></c></row>"#,
        r#"<row r="3"><c r="A3" t="b"><v>1</v></c><c r="B3" t="inlineStr"><is><t>literal</t></is></c></row>"#,
        r#"<row r="4"><c r="A4"><f>SUM(A2:B2)</f><v>127.5</v></c></row>"#,
        "</sheetData>",
        "</worksheet>",
    );
    opc.set_part("xl/worksheets/sheet1.xml", WORKSHEET_CONTENT_TYPE, sheet_xml.as_bytes().to_vec());

    let workbook_xml = concat!(
        r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#,
        r#"<sheets><sheet name="Q1" sheetId="1" r:id="rId1"/></sheets>"#,
        "</workbook>",
    );
    opc.set_part(WORKBOOK_PART, WORKBOOK_CONTENT_TYPE, workbook_xml.as_bytes().to_vec());

    opc.add_relationship(WORKBOOK_PART, "rId1", REL_TYPE_WORKSHEET, "worksheets/sheet1.xml");
    opc.add_relationship(WORKBOOK_PART, "rId2", REL_TYPE_SHARED_STRINGS, "sharedStrings.xml");
    opc.add_relationship("", "rId1", REL_TYPE_OFFICE_DOCUMENT, WORKBOOK_PART);

    let bytes = opc::encode_opc(&opc).expect("encode hand-built package");
    let decoded = workbook(&decode_xlsx(&bytes).expect("decode hand-built xlsx"));

    assert_eq!(decoded.sheets.len(), 1);
    assert_eq!(decoded.sheets[0].name, "Q1");
    assert_eq!(decoded.shared_strings, vec!["Quarter".to_string(), "Revenue & Profit".to_string()]);
    let cells = &decoded.sheets[0].cells;
    let at = |row: u32, col: u32| cells.iter().find(|c| c.row == row && c.col == col).map(|c| &c.value);
    assert_eq!(at(1, 0), Some(&XlsxCellValue::SharedString(0)));
    assert_eq!(at(1, 1), Some(&XlsxCellValue::SharedString(1)));
    assert_eq!(at(2, 0), Some(&XlsxCellValue::Number(4.0)));
    assert_eq!(at(2, 1), Some(&XlsxCellValue::Number(123.5)));
    assert_eq!(at(3, 0), Some(&XlsxCellValue::Boolean(true)));
    assert_eq!(at(3, 1), Some(&XlsxCellValue::InlineString("literal".into())));
    assert_eq!(at(4, 0), Some(&XlsxCellValue::Formula { expr: "SUM(A2:B2)".into(), cached: Some(Box::new(XlsxCellValue::Number(127.5))) }));
}

#[semio_framework_async_macros::async_test]
async fn decode_rejects_out_of_range_shared_string_index() {
    let mut opc = OpcPackage::empty();
    opc.content_types.set_default("rels", RELS_CONTENT_TYPE);
    opc.set_part(SHARED_STRINGS_PART, SHARED_STRINGS_CONTENT_TYPE, br#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="0" uniqueCount="0"></sst>"#.to_vec());
    opc.set_part("xl/worksheets/sheet1.xml", WORKSHEET_CONTENT_TYPE, br#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>7</v></c></row></sheetData></worksheet>"#.to_vec());
    opc.set_part(
        WORKBOOK_PART,
        WORKBOOK_CONTENT_TYPE,
        br#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#.to_vec(),
    );
    opc.add_relationship(WORKBOOK_PART, "rId1", REL_TYPE_WORKSHEET, "worksheets/sheet1.xml");
    opc.add_relationship(WORKBOOK_PART, "rId2", REL_TYPE_SHARED_STRINGS, "sharedStrings.xml");
    opc.add_relationship("", "rId1", REL_TYPE_OFFICE_DOCUMENT, WORKBOOK_PART);
    let bytes = opc::encode_opc(&opc).expect("encode");

    let err = decode_xlsx(&bytes).expect_err("out-of-range shared-string index must be rejected, not silently empty");
    assert!(matches!(err, XlsxError::Malformed(_)));
}

#[semio_framework_async_macros::async_test]
async fn unmodeled_parts_survive_decode_encode_verbatim() {
    const STYLES_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml";
    let mut snap = build_minimal_xlsx(sample_workbook());
    snap.opc.content_types.set_override("xl/styles.xml", STYLES_CONTENT_TYPE);
    snap.opc.set_part("xl/media/blob.bin", "application/octet-stream", vec![0, 159, 255]);
    snap.xml_parts.push(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart { path: "xl/styles.xml".into(), content_type: STYLES_CONTENT_TYPE.into(), document: xml_document_from_text("<styleSheet/>").expect("styles xml") });
    snap.validate_authority().expect("an unmodeled XML part and a binary part are valid package authority");
    let bytes = encode_xlsx(&snap).expect("encode");

    let decoded = decode_xlsx(&bytes).expect("decode");
    assert_eq!(decoded.part_text("xl/styles.xml").as_deref(), snap.part_text("xl/styles.xml").as_deref());
    assert_eq!(decoded.opc.part_bytes("xl/media/blob.bin"), Some([0u8, 159, 255].as_slice()));
    let re_encoded = encode_xlsx(&decoded).expect("re-encode");
    let re_decoded = decode_xlsx(&re_encoded).expect("re-decode");
    assert_eq!(re_decoded.part_text("xl/styles.xml").as_deref(), snap.part_text("xl/styles.xml").as_deref());
    assert_eq!(re_decoded.opc.part_bytes("xl/media/blob.bin"), Some([0u8, 159, 255].as_slice()));
    assert_eq!(workbook(&re_decoded), sample_workbook());
}

#[semio_framework_async_macros::async_test]
async fn custom_xml_with_comments_and_instructions_and_part_order_survive_round_trip() {
    const CUSTOM: &str = "customXml/item1.xml";
    const SOURCE: &str = "<root xmlns:x=\"urn:x\"><!--keep me--><?custom-pi data=\"1\"?><x:a><![CDATA[a<b]]></x:a></root>";
    let mut snap = build_minimal_xlsx(sample_workbook());
    snap.opc.set_part("xl/media/first.bin", "application/octet-stream", vec![1, 2, 3]);
    snap.opc.content_types.set_override(CUSTOM, "application/xml");
    snap.xml_parts.push(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart { path: CUSTOM.into(), content_type: "application/xml".into(), document: xml_document_from_text(SOURCE).expect("custom xml") });
    snap.opc.set_part("xl/media/last.bin", "application/octet-stream", vec![9, 8, 7]);
    let once = decode_xlsx(&encode_xlsx(&snap).expect("encode")).expect("decode");
    let twice = decode_xlsx(&encode_xlsx(&once).expect("re-encode")).expect("re-decode");
    let text = twice.part_text(CUSTOM).expect("custom part survives");
    assert!(text.contains("<!--keep me-->") && text.contains("<?custom-pi data=\"1\"?>") && text.contains("a<b") || text.contains("a&lt;b"), "{text}");
    assert_eq!(twice.part_text(CUSTOM), once.part_text(CUSTOM), "custom XML text is stable across saves");
    assert_eq!(twice.opc.part_bytes("xl/media/first.bin"), Some([1u8, 2, 3].as_slice()));
    assert_eq!(twice.opc.part_bytes("xl/media/last.bin"), Some([9u8, 8, 7].as_slice()));
    let order = |bytes: &[u8]| opc::decode_opc(bytes).expect("package").parts.iter().map(|part| part.path.clone()).collect::<Vec<_>>();
    let first_order = order(&encode_xlsx(&once).expect("encode once"));
    assert_eq!(first_order, order(&encode_xlsx(&twice).expect("encode twice")), "part order is stable across saves");
    let position = |name: &str| first_order.iter().position(|path| path == name).unwrap_or_else(|| panic!("{name} missing from {first_order:?}"));
    assert!(position("xl/media/first.bin") < position("xl/media/last.bin"));
}

#[semio_framework_async_macros::async_test]
async fn analyzer_builder_round_trip() {
    let original = build_minimal_xlsx(sample_workbook());
    let bytes = encode_xlsx(&original).expect("encode");
    let analyzed = workbook(&decode_xlsx(&bytes).expect("decode"));
    let rebuilt = build_minimal_xlsx(analyzed.clone());
    let rebuilt_bytes = encode_xlsx(&rebuilt).expect("encode rebuilt");
    let reanalyzed = workbook(&decode_xlsx(&rebuilt_bytes).expect("decode rebuilt"));
    assert_eq!(reanalyzed, analyzed);
}

#[semio_framework_async_macros::async_test]
async fn shrinking_sheet_count_drops_stale_worksheet_parts() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, remove_sheet::RemoveSheet, XlsxMutation};
    let mut snap = build_minimal_xlsx(sample_workbook());
    let second = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address(&snap, "Second", 1, 0).expect("second sheet cell").part_path;
    assert!(snap.xml_part(&second).is_some());

    apply_xlsx_mutation(&mut snap, &XlsxMutation::RemoveSheet(RemoveSheet { name: "Second".into() }));
    let bytes = encode_xlsx(&snap).expect("encode narrower workbook");
    let decoded = decode_xlsx(&bytes).expect("decode");
    assert!(decoded.xml_part(&second).is_none() && decoded.opc.part(&second).is_none(), "stale second sheet must be dropped, not left orphaned");
    assert!(decoded.opc.relationships.groups().map(|(_, relationships)| relationships).flatten().all(|relationship| !second.ends_with(relationship.target.trim_start_matches('/'))), "no relationship still targets the dropped worksheet");
    assert_eq!(workbook(&decoded).sheets.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn decode_recognizes_strict_office_document_and_shared_strings_relationship_types() {
    let mut opc = OpcPackage::empty();
    opc.content_types.set_default("rels", RELS_CONTENT_TYPE);
    opc.content_types.set_default("xml", "application/xml");

    let sst_xml = concat!(r#"<sst xmlns="http://purl.oclc.org/ooxml/spreadsheetml/main" count="1" uniqueCount="1">"#, "<si><t>Strict</t></si>", "</sst>",);
    opc.set_part(SHARED_STRINGS_PART, SHARED_STRINGS_CONTENT_TYPE, sst_xml.as_bytes().to_vec());

    let sheet_xml = concat!(r#"<worksheet xmlns="http://purl.oclc.org/ooxml/spreadsheetml/main">"#, "<sheetData>", r#"<row r="1"><c r="A1" t="s"><v>0</v></c></row>"#, "</sheetData>", "</worksheet>",);
    opc.set_part("xl/worksheets/sheet1.xml", WORKSHEET_CONTENT_TYPE, sheet_xml.as_bytes().to_vec());

    let workbook_xml = concat!(
        r#"<workbook xmlns="http://purl.oclc.org/ooxml/spreadsheetml/main" xmlns:r="http://purl.oclc.org/ooxml/officeDocument/relationships" conformance="strict">"#,
        r#"<sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets>"#,
        "</workbook>",
    );
    opc.set_part(WORKBOOK_PART, WORKBOOK_CONTENT_TYPE, workbook_xml.as_bytes().to_vec());

    opc.add_relationship(WORKBOOK_PART, "rId1", "http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet", "worksheets/sheet1.xml");
    opc.add_relationship(WORKBOOK_PART, "rId2", REL_TYPE_SHARED_STRINGS_STRICT, "sharedStrings.xml");
    opc.add_relationship("", "rId1", REL_TYPE_OFFICE_DOCUMENT_STRICT, WORKBOOK_PART);

    let bytes = opc::encode_opc(&opc).expect("encode strict-shaped package");
    assert!(sniff_xlsx_bytes(&bytes), "a Strict-shaped package must still sniff as xlsx");
    let decoded = workbook(&decode_xlsx(&bytes).expect("decode Strict-shaped package"));
    assert_eq!(decoded.sheets.len(), 1);
    assert_eq!(decoded.sheets[0].cells[0].value, XlsxCellValue::SharedString(0));
}

//#region 🔖️ConformanceLaws
/// 🧪️ FG-wave: per-artifact conformance laws (`📖️grammar-recipe.md` §4's checklist item) --
/// grammar/protocol parseability, `Recognizer` against real fixtures AND real `print_op`/
/// `print_diff` output, `walk_protocol` against real `encode_pack`/`encode_op`/`encode_diff`
/// bytes, and the fixture-honesty round-trip. Lives beside the rest of this artifact's schema
/// tests (moved out of `⚙️engine`, ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) --
/// this artifact's OWN early-warning, plus direct coverage of the mutations/diff facets the
/// framework's `m5` auto-discovery does not reach at all.
mod conformance_laws {
    use super::demo_xlsx_snapshot;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::refusal::XlsxError;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff, snapshot};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations;
    use protocol::{DiffBinary,DiffCodec,DiffText, OpBinary, OpText};

    /// ✅️ "committed files parse": all 6 handcrafted `.grammar.semio`/`.protocol.semio` files
    /// parse under the real dialect -- independent of, and cheaper than, the two
    /// `recognize`/`walk_protocol` laws below (a parse failure here fails fast with a clearer
    /// message).
    #[semio_framework_async_macros::async_test]
    async fn committed_facet_files_parse() {
        for (label, text) in [("snapshot grammar", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO), ("mutations grammar", semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::io::text::mutations::COMPONENT_GRAMMAR_SEMIO), ("diff grammar", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::COMPONENT_GRAMMAR_SEMIO)] {
            let grammar = semio_framework_dsl::parse_grammar(text).unwrap_or_else(|e| panic!("{label}: parse_grammar failed: {e:?}"));
            assert_eq!(grammar.dialect, semio_framework_dsl::SemioDialect::Grammar, "{label}: expected grammar dialect");
        }
        for (label, text) in [("snapshot protocol", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO), ("mutations protocol", semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO), ("diff protocol", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::COMPONENT_PROTOCOL_SEMIO)] {
            semio_framework_dsl::parse_protocol(text).unwrap_or_else(|e| panic!("{label}: parse_protocol failed: {e:?}"));
        }
    }

    /// 🧾️ The native Text grammar recognizes the complete owned logical workbook.
    #[semio_framework_async_macros::async_test]
    async fn grammar_conformance_law() {
        let grammar = semio_framework_dsl::parse_grammar(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO).expect("parse snapshot grammar");
        let text = pack::snapshot::ArtifactDsl::print_dsl(&demo_xlsx_snapshot());
        let (envelope, body) = store::semio_format::split_text_preamble(&text).unwrap();
        let native = format!("{}\n{body}", envelope.envelope_id());
        assert!(semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments").recognize(&native).unwrap());
    }

    /// ✅️ `ops_grammar_conformance_law`: the mutations grammar recognizes real `print_op`
    /// output for every `XlsxMutation` variant (`mutations::demo_mutation_cases()`).
    #[semio_framework_async_macros::async_test]
    async fn ops_grammar_conformance_law() {
        let grammar = semio_framework_dsl::parse_grammar(semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::io::text::mutations::COMPONENT_GRAMMAR_SEMIO).expect("parse mutations grammar");
        let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
        for mutation in mutations::demo_mutation_cases() {
            let printed = mutation.print_op();
            assert!(recognizer.recognize(&printed).unwrap_or(false), "mutations grammar did not recognize {printed:?} (from {mutation:?})");
        }
    }

    /// ✅️ `diff_grammar_conformance_law`: the diff grammar recognizes real `print_diff` output
    /// for every representative `XlsxDiff` (`diff::demo_diff_cases()`).
    #[semio_framework_async_macros::async_test]
    async fn diff_grammar_conformance_law() {
        let grammar = semio_framework_dsl::parse_grammar(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::COMPONENT_GRAMMAR_SEMIO).expect("parse diff grammar");
        let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
        for d in diff::demo_diff_cases() {
            let printed = d.print_diff();
            assert!(recognizer.recognize(&printed).unwrap_or(false), "diff grammar did not recognize {printed:?} (from {d:?})");
        }
    }

    /// 🧭️ The literal native protocol consumes every snapshot, mutation and diff byte.
    #[semio_framework_async_macros::async_test]
    async fn protocol_walk_law() {
        let pack_spec = semio_framework_dsl::parse_protocol(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO).expect("parse snapshot protocol");
        let demo = demo_xlsx_snapshot();
        let packed = pack::snapshot::ArtifactPack::encode_pack(&demo);
        let (_, inner) = store::semio_format::unwrap_binary(&packed).expect("unwrap semio envelope");
        let trace = semio_framework_dsl::walk_protocol(&pack_spec, &inner).unwrap_or_else(|e| panic!("walk_protocol(pack) failed @{}: {}", e.offset, e.message));
        assert_eq!(trace.consumed, inner.len(), "pack walk must consume every literal snapshot byte");

        let op_spec = semio_framework_dsl::parse_protocol(semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO).expect("parse mutations protocol");
        for mutation in mutations::demo_mutation_cases() {
            let bytes = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op failed for {mutation:?}: {e:?}"));
            let trace = semio_framework_dsl::walk_protocol(&op_spec, &bytes).unwrap_or_else(|e| panic!("walk_protocol(op) failed for {mutation:?} @{}: {}", e.offset, e.message));
            assert_eq!(trace.consumed, bytes.len(), "op walk did not consume every byte for {mutation:?}");
        }

        let diff_spec = semio_framework_dsl::parse_protocol(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::COMPONENT_PROTOCOL_SEMIO).expect("parse diff protocol");
        for d in diff::demo_diff_cases() {
            let bytes = d.encode_diff().unwrap_or_else(|e| panic!("encode_diff failed for {d:?}: {e:?}"));
            let trace = semio_framework_dsl::walk_protocol(&diff_spec, &bytes).unwrap_or_else(|e| panic!("walk_protocol(diff) failed for {d:?} @{}: {}", e.offset, e.message));
            assert_eq!(trace.consumed, bytes.len(), "diff walk did not consume every byte for {d:?}");
        }
    }

    /// ✅️ `fixture_honesty_law`: the shipped `.dsl.semio`/`.pack.semio` fixtures are GENUINE
    /// `print_dsl`/`encode_pack` output of `demo_xlsx_snapshot()` -- `parse_dsl(fixture) ==
    /// demo()`, `print_dsl(demo()) == fixture` (byte-for-byte), and the pack twin -- so the
    /// fixtures can never silently drift back to a fake `"68656c6c6f"`-style placeholder again
    /// (see this ticket's own recon note on the pre-FG-wave state of these two files).
    #[semio_framework_async_macros::async_test]
    async fn fixture_honesty_law() {
        const FIXTURE_DSL: &str = include_str!("../../../📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio");
        const FIXTURE_PACK: &[u8] = include_bytes!("../../../📚️examples/🎬️demo/🖼️assets/🎒️.pack.semio");

        let demo = demo_xlsx_snapshot();

        let parsed = <XlsxSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(FIXTURE_DSL).expect("parse shipped .dsl.semio fixture");
        assert_eq!(parsed, demo, "shipped .dsl.semio fixture does not parse back to demo_xlsx_snapshot()");
        assert_eq!(pack::snapshot::ArtifactDsl::print_dsl(&demo), FIXTURE_DSL, "print_dsl(demo_xlsx_snapshot()) drifted from the shipped .dsl.semio fixture");

        let decoded = <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(FIXTURE_PACK).expect("decode shipped .pack.semio fixture");
        assert_eq!(decoded, demo, "shipped .pack.semio fixture does not decode back to demo_xlsx_snapshot()");
        assert_eq!(pack::snapshot::ArtifactPack::encode_pack(&demo), FIXTURE_PACK, "encode_pack(demo_xlsx_snapshot()) drifted from the shipped .pack.semio fixture");
    }


}
//#endregion 🔖️ConformanceLaws

#[test]
fn logical_construction_fixture_matches_calamine_and_native_roundtrips() {
    use calamine::{Data, Reader};
    let calamine_text = |text: &str| Data::String(text.trim_matches([' ', '\t', '\r', '\n']).to_owned());
    const FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🏗️logical-construction/🔣️.json");
    let workbook: XlsxWorkbook = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let snapshot = build_minimal_xlsx(workbook.clone());
    snapshot.validate_authority().unwrap();
    assert!(snapshot.opc.parts.is_empty());
    assert_eq!(snapshot.project_workbook().unwrap(), workbook);
    let bytes = encode_xlsx(&snapshot).unwrap();
    assert_eq!(decode_xlsx(&bytes).unwrap(), snapshot);
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reference.sheet_names(), workbook.sheets.iter().map(|sheet| sheet.name.clone()).collect::<Vec<_>>());
    for sheet in &workbook.sheets {
        let values = reference.worksheet_range(&sheet.name).unwrap();
        let formulas = reference.worksheet_formula(&sheet.name).unwrap();
        for cell in &sheet.cells {
            let expected = match &cell.value {
                XlsxCellValue::SharedString(index) => calamine_text(&workbook.shared_strings[*index]),
                XlsxCellValue::InlineString(text) => calamine_text(text),
                XlsxCellValue::Number(number) => Data::Float(*number),
                XlsxCellValue::Boolean(value) => Data::Bool(*value),
                XlsxCellValue::Formula { expr, cached: Some(value) } => {
                    assert_eq!(formulas.get_value((cell.row - 1, cell.col)), Some(expr));
                    let XlsxCellValue::Number(number) = value.as_ref() else { panic!("fixture cache is numeric") };
                    Data::Float(*number)
                }
                _ => panic!("unexpected fixture value"),
            };
            let actual = values.get_value((cell.row - 1, cell.col)).unwrap_or(&Data::Empty);
            assert_eq!(actual.to_string(), expected.to_string(), "{} {}{}", sheet.name, column_letter(cell.col), cell.row);
        }
    }
    let text = <XlsxSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot);
    assert_eq!(<XlsxSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap(), snapshot);
    assert_eq!(<XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack::snapshot::ArtifactPack::encode_pack(&snapshot)).unwrap(), snapshot);
}

/// 🧫️ The committed insertion witness applies on its own document and agrees with an independent XLSX reader.
#[test]
fn insert_cell_wire_witness_matches_committed_document_and_calamine() {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, cell_address::xlsx_cell_vacancy_address, XlsxMutation};
    const BEFORE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-cell/🧾️wire-witness/📸️snapshot/⬅️before/🔣️.json");
    const AFTER: &str = include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-cell/🧾️wire-witness/📸️snapshot/➡️after/🔣️.json");
    const MUTATION: &str = include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-cell/🧾️wire-witness/🦠️mutation/🔣️.json");
    let mut snapshot: XlsxSnapshot = semio_framework_pack_json::from_json_str(BEFORE, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let after: XlsxSnapshot = semio_framework_pack_json::from_json_str(AFTER, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mutation: XlsxMutation = semio_framework_pack_json::from_json_str(MUTATION, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    use protocol::OpBinary;
    let encoded = mutation.encode_op().unwrap();
    let decoded = XlsxMutation::decode_op(&encoded).unwrap();
    assert_eq!(decoded, mutation);
    let mut corrupt = encoded;
    corrupt[20] ^= 1;
    assert!(XlsxMutation::decode_op(&corrupt).is_err());
    let XlsxMutation::InsertCell(leaf) = &decoded else { panic!("insertion witness") };
    assert_eq!(leaf.address, xlsx_cell_vacancy_address(&snapshot, "Sheet1", 2, 1).unwrap());
    assert!(apply_xlsx_mutation(&mut snapshot, &decoded).messages().is_empty());
    assert_eq!(snapshot, after);
    let bytes = encode_xlsx(&snapshot).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reference.worksheet_range("Sheet1").unwrap().get_value((1, 1)), Some(&Data::Float(42.0)));
}

/// 🪪️ History retains the addressed worksheet identity while editing vacancy coordinates and cell content.
#[test]
fn insertion_history_inputs_preserve_identity_and_reject_forged_namespace() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, XlsxMutation};
    use semio_framework_value::DslValue;
    const BEFORE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-cell/🧾️wire-witness/📸️snapshot/⬅️before/🔣️.json");
    const MUTATION: &str = include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-cell/🧾️wire-witness/🦠️mutation/🔣️.json");
    const ADDRESS_SCHEMA: &str = include_str!("../../🧬️mutations/🧭️cell-vacancy-address/🔣️.json");
    let mut snapshot: XlsxSnapshot = semio_framework_pack_json::from_json_str(BEFORE, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut mutation: XlsxMutation = semio_framework_pack_json::from_json_str(MUTATION, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let schema = <XlsxMutation as protocol::Mutation<XlsxSnapshot>>::input_schema(&mutation).unwrap();
    const XML_SNAPSHOT_SCHEMA: &str = include_str!("../../../../../../../../📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🔣️.json");
    let resolver = |id: &str| match id {
        "https://json.schemas.assets.semio-tech.com/s/stdio/xlsx/ecma-376/base/cell-vacancy-address.json" => Some(ADDRESS_SCHEMA),
        "https://json.schemas.assets.semio-tech.com/s/stdio/xml/1.0/base/snapshot.json" => Some(XML_SNAPSHOT_SCHEMA),
        _ => None,
    }.map(|text| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()));
    let inputs = semio_framework::mutation_input_defs(schema, &resolver).unwrap();
    let payload = <XlsxMutation as protocol::Mutation<XlsxSnapshot>>::payload_value(&mutation);
    let changes = semio_plugin::app::history_edit_acceptance::acceptance_changes(&inputs, &payload);
    assert!(changes.iter().any(|(path, _)| path == "/address/row"));
    assert!(changes.iter().any(|(path, _)| path == "/address/column"));
    assert!(changes.iter().all(|(path, _)| !path.starts_with("/address/worksheet")));
    let candidate = changes.iter().find(|(path, value)| path == "/address/row" && value.as_u64() == Some(3)).unwrap();
    let mut draft = payload;
    let DslValue::Object(ref mut fields) = draft else { panic!("insertion payload object") };
    let (_, DslValue::Object(address)) = fields.iter_mut().find(|(key, _)| key == "address").unwrap() else { panic!("insertion address object") };
    address.iter_mut().find(|(key, _)| key == "row").unwrap().1 = candidate.1.clone();
    let rebuilt = <XlsxMutation as protocol::Mutation<XlsxSnapshot>>::with_payload_value(&mutation, draft).unwrap();
    let XlsxMutation::InsertCell(original) = &mutation else { panic!("insertion witness") };
    let XlsxMutation::InsertCell(edited) = &rebuilt else { panic!("rebuilt insertion witness") };
    assert_eq!(edited.address.worksheet, original.address.worksheet);
    let mut folded = snapshot.clone();
    assert!(apply_xlsx_mutation(&mut folded, &rebuilt).messages().is_empty());
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&folded).unwrap())).unwrap();
    use calamine::Reader;
    assert_eq!(reference.worksheet_range("Sheet1").unwrap().get_value((2, 1)), Some(&calamine::Data::Float(42.0)));
    let unchanged = snapshot.clone();
    let XlsxMutation::InsertCell(leaf) = &mut mutation else { panic!("insertion witness") };
    leaf.address.worksheet.namespace_uri = "http://purl.oclc.org/ooxml/spreadsheetml/main".into();
    assert!(!apply_xlsx_mutation(&mut snapshot, &mutation).messages().is_empty());
    assert_eq!(snapshot, unchanged);
}

/// 📄️ The demo `stdio.xlsx` document — a genuinely non-trivial `XlsxSnapshot` with `SharedString`, `Number`, `Boolean`,
/// `Formula` (with a cached value) and `InlineString` cells on two sheets, plus one unmodeled XML part (`xl/styles.xml`)
/// carried verbatim in the XML authority lane. Stated in the package
/// normal form (XML parts path-ascending), so it is a fixed point of `encode_xlsx`/`decode_xlsx`. The single source of truth
/// for `📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio`/`🎒️.pack.semio` (literally this snapshot's `print_dsl`/`encode_pack`
/// output, asserted by `fixture_honesty_law`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn demo_xlsx_snapshot() -> XlsxSnapshot {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument, XmlNode};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
    const STYLES_PART: &str = "xl/styles.xml";
    const STYLES_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml";
    let workbook = XlsxWorkbook { date_1904: false,
        sheets: vec![
            XlsxSheet {
                name: "Sheet1".into(),
                cells: vec![
                    XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) },
                    XlsxCell { row: 1, col: 1, value: XlsxCellValue::SharedString(1) },
                    XlsxCell { row: 2, col: 0, value: XlsxCellValue::SharedString(2) },
                    XlsxCell { row: 2, col: 1, value: XlsxCellValue::Number(95.5) },
                    XlsxCell { row: 3, col: 0, value: XlsxCellValue::Boolean(true) },
                    XlsxCell { row: 3, col: 1, value: XlsxCellValue::Formula { expr: "SUM(B2:B2)".into(), cached: Some(Box::new(XlsxCellValue::Number(95.5))) } },
                ],
            },
            XlsxSheet { name: "Totals".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("Total Score".into()) }] },
        ],
        shared_strings: vec!["Name".into(), "Score".into(), "Alice".into()],
    };
    let mut snap = build_minimal_xlsx(workbook);
    snap.opc.content_types.set_override(STYLES_PART, STYLES_CONTENT_TYPE);
    snap.xml_parts.push(XlsxXmlPart {
        path: STYLES_PART.into(),
        content_type: STYLES_CONTENT_TYPE.into(),
        document: XmlDocument { root: Some(XmlNode::Element { name: "styleSheet".into(), attrs: vec![semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::attr("xmlns", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS)], children: Vec::new() }), ..XmlDocument::default() },
    });
    snap.xml_parts.sort_by(|left, right| left.path.cmp(&right.path));
    snap
}


#[test]
fn iso_cells_and_formula_cache_preserve_authored_values() {
    let law: serde_json::Value = serde_json::from_str(include_str!("iso-date.json")).unwrap();
    let date = |key: &str| XlsxCellValue::IsoDate(law[key].as_str().unwrap().to_owned());
    for date_1904 in [false, true] {
        let expected = XlsxWorkbook {
            date_1904,
            sheets: vec![XlsxSheet { name: "Dates".into(), cells: vec![
                cell(1, 0, date("date")), cell(2, 0, date("datetime")), cell(3, 0, date("time")),
                cell(4, 0, date("invalid")), cell(5, 0, date("offset")),
                cell(6, 0, XlsxCellValue::Formula { expr: "NOW()".into(), cached: Some(Box::new(date("datetime"))) }),
            ] }],
            shared_strings: vec![],
        };
        let snapshot = build_minimal_xlsx(expected.clone());
        assert_eq!(snapshot.project_workbook().unwrap(), expected);
        let reopened = decode_xlsx(&encode_xlsx(&snapshot).unwrap()).unwrap();
        assert_eq!(reopened.project_workbook().unwrap(), expected);
        let path = reopened.worksheet_part_paths().remove(0);
        let xml = reopened.part_text(&path).unwrap();
        assert_eq!(xml.matches("t=\"d\"").count(), 6);
        for key in ["date", "datetime", "time", "invalid", "offset"] {
            assert!(xml.contains(law[key].as_str().unwrap()));
        }
    }
}
