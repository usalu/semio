"""Compile the authored cash-flow module with a bounded neutral fixture adapter."""
import ast
import json
from pathlib import Path
import re
import sys

calculation, output = (Path(arg).resolve() for arg in sys.argv[1:])
fixture = calculation / "🎛️functions/🧪️tests/cash-flow.json"
path = calculation / "💰️financial/cash-flow.rs"

def value(source):
    parsed = ast.literal_eval(source)
    if isinstance(parsed, str):
        return "Text(" + json.dumps(parsed) + ".into())"
    return "Num(" + repr(float(parsed)) + ")"

def expression(source):
    if source.startswith("{"):
        values = [value(item) for item in source[1:-1].split(",")]
        return "Expr::Array { values: vec![" + ",".join(values) + "] }"
    return "Expr::Scalar(" + value(source) + ")"

calls = []
for case in json.loads(fixture.read_text()):
    formula = case["formula"]
    name, arguments = formula[:-1].split("(", 1)
    args = re.findall(r'\{[^}]*\}|[^,]+', arguments)
    encoded = ",".join("Some(" + expression(token) + ")" for token in args)
    expected = case["result"]
    result = f"Err(Fail::Excel({json.dumps(expected)}))" if isinstance(expected, str) else f"Ok(Num({float(expected)!r}))"
    calls.append(f'check({json.dumps(name)}, &[{encoded}], {result}, {json.dumps(formula)});')

prelude = """
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod inferences { pub mod workbook {
    pub fn xlsx_date_from_serial(value:u64, _:bool) -> Option<(u32,u32,u32)> { (value < 2_958_466).then_some((1900,1,1)) }
}}}}}}}

#[derive(Clone, Debug)]
enum Val { Num(f64), Text(String), Empty }
use Val::*;
#[derive(Clone, Debug, PartialEq)]
enum Fail { Excel(&'static str), Unsupported }
type Eval<T> = Result<T,Fail>;
const VALUE:Fail=Fail::Excel("#VALUE!");
const NUM:Fail=Fail::Excel("#NUM!");
const DIV0:Fail=Fail::Excel("#DIV/0!");
fn finite(x:f64)->Eval<Val>{ if x.is_finite(){Ok(Num(x))}else{Err(NUM)} }
fn literal_value(value:&Val)->Eval<Val>{Ok(value.clone())}
impl Val { fn number(self)->Eval<f64>{match self{Num(x)=>Ok(x), _=>Err(VALUE)}} }
enum Expr { Array { values:Vec<Val> }, Scalar(Val) }
struct Area { rows:(u32,u32), cols:(u32,u32), first_sheet:usize, last_sheet:usize }
enum Operand { Value(Val), Area(Area) }
struct Workbook { date_1904:bool }
struct Calc<'a> { workbook:&'a Workbook }
impl Calc<'_> {
 fn spend(&self,_:usize)->Eval<()> {Ok(())}
 fn argument(&self,home:usize,args:&[Option<Expr>],index:usize)->Eval<Val>{self.scalar(home,args.get(index).and_then(Option::as_ref).ok_or(VALUE)?)}
 fn scalar(&self,_:usize,expr:&Expr)->Eval<Val>{match expr{Expr::Scalar(x)=>Ok(x.clone()), _=>Err(VALUE)}}
 fn operand(&self,home:usize,expr:&Expr)->Eval<Operand>{self.scalar(home,expr).map(Operand::Value)}
 fn cell_value(&self,_:usize,_:u32,_:u32)->Eval<Val>{unreachable!()}
}
"""
suffix = """
fn check(name:&str,args:&[Option<Expr>],expected:Eval<Val>,formula:&str) {
 let book=Workbook{date_1904:false};
 let actual=Calc{workbook:&book}.cash_flow_function(0,name,args);
 match (expected,actual) {
  (Ok(Num(want)),Ok(Num(got)))=>assert!((got-want).abs() <= 1e-12*want.abs().max(1.0),"{formula} {want} {got}"),
  (Err(want),Err(got))=>assert_eq!(want,got,"{formula}"),
  (want,got)=>panic!("{formula}: {want:?} {got:?}"),
 }
}
"""
module = "mod financial { #[path = " + json.dumps(str(path), ensure_ascii=False) + "] mod cash_flow; }"
(output / "cashflow-probe.rs").write_text(prelude+module+suffix+"fn main(){\n"+"\n".join(calls)+f'\nprintln!("Passed {len(calls)} cash flow fixture rows");'+"\n}\n")
