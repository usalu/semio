extern crate self as semio_s_artifact_stdio_xlsx_base_model;
mod workbook { pub fn xlsx_date_from_serial(_:u64,_:bool)->Option<(u32,u32,u32)> {Some((1900,1,1))} }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/canonical.rs"] pub mod canonical;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod inferences { pub use crate::canonical as number_format; } } } } } }
mod numeric { pub enum Rounding { Nearest } pub fn decimal_round(n:f64,d:f64,_:Rounding)->f64 {let s=10_f64.powf(-d); (n/s).round()*s} }
#[derive(Debug)] enum Fail { Excel, Unsupported }
const VALUE:Fail=Fail::Excel;
type Eval<T> = Result<T,Fail>;
#[derive(Clone,Debug)] enum Val { Num(f64), Bool(bool), Text(String) }
impl Val { fn number(&self)->Eval<f64> {if let Val::Num(n)=self {Ok(*n)} else {Err(VALUE)}} fn boolean(&self)->Eval<bool> {if let Val::Bool(n)=self {Ok(*n)} else {Err(VALUE)}} fn text(&self)->String {if let Val::Text(n)=self {n.clone()} else {String::new()}} }
type Expr=Val;
struct Workbook {date_1904:bool}
struct Calc<'a> {workbook:&'a Workbook}
impl Calc<'_> { fn argument(&self,_:usize,args:&[Option<Expr>],i:usize)->Eval<Val>{args.get(i).cloned().flatten().ok_or(VALUE)} }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/text-format.rs"] mod text_format;
#[test] fn fixed_cases() {let w=Workbook{date_1904:false}; let c=Calc{workbook:&w}; for (v,d,g,e) in [(1234.567,None,None,"1,234.57"),(1234.567,Some(1.0),None,"1,234.6"),(1234.567,Some(2.0),Some(true),"1234.57"),(-1234.5,Some(0.0),None,"-1,235"),(1234.56,Some(-1.0),None,"1,230"),(1234.56,Some(-2.0),Some(true),"1200"),(12.5,None,Some(true),"12.50")] {let mut a=vec![Some(Val::Num(v)),d.map(Val::Num),g.map(Val::Bool)]; while a.last().is_some_and(Option::is_none) {a.pop();} match c.fixed_function(0,&a).unwrap() {Val::Text(s)=>assert_eq!(s,e),_=>panic!()}} }
#[test] fn text_case(){let w=Workbook{date_1904:false}; let c=Calc{workbook:&w}; match c.format_text_function(0,&[Some(Val::Num(2.0)),Some(Val::Text("0.00".into()))]).unwrap(){Val::Text(s)=>assert_eq!(s,"2.00"),_=>panic!()}}
