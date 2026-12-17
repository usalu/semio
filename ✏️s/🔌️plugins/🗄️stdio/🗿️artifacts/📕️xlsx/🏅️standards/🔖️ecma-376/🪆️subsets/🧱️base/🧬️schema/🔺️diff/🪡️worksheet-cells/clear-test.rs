use super::*;
use xlsx_model::{construction::build_minimal_xlsx, diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta}, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
use xlsx_inferences::cell_address::xlsx_worksheet_address;

fn fixture() -> XlsxSnapshot {
    build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }, XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(2.0) }, XlsxCell { row: 2, col: 0, value: XlsxCellValue::Number(3.0) }] }], ..Default::default() })
}

fn apply(snapshot: &XlsxSnapshot, address: &XlsxWorksheetAddress, document: XmlDiff) -> XlsxSnapshot {
    let diff = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified: vec![XlsxXmlPartModification { id: address.part_path.clone(), patch: XlsxXmlPartDiff { content_type: None, document: Some(document) } }], ..Default::default() }), ..Default::default() };
    protocol::apply_diff_cold(&diff, snapshot).unwrap()
}

#[test]
fn clear_removes_rows_and_restores_exactly() {
    let before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let cells: Vec<(u32, u32)> = include_str!("clear-fixture.txt").lines().map(|line| {
        let (row, column) = line.split_once(",").unwrap();
        (row.parse().unwrap(), column.parse().unwrap())
    }).collect();
    let patch = clear_cell_patch(&before, &sheet, &cells).unwrap();
    let after = apply(&before, &sheet, patch.document);
    assert!(after.project_workbook().unwrap().sheets[0].cells.is_empty());
    assert_eq!(apply(&after, &patch.after.unwrap(), patch.inverse), before);
}

#[test]
fn clear_rejects_duplicate_out_of_order_or_absent_cells() {
    let before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    for input in [&[(1, 0), (1, 0)][..], &[(2, 0), (1, 0)], &[(1, 2)]] {
        assert!(clear_cell_patch(&before, &sheet, input).is_err());
    }
}

fn edit_cell(node: &mut XmlNode, reference: &str, edit: &mut impl FnMut(&mut Vec<semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr>, &mut Vec<XmlNode>)) {
    if let XmlNode::Element { attrs, children, .. } = node {
        if attrs.iter().any(|attr| attr.name == "r" && attr.value == reference) { edit(attrs, children); return; }
        for child in children { edit_cell(child, reference, edit); }
    }
}

#[test]
fn styled_cells_and_non_cell_children_survive_clear_and_inverse() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let mut before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let part = before.xml_parts.iter_mut().find(|part| part.path == sheet.part_path).unwrap();
    edit_cell(part.document.root.as_mut().unwrap(), "A1", &mut |attrs, children| {
        attrs.push(XmlAttr { name: "s".into(), value: "1".into() });
        children.push(XmlNode::Element { name: "extLst".into(), attrs: Vec::new(), children: Vec::new() });
    });
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let patch = clear_cell_patch(&before, &sheet, &[(1, 0), (1, 1)]).unwrap();
    let after = apply(&before, &sheet, patch.document);
    let mut checked = false;
    let mut part = after.xml_parts.iter().find(|part| part.path == sheet.part_path).unwrap().document.root.clone().unwrap();
    edit_cell(&mut part, "A1", &mut |attrs, children| {
        checked = true;
        assert!(attrs.iter().any(|attr| attr.name == "s"));
        assert!(children.iter().any(|node| matches!(node, XmlNode::Element { name, .. } if name == "extLst")));
        assert!(!children.iter().any(|node| matches!(node, XmlNode::Element { name, .. } if name == "v")));
    });
    assert!(checked);
    assert_eq!(apply(&after, &patch.after.unwrap(), patch.inverse), before);
}

#[test]
fn implicit_cells_are_refused() {
    let mut before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let part = before.xml_parts.iter_mut().find(|part| part.path == sheet.part_path).unwrap();
    edit_cell(part.document.root.as_mut().unwrap(), "B1", &mut |attrs, _| attrs.retain(|attr| attr.name != "r"));
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    assert!(clear_cell_patch(&before, &sheet, &[(1, 0)]).is_err());
}

#[test]
fn shared_formula_cells_are_refused() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let mut before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let part = before.xml_parts.iter_mut().find(|part| part.path == sheet.part_path).unwrap();
    edit_cell(part.document.root.as_mut().unwrap(), "A1", &mut |_, children| children.insert(0, XmlNode::Element { name: "f".into(), attrs: vec![XmlAttr { name: "t".into(), value: "shared".into() }, XmlAttr { name: "si".into(), value: "0".into() }], children: vec![XmlNode::Text { text: "1+1".into() }] }));
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    assert!(clear_cell_patch(&before, &sheet, &[(1, 0)]).is_err());
}

#[test]
fn clear_rejects_a_batch_over_the_declared_bound() {
    let before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let input: Vec<_> = (0..=MAX_INSERTED_CELLS).map(|row| (row as u32 + 1, 0)).collect();
    assert!(clear_cell_patch(&before, &sheet, &input).is_err());
}

#[test]
fn array_formula_cells_are_refused() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let mut before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let part = before.xml_parts.iter_mut().find(|part| part.path == sheet.part_path).unwrap();
    edit_cell(part.document.root.as_mut().unwrap(), "A1", &mut |_, children| children.insert(0, XmlNode::Element { name: "f".into(), attrs: vec![XmlAttr { name: "t".into(), value: "array".into() }, XmlAttr { name: "ref".into(), value: "A1:B1".into() }], children: vec![XmlNode::Text { text: "{1,2}".into() }] }));
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    assert!(clear_cell_patch(&before, &sheet, &[(1, 0), (1, 1)]).is_err());
}

#[test]
fn ordinary_formula_and_literal_clear_with_exact_inverse() {
    let mut before = fixture();
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let part = before.xml_parts.iter_mut().find(|part| part.path == sheet.part_path).unwrap();
    edit_cell(part.document.root.as_mut().unwrap(), "A1", &mut |_, children| children.insert(0, XmlNode::Element { name: "f".into(), attrs: Vec::new(), children: vec![XmlNode::Text { text: "1+0".into() }] }));
    let sheet = xlsx_worksheet_address(&before, "Sheet1").unwrap();
    let patch = clear_cell_patch(&before, &sheet, &[(1, 0), (1, 1)]).unwrap();
    let after = apply(&before, &sheet, patch.document);
    assert!(after.project_workbook().unwrap().sheets[0].cells.iter().all(|cell| cell.row != 1));
    assert_eq!(apply(&after, &patch.after.unwrap(), patch.inverse), before);
}
