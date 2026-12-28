//! 🧪 Worksheet insertion package and source selection laws.

use super::*;

#[test]
fn worksheet_append_shape_requires_the_four_exact_package_lanes() {
    use semio_s_artifact_stdio_xml::schema::diff::{XmlChildModified, XmlNodeDiff};
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-append-shape.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    for case in fixture {
        let mut diff = outcome.diff().clone();
        let package = diff.opc.as_mut().unwrap();
        let types = package.content_types.as_mut().unwrap();
        let overrides = types.overrides.as_mut().unwrap();
        let relationships = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships;
        let xml_parts = diff.xml_parts.as_mut().unwrap();
        let part = &mut xml_parts.modified[0].patch;
        let document = part.document.as_mut().unwrap();
        let XmlNodeDiff::Element(root) = document.root.as_mut().unwrap() else { panic!("root children") };
        let workbook = root.children.as_mut().unwrap();
        let XmlNodeDiff::Element(sheets) = &mut workbook.modified[0].diff else { panic!("sheet list children") };
        let list = sheets.children.as_mut().unwrap();
        match case["change"].as_str().unwrap() {
            "none" => {},
            "metadata" => workbook.modified.push(XmlChildModified { index: 42, diff: XmlNodeDiff::Element(Default::default()) }),
            "comment" => package.comment = Some("unrelated".into()),
            "opaquePart" => package.parts = Some(Default::default()),
            "defaultType" => types.defaults = Some(Default::default()),
            "extraOverride" => { let row = overrides.inserted[0].clone(); overrides.inserted.push(row); },
            "secondRelationship" => { let row = relationships.inserted[0].clone(); relationships.inserted.push(row); },
            "extraXmlPart" => { let row = xml_parts.inserted[0].clone(); xml_parts.inserted.push(row); },
            "partContentType" => part.content_type = Some("application/xml".into()),
            "prolog" => document.prolog = Some(Vec::new()),
            "workbookChildAdd" => workbook.added.push(list.added[0].clone()),
            "sheetsChildRemoval" => list.removed.push(0),
            "secondSheet" => { let node = list.added[0].clone(); list.added.push(node); },
            "external" => relationships.inserted[0].row.target_mode = semio_s_artifact_stdio_zip::opc::OpcTargetMode::External,
            "foreignType" => relationships.inserted[0].row.rel_type = "urn:other/worksheet".into(),
            "textEntry" => list.added[0].item = XmlNode::Text { text: "unrelated".into() },
            change => panic!("unknown shape case {change}"),
        }
        let candidate = diff.worksheet_insert_shape();
        assert_eq!(candidate.is_some(), case["expected"].as_bool().unwrap(), "{case}");
        if let Some(candidate) = candidate {
            assert_eq!(candidate.workbook_part, candidate.relationship_owner);
            assert_eq!(candidate.entry.index, 1);
            assert_eq!(candidate.part.row.path, "xl/worksheets/sheet2.xml");
            assert_eq!(candidate.relationship.row.target, "worksheets/sheet2.xml");
            assert_eq!(candidate.override_entry.row.name, "/xl/worksheets/sheet2.xml");
        }
    }
}

#[test]
fn worksheet_append_links_match_exact_paths_in_bounded_turns() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetInsertLinkCursor;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-insert-link.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    for case in fixture {
        let mut diff = outcome.diff().clone();
        let package = diff.opc.as_mut().unwrap();
        let owner = &mut package.relationships.as_mut().unwrap().modified[0];
        let override_name = &mut package.content_types.as_mut().unwrap().overrides.as_mut().unwrap().inserted[0].row.name;
        let xml_parts = diff.xml_parts.as_mut().unwrap();
        let part_path = &mut xml_parts.inserted[0].row.path;
        let workbook_path = &mut xml_parts.modified[0].id;
        let target = &mut owner.patch.relationships.inserted[0].row.target;
        let change = case["change"].as_str().unwrap();
        match change {
            "none" => {},
            "owner" => owner.id.push_str(".other"),
            "absoluteTarget" => target.insert(0, '/'),
            "dotTarget" => target.insert_str(0, "./"),
            "zeroOrdinal" => *target = "worksheets/sheet02.xml".into(),
            "partPath" => part_path.push_str(".other"),
            "overrideName" => *override_name = part_path.clone(),
            "rootWorkbook" | "longParent" => {
                let parent = if change == "rootWorkbook" { String::new() } else { format!("{}/", "é".repeat(4096)) };
                *workbook_path = format!("{parent}workbook.xml");
                owner.id.clone_from(workbook_path);
                *part_path = format!("{parent}{target}");
                *override_name = format!("/{part_path}");
            }
            _ => panic!("unknown link case {change}"),
        }
        let expected = case["ordinal"].as_u64().map(|value| value as usize);
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetInsertLinkCursor::default();
            assert_eq!(cursor.advance(&diff, 0), Ok((0, None)));
            let actual = (0..100_000).find_map(|_| match cursor.advance(&diff, grant) {
                Ok((used, selected)) => {
                    assert!(used <= grant);
                    selected.map(Some)
                }
                Err(_) => Some(None),
            }).expect("link validation did not settle");
            assert_eq!(actual, expected, "{case}");
            if let Some(ordinal) = actual {
                assert_eq!(cursor.advance(&diff, 0), Ok((0, Some(ordinal))));
                assert!(cursor.advance(&diff.clone(), grant).is_err());
            }
        }
    }
}

#[test]
fn worksheet_append_inventory_refuses_stale_or_occupied_package_rows() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetInsertInventoryCursor;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-insert-inventory.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    for case in fixture {
        let mut original = before.clone();
        let mut diff = outcome.diff().clone();
        let workbook_path = "xl/workbook.xml";
        let mut workbook_part = original.xml_parts.iter().position(|part| part.path == workbook_path).unwrap();
        let package = diff.opc.as_mut().unwrap();
        let override_entry = &mut package.content_types.as_mut().unwrap().overrides.as_mut().unwrap().inserted[0];
        let relationship = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships.inserted[0];
        let part = &mut diff.xml_parts.as_mut().unwrap().inserted[0];
        match case["change"].as_str().unwrap() {
            "none" => { part.index = case["partIndex"].as_u64().unwrap() as usize; },
            "wrongWorkbook" => workbook_part = original.xml_parts.iter().position(|part| part.path != workbook_path).unwrap(),
            "occupiedId" => relationship.row.id.clone_from(&original.opc.relationships_for(workbook_path)[0].id),
            "relationshipIndex" => relationship.index = usize::MAX,
            "partIndex" => part.index = usize::MAX,
            "overrideIndex" => override_entry.index = usize::MAX,
            "opaqueAlias" => { original.opc.set_part(&part.row.path.to_ascii_uppercase(), "application/octet-stream", vec![42]); },
            "overrideAlias" => { original.opc.content_types.set_override(&part.row.path.to_ascii_uppercase(), "application/octet-stream"); },
            change => panic!("unknown inventory case {change}"),
        }
        let expected = case["expected"].as_bool().unwrap();
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetInsertInventoryCursor::default();
            assert_eq!(cursor.advance(&original, workbook_part, &diff, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| match cursor.advance(&original, workbook_part, &diff, grant) {
                Ok((used, selected)) => {
                    assert!(used <= grant);
                    selected.map(Some)
                }
                Err(_) => Some(None),
            }).expect("inventory validation did not settle");
            assert_eq!(actual.is_some(), expected, "{case}");
            if let Some(inventory) = actual {
                assert_eq!(inventory.workbook_part, workbook_part);
                assert_eq!(inventory.part_ordinal, case["partOrdinal"].as_u64().unwrap() as usize);
                assert_eq!(inventory.part_insert_index, case["partIndex"].as_u64().unwrap() as usize);
                assert_eq!(original.opc.relationships.as_rows()[inventory.relationship_owner].0, workbook_path);
                assert!(cursor.advance(&original.clone(), workbook_part, &diff, grant).is_err());
            }
        }
    }
}


#[test]
fn worksheet_append_location_resolves_the_original_sheet_list_and_physical_end() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetAppendLocationCursor;
    use semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-append-location.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    for case in fixture {
        let mut diff = outcome.diff().clone();
        let mut root = before.xml_part("xl/workbook.xml").unwrap().document.root.clone().unwrap();
        let XmlNode::Element { name, attrs, children } = &mut root else { panic!("workbook element") };
        let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
        let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap() else { panic!("workbook diff") };
        let modifier = &mut workbook.children.as_mut().unwrap().modified[0];
        let XmlNodeDiff::Element(sheets) = &mut modifier.diff else { panic!("sheet list diff") };
        let entry = &mut sheets.children.as_mut().unwrap().added[0];
        let XmlNode::Element { name: sheets_name, attrs: sheets_attrs, children: sheets_children } = &mut children[modifier.index] else { panic!("sheets element") };
        match case["change"].as_str().unwrap() {
            "none" => {},
            "prefixedWorkbook" => {
                *name = "m:workbook".into();
                attrs.push(XmlAttr { name: "xmlns:m".into(), value: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".into() });
            },
            "wrongRoot" => *name = "book".into(),
            "unboundRoot" => *name = "unbound:workbook".into(),
            "foreignContainer" => {
                *sheets_name = "ext:sheets".into();
                sheets_attrs.push(XmlAttr { name: "xmlns:ext".into(), value: "urn:foreign".into() });
            },
            "wrongChild" => modifier.index = usize::MAX,
            "insertBeforeLast" => entry.index = 0,
            "staleTrailingComment" | "afterTrailingComment" => {
                sheets_children.push(XmlNode::Comment { text: "retained comment".into() });
                if case["change"] == "afterTrailingComment" { entry.index += 1; }
            }
            change => panic!("unknown workbook location case {change}"),
        }
        let expected = case["expected"].as_bool().unwrap();
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetAppendLocationCursor::default();
            assert_eq!(cursor.advance(&root, &diff, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| match cursor.advance(&root, &diff, grant) {
                Ok((used, selected)) => {
                    assert!(used <= grant);
                    selected.map(Some)
                },
                Err(_) => Some(None),
            }).expect("workbook location did not settle");
            assert_eq!(actual.is_some(), expected, "{case}");
            if let Some(location) = actual {
                let shape = diff.worksheet_insert_shape().unwrap();
                assert_eq!(location.sheets_child, shape.sheets_child);
                assert_eq!(location.entry_index, shape.entry.index);
                assert_eq!(location.namespace, "http://schemas.openxmlformats.org/spreadsheetml/2006/main");
                assert!(cursor.advance(&root.clone(), &diff, grant).is_err());
            }
        }
    }
}

#[test]
fn worksheet_append_entry_authenticates_the_blank_document_and_its_identity() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetAppendEntryCursor;
    use semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-append-entry.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    let root = before.xml_part("xl/workbook.xml").unwrap().document.root.as_ref().unwrap();
    for case in fixture {
        let mut diff = outcome.diff().clone();
        let package = diff.opc.as_mut().unwrap();
        let relationship = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships.inserted[0].row;
        let xml_parts = diff.xml_parts.as_mut().unwrap();
        let XmlNode::Element { attrs: part_namespace, children: data, .. } = xml_parts.inserted[0].row.document.root.as_mut().unwrap() else { panic!("worksheet part") };
        let XmlNodeDiff::Element(workbook) = xml_parts.modified[0].patch.document.as_mut().unwrap().root.as_mut().unwrap() else { panic!("workbook diff") };
        let XmlNodeDiff::Element(sheets) = &mut workbook.children.as_mut().unwrap().modified[0].diff else { panic!("sheet list diff") };
        let XmlNode::Element { name, attrs, .. } = &mut sheets.children.as_mut().unwrap().added[0].item else { panic!("new entry") };
        let change = case["change"].as_str().unwrap();
        match change {
            "none" => {},
            "badName" => attrs[0].value = "A/B".into(),
            "wideUtf16" => attrs[0].value = "😀".repeat(16),
            "blankName" => attrs[0].value = "  ".into(),
            "nonemptyPart" => data.push(XmlNode::Comment { text: "authored content".into() }),
            "wrongRelationshipId" => attrs[3].value.push_str("0"),
            "wrongRelationshipNamespace" => attrs[2].value = "urn:wrong".into(),
            "wrongRelationshipOrdinal" => { relationship.id = "rId02".into(); attrs[3].value.clone_from(&relationship.id); },
            "zeroSheetId" => attrs[1].value = "0".into(),
            "largeSheetId" => attrs[1].value = "4294967296".into(),
            "wrongEntryPrefix" => *name = "ext:sheet".into(),
            "wrongPartNamespace" => part_namespace[0].value = "http://purl.oclc.org/ooxml/spreadsheetml/main".into(),
            _ => panic!("unknown worksheet entry case {change}"),
        }
        let expected = case["expected"].as_bool().unwrap();
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetAppendEntryCursor::default();
            assert_eq!(cursor.advance(root, &diff, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| match cursor.advance(root, &diff, grant) {
                Ok((used, selected)) => {
                    assert!(used <= grant);
                    selected.map(Some)
                },
                Err(_) => Some(None),
            }).expect("worksheet entry did not settle");
            assert_eq!(actual.is_some(), expected, "{case}");
            if let Some(entry) = actual {
                assert_eq!(entry.sheet_id, 2);
                assert!(entry.relationship_ordinal > 0);
                assert!(cursor.advance(root, &diff.clone(), grant).is_err());
            }
        }
    }
}

#[test]
fn worksheet_append_roster_checks_ascii_titles_and_existing_sheet_ids_with_bounded_work() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetAppendRosterCursor;
    use semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-append-roster.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    for case in fixture {
        let mut diff = outcome.diff().clone();
        let mut root = before.xml_part("xl/workbook.xml").unwrap().document.root.clone().unwrap();
        let XmlNode::Element { children, .. } = &mut root else { panic!("workbook element") };
        let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
        let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap() else { panic!("workbook diff") };
        let modifier = &mut workbook.children.as_mut().unwrap().modified[0];
        let XmlNodeDiff::Element(sheets) = &mut modifier.diff else { panic!("sheet list diff") };
        let added = &mut sheets.children.as_mut().unwrap().added[0];
        let XmlNode::Element { attrs: added_attrs, .. } = &mut added.item else { panic!("new entry") };
        let XmlNode::Element { children: existing, .. } = &mut children[modifier.index] else { panic!("sheet list") };
        let XmlNode::Element { name, attrs, .. } = &mut existing[0] else { panic!("existing sheet") };
        match case["change"].as_str().unwrap() {
            "none" => {},
            "duplicateName" => attrs.iter_mut().find(|attr| attr.name == "name").unwrap().value = "nEW".into(),
            "unicodeFoldDuplicate" => {
                attrs.iter_mut().find(|attr| attr.name == "name").unwrap().value = "K3".into();
                added_attrs[0].value = "K3".into();
            },
            "contextualSigmaPeer" => attrs.iter_mut().find(|attr| attr.name == "name").unwrap().value = "ΟΣ".into(),
            "duplicateSheetId" => attrs.iter_mut().find(|attr| attr.name == "sheetId").unwrap().value = "02".into(),
            "invalidSheetId" => attrs.iter_mut().find(|attr| attr.name == "sheetId").unwrap().value = "-1".into(),
            "prefixedPeer" => {
                *name = "m:sheet".into();
                attrs.push(XmlAttr { name: "xmlns:m".into(), value: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".into() });
            },
            "lastComment" => {
                existing.push(XmlNode::Comment { text: "retained comment".into() });
                added.index += 1;
            },
            "nonAsciiTitle" => added_attrs[0].value = "Über".into(),
            change => panic!("unknown workbook roster case {change}"),
        }
        let expected = case["expected"].as_bool().unwrap();
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetAppendRosterCursor::default();
            assert_eq!(cursor.advance(&root, &diff, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| match cursor.advance(&root, &diff, grant) {
                Ok((used, selected)) => {
                    assert!(used <= grant);
                    selected.map(Some)
                },
                Err(_) => Some(None),
            }).expect("worksheet roster did not settle");
            assert_eq!(actual.is_some(), expected, "{case}");
            if let Some(roster) = actual {
                assert_eq!(roster.sheet_count, 1);
                assert_eq!(roster.last_sheet_child, Some(0));
                assert!(cursor.advance(&root.clone(), &diff, grant).is_err());
            }
        }
    }
}

#[test]
fn worksheet_append_metadata_matches_the_cold_sparse_metadata_edits() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetAppendMetadataCursor;
    use semio_s_artifact_stdio_xml::schema::diff::{XmlChildModified, XmlNodeDiff};
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-append-metadata-match.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let element = |name: &str, attrs, children| XmlNode::Element { name: name.into(), attrs, children };
    let view = |tab: &str, first: &str| element("workbookView", vec![
        XmlAttr { name: "activeTab".into(), value: tab.into() },
        XmlAttr { name: "firstSheet".into(), value: first.into() },
    ], Vec::new());
    for case in fixture {
        let change = case["change"].as_str().unwrap();
        let mut original = before.clone();
        let root = original.xml_part_mut("xl/workbook.xml").unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
        if change != "none" {
            children.push(element("bookViews", Vec::new(), vec![view("0", "+009"), view("0007", "0")]));
            children.push(element("bookViews", Vec::new(), vec![view("2", "0")]));
        }
        let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&original, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
        let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &original).admit() else { panic!("worksheet slot was refused") };
        let mut diff = outcome.diff().clone();
        let root = original.xml_part_mut("xl/workbook.xml").unwrap().document.root.as_mut().unwrap();
        let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
        let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap() else { panic!("workbook diff") };
        let modified = &mut workbook.children.as_mut().unwrap().modified;
        match change {
            "none" | "multiView" => {},
            "missingContainer" => { modified.pop(); },
            "unrelatedContainer" => modified.push(XmlChildModified { index: usize::MAX, diff: XmlNodeDiff::Element(Default::default()) }),
            "invalidOriginal" => {
                let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
                let XmlNode::Element { children: views, .. } = &mut children[modified[1].index] else { panic!("workbook views") };
                let XmlNode::Element { attrs, .. } = &mut views[0] else { panic!("view") };
                attrs[1].value = "-1".into();
            },
            _ => {
                let XmlNodeDiff::Element(views) = &mut modified[1].diff else { panic!("views diff") };
                let item = &mut views.children.as_mut().unwrap().modified[0];
                let XmlNodeDiff::Element(view) = &mut item.diff else { panic!("view diff") };
                let attributes = view.attributes.as_mut().unwrap();
                match change {
                    "missingField" => { attributes.modified.pop(); },
                    "wrongValue" => attributes.modified[0].value = "+0011".into(),
                    "wrongSpelling" => attributes.modified[0].value = "+010".into(),
                    "wrongOrder" => attributes.order.swap(0, 1),
                    "addedAttr" => attributes.added.push(XmlAttr { name: "unrelated".into(), value: "x".into() }),
                    "relocatedItem" => item.index = usize::MAX,
                    _ => panic!("unknown workbook metadata case {change}"),
                }
            }
        }
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetAppendMetadataCursor::default();
            let namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
            assert_eq!(cursor.advance(root, namespace, 1, &diff, 0), Ok((0, false)));
            let actual = (0..4096).find_map(|_| match cursor.advance(root, namespace, 1, &diff, grant) {
                Ok((used, ready)) => {
                    assert!(used <= grant);
                    ready.then_some(true)
                },
                Err(_) => Some(false),
            }).expect("workbook metadata did not settle");
            assert_eq!(actual, case["expected"].as_bool().unwrap(), "{case}");
        }
    }
}

#[test]
fn worksheet_append_structural_proof_binds_one_workbook_and_candidate() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetAppendStructuralCursor;
    use semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🔺️diff/worksheet-append-preflight.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    for case in fixture {
        let mut original = before.clone();
        let mut diff = outcome.diff().clone();
        let workbook_part = original.xml_parts.iter().position(|part| part.path == "xl/workbook.xml").unwrap();
        let change = case["change"].as_str().unwrap();
        match change {
            "append" => {},
            "relocatedEntry" | "duplicateTitle" => {
                let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
                let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap() else { panic!("workbook diff") };
                let XmlNodeDiff::Element(sheets) = &mut workbook.children.as_mut().unwrap().modified[0].diff else { panic!("sheets diff") };
                let entry = &mut sheets.children.as_mut().unwrap().added[0];
                if change == "relocatedEntry" {
                    entry.index = 0;
                } else {
                    let XmlNode::Element { attrs, .. } = &mut entry.item else { panic!("sheet entry") };
                    attrs[0].value = "ORIGINAL".into();
                }
            },
            "occupiedPath" => { original.opc.set_part("XL/WORKSHEETS/SHEET2.XML", "application/octet-stream", vec![42]); },
            "staleMetadata" => {
                let XmlNode::Element { children, .. } = original.xml_parts[workbook_part].document.root.as_mut().unwrap()
                    else { panic!("original workbook") };
                children.push(XmlNode::Element { name: "bookViews".into(), attrs: Vec::new(), children: vec![
                    XmlNode::Element { name: "workbookView".into(), attrs: vec![XmlAttr { name: "activeTab".into(), value: "0007".into() }], children: Vec::new() },
                ] });
            },
            _ => panic!("unknown structural proof case {change}"),
        }
        let expected = case["expected"].as_bool().unwrap();
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetAppendStructuralCursor::default();
            assert_eq!(cursor.advance(&original, workbook_part, &diff, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| match cursor.advance(&original, workbook_part, &diff, grant) {
                Ok((used, selected)) => {
                    assert!(used <= grant);
                    selected.map(Some)
                },
                Err(_) => Some(None),
            }).expect("worksheet structural proof did not settle");
            assert_eq!(actual.is_some(), expected, "{case}");
            if let Some(proof) = actual {
                assert!(proof.matches(&original, workbook_part, &diff));
                assert!(!proof.matches(&original, workbook_part, &diff.clone()));
                assert!(!proof.matches(&original.clone(), workbook_part, &diff));
                assert_eq!(proof.inventory().part_ordinal, 2);
                assert_eq!(proof.roster().sheet_count, 1);
            }
        }
    }
}

/// 🧪 Keeps unrelated worksheet and binary content resident through ordinary named worksheet insertion.
#[test]
fn worksheet_append_keeps_unrelated_binary_payload_resident() {
    let path = "custom/attachment.dat";
    let mut before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    before.opc.set_part(path, "application/octet-stream", vec![42; 256 * 1024]);
    let sheet = XlsxSheet { name: "New".into(), cells: Vec::new() };
    let mutation = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, sheet, None).unwrap());
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet slot was refused") };
    let mut before_workbook = outcome.diff().clone();
    before_workbook.xml_parts.as_mut().unwrap().inserted[0].index = 0;
    let diff = &before_workbook;
    assert!(diff.worksheet_insert_shape().is_some());
    let mut staged = before.clone();
    let payload = staged.opc.part(path).unwrap().bytes.as_ptr();
    let sheet_root = |snapshot: &XlsxSnapshot| {
        let root = snapshot.xml_part("xl/worksheets/sheet1.xml").unwrap().document.root.as_ref().unwrap();
        let XmlNode::Element { name, .. } = root else { panic!("original worksheet root") };
        name.as_ptr()
    };
    let worksheet = sheet_root(&staged);
    protocol::apply_diff_cold_into(diff, &mut staged).unwrap();
    assert_eq!(staged.opc.part(path).unwrap().bytes.as_ptr(), payload);
    assert_eq!(sheet_root(&staged), worksheet);
    assert_eq!(staged.opc.part(path).unwrap().bytes, before.opc.part(path).unwrap().bytes);
    assert_eq!(staged.xml_parts[0].path, "xl/worksheets/sheet2.xml");
    let undo = protocol::command::ColdDiffAlgebra::inverse(diff, &before);
    protocol::apply_diff_cold_into(&undo, &mut staged).unwrap();
    assert_eq!(staged, before);
    assert_eq!(staged.opc.part(path).unwrap().bytes.as_ptr(), payload);
    assert_eq!(sheet_root(&staged), worksheet);

    let mut invalid = diff.clone();
    invalid.xml_parts.as_mut().unwrap().inserted[0].row.path = "xl/worksheets/dangling.xml".into();
    assert!(invalid.worksheet_insert_shape().is_some());
    let mut refused = before.clone();
    let payload = refused.opc.part(path).unwrap().bytes.as_ptr();
    let worksheet = sheet_root(&refused);
    let error = protocol::apply_diff_cold_into(&invalid, &mut refused).unwrap_err();
    assert_eq!(error.code, "mutation.apply.invalid-snapshot");
    assert_eq!(refused, before);
    assert_eq!(refused.opc.part(path).unwrap().bytes.as_ptr(), payload);
    assert_eq!(sheet_root(&refused), worksheet);
    for invalid_relationship in [false, true] {
        let mut malformed = diff.clone();
        let package = malformed.opc.as_mut().unwrap();
        if invalid_relationship {
            package.relationships.as_mut().unwrap().modified[0].patch.relationships.inserted[0].index = usize::MAX;
        } else {
            package.content_types.as_mut().unwrap().overrides.as_mut().unwrap().inserted[0].index = usize::MAX;
        }
        let mut general = malformed.clone();
        general.opc.as_mut().unwrap().comment = Some(before.opc.comment.clone());
        let reference = protocol::apply_diff_cold(&general, &before).unwrap_err();
        let failure = protocol::apply_diff_cold_into(&malformed, &mut refused).unwrap_err();
        assert_eq!(failure.code, reference.code);
        assert_eq!(failure.target, reference.target);
        assert_eq!(refused, before);
        assert_eq!(refused.opc.part(path).unwrap().bytes.as_ptr(), payload);
    }
}
