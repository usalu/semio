use crate::protocol;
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
