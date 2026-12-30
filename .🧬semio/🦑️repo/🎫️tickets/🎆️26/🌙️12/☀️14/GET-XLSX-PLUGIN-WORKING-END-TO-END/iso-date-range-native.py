import subprocess
from pathlib import Path
src=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️range-cache/🦀️.rs').read_text().replace('//!','//',1)
preamble=r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
pub mod vocabulary { pub const XLSX_MAX_COLUMN:u32=16383; pub const XLSX_MAX_ROW:u32=1048576; }
pub mod snapshot { #[derive(Clone,Debug,PartialEq)] pub enum XlsxCellValue { Number(f64),Boolean(bool),InlineString(String),IsoDate(String),Error(String),Empty } }
}}}}}
'''
test=r'''
#[test] fn paid_iso_range_admission(){
 let range=Range{first_row:1,first_col:0,last_row:1,last_col:1};
 let values=[XlsxCellValue::IsoDate("2025-03-04".into()),XlsxCellValue::Number(3.)];
 let mut cursor=RangeCache::new(range,Some(&values),CacheKind::ArrayFormula).unwrap();
 assert_eq!(cursor.advance(1,||true),Admission::Cancelled);assert_eq!(cursor.progress(),(0,2));
 assert_eq!(cursor.advance(1,||false),Admission::Pending);assert_eq!(cursor.progress(),(1,2));
 assert_eq!(cursor.advance(1,||false),Admission::Ready);assert_eq!(cursor.get(1,0),Some(&values[0]));
}
'''
out=Path(__file__).parent/'🗑️generated/iso-date-range-native'
r=subprocess.run(['rustc','--crate-name','iso_range','--edition','2021','--test','-','-o',str(out)],input=preamble+src+test,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
