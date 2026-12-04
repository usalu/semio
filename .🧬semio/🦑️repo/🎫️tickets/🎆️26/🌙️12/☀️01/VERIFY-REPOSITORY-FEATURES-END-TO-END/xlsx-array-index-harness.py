"""🧪 Exercise actual array calculator code against the neutral workbook cases."""

import json
import os
from pathlib import Path
import subprocess

root = Path.cwd()
ticket = Path(__file__).resolve().parent
schema = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
formula = json.dumps(str(schema / "🗣️vocabulary/🧮️formula/🦀️.rs"), ensure_ascii=False)
calculation = json.dumps(str(schema / "🧮️calculation/🦀️.rs"), ensure_ascii=False)
source = r'''
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub use standards::v_ecma_376::subsets::base::schema::vocabulary::{formula,XLSX_MAX_COLUMN,XLSX_MAX_ROW};
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
 pub mod snapshot {
  #[derive(Clone,Debug,PartialEq)] pub enum XlsxCellValue { Number(f64), SharedString(usize), InlineString(String), Boolean(bool), Error(String), Formula {expr:String,cached:Option<Box<XlsxCellValue>>}, Empty }
  #[derive(Clone,Debug)] pub struct XlsxCell {pub row:u32,pub col:u32,pub value:XlsxCellValue}
  #[derive(Clone,Debug)] pub struct XlsxSheet {pub name:String,pub cells:Vec<XlsxCell>}
  #[derive(Clone,Debug)] pub struct XlsxWorkbook {pub sheets:Vec<XlsxSheet>,pub shared_strings:Vec<String>}
 }
 pub mod inferences {pub mod workbook {#[derive(Clone,Debug,PartialEq)] pub struct XlsxDefinedName {pub name:String,pub local_sheet:Option<usize>,pub expression:String}}}
 pub mod vocabulary {
  pub const XLSX_MAX_ROW:u32=1_048_576; pub const XLSX_MAX_COLUMN:u32=16_383;
  pub fn column_index(s:&str)->Option<u32>{if s.is_empty() || !s.chars().all(|c|c.is_ascii_alphabetic()){return None} let mut n:u32=0; for c in s.chars(){n=n.checked_mul(26)?.checked_add(c.to_ascii_uppercase() as u32-'A' as u32+1)?;} Some(n-1)}
  #[path=FORMULA] pub mod formula;
 }
 #[path=CALCULATION] pub mod calculation;
}}}}}
use standards::v_ecma_376::subsets::base::schema::{calculation::*,snapshot::*};
fn main(){
 let cell=|row,col,value|XlsxCell{row,col,value}; let formula=|expr:&str|XlsxCellValue::Formula{expr:expr.into(),cached:None};
 let book=XlsxWorkbook{sheets:vec![XlsxSheet{name:"Sheet1".into(),cells:vec![cell(2,0,XlsxCellValue::Number(1.0)),cell(3,0,XlsxCellValue::Number(5.0)),cell(4,0,XlsxCellValue::Number(3.0)),cell(2,1,formula("A2:A4*2")),cell(2,3,formula("SUM(A2:A4)")),cell(2,4,formula("A2:A4+1"))]}],shared_strings:vec![]};
 let a=XlsxArrayFormulaRange{sheet:"Sheet1".into(),first_row:2,first_col:1,last_row:4,last_col:1,unchanged:false};
 let arrays=[a.clone(),XlsxArrayFormulaRange{first_col:3,last_col:3,..a.clone()},XlsxArrayFormulaRange{first_col:4,last_col:4,..a}];
 let expected=vec![(0,Some(vec![XlsxCellValue::Number(2.0),XlsxCellValue::Number(10.0),XlsxCellValue::Number(6.0)])),(1,None),(2,Some(vec![XlsxCellValue::Number(2.0),XlsxCellValue::Number(6.0),XlsxCellValue::Number(4.0)]))];
 let prior:Vec<_>=affected_array_formulas(&book,&book,&[],&[],&arrays).into_iter().map(|i|(i,evaluate_array_formula_after_edit(&book,&book,&[],&[],&arrays,i))).collect();
 assert_eq!(prior,expected); assert_eq!(affected_array_formula_evaluations(&book,&book,&[],&[],&arrays).collect::<Vec<_>>(),expected); assert_eq!(affected_array_formula_evaluations(&book,&book,&[],&[],&[]).count(),0);
 println!("ordered affected group parity: supported, unsupported, supported; empty");
}
'''.replace("FORMULA", formula).replace("CALCULATION", calculation)
rust = generated / "xlsx-array-index-harness.rs"
binary = generated / ("xlsx-array-index-harness.exe" if os.name == "nt" else "xlsx-array-index-harness")
rust.write_text(source, encoding="utf-8")
subprocess.run(["rustc", "--edition=2021", str(rust), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
