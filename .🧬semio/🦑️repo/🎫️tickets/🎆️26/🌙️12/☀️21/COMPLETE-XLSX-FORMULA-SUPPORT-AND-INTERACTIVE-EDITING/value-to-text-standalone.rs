extern crate self as semio_s_artifact_stdio_xlsx_base_model;
mod workbook { pub fn xlsx_date_from_serial(_:u64,_:bool)->Option<(u32,u32,u32)> {Some((1900,1,1))} }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/canonical.rs"] pub mod canonical;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod inferences { pub use crate::canonical as number_format; } } } } } }
mod numeric { pub enum Rounding { Nearest } pub fn decimal_round(n:f64,d:f64,_:Rounding)->f64 {let s=10_f64.powf(-d); (n/s).round()*s} }
#[derive(Debug)] enum Fail { Excel(&'static str), Unsupported }
const VALUE:Fail=Fail::Excel("#VALUE!");
type Eval<T> = Result<T,Fail>;
#[derive(Clone,Debug)] enum Val { Num(f64), Bool(bool), Text(String), Empty, Error }
impl Val { fn number(&self)->Eval<f64> {if let Val::Num(n)=self {Ok(*n)} else {Err(VALUE)}} fn boolean(&self)->Eval<bool> {if let Val::Bool(n)=self {Ok(*n)} else {Err(VALUE)}} fn text(&self)->String {if let Val::Text(n)=self {n.clone()} else {String::new()}} }
type Expr=Val;
struct Workbook {date_1904:bool}
struct Calc<'a> {workbook:&'a Workbook}
impl Calc<'_> { fn argument(&self,_:usize,args:&[Option<Expr>],i:usize)->Eval<Val>{match args.get(i).cloned().flatten().ok_or(VALUE)? { Val::Error => Err(Fail::Excel("#VALUE!")), v => Ok(v) }} }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/text-format.rs"] mod text_format;
#[test] fn fixed_cases() {let w=Workbook{date_1904:false}; let c=Calc{workbook:&w}; for (v,d,g,e) in [(1234.567,None,None,"1,234.57"),(1234.567,Some(1.0),None,"1,234.6"),(1234.567,Some(2.0),Some(true),"1234.57"),(-1234.5,Some(0.0),None,"-1,235"),(1234.56,Some(-1.0),None,"1,230"),(1234.56,Some(-2.0),Some(true),"1200"),(12.5,None,Some(true),"12.50")] {let mut a=vec![Some(Val::Num(v)),d.map(Val::Num),g.map(Val::Bool)]; while a.last().is_some_and(Option::is_none) {a.pop();} match c.fixed_function(0,&a).unwrap() {Val::Text(s)=>assert_eq!(s,e),_=>panic!()}} }
#[test] fn text_case(){let w=Workbook{date_1904:false}; let c=Calc{workbook:&w}; match c.format_text_function(0,&[Some(Val::Num(2.0)),Some(Val::Text("0.00".into()))]).unwrap(){Val::Text(s)=>assert_eq!(s,"2.00"),_=>panic!()}}

#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/char-code.rs"] mod char_code;
#[test] fn character_mapping() {
 let w=Workbook{date_1904:false}; let c=Calc{workbook:&w};
 let expected:[u32;255]=[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,8364,129,8218,402,8222,8230,8224,8225,710,8240,352,8249,338,141,381,143,144,8216,8217,8220,8221,8226,8211,8212,732,8482,353,8250,339,157,382,376,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255];
 for (i,u) in expected.iter().enumerate() {
  let byte=i+1; let v=c.char_code_function(0,"CHAR",&[Some(Val::Num(byte as f64))]).unwrap();
  let Val::Text(text)=v else {panic!()}; assert_eq!(text.chars().next().unwrap() as u32,*u);
  let Val::Num(n)=c.char_code_function(0,"CODE",&[Some(Val::Text(text))]).unwrap() else {panic!()}; assert_eq!(n,byte as f64);
 }
 assert!(c.char_code_function(0,"CHAR",&[Some(Val::Num(0.0))]).is_err());
 assert!(c.char_code_function(0,"CHAR",&[Some(Val::Num(256.0))]).is_err());
 assert!(c.char_code_function(0,"CODE",&[Some(Val::Text(String::new()))]).is_err());
 let Val::Num(n)=c.char_code_function(0,"CODE",&[Some(Val::Text("😀".into()))]).unwrap() else {panic!()}; assert_eq!(n,63.0);
}

mod text { pub const MAX_TEXT:usize=32767; }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/value-to-text.rs"] mod value_to_text;
#[test] fn value_to_text_cases() {let w=Workbook{date_1904:false};let c=Calc{workbook:&w};
 for (v,f,e) in [(Val::Text("Hello".into()),0.0,"Hello"),(Val::Text("Hello".into()),1.0,"\"Hello\""),(Val::Text("A\"B".into()),1.0,"\"A\"\"B\""),(Val::Error,1.0,"#VALUE!")] {let Val::Text(s)=c.value_to_text_function(0,&[Some(v),Some(Val::Num(f))]).unwrap() else {panic!()}; assert_eq!(s,e);}
 assert!(c.value_to_text_function(0,&[Some(Val::Empty)]).is_err()); assert!(c.value_to_text_function(0,&[Some(Val::Num(2.0)),Some(Val::Num(2.0))]).is_err());
}
