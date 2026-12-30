use std::{borrow::Cow, cell::Cell, collections::BTreeMap};
thread_local! { static VISITS: Cell<usize> = const { Cell::new(0) }; static ADDRESSES: Cell<usize> = const { Cell::new(0) }; }
#[derive(Clone, Debug, PartialEq)]
enum XmlNode { Element { name: &'static str, children: Vec<XmlNode> }, Text { text: String } }
type XlsxSnapshot = XmlNode;
#[derive(Clone)] enum XlsxCellValue { Number(f64), Other }
#[derive(Clone)] struct Address { part_path: String, node_path: Vec<usize> }
#[derive(Default)] struct XlsxDiff(BTreeMap<Vec<usize>, XmlNode>);
enum XlsxMutation { SetCell(set_cell::SetCell) }
struct XlsxPlan { diff: XlsxDiff, inverse: Vec<XlsxMutation> }
type Planned = Result<XlsxPlan, String>;
mod set_cell { use super::*; pub struct SetCell { pub address: Address, pub value: XlsxCellValue, pub node: Option<XmlNode> } }
mod set_numeric_cells {
    use super::*;
    pub struct SetNumericCells { pub worksheet: Address, pub cells: Vec<NumericCellLexeme> }
    pub struct NumericCellLexeme { pub row: u32, pub column: u32, pub lexeme: String }
}
mod cell_address {
    use super::*;
    pub const XLSX_MAX_ROW: u32 = 1_048_576;
    pub const XLSX_MAX_COLUMN: u32 = 16_383;
    pub fn resolve_xlsx_worksheet_address(_: &XlsxSnapshot, _: &Address) -> Result<(), String> { Ok(()) }
    pub fn validate_cell_edit_worksheet_location(_: &XmlNode, _: &[usize]) -> Result<(), String> { Ok(()) }
    pub fn cell_address_in(_: &XlsxSnapshot, part: &str, _: &XmlNode, node_path: Vec<usize>) -> Result<Address, String> {
        ADDRESSES.with(|count| count.set(count.get() + 1));
        Ok(Address { part_path: part.into(), node_path })
    }
}
mod xlsx_model {
    pub mod inferences { pub mod workbook {
        use super::super::super::*;
        pub struct WorksheetCellRef<'a> {
            pub path: Vec<usize>, pub row: u32, pub col: u32, pub node: &'a XmlNode,
            pub scope: Vec<(String, String)>, pub namespace: String,
        }
    }}
    pub mod vocabulary {
        use super::super::*;
        pub struct PositionedWorksheetChild<'a, 'scope> {
            pub position: u32, pub node: &'a XmlNode, pub scope: Cow<'scope, [(String, String)]>,
        }
        pub fn visit_worksheet_cells<'a, E>(
            root: &'a XmlNode, _error: impl Fn(String) -> E, mut include_row: impl FnMut(u32) -> bool,
            mut visit: impl for<'scope> FnMut([usize; 3], u32, PositionedWorksheetChild<'a, 'scope>, &str) -> Result<(), E>,
        ) -> Result<bool, E> {
            let XmlNode::Element { children: rows, .. } = root else { panic!() };
            for (row_index, row) in rows.iter().enumerate() {
                let row_number = row_index as u32 + 1;
                if !include_row(row_number) { continue; }
                let XmlNode::Element { children: cells, .. } = row else { panic!() };
                for (column, cell) in cells.iter().enumerate() {
                    let XmlNode::Element { name, .. } = cell else { panic!() };
                    if *name == "absent" { continue; }
                    VISITS.with(|count| count.set(count.get() + 1));
                    let position = if *name == "duplicate" { 0 } else { column as u32 };
                    visit([0, row_index, column], row_number, PositionedWorksheetChild { position, node: cell, scope: Cow::Borrowed(&[]) }, "sml")?;
                }
            }
            Ok(true)
        }
    }
}
fn part_root<'a>(snapshot: &'a XlsxSnapshot, _: &str) -> Result<&'a XmlNode, String> { Ok(snapshot) }
struct ArrayGroup;
impl ArrayGroup { fn contains(&self, _: u32, _: u32) -> bool { false } }
fn array_formula_groups(_: &XmlNode) -> Result<Vec<ArrayGroup>, String> { Ok(Vec::new()) }
fn cell_value_of(_: &XlsxSnapshot, _: &str, cell: &XmlNode, _: &[(String,String)], _: &str, _: Option<&[usize]>) -> Result<XlsxCellValue, String> {
    let XmlNode::Element { name, children } = cell else { panic!() };
    if *name == "text" { return Ok(XlsxCellValue::Other); }
    let XmlNode::Element { children, .. } = &children[0] else { panic!() };
    let XmlNode::Text { text } = &children[0] else { panic!() };
    Ok(XlsxCellValue::Number(text.parse::<f64>().unwrap()))
}
fn namespace_scope(scope: &[(String, String)], _: &XmlNode) -> Vec<(String, String)> { scope.to_vec() }
fn element_matches(node: &XmlNode, _: &[(String, String)], _: &[&str], expected: &str) -> Result<bool, String> {
    Ok(matches!(node, XmlNode::Element { name, .. } if *name == expected))
}
fn node_at_mut<'a>(root: &'a mut XmlNode, path: &[usize]) -> Option<&'a mut XmlNode> {
    let mut node = root;
    for index in &path[1..] {
        let XmlNode::Element { children, .. } = node else { return None };
        node = children.get_mut(*index)?;
    }
    Some(node)
}
fn replacements_leaf(edits: Vec<(&[usize], XmlNode)>) -> XlsxDiff {
    XlsxDiff(edits.into_iter().map(|(path,node)| (path.to_vec(),node)).collect())
}
fn diff_at_path(_: &[usize], diff: XlsxDiff) -> XlsxDiff { diff }
fn modified_parts(mut parts: Vec<(String, XlsxDiff)>) -> XlsxDiff { parts.remove(0).1 }
#[path = "."]
mod canonical_edit { use super::*; #[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/numeric-batch.rs"] pub mod numeric_batch; }

fn element(name: &'static str, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name, children } }
fn cell(name: &'static str, value: &str) -> XmlNode { element(name, vec![element("v", vec![XmlNode::Text { text: value.into() }])]) }
fn request(values: &[(u32,u32,&str)]) -> set_numeric_cells::SetNumericCells {
    set_numeric_cells::SetNumericCells {
        worksheet: Address { part_path: "sheet".into(), node_path: vec![] },
        cells: values.iter().map(|&(row,column,lexeme)| set_numeric_cells::NumericCellLexeme { row,column,lexeme: lexeme.into() }).collect(),
    }
}
#[test]
fn diff_scans_once_and_undo_restores_exact_lexemes() {
    let mut rows = vec![element("row",vec![cell("c","7")]); 4096];
    rows[1] = element("row",vec![cell("absent","0"),cell("c","2.000")]);
    let original = element("worksheet", rows);
    let batch = request(&[(4096,0,"6.000"),(2,1,"2")]);
    let forward = canonical_edit::numeric_batch::set_numeric_cells_plan(&original,&batch,false).unwrap();
    assert_eq!(VISITS.with(Cell::get),4096);
    assert_eq!(ADDRESSES.with(Cell::get),0);
    assert!(forward.inverse.is_empty());
    assert_eq!(forward.diff.0[&vec![0,4095,0]],cell("c","6.000"));
    assert_eq!(forward.diff.0[&vec![0,1,1]],cell("c","2"));
    let undo = canonical_edit::numeric_batch::set_numeric_cells_plan(&original,&batch,true).unwrap();
    assert_eq!(ADDRESSES.with(Cell::get),2);
    assert_eq!(forward.diff.0,undo.diff.0);
    let mut changed = original.clone();
    for (path,node) in forward.diff.0 { *node_at_mut(&mut changed,&path).unwrap() = node; }
    for XlsxMutation::SetCell(old) in undo.inverse {
        assert!(matches!(old.value, XlsxCellValue::Number(number) if number == 2.0 || number == 7.0));
        *node_at_mut(&mut changed,&old.address.node_path).unwrap() = old.node.unwrap();
    }
    assert_eq!(changed,original);
}
#[test]
fn failures_and_noop_produce_no_inverse_addresses() {
    let snapshot = element("worksheet", vec![element("row",vec![cell("c","2.000"),cell("text","3")])]);
    for values in [
        vec![(1,0,"2"),(1,2,"1")], vec![(1,0,"3"),(1,0,"4")],
        vec![(1,1,"3")], vec![(1,0,"1e9999")], vec![(0,0,"2")],
    ] {
        assert!(canonical_edit::numeric_batch::set_numeric_cells_plan(&snapshot,&request(&values),false).is_err());
    }
    let duplicate = element("worksheet", vec![element("row",vec![cell("c","2"),cell("duplicate","4")])]);
    assert!(canonical_edit::numeric_batch::set_numeric_cells_plan(&duplicate,&request(&[(1,0,"3")]),false).is_err());
    let noop = canonical_edit::numeric_batch::set_numeric_cells_plan(&snapshot,&request(&[(1,0,"2.000")]),true).unwrap();
    assert!(noop.diff.0.is_empty() && noop.inverse.is_empty());
    assert_eq!(ADDRESSES.with(Cell::get),0);
}
