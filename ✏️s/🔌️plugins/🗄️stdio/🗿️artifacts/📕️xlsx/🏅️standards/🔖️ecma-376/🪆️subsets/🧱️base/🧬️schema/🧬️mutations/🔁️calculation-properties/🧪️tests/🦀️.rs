use super::*;
use crate::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::apply_checked;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};

const CASES: &str = include_str!("🔣️.json");

#[test]
fn calculation_properties_recalculate_on_open_without_losing_mode_order_or_undo() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(CASES).unwrap();
    for row in rows {
        let id = row["id"].as_str().unwrap();
        let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
        let path = snapshot.workbook_part_path().unwrap();
        let root = snapshot.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { name, attrs, children } = root else { panic!("{id} has no workbook element") };
        if let Some(namespace) = row["namespace"].as_str() {
            *name = "s:workbook".into();
            attrs.iter_mut().find(|attr| attr.name == "xmlns").unwrap().value = namespace.into();
            attrs.push(XmlAttr { name: "xmlns:s".into(), value: namespace.into() });
        }
        children.retain(|node| !matches!(node, XmlNode::Element { name, .. } if name == "calcPr"));
        if let Some(attrs) = row["original"].as_object() {
            let attrs = attrs.iter().map(|(name, value)| XmlAttr { name: name.clone(), value: value.as_str().unwrap().into() }).collect();
            children.push(XmlNode::Element { name: "calcPr".into(), attrs, children: Vec::new() });
        }
        children.push(XmlNode::Element { name: "extLst".into(), attrs: Vec::new(), children: Vec::new() });
        let mut after = snapshot.clone();
        if let Some(edit) = plan_full_calculation_on_load(&snapshot).unwrap() {
            let inverse = protocol::ColdMutation::inverse(&edit, &snapshot).unwrap();
            assert!(apply_checked(&mut after, &edit).is_some(), "{id}");
            let mut undone = after.clone();
            for operation in inverse {
                assert!(apply_checked(&mut undone, &operation).is_some(), "{id}");
            }
            assert_eq!(undone, snapshot, "{id}");
        } else {
            assert_eq!(row["original"], row["result"], "{id}");
        }
        assert!(plan_full_calculation_on_load(&after).unwrap().is_none(), "{id}");
        let projected = properties(&after, &path).unwrap();
        let (index, node) = projected.existing.unwrap();
        assert_eq!(index, projected.insertion - 1, "{id}");
        let XmlNode::Element { name, attrs, .. } = node else { panic!("{id} has no calculation properties") };
        assert_eq!(name, if row["namespace"].is_string() { "s:calcPr" } else { "calcPr" }, "{id}");
        let attrs = attrs.iter().map(|attribute| (attribute.name.clone(), serde_json::Value::from(attribute.value.clone()))).collect::<serde_json::Map<_, _>>();
        assert_eq!(serde_json::Value::Object(attrs), row["result"], "{id}");
        if let Some(output) = std::env::var_os("SEMIO_XLSX_CALC_PR_ORACLE_OUT") {
            std::fs::write(std::path::Path::new(&output).join(format!("{id}.xml")), after.part_text(&path).unwrap()).unwrap();
        }
    }
}

#[test]
fn invalidated_array_requests_calculation_without_changing_manual_mode_and_undoes_exactly() {
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
    let path = snapshot.workbook_part_path().unwrap();
    let root = snapshot.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("missing workbook") };
    children.retain(|node| !matches!(node, XmlNode::Element { name, .. } if name == "calcPr"));
    children.push(XmlNode::Element { name: "calcPr".into(), attrs: vec![XmlAttr { name: "calcMode".into(), value: "manual".into() }, XmlAttr { name: "fullCalcOnLoad".into(), value: "0".into() }], children: Vec::new() });
    assert!(plan_full_calculation_on_load(&snapshot).unwrap().is_none());
    let edit = plan_array_calculation_on_load(&snapshot).unwrap().unwrap();
    let inverse = protocol::ColdMutation::inverse(&edit, &snapshot).unwrap();
    let forward = plan_full_calculation(&snapshot, true).unwrap().unwrap().plan(&snapshot, false).unwrap();
    let reversible = plan_full_calculation(&snapshot, true).unwrap().unwrap().plan(&snapshot, true).unwrap();
    assert!(forward.inverse.is_empty());
    assert_eq!(reversible.inverse, inverse);
    assert_eq!(forward.diff, reversible.diff);
    let mut after = snapshot.clone();
    assert!(apply_checked(&mut after, &edit).is_some());
    assert_eq!(protocol::apply_diff_cold(&forward.diff, &snapshot).unwrap(), after);
    let props = properties(&after, &path).unwrap();
    let XmlNode::Element { attrs, .. } = props.existing.unwrap().1 else { panic!("missing calculation properties") };
    assert!(attrs.iter().any(|attr| attr.name == "calcMode" && attr.value == "manual"));
    assert!(attrs.iter().any(|attr| attr.name == "fullCalcOnLoad" && attr.value == "1"));
    for edit in inverse { assert!(apply_checked(&mut after, &edit).is_some()); }
    assert_eq!(after, snapshot);
}
