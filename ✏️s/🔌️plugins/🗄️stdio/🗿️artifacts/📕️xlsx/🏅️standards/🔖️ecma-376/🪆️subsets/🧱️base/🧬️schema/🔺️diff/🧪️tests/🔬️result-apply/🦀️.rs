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
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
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

#[semio_framework_async_macros::async_test]
async fn existing_relationship_owner_edits_preserve_unrelated_authority() {
    use semio_s_artifact_stdio_zip::opc::diff::{OpcDiff, OpcOwnerPatch, OpcOwnersDelta, OpcRelationshipInsertion, OpcRelationshipPatch, OpcRelationshipRelocation, OpcRelationshipRemoval, OpcRelationshipsDelta};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("relationships.json")).unwrap();
    let owner = fixture["owner"].as_str().unwrap();
    let unaffected = fixture["unaffectedOwner"].as_str().unwrap();
    let mut before = XlsxSnapshot::default();
    let rows = fixture["base"].as_array().unwrap().iter().map(fixture_relationship).collect();
    before.opc.relationships.replace_owner(owner.into(), rows);
    let blob = "xl/media/untouched.bin";
    before.opc.set_part(blob, "application/octet-stream", vec![17, 26, 42]);
    before.validate_authority().unwrap();

    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let kind = case["kind"].as_str().unwrap();
        let index = |field: &str| usize::try_from(case[field].as_u64().unwrap()).unwrap();
        let authored = || case["target"].as_str().unwrap().to_string();
        let mut delta = OpcRelationshipsDelta::default();
        match kind {
            "insert" => delta.inserted.push(OpcRelationshipInsertion { index: index("index"), row: fixture_relationship(case) }),
            "remove" => delta.removed.push(OpcRelationshipRemoval { id: id.into(), index: index("index") }),
            "move" => delta.moved.push(OpcRelationshipRelocation { id: id.into(), from: index("from"), to: index("to") }),
            "modify" => delta = OpcRelationshipsDelta::modification(id, OpcRelationshipPatch { target: Some(authored()), ..Default::default() }),
            _ => panic!("unknown relationship fixture"),
        }
        let owners = OpcOwnersDelta::modification(owner, OpcOwnerPatch { relationships: delta });
        let diff = XlsxDiff { opc: Some(OpcDiff { relationships: Some(owners), ..Default::default() }), ..Default::default() };
        let mut all_fields = diff.clone();
        all_fields.opc.as_mut().unwrap().comment = Some(before.opc.comment.clone());
        let generic = protocol::apply_diff_cold(&all_fields, &before);
        let mut actual = before.clone();
        let bytes = actual.opc.part(blob).unwrap().bytes.as_ptr();
        let xml = actual.xml_parts.as_ptr();
        let other = actual.opc.relationships.relationships(unaffected).unwrap().as_ptr();
        let original = actual.opc.relationships.relationships(owner).unwrap().as_ptr();
        if let Some(code) = case["error"].as_str() {
            let error = protocol::apply_diff_cold_into(&diff, &mut actual).unwrap_err();
            assert_eq!(error.code, code);
            let generic_error = generic.unwrap_err();
            assert_eq!(error.code, generic_error.code);
            assert_eq!(error.target, generic_error.target);
            assert_eq!(&error.target[..5], ["opc", "relationships", "modified", "0", "relationships"]);
            assert_eq!(actual, before);
            assert_eq!(actual.opc.relationships.relationships(owner).unwrap().as_ptr(), original);
            continue;
        }
        let part = actual.xml_part("xl/workbook.xml").unwrap();
        let invalid = XlsxDiff {
            xml_parts: Some(XlsxXmlPartsDelta::modification(part.path.clone(), XlsxXmlPartDiff { content_type: Some("application/xml".into()), document: None })),
            ..diff.clone()
        };
        assert_eq!(protocol::apply_diff_cold_into(&invalid, &mut actual).unwrap_err().code, "mutation.apply.invalid-snapshot");
        assert_eq!(actual, before);
        assert_eq!(actual.opc.relationships.relationships(owner).unwrap().as_ptr(), original);

        protocol::apply_diff_cold_into(&diff, &mut actual).unwrap();
        assert_eq!(actual, generic.unwrap());
        let rows = actual.opc.relationships.relationships(owner).unwrap();
        let expected = case["expected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), expected);
        if let Some(target) = case["target"].as_str() { assert_eq!(rows.iter().find(|row| row.id == id).unwrap().target, target); }
        assert_eq!(actual.opc.relationships.relationships(unaffected).unwrap().as_ptr(), other);
        assert_eq!(actual.xml_parts.as_ptr(), xml);
        assert_eq!(actual.opc.part(blob).unwrap().bytes.as_ptr(), bytes);

        let after = actual.clone();
        let undo = protocol::command::ColdDiffAlgebra::inverse(&diff, &before);
        protocol::apply_diff_cold_into(&undo, &mut actual).unwrap();
        assert_eq!(actual, before);
        protocol::apply_diff_cold_into(&diff, &mut actual).unwrap();
        assert_eq!(actual, after);
    }
}

fn fixture_relationship(row: &serde_json::Value) -> semio_s_artifact_stdio_zip::opc::OpcRelationship {
    use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};
    OpcRelationship {
        id: row["id"].as_str().unwrap().into(),
        rel_type: row["type"].as_str().unwrap().into(),
        target: row["target"].as_str().unwrap().into(),
        target_mode: if row["external"].as_bool().unwrap() { OpcTargetMode::External } else { OpcTargetMode::Internal },
    }
}

#[semio_framework_async_macros::async_test]
async fn relationship_owner_lifecycle_preserves_binary_parts() {
    use semio_s_artifact_stdio_zip::opc::diff::{OpcDiff, OpcOwnerRow, OpcOwnersDelta};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("relationships.json")).unwrap();
    let lifecycle = &fixture["ownerLifecycle"];
    let owner = lifecycle["owner"].as_str().unwrap();
    let expected_change = usize::try_from(lifecycle["expectedOwnerCountChange"].as_u64().unwrap()).unwrap();
    let mut original = XlsxSnapshot::default();
    let binary = "xl/media/untouched.bin";
    original.opc.set_part(binary, "application/octet-stream", vec![17, 26, 42]);
    let owners = &original.opc.relationships;
    assert!(owners.relationships(owner).is_none());
    let insert_at = owners.groups().take_while(|(name, _)| name.as_str() < owner).count();
    let diff = XlsxDiff { opc: Some(OpcDiff {
        relationships: Some(OpcOwnersDelta::insertion(insert_at, OpcOwnerRow {
            owner: owner.to_string(), relationships: vec![fixture_relationship(&lifecycle["row"])],
        })),
        ..Default::default()
    }), ..Default::default() };
    let mut applied = original.clone();
    let untouched = applied.opc.part(binary).unwrap().bytes.as_ptr();
    protocol::apply_diff_cold_into(&diff, &mut applied).unwrap();
    assert_eq!(applied.opc.relationships.owner_count(), owners.owner_count() + expected_change);
    assert_eq!(applied.opc.relationships.groups().nth(insert_at).unwrap().0.as_str(), owner);
    assert_eq!(applied.opc.part(binary).unwrap().bytes.as_ptr(), untouched);

    let remove_owner = protocol::command::ColdDiffAlgebra::inverse(&diff, &original);
    protocol::apply_diff_cold_into(&remove_owner, &mut applied).unwrap();
    assert_eq!(applied, original);
    assert_eq!(applied.opc.part(binary).unwrap().bytes.as_ptr(), untouched);
}


#[test]
fn a_document_part_projection_refuses_mixed_changes() {
    use semio_s_artifact_stdio_xml::schema::diff::XmlDiff;

    let path = "xl/workbook.xml";
    let mut diff = XlsxDiff {
        xml_parts: Some(XlsxXmlPartsDelta::modification(path.to_owned(), XlsxXmlPartDiff {
            content_type: None, document: Some(XmlDiff::default()),
        })),
        ..Default::default()
    };
    let (selected, document) = diff.single_xml_part_document().unwrap();
    let row = &diff.xml_parts.as_ref().unwrap().modified[0];
    assert_eq!(selected, path);
    assert!(std::ptr::eq(document, row.patch.document.as_ref().unwrap()));

    diff.opc = Some(Default::default());
    assert!(diff.single_xml_part_document().is_none());
    diff.opc = None;
    let parts = diff.xml_parts.as_mut().unwrap();
    parts.modified.push(parts.modified[0].clone());
    assert!(diff.single_xml_part_document().is_none());
    let parts = diff.xml_parts.as_mut().unwrap();
    parts.modified.pop();
    parts.modified[0].patch.content_type = Some("application/xml".into());
    assert!(diff.single_xml_part_document().is_none());
    let parts = diff.xml_parts.as_mut().unwrap();
    parts.modified[0].patch = XlsxXmlPartDiff::default();
    assert!(diff.single_xml_part_document().is_none());
}
