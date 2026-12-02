use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::*;
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

#[semio_framework_async_macros::async_test]
async fn sparse_document_staging_preserves_patch_order_and_rolls_back() {
    use semio_s_artifact_stdio_xml::schema::diff::{XmlDiff, XmlElementDiff, XmlNodeDiff};
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    use semio_s_artifact_stdio_xml::{XmlSnapshot, STDIO_XML_DOCUMENT_SCHEMA};
    let base = XlsxSnapshot::default();
    let part = base.xml_part("xl/workbook.xml").unwrap();
    let first = XmlDiff { root: Some(XmlNodeDiff::Element(XmlElementDiff::default())), ..Default::default() };
    let second = XmlDiff { epilog: Some(vec![XmlNode::Comment { text: "after".into() }]), ..Default::default() };
    let document = XmlSnapshot { schema: STDIO_XML_DOCUMENT_SCHEMA.into(), doc: part.document.clone() };
    let expected = protocol::apply_diff_cold(&second, &protocol::apply_diff_cold(&first, &document).unwrap()).unwrap();
    let modifications = vec![first, second].into_iter().map(|document| XlsxXmlPartModification { id: part.path.clone(), patch: XlsxXmlPartDiff { content_type: None, document: Some(document) } }).collect();
    let diff = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified: modifications, ..Default::default() }), ..Default::default() };
    let mut actual = base.clone();
    protocol::apply_diff_cold_into(&diff, &mut actual).unwrap();
    assert_eq!(actual.xml_part(&part.path).unwrap().document, expected.doc);
    assert_eq!(base.xml_part(&part.path).unwrap().document, document.doc);
    let undo = protocol::command::ColdDiffAlgebra::inverse(&diff, &base);
    assert_eq!(protocol::apply_diff_cold(&undo, &actual).unwrap(), base);
    let mut invalid = diff.clone();
    invalid.xml_parts.as_mut().unwrap().modified[1].patch.document = Some(XmlDiff { root: Some(XmlNodeDiff::Text { text: Some("wrong kind".into()) }), ..Default::default() });
    let mut unchanged = base.clone();
    let error = protocol::apply_diff_cold_into(&invalid, &mut unchanged).unwrap_err();
    assert_eq!(error.code, "mutation.apply.kind-mismatch");
    assert_eq!(&error.target[..3], ["xmlParts", "modified", "1"]);
    assert_eq!(unchanged, base);
}

#[semio_framework_async_macros::async_test]
async fn rejects_missing_part_target_without_mutating_base() {
    let base = XlsxSnapshot::default();
    let diff = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified: vec![XlsxXmlPartModification { id: "xl/worksheets/missing.xml".into(), patch: XlsxXmlPartDiff::default() }], ..Default::default() }), ..Default::default() };
    let result = protocol::apply_diff_cold(&diff, &base);
    assert_eq!(result.unwrap_err().code, "mutation.apply.missing-target");
    assert_eq!(base, XlsxSnapshot::default());
    let mut owned = base.clone();
    let part = base.xml_part("xl/workbook.xml").unwrap();
    let opc = owned.opc.content_types.resolve(&part.path).unwrap().as_ptr();
    let content_type = "application/xml".to_string();
    assert_ne!(part.content_type, content_type);
    let incompatible = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta::modification(part.path.clone(), XlsxXmlPartDiff { content_type: Some(content_type), document: None })), ..Default::default() };
    assert_eq!(protocol::apply_diff_cold_into(&incompatible, &mut owned).unwrap_err().code, "mutation.apply.invalid-snapshot");
    assert_eq!(owned, base);
    assert_eq!(owned.opc.content_types.resolve(&part.path).unwrap().as_ptr(), opc);
    use semio_s_artifact_stdio_xml::schema::diff::{XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff};
    let patch = XmlDiff { root: Some(XmlNodeDiff::Element(XmlElementDiff {
        children: Some(XmlChildrenDiff { removed: vec![999], ..Default::default() }), ..Default::default()
    })), ..Default::default() };
    let invalid_document = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta::modification(part.path.clone(), XlsxXmlPartDiff { content_type: Some("application/xml".into()), document: Some(patch) })), ..Default::default() };
    let error = protocol::apply_diff_cold_into(&invalid_document, &mut owned).unwrap_err();
    assert_eq!(&error.target[..3], ["xmlParts", "modified", "0"]);
    assert_eq!(owned, base);
    let part_list = owned.xml_parts.as_ptr();
    let shared = owned.xml_part("xl/sharedStrings.xml").unwrap().document.root.as_ref().unwrap();
    let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { name, .. } = shared else { panic!("shared strings root"); };
    let untouched = name.as_ptr();
    let patch = XmlDiff { root: Some(XmlNodeDiff::Element(XmlElementDiff::default())), ..Default::default() };
    let valid_document = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta::modification(part.path.clone(), XlsxXmlPartDiff { content_type: None, document: Some(patch) })), ..Default::default() };
    protocol::apply_diff_cold_into(&valid_document, &mut owned).unwrap();
    assert_eq!(owned, base);
    assert_eq!(owned.xml_parts.as_ptr(), part_list);
    let shared = owned.xml_part("xl/sharedStrings.xml").unwrap().document.root.as_ref().unwrap();
    let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { name, .. } = shared else { panic!("shared strings root"); };
    assert_eq!(name.as_ptr(), untouched);
}

#[semio_framework_async_macros::async_test]
async fn authority_validation_rejects_the_same_malformed_cells_as_projection() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
    let path = snapshot.worksheet_part_paths().into_iter().next().unwrap();
    let namespace = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS;
    snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&format!("<worksheet xmlns=\"{namespace}\"><sheetData><row r=\"1\"><c r=\"A1\"><v>invalid</v></c><c r=\"A2\"><v>12</v></c></row></sheetData></worksheet>")).unwrap();
    let projected_error = snapshot.project_workbook().unwrap_err().to_string();
    assert!(projected_error.contains("does not belong to row 1"));
    assert_eq!(snapshot.validate_authority().unwrap_err().to_string(), projected_error);
    snapshot.xml_part_mut("xl/sharedStrings.xml").unwrap().document = xml_document_from_text(&format!("<sst xmlns=\"{namespace}\"><si><r><t>Grüße</t></r><r><t>甲</t></r><rPh sb=\"0\" eb=\"1\"><t>hidden</t></rPh></si></sst>")).unwrap();
    let shared_cell = |index| xml_document_from_text(&format!("<worksheet xmlns=\"{namespace}\"><sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>{index}</v></c></row></sheetData></worksheet>")).unwrap();
    snapshot.xml_part_mut(&path).unwrap().document = shared_cell(0);
    assert_eq!(snapshot.project_workbook().unwrap().shared_strings, ["Grüße甲"]);
    snapshot.validate_authority().unwrap();
    snapshot.xml_part_mut(&path).unwrap().document = shared_cell(1);
    let projected_error = snapshot.project_workbook().unwrap_err().to_string();
    assert!(projected_error.contains("shared-string index 1 out of range (1 entries)"));
    assert_eq!(snapshot.validate_authority().unwrap_err().to_string(), projected_error);
}
