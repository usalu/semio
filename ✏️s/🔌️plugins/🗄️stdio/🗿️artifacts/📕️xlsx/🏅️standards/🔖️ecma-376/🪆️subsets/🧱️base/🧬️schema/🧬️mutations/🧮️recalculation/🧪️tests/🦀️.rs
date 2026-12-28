use crate::protocol;
use semio_s_artifact_stdio_contract::editing::SnapshotEditEvent;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::edit_rules::special;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    construction::{build_minimal_xlsx, stamp_workbook_namespaces}, inferences::workbook::project_defined_names,
    snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook},
};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
    cell_address, insert_sheet, move_sheet, recalculation::apply_checked, remove_sheet, rename_sheet, XlsxMutation,
};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};

fn fixture() -> XlsxSnapshot {
    let formula = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(XlsxCellValue::Number(value))) };
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![
        XlsxSheet { name: "Input".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(2.0) }] },
        XlsxSheet { name: "Result".into(), cells: vec![XlsxCell { row: 2, col: 1, value: formula("Input!A1*2", 4.0) }, XlsxCell { row: 3, col: 1, value: XlsxCellValue::Number(6.0) }, XlsxCell { row: 2, col: 2, value: formula("B3+1", 7.0) }] },
    ], ..Default::default() });
    let address = cell_address::xlsx_cell_address(&snapshot, "Result", 2, 1).unwrap();
    let mut node = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
    for index in address.node_path { let XmlNode::Element { children, .. } = node else { panic!("non-element") }; node = &mut children[index]; }
    let XmlNode::Element { children, .. } = node else { panic!("non-cell") };
    let formula = children.iter_mut().find(|node| matches!(node, XmlNode::Element { name, .. } if name == "f")).unwrap();
    let XmlNode::Element { attrs, .. } = formula else { unreachable!() };
    attrs.push(XmlAttr { name: "t".into(), value: "array".into() });
    attrs.push(XmlAttr { name: "ref".into(), value: "B2:B3".into() });
    snapshot
}

#[test]
fn typed_sheet_changes_invalidate_arrays_and_restore_exact_snapshot() {
    for edit in [
        XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: "Input".into(), index: 1 }),
        XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: "Input".into(), new_name: "Changed".into() }),
        XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Input".into() }),
    ] {
        let before = fixture();
        let inverse = protocol::ColdMutation::inverse(&edit, &before).unwrap();
        assert!(!inverse.is_empty());
        let mut after = before.clone();
        assert!(apply_checked(&mut after, &edit).is_some());
        let book = after.project_workbook().unwrap();
        let result = book.sheets.iter().find(|sheet| sheet.name == "Result").unwrap();
        let anchor = result.cells.iter().find(|cell| cell.row == 2 && cell.col == 1).unwrap();
        assert!(matches!(&anchor.value, XlsxCellValue::Formula { cached: None, .. }));
        let XlsxCellValue::Formula { expr, .. } = &anchor.value else { unreachable!() };
        match &edit {
            XlsxMutation::RenameSheet(_) => assert_eq!(expr, "Changed!A1*2"),
            XlsxMutation::RemoveSheet(_) => assert_eq!(expr, "#REF!*2"),
            _ => assert_eq!(expr, "Input!A1*2"),
        }
        let dependent = result.cells.iter().find(|cell| cell.row == 2 && cell.col == 2).unwrap();
        assert!(matches!(&dependent.value, XlsxCellValue::Formula { cached: None, .. }));
        for mutation in inverse { assert!(apply_checked(&mut after, &mutation).is_some()); }
        assert_eq!(after, before);
    }
}

#[test]
fn typed_removal_rebases_scoped_names_and_views_and_restores_exactly() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/➖sheet-metadata/🔣️.json")).unwrap();
    let names = fixture["names"].as_array().unwrap();
    for strict in [false, true] {
    for case in fixture["cases"].as_array().unwrap() {
        let mut before = stamp_workbook_namespaces(build_minimal_xlsx(XlsxWorkbook { sheets: fixture["sheets"].as_array().unwrap().iter().map(|name| XlsxSheet { name: name.as_str().unwrap().into(), cells: Vec::new() }).collect(), ..Default::default() }), strict);
        let path = before.workbook_part_path().unwrap();
        let root = before.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { children, .. } = root else { panic!("missing workbook") };
        children.retain(|node| !matches!(node, XmlNode::Element { name, .. } if name == "bookViews" || name == "definedNames"));
        children.insert(0, XmlNode::Element { name: "bookViews".into(), attrs: Vec::new(), children: vec![XmlNode::Element { name: "workbookView".into(), attrs: vec![XmlAttr { name: "activeTab".into(), value: case["active"].to_string() }, XmlAttr { name: "firstSheet".into(), value: case["first"].to_string() }], children: Vec::new() }] });
        children.push(XmlNode::Element { name: "definedNames".into(), attrs: Vec::new(), children: names.iter().map(|item| {
            let mut attrs = vec![XmlAttr { name: "name".into(), value: item["name"].as_str().unwrap().into() }];
            if !item["scope"].is_null() { attrs.push(XmlAttr { name: "localSheetId".into(), value: item["scope"].to_string() }); }
            XmlNode::Element { name: "definedName".into(), attrs, children: vec![XmlNode::Text { text: item["formula"].as_str().unwrap().into() }] }
        }).collect() });
        before.xml_parts.reverse();
        before.opc.content_types.overrides.reverse();
        let removed = fixture["sheets"][case["index"].as_u64().unwrap() as usize].as_str().unwrap();
        let edit = XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: removed.into() });
        let inverse = protocol::ColdMutation::inverse(&edit, &before).unwrap();
        assert!(!inverse.is_empty());
        let mut after = before.clone();
        assert!(apply_checked(&mut after, &edit).is_some());
        let sheets: Vec<_> = after.project_workbook().unwrap().sheets.into_iter().map(|sheet| sheet.name).collect();
        assert_eq!(sheets, case["remaining"].as_array().unwrap().iter().map(|sheet| sheet.as_str().unwrap()).collect::<Vec<_>>());
        let actual = project_defined_names(&after).unwrap();
        for (name, index) in case["expectedScopes"].as_object().unwrap() {
            assert!(actual.iter().any(|entry| &entry.name == name && entry.local_sheet == Some(index.as_u64().unwrap() as usize)));
        }
        assert_eq!(actual.iter().filter(|entry| entry.local_sheet.is_some()).count(), case["expectedScopes"].as_object().unwrap().len());
        assert!(actual.iter().any(|entry| entry.name == "GlobalRate" && entry.local_sheet.is_none()));
        let root = after.xml_part(&path).unwrap().document.root.as_ref().unwrap();
        let XmlNode::Element { children, .. } = root else { unreachable!() };
        let XmlNode::Element { children: views, .. } = children.iter().find(|node| matches!(node, XmlNode::Element { name, .. } if name == "bookViews")).unwrap() else { unreachable!() };
        let XmlNode::Element { attrs, .. } = &views[0] else { unreachable!() };
        for (attribute, expected) in [("activeTab", "expectedActive"), ("firstSheet", "expectedFirst")] {
            assert_eq!(attrs.iter().find(|attr| attr.name == attribute).unwrap().value, case[expected].to_string());
        }
        for operation in inverse { assert!(apply_checked(&mut after, &operation).is_some()); }
        assert_eq!(after, before, "{}", case["id"]);
    }
    }
}

#[test]
fn typed_insertion_recalculates_an_unresolved_reference_and_undoes_exactly() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/➕sheet-insertion/🔣️.json")).unwrap();
    let existing = fixture["existing"].as_str().unwrap();
    let inserted = fixture["inserted"].as_str().unwrap();
    let mut before = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: existing.into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: fixture["reference"].as_str().unwrap().into(), cached: Some(Box::new(XlsxCellValue::Number(fixture["beforeCached"].as_f64().unwrap()))) } }] }], ..Default::default() });
    let path = before.workbook_part_path().unwrap();
    let root = before.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("missing workbook") };
    children.push(XmlNode::Element { name: "bookViews".into(), attrs: Vec::new(), children: vec![XmlNode::Element { name: "workbookView".into(), attrs: vec![XmlAttr { name: "firstSheet".into(), value: "005".into() }], children: Vec::new() }] });
    children.push(XmlNode::Element { name: "definedNames".into(), attrs: Vec::new(), children: vec![XmlNode::Element { name: "definedName".into(), attrs: vec![XmlAttr { name: "name".into(), value: "Scoped".into() }, XmlAttr { name: "localSheetId".into(), value: "000".into() }], children: vec![XmlNode::Text { text: "42".into() }] }] });
    before.xml_parts.reverse();
    before.opc.content_types.overrides.reverse();
    let sheet = XlsxSheet { name: inserted.into(), cells: Vec::new() };
    let edit = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&before, sheet, Some(fixture["insertIndex"].as_u64().unwrap() as usize)).unwrap());
    let inverse = protocol::ColdMutation::inverse(&edit, &before).unwrap();
    assert!(!inverse.is_empty());
    let mut after = before.clone();
    assert!(apply_checked(&mut after, &edit).is_some());
    let book = after.project_workbook().unwrap();
    let cell = &book.sheets.iter().find(|sheet| sheet.name == existing).unwrap().cells[0];
    assert_eq!(cell.value, XlsxCellValue::Formula { expr: fixture["reference"].as_str().unwrap().into(), cached: Some(Box::new(XlsxCellValue::Number(fixture["afterCached"].as_f64().unwrap()))) });
    for operation in inverse { assert!(apply_checked(&mut after, &operation).is_some()); }
    assert_eq!(after, before);
}

#[test]
fn typed_removal_rewrites_qualified_local_name_and_restores_exactly() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    let workbook = &fixture["sheetScopedRemovalWorkbook"];
    let formula = &fixture["sheetScopedRemovals"][workbook["formulaCase"].as_u64().unwrap() as usize];
    let input = workbook["inputName"].as_str().unwrap();
    let result = workbook["remainingName"].as_str().unwrap();
    let local_name = workbook["localName"].as_str().unwrap();

    for strict in [false, true] {
        let mut before = stamp_workbook_namespaces(build_minimal_xlsx(XlsxWorkbook {
            sheets: vec![
                XlsxSheet { name: input.into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(workbook["inputValue"].as_f64().unwrap()) }] },
                XlsxSheet { name: result.into(), cells: vec![XlsxCell {
                    row: 1, col: 0,
                    value: XlsxCellValue::Formula { expr: formula["formula"].as_str().unwrap().into(), cached: Some(Box::new(XlsxCellValue::Number(workbook["cachedBefore"].as_f64().unwrap()))) },
                }] },
            ],
            ..Default::default()
        }), strict);
        let path = before.workbook_part_path().unwrap();
        let root = before.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { children, .. } = root else { panic!("missing workbook") };
        children.retain(|node| !matches!(node, XmlNode::Element { name, .. } if name == "definedNames"));
        children.push(XmlNode::Element { name: "definedNames".into(), attrs: Vec::new(), children: vec![
            XmlNode::Element {
                name: "definedName".into(),
                attrs: vec![XmlAttr { name: "name".into(), value: local_name.into() }],
                children: vec![XmlNode::Text { text: workbook["globalValue"].to_string() }],
            },
            XmlNode::Element {
                name: "definedName".into(),
                attrs: vec![XmlAttr { name: "name".into(), value: local_name.into() }, XmlAttr { name: "localSheetId".into(), value: "0".into() }],
                children: vec![XmlNode::Text { text: format!("{input}!$A$1") }],
            },
        ] });
        assert_eq!(project_defined_names(&before).unwrap().len(), 2);

        let part = before.xml_parts.iter().position(|part| part.path == path).unwrap();
        let XmlNode::Element { children, .. } = before.xml_parts[part].document.root.as_ref().unwrap() else { panic!("missing workbook") };
        let sheets = children.iter().position(|node| matches!(node, XmlNode::Element { name, .. } if name.ends_with("sheets"))).unwrap();
        let event = SnapshotEditEvent::RemoveValue { path: format!("/xmlParts/{part}/document/root/children/{sheets}/children/0") };
        let edits = special(&event, &before).unwrap().expect("worksheet row removal is handled");
        assert_eq!(edits.first(), Some(&XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: input.into() })));
        let mut inverse = Vec::new();
        let mut after = before.clone();
        for edit in &edits {
            inverse.splice(0..0, protocol::ColdMutation::inverse(edit, &after).unwrap());
            assert!(apply_checked(&mut after, edit).is_some());
        }
        let projected = after.project_workbook().unwrap();
        let [sheet] = projected.sheets.as_slice() else { panic!("expected one remaining worksheet") };
        assert_eq!(sheet.name, result);
        let XlsxCellValue::Formula { expr, cached } = &sheet.cells[0].value else { panic!("expected a remaining formula") };
        assert_eq!(expr, formula["expected"].as_str().unwrap());
        assert!(matches!(cached.as_deref(), None | Some(XlsxCellValue::Error(_))), "stale cache: {cached:?}");

        let names = project_defined_names(&after).unwrap();
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].name, local_name);
        assert_eq!(names[0].local_sheet, None);

        let removed = after.clone();
        for mutation in inverse {
            assert!(apply_checked(&mut after, &mutation).is_some());
        }
        assert_eq!(after, before);
        for edit in &edits {
            assert!(apply_checked(&mut after, edit).is_some());
        }
        assert_eq!(after, removed);
    }
}

#[test]
fn typed_sheet_removal_preserves_surviving_span_endpoints() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    for case in fixture["sheetSpanRemovals"].as_array().unwrap() {
        let text = |name| case[name].as_str().unwrap();
        let mut sheets: Vec<_> = case["sheets"].as_array().unwrap().iter()
            .map(|name| XlsxSheet { name: name.as_str().unwrap().into(), cells: Vec::new() }).collect();
        sheets.push(XlsxSheet { name: "Result".into(), cells: vec![XlsxCell {
            row: 1, col: 0, value: XlsxCellValue::Formula { expr: text("formula").into(), cached: None },
        }] });
        let before = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
        let edit = XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: text("removed").into() });
        let inverse = protocol::ColdMutation::inverse(&edit, &before).unwrap();
        let mut after = before.clone();
        assert!(apply_checked(&mut after, &edit).is_some());
        let workbook = after.project_workbook().unwrap();
        let result = workbook.sheets.iter().find(|sheet| sheet.name == "Result").unwrap();
        let XlsxCellValue::Formula { expr, .. } = &result.cells[0].value else { panic!("expected a remaining formula") };
        assert_eq!(expr, text("expected"), "{}", text("formula"));
        for operation in inverse { assert!(apply_checked(&mut after, &operation).is_some()); }
        assert_eq!(after, before);
    }
}

#[test]
fn typed_sheet_moves_rewrite_crossed_span_endpoints() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/↕️sheet-span/🔣️.json")).unwrap();
    let formula = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(XlsxCellValue::Number(value))) };
    for strict in [false, true] {
        for case in fixture["cases"].as_array().unwrap() {
            let text = |name| case[name].as_str().unwrap();
            let cell = |value| XlsxCell { row: 1, col: 0, value };
            let mut sheets: Vec<_> = fixture["sheets"].as_array().unwrap().iter().map(|sheet| XlsxSheet {
                name: sheet["name"].as_str().unwrap().into(), cells: vec![cell(XlsxCellValue::Number(sheet["value"].as_f64().unwrap()))],
            }).collect();
            sheets.push(XlsxSheet { name: "Result".into(), cells: vec![cell(formula(text("formula"), case["before"].as_f64().unwrap()))] });
            let before = stamp_workbook_namespaces(build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() }), strict);
            let edit = XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: text("move").into(), index: case["index"].as_u64().unwrap() as usize });
            let inverse = protocol::ColdMutation::inverse(&edit, &before).unwrap();
            let mut after = before.clone();
            assert!(apply_checked(&mut after, &edit).is_some(), "{}", text("id"));
            let book = after.project_workbook().unwrap();
            let expected_order = case["order"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).chain(["Result"]);
            assert!(book.sheets.iter().map(|sheet| sheet.name.as_str()).eq(expected_order), "{}", text("id"));
            assert_eq!(book.sheets.last().unwrap().cells[0].value, formula(text("expected"), case["after"].as_f64().unwrap()), "{}", text("id"));
            let moved = after.clone();
            for mutation in inverse { assert!(apply_checked(&mut after, &mutation).is_some()); }
            assert_eq!(after, before, "{} exact undo", text("id"));
            assert!(apply_checked(&mut after, &edit).is_some());
            assert_eq!(after, moved, "{} exact redo", text("id"));
        }
    }
}

#[test]
fn array_anchor_dynamic_metadata_is_queried_from_the_canonical_cell() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{create_array_formula::CreateArrayFormula, recalculation::{xlsx_apply_array_creation, xlsx_array_anchor_is_dynamic}};
    let cases: serde_json::Value = serde_json::from_str(include_str!("array-anchor-dynamic.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let before = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
        let creation = CreateArrayFormula { worksheet: cell_address::xlsx_worksheet_address(&before, "Sheet1").unwrap(), first_row: 1, first_col: 0, last_row: 3, last_col: 0, dynamic: case["dynamic"].as_bool().unwrap(), formula: "1".into() };
        let after = xlsx_apply_array_creation(&before, &creation).unwrap();
        let address = cell_address::xlsx_cell_address(&after, "Sheet1", 1, 0).unwrap();
        let root = after.xml_part(&address.part_path).unwrap().document.root.as_ref().unwrap();
        let (anchor, _) = cell_address::scoped_node_at_path(root, &address.node_path).unwrap();
        assert_eq!(xlsx_array_anchor_is_dynamic(&after, anchor).unwrap(), case["expected"].as_bool().unwrap());
        let mut malformed = anchor.clone();
        if let XmlNode::Element { attrs, .. } = &mut malformed {
            attrs.retain(|attribute| attribute.name != "cm");
            attrs.push(XmlAttr { name: "cm".into(), value: "0".into() });
        }
        assert!(xlsx_array_anchor_is_dynamic(&after, &malformed).is_err());
        if let XmlNode::Element { attrs, .. } = &mut malformed { attrs.push(XmlAttr { name: "cm".into(), value: "1".into() }); }
        assert!(xlsx_array_anchor_is_dynamic(&after, &malformed).is_err());
    }
}
