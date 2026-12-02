"""🧪 Compare staged cache selection with the current calculator cache comparator."""
from pathlib import Path
root=Path.cwd()
ticket=Path(__file__).parent
source=next(p for p in (root / "✏️s").rglob("🧮️calculation/🦀️.rs") if "fn same_cache(" in p.read_text()).read_text()
start=source.index("    fn shared(&self, index: usize)")
end=source.index("    fn sheet_index(", start)
header = r'''
#[derive(Clone,Debug,PartialEq)] enum XlsxCellValue { Number(f64), SharedString(usize), InlineString(String), Boolean(bool), Error(String), Formula {expr:String,cached:Option<Box<XlsxCellValue>>}, Empty }
struct Workbook { shared_strings: Vec<String> }
struct Calc { workbook: Workbook }
impl Calc {
''' + source[start:end] + "\n}\n"
header += "#[path = " + chr(34) + str((ticket / "xlsx-cache-selection-stage.rs").resolve()) + chr(34) + "] mod stage;\n"
tests = r'''
#[cfg(test)] mod tests {
use super::*; use stage::*;
fn value(v:ComputedCache<'_>)->XlsxCellValue { match v { ComputedCache::Number(n)=>XlsxCellValue::Number(n), ComputedCache::Text(s)=>XlsxCellValue::InlineString(s.into()), ComputedCache::Boolean(b)=>XlsxCellValue::Boolean(b), ComputedCache::Error(e)=>XlsxCellValue::Error(e.into()) } }
fn select(cached:Option<&XlsxCellValue>, evaluation:CacheEvaluation<'_>, shared:&[String])->CacheSelection {
 let mut cursor=CacheSelectionCursor::default(); assert!(matches!(cursor.advance(cached,evaluation,shared,0),(0,CacheSelectionStatus::Progress)));
 for _ in 0..100_000 { let (work,status)=cursor.advance(cached,evaluation,shared,1); assert!(work<=1); if let CacheSelectionStatus::Complete(result)=status { assert_eq!(cursor.advance(cached,evaluation,shared,1),(0,CacheSelectionStatus::Complete(result))); return result; } } panic!("selection did not finish")
}
#[test] fn matches_production_comparator() {
 let shared=vec!["Ä shared".into(),"different".into()]; let calc=Calc{workbook:Workbook{shared_strings:shared.clone()}};
 let stored=vec![XlsxCellValue::Number(0.0),XlsxCellValue::Number(2.0),XlsxCellValue::Number(2.0000000000005),XlsxCellValue::Number(f64::NAN),XlsxCellValue::InlineString("Ä shared".into()),XlsxCellValue::SharedString(0),XlsxCellValue::SharedString(usize::MAX),XlsxCellValue::Boolean(true),XlsxCellValue::Error("#DIV/0!".into()),XlsxCellValue::Empty];
 let fallback=format!("#{}",usize::MAX); let long="ä".repeat(9000);
 let values=[ComputedCache::Number(0.0),ComputedCache::Number(2.0),ComputedCache::Number(2.0+1e-9),ComputedCache::Number(f64::NAN),ComputedCache::Text("Ä shared"),ComputedCache::Text(&fallback),ComputedCache::Text(&long),ComputedCache::Boolean(true),ComputedCache::Error("#DIV/0!")];
 for old in stored.iter().map(Some).chain(std::iter::once(None)) { for computed in values { let expected=!calc.same_cache(old,&value(computed)); assert_eq!(select(old,CacheEvaluation::Value(computed),&shared),CacheSelection{changed:expected,incomplete:false}); } }
 let long_cache=XlsxCellValue::InlineString(long.clone()); assert!(!select(Some(&long_cache),CacheEvaluation::Value(ComputedCache::Text(&long)),&shared).changed);
}
#[test] fn unresolved_and_unsupported_preserve_production_decisions() {
 let cached=XlsxCellValue::Number(2.0); let shared=[];
 for (old,eval,expected) in [ (Some(&cached),CacheEvaluation::Unresolved{unchanged:true},CacheSelection{changed:false,incomplete:false}), (Some(&cached),CacheEvaluation::Unresolved{unchanged:false},CacheSelection{changed:true,incomplete:true}), (None,CacheEvaluation::Unresolved{unchanged:true},CacheSelection{changed:false,incomplete:true}), (Some(&cached),CacheEvaluation::Unsupported,CacheSelection{changed:true,incomplete:true}), (None,CacheEvaluation::Unsupported,CacheSelection{changed:false,incomplete:true}) ] { assert_eq!(select(old,eval,&shared),expected); }
}
}
'''
out=ticket / "🗑️generated/xlsx-cache-selection-harness.rs"
out.write_text(header+tests)
print(out)
