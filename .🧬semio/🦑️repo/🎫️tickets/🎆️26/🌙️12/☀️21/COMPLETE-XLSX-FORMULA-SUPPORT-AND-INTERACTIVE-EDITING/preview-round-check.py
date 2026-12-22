from pathlib import Path
import subprocess
root=next(Path("✏️s").rglob("🔍️draft-preview/literal.rs")).parent.parent
s=(root/"🔢️numeric/🦀️.rs").read_text()
s=s[s.index("struct DecimalBuffer"):s.index("#[cfg(test)]\n#[path = \"🧪️tests/decimal-round.rs\"]")]
s=s.replace("pub(super) fn decimal_round", "fn decimal_round")
test=(root/"🔢️numeric/🧪️tests/decimal-round.rs").read_text().replace("use super::{decimal_round, Rounding};", "")
test=test.replace("#[test]\nfn stack_round_matches_previous_decimal_semantics()", "fn stack_round_matches_previous_decimal_semantics()")
source = """#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Alloc; static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Alloc { unsafe fn alloc(&self, l: Layout) -> *mut u8 { ALLOCS.fetch_add(1, Ordering::Relaxed); unsafe { System.alloc(l) } } unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } } }
#[global_allocator] static ALLOC: Alloc = Alloc;
#[derive(Clone, Copy)] enum Rounding { Nearest, TowardZero, AwayFromZero }
""" + s + "\n" + test + """
fn main() { stack_round_matches_previous_decimal_semantics(); let before=ALLOCS.load(Ordering::Relaxed); for i in 1..1000 { std::hint::black_box(decimal_round(i as f64 / 3.0, 2.0, Rounding::Nearest)); } assert_eq!(before, ALLOCS.load(Ordering::Relaxed)); }
"""
literal = root / "🔍️draft-preview/literal.rs"
source += "\n#[derive(Clone, Copy)] enum NumericScalar { Number(f64) }\n#[derive(Clone, Copy)] enum NumericScalarFailure { Excel(&'static str), Unsupported }\nfn numeric_scalar_binary(op: char, NumericScalar::Number(a): NumericScalar, NumericScalar::Number(b): NumericScalar) -> Result<f64, NumericScalarFailure> { if op == '/' && b == 0.0 { return Err(NumericScalarFailure::Excel(\"#DIV/0!\")); } let x = match op { '+' => a+b, '-' => a-b, '*' => a*b, '/' => a/b, '^' => a.powf(b), _ => return Err(NumericScalarFailure::Unsupported) }; if x.is_finite() { Ok(x) } else { Err(NumericScalarFailure::Excel(\"#NUM!\")) } }\nfn numeric_scalar_unary(percent: bool, NumericScalar::Number(a): NumericScalar) -> Result<f64, NumericScalarFailure> { Ok(if percent { a/100.0 } else { -a }) }\nfn numeric_scalar_round(mode: &str, a: f64, b: f64) -> Result<f64, NumericScalarFailure> { let mode = match mode { \"ROUND\" => Rounding::Nearest, \"ROUNDUP\" => Rounding::AwayFromZero, _ => Rounding::TowardZero }; Ok(decimal_round(a,b,mode)) }\n"
source += f'mod draft {{ #[path = "{literal.resolve()}"] pub mod literal; }}\n'
source=source.replace("stack_round_matches_previous_decimal_semantics(); let before", "stack_round_matches_previous_decimal_semantics(); for (s,n) in [(\"=ROUND(2.675,2)\",2.68),(\"=ROUND(-2.5,0)\",-3.0),(\"=ROUNDUP(-12.31,1)\",-12.4),(\"=ROUNDDOWN(-12.39,1)\",-12.3),(\"=ROUND(1234,-2)\",1200.0)] { assert_eq!(draft::literal::evaluate_literal_draft(s), draft::literal::XlsxLiteralDraft::Number(n)); } let before")
source += r'''
fn range_tests() {
 use draft::literal::*;
 for (formula, expected) in [("=SUM(A1:A5)","6"),("=AVERAGE(A1:A5)","3"),("=MIN(A1:A5)","2"),("=MAX(A1:A5)","4"),("=PRODUCT(A1:A5)","8"),("=COUNT(A1:A5)","2"),("=SUM(A5:A1,1)","7"),("=SUM(A1:A16)","6"),("=COUNT(A4:A5)","0"),("=AVERAGE(A4:A5)","#DIV/0!")] {
  let input=format!(r#"{{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":1,"formula":"{formula}"}}"#);
  let mut output=[0;2048];
  let n=write_draft_answer_with_batch(input.as_bytes(),7,&mut output,&|_,refs,_,_,values| { for (i,c) in refs.iter().enumerate() { if let Some(c)=c { values[i]=Some(if c.row==1 && c.column==0 { XlsxDraftCell::Number(2.0) } else if c.row==3 && c.column==0 { XlsxDraftCell::Number(4.0) } else { XlsxDraftCell::Blank }); } } true }).unwrap();
  let answer=std::str::from_utf8(&output[..n]).unwrap(); assert!(answer.contains(&format!(r#""value":"{expected}""#)),"{formula}: {answer}");
 }
}
'''
source=source.replace("stack_round_matches_previous_decimal_semantics(); for", "stack_round_matches_previous_decimal_semantics(); range_tests(); for")
numeric_source=(root/"🔢️numeric/🦀️.rs").read_text()
scalar=numeric_source[numeric_source.index("pub(super) fn scalar_function"):numeric_source.index("\nfn reciprocal_trigonometry")].replace("pub(super) fn", "fn").replace("super::binary_value", "binary_value")
reciprocal=numeric_source[numeric_source.index("fn reciprocal_trigonometry"):numeric_source.index("\nfn factorial")]
round_multiple=numeric_source[numeric_source.index("fn round_multiple"):numeric_source.index("\nstruct DecimalBuffer")]
source += r'''
enum Val { Num(f64) } enum Fail { Excel(&'static str), Unsupported } type Eval<T> = Result<T,Fail>;
const DIV0: Fail=Fail::Excel("#DIV/0!"); const NUM: Fail=Fail::Excel("#NUM!"); const VALUE: Fail=Fail::Excel("#VALUE!");
fn finite(x:f64)->Eval<Val> { if x.is_finite() { Ok(Val::Num(x)) } else { Err(Fail::Excel("#NUM!")) } }
fn binary_value(_:char, Val::Num(a):Val, Val::Num(b):Val)->Eval<Val> { if a==0.0 && b==0.0 { return Err(Fail::Excel("#NUM!")); } if a==0.0 && b<0.0 {return Err(DIV0)} finite(a.powf(b)) }
fn numeric_scalar_function(name:&str, values:&[f64])->Result<f64,NumericScalarFailure> { match if matches!(name, "ERF" | "ERF.PRECISE" | "ERFC" | "ERFC.PRECISE" | "PHI" | "GAUSS") { error_function(name,values) } else { scalar_function(name,values) } { Ok(Val::Num(x))=>Ok(x), Err(Fail::Excel(e))=>Err(NumericScalarFailure::Excel(e)), Err(Fail::Unsupported)=>Err(NumericScalarFailure::Unsupported) } }
''' + scalar + reciprocal + round_multiple
source += r'''
fn scalar_tests() {
 use draft::literal::*;
 for (formula, value) in [("=SQRT(9)",3.),("=POWER(2,3)",8.),("=MOD(-5,3)",1.),("=QUOTIENT(-5,2)",-2.),("=SIGN(-4)",-1.),("=INT(-1.2)",-2.),("=TRUNC(-123.456,2)",-123.45),("=TRUNC(-1.2)",-1.),("=PI()",std::f64::consts::PI),("=EXP(0)",1.),("=LN(1)",0.),("=LOG10(1000)",3.)] { assert_eq!(evaluate_literal_draft(formula),XlsxLiteralDraft::Number(value),"{formula}"); }
 for (formula, error) in [("=SQRT(-1)+2","#NUM!"),("=MOD(1,0)+2","#DIV/0!"),("=SQRT(1,2)+2","#VALUE!")] { assert_eq!(evaluate_literal_draft(formula), XlsxLiteralDraft::ExcelError(error)); }
 for (formula, value) in [("=SIN(0)",0.),("=COS(0)",1.),("=TAN(0)",0.),("=ASIN(0)",0.),("=ACOS(1)",0.),("=ATAN(0)",0.),("=SINH(0)",0.),("=COSH(0)",1.),("=TANH(0)",0.),("=LOG(1000)",3.),("=LOG(8,2)",3.),("=DEGREES(PI())",180.),("=RADIANS(180)",std::f64::consts::PI),("=CEILING.MATH(-3.2,1)",-3.),("=CEILING.MATH(-3.2,1,1)",-4.),("=FLOOR.MATH(-3.2,1)",-4.),("=FLOOR.MATH(-3.2,1,1)",-3.),("=CEILING.PRECISE(3.2,2)",4.),("=FLOOR.PRECISE(-3.2,2)",-4.),("=ISO.CEILING(3.2,2)",4.),("=CEILING.MATH(3.2,1,1/0)",4.),("=CEILING.MATH(3.2,1,1)",4.),("=ACOSH(1)",0.),("=ASINH(0)",0.),("=ATANH(0)",0.),("=ATAN2(0,-1)",-std::f64::consts::FRAC_PI_2),("=SEC(0)",1.),("=SECH(0)",1.)] { assert_eq!(evaluate_literal_draft(formula),XlsxLiteralDraft::Number(value),"{formula}"); }
 for (formula, error) in [("=LOG(-1,2)+2","#NUM!"),("=LOG(2,1)+2","#DIV/0!"),("=ACOS(2)+2","#NUM!"),("=CSC(0)+2","#DIV/0!")] { assert_eq!(evaluate_literal_draft(formula),XlsxLiteralDraft::ExcelError(error)); }
 let before=ALLOCS.load(Ordering::Relaxed); for _ in 0..100 { std::hint::black_box(evaluate_literal_draft("=CEILING.MATH(-3.2,1,1)+SIN(0)+LOG(8,2)")); } assert_eq!(before, ALLOCS.load(Ordering::Relaxed));
 let input=br#"{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":1,"formula":"=LOG10(1000)"}"#; let mut out=[0;2048]; let n=write_literal_draft_answer(input,7,&mut out).unwrap(); assert!(std::str::from_utf8(&out[..n]).unwrap().contains("\"value\":\"3\""));
}
'''
source=source.replace("stack_round_matches_previous_decimal_semantics(); range_tests();", "stack_round_matches_previous_decimal_semantics(); range_tests(); scalar_tests();")
calculation_source=(root/"🦀️.rs").read_text()
aggregate_source=calculation_source[calculation_source.index("fn sumsq_step"):calculation_source.index("\nfn compare_value")].replace("pub(super) fn", "fn")
source += "\nfn numeric_scalar_result(result: Eval<Val>) -> Result<f64, NumericScalarFailure> { match result { Ok(Val::Num(x)) => Ok(x), Err(Fail::Excel(e)) => Err(NumericScalarFailure::Excel(e)), Err(Fail::Unsupported) => Err(NumericScalarFailure::Unsupported) } }\n" + aggregate_source
source += r'''
fn aggregate_tests() {
 use draft::literal::*;
 for (formula, value) in [("=SUMSQ(2,3,4)",29.),("=MEDIAN(1,3,2)",2.),("=MEDIAN(1,2)",1.5),("=MEDIAN(5,1,7,3)",4.),("=AVERAGEA(1,2,3)",2.)] { assert_eq!(evaluate_literal_draft(formula),XlsxLiteralDraft::Number(value),"{formula}"); }
 for (formula, error) in [("=MEDIAN()","#NUM!"),("=SUMSQ()","#VALUE!"),("=AVERAGEA()","#VALUE!")] { assert_eq!(evaluate_literal_draft(formula),XlsxLiteralDraft::ExcelError(error),"{formula}"); }
 assert_eq!(evaluate_literal_draft("=MEDIAN(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)"), XlsxLiteralDraft::Number(8.5));
 assert_eq!(evaluate_literal_draft("=MEDIAN(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17)"), XlsxLiteralDraft::Unsupported);
 let before=ALLOCS.load(Ordering::Relaxed); for _ in 0..100 { std::hint::black_box(evaluate_literal_draft("=MEDIAN(1,3,2)+SUMSQ(2,3,4)")); } assert_eq!(before,ALLOCS.load(Ordering::Relaxed));
}
'''
source=source.replace("range_tests(); scalar_tests();", "range_tests(); scalar_tests(); aggregate_tests();")
source=source.replace('("=AVERAGE(A4:A5)","#DIV/0!")]', '("=AVERAGE(A4:A5)","#DIV/0!"),("=SUMSQ(A1:A5)","20"),("=MEDIAN(A1:A5)","3"),("=AVERAGEA(A1:A5)","3")]')
import json
distribution=(root/"📊️distributions/🦀️.rs").read_text()
source += distribution[distribution.index("fn distribution_value"):].replace("pub(super) fn", "fn")
fixture=json.loads(next(Path("✏️s").rglob("🧫️fixtures/📊️distributions.json")).read_text())
source += "\nfn error_preview_tests() { use draft::literal::*;\n"
for case in fixture["cases"]:
 formula=case["formula"]
 if not formula.startswith(("ERF", "PHI(", "GAUSS(")): continue
 expected=repr(case["expected"])
 source += f'let XlsxLiteralDraft::Number(value)=evaluate_literal_draft("={formula}") else {{panic!("{formula}")}}; let expected:f64={expected}; assert!((value-expected).abs() <= expected.abs()*2e-12+f64::MIN_POSITIVE*1e-12, "{formula} {{value}} {{expected}}");\n'
source += r'''
 for formula in ["=ERF()", "=ERF.PRECISE(1,2)", "=ERFC(1,2)", "=GAUSS()"] { assert_eq!(evaluate_literal_draft(formula), XlsxLiteralDraft::ExcelError("#VALUE!")); }
 let before=ALLOCS.load(Ordering::Relaxed); for _ in 0..100 { std::hint::black_box(evaluate_literal_draft("=ERF(5,5.00001)+PHI(1)+GAUSS(1)")); } assert_eq!(before,ALLOCS.load(Ordering::Relaxed));
}
'''
source=source.replace("range_tests(); scalar_tests(); aggregate_tests();", "range_tests(); scalar_tests(); aggregate_tests(); error_preview_tests();")
ticket=next(Path(".🧬semio/🦑️repo/🎫️tickets").rglob("COMPLETE-XLSX-FORMULA-SUPPORT-AND-INTERACTIVE-EDITING"))
out=ticket/"🗑️generated/preview-round"
out.parent.mkdir(exist_ok=True)
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-o", str(out), "-"], input=source, text=True, check=True)
subprocess.run([str(out.resolve())], check=True)
