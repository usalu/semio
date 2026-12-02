#![allow(dead_code)]
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🦀️.rs"]
mod calculation;
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod snapshot {
        #[derive(Clone, Debug, PartialEq)] pub enum XlsxCellValue { Number(f64), SharedString(usize), InlineString(String), Boolean(bool), Error(String), Formula { expr: String, cached: Option<Box<XlsxCellValue>> }, Empty }
        #[derive(Clone, Debug, PartialEq)] pub struct XlsxCell { pub row: u32, pub col: u32, pub value: XlsxCellValue }
        #[derive(Clone, Debug, PartialEq)] pub struct XlsxSheet { pub name: String, pub cells: Vec<XlsxCell> }
        #[derive(Clone, Debug, PartialEq)] pub struct XlsxWorkbook { pub sheets: Vec<XlsxSheet>, pub shared_strings: Vec<String> }
    }
    pub mod inferences { pub mod workbook { #[derive(Clone, Debug, PartialEq)] pub struct XlsxDefinedName { pub name: String, pub local_sheet: Option<usize>, pub expression: String } } }
    pub mod vocabulary {
        pub const XLSX_MAX_ROW: u32 = 1_048_576; pub const XLSX_MAX_COLUMN: u32 = 16_383;
        pub fn column_index(letters: &str) -> Option<u32> { if letters.is_empty() || !letters.chars().all(|c| c.is_ascii_alphabetic()) { return None } let mut idx: u32 = 0; for c in letters.chars() { idx = idx.checked_mul(26)?.checked_add(c.to_ascii_uppercase() as u32 - 'A' as u32 + 1)?; } Some(idx - 1) }
    }
} } } } }
use calculation::recalculate_after_edit;
use standards::v_ecma_376::subsets::base::schema::{inferences::workbook::XlsxDefinedName, snapshot::{XlsxCell, XlsxCellValue as V, XlsxSheet, XlsxWorkbook}};
fn cell(col:u32,value:V)->XlsxCell { XlsxCell { row:1,col,value } }
fn formula(expr:&str,n:f64)->V { V::Formula { expr:expr.into(), cached:Some(Box::new(V::Number(n))) } }
fn main() {
 let before=XlsxWorkbook { sheets:vec![XlsxSheet { name:"Sheet1".into(),cells:vec![cell(0,V::Number(2.0)),cell(1,formula("MEDIAN(A1,4,10)",4.0)),cell(2,formula("Rate*2",4.0)),cell(3,formula("B1+C1",8.0)),cell(4,formula("XLOOKUP(A1,A1:A3,B1:B3)",42.0))] }],shared_strings:vec![] };
 let names=vec![XlsxDefinedName{name:"Rate".into(),local_sheet:None,expression:"Sheet1!$A$1".into()}];
 let mut unrelated=before.clone(); unrelated.sheets[0].cells.push(cell(5,V::Number(6.0)));
 let (updates,incomplete)=recalculate_after_edit(&before,&unrelated,&names,&names);
 assert_eq!(updates.iter().map(|u|u.col).collect::<Vec<_>>(),vec![4]);
 assert_eq!(updates[0].cached,None);
 assert!(incomplete);
 let mut after=before.clone(); after.sheets[0].cells[0].value=V::Number(6.0);
 let (updates,incomplete)=recalculate_after_edit(&before,&after,&names,&names);
 for (col,expected) in [(1,None),(2,Some(V::Number(12.0))),(3,None),(4,None)] { assert_eq!(updates.iter().find(|u|u.col==col).map(|u|u.cached.clone()),Some(expected),"column {col}: {updates:?}"); }
 assert!(incomplete);
 verify_binding_and_cycle();
 verify_dependency_bound();
 println!("PASS preserved MEDIAN cache, named binding, dependent invalidation, cycles and depth bound (15 assertions)");
}

fn sample(cells: Vec<XlsxCell>) -> XlsxWorkbook {
    XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells }], shared_strings: Vec::new() }
}

fn verify_binding_and_cycle() {
    let book = sample(vec![cell(0, V::Number(3.0)), cell(1, V::Number(5.0)), cell(2, formula("MEDIAN(Source)", 3.0)), cell(3, formula("C1+1", 4.0))]);
    let names = |r: &str| [XlsxDefinedName { name: "Source".into(), local_sheet: None, expression: format!("Sheet1!${r}$1") }];
    let old = names("A");
    assert_eq!(recalculate_after_edit(&book, &book, &old, &old), (Vec::new(), false));
    let (changes, incomplete) = recalculate_after_edit(&book, &book, &old, &names("B"));
    assert!(incomplete);
    assert_eq!(changes.iter().map(|change| (change.col, change.cached.clone())).collect::<Vec<_>>(), [(2, None), (3, None)]);

    let before = sample(vec![cell(0, V::Number(1.0)), cell(1, formula("C1+A1", 2.0)), cell(2, formula("B1/2", 1.0)), cell(3, formula("B1+1", 3.0)), cell(4, V::Number(0.0))]);
    let mut unrelated = before.clone();
    unrelated.sheets[0].cells[4].value = V::Number(9.0);
    assert_eq!(recalculate_after_edit(&before, &unrelated, &[], &[]), (Vec::new(), false));
    let mut dependent = before.clone();
    dependent.sheets[0].cells[0].value = V::Number(2.0);
    let (changes, incomplete) = recalculate_after_edit(&before, &dependent, &[], &[]);
    assert!(incomplete);
    assert_eq!(changes.iter().map(|change| (change.col, change.cached.clone())).collect::<Vec<_>>(), [(1, None), (2, None), (3, None)]);
}

fn verify_dependency_bound() {
    let mut cells: Vec<_> = (1..=130).map(|row| XlsxCell {
        row,
        col: 0,
        value: if row == 130 { V::Number(1.0) } else { formula(&format!("A{}", row + 1), 1.0) },
    }).collect();
    cells.push(cell(25, formula("MEDIAN(A1)", 1.0)));
    let book = sample(cells);
    let (changes, incomplete) = recalculate_after_edit(&book, &book, &[], &[]);
    assert!(incomplete && changes.iter().any(|change| change.row == 1 && change.col == 25 && change.cached.is_none()));
}
