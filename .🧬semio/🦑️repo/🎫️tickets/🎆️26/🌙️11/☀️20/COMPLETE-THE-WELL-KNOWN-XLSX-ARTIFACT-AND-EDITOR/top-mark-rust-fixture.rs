use std::{collections::BTreeMap,ops::{Index,IndexMut},path::Path,sync::{LazyLock,Mutex}};
extern crate self as serde_json;
extern crate self as semio_framework_process_lease_status;
extern crate self as semio_framework_capacity_sampling;

#[derive(Clone,Debug)]
pub enum Value { Null, S(String), N(f64), A(Vec<Value>), O(BTreeMap<String,Value>) }
impl Value {
    fn as_u64(&self)->Option<u64>{if let Self::N(n)=self {Some(*n as u64)}else{None}}
    fn as_f64(&self)->Option<f64>{if let Self::N(n)=self {Some(*n)}else{None}}
    fn as_str(&self)->Option<&str>{if let Self::S(s)=self {Some(s)}else{None}}
    fn as_array(&self)->Option<&Vec<Value>>{if let Self::A(a)=self {Some(a)}else{None}}
}
static NULL:Value=Value::Null;
impl Index<&str> for Value {type Output=Value;fn index(&self,k:&str)->&Value{if let Self::O(o)=self{o.get(k).unwrap_or(&NULL)}else{&NULL}}}
impl IndexMut<&str> for Value {fn index_mut(&mut self,k:&str)->&mut Value{if let Self::O(o)=self{o.entry(k.into()).or_insert(Value::Null)}else{panic!("not object")}}}
impl PartialEq<&str> for Value {fn eq(&self,s:&&str)->bool{self.as_str()==Some(*s)}}
#[macro_export] macro_rules! json { ($v:literal)=>{ $crate::Value::S($v.into()) } }
fn object(v:Vec<(&str,Value)>)->Value {Value::O(v.into_iter().map(|(k,v)|(k.into(),v)).collect())}
fn text(s:&str)->Value {Value::S(s.into())}
fn num(n:u64)->Value {Value::N(n as f64)}
pub static SCHEMA:LazyLock<Value>=LazyLock::new(||object(vec![("definitions",object(vec![("Protocol",object(vec![("const",object(vec![("topMarksFile",text("marks.json")),("topMarkTtlMilliseconds",num(100)),("maximumTopMarks",num(2))]))]))]))]));
static DOCUMENT:Mutex<Option<Value>>=Mutex::new(None);
pub mod snapshot {use super::*; pub fn document(_path:&Path)->Option<Value>{DOCUMENT.lock().unwrap().clone()}}
#[path="top_marks.rs"] mod candidate;
fn mark(target:&str,at:u64)->Value {object(vec![("target",text(target)),("atMs",num(at))])}
fn row(id:&str,priority:&str,session:&str)->Value {object(vec![("request",object(vec![("id",text(id)),("priority",text(priority))])),("session",text(session))])}
fn marks(rows:Vec<Value>){*DOCUMENT.lock().unwrap()=Some(object(vec![("marks",Value::A(rows))]));}
fn priority(row:&Value)->&str{row["request"]["priority"].as_str().unwrap()}
fn main(){
 let mut rows=vec![row("worksheet","batch","s"),row("installer","interactive","i"),row("worksheet","lent","l")];
 marks(vec![mark("worksheet",1000)]);candidate::apply(Path::new("."),&mut rows,1000);
 assert_eq!(priority(&rows[0]),"top");assert_eq!(priority(&rows[1]),"interactive");assert_eq!(priority(&rows[2]),"lent");
 let mut rows=vec![row("worksheet","batch","s")];
 candidate::apply(Path::new("."),&mut rows,1100);assert_eq!(priority(&rows[0]),"batch");
 marks(vec![mark("s",1000)]);candidate::apply(Path::new("."),&mut rows,1000);assert_eq!(priority(&rows[0]),"top");
 let mut rows=vec![row("worksheet","batch","s")];
 marks(vec![mark("worksheet",1000),mark("other",1000),mark("other2",1000)]);
 candidate::apply(Path::new("."),&mut rows,1000);assert_eq!(priority(&rows[0]),"batch");
 *DOCUMENT.lock().unwrap()=None;candidate::apply(Path::new("."),&mut rows,1000);assert_eq!(priority(&rows[0]),"batch");
 println!("actual staged Rust transformation: exact match, session, expiry, limit, missing document and lent cases passed");
}
