//! 🧪 Test-only Value model and allocation observer; serializer bodies are extracted separately.
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};use std::ops::Index;
struct Meter;static ENABLED:AtomicBool=AtomicBool::new(false);static CALLS:AtomicUsize=AtomicUsize::new(0);static BYTES:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter{unsafe fn alloc(&self,l:Layout)->*mut u8{if ENABLED.load(Ordering::Relaxed){CALLS.fetch_add(1,Ordering::Relaxed);BYTES.fetch_add(l.size(),Ordering::Relaxed);}System.alloc(l)}unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l)}unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if ENABLED.load(Ordering::Relaxed){CALLS.fetch_add(1,Ordering::Relaxed);BYTES.fetch_add(n,Ordering::Relaxed);}System.realloc(p,l,n)}}
#[global_allocator]static GLOBAL:Meter=Meter;
#[derive(Clone)]enum Value{Null,Number(f64),String(&'static str),Array(Vec<Value>),Object(Vec<(&'static str,Value)>),Bool(bool)}
static NULL:Value=Value::Null;
impl Value{fn as_f64(&self)->Option<f64>{if let Self::Number(x)=self{Some(*x)}else{None}}fn as_str(&self)->Option<&str>{if let Self::String(x)=self{Some(x)}else{None}}fn as_array(&self)->Option<&Vec<Value>>{if let Self::Array(x)=self{Some(x)}else{None}}fn is_array(&self)->bool{matches!(self,Self::Array(_))}}
impl Index<usize> for Value{type Output=Value;fn index(&self,i:usize)->&Value{self.as_array().and_then(|v|v.get(i)).unwrap_or(&NULL)}}
impl Index<&str> for Value{type Output=Value;fn index(&self,k:&str)->&Value{if let Self::Object(v)=self{v.iter().find(|(key,_)|*key==k).map(|(_,x)|x).unwrap_or(&NULL)}else{&NULL}}}
// @ACTUAL@
// @CANDIDATE@
fn measured(f:impl FnOnce()->String)->(String,usize,usize){CALLS.store(0,Ordering::Relaxed);BYTES.store(0,Ordering::Relaxed);ENABLED.store(true,Ordering::Relaxed);let output=f();ENABLED.store(false,Ordering::Relaxed);(output,CALLS.load(Ordering::Relaxed),BYTES.load(Ordering::Relaxed))}
fn pair(x:f64,y:f64)->Value{Value::Array(vec![Value::Number(x),Value::Number(y)])}
fn segment(kind:&'static str,x:f64,y:f64)->Value{Value::Object(vec![("kind",Value::String(kind)),("to",pair(x,y)),("ctrl1",pair(x+0.125,y-0.25)),("ctrl2",pair(x-0.5,y+0.75))])}
fn main(){
 let law=@LAW@;let expected=@EXPECTED@;let old=path_data(&law);let new=path_data_direct(&law);assert_eq!(old,expected);assert_eq!(old,new);std::fs::write(std::env::args_os().nth(1).unwrap(),new).unwrap();
 let weird=Value::Array(vec![Value::Null,Value::Object(vec![("kind",Value::String("move")),("to",Value::Array(vec![Value::Number(-0.0),Value::Number(f64::NAN)]))]),Value::Object(vec![("kind",Value::String("other")),("ctrl1",Value::Array(vec![])),("ctrl2",Value::Array(vec![Value::Bool(true)])),("to",Value::Array(vec![Value::Number(f64::INFINITY),Value::String("x")]))]),Value::Object(vec![("kind",Value::String("close"))])]);assert_eq!(path_data(&weird),path_data_direct(&weird));assert_eq!(path_data_direct(&weird),"L0 0M-0 0C0 0 0 0 0 0Z");assert_eq!(path_data_direct(&Value::Null),"");let extreme=Value::Array(vec![segment("line",f64::MAX,f64::MIN_POSITIVE),segment("move",-0.0,1e-300),segment("cubic",f64::MIN,-1e-300)]);assert_eq!(path_data(&extreme),path_data_direct(&extreme));
 let mut segments=Vec::new();for i in 0..20_000usize{let kind=match i%5{0=>"move",1=>"line",2=>"quadratic",3=>"cubic",_=>"close"};let mut item=segment(kind,(i as f64-10_000.0)/7.0,(i as f64+3.0)/11.0);if let Value::Object(ref mut fields)=item{if i%5==1{fields.retain(|(k,_)|*k!="ctrl1"&&*k!="ctrl2")}if i%5==2{fields.retain(|(k,_)|*k!="ctrl2")}}segments.push(item);}let large=Value::Array(segments);
 let (a,old_calls,old_bytes)=measured(||path_data(&large));let (b,new_calls,new_bytes)=measured(||path_data_direct(&large));assert_eq!(a,b);assert!(new_calls<old_calls);println!("segments=20000 bytes={} old_alloc_calls={} new_alloc_calls={} old_requested={} new_requested={}",a.len(),old_calls,new_calls,old_bytes,new_bytes);
}
