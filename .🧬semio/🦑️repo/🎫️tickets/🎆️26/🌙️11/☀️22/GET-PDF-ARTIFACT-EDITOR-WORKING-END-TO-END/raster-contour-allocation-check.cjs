const a=require("node:assert/strict"),f=require("node:fs"),p=require("node:path"),{spawnSync}=require("node:child_process");
const raster=f.readFileSync(p.join(process.argv[2],"🖼️page-picture","🦀️.rs"),"utf8");
const sources=["numbers","flatten","contours"].map(name=>raster.match(new RegExp("^fn "+name+"[\\s\\S]+?^}","m"))?.[0]);
a.ok(sources.every(Boolean));
const fallible=sources[2].includes("Result<Vec<Contour>, PageRasterError>");
const generated=p.join(__dirname,"🗑️generated"),src=p.join(generated,"raster-contour-allocation.rs");
const executable=p.join(generated,process.platform==="win32"?"raster-contour-allocation.exe":"raster-contour-allocation");
f.writeFileSync(src,`
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
struct Injection;
static FAIL:AtomicUsize=AtomicUsize::new(0);
fn refused()->bool {let count=FAIL.load(SeqCst);count!=0 && FAIL.fetch_sub(1,SeqCst)==1}
unsafe impl GlobalAlloc for Injection {
    unsafe fn alloc(&self,layout:Layout)->*mut u8 {if refused(){std::ptr::null_mut()}else{unsafe{System.alloc(layout)}}}
    unsafe fn realloc(&self,pointer:*mut u8,layout:Layout,size:usize)->*mut u8 {
        if refused(){std::ptr::null_mut()}else{unsafe{System.realloc(pointer,layout,size)}}
    }
    unsafe fn dealloc(&self,pointer:*mut u8,layout:Layout){unsafe{System.dealloc(pointer,layout)}}
}
#[global_allocator]static INJECTION:Injection=Injection;
type Point=(f64,f64);
type Contour=Vec<Point>;
${raster.match(/^const CURVE_PIECES: usize = \d+;/m)[0]}
#[derive(Debug)]
enum PageRasterError { Capacity }
enum Value { Number(f64), Text(&'static str), Array(Vec<Value>), Segment([Box<Value>;4]), Empty }
impl Value {
    fn as_array(&self)->Option<&Vec<Value>>{if let Self::Array(array)=self{Some(array)}else{None}}
    fn as_str(&self)->Option<&str>{if let Self::Text(text)=self{Some(text)}else{None}}
    fn as_f64(&self)->Option<f64>{if let Self::Number(value)=self{Some(*value)}else{None}}
}
impl std::ops::Index<&str> for Value {
    type Output=Value;
    fn index(&self,key:&str)->&Self{let Self::Segment(fields)=self else{return &Self::Empty};match key{
        "kind"=>&fields[0],"to"=>&fields[1],"ctrl1"=>&fields[2],"ctrl2"=>&fields[3],_=>&Self::Empty}}
}
fn xy(x:f64,y:f64)->Value{Value::Array(vec![Value::Number(x),Value::Number(y)])}
fn segment(kind:&'static str,to:Value,first:Value,second:Value)->Value{
    Value::Segment([Box::new(Value::Text(kind)),Box::new(to),Box::new(first),Box::new(second)])
}
${sources.join("\n")}
fn main(){
    let shape=Value::Array(vec![
        segment("move",xy(0.0,0.0),Value::Empty,Value::Empty),
        segment("curve",xy(8.0,0.0),xy(0.0,8.0),xy(8.0,8.0)),
        segment("close",Value::Empty,Value::Empty,Value::Empty),
    ]);
    let bounds=contours(&shape,&|x,y|(x,y))${fallible?".unwrap()":""};
    assert_eq!(bounds.len(),1);
    assert_eq!(bounds[0].len(),10);
    assert_eq!((bounds[0][0],bounds[0][4],bounds[0][8],bounds[0][9]),((0.,0.),(4.,6.),(8.,0.),(0.,0.)));
    for allocation in [1,2,3,4] {
        FAIL.store(allocation,SeqCst);
        let refused=contours(&shape,&|x,y|(x,y));
        FAIL.store(0,SeqCst);
        ${fallible?"assert!(matches!(refused,Err(PageRasterError::Capacity)),\"allocation {allocation}\");":"drop(refused);"}
    }
    let retry=contours(&shape,&|x,y|(x,y))${fallible?".unwrap()":""};
    assert_eq!(retry,bounds);
    println!("contour capacity failures and exact retry passed");
}
`);
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-Awarnings","-o",executable]],[executable,[]]]){
    const r=spawnSync(command,args,{stdio:"inherit"});if(r.status!==0)process.exit(r.status??1);
}
